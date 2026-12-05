//! Accordion: seções com cabeçalho recolhível; uma ou várias abertas.

use super::comum::{Lado, consumir, seta, travar_setas};
use crate::componentes::estilo::EstiloDs;
use egui::{Id, Key, Response, Sense, Ui, WidgetInfo, WidgetType, vec2};
use std::hash::Hash;

/// Quantas seções podem estar abertas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModoDoAccordion {
    /// Abrir uma fecha as outras.
    #[default]
    Uma,
    /// Cada seção abre e fecha sozinha.
    Varias,
}

/// Cabeçalho recolhível (usado pelo accordion e pelo inspetor): linha inteira clicável, seta,
/// título. `aberta` alterna com clique, Enter ou Espaço. Devolve a resposta; `clicked()` quando
/// alternou.
pub(crate) fn cabecalho_recolhivel(ui: &mut Ui, id: Id, titulo: &str, aberta: bool) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), e.medidas.altura_controle),
        Sense::hover(),
    );
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| WidgetInfo::selected(WidgetType::CollapsingHeader, true, aberta, titulo));
    let p = ui.painter();
    if resp.hovered() || resp.is_pointer_button_down_on() {
        p.rect_filled(rect, e.raio(2), e.cor("button-quiet-hover"));
    }
    let x = rect.left() + e.medidas.respiro_controle;
    seta(
        p,
        vec2(x + 4.0, rect.center().y).to_pos2(),
        8.0,
        if aberta { Lado::Baixo } else { Lado::Direita },
        e.cor("color-text-secondary"),
    );
    p.text(
        egui::pos2(x + e.medidas.icone_p + e.medidas.vao, rect.center().y),
        egui::Align2::LEFT_CENTER,
        titulo,
        e.fonte_corpo(),
        e.cor("color-text-primary"),
    );
    e.desenhar_foco(ui, &resp, e.raio(2));
    resp
}

/// Accordion com `titulos.len()` seções. `abertas` (uma flag por seção, redimensionada se
/// preciso) é do app. `corpo(ui, i)` desenha o corpo da seção aberta `i`. Teclado: Tab entre
/// cabeçalhos; ↑/↓, Home e End também os percorrem; Enter/Espaço alternam. Devolve o índice da
/// seção cujo cabeçalho alternou neste quadro.
pub fn accordion(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    modo: ModoDoAccordion,
    abertas: &mut Vec<bool>,
    titulos: &[&str],
    mut corpo: impl FnMut(&mut Ui, usize),
) -> Option<usize> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let base = ui.make_persistent_id(id_salt);
    abertas.resize(titulos.len(), false);
    if modo == ModoDoAccordion::Uma {
        let mut vistas = false;
        for a in abertas.iter_mut() {
            if *a && vistas {
                *a = false;
            }
            vistas |= *a;
        }
    }
    let id_de = |i: usize| base.with(i);
    let mut alternou = None;
    for (i, t) in titulos.iter().enumerate() {
        travar_setas(ui, id_de(i), false, true);
        let r = cabecalho_recolhivel(ui, id_de(i), t, abertas[i]);
        if r.has_focus() {
            let alvo = if consumir(ui, Key::ArrowDown) {
                Some((i + 1).min(titulos.len() - 1))
            } else if consumir(ui, Key::ArrowUp) {
                Some(i.saturating_sub(1))
            } else if consumir(ui, Key::Home) {
                Some(0)
            } else if consumir(ui, Key::End) {
                Some(titulos.len() - 1)
            } else {
                None
            };
            if let Some(a) = alvo {
                ui.memory_mut(|m| m.request_focus(id_de(a)));
            }
        }
        if r.clicked() {
            let nova = !abertas[i];
            if modo == ModoDoAccordion::Uma {
                abertas.iter_mut().for_each(|a| *a = false);
            }
            abertas[i] = nova;
            alternou = Some(i);
        }
        if abertas[i] {
            ui.indent(id_de(i).with("corpo"), |ui| {
                ui.add_space(e.medidas.vao);
                corpo(ui, i);
                ui.add_space(e.medidas.vao);
            });
        }
        ui.painter().hline(
            ui.min_rect().x_range(),
            ui.cursor().top(),
            egui::Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
        );
    }
    alternou
}
