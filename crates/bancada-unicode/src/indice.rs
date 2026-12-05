//! O índice offline: carga do arquivo embutido, consultas por texto, código e nome.

use crate::categoria::{Apresentacao, Categoria};
use crate::escritas::nome_pt_da_escrita;
use crate::item::{Fonte, Item};
use crate::normalizar::{normalizar, palavras};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, OnceLock};

static DADOS: &[u8] = include_bytes!("../dados/indice.tsv.z");
static EMBUTIDO: OnceLock<Indice> = OnceLock::new();

/// As versões das fontes do índice embutido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Versao {
    /// Versão do UCD (`16.0.0`).
    pub unicode: String,
    /// Versão dos dados emoji (`16.0`).
    pub emoji: String,
    /// Versão do CLDR das anotações (`49.0.0`).
    pub cldr: String,
}

/// Por que um índice não carregou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroIndice {
    /// O deflate está corrompido.
    Descompressao(String),
    /// O texto não é UTF-8.
    Utf8,
    /// A primeira linha não é o cabeçalho esperado.
    Cabecalho,
    /// Uma linha não segue o formato.
    Linha(usize),
}

impl fmt::Display for ErroIndice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroIndice::Descompressao(e) => write!(f, "índice Unicode corrompido: {e}"),
            ErroIndice::Utf8 => write!(f, "índice Unicode não é UTF-8"),
            ErroIndice::Cabecalho => write!(f, "cabeçalho do índice Unicode desconhecido"),
            ErroIndice::Linha(n) => write!(f, "linha {n} do índice Unicode inválida"),
        }
    }
}

impl std::error::Error for ErroIndice {}

/// O que a busca por nome ou código encontrou.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resolucao {
    /// Item do seletor.
    Disponivel(Arc<Item>),
    /// Escalar Unicode válido (`char`), mas fora do seletor: controle, reservado, ou sequência
    /// fora do índice.
    ValidoIndisponivel(Vec<u32>),
    /// Não é um escalar (substituto, fora de U+10FFFF) nem um nome conhecido.
    Invalido,
}

/// Dados normalizados de um item para a busca.
#[derive(Debug, Clone)]
pub(crate) struct Busca {
    /// Nome, nomes localizados e aliases, normalizados (para igualdade e prefixo).
    pub exatos: Vec<String>,
    /// ` palavra palavra ... ` de tudo que o item tem (para termos e aproximação).
    pub termos: String,
}

impl Busca {
    pub(crate) fn de_item(item: &Item) -> Self {
        let mut exatos = Vec::with_capacity(3 + item.aliases.len());
        let mut push = |s: &str| {
            let n = normalizar(s);
            if !n.is_empty() && !exatos.contains(&n) {
                exatos.push(n);
            }
        };
        push(&item.nome);
        if let Some(n) = &item.nome_pt {
            push(n);
        }
        if let Some(n) = &item.nome_en {
            push(n);
        }
        for a in &item.aliases {
            push(a);
        }
        let mut todas: Vec<String> = Vec::new();
        for e in &exatos {
            todas.extend(palavras(e).map(str::to_owned));
        }
        let extras = item
            .palavras_chave
            .iter()
            .map(String::as_str)
            .chain([item.bloco.as_str(), item.escrita.as_str(), &item.grupo])
            .chain(nome_pt_da_escrita(&item.escrita));
        for e in extras {
            let n = normalizar(&e.replace(['/', '&', '_'], " "));
            todas.extend(palavras(&n).map(str::to_owned));
        }
        todas.sort_unstable();
        todas.dedup();
        let mut termos =
            String::with_capacity(todas.iter().map(|p| p.len() + 1).sum::<usize>() + 1);
        termos.push(' ');
        for p in todas {
            termos.push_str(&p);
            termos.push(' ');
        }
        Self { exatos, termos }
    }
}

#[derive(Debug, Clone)]
struct FaixaAlgoritmica {
    ini: u32,
    fim: u32,
    prefixo: String,
    bloco: String,
    escrita: String,
}

/// O índice de itens Unicode. Imutável depois de carregado; use [`Indice::embutido`].
#[derive(Debug)]
pub struct Indice {
    versao: Versao,
    itens: Vec<Arc<Item>>,
    buscas: Vec<Busca>,
    faixas: Vec<FaixaAlgoritmica>,
    /// Texto exato (com seletores) -> posição.
    por_texto: HashMap<String, u32>,
    /// Texto sem seletores de apresentação -> posições (textual antes do emoji).
    por_texto_base: HashMap<String, Vec<u32>>,
    por_nome: HashMap<String, Vec<u32>>,
}

