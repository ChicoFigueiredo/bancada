//! Notificações empilháveis: o modelo puro (sem desenho). Pilhas por Assunto, Repetição,
//! Expiração com relógio injetado, Leque e a disposição em retângulos calculados. O desenho
//! fica em [`vista`]; o texto da regra do KWin para a Âncora Monitor, em [`kwin`].
//!
//! O app emite com [`notificar`] (só precisa do `egui::Context`, como [`crate::pedir`]) e recebe
//! a [`Resposta`] em [`crate::AppCasca::ao_responder_notificacao`].

pub mod kwin;
pub(crate) mod vista;

pub use vista::cor_do_tom;

use crate::acoes::IdAcao;
use crate::app::Tom;
use crate::navegacao::Rota;
use egui::{Rect, pos2, vec2};

/// Largura de uma Notificação (reduzida se a área for estreita).
pub const LARGURA: f32 = 340.0;
/// Respiro entre as Pilhas e a borda da área.
pub const MARGEM: f32 = 12.0;
/// Vão entre duas Pilhas.
pub const VAO: f32 = 8.0;
/// Altura da parte visível de cada tirinha atrás da folha da frente.
pub const ALTURA_TIRA: f32 = 6.0;
/// Quanto cada tirinha encolhe de cada lado em relação à anterior.
pub const RECUO_TIRA: f32 = 3.0;
/// Quantas folhas anteriores aparecem como tirinhas.
pub const MAX_TIRAS: usize = 7;
/// Quantas Pilhas aparecem; as mais antigas viram a linha "+N assuntos".
pub const MAX_PILHAS: usize = 4;
/// Altura da linha "+N assuntos".
pub const ALTURA_MAIS: f32 = 28.0;
/// Altura do cabeçalho do Leque (nome do Assunto e "Dispensar tudo").
pub const ALTURA_CABECALHO_LEQUE: f32 = 28.0;
/// Vão entre as folhas do Leque.
pub const VAO_LEQUE: f32 = 6.0;
/// Respiro interno de uma folha.
pub const RESPIRO: f32 = 10.0;
/// Altura da linha do app (ícone, nome, contador, ✕).
pub const ALTURA_CABECALHO_FOLHA: f32 = 20.0;
/// Quantas linhas do texto de uma folha aparecem antes do "Mostrar mais".
pub const LINHAS_RECORTE: usize = 3;
/// Altura da linha "Mostrar mais" / "Mostrar menos" de uma folha.
pub const ALTURA_LINK_TEXTO: f32 = 16.0;
/// Altura de um Botão da Notificação.
pub const ALTURA_BOTAO: f32 = 24.0;
/// Vão entre elementos dentro da folha.
pub const VAO_INTERNO: f32 = 6.0;
/// Tamanho da janela do Monitor (a regra do KWin posiciona este tamanho fixo).
pub const TAMANHO_MONITOR: (f32, f32) = (LARGURA + 2.0 * MARGEM, 560.0);

/// Expiração padrão, em segundos.
pub const EXPIRACAO_PADRAO_S: f32 = 6.0;
/// As opções do menu de Expiração, em segundos.
pub const EXPIRACOES_S: [u32; 4] = [4, 6, 10, 20];

/// Onde as Pilhas aparecem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ancora {
    /// No canto inferior direito da área da janela, por cima de tudo.
    #[default]
    Janela,
    /// No canto inferior direito do monitor, numa janela própria sempre por cima.
    Monitor,
}

/// Só Info, Sucesso e Neutro somem sozinhos; Aviso e Perigo ficam até Dispensar.
pub fn expira(tom: Tom) -> bool {
    matches!(tom, Tom::Neutro | Tom::Info | Tom::Sucesso)
}

/// O que acontece quando o Botão da Notificação é clicado, além da [`Resposta`].
#[derive(Debug, Clone, PartialEq)]
pub enum DestinoBotao {
    /// Só a Resposta ao app.
    Nenhum,
    /// Executa uma Ação da lista única, como se viesse do Ribbon.
    Acao(IdAcao),
    /// Abre a URL no navegador.
    LinkExterno(String),
    /// Abre uma página do app no centro.
    LinkRota(Rota),
}

/// Escolha clicável dentro de uma Notificação.
#[derive(Debug, Clone, PartialEq)]
pub struct BotaoNotificacao {
    /// Id dado pelo app; vem na [`Resposta`]. Nos links é a própria URL ou rota.
    pub id: String,
    pub rotulo: String,
    pub destino: DestinoBotao,
}

/// Uma Notificação a emitir.
#[derive(Debug, Clone, PartialEq)]
pub struct Notificacao {
    pub assunto: String,
    pub tom: Tom,
    pub texto: String,
    pub botoes: Vec<BotaoNotificacao>,
}

impl Notificacao {
    pub fn nova(assunto: impl Into<String>, tom: Tom, texto: impl Into<String>) -> Self {
        Self {
            assunto: assunto.into(),
            tom,
            texto: texto.into(),
            botoes: Vec::new(),
        }
    }

    /// Acrescenta um Botão da Notificação; o clique chega como [`TipoResposta::Botao`].
    pub fn botao(mut self, id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        self.botoes.push(BotaoNotificacao {
            id: id.into(),
            rotulo: rotulo.into(),
            destino: DestinoBotao::Nenhum,
        });
        self
    }

    /// Faz o último Botão acrescentado também executar uma Ação da lista única.
    pub fn acao(mut self, id_acao: impl Into<IdAcao>) -> Self {
        if let Some(b) = self.botoes.last_mut() {
            b.destino = DestinoBotao::Acao(id_acao.into());
        }
        self
    }

