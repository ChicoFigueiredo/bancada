//! Canvas e toolbar de camada: a área de desenho (fundo `color-canvas`, grade opcional, encaixe
//! na grade, zoom e pan) e a lista de camadas (visível, bloqueada, renomear, reordenar).
//!
//! O canvas não conhece os objetos do app: devolve **gestos em coordenadas do modelo**, já
//! encaixados na grade, e o app desenha e guarda. Tudo que muda o documento sai como evento
//! atômico, que o app empilha no desfazer (`Ctrl+Z`).
//!
//! Teclado do canvas: setas movem o cursor um passo da grade (`Shift` ×10), `Espaço` aponta,
//! `Enter` começa e termina um arraste, `Esc` o cancela, `Ctrl`+setas movem a vista, `+`/`-`/`0`
//! dão zoom.

use super::comum::{
    BotaoCompacto, Conteudo, FaseDoGesto, Glifo, RespostaMidia, SETAS, TUDO, botao_compacto,
    coalescer, foco_em, reter_teclas,
};
use super::regua::Vista2D;
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align, Id, Key, Layout, Margin, Modifiers, Painter, PointerButton, Pos2, Rect, Sense, Stroke,
    TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

// ---------------------------------------------------------------------------------------------
// Canvas
// ---------------------------------------------------------------------------------------------

/// Configuração do canvas (do app; a [`toolbar_do_canvas`] a edita).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConfigCanvas {
    /// Mostra a grade.
    pub grade: bool,
    /// Encaixa pontos e gestos na grade.
    pub encaixe: bool,
    /// Passo da grade, em unidades do modelo.
    pub passo: f32,
    /// Pontos por unidade do modelo a 100 %.
    pub base: f32,
    /// Altura da área, em pontos (a largura é a disponível).
    pub altura: f32,
    /// Menor zoom.
    pub zoom_min: f32,
    /// Maior zoom.
    pub zoom_max: f32,
}

impl Default for ConfigCanvas {
    fn default() -> Self {
        Self {
            grade: true,
            encaixe: true,
            passo: 10.0,
            base: 2.0,
            altura: 300.0,
            zoom_min: 0.25,
            zoom_max: 8.0,
        }
    }
}

impl ConfigCanvas {
    /// O ponto do modelo mais próximo da grade (ou o próprio ponto, sem encaixe).
    #[must_use]
    pub fn encaixar(&self, p: Pos2) -> Pos2 {
        if self.encaixe && self.passo > 0.0 {
            pos2(
                (p.x / self.passo).round() * self.passo,
                (p.y / self.passo).round() * self.passo,
            )
        } else {
            p
        }
    }
}

/// Estado do canvas que o app guarda: o cursor (modelo) e a âncora do arraste em curso.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct EstadoCanvas {
    /// Cursor, em coordenadas do modelo (movido pelo teclado e pelo ponteiro).
    pub cursor: Pos2,
    /// Início do arraste em curso (ponteiro ou teclado).
    pub ancora: Option<Pos2>,
}

/// Conversão entre a tela e o modelo, entregue ao app para desenhar.
#[derive(Debug, Clone, Copy)]
pub struct Transformacao {
    /// Canto superior esquerdo da área do canvas, na tela.
    pub origem: Pos2,
    /// A vista.
    pub vista: Vista2D,
    /// Pontos por unidade a 100 %.
    pub base: f32,
}

impl Transformacao {
    /// Pontos por unidade do modelo.
    #[must_use]
    pub fn escala(&self) -> f32 {
        self.base * self.vista.zoom
    }

    /// Posição na tela de um ponto do modelo.
    #[must_use]
    pub fn para_tela(&self, p: Pos2) -> Pos2 {
        self.origem + (p.to_vec2() - self.vista.deslocamento) * self.escala()
    }

    /// Ponto do modelo sob uma posição da tela.
    #[must_use]
    pub fn para_modelo(&self, t: Pos2) -> Pos2 {
        ((t - self.origem) / self.escala() + self.vista.deslocamento).to_pos2()
    }
}

