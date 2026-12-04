//! Overlays (§7.3): o gestor da pilha de camadas e a dica rica ("tooltip") com os tempos do
//! Design System.
//!
//! # Gestor de camadas
//!
//! Cada overlay aberto fica numa pilha no `egui::Context`, numa [`Camada`]. O gestor responde a
//! três perguntas: **quem recebe o Escape** (a camada superior), **para onde volta o foco**
//! (o acionador, guardado na abertura) e **se uma dica pode abrir** (nenhum overlay capturando o
//! acionador dela).
//!
//! ```ignore
//! // Quem abre um overlay gerenciado:
//! overlays::abrir(ctx, Overlay::novo(Camada::Popover, id));   // acionador = foco atual
//! // A cada quadro, antes de tratar teclas:
//! overlays::tratar_escape(ctx);                               // fecha a camada superior
//! if overlays::consumir_fechamento(ctx, id) { /* feche o seu estado */ }
//! // Ao fechar por outro caminho:
//! overlays::fechar(ctx, id);                                  // o foco volta ao acionador
//! ```
//!
//! Os overlays cujo estado mora em outro lugar (Paleta, menus da casca) são só **refletidos**
//! ([`refletir`]): entram na pilha para a dica não abrir por baixo deles, mas o Escape deles
//! continua sendo tratado por quem os possui. Ordem das camadas, da mais baixa para a mais alta:
//! `Popover`, `Menu`, `Tooltip`, `Modal`, `Sistema`; a prioridade do Escape é a da dica
//! (transitória, fecha primeiro e sem mover o foco), depois `Sistema`, `Modal`, `Menu` e
//! `Popover`; em empate vale o mais recente.
//!
//! # Dica rica
//!
//! [`dica`] liga uma [`ConteudoDica`] a um controle: abre com hover estável de 550 ms ou foco por
//! teclado de 300 ms (150 ms quando outra dica acabou de estar aberta), fecha 120 ms depois que
//! o ponteiro sai do controle e da dica, e com Escape (sem mover o foco; só reabre depois que
//! foco e ponteiro saírem e voltarem). Não abre durante arraste, composição de IME, janela sem
//! foco ou com outro overlay capturando o controle. Largura máxima de 32 em, distância de 8 do
//! controle, vira para cima na borda e se ajusta ao retângulo útil. Os tempos são os de
//! [`TemposDeDica`]; o tema os lerá de [`definir_tempos`].

use egui::{Context, Id, LayerId, Order, Response};

pub use crate::vista::dica::ConteudoDica;

/// Atraso do hover estável até a dica abrir.
pub const ATRASO_HOVER_S: f64 = 0.550;
/// Atraso do foco por teclado até a dica abrir.
pub const ATRASO_FOCO_S: f64 = 0.300;
/// Atraso entre controles vizinhos quando uma dica acabou de estar aberta.
pub const JANELA_DE_TROCA_S: f64 = 0.150;
/// Atraso para fechar depois que o ponteiro saiu do controle e da dica.
pub const ATRASO_FECHAR_S: f64 = 0.120;
/// Largura máxima da dica, em múltiplos do corpo de texto (em).
pub const LARGURA_MAXIMA_EM: f32 = 32.0;
/// Distância entre o controle e a dica, em pontos lógicos.
pub const DISTANCIA: f32 = 8.0;

/// Os tempos das dicas. O tema os lerá daqui (faixa comum entre temas): [`limitado`] mantém
/// cada um dentro da faixa.
///
/// [`limitado`]: TemposDeDica::limitado
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TemposDeDica {
    pub hover_s: f64,
    pub foco_s: f64,
    pub troca_s: f64,
    pub fechar_s: f64,
}

impl TemposDeDica {
    pub const PADRAO: Self = Self {
        hover_s: ATRASO_HOVER_S,
        foco_s: ATRASO_FOCO_S,
        troca_s: JANELA_DE_TROCA_S,
        fechar_s: ATRASO_FECHAR_S,
    };

    /// Cada tempo dentro da faixa comum: hover 300–1000 ms, foco 150–600 ms, troca 50–300 ms,
    /// fechamento 60–300 ms.
    pub fn limitado(self) -> Self {
        Self {
            hover_s: self.hover_s.clamp(0.30, 1.0),
            foco_s: self.foco_s.clamp(0.15, 0.60),
            troca_s: self.troca_s.clamp(0.05, 0.30),
            fechar_s: self.fechar_s.clamp(0.06, 0.30),
        }
    }
}