    /// Botão que abre uma URL no navegador (o id da Resposta é a própria URL).
    pub fn link_externo(mut self, rotulo: impl Into<String>, url: impl Into<String>) -> Self {
        let url = url.into();
        self.botoes.push(BotaoNotificacao {
            id: url.clone(),
            rotulo: rotulo.into(),
            destino: DestinoBotao::LinkExterno(url),
        });
        self
    }

    /// Botão que abre uma página do app (o id da Resposta é o texto da rota).
    pub fn link_rota(mut self, rotulo: impl Into<String>, rota: impl Into<Rota>) -> Self {
        let rota = rota.into();
        self.botoes.push(BotaoNotificacao {
            id: rota.to_string(),
            rotulo: rotulo.into(),
            destino: DestinoBotao::LinkRota(rota),
        });
        self
    }

    /// É Repetição de `outra`: mesmo Assunto, Tom e texto.
    pub fn repete(&self, outra: &Notificacao) -> bool {
        self.assunto == outra.assunto && self.tom == outra.tom && self.texto == outra.texto
    }
}

/// O que a casca devolve ao app sobre uma Notificação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TipoResposta {
    /// O Botão com este id foi clicado.
    Botao(String),
    /// O usuário Dispensou (✕ ou "Dispensar tudo").
    Dispensada,
    /// A Expiração chegou ao fim.
    Expirou,
}

/// A Resposta a uma Notificação. `notificacao` é o id que [`notificar`] devolveu; numa
/// Repetição vale o da emissão mais recente que caiu na folha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resposta {
    pub notificacao: u64,
    pub tipo: TipoResposta,
}

/// Uma folha da Pilha: a Notificação, o contador de Repetição e o tempo que falta.
#[derive(Debug, Clone, PartialEq)]
pub struct Folha {
    pub id: u64,
    pub notificacao: Notificacao,
    /// Quantas vezes foi emitida (×N quando maior que 1).
    pub contagem: u32,
    /// Segundos até expirar; `None` = fica até Dispensar.
    pub restante: Option<f64>,
}

/// As Notificações de um Assunto; a última folha é a da frente.
#[derive(Debug, Clone, PartialEq)]
pub struct Pilha {
    pub assunto: String,
    pub folhas: Vec<Folha>,
}

/// Coisa clicável desenhada no último quadro (para testes e automação).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Alvo {
    /// A Pilha inteira (o clique abre o Leque).
    Pilha(String),
    /// A linha "+N assuntos" (ou "mostrar menos").
    Mais,
    /// O ✕ de uma folha.
    Dispensar(u64),
    /// Um Botão da Notificação (id da folha, posição do botão).
    Botao(u64, usize),
    /// "Dispensar tudo" do Leque (Assunto).
    DispensarTudo(String),
}

/// Um bloco na coluna, com os retângulos já calculados.
#[derive(Debug, Clone, PartialEq)]
pub enum Bloco {
    Pilha {
        assunto: String,
        /// Tirinhas mais a folha da frente.
        total: Rect,
        frente: Rect,
        /// Da mais próxima da frente para a mais distante.
        tiras: Vec<Rect>,
    },
    Leque {
        assunto: String,
        total: Rect,
        cabecalho: Rect,
        /// A área que rola (as folhas ficam dentro dela).
        rolagem: Rect,
        /// Retângulos relativos ao canto da área de rolagem, da mais antiga para a mais nova.
        folhas: Vec<(u64, Rect)>,
        altura_conteudo: f32,
    },
    Mais {
        ocultas: usize,
        expandido: bool,
        total: Rect,
    },
}

impl Bloco {
    pub fn total(&self) -> Rect {
        match self {
            Bloco::Pilha { total, .. } | Bloco::Leque { total, .. } | Bloco::Mais { total, .. } => {
                *total
            }
        }
    }
}

/// Posições dos Botões da Notificação: quebra em linhas pelo espaço disponível. Devolve, para
/// cada botão, a linha e o x (relativo ao início da linha), e quantas linhas ficaram.
pub fn quebrar_botoes(larguras: &[f32], disponivel: f32, vao: f32) -> (Vec<(usize, f32)>, usize) {
    let mut posicoes = Vec::with_capacity(larguras.len());
    let (mut linha, mut x) = (0usize, 0.0f32);
    for &l in larguras {
        if x > 0.0 && x + l > disponivel {
            linha += 1;
            x = 0.0;
        }
        posicoes.push((linha, x));
        x += l + vao;
    }
    let linhas = if larguras.is_empty() { 0 } else { linha + 1 };
    (posicoes, linhas)
}

/// Altura de uma folha, dada a altura do texto e quantas linhas de botões ela tem.
pub fn altura_da_folha(altura_texto: f32, linhas_de_botoes: usize) -> f32 {
    let mut h = 2.0 * RESPIRO + ALTURA_CABECALHO_FOLHA + VAO_INTERNO + altura_texto;
    if linhas_de_botoes > 0 {
        h += VAO_INTERNO
            + linhas_de_botoes as f32 * ALTURA_BOTAO
            + (linhas_de_botoes - 1) as f32 * VAO_INTERNO;
    }
    h
}

/// Quantas linhas do texto aparecem, dado o total que ele ocupa inteiro, e se há o link
/// "Mostrar mais" (texto recortado) ou "Mostrar menos" (texto expandido que passa do recorte).
/// Devolve `(linhas, tem_link)`.
pub fn recorte_do_texto(total_de_linhas: usize, expandido: bool) -> (usize, bool) {
    if total_de_linhas <= LINHAS_RECORTE {
        (total_de_linhas, false)
    } else if expandido {
        (total_de_linhas, true)
    } else {
        (LINHAS_RECORTE, true)
    }
}