/// O que o canvas devolve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventoCanvas {
    /// Clique (ou `Espaço`) num ponto do modelo, já encaixado.
    Apontou {
        /// O ponto.
        ponto: Pos2,
    },
    /// Arraste de `de` até `para` (encaixados). O app empilha só o `Concluido`.
    Arrasto {
        /// Onde começou.
        de: Pos2,
        /// Onde está (ou terminou).
        para: Pos2,
        /// Andamento ou fim.
        fase: FaseDoGesto,
    },
    /// `Esc`: o arraste em curso foi cancelado.
    Cancelou,
    /// A vista mudou (roda, pan, teclado). O passo termina em `Concluido`.
    Vista {
        /// A vista antes do passo.
        antes: Vista2D,
        /// A vista depois.
        depois: Vista2D,
        /// Andamento ou fim.
        fase: FaseDoGesto,
    },
}

/// Desenha o canvas (`altura` em pontos, largura disponível). `desenhar` pinta o conteúdo do
/// app entre a grade e as marcas de edição, num `Painter` recortado ao canvas.
pub fn canvas(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    estado: &mut EstadoCanvas,
    vista: &mut Vista2D,
    cfg: &ConfigCanvas,
    rotulo: &str,
    desenhar: impl FnOnce(&Painter, &Transformacao),
) -> RespostaMidia<EventoCanvas> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), cfg.altura));
    let id = ui.id().with(id_salt);
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    reter_teclas(ui, id, TUDO);
    let vista_inicial = *vista;
    let mut evento_vista = (false, false, false); // contínuo, discreto, terminou
    let mut evento = None;
    let pan_por_espaco =
        resp.hovered() && ui.input(|i| i.key_down(Key::Space) && i.modifiers.shift);

    // --- Vista: roda, pan, teclado.
    if resp.hovered() {
        let (zoom, rolagem) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta));
        let t = Transformacao {
            origem: rect.min,
            vista: *vista,
            base: cfg.base,
        };
        if (zoom - 1.0).abs() > f32::EPSILON
            && let Some(p) = resp.hover_pos()
        {
            *vista = zoom_em(&t, p, vista.zoom * zoom, cfg);
            evento_vista.0 = true;
        } else if rolagem != Vec2::ZERO {
            vista.deslocamento -= rolagem / t.escala();
            evento_vista.0 = true;
        }
    }
    let pan_ponteiro = resp.dragged_by(PointerButton::Middle) || (pan_por_espaco && resp.dragged());
    if pan_ponteiro {
        vista.deslocamento -= resp.drag_delta() / (cfg.base * vista.zoom);
        evento_vista.0 = true;
    }
    evento_vista.2 = resp.drag_stopped() && pan_ponteiro;

    // --- Ponteiro: apontar e arrastar.
    let t = Transformacao {
        origem: rect.min,
        vista: *vista,
        base: cfg.base,
    };
    if !pan_ponteiro {
        evento = ponteiro(ui, &resp, &t, cfg, estado);
    }
    // --- Teclado.
    if resp.has_focus() {
        let (ev, v_disc) = teclado(ui, &t, cfg, estado, vista);
        if ev.is_some() {
            evento = ev;
        }
        evento_vista.1 |= v_disc;
    }

    if ui.is_rect_visible(rect) {
        let t = Transformacao {
            origem: rect.min,
            vista: *vista,
            base: cfg.base,
        };
        pintar(ui, &e, &resp, rect, &t, cfg, estado, desenhar);
    }
    let desc = format!(
        "{rotulo}: x {:.0}, y {:.0}",
        estado.cursor.x, estado.cursor.y
    );
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, &desc));
    if resp.hovered() && pan_ponteiro {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }

    // Eventos de vista (coalescidos) têm precedência só se não houve gesto de edição.
    let ev_vista = coalescer(
        ui,
        id.with("antes"),
        vista_inicial,
        *vista,
        (evento_vista.0, evento_vista.1, evento_vista.2, pan_ponteiro),
    )
    .map(|(antes, fase)| EventoCanvas::Vista {
        antes,
        depois: *vista,
        fase,
    });
    RespostaMidia::nova(resp, evento.or(ev_vista))
}

fn zoom_em(t: &Transformacao, tela: Pos2, novo: f32, cfg: &ConfigCanvas) -> Vista2D {
    let zoom = novo.clamp(cfg.zoom_min, cfg.zoom_max);
    let modelo = t.para_modelo(tela);
    let desl = modelo.to_vec2() - (tela - t.origem) / (cfg.base * zoom);
    Vista2D {
        deslocamento: desl,
        zoom,
    }
}