impl Default for TemposDeDica {
    fn default() -> Self {
        Self::PADRAO
    }
}

fn id_dos_tempos() -> Id {
    Id::new("bancada-casca.dica-tempos")
}

/// Troca os tempos das dicas neste `Context` (limitados à faixa comum).
pub fn definir_tempos(ctx: &Context, tempos: TemposDeDica) {
    ctx.data_mut(|d| d.insert_temp(id_dos_tempos(), tempos.limitado()));
}

/// Os tempos em vigor. Hoje vêm de [`definir_tempos`] ou das constantes; é o ponto onde o
/// tema passará a mandar.
pub fn tempos(ctx: &Context) -> TemposDeDica {
    ctx.data(|d| d.get_temp::<TemposDeDica>(id_dos_tempos()))
        .unwrap_or(TemposDeDica::PADRAO)
}

/// A camada de um overlay.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Camada {
    Popover,
    Menu,
    Tooltip,
    Modal,
    Sistema,
}

impl Camada {
    /// Quem recebe o Escape primeiro: maior número.
    fn prioridade_de_escape(self) -> u8 {
        match self {
            Camada::Popover => 0,
            Camada::Menu => 1,
            Camada::Modal => 2,
            Camada::Sistema => 3,
            Camada::Tooltip => 4,
        }
    }
}

/// Um overlay aberto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Overlay {
    pub camada: Camada,
    pub id: Id,
    /// O controle que o abriu: o foco volta a ele ao fechar (nunca numa dica).
    pub acionador: Option<Id>,
    /// A camada do egui em que ele desenha (as dicas dos controles dela são permitidas).
    pub layer: Option<LayerId>,
    /// Captura o ponteiro e o foco: as dicas de quem está fora dele não abrem.
    pub captura: bool,
    /// O Escape é tratado pelo gestor ([`tratar_escape`]); senão, por quem o possui.
    pub gerenciado: bool,
    seq: u64,
}

impl Overlay {
    pub fn novo(camada: Camada, id: Id) -> Self {
        Self {
            camada,
            id,
            acionador: None,
            layer: None,
            captura: camada != Camada::Tooltip,
            gerenciado: true,
            seq: 0,
        }
    }

    /// O controle a que o foco volta (padrão: o que tinha o foco na abertura).
    pub fn acionador(mut self, id: Id) -> Self {
        self.acionador = Some(id);
        self
    }

    /// A camada do egui em que o overlay desenha.
    pub fn desenhado_em(mut self, layer: LayerId) -> Self {
        self.layer = Some(layer);
        self
    }

    /// O overlay hospeda conteúdo sem capturar (uma vista que ocupa a janela): as dicas dos
    /// controles continuam abrindo.
    pub fn sem_captura(mut self) -> Self {
        self.captura = false;
        self
    }
}

#[derive(Default, Clone)]
struct Pilha {
    entradas: Vec<Overlay>,
    seq: u64,
    fechadas_por_escape: Vec<Id>,
}

fn com_pilha<R>(ctx: &Context, f: impl FnOnce(&mut Pilha) -> R) -> R {
    ctx.data_mut(|d| f(d.get_temp_mut_or_default::<Pilha>(Id::new("bancada-casca.overlays"))))
}

fn inserir(ctx: &Context, mut overlay: Overlay) {
    if overlay.acionador.is_none() && overlay.camada != Camada::Tooltip {
        overlay.acionador = ctx.memory(|m| m.focused());
    }
    com_pilha(ctx, |p| {
        if let Some(e) = p.entradas.iter_mut().find(|e| e.id == overlay.id) {
            let (seq, acionador) = (e.seq, e.acionador);
            *e = overlay;
            e.seq = seq;
            e.acionador = acionador.or(e.acionador);
        } else {
            p.seq += 1;
            overlay.seq = p.seq;
            p.entradas.push(overlay);
        }
    });
}

/// Abre um overlay gerenciado (o Escape é do gestor). Reabrir o mesmo id não muda a ordem nem o
/// acionador.
pub fn abrir(ctx: &Context, overlay: Overlay) {
    inserir(
        ctx,
        Overlay {
            gerenciado: true,
            ..overlay
        },
    );
}

