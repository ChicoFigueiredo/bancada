//! Busca normalizada com ordenação determinística por degraus.
//!
//! A ordem do resultado é, sempre: faixa (degrau), pontuação decrescente, ordem estável do
//! índice (itens do Unicode pela posição no índice; itens do app depois, na ordem de cadastro).
//! Peso de contexto, frequência, favoritos e recentes só entram na pontuação, e a pontuação só
//! desempata dentro da mesma faixa.

use crate::categoria::{Apresentacao, Categoria};
use crate::config::{ConfigSeletor, ItemApp, Provedor};
use crate::indice::{Busca, Indice, sem_seletores};
use crate::item::{Fonte, Item};
use crate::memoria::Memoria;
use crate::normalizar::{eh_grafema_unico, normalizar, palavras, proximas};
use std::sync::Arc;
use unicode_normalization::UnicodeNormalization;

/// O máximo de resultados devolvidos por busca.
pub const MAX_RESULTADOS: usize = 500;

/// Bônus de pontuação (em unidades de peso de categoria) de um item do app sobre um item do
/// Unicode equivalente: o app cadastrou o item de propósito.
pub const BONUS_APP: i64 = 500;

/// Só se faz a aproximação (tolerância a erro de digitação) quando os degraus acima acharam
/// menos que isto.
const MINIMO_ANTES_DA_APROXIMACAO: usize = 30;

/// O degrau do resultado. Menor é melhor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Faixa {
    /// Código (`U+05D0`) ou caractere literal idêntico ao item.
    Identidade,
    /// Nome oficial, nome localizado ou alias iguais à consulta normalizada.
    NomeExato,
    /// Nome, nome localizado ou alias que começam pela consulta (ou código que começa por ela).
    Prefixo,
    /// Todos os termos da consulta começam alguma palavra do item.
    Termos,
    /// Erro de digitação de uma edição, nas palavras de 4 letras ou mais.
    Aproximacao,
}

/// Um resultado de busca.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resultado {
    /// O item.
    pub item: Arc<Item>,
    /// O degrau.
    pub faixa: Faixa,
    /// A pontuação de desempate dentro da faixa (maior primeiro).
    pub pontuacao: i64,
    /// Se o campo pode receber o item agora. Falso para invisíveis e combinantes quando a
    /// configuração não os aceita: eles aparecem, mas só se inserem em contexto que os aceita.
    pub inserivel: bool,
}

/// Lê `U+XXXX`, `0xXXXX` ou uma lista deles (`U+1F468 U+200D U+1F469`; os seguintes podem vir
/// sem prefixo). Devolve os códigos e se é um prefixo parcial (um só código com menos de 4
/// dígitos).
pub(crate) fn parse_codigos(q: &str) -> Option<(Vec<u32>, bool)> {
    let mut cps = Vec::new();
    let mut parcial = false;
    for (n, tok) in q.split_whitespace().enumerate() {
        let baixa = tok.to_ascii_lowercase();
        let digitos = match baixa
            .strip_prefix("u+")
            .or_else(|| baixa.strip_prefix("0x"))
        {
            Some(d) => d,
            None if n > 0 => baixa.as_str(),
            None => return None,
        };
        if digitos.is_empty()
            || digitos.len() > 6
            || !digitos.chars().all(|c| c.is_ascii_hexdigit())
        {
            return None;
        }
        let v = u32::from_str_radix(digitos, 16).ok()?;
        parcial = digitos.len() < 4;
        cps.push(v);
    }
    if cps.is_empty() {
        return None;
    }
    Some((cps, parcial && q.split_whitespace().count() == 1))
}

fn item_do_app(p: &Provedor, it: &ItemApp) -> Item {
    Item {
        codigos: it.texto.chars().map(u32::from).collect(),
        texto: it.texto.clone(),
        nome: it.nome.clone(),
        nome_pt: None,
        nome_en: None,
        categoria: it.categoria.unwrap_or(Categoria::Simbolos),
        tambem_em: Vec::new(),
        bloco: String::new(),
        escrita: String::new(),
        grupo: p.rotulo.clone(),
        aliases: it.aliases.clone(),
        palavras_chave: it.palavras_chave.clone(),
        eh_emoji: false,
        apresentacao: Apresentacao::Neutra,
        invisivel_ou_combinante: false,
        invisivel: false,
        combinante: false,
        fonte: Fonte::App {
            provedor: p.id.clone(),
            id: it.id.clone(),
        },
    }
}

fn itens_dos_provedores(config: &ConfigSeletor) -> Vec<Arc<Item>> {
    config
        .provedores
        .iter()
        .flat_map(|p| p.itens.iter().map(move |i| Arc::new(item_do_app(p, i))))
        .collect()
}