/// Clique e arraste do ponteiro; atualiza cursor e âncora.
fn ponteiro(
    ui: &Ui,
    resp: &egui::Response,
    t: &Transformacao,
    cfg: &ConfigCanvas,
    estado: &mut EstadoCanvas,
) -> Option<EventoCanvas> {
    let no_modelo = |p: Pos2| cfg.encaixar(t.para_modelo(p));
    if resp.drag_started_by(PointerButton::Primary)
        && let Some(o) = ui.input(|i| i.pointer.press_origin())
    {
        estado.ancora = Some(no_modelo(o));
    }
    if resp.dragged_by(PointerButton::Primary)
        && let (Some(a), Some(p)) = (estado.ancora, resp.interact_pointer_pos())
    {
        estado.cursor = no_modelo(p);
        let fase = FaseDoGesto::Andamento;
        return Some(EventoCanvas::Arrasto {
            de: a,
            para: estado.cursor,
            fase,
        });
    }
    if resp.drag_stopped()
        && let Some(a) = estado.ancora.take()
    {
        return Some(EventoCanvas::Arrasto {
            de: a,
            para: estado.cursor,
            fase: FaseDoGesto::Concluido,
        });
    }
    if resp.clicked_by(PointerButton::Primary)
        && let Some(p) = resp.interact_pointer_pos()
    {
        estado.cursor = no_modelo(p);
        return Some(EventoCanvas::Apontou {
            ponto: estado.cursor,
        });
    }
    None
}

/// Teclado: cursor, âncora, vista. Devolve o evento de edição e se a vista mudou por tecla.
fn teclado(
    ui: &Ui,
    t: &Transformacao,
    cfg: &ConfigCanvas,
    estado: &mut EstadoCanvas,
    vista: &mut Vista2D,
) -> (Option<EventoCanvas>, bool) {
    let passo = if cfg.passo > 0.0 { cfg.passo } else { 1.0 };
    let antes = *vista;
    let mut delta = Vec2::ZERO;
    let mut pan = Vec2::ZERO;
    let (mut enter, mut espaco, mut esc) = (false, false, false);
    let mut zoom = 1.0_f32;
    ui.input_mut(|i| {
        let setas = [
            (Key::ArrowLeft, vec2(-1.0, 0.0)),
            (Key::ArrowRight, vec2(1.0, 0.0)),
            (Key::ArrowUp, vec2(0.0, -1.0)),
            (Key::ArrowDown, vec2(0.0, 1.0)),
        ];
        for (k, d) in setas {
            if i.consume_key(Modifiers::COMMAND, k) {
                pan += d * passo * 5.0;
            } else if i.consume_key(Modifiers::SHIFT, k) {
                delta += d * passo * 10.0;
            } else if i.consume_key(Modifiers::NONE, k) {
                delta += d * passo;
            }
        }
        enter = i.consume_key(Modifiers::NONE, Key::Enter);
        espaco = i.consume_key(Modifiers::NONE, Key::Space);
        esc = i.consume_key(Modifiers::NONE, Key::Escape);
        if i.consume_key(Modifiers::NONE, Key::Plus) || i.consume_key(Modifiers::NONE, Key::Equals)
        {
            zoom = 1.25;
        }
        if i.consume_key(Modifiers::NONE, Key::Minus) {
            zoom = 0.8;
        }
        if i.consume_key(Modifiers::NONE, Key::Num0) {
            zoom = f32::INFINITY;
        }
    });
    let mut evento = None;
    if delta != Vec2::ZERO {
        estado.cursor = cfg.encaixar(estado.cursor + delta);
        if let Some(a) = estado.ancora {
            evento = Some(EventoCanvas::Arrasto {
                de: a,
                para: estado.cursor,
                fase: FaseDoGesto::Andamento,
            });
        }
    }
    if pan != Vec2::ZERO {
        vista.deslocamento += pan;
    }
    if zoom != 1.0 {
        let alvo = if zoom.is_infinite() {
            1.0
        } else {
            vista.zoom * zoom
        };
        let ancora_tela = t.para_tela(estado.cursor);
        *vista = zoom_em(t, ancora_tela, alvo, cfg);
    }
    if espaco {
        evento = Some(EventoCanvas::Apontou {
            ponto: estado.cursor,
        });
    }
    if enter {
        evento = match estado.ancora.take() {
            None => {
                estado.ancora = Some(estado.cursor);
                None
            }
            Some(a) => Some(EventoCanvas::Arrasto {
                de: a,
                para: estado.cursor,
                fase: FaseDoGesto::Concluido,
            }),
        };
    }
    if esc && estado.ancora.take().is_some() {
        evento = Some(EventoCanvas::Cancelou);
    }
    (evento, *vista != antes)
}