/// O estado de todas as Notificações da janela: Pilhas, Leque, configuração.
#[derive(Debug)]
pub struct Notificacoes {
    pilhas: Vec<Pilha>,
    /// Quanto dura a Expiração, em segundos.
    expiracao_s: f32,
    ancora: Ancora,
    ultimo_tempo: Option<f64>,
    leque: Option<String>,
    mais_expandido: bool,
    /// Folhas com o texto inteiro à mostra ("Mostrar menos"). Não mexe na Expiração.
    textos_expandidos: std::collections::HashSet<u64>,
    /// Assuntos com o mouse em cima no último quadro (pausam a Expiração).
    pub(crate) sob_mouse: Vec<String>,
    /// Alvos clicáveis do último quadro.
    pub(crate) alvos: Vec<(Alvo, Rect)>,
    /// Ids das Notificações que a própria casca emitiu (a Resposta não vai ao app).
    pub(crate) proprias: Vec<(u64, PropriaDaCasca)>,
    /// A oferta da regra do KWin já foi feita nesta escolha da Âncora Monitor.
    pub(crate) regra_oferecida: bool,
    pub(crate) kwin: Box<dyn kwin::Kwin>,
}

/// Para que serve uma Notificação emitida pela própria casca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PropriaDaCasca {
    /// A oferta com o botão "Instalar regra do KWin".
    OfertaRegraKwin,
    /// Aviso de resultado, sem botão.
    Aviso,
}

impl Default for Notificacoes {
    fn default() -> Self {
        Self {
            pilhas: Vec::new(),
            expiracao_s: EXPIRACAO_PADRAO_S,
            ancora: Ancora::Janela,
            ultimo_tempo: None,
            leque: None,
            mais_expandido: false,
            textos_expandidos: std::collections::HashSet::new(),
            sob_mouse: Vec::new(),
            alvos: Vec::new(),
            proprias: Vec::new(),
            regra_oferecida: false,
            #[cfg(not(target_arch = "wasm32"))]
            kwin: Box::new(kwin::KwinDoSistema),
            #[cfg(target_arch = "wasm32")]
            kwin: Box::new(kwin::KwinNulo),
        }
    }
}

impl Notificacoes {
    pub fn ancora(&self) -> Ancora {
        self.ancora
    }

    /// Troca a Âncora. Ao sair do Monitor a próxima escolha dele oferece a regra de novo.
    pub fn definir_ancora(&mut self, ancora: Ancora) {
        if ancora != self.ancora {
            self.regra_oferecida = false;
            self.leque = None;
        }
        self.ancora = ancora;
    }

    pub fn expiracao_s(&self) -> f32 {
        self.expiracao_s
    }

    /// Duração da Expiração em segundos, entre 1 e 120 (valor inválido vale o padrão).
    pub fn definir_expiracao(&mut self, segundos: f32) {
        self.expiracao_s = if segundos.is_finite() {
            segundos.clamp(1.0, 120.0)
        } else {
            EXPIRACAO_PADRAO_S
        };
    }

    pub fn pilhas(&self) -> &[Pilha] {
        &self.pilhas
    }

    /// Quantas folhas há no total.
    pub fn total_de_folhas(&self) -> usize {
        self.pilhas.iter().map(|p| p.folhas.len()).sum()
    }

    pub fn leque_aberto(&self) -> Option<&str> {
        self.leque.as_deref()
    }

    pub fn mais_expandido(&self) -> bool {
        self.mais_expandido
    }

    /// Alvos clicáveis desenhados no último quadro, com o retângulo de cada um.
    pub fn alvos(&self) -> &[(Alvo, Rect)] {
        &self.alvos
    }

    pub fn retangulo_do_alvo(&self, alvo: &Alvo) -> Option<Rect> {
        self.alvos.iter().find(|(a, _)| a == alvo).map(|(_, r)| *r)
    }

    fn restante_inicial(&self, tom: Tom) -> Option<f64> {
        expira(tom).then(|| f64::from(self.expiracao_s))
    }

    /// Põe uma Notificação na Pilha do Assunto. Mesmo Assunto, Tom e texto de uma folha que já
    /// existe é Repetição: soma o contador, a folha volta à frente e a Expiração recomeça. A
    /// Pilha emitida por último vai para o fim (a coluna cresce para cima).
    pub fn emitir(&mut self, id: u64, n: Notificacao) {
        let restante = self.restante_inicial(n.tom);
        let mut pilha = match self.pilhas.iter().position(|p| p.assunto == n.assunto) {
            Some(i) => self.pilhas.remove(i),
            None => Pilha {
                assunto: n.assunto.clone(),
                folhas: Vec::new(),
            },
        };
        match pilha.folhas.iter().position(|f| f.notificacao.repete(&n)) {
            Some(j) => {
                let mut folha = pilha.folhas.remove(j);
                folha.id = id;
                folha.contagem += 1;
                folha.restante = restante;
                folha.notificacao = n;
                pilha.folhas.push(folha);
            }
            None => pilha.folhas.push(Folha {
                id,
                notificacao: n,
                contagem: 1,
                restante,
            }),
        }
        self.pilhas.push(pilha);
    }