struct Consulta<'a> {
    bruta: &'a str,
    norm: String,
    agulhas: Vec<String>,
    tokens: Vec<String>,
}

impl<'a> Consulta<'a> {
    fn nova(bruta: &'a str) -> Self {
        let norm = normalizar(bruta);
        let tokens: Vec<String> = palavras(&norm).map(str::to_owned).collect();
        let agulhas = tokens.iter().map(|t| format!(" {t}")).collect();
        Self {
            bruta,
            norm,
            agulhas,
            tokens,
        }
    }

    fn faixa_textual(&self, b: &Busca, aproximar: bool) -> Option<Faixa> {
        if self.norm.is_empty() {
            return None;
        }
        if b.exatos.contains(&self.norm) {
            return Some(Faixa::NomeExato);
        }
        if b.exatos.iter().any(|e| e.starts_with(&self.norm)) {
            return Some(Faixa::Prefixo);
        }
        if self.agulhas.iter().all(|a| b.termos.contains(a.as_str())) {
            return Some(Faixa::Termos);
        }
        if aproximar && self.aproxima(b, &vec![false; self.tokens.len()]) {
            return Some(Faixa::Aproximacao);
        }
        None
    }

    /// Para cada palavra da consulta, se ela já é palavra de algum item (começa uma palavra
    /// de `termos`). Uma palavra assim não é erro de digitação: "raiz" é palavra do português e
    /// não pode virar "rain" (chuva em inglês) por uma troca de letra.
    fn palavras_conhecidas<'b>(&self, buscas: impl Iterator<Item = &'b Busca>) -> Vec<bool> {
        let mut conhecidas = vec![false; self.agulhas.len()];
        for b in buscas {
            for (c, a) in conhecidas.iter_mut().zip(&self.agulhas) {
                *c = *c || b.termos.contains(a.as_str());
            }
            if conhecidas.iter().all(|c| *c) {
                break;
            }
        }
        conhecidas
    }

    fn aproxima(&self, b: &Busca, conhecidas: &[bool]) -> bool {
        let mut algum_aproximado = false;
        for ((tok, agulha), conhecida) in self.tokens.iter().zip(&self.agulhas).zip(conhecidas) {
            if b.termos.contains(agulha.as_str()) {
                continue;
            }
            if *conhecida {
                return false;
            }
            let n = tok.chars().count();
            if n < 4 {
                return false;
            }
            let max = if n >= 8 { 2 } else { 1 };
            // A palavra do nome também precisa ter 4 letras ou mais: sem isso "raiz" aproximava
            // "RAI" (nome de 50 letras KIRAT RAI) por uma remoção.
            let achou = palavras(&b.termos).any(|w| {
                w.chars().count() >= 4
                    && w.len().abs_diff(tok.len()) <= max
                    && proximas(tok, w, max)
            });
            if !achou {
                return false;
            }
            algum_aproximado = true;
        }
        algum_aproximado
    }
}

struct Candidato {
    item: Arc<Item>,
    faixa: Faixa,
    extra: i64,
    ordem: u64,
}

fn peso_de(config: &ConfigSeletor, memoria: &Memoria, item: &Item) -> i64 {
    let mut melhor = config.peso(item.categoria);
    for c in &item.tambem_em {
        melhor = melhor.max(config.peso(*c));
    }
    if memoria.posicao_recente(&item.texto).is_some() {
        melhor = melhor.max(config.peso(Categoria::Recentes));
    }
    if memoria.eh_favorito(&item.texto) {
        melhor = melhor.max(config.peso(Categoria::Favoritos));
    }
    i64::from(melhor)
}

fn pontuacao(config: &ConfigSeletor, memoria: &Memoria, c: &Candidato) -> i64 {
    let mut p = peso_de(config, memoria, &c.item) * 1000;
    if !matches!(c.item.fonte, Fonte::Unicode) {
        p += BONUS_APP * 1000;
    }
    p += i64::from(memoria.uso(&c.item.texto).min(99)) * 10;
    if memoria.eh_favorito(&c.item.texto) {
        p += 5;
    }
    if let Some(pos) = memoria.posicao_recente(&c.item.texto) {
        p += 4_i64.saturating_sub(i64::try_from(pos).unwrap_or(4)).max(0);
    }
    p + c.extra
}

/// Peso extra de um item idêntico, com os seletores iguais, ao digitado: vence os demais
/// itens da faixa `Identidade` (❤️ digitado com FE0F acha o emoji antes do ❤ textual).
const EXATO_COM_SELETORES: i64 = 1 << 40;