#[allow(clippy::too_many_arguments)]
fn pintar(
    ui: &Ui,
    e: &EstiloDs,
    resp: &egui::Response,
    rect: Rect,
    t: &Transformacao,
    cfg: &ConfigCanvas,
    estado: &EstadoCanvas,
    desenhar: impl FnOnce(&Painter, &Transformacao),
) {
    let p = ui.painter_at(rect);
    let raio = e.raio(2);
    p.rect_filled(rect, raio, e.cor("color-canvas"));
    if cfg.grade {
        grade(&p, e, rect, t, cfg);
    }
    desenhar(&p, t);
    // Faixa do arraste.
    if let Some(a) = estado.ancora {
        let r = Rect::from_two_pos(t.para_tela(a), t.para_tela(estado.cursor));
        p.rect(
            r,
            0.0,
            e.cor("color-selection-active").gamma_multiply(0.5),
            Stroke::new(e.medidas.largura_foco, e.cor("color-focus")),
            egui::StrokeKind::Middle,
        );
    }
    // Marca do ponto que o ponteiro pegaria (o encaixe, à vista).
    if let Some(h) = resp.hover_pos() {
        let m = t.para_tela(cfg.encaixar(t.para_modelo(h)));
        p.circle_stroke(
            m,
            e.medidas.largura_foco * 2.5,
            Stroke::new(e.medidas.borda, e.cor("color-text-secondary")),
        );
    }
    // Cursor de teclado.
    if resp.has_focus() {
        let c = t.para_tela(estado.cursor);
        let r = e.medidas.altura_controle * 0.5;
        let s = Stroke::new(e.medidas.largura_foco, e.cor("color-focus"));
        p.line_segment([c - vec2(r, 0.0), c + vec2(r, 0.0)], s);
        p.line_segment([c - vec2(0.0, r), c + vec2(0.0, r)], s);
    }
    p.rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
        egui::StrokeKind::Inside,
    );
    if resp.has_focus() {
        foco_em(ui, e, rect, raio);
    }
}

/// Grade adaptativa: o passo sobe (×2, ×5) até as linhas ficarem a uma distância legível; a
/// cada cinco linhas, uma linha principal.
fn grade(p: &Painter, e: &EstiloDs, rect: Rect, t: &Transformacao, cfg: &ConfigCanvas) {
    if cfg.passo <= 0.0 {
        return;
    }
    let minimo = e.medidas.altura_controle * 0.5;
    let mut passo = cfg.passo;
    let mut mult: f32 = 1.0;
    while passo * t.escala() < minimo && mult < 1e6 {
        mult *= if (mult.log10().fract()).abs() < 0.01 {
            2.0
        } else {
            2.5
        };
        passo = cfg.passo * mult;
    }
    let fraca = Stroke::new(
        e.medidas.borda,
        e.cor("color-border-visual").gamma_multiply(0.45),
    );
    let forte = Stroke::new(e.medidas.borda, e.cor("color-border-visual"));
    let tl = t.para_modelo(rect.min);
    let br = t.para_modelo(rect.max);
    let mut k = (tl.x / passo).floor() as i64;
    while (k as f32) * passo <= br.x {
        let x = t.para_tela(pos2(k as f32 * passo, 0.0)).x;
        p.line_segment(
            [pos2(x, rect.top()), pos2(x, rect.bottom())],
            if k % 5 == 0 { forte } else { fraca },
        );
        k += 1;
    }
    let mut k = (tl.y / passo).floor() as i64;
    while (k as f32) * passo <= br.y {
        let y = t.para_tela(pos2(0.0, k as f32 * passo)).y;
        p.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            if k % 5 == 0 { forte } else { fraca },
        );
        k += 1;
    }
}