/// Tira os seletores de variação de apresentação (FE0E e FE0F).
pub(crate) fn sem_seletores(s: &str) -> String {
    s.chars()
        .filter(|c| *c != '\u{FE0E}' && *c != '\u{FE0F}')
        .collect()
}

fn nome_hangul(cp: u32) -> String {
    const L: [&str; 19] = [
        "G", "GG", "N", "D", "DD", "R", "M", "B", "BB", "S", "SS", "", "J", "JJ", "C", "K", "T",
        "P", "H",
    ];
    const V: [&str; 21] = [
        "A", "AE", "YA", "YAE", "EO", "E", "YEO", "YE", "O", "WA", "WAE", "OE", "YO", "U", "WEO",
        "WE", "WI", "YU", "EU", "YI", "I",
    ];
    const T: [&str; 28] = [
        "", "G", "GG", "GS", "N", "NJ", "NH", "D", "L", "LG", "LM", "LB", "LS", "LT", "LP", "LH",
        "M", "B", "BS", "S", "SS", "NG", "J", "C", "K", "T", "P", "H",
    ];
    let s = (cp - 0xAC00) as usize;
    format!(
        "HANGUL SYLLABLE {}{}{}",
        L[s / 588],
        V[(s % 588) / 28],
        T[s % 28]
    )
}

