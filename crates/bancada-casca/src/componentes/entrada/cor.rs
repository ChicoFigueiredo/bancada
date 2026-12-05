//! Seletor de cor: amostra com o valor hex e popover com o seletor (matiz, saturação, brilho,
//! opacidade) e o campo hex.

use super::{Campo, Leitura, Opcoes};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Color32, Frame, Margin, Popup, PopupCloseBehavior, Rect, RectAlign, Response, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType, color_picker, pos2, vec2,
};

/// `#RRGGBB`, ou `#RRGGBBAA` se a cor não for opaca.
///
/// ```
/// # use bancada_casca::componentes::entrada::formatar_hex;
/// assert_eq!(formatar_hex([255, 128, 0, 255]), "#FF8000");
/// assert_eq!(formatar_hex([255, 128, 0, 128]), "#FF800080");
/// ```
#[must_use]
pub fn formatar_hex(c: [u8; 4]) -> String {
    if c[3] == 255 {
        format!("#{:02X}{:02X}{:02X}", c[0], c[1], c[2])
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", c[0], c[1], c[2], c[3])
    }
}

/// Lê `#RGB`, `#RRGGBB` ou `#RRGGBBAA` (o `#` é opcional).
///
/// ```
/// # use bancada_casca::componentes::entrada::ler_hex;
/// assert_eq!(ler_hex("#f80"), Some([255, 136, 0, 255]));
/// assert_eq!(ler_hex("FF8000"), Some([255, 128, 0, 255]));
/// assert_eq!(ler_hex("#12"), None);
/// ```
#[must_use]
pub fn ler_hex(texto: &str) -> Option<[u8; 4]> {
    let t = texto.trim().trim_start_matches('#');
    if !t.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let par = |i: usize| u8::from_str_radix(t.get(i..i + 2)?, 16).ok();
    match t.len() {
        3 => {
            let d = |i: usize| u8::from_str_radix(t.get(i..=i)?, 16).ok().map(|v| v * 17);
            Some([d(0)?, d(1)?, d(2)?, 255])
        }
        6 => Some([par(0)?, par(2)?, par(4)?, 255]),
        8 => Some([par(0)?, par(2)?, par(4)?, par(6)?]),
        _ => None,
    }
}

/// Seletor de cor sem rótulo (veja [`Campo::cor`]).
pub fn seletor_de_cor(ui: &mut Ui, cor: &mut [u8; 4]) -> Response {
    Campo::novo("").cor(ui, cor)
}

impl Campo<'_> {
    /// Seletor de cor RGBA (não pré-multiplicado). `changed()` diz que a cor mudou.
    pub fn cor(&self, ui: &mut Ui, cor: &mut [u8; 4]) -> Response {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = self.id_base(ui);
        let hex = formatar_hex(*cor);
        let nome = self.rotulo;
        let antes = *cor;
        let leitura = self.somente_leitura;
        let mut botao = self.envolver(ui, self.textos.formato_invalido, |ui, rid| {
            let amostra = e.medidas.altura_controle - 2.0 * e.medidas.borda;
            let g = ui
                .painter()
                .layout_no_wrap(hex.clone(), e.fonte_mono(), e.cor("field-fg"));
            let tam = vec2(
                amostra + g.size().x + 3.0 * e.medidas.vao,
                e.medidas.altura_controle,
            );
            let (rect, _) = ui.allocate_exact_size(tam, Sense::hover());
            let r = ui.interact(rect, id.with("botao"), Sense::click());
            let ativo = ui.is_enabled();
            let descricao = format!(
                "{} {hex}",
                if nome.is_empty() {
                    self.textos.cor
                } else {
                    nome
                }
            );
            r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ativo, &descricao));
            if ui.is_rect_visible(rect) {
                let fundo = if leitura {
                    e.cor("field-bg-readonly")
                } else if r.hovered() {
                    e.cor("button-quiet-hover")
                } else {
                    e.cor("field-bg")
                };
                ui.painter().rect(
                    rect,
                    e.raio(2),
                    fundo,
                    Stroke::new(
                        e.medidas.borda,
                        if r.has_focus() {
                            e.cor("field-border-focus")
                        } else {
                            e.cor("field-border")
                        },
                    ),
                    StrokeKind::Inside,
                );
                let cor_am = Rect::from_min_size(
                    rect.min + vec2(e.medidas.vao, e.medidas.borda),
                    vec2(amostra, amostra),
                );
                amostra_de_cor(ui, &e, cor_am, *cor);
                ui.painter().galley(
                    pos2(
                        cor_am.right() + e.medidas.vao,
                        rect.center().y - g.size().y / 2.0,
                    ),
                    g,
                    e.cor("field-fg"),
                );
                e.desenhar_foco(ui, &r, e.raio(2));
            }
            (super::ComRotulo::labelled_por(r, rid), false)
        });
        if !leitura {
            let quadro = Frame::new()
                .fill(e.cor("color-popup"))
                .stroke(e.borda())
                .corner_radius(e.raio(3))
                .inner_margin(Margin::same(super::margem(e.medidas.inset / 2.0)))
                .shadow(e.sombra_popup());
            Popup::from_toggle_button_response(&botao)
                .id(id.with("popup"))
                .align(RectAlign::BOTTOM_START)
                .align_alternatives(&[RectAlign::TOP_START, RectAlign::BOTTOM_END])
                .gap(e.medidas.vao)
                .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
                .frame(quadro)
                .show(|ui| {
                    let mut c = Color32::from_rgba_unmultiplied(cor[0], cor[1], cor[2], cor[3]);
                    if color_picker::color_picker_color32(
                        ui,
                        &mut c,
                        color_picker::Alpha::OnlyBlend,
                    ) {
                        *cor = c.to_srgba_unmultiplied();
                    }
                    ui.add_space(e.medidas.vao);
                    let campo = Campo::novo(self.textos.hex)
                        .id(id.with("hex"))
                        .largura(e.medidas.altura_controle * 6.0)
                        .textos(self.textos.clone());
                    campo.editar_validado(
                        ui,
                        cor,
                        &|v: &[u8; 4]| formatar_hex(*v),
                        &|s: &str| ler_hex(s).map_or(Leitura::Invalido, Leitura::Valido),
                        Opcoes {
                            mascara: None,
                            direita: false,
                            reservado: 0.0,
                            teclas: None,
                            extras: None,
                        },
                    );
                });
        }
        if *cor != antes {
            botao.mark_changed();
        }
        botao
    }
}

/// A amostra: a cor sobre um xadrez (`color-surface-3`/`color-surface-1`) quando translúcida.
fn amostra_de_cor(ui: &Ui, e: &EstiloDs, rect: Rect, cor: [u8; 4]) {
    let p = ui.painter();
    let raio = e.raio(1);
    if cor[3] < 255 {
        p.rect_filled(rect, raio, e.cor("color-surface-1"));
        let q = rect.width() / 4.0;
        for i in 0..4 {
            for j in 0..4 {
                if (i + j) % 2 == 0 {
                    p.rect_filled(
                        Rect::from_min_size(
                            rect.min + vec2(i as f32 * q, j as f32 * q),
                            vec2(q, q),
                        )
                        .intersect(rect),
                        0.0,
                        e.cor("color-surface-3"),
                    );
                }
            }
        }
    }
    p.rect_filled(
        rect,
        raio,
        Color32::from_rgba_unmultiplied(cor[0], cor[1], cor[2], cor[3]),
    );
    p.rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("color-border-functional")),
        StrokeKind::Inside,
    );
}