// ---------------------------------------------------------------------------------------------
// Toolbar do canvas
// ---------------------------------------------------------------------------------------------

/// Textos da toolbar do canvas.
#[derive(Debug, Clone, Copy)]
pub struct RotulosToolbarCanvas<'a> {
    /// "Mostrar grade".
    pub grade: &'a str,
    /// "Encaixar na grade".
    pub encaixe: &'a str,
}

impl RotulosToolbarCanvas<'static> {
    /// Textos em português do Brasil.
    pub const PT_BR: Self = Self {
        grade: "Mostrar grade",
        encaixe: "Encaixar na grade",
    };
}

/// O que a toolbar devolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoToolbarCanvas {
    /// A grade foi ligada ou desligada.
    Grade(bool),
    /// O encaixe foi ligado ou desligado.
    Encaixe(bool),
}

/// Os dois alternadores do canvas: grade e encaixe na grade. Altera `cfg` e devolve o evento.
pub fn toolbar_do_canvas(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    cfg: &mut ConfigCanvas,
    rotulos: &RotulosToolbarCanvas<'_>,
) -> RespostaMidia<EventoToolbarCanvas> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = Id::new(id_salt);
    let mut evento = None;
    let r = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = e.medidas.vao;
        let g = botao_compacto(
            ui,
            &e,
            (id, "grade"),
            BotaoCompacto::novo(Conteudo::Glifo(Glifo::Grade), rotulos.grade)
                .selecionado(cfg.grade),
        );
        if g.clicked() {
            cfg.grade = !cfg.grade;
            evento = Some(EventoToolbarCanvas::Grade(cfg.grade));
        }
        let s = botao_compacto(
            ui,
            &e,
            (id, "encaixe"),
            BotaoCompacto::novo(Conteudo::Glifo(Glifo::Encaixe), rotulos.encaixe)
                .selecionado(cfg.encaixe),
        );
        if s.clicked() {
            cfg.encaixe = !cfg.encaixe;
            evento = Some(EventoToolbarCanvas::Encaixe(cfg.encaixe));
        }
    });
    RespostaMidia::nova(r.response, evento)
}

// ---------------------------------------------------------------------------------------------
// Lista de camadas
// ---------------------------------------------------------------------------------------------

/// Uma camada (o app é o dono da lista; o topo da lista é a camada de cima).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Camada {
    /// Identidade estável (sobrevive a renomear e reordenar).
    pub id: u64,
    /// Nome exibido.
    pub nome: String,
    /// Aparece no canvas.
    pub visivel: bool,
    /// Não aceita edição.
    pub bloqueada: bool,
}

impl Camada {
    /// Uma camada visível e desbloqueada.
    #[must_use]
    pub fn nova(id: u64, nome: impl Into<String>) -> Self {
        Self {
            id,
            nome: nome.into(),
            visivel: true,
            bloqueada: false,
        }
    }
}

/// Textos da lista de camadas.
#[derive(Debug, Clone, Copy)]
pub struct RotulosCamadas<'a> {
    /// Nome da lista ("Camadas").
    pub lista: &'a str,
    /// Botão do olho quando a camada está visível ("Ocultar camada").
    pub ocultar: &'a str,
    /// Botão do olho quando está oculta ("Mostrar camada").
    pub mostrar: &'a str,
    /// Botão do cadeado quando desbloqueada ("Bloquear camada").
    pub bloquear: &'a str,
    /// Botão do cadeado quando bloqueada ("Desbloquear camada").
    pub desbloquear: &'a str,
    /// "Mover para cima".
    pub subir: &'a str,
    /// "Mover para baixo".
    pub descer: &'a str,
    /// Dica do nome ("F2 ou duplo clique para renomear").
    pub renomear: &'a str,
    /// Estado dito pelo leitor de tela: "oculta".
    pub oculta: &'a str,
    /// Estado dito pelo leitor de tela: "bloqueada".
    pub bloqueada: &'a str,
    /// Lista sem camadas.
    pub vazia: &'a str,
}