fn na_aba(item: &Item, aba: Categoria, memoria: &Memoria) -> bool {
    match aba {
        Categoria::Recentes => memoria.posicao_recente(&item.texto).is_some(),
        Categoria::Favoritos => memoria.eh_favorito(&item.texto),
        c => item.categoria == c || item.tambem_em.contains(&c),
    }
}

fn habilitado(config: &ConfigSeletor, item: &Item) -> bool {
    item.invisivel_ou_combinante
        || config.habilita(item.categoria)
        || item.tambem_em.iter().any(|c| config.habilita(*c))
}

/// Busca em todas as abas habilitadas. Consulta vazia devolve lista vazia (a interface mostra
/// então a aba ativa: veja [`itens_da_aba`]).
///
/// A consulta nunca é guardada: a função não toca a memória.
#[must_use]
pub fn buscar(
    indice: &Indice,
    consulta: &str,
    config: &ConfigSeletor,
    memoria: &Memoria,
) -> Vec<Resultado> {
    buscar_em(indice, consulta, config, memoria, None)
}

/// Como [`buscar`], mas restrita à aba `aba` (o filtro dedicado pela aba ativa). `None` pesquisa
/// todas as habilitadas.
#[must_use]
pub fn buscar_em(
    indice: &Indice,
    consulta: &str,
    config: &ConfigSeletor,
    memoria: &Memoria,
    aba: Option<Categoria>,
) -> Vec<Resultado> {
    let bruta = consulta.trim();
    if bruta.is_empty() {
        return Vec::new();
    }
    let q = Consulta::nova(bruta);
    let codigo = parse_codigos(bruta);
    let apps = itens_dos_provedores(config);
    let permitido = |item: &Item| match aba {
        Some(a) => na_aba(item, a, memoria),
        None => habilitado(config, item),
    };

    let mut achados: Vec<Candidato> = Vec::new();
    let mut vistos = vec![false; indice.len()];

    // Degrau 1: identidade, por código e por literal.
    let mut identicos: Vec<(u32, Arc<Item>, i64)> = Vec::new();
    if let Some((cps, parcial)) = &codigo {
        // U+05D (menos de quatro dígitos) só lista por prefixo; não é o escalar U+005D.
        if let Some(i) = (!*parcial).then(|| indice.por_codigos(cps)).flatten() {
            let pos = indice.itens().iter().position(|x| Arc::ptr_eq(x, &i));
            identicos.push((pos.map_or(u32::MAX, |p| p as u32), i, 0));
        }
        if *parcial || cps.len() == 1 {
            // prefixo de código: U+05, U+05D, U+2135 (dígitos que começam outros códigos)
            let digitos = bruta.to_ascii_uppercase();
            let digitos = digitos
                .trim_start_matches("U+")
                .trim_start_matches("0X")
                .to_owned();
            for (n, it) in indice.itens().iter().enumerate() {
                if it.codigos.len() == 1
                    && it.codigos[0] != cps[0]
                    && format!("{:04X}", it.codigos[0]).starts_with(&digitos)
                    && permitido(it)
                {
                    achados.push(Candidato {
                        item: it.clone(),
                        faixa: Faixa::Prefixo,
                        extra: 0,
                        ordem: n as u64,
                    });
                    vistos[n] = true;
                }
            }
        }
    }
    let nfc: String = bruta.nfc().collect();
    for variante in [bruta, nfc.as_str()] {
        if !eh_grafema_unico(variante) {
            continue;
        }
        for (pos, it) in indice.itens_do_texto(variante) {
            let exato = if it.texto == variante {
                EXATO_COM_SELETORES
            } else {
                0
            };
            if !identicos.iter().any(|(p, _, _)| *p == pos) {
                identicos.push((pos, it, exato));
            }
        }
        if variante.chars().count() == 1
            && let Some(cp) = variante.chars().next()
            && let Some(it) = indice.por_codigo(u32::from(cp))
            && !identicos.iter().any(|(_, i, _)| i.texto == it.texto)
        {
            identicos.push((u32::MAX, it, EXATO_COM_SELETORES));
        }
    }
    for (pos, item, extra) in identicos {
        if pos != u32::MAX {
            vistos[pos as usize] = true;
            achados.retain(|c| c.ordem != u64::from(pos));
        }
        if permitido(&item) || aba.is_none() {
            achados.push(Candidato {
                item,
                faixa: Faixa::Identidade,
                extra,
                ordem: u64::from(pos),
            });
        }
    }

    // Degraus 2 a 4 no índice.
    let mut parciais = 0usize;
    for (n, it) in indice.itens().iter().enumerate() {
        if vistos[n] || !permitido(it) {
            continue;
        }
        if let Some(f) = q.faixa_textual(indice.busca_de(n), false) {
            achados.push(Candidato {
                item: it.clone(),
                faixa: f,
                extra: 0,
                ordem: n as u64,
            });
            parciais += 1;
        }
    }
    // Itens do app: mesmos degraus.
    let base_app = 1_u64 << 40;
    let buscas_app: Vec<Busca> = apps.iter().map(|i| Busca::de_item(i)).collect();
    for (n, (it, b)) in apps.iter().zip(&buscas_app).enumerate() {
        let ok = match aba {
            Some(a) => na_aba(it, a, memoria),
            None => true,
        };
        if !ok {
            continue;
        }
        let ident = it.texto == bruta;
        let faixa = if ident {
            Some(Faixa::Identidade)
        } else {
            q.faixa_textual(b, false)
        };
        if let Some(f) = faixa {
            achados.push(Candidato {
                item: it.clone(),
                faixa: f,
                extra: if ident { EXATO_COM_SELETORES } else { 0 },
                ordem: base_app + n as u64,
            });
            parciais += 1;
        }
    }
    // Degrau 5: aproximação, só se os anteriores acharam pouco.
    if parciais < MINIMO_ANTES_DA_APROXIMACAO && !q.norm.is_empty() && codigo.is_none() {
        let ja: std::collections::HashSet<u64> = achados.iter().map(|c| c.ordem).collect();
        let conhecidas = q.palavras_conhecidas(
            (0..indice.len())
                .map(|n| indice.busca_de(n))
                .chain(buscas_app.iter()),
        );
        for (n, it) in indice.itens().iter().enumerate() {
            if ja.contains(&(n as u64)) || it.invisivel_ou_combinante || !permitido(it) {
                continue;
            }
            if q.aproxima(indice.busca_de(n), &conhecidas) {
                achados.push(Candidato {
                    item: it.clone(),
                    faixa: Faixa::Aproximacao,
                    extra: 0,
                    ordem: n as u64,
                });
            }
        }
        for (n, (it, b)) in apps.iter().zip(&buscas_app).enumerate() {
            let ordem = base_app + n as u64;
            if !ja.contains(&ordem) && q.aproxima(b, &conhecidas) {
                achados.push(Candidato {
                    item: it.clone(),
                    faixa: Faixa::Aproximacao,
                    extra: 0,
                    ordem,
                });
            }
        }
    }
    let _ = q.bruta;

    let mut resultados: Vec<(u64, Resultado)> = achados
        .into_iter()
        .map(|c| {
            let p = pontuacao(config, memoria, &c);
            let inserivel = !c.item.invisivel_ou_combinante || config.aceita_invisiveis;
            (
                c.ordem,
                Resultado {
                    item: c.item,
                    faixa: c.faixa,
                    pontuacao: p,
                    inserivel,
                },
            )
        })
        .collect();
    resultados.sort_by(|(oa, a), (ob, b)| {
        a.faixa
            .cmp(&b.faixa)
            .then(b.pontuacao.cmp(&a.pontuacao))
            .then(oa.cmp(ob))
            .then_with(|| a.item.texto.cmp(&b.item.texto))
    });
    resultados.truncate(MAX_RESULTADOS);
    resultados.into_iter().map(|(_, r)| r).collect()
}