    /// Avança o relógio (segundos, injetado) e devolve as Respostas `Expirou`. A Pilha para a
    /// qual `pausada` devolve `true` (mouse em cima) não gasta tempo.
    pub fn avancar(&mut self, agora: f64, pausada: impl Fn(&str) -> bool) -> Vec<Resposta> {
        let dt = self.ultimo_tempo.map_or(0.0, |u| (agora - u).max(0.0));
        self.ultimo_tempo = Some(agora);
        let mut respostas = Vec::new();
        for pilha in &mut self.pilhas {
            if pausada(&pilha.assunto) {
                continue;
            }
            pilha.folhas.retain_mut(|f| {
                let Some(r) = f.restante.as_mut() else {
                    return true;
                };
                *r -= dt;
                if *r > 0.0 {
                    return true;
                }
                respostas.push(Resposta {
                    notificacao: f.id,
                    tipo: TipoResposta::Expirou,
                });
                false
            });
        }
        self.limpar();
        respostas
    }

    /// Em quantos segundos a próxima folha expira (para pedir o repaint certo).
    pub fn proximo_vencimento(&self) -> Option<f64> {
        self.pilhas
            .iter()
            .flat_map(|p| &p.folhas)
            .filter_map(|f| f.restante)
            .min_by(|a, b| a.total_cmp(b))
    }

    /// Dispensa uma folha pelo id.
    pub fn dispensar(&mut self, id: u64) -> Option<Resposta> {
        let pilha = self
            .pilhas
            .iter_mut()
            .find(|p| p.folhas.iter().any(|f| f.id == id))?;
        pilha.folhas.retain(|f| f.id != id);
        self.limpar();
        Some(Resposta {
            notificacao: id,
            tipo: TipoResposta::Dispensada,
        })
    }

    /// Dispensa todas as folhas de um Assunto (da mais antiga para a mais nova).
    pub fn dispensar_pilha(&mut self, assunto: &str) -> Vec<Resposta> {
        let Some(i) = self.pilhas.iter().position(|p| p.assunto == assunto) else {
            return Vec::new();
        };
        let pilha = self.pilhas.remove(i);
        self.limpar();
        pilha
            .folhas
            .into_iter()
            .map(|f| Resposta {
                notificacao: f.id,
                tipo: TipoResposta::Dispensada,
            })
            .collect()
    }

    /// Clique num Botão da Notificação: a folha sai da Pilha; devolve a Resposta e o destino.
    pub fn clicar_botao(&mut self, id: u64, indice: usize) -> Option<(Resposta, DestinoBotao)> {
        let pilha = self
            .pilhas
            .iter_mut()
            .find(|p| p.folhas.iter().any(|f| f.id == id))?;
        let pos = pilha.folhas.iter().position(|f| f.id == id)?;
        let botao = pilha.folhas[pos].notificacao.botoes.get(indice)?.clone();
        pilha.folhas.remove(pos);
        self.limpar();
        Some((
            Resposta {
                notificacao: id,
                tipo: TipoResposta::Botao(botao.id),
            },
            botao.destino,
        ))
    }

    /// Abre o Leque de uma Pilha (só com mais de uma folha).
    pub fn abrir_leque(&mut self, assunto: &str) {
        if self
            .pilhas
            .iter()
            .any(|p| p.assunto == assunto && p.folhas.len() > 1)
        {
            self.leque = Some(assunto.to_owned());
        }
    }

    pub fn fechar_leque(&mut self) {
        self.leque = None;
    }

    /// Expande ou recolhe a linha "+N assuntos".
    pub fn alternar_mais(&mut self) {
        self.mais_expandido = !self.mais_expandido;
    }

    /// O texto desta folha está expandido ("Mostrar menos")?
    pub fn texto_expandido(&self, id: u64) -> bool {
        self.textos_expandidos.contains(&id)
    }

    /// Alterna "Mostrar mais" / "Mostrar menos" de uma folha. Não pausa nem reinicia a
    /// Expiração: só o mouse em cima pausa.
    pub fn alternar_texto(&mut self, id: u64) {
        if !self.textos_expandidos.remove(&id)
            && self
                .pilhas
                .iter()
                .any(|p| p.folhas.iter().any(|f| f.id == id))
        {
            self.textos_expandidos.insert(id);
        }
    }

    /// Tira Pilhas vazias e acerta o que dependia delas.
    fn limpar(&mut self) {
        self.pilhas.retain(|p| !p.folhas.is_empty());
        let vivas: Vec<u64> = self
            .pilhas
            .iter()
            .flat_map(|p| p.folhas.iter().map(|f| f.id))
            .collect();
        self.textos_expandidos.retain(|id| vivas.contains(id));
        if let Some(a) = &self.leque
            && !self.pilhas.iter().any(|p| &p.assunto == a)
        {
            self.leque = None;
        }
        if self.pilhas.len() <= MAX_PILHAS {
            self.mais_expandido = false;
        }
    }

    /// Quantas Pilhas ficam escondidas na linha "+N assuntos".
    pub fn pilhas_ocultas(&self) -> usize {
        if self.mais_expandido {
            0
        } else {
            self.pilhas.len().saturating_sub(MAX_PILHAS)
        }
    }