impl RotulosCamadas<'static> {
    /// Textos em português do Brasil.
    pub const PT_BR: Self = Self {
        lista: "Camadas",
        ocultar: "Ocultar camada",
        mostrar: "Mostrar camada",
        bloquear: "Bloquear camada",
        desbloquear: "Desbloquear camada",
        subir: "Mover camada para cima",
        descer: "Mover camada para baixo",
        renomear: "F2 ou duplo clique para renomear",
        oculta: "oculta",
        bloqueada: "bloqueada",
        vazia: "Nenhuma camada. Adicione uma para começar.",
    };
}

/// O que a lista de camadas devolve (um por quadro; o app aplica e empilha no desfazer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoCamada {
    /// A camada `indice` virou a ativa.
    Ativou {
        /// Posição na lista.
        indice: usize,
    },
    /// Visibilidade alternada.
    Visibilidade {
        /// Posição na lista.
        indice: usize,
        /// O novo valor.
        visivel: bool,
    },
    /// Bloqueio alternado.
    Bloqueio {
        /// Posição na lista.
        indice: usize,
        /// O novo valor.
        bloqueada: bool,
    },
    /// Renomeada (`Enter` na edição do nome).
    Renomeou {
        /// Posição na lista.
        indice: usize,
        /// Nome de antes (para desfazer).
        antes: String,
        /// Nome novo.
        nome: String,
    },
    /// Movida: `Alt`+↑/↓ ou os botões. `para` é a nova posição.
    Reordenou {
        /// Posição de origem.
        de: usize,
        /// Posição de destino.
        para: usize,
    },
}

/// Edição de nome em curso, guardada entre quadros.
#[derive(Debug, Clone)]
struct RenomeEmCurso {
    indice: usize,
    texto: String,
    focado: bool,
}

/// A lista de camadas: uma linha por camada com olho, cadeado, nome e subir/descer. Uma só
/// parada de Tab por linha (mais os botões); ↑/↓ movem a camada ativa, `Alt`+↑/↓ a reordenam,
/// `Espaço` alterna a visibilidade, `F2` renomeia.
pub fn lista_de_camadas(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    camadas: &[Camada],
    ativa: usize,
    rotulos: &RotulosCamadas<'_>,
) -> RespostaMidia<EventoCamada> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let mut evento = None;
    let resp_grupo = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if camadas.is_empty() {
                ui.label(
                    egui::RichText::new(rotulos.vazia)
                        .font(e.fonte_corpo())
                        .color(e.cor("color-text-secondary")),
                );
            }
            for (i, c) in camadas.iter().enumerate() {
                let viz = (
                    i.checked_sub(1).map(|k| camadas[k].id),
                    camadas.get(i + 1).map(|k| k.id),
                );
                let ev = linha(ui, &e, id, i, c, (camadas.len(), viz), i == ativa, rotulos);
                if ev.is_some() {
                    evento = ev;
                }
            }
        })
        .response;
    RespostaMidia::nova(resp_grupo, evento)
}

