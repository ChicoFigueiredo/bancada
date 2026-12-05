//! Painel flutuante: painel não modal que o usuário move (arrasto ou Alt+setas) sem tirar o
//! foco do trabalho; fecha com o botão ou Esc (com o foco dentro).

use crate::componentes::estilo::EstiloDs;
use egui::{
    Align2, Area, Context, CornerRadius, Frame, Id, Key, Order, Pos2, Rect, Sense, Ui, WidgetInfo,
    WidgetType, pos2, vec2,
};

/// Estado do painel flutuante, do app.
#[derive(Debug, Clone, PartialEq)]
pub struct EstadoDoPainel {
    /// Aberto?
    pub aberto: bool,
    /// Canto superior esquerdo.
    pub pos: Pos2,
    acionador: Option<Id>,
}

impl EstadoDoPainel {
    /// Painel fechado, que abrirá em `pos`.
    #[must_use]
    pub fn em(pos: Pos2) -> Self {
        Self {
            aberto: false,
            pos,
            acionador: None,
        }
    }

    /// Abre; o foco volta ao widget com foco agora quando o painel fechar.
    pub fn abrir(&mut self, ctx: &Context) {
        self.aberto = true;
        self.acionador = ctx.memory(|m| m.focused());
    }
}

/// O que o painel pediu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDoPainel {
    /// Fechou (botão ou Esc).
    Fechou,
}

/// Desenha o painel flutuante `id` com `titulo` e `largura`. A barra de título arrasta; com
/// foco nela, Alt+setas movem 8 pontos (Shift: 32). Esc com o foco dentro (ou na barra) fecha e
/// devolve o foco ao acionador. `rotulo_fechar` é o nome acessível do botão de fechar.
pub fn painel_flutuante<R>(
    ctx: &Context,
    id: Id,
    titulo: &str,
    rotulo_fechar: &str,
    largura: f32,
    estado: &mut EstadoDoPainel,
    conteudo: impl FnOnce(&mut Ui) -> R,
) -> (Option<R>, Option<EventoDoPainel>) {
    if !estado.aberto {
        return (None, None);
    }
    let e = EstiloDs::do_contexto(ctx);
    let tela = ctx.content_rect();
    let barra_h = e
        .medidas
        .altura_cabecalho_painel
        .max(e.medidas.altura_controle);
    let (id_barra, id_fechar) = (id.with("barra"), id.with("fechar"));
    let mut fechou = false;
    let mut mover = vec2(0.0, 0.0);
    let raio = e.raio(3);
    let moldura = Frame::new()
        .fill(e.cor("float-bg"))
        .stroke(e.borda())
        .corner_radius(raio)
        .shadow(e.sombra_popup());
    let resultado = Area::new(id)
        .order(Order::Middle)
        .fixed_pos(estado.pos)
        .constrain(false)
        .show(ctx, |ui| {
            moldura
                .show(ui, |ui| {
                    ui.set_width(largura);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    let (barra, _) = ui.allocate_exact_size(vec2(largura, barra_h), Sense::hover());
                    let resp = ui.interact(barra, id_barra, Sense::click_and_drag());
                    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, titulo));
                    mover += resp.drag_delta();
                    super::comum::travar_setas(ui, id_barra, true, true);
                    if resp.has_focus() {
                        let passo = if ui.input(|i| i.modifiers.shift) {
                            32.0
                        } else {
                            8.0
                        };
                        let alt = |k: Key| {
                            ui.input_mut(|i| {
                                i.consume_key(egui::Modifiers::ALT, k)
                                    || i.consume_key(
                                        egui::Modifiers::ALT | egui::Modifiers::SHIFT,
                                        k,
                                    )
                            })
                        };
                        if alt(Key::ArrowLeft) {
                            mover.x -= passo;
                        } else if alt(Key::ArrowRight) {
                            mover.x += passo;
                        } else if alt(Key::ArrowUp) {
                            mover.y -= passo;
                        } else if alt(Key::ArrowDown) {
                            mover.y += passo;
                        }
                    }
                    let x_rect = Rect::from_min_size(
                        pos2(barra.right() - barra_h, barra.top()),
                        vec2(barra_h, barra_h),
                    );
                    let xr = ui.interact(x_rect, id_fechar, Sense::click());
                    xr.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, rotulo_fechar));
                    fechou |= xr.clicked();
                    let p = ui.painter();
                    let topo = CornerRadius {
                        nw: raio.nw,
                        ne: raio.ne,
                        sw: 0,
                        se: 0,
                    };
                    p.rect_filled(barra, topo, e.cor("dock-header-bg"));
                    p.text(
                        pos2(barra.left() + e.medidas.respiro_controle, barra.center().y),
                        Align2::LEFT_CENTER,
                        titulo,
                        e.fonte_corpo(),
                        e.cor("color-text-primary"),
                    );
                    if xr.hovered() {
                        p.rect_filled(
                            x_rect.shrink(e.medidas.vao),
                            e.raio(2),
                            e.cor("button-quiet-hover"),
                        );
                    }
                    let (c, s) = (x_rect.center(), e.medidas.icone_p / 4.0);
                    let tr = egui::Stroke::new(1.5, e.cor("color-text-secondary"));
                    p.line_segment([c + vec2(-s, -s), c + vec2(s, s)], tr);
                    p.line_segment([c + vec2(-s, s), c + vec2(s, -s)], tr);
                    e.desenhar_foco(ui, &resp, e.raio(2));
                    e.desenhar_foco(ui, &xr, e.raio(2));
                    Frame::new()
                        .inner_margin(e.medidas.inset)
                        .show(ui, |ui| {
                            ui.set_width(largura - 2.0 * e.medidas.inset);
                            conteudo(ui)
                        })
                        .inner
                })
                .inner
        });
    let area = resultado.response.rect;
    let chave = id.with("foco-dentro");
    let dentro_agora = ctx.memory(|m| m.focused()).is_some_and(|f| {
        f == id_barra
            || f == id_fechar
            || ctx
                .read_response(f)
                .is_some_and(|r| area.contains(r.rect.center()))
    });
    // O egui tira o foco do widget ao apertar Esc, antes de nós: vale o foco do quadro anterior.
    let dentro_antes: bool = ctx.data(|d| d.get_temp(chave)).unwrap_or(false);
    ctx.data_mut(|d| d.insert_temp(chave, dentro_agora));
    if (dentro_agora || dentro_antes)
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
    {
        fechou = true;
    }
    let maximo = pos2(
        (tela.right() - largura).max(tela.left()),
        (tela.bottom() - barra_h).max(tela.top()),
    );
    estado.pos = (estado.pos + mover).clamp(tela.min, maximo);
    let mut evento = None;
    if fechou {
        estado.aberto = false;
        if let Some(a) = estado.acionador.take() {
            ctx.memory_mut(|m| m.request_focus(a));
        }
        evento = Some(EventoDoPainel::Fechou);
    }
    (Some(resultado.inner), evento)
}