impl Indice {
    /// O índice embutido no binário, carregado na primeira chamada (carga preguiçosa).
    ///
    /// A primeira chamada leva algumas dezenas de milissegundos; chame [`Indice::aquecer`] numa
    /// thread de fundo para não pagá-las no quadro de abertura.
    #[must_use]
    pub fn embutido() -> &'static Indice {
        EMBUTIDO.get_or_init(|| {
            Indice::de_deflate(DADOS).expect("índice embutido válido (garantido pelos testes)")
        })
    }

    /// Se o índice embutido já foi carregado.
    #[must_use]
    pub fn embutido_pronto() -> bool {
        EMBUTIDO.get().is_some()
    }

    /// Carrega o índice embutido, se ainda não estiver carregado.
    pub fn aquecer() {
        let _ = Self::embutido();
    }

    /// Tamanho do arquivo embutido, comprimido, em bytes.
    #[must_use]
    pub fn tamanho_embutido() -> usize {
        DADOS.len()
    }

    /// Carrega de bytes em deflate cru (o formato de `dados/indice.tsv.z`).
    ///
    /// # Errors
    /// Se o deflate ou o formato estiverem inválidos.
    pub fn de_deflate(bytes: &[u8]) -> Result<Self, ErroIndice> {
        let bruto = miniz_oxide::inflate::decompress_to_vec(bytes)
            .map_err(|e| ErroIndice::Descompressao(format!("{e:?}")))?;
        let texto = std::str::from_utf8(&bruto).map_err(|_| ErroIndice::Utf8)?;
        Self::de_tsv(texto)
    }

    /// Carrega do TSV já expandido (formato descrito em `scripts/gerar-indice.py`).
    ///
    /// # Errors
    /// Se o cabeçalho ou alguma linha não seguirem o formato.
    pub fn de_tsv(texto: &str) -> Result<Self, ErroIndice> {
        let mut linhas = texto.lines();
        let cab: Vec<&str> = linhas
            .next()
            .ok_or(ErroIndice::Cabecalho)?
            .split('\t')
            .collect();
        if cab.len() < 5 || cab[0] != "#bancada-unicode-indice" || cab[1] != "1" {
            return Err(ErroIndice::Cabecalho);
        }
        let valor = |s: &str| s.split_once('=').map_or("", |(_, v)| v).to_owned();
        let versao = Versao {
            unicode: valor(cab[2]),
            emoji: valor(cab[3]),
            cldr: valor(cab[4]),
        };

        let mut itens: Vec<Arc<Item>> = Vec::with_capacity(41_000);
        let mut faixas = Vec::new();
        for (n, linha) in linhas.enumerate() {
            let n = n + 2;
            let c: Vec<&str> = linha.split('\t').collect();
            match c.first().copied() {
                Some("R") if c.len() >= 6 => {
                    let ini = u32::from_str_radix(c[1], 16).map_err(|_| ErroIndice::Linha(n))?;
                    let fim = u32::from_str_radix(c[2], 16).map_err(|_| ErroIndice::Linha(n))?;
                    faixas.push(FaixaAlgoritmica {
                        ini,
                        fim,
                        prefixo: c[3].to_owned(),
                        bloco: c[4].to_owned(),
                        escrita: c[5].to_owned(),
                    });
                }
                Some("I") if c.len() >= 14 => {
                    itens.push(Arc::new(item_da_linha(&c).ok_or(ErroIndice::Linha(n))?));
                }
                _ if linha.is_empty() => {}
                _ => return Err(ErroIndice::Linha(n)),
            }
        }
        Ok(Self::montar(versao, itens, faixas))
    }

    fn montar(versao: Versao, itens: Vec<Arc<Item>>, faixas: Vec<FaixaAlgoritmica>) -> Self {
        let buscas: Vec<Busca> = itens.iter().map(|i| Busca::de_item(i)).collect();
        let mut por_texto = HashMap::with_capacity(itens.len());
        let mut por_texto_base: HashMap<String, Vec<u32>> = HashMap::with_capacity(itens.len());
        let mut por_nome: HashMap<String, Vec<u32>> = HashMap::with_capacity(itens.len());
        for (i, it) in itens.iter().enumerate() {
            let i = i as u32;
            por_texto.entry(it.texto.clone()).or_insert(i);
            por_texto_base
                .entry(sem_seletores(&it.texto))
                .or_default()
                .push(i);
            por_nome
                .entry(it.nome.to_ascii_uppercase())
                .or_default()
                .push(i);
        }
        Self {
            versao,
            itens,
            buscas,
            faixas,
            por_texto,
            por_texto_base,
            por_nome,
        }
    }

    /// As versões das fontes.
    #[must_use]
    pub fn versao(&self) -> &Versao {
        &self.versao
    }

    /// Quantos itens individuais (fora as faixas algorítmicas de CJK, Tangut e Hangul).
    #[must_use]
    pub fn len(&self) -> usize {
        self.itens.len()
    }

    /// Se não há itens.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.itens.is_empty()
    }

    /// Todos os itens, na ordem estável do índice (caracteres por código, depois os emojis na
    /// ordem do Unicode).
    #[must_use]
    pub fn itens(&self) -> &[Arc<Item>] {
        &self.itens
    }

    pub(crate) fn busca_de(&self, i: usize) -> &Busca {
        &self.buscas[i]
    }

    /// Os itens de uma categoria (principal ou secundária), na ordem do índice.
    #[must_use]
    pub fn da_categoria(&self, c: Categoria) -> Vec<Arc<Item>> {
        self.itens
            .iter()
            .filter(|i| i.categoria == c || i.tambem_em.contains(&c))
            .cloned()
            .collect()
    }

    /// O item cujo texto é exatamente `texto` (com os seletores de apresentação).
    #[must_use]
    pub fn por_texto(&self, texto: &str) -> Option<Arc<Item>> {
        self.por_texto
            .get(texto)
            .map(|i| self.itens[*i as usize].clone())
    }

    /// Posições dos itens cujo texto, sem seletores, é `texto` sem seletores.
    pub(crate) fn posicoes_do_texto_base(&self, texto: &str) -> &[u32] {
        self.por_texto_base
            .get(&sem_seletores(texto))
            .map_or(&[], Vec::as_slice)
    }

    /// Itens com o texto de `texto` (`❤` e `❤️` dão ambos), ou o item sintético de um escalar
    /// de faixa algorítmica (CJK, Hangul).
    pub(crate) fn itens_do_texto(&self, texto: &str) -> Vec<(u32, Arc<Item>)> {
        self.posicoes_do_texto_base(texto)
            .iter()
            .map(|i| (*i, self.itens[*i as usize].clone()))
            .collect()
    }

    /// O item para um escalar: do índice, ou sintetizado para faixas de nome algorítmico
    /// (ideogramas CJK, Tangut, sílabas Hangul).
    #[must_use]
    pub fn por_codigo(&self, cp: u32) -> Option<Arc<Item>> {
        self.por_codigos(&[cp])
    }

    /// O item para a sequência de códigos.
    #[must_use]
    pub fn por_codigos(&self, cps: &[u32]) -> Option<Arc<Item>> {
        let texto: String = cps
            .iter()
            .map(|c| char::from_u32(*c))
            .collect::<Option<_>>()?;
        if let Some(i) = self.por_texto(&texto) {
            return Some(i);
        }
        if let [cp] = cps {
            return self.sintetico(*cp);
        }
        None
    }

    fn sintetico(&self, cp: u32) -> Option<Arc<Item>> {
        let f = self.faixas.iter().find(|f| (f.ini..=f.fim).contains(&cp))?;
        let nome = if f.prefixo == "HANGUL SYLLABLE" {
            nome_hangul(cp)
        } else {
            format!("{}-{cp:04X}", f.prefixo)
        };
        Some(Arc::new(Item {
            texto: char::from_u32(cp)?.to_string(),
            codigos: vec![cp],
            nome,
            nome_pt: None,
            nome_en: None,
            categoria: Categoria::Escritas,
            tambem_em: Vec::new(),
            bloco: f.bloco.clone(),
            escrita: f.escrita.clone(),
            grupo: String::new(),
            aliases: Vec::new(),
            palavras_chave: Vec::new(),
            eh_emoji: false,
            apresentacao: Apresentacao::Neutra,
            invisivel_ou_combinante: false,
            invisivel: false,
            combinante: false,
            fonte: Fonte::Unicode,
        }))
    }

    /// Se o escalar é um item do seletor (índice ou faixa algorítmica).
    #[must_use]
    pub fn disponivel_no_seletor(&self, cp: u32) -> bool {
        self.por_codigo(cp).is_some()
    }

    /// Resolve nome oficial exato, ou código (`U+05D0`, `U+1F468 U+200D U+1F469`), ou o literal.
    /// Distingue um escalar válido de um item disponível no seletor.
    #[must_use]
    pub fn resolver(&self, entrada: &str) -> Resolucao {
        let e = entrada.trim();
        if let Some(cps) = crate::busca::parse_codigos(e).map(|(c, _)| c) {
            return self.resolver_codigos(&cps);
        }
        if let Some(pos) = self.por_nome.get(&e.to_ascii_uppercase())
            && let Some(i) = pos.first()
        {
            return Resolucao::Disponivel(self.itens[*i as usize].clone());
        }
        let cps: Vec<u32> = e.chars().map(u32::from).collect();
        if cps.is_empty() {
            return Resolucao::Invalido;
        }
        self.resolver_codigos(&cps)
    }

    fn resolver_codigos(&self, cps: &[u32]) -> Resolucao {
        if cps.is_empty() || !cps.iter().all(|c| escalar_valido(*c)) {
            return Resolucao::Invalido;
        }
        match self.por_codigos(cps) {
            Some(i) => Resolucao::Disponivel(i),
            None => Resolucao::ValidoIndisponivel(cps.to_vec()),
        }
    }
}