/// Espelha um overlay cujo estado mora em outro lugar: entra ou sai da pilha conforme `aberto`,
/// sem tratar o Escape dele.
pub fn refletir(ctx: &Context, overlay: Overlay, aberto: bool) {
    if aberto {
        inserir(
            ctx,
            Overlay {
                gerenciado: false,
                ..overlay
            },
        );
    } else {
        com_pilha(ctx, |p| p.entradas.retain(|e| e.id != overlay.id));
    }
}

/// Fecha o overlay. O foco volta ao acionador, menos numa dica. `true` se estava aberto.
pub fn fechar(ctx: &Context, id: Id) -> bool {
    let removido = com_pilha(ctx, |p| {
        let pos = p.entradas.iter().position(|e| e.id == id)?;
        Some(p.entradas.remove(pos))
    });
    let Some(e) = removido else {
        return false;
    };
    if e.camada != Camada::Tooltip
        && let Some(acionador) = e.acionador
    {
        ctx.memory_mut(|m| m.request_focus(acionador));
    }
    true
}

pub fn esta_aberto(ctx: &Context, id: Id) -> bool {
    com_pilha(ctx, |p| p.entradas.iter().any(|e| e.id == id))
}

/// Os overlays abertos, do mais antigo ao mais recente.
pub fn abertos(ctx: &Context) -> Vec<Overlay> {
    com_pilha(ctx, |p| p.entradas.clone())
}

/// O overlay que recebe o Escape: maior prioridade, e o mais recente no empate.
pub fn superior(ctx: &Context) -> Option<Overlay> {
    com_pilha(ctx, |p| {
        p.entradas
            .iter()
            .max_by_key(|e| (e.camada.prioridade_de_escape(), e.seq))
            .copied()
    })
}

/// Há algum overlay (fora as dicas) capturando o ponteiro e o foco?
pub fn captura(ctx: &Context) -> bool {
    com_pilha(ctx, |p| {
        p.entradas
            .iter()
            .any(|e| e.captura && e.camada != Camada::Tooltip)
    })
}

/// Uma dica de um controle desenhado em `layer` deve ficar fechada? Sim se o overlay capturante
/// superior não é o da camada do controle.
pub fn bloqueia_dica(ctx: &Context, layer: LayerId) -> bool {
    com_pilha(ctx, |p| {
        p.entradas
            .iter()
            .filter(|e| e.captura && e.camada != Camada::Tooltip)
            .max_by_key(|e| (e.camada, e.seq))
            .is_some_and(|e| e.layer != Some(layer))
    })
}

/// O Escape deste quadro vai para a camada superior, se ela é gerenciada: consome a tecla,
/// fecha o overlay (o foco volta ao acionador, menos numa dica) e o devolve. Quem possui o
/// overlay confirma com [`consumir_fechamento`]. Chame antes de qualquer outro tratamento de
/// teclas; a casca já o faz no começo do quadro.
pub fn tratar_escape(ctx: &Context) -> Option<Overlay> {
    if !ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return None;
    }
    let topo = superior(ctx).filter(|o| o.gerenciado)?;
    if !ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        return None;
    }
    fechar(ctx, topo.id);
    com_pilha(ctx, |p| p.fechadas_por_escape.push(topo.id));
    Some(topo)
}

/// O overlay foi fechado pelo Escape desde a última vez que se perguntou? Lê uma vez.
pub fn consumir_fechamento(ctx: &Context, id: Id) -> bool {
    com_pilha(ctx, |p| {
        let antes = p.fechadas_por_escape.len();
        p.fechadas_por_escape.retain(|f| *f != id);
        p.fechadas_por_escape.len() != antes
    })
}