#[allow(clippy::too_many_arguments)]
fn linha(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    i: usize,
    c: &Camada,
    (total, vizinhos): (usize, (Option<u64>, Option<u64>)),
    ativa: bool,
    r: &RotulosCamadas<'_>,
) -> Option<EventoCamada> {
    let lado = e.medidas.altura_controle;
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), lado));
    let id_linha = id.with(("linha", c.id));
    let resp = ui.interact(rect, id_linha, Sense::click());
    reter_teclas(ui, id_linha, SETAS);
    let mut ev = None;
    let rename: Option<RenomeEmCurso> = ui.data(|d| d.get_temp(id.with("rename")));
    let renomeando = rename.as_ref().is_some_and(|x| x.indice == i);

    if resp.clicked() {
        ev = Some(EventoCamada::Ativou { indice: i });
        resp.request_focus();
    }
    if resp.double_clicked() {
        ui.data_mut(|d| {
            d.insert_temp(
                id.with("rename"),
                RenomeEmCurso {
                    indice: i,
                    texto: c.nome.clone(),
                    focado: false,
                },
            );
        });
    }
    if resp.has_focus() && !renomeando {
        let (cima, baixo, alt_cima, alt_baixo, espaco, f2) = ui.input_mut(|k| {
            // Alt+seta antes da seta: o egui ignora o modificador extra ao casar o atalho.
            let alt_cima = k.consume_key(Modifiers::ALT, Key::ArrowUp);
            let alt_baixo = k.consume_key(Modifiers::ALT, Key::ArrowDown);
            (
                !alt_cima && k.consume_key(Modifiers::NONE, Key::ArrowUp),
                !alt_baixo && k.consume_key(Modifiers::NONE, Key::ArrowDown),
                alt_cima,
                alt_baixo,
                k.consume_key(Modifiers::NONE, Key::Space),
                k.consume_key(Modifiers::NONE, Key::F2),
            )
        });
        if alt_cima && i > 0 {
            ev = Some(EventoCamada::Reordenou { de: i, para: i - 1 });
        } else if alt_baixo && i + 1 < total {
            ev = Some(EventoCamada::Reordenou { de: i, para: i + 1 });
        } else if cima && i > 0 {
            ev = Some(EventoCamada::Ativou { indice: i - 1 });
            if let Some(v) = vizinhos.0 {
                ui.memory_mut(|m| m.request_focus(id.with(("linha", v))));
            }
        } else if baixo && i + 1 < total {
            ev = Some(EventoCamada::Ativou { indice: i + 1 });
            if let Some(v) = vizinhos.1 {
                ui.memory_mut(|m| m.request_focus(id.with(("linha", v))));
            }
        }
        if espaco {
            ev = Some(EventoCamada::Visibilidade {
                indice: i,
                visivel: !c.visivel,
            });
        }
        if f2 {
            ui.data_mut(|d| {
                d.insert_temp(
                    id.with("rename"),
                    RenomeEmCurso {
                        indice: i,
                        texto: c.nome.clone(),
                        focado: false,
                    },
                );
            });
        }
    }
    let mut estado = c.nome.clone();
    if !c.visivel {
        estado = format!("{estado}, {}", r.oculta);
    }
    if c.bloqueada {
        estado = format!("{estado}, {}", r.bloqueada);
    }
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Other, true, ativa, &estado));

    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if ativa {
            p.rect_filled(rect, 0.0, e.cor("table-row-selected"));
            let marca =
                Rect::from_min_size(rect.min, vec2(e.medidas.largura_foco * 2.0, rect.height()));
            p.rect_filled(marca, 0.0, e.cor("cell-active-mark"));
        } else if resp.hovered() {
            p.rect_filled(rect, 0.0, e.cor("table-row-hover"));
        }
        p.hline(
            rect.x_range(),
            rect.bottom(),
            Stroke::new(e.medidas.borda, e.cor("table-grid")),
        );
        if resp.has_focus() && !renomeando {
            foco_em(ui, e, rect, e.raio(1));
        }
    }

    // Botões da linha: olho, cadeado | nome | subir, descer.
    let mut filho = ui.new_child(
        UiBuilder::new()
            .id_salt(id_linha.with("itens"))
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
    );
    filho.spacing_mut().item_spacing.x = 0.0;
    let olho = botao_compacto(
        &mut filho,
        e,
        "olho",
        BotaoCompacto::novo(
            Conteudo::Glifo(if c.visivel {
                Glifo::Olho
            } else {
                Glifo::Oculto
            }),
            if c.visivel { r.ocultar } else { r.mostrar },
        ),
    );
    if olho.clicked() {
        ev = Some(EventoCamada::Visibilidade {
            indice: i,
            visivel: !c.visivel,
        });
    }
    let cad = botao_compacto(
        &mut filho,
        e,
        "cadeado",
        BotaoCompacto::novo(
            Conteudo::Glifo(if c.bloqueada {
                Glifo::Cadeado
            } else {
                Glifo::CadeadoAberto
            }),
            if c.bloqueada {
                r.desbloquear
            } else {
                r.bloquear
            },
        )
        .selecionado(c.bloqueada),
    );
    if cad.clicked() {
        ev = Some(EventoCamada::Bloqueio {
            indice: i,
            bloqueada: !c.bloqueada,
        });
    }
    let largura_direita = lado * 2.0;
    let area_nome = Rect::from_min_max(
        pos2(filho.cursor().left() + e.medidas.vao, rect.top()),
        pos2(
            rect.right() - largura_direita - e.medidas.vao,
            rect.bottom(),
        ),
    );
    if renomeando {
        if let Some(Some(novo)) = editor_de_nome(ui, e, id, area_nome, rename, c, i) {
            ev = Some(novo);
        }
    } else {
        let cor = if c.visivel {
            e.cor("color-text-primary")
        } else {
            e.cor("color-text-disabled")
        };
        ui.painter().with_clip_rect(area_nome).text(
            area_nome.left_center(),
            egui::Align2::LEFT_CENTER,
            &c.nome,
            e.fonte_corpo(),
            cor,
        );
    }
    let mut dir = ui.new_child(
        UiBuilder::new()
            .id_salt(id_linha.with("ordem"))
            .max_rect(Rect::from_min_max(
                pos2(rect.right() - largura_direita, rect.top()),
                rect.max,
            ))
            .layout(Layout::left_to_right(Align::Center)),
    );
    dir.spacing_mut().item_spacing.x = 0.0;
    let sobe = botao_compacto(
        &mut dir,
        e,
        "sobe",
        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Cima), r.subir)
            .habilitado(i > 0, Some("Já é a camada de cima")),
    );
    if sobe.clicked() {
        ev = Some(EventoCamada::Reordenou { de: i, para: i - 1 });
    }
    let desce = botao_compacto(
        &mut dir,
        e,
        "desce",
        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Baixo), r.descer)
            .habilitado(i + 1 < total, Some("Já é a camada de baixo")),
    );
    if desce.clicked() {
        ev = Some(EventoCamada::Reordenou { de: i, para: i + 1 });
    }
    ev
}