/// `true` se `cp` é um valor escalar Unicode (até U+10FFFF, fora dos substitutos). Não diz se
/// está atribuído nem se o seletor o oferece: veja [`Indice::disponivel_no_seletor`].
#[must_use]
pub fn escalar_valido(cp: u32) -> bool {
    char::from_u32(cp).is_some()
}

/// Atalho para [`Indice::disponivel_no_seletor`].
#[must_use]
pub fn disponivel_no_seletor(indice: &Indice, cp: u32) -> bool {
    indice.disponivel_no_seletor(cp)
}

fn lista(s: &str, sep: char) -> Vec<String> {
    s.split(sep)
        .filter(|p| !p.is_empty())
        .map(str::to_owned)
        .collect()
}

fn item_da_linha(c: &[&str]) -> Option<Item> {
    let codigos: Vec<u32> = c[1]
        .split(' ')
        .map(|h| u32::from_str_radix(h, 16).ok())
        .collect::<Option<_>>()?;
    let texto: String = codigos
        .iter()
        .map(|x| char::from_u32(*x))
        .collect::<Option<_>>()?;
    let flags = c[7];
    let tem = |f: char| flags.contains(f);
    let nome = c[2].to_owned();
    let nao_vazio = |s: &str| (!s.is_empty()).then(|| s.to_owned());
    let nome_en = nao_vazio(c[12]).filter(|n| !n.eq_ignore_ascii_case(&nome));
    let apresentacao = if tem('j') {
        Apresentacao::Emoji
    } else if tem('t') {
        Apresentacao::Texto
    } else {
        Apresentacao::Neutra
    };
    let mut palavras_chave = lista(c[9], '|');
    for p in lista(c[10], '|') {
        if !palavras_chave.contains(&p) {
            palavras_chave.push(p);
        }
    }
    Some(Item {
        texto,
        codigos,
        nome,
        nome_pt: nao_vazio(c[11]),
        nome_en,
        categoria: Categoria::de_id(c[3])?,
        tambem_em: lista(c[4], ',')
            .iter()
            .filter_map(|i| Categoria::de_id(i))
            .collect(),
        bloco: c[5].to_owned(),
        escrita: c[6].to_owned(),
        grupo: c[13].to_owned(),
        aliases: lista(c[8], '|'),
        palavras_chave,
        eh_emoji: tem('e'),
        apresentacao,
        invisivel_ou_combinante: tem('i') || tem('c'),
        invisivel: tem('i'),
        combinante: tem('c'),
        fonte: Fonte::Unicode,
    })
}
