//! Popover: painel que abre junto de um controle (a âncora), fecha com Esc e com o clique fora,
//! e agrupa o conteúdo em [`secao`]s.

use super::{GRADE, Tinta};
use egui::{
    Context, Frame, Id, Margin, Popup, PopupCloseBehavior, RectAlign, Response, RichText, Ui,
};
use std::hash::Hash;

/// Largura mínima do conteúdo de um popover, em pontos.
pub const LARGURA_MINIMA: f32 = 240.0;

fn id_do(id: impl Hash + std::fmt::Debug) -> Id {
    Id::new(("bancada-popover", id))
}

/// O popover `id` está aberto?
#[must_use]
pub fn popover_aberto(ctx: &Context, id: impl Hash + std::fmt::Debug) -> bool {
    Popup::is_id_open(ctx, id_do(id))
}

/// Há algum popover (ou menu) aberto no `Context`?
#[must_use]
pub fn algum_popover_aberto(ctx: &Context) -> bool {
    Popup::is_any_open(ctx)
}

/// Abre o popover `id` (fecha os outros).
pub fn abrir_popover(ctx: &Context, id: impl Hash + std::fmt::Debug) {
    Popup::open_id(ctx, id_do(id));
}

/// Fecha o popover `id`.
pub fn fechar_popover(ctx: &Context, id: impl Hash + std::fmt::Debug) {
    Popup::close_id(ctx, id_do(id));
}

/// Mostra um popover abaixo de `ancora`. O clique na âncora alterna; Esc e o clique fora fecham;
/// o clique dentro mantém aberto. Devolve o que o `conteudo` devolveu, ou `None` se fechado.
///
/// O estado (aberto ou fechado) fica na memória do egui, pelo `id`. Não ponha `ComboBox` nem
/// outro `Popup` dentro: o egui mantém um popup aberto por vez.
pub fn popover<R>(
    _ui: &mut Ui,
    ancora: &Response,
    id: impl Hash + std::fmt::Debug,
    conteudo: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let t = Tinta::do_contexto(&ancora.ctx);
    let moldura = Frame::new()
        .fill(t.superficie_1)
        .stroke(egui::Stroke::new(1.0, t.borda_forte))
        .corner_radius(t.raio_l)
        .inner_margin(Margin::same(12))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: egui::Color32::from_black_alpha(48),
        });
    Popup::from_toggle_button_response(ancora)
        .id(id_do(id))
        .align(RectAlign::BOTTOM_START)
        .align_alternatives(&[
            RectAlign::BOTTOM_END,
            RectAlign::TOP_START,
            RectAlign::TOP_END,
        ])
        .gap(GRADE)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(moldura)
        .show(|ui| {
            ui.set_min_width(LARGURA_MINIMA);
            conteudo(ui)
        })
        .map(|r| r.inner)
}

/// Cabeçalho de seção dentro de um popover (ou de qualquer painel): título pequeno em tinta
/// suave, com um respiro acima, exceto na primeira linha.
pub fn secao(ui: &mut Ui, titulo: &str) -> Response {
    let t = Tinta::do_contexto(ui.ctx());
    if ui.cursor().top() > ui.min_rect().top() + 0.5 {
        ui.add_space(2.0 * GRADE);
    }
    let r = ui.label(RichText::new(titulo).size(11.0).strong().color(t.suave));
    ui.add_space(GRADE);
    r
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::componentes::testes::{clicar, executar, tecla};

    fn desenha(ui: &mut Ui, aberto: &mut Option<bool>) -> Response {
        let ancora = ui.button("Exibir");
        let r = popover(ui, &ancora, "exibir", |ui| {
            secao(ui, "Profundidade");
            ui.label("conteúdo");
        });
        *aberto = Some(r.is_some());
        ancora
    }

    #[test]
    fn clicar_na_ancora_abre_e_esc_fecha() {
        let ctx = egui::Context::default();
        let mut aberto = None;
        let mut centro = egui::Pos2::ZERO;
        executar(&ctx, |ui| centro = desenha(ui, &mut aberto).rect.center());
        assert!(!popover_aberto(&ctx, "exibir"));
        clicar(&ctx, centro, |ui| {
            desenha(ui, &mut aberto);
        });
        assert!(popover_aberto(&ctx, "exibir"));
        assert_eq!(aberto, Some(true));
        tecla(&ctx, egui::Key::Escape, |ui| {
            desenha(ui, &mut aberto);
        });
        assert!(!popover_aberto(&ctx, "exibir"));
    }

    #[test]
    fn clique_fora_fecha() {
        let ctx = egui::Context::default();
        let mut aberto = None;
        executar(&ctx, |ui| {
            desenha(ui, &mut aberto);
        });
        abrir_popover(&ctx, "exibir");
        executar(&ctx, |ui| {
            desenha(ui, &mut aberto);
        });
        assert_eq!(aberto, Some(true));
        clicar(&ctx, egui::pos2(700.0, 500.0), |ui| {
            desenha(ui, &mut aberto);
        });
        assert!(!popover_aberto(&ctx, "exibir"));
    }
}