/// Os itens a mostrar numa aba sem consulta: os recentes e favoritos da memória (resolvidos no
/// índice e nos provedores), ou os itens da categoria seguidos dos do app nela.
#[must_use]
pub fn itens_da_aba(
    indice: &Indice,
    config: &ConfigSeletor,
    memoria: &Memoria,
    aba: Categoria,
) -> Vec<Arc<Item>> {
    let apps = itens_dos_provedores(config);
    let resolver = |texto: &str| -> Option<Arc<Item>> {
        indice
            .por_texto(texto)
            .or_else(|| apps.iter().find(|i| i.texto == texto).cloned())
            .or_else(|| {
                let mut cs = texto.chars();
                match (cs.next(), cs.next()) {
                    (Some(c), None) => indice.por_codigo(u32::from(c)),
                    _ => None,
                }
            })
    };
    match aba {
        Categoria::Recentes => memoria
            .recentes()
            .iter()
            .filter_map(|t| resolver(t))
            .collect(),
        Categoria::Favoritos => memoria
            .favoritos()
            .iter()
            .filter_map(|t| resolver(t))
            .collect(),
        c => {
            let mut v: Vec<Arc<Item>> = apps
                .iter()
                .filter(|i| na_aba(i, c, memoria))
                .cloned()
                .collect();
            v.extend(indice.da_categoria(c));
            v
        }
    }
}

/// Verdadeiro se os dois textos são o mesmo sem contar seletores de apresentação.
#[must_use]
pub fn mesmo_texto_base(a: &str, b: &str) -> bool {
    sem_seletores(a) == sem_seletores(b)
}