    /// Calcula os blocos da coluna que sobe do canto inferior direito de `area`. `altura` dá a
    /// altura de uma folha para a largura dada (quem desenha mede o texto). Os blocos vêm da
    /// Pilha mais recente (embaixo) para a mais antiga; o que não cabe na área fica de fora.
    pub fn disposicao(&self, area: Rect, altura: &dyn Fn(&Folha, f32) -> f32) -> Vec<Bloco> {
        let largura = LARGURA.min(area.width() - 2.0 * MARGEM).max(120.0);
        let x1 = area.right() - MARGEM;
        let x0 = x1 - largura;
        let topo = area.top() + MARGEM;
        let mut y = area.bottom() - MARGEM;
        let inicio = self.pilhas_ocultas();
        let mut blocos = Vec::new();

        for pilha in self.pilhas[inicio..].iter().rev() {
            let Some(frente_folha) = pilha.folhas.last() else {
                continue;
            };
            let disponivel = y - topo;
            if self.leque.as_deref() == Some(pilha.assunto.as_str()) && pilha.folhas.len() > 1 {
                let mut folhas = Vec::new();
                let mut cursor = 0.0;
                for (i, f) in pilha.folhas.iter().enumerate() {
                    if i > 0 {
                        cursor += VAO_LEQUE;
                    }
                    let h = altura(f, largura);
                    folhas.push((
                        f.id,
                        Rect::from_min_size(pos2(0.0, cursor), vec2(largura, h)),
                    ));
                    cursor += h;
                }
                let altura_conteudo = cursor;
                let h_rolagem = altura_conteudo
                    .min(disponivel - ALTURA_CABECALHO_LEQUE - VAO_LEQUE)
                    .max(0.0);
                if h_rolagem < ALTURA_BOTAO {
                    break;
                }
                let h_total = ALTURA_CABECALHO_LEQUE + VAO_LEQUE + h_rolagem;
                let total = Rect::from_min_size(pos2(x0, y - h_total), vec2(largura, h_total));
                let cabecalho =
                    Rect::from_min_size(total.min, vec2(largura, ALTURA_CABECALHO_LEQUE));
                let rolagem = Rect::from_min_max(
                    pos2(x0, cabecalho.bottom() + VAO_LEQUE),
                    pos2(x1, total.bottom()),
                );
                y = total.top() - VAO;
                blocos.push(Bloco::Leque {
                    assunto: pilha.assunto.clone(),
                    total,
                    cabecalho,
                    rolagem,
                    folhas,
                    altura_conteudo,
                });
                continue;
            }
            let h_frente = altura(frente_folha, largura);
            let n_tiras = (pilha.folhas.len() - 1).min(MAX_TIRAS);
            let h_total = h_frente + n_tiras as f32 * ALTURA_TIRA;
            if h_total > disponivel {
                break;
            }
            let total_min_y = y - h_total;
            let frente = Rect::from_min_size(
                pos2(x0, total_min_y + n_tiras as f32 * ALTURA_TIRA),
                vec2(largura, h_frente),
            );
            let tiras = (1..=n_tiras)
                .map(|j| {
                    let recuo = j as f32 * RECUO_TIRA;
                    Rect::from_min_max(
                        pos2(x0 + recuo, frente.top() - j as f32 * ALTURA_TIRA),
                        pos2(x1 - recuo, frente.top() - (j as f32 - 1.0) * ALTURA_TIRA),
                    )
                })
                .collect();
            let total = Rect::from_min_max(pos2(x0, total_min_y), pos2(x1, y));
            y = total.top() - VAO;
            blocos.push(Bloco::Pilha {
                assunto: pilha.assunto.clone(),
                total,
                frente,
                tiras,
            });
        }

        if self.pilhas.len() > MAX_PILHAS && y - ALTURA_MAIS >= topo {
            let total = Rect::from_min_size(pos2(x0, y - ALTURA_MAIS), vec2(largura, ALTURA_MAIS));
            blocos.push(Bloco::Mais {
                ocultas: self.pilhas_ocultas(),
                expandido: self.mais_expandido,
                total,
            });
        }
        blocos
    }
}

/// Fila de emissões no `Context`, atendida pela casca no fim do quadro.
#[derive(Clone, Default)]
struct Fila(Vec<(u64, Notificacao)>);

#[derive(Clone, Copy, Default)]
struct Contador(u64);

fn id_fila() -> egui::Id {
    egui::Id::new("bancada-casca.notificacoes.fila")
}

fn id_contador() -> egui::Id {
    egui::Id::new("bancada-casca.notificacoes.contador")
}

/// Emite uma Notificação (de qualquer lugar do desenho, só com o `egui::Context`). Devolve o id
/// que vem na [`Resposta`].
///
/// ```no_run
/// # use bancada_casca::{Notificacao, Tom, notificar, egui};
/// # fn exemplo(ctx: &egui::Context) {
/// let id = notificar(
///     ctx,
///     Notificacao::nova("Varredura", Tom::Sucesso, "Biblioteca verificada")
///         .botao("ver", "Ver")
///         .link_rota("Abrir relatório", "relatorio:ultimo"),
/// );
/// # let _ = id;
/// # }
/// ```
pub fn notificar(ctx: &egui::Context, notificacao: Notificacao) -> u64 {
    let id = ctx.data_mut(|d| {
        let c = d.get_temp_mut_or_default::<Contador>(id_contador());
        c.0 += 1;
        c.0
    });
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Fila>(id_fila())
            .0
            .push((id, notificacao));
    });
    ctx.request_repaint();
    id
}