/// O campo de renomear sobre o nome. `Enter` confirma, `Esc` cancela.
fn editor_de_nome(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    area: Rect,
    rename: Option<RenomeEmCurso>,
    c: &Camada,
    i: usize,
) -> Option<Option<EventoCamada>> {
    let mut r = rename?;
    let id_campo = id.with(("nome", c.id));
    let (enter, esc) = ui.input_mut(|k| {
        (
            k.consume_key(Modifiers::NONE, Key::Enter),
            k.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    let campo = TextEdit::singleline(&mut r.texto)
        .id(id_campo)
        .font(e.fonte_corpo())
        .text_color(e.cor("field-fg"))
        .frame(egui::Frame::NONE)
        .margin(Margin::ZERO)
        .event_filter(SETAS)
        .desired_width(area.width());
    ui.painter().rect(
        area.expand2(vec2(e.medidas.vao / 2.0, -e.medidas.borda)),
        e.raio(1),
        e.cor("field-bg"),
        Stroke::new(e.medidas.largura_foco, e.cor("field-border-focus")),
        egui::StrokeKind::Inside,
    );
    let resp = ui.put(area, campo);
    resp.widget_info(|| WidgetInfo::text_edit(true, "", r.texto.as_str(), "Nome da camada"));
    if !r.focado {
        resp.request_focus();
        r.focado = resp.has_focus();
        // Digitar substitui o nome inteiro.
        let mut est = TextEdit::load_state(ui.ctx(), id_campo).unwrap_or_default();
        let fim = r.texto.chars().count();
        est.cursor
            .set_char_range(Some(egui::text::CCursorRange::two(
                egui::text::CCursor::new(0),
                egui::text::CCursor::new(fim),
            )));
        est.store(ui.ctx(), id_campo);
    }
    let perdeu = r.focado && !resp.has_focus();
    let saida = if esc {
        Some(None)
    } else if enter || perdeu {
        let nome = r.texto.trim().to_owned();
        if nome.is_empty() || nome == c.nome {
            Some(None)
        } else {
            Some(Some(EventoCamada::Renomeou {
                indice: i,
                antes: c.nome.clone(),
                nome,
            }))
        }
    } else {
        None
    };
    if saida.is_some() {
        ui.data_mut(|d| d.remove::<RenomeEmCurso>(id.with("rename")));
        if !perdeu {
            ui.memory_mut(|m| m.request_focus(id.with(("linha", c.id))));
        }
    } else {
        ui.data_mut(|d| d.insert_temp(id.with("rename"), r));
    }
    saida
}