/// Espelha na pilha os overlays da própria casca (Paleta, Mapa de atalhos, menu de Ação,
/// painéis do Ribbon). Chamado uma vez por quadro, antes do desenho.
pub(crate) fn sincronizar_da_casca(ctx: &Context, e: &crate::casca::Estado) {
    use crate::ribbon::ModoRibbon;
    let fg = |id: Id| LayerId::new(Order::Foreground, id);
    refletir(
        ctx,
        Overlay::novo(Camada::Modal, Id::new("casca.paleta")),
        e.paleta.aberta,
    );
    refletir(
        ctx,
        Overlay::novo(Camada::Modal, Id::new("casca.mapa-de-atalhos")),
        e.mapa_de_atalhos_aberto,
    );
    let menu = Id::new("casca.menu-aberto");
    refletir(
        ctx,
        Overlay::novo(Camada::Menu, menu).desenhado_em(fg(menu)),
        e.menu_aberto.is_some(),
    );
    let recolhido = Id::new("casca.ribbon.recolhido");
    refletir(
        ctx,
        Overlay::novo(Camada::Popover, recolhido).desenhado_em(fg(recolhido)),
        e.ribbon.modo == ModoRibbon::Recolhido && e.ribbon.corpo_aberto,
    );
    let grupo = Id::new("casca.ribbon.grupo-aberto");
    let layer_do_grupo = e
        .ribbon
        .grupo_aberto
        .as_ref()
        .map(|chave| fg(Id::new(("casca.ribbon.grupo", chave))));
    let mut o = Overlay::novo(Camada::Popover, grupo);
    if let Some(l) = layer_do_grupo {
        o = o.desenhado_em(l);
    }
    refletir(ctx, o, e.ribbon.grupo_aberto.is_some());
}

/// O id do overlay da dica do controle `alvo` (o `Response::id` dele), para perguntar
/// [`esta_aberto`].
pub fn id_da_dica(alvo: Id) -> Id {
    Id::new(("casca.dica", alvo))
}

/// A dica rica do Design System ligada a um controle. Devolve a própria `resp`. Sem Tema
/// aplicado no `Context` (widget solto, fora da casca) vale o tooltip simples do egui com o
/// título.
pub fn dica(resp: Response, conteudo: ConteudoDica) -> Response {
    match crate::tema::TemaAtivo::paleta_do_contexto(&resp.ctx) {
        Some(p) => crate::vista::dica::dica_rica(resp, conteudo, p),
        None => resp.on_hover_text(conteudo.titulo),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn ctx() -> Context {
        Context::default()
    }

    #[test]
    fn escape_vai_para_a_camada_superior_gerenciada() {
        let c = ctx();
        let (a, b, d) = (Id::new("pop"), Id::new("menu"), Id::new("dica"));
        abrir(&c, Overlay::novo(Camada::Popover, a));
        abrir(&c, Overlay::novo(Camada::Menu, b));
        assert_eq!(superior(&c).map(|o| o.id), Some(b));
        abrir(&c, Overlay::novo(Camada::Tooltip, d));
        assert_eq!(superior(&c).map(|o| o.id), Some(d), "a dica fecha primeiro");
        assert!(fechar(&c, d));
        assert!(!fechar(&c, d));
        assert!(captura(&c));
    }

    #[test]
    fn refletido_nao_recebe_o_escape() {
        let c = ctx();
        let m = Id::new("paleta");
        refletir(&c, Overlay::novo(Camada::Modal, m), true);
        assert!(!superior(&c).unwrap().gerenciado);
        refletir(&c, Overlay::novo(Camada::Modal, m), false);
        assert!(superior(&c).is_none());
    }

    #[test]
    fn dica_so_e_bloqueada_fora_da_camada_capturante() {
        let c = ctx();
        let layer = LayerId::new(Order::Foreground, Id::new("menu"));
        let outra = LayerId::new(Order::Middle, Id::new("outra"));
        assert!(!bloqueia_dica(&c, outra));
        abrir(
            &c,
            Overlay::novo(Camada::Menu, Id::new("m")).desenhado_em(layer),
        );
        assert!(bloqueia_dica(&c, outra));
        assert!(!bloqueia_dica(&c, layer));
        abrir(&c, Overlay::novo(Camada::Modal, Id::new("v")).sem_captura());
        assert!(bloqueia_dica(&c, outra), "sem captura não conta");
    }

    #[test]
    fn tempos_ficam_na_faixa_comum() {
        let t = TemposDeDica {
            hover_s: 5.0,
            foco_s: 0.0,
            troca_s: 0.0,
            fechar_s: 5.0,
        }
        .limitado();
        assert_eq!(
            (t.hover_s, t.foco_s, t.troca_s, t.fechar_s),
            (1.0, 0.15, 0.05, 0.30)
        );
    }
}