pub(crate) fn drenar(ctx: &egui::Context) -> Vec<(u64, Notificacao)> {
    ctx.data_mut(|d| std::mem::take(&mut d.get_temp_mut_or_default::<Fila>(id_fila()).0))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn n(assunto: &str, tom: Tom, texto: &str) -> Notificacao {
        Notificacao::nova(assunto, tom, texto)
    }

    fn area() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 800.0))
    }

    fn fixa(_: &Folha, _: f32) -> f32 {
        60.0
    }

    #[test]
    fn expiracao_por_tom() {
        assert!(expira(Tom::Neutro) && expira(Tom::Info) && expira(Tom::Sucesso));
        assert!(!expira(Tom::Aviso) && !expira(Tom::Perigo));
    }

    #[test]
    fn mesmo_assunto_empilha_com_a_mais_nova_na_frente() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("Agente", Tom::Info, "a"));
        m.emitir(2, n("Agente", Tom::Info, "b"));
        m.emitir(3, n("Varredura", Tom::Info, "c"));
        assert_eq!(m.pilhas().len(), 2);
        let agente = m.pilhas().iter().find(|p| p.assunto == "Agente").unwrap();
        assert_eq!(
            agente.folhas.iter().map(|f| f.id).collect::<Vec<_>>(),
            [1, 2]
        );
        // A Pilha emitida por último fica no fim (embaixo na tela).
        assert_eq!(m.pilhas().last().unwrap().assunto, "Varredura");
    }

    #[test]
    fn repeticao_soma_contador_volta_a_frente_e_reinicia_a_expiracao() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("Agente", Tom::Info, "igual"));
        m.emitir(2, n("Agente", Tom::Info, "outra"));
        let _ = m.avancar(0.0, |_| false);
        let _ = m.avancar(4.0, |_| false);
        m.emitir(3, n("Agente", Tom::Info, "igual"));
        let p = &m.pilhas()[0];
        assert_eq!(p.folhas.len(), 2, "não vira folha nova");
        let frente = p.folhas.last().unwrap();
        assert_eq!(frente.notificacao.texto, "igual");
        assert_eq!(frente.contagem, 2);
        assert_eq!(frente.id, 3);
        assert_eq!(frente.restante, Some(6.0), "Expiração recomeça");
        // Tom ou texto diferentes não são Repetição.
        m.emitir(4, n("Agente", Tom::Aviso, "igual"));
        assert_eq!(m.pilhas()[0].folhas.len(), 3);
    }

    #[test]
    fn expira_info_mas_nao_aviso_nem_perigo() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Info, "i"));
        m.emitir(2, n("B", Tom::Sucesso, "s"));
        m.emitir(3, n("C", Tom::Aviso, "a"));
        m.emitir(4, n("D", Tom::Perigo, "p"));
        m.emitir(5, n("E", Tom::Neutro, "n"));
        assert!(m.avancar(0.0, |_| false).is_empty());
        assert!(m.avancar(5.9, |_| false).is_empty());
        let mut ids: Vec<u64> = m
            .avancar(6.1, |_| false)
            .into_iter()
            .map(|r| {
                assert_eq!(r.tipo, TipoResposta::Expirou);
                r.notificacao
            })
            .collect();
        ids.sort();
        assert_eq!(ids, [1, 2, 5]);
        assert!(m.avancar(1000.0, |_| false).is_empty());
        assert_eq!(m.total_de_folhas(), 2);
        assert_eq!(m.proximo_vencimento(), None);
    }

    #[test]
    fn notificacao_com_botoes_expira_pelo_tom() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Info, "quer?").botao("sim", "Sim"));
        m.emitir(2, n("B", Tom::Perigo, "falhou").botao("ok", "Ok"));
        let _ = m.avancar(0.0, |_| false);
        let r = m.avancar(7.0, |_| false);
        assert_eq!(
            r,
            vec![Resposta {
                notificacao: 1,
                tipo: TipoResposta::Expirou
            }]
        );
    }

    #[test]
    fn tempo_configuravel_e_mouse_em_cima_pausa_so_aquela_pilha() {
        let mut m = Notificacoes::default();
        m.definir_expiracao(10.0);
        m.emitir(1, n("A", Tom::Info, "a"));
        m.emitir(2, n("B", Tom::Info, "b"));
        let _ = m.avancar(0.0, |_| false);
        assert!(m.avancar(8.0, |a| a == "A").is_empty());
        // A está pausada: continua com 10 s. B gastou 8 s.
        let r = m.avancar(12.0, |a| a == "A");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].notificacao, 2);
        let r = m.avancar(21.0, |_| false);
        assert!(r.is_empty(), "A ainda tem 9 s, tinha 10 e gastou 1 s");
        let r = m.avancar(25.0, |_| false);
        assert_eq!(r[0].notificacao, 1);
    }

    #[test]
    fn tempo_invalido_cai_no_padrao_e_limites() {
        let mut m = Notificacoes::default();
        m.definir_expiracao(f32::NAN);
        assert_eq!(m.expiracao_s(), EXPIRACAO_PADRAO_S);
        m.definir_expiracao(0.0);
        assert_eq!(m.expiracao_s(), 1.0);
        m.definir_expiracao(9999.0);
        assert_eq!(m.expiracao_s(), 120.0);
    }

    #[test]
    fn dispensar_botao_e_pilha() {
        let mut m = Notificacoes::default();
        m.emitir(
            1,
            n("A", Tom::Aviso, "x").botao("sim", "Sim").acao("acao.x"),
        );
        m.emitir(2, n("A", Tom::Aviso, "y"));
        m.emitir(3, n("B", Tom::Aviso, "z"));
        assert_eq!(
            m.dispensar(2),
            Some(Resposta {
                notificacao: 2,
                tipo: TipoResposta::Dispensada
            })
        );
        assert_eq!(m.dispensar(2), None);
        let (r, d) = m.clicar_botao(1, 0).unwrap();
        assert_eq!(r.tipo, TipoResposta::Botao("sim".into()));
        assert_eq!(d, DestinoBotao::Acao("acao.x".into()));
        assert_eq!(m.pilhas().len(), 1, "Pilha vazia some");
        assert!(m.clicar_botao(3, 5).is_none());
        let rs = m.dispensar_pilha("B");
        assert_eq!(rs.len(), 1);
        assert!(m.pilhas().is_empty());
    }

    #[test]
    fn links_viram_botoes_com_destino() {
        let n = n("A", Tom::Info, "t")
            .link_externo("Site", "https://exemplo.org")
            .link_rota("Abrir", "projeto:jardim")
            .botao("x", "X");
        assert_eq!(n.botoes.len(), 3);
        assert_eq!(
            n.botoes[0].destino,
            DestinoBotao::LinkExterno("https://exemplo.org".into())
        );
        assert_eq!(
            n.botoes[1].destino,
            DestinoBotao::LinkRota("projeto:jardim".into())
        );
        assert_eq!(n.botoes[1].id, "projeto:jardim");
        assert_eq!(n.botoes[2].destino, DestinoBotao::Nenhum);
        // `acao` sem botão não faz nada.
        assert!(
            Notificacao::nova("A", Tom::Info, "t")
                .acao("a")
                .botoes
                .is_empty()
        );
    }

    #[test]
    fn leque_so_abre_com_mais_de_uma_folha_e_fecha_quando_a_pilha_some() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Aviso, "x"));
        m.abrir_leque("A");
        assert_eq!(m.leque_aberto(), None);
        m.emitir(2, n("A", Tom::Aviso, "y"));
        m.abrir_leque("A");
        assert_eq!(m.leque_aberto(), Some("A"));
        let _ = m.dispensar_pilha("A");
        assert_eq!(m.leque_aberto(), None);
    }

    #[test]
    fn pilha_mostra_ate_sete_tiras_e_esconde_o_resto() {
        let mut m = Notificacoes::default();
        for i in 0..12 {
            m.emitir(i, n("A", Tom::Aviso, &format!("t{i}")));
        }
        let blocos = m.disposicao(area(), &fixa);
        assert_eq!(blocos.len(), 1);
        let Bloco::Pilha {
            total,
            frente,
            tiras,
            ..
        } = &blocos[0]
        else {
            panic!("esperava Pilha");
        };
        assert_eq!(tiras.len(), MAX_TIRAS);
        assert_eq!(frente.height(), 60.0);
        assert_eq!(total.height(), 60.0 + 7.0 * ALTURA_TIRA);
        // A frente fica no canto inferior direito, as tiras acima, cada uma mais estreita.
        assert_eq!(frente.right(), 1000.0 - MARGEM);
        assert_eq!(frente.bottom(), 800.0 - MARGEM);
        assert_eq!(tiras[0].bottom(), frente.top());
        assert_eq!(tiras[0].height(), ALTURA_TIRA);
        assert!(tiras[1].width() < tiras[0].width());
        assert!(tiras[0].width() < frente.width());
        assert_eq!(tiras[6].top(), total.top());
    }

    #[test]
    fn pilha_com_uma_folha_nao_tem_tiras() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Aviso, "x"));
        m.emitir(2, n("A", Tom::Aviso, "y"));
        let Bloco::Pilha { tiras, .. } = &m.disposicao(area(), &fixa)[0] else {
            panic!()
        };
        assert_eq!(tiras.len(), 1);
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Aviso, "x"));
        let Bloco::Pilha { tiras, .. } = &m.disposicao(area(), &fixa)[0] else {
            panic!()
        };
        assert!(tiras.is_empty());
    }

    #[test]
    fn colunas_sobem_com_a_mais_recente_embaixo() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("Velha", Tom::Aviso, "x"));
        m.emitir(2, n("Nova", Tom::Aviso, "y"));
        let blocos = m.disposicao(area(), &fixa);
        let (
            Bloco::Pilha {
                assunto: a0,
                total: t0,
                ..
            },
            Bloco::Pilha {
                assunto: a1,
                total: t1,
                ..
            },
        ) = (&blocos[0], &blocos[1])
        else {
            panic!()
        };
        assert_eq!((a0.as_str(), a1.as_str()), ("Nova", "Velha"));
        assert_eq!(t0.bottom(), 800.0 - MARGEM);
        assert_eq!(t1.bottom(), t0.top() - VAO);
    }

    #[test]
    fn acima_de_quatro_pilhas_as_antigas_viram_mais_n_assuntos() {
        let mut m = Notificacoes::default();
        for i in 0..7 {
            m.emitir(i, n(&format!("A{i}"), Tom::Aviso, "x"));
        }
        assert_eq!(m.pilhas_ocultas(), 3);
        let blocos = m.disposicao(area(), &fixa);
        let pilhas: Vec<&str> = blocos
            .iter()
            .filter_map(|b| match b {
                Bloco::Pilha { assunto, .. } => Some(assunto.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(pilhas, ["A6", "A5", "A4", "A3"]);
        let Some(Bloco::Mais {
            ocultas,
            expandido,
            total,
        }) = blocos.last()
        else {
            panic!("a linha +N fica no topo")
        };
        assert_eq!((*ocultas, *expandido), (3, false));
        assert_eq!(total.height(), ALTURA_MAIS);
        // Expandir mostra todas e mantém a linha para recolher.
        m.alternar_mais();
        let blocos = m.disposicao(area(), &fixa);
        assert_eq!(blocos.len(), 8);
        assert!(matches!(
            blocos.last(),
            Some(Bloco::Mais {
                ocultas: 0,
                expandido: true,
                ..
            })
        ));
        // Voltando a 4 Pilhas, a expansão se desfaz.
        for a in ["A0", "A1", "A2"] {
            let _ = m.dispensar_pilha(a);
        }
        assert!(!m.mais_expandido());
    }

    #[test]
    fn leque_mostra_todas_as_folhas_uma_abaixo_da_outra() {
        let mut m = Notificacoes::default();
        for i in 1..=4 {
            m.emitir(i, n("A", Tom::Aviso, &format!("t{i}")));
        }
        m.abrir_leque("A");
        let blocos = m.disposicao(area(), &fixa);
        let Bloco::Leque {
            total,
            cabecalho,
            rolagem,
            folhas,
            altura_conteudo,
            ..
        } = &blocos[0]
        else {
            panic!("esperava Leque")
        };
        assert_eq!(folhas.len(), 4);
        assert_eq!(*altura_conteudo, 4.0 * 60.0 + 3.0 * VAO_LEQUE);
        assert!(folhas.windows(2).all(|w| w[1].1.top() > w[0].1.bottom()));
        assert_eq!(total.bottom(), 800.0 - MARGEM);
        assert_eq!(cabecalho.top(), total.top());
        assert!(rolagem.top() > cabecalho.bottom());
        assert_eq!(rolagem.bottom(), total.bottom());
        assert_eq!(rolagem.height(), *altura_conteudo, "cabe: sem rolagem");
    }

    #[test]
    fn leque_muito_alto_e_limitado_pela_area_e_rola() {
        let mut m = Notificacoes::default();
        for i in 1..=30 {
            m.emitir(i, n("A", Tom::Aviso, &format!("t{i}")));
        }
        m.abrir_leque("A");
        let blocos = m.disposicao(area(), &fixa);
        let Bloco::Leque {
            total,
            rolagem,
            altura_conteudo,
            ..
        } = &blocos[0]
        else {
            panic!()
        };
        assert!(*altura_conteudo > rolagem.height());
        assert!(total.top() >= MARGEM);
    }

    #[test]
    fn largura_encolhe_em_area_estreita() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Aviso, "x"));
        let estreita = Rect::from_min_size(pos2(0.0, 0.0), vec2(250.0, 400.0));
        let Bloco::Pilha { frente, .. } = &m.disposicao(estreita, &fixa)[0] else {
            panic!()
        };
        assert_eq!(frente.width(), 250.0 - 2.0 * MARGEM);
    }

    #[test]
    fn botoes_quebram_em_linhas() {
        let (pos, linhas) = quebrar_botoes(&[80.0, 80.0, 80.0], 200.0, 6.0);
        assert_eq!(linhas, 2);
        assert_eq!(pos, vec![(0, 0.0), (0, 86.0), (1, 0.0)]);
        assert_eq!(quebrar_botoes(&[], 200.0, 6.0), (vec![], 0));
        // Um botão maior que o espaço fica sozinho na linha, sem quebrar para sempre.
        let (pos, linhas) = quebrar_botoes(&[300.0, 50.0], 200.0, 6.0);
        assert_eq!((linhas, pos[0].0, pos[1].0), (2, 0, 1));
    }

    #[test]
    fn recorte_do_texto_em_tres_linhas() {
        assert_eq!(recorte_do_texto(1, false), (1, false));
        assert_eq!(recorte_do_texto(3, false), (3, false));
        assert_eq!(recorte_do_texto(3, true), (3, false));
        assert_eq!(recorte_do_texto(7, false), (3, true));
        assert_eq!(recorte_do_texto(7, true), (7, true));
    }

    #[test]
    fn expandir_o_texto_nao_pausa_nem_quebra_a_expiracao() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Info, "um texto longo"));
        m.emitir(2, n("B", Tom::Info, "outro"));
        m.avancar(0.0, |_| false);
        assert!(!m.texto_expandido(1));
        m.alternar_texto(1);
        assert!(m.texto_expandido(1));
        // O tempo segue correndo normalmente com o texto expandido.
        let r = m.avancar(EXPIRACAO_PADRAO_S as f64 + 1.0, |_| false);
        assert_eq!(r.len(), 2);
        assert_eq!(m.total_de_folhas(), 0);
        // Folha que sumiu não deixa estado para trás.
        assert!(!m.texto_expandido(1));
    }

    #[test]
    fn mouse_em_cima_continua_pausando_com_texto_expandido() {
        let mut m = Notificacoes::default();
        m.emitir(1, n("A", Tom::Info, "texto"));
        m.avancar(0.0, |_| false);
        m.alternar_texto(1);
        assert!(m.avancar(100.0, |a| a == "A").is_empty());
        assert!(m.texto_expandido(1));
        m.alternar_texto(1);
        assert!(!m.texto_expandido(1));
    }

    #[test]
    fn alternar_texto_de_folha_inexistente_nao_guarda_nada() {
        let mut m = Notificacoes::default();
        m.alternar_texto(99);
        assert!(!m.texto_expandido(99));
    }

    #[test]
    fn altura_da_folha_cresce_com_texto_e_botoes() {
        let sem = altura_da_folha(30.0, 0);
        let com = altura_da_folha(30.0, 1);
        let duas = altura_da_folha(30.0, 2);
        assert!(com > sem && duas > com);
        assert_eq!(com - sem, VAO_INTERNO + ALTURA_BOTAO);
    }

    #[test]
    fn fila_do_contexto_devolve_ids_crescentes() {
        let ctx = egui::Context::default();
        let a = notificar(&ctx, n("A", Tom::Info, "x"));
        let b = notificar(&ctx, n("A", Tom::Info, "y"));
        assert!(b > a);
        let fila = drenar(&ctx);
        assert_eq!(fila.iter().map(|(i, _)| *i).collect::<Vec<_>>(), [a, b]);
        assert!(drenar(&ctx).is_empty());
    }

    #[test]
    fn ancora_serializa_em_texto_e_padrao_e_janela() {
        assert_eq!(
            serde_json::to_string(&Ancora::Monitor).unwrap(),
            "\"monitor\""
        );
        assert_eq!(Ancora::default(), Ancora::Janela);
    }
}
