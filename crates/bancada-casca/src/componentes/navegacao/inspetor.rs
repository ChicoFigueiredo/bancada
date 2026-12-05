//! Inspetor: pares rótulo/valor em grade, em seções recolhíveis.

use super::accordion::cabecalho_recolhivel;
use crate::componentes::estilo::EstiloDs;
use egui::{Grid, Id, Response, RichText, Ui};
use std::hash::Hash;

/// Seção recolhível do inspetor. `aberta` é do app. O `conteudo` recebe a grade: use
/// [`linha_do_inspetor`] e [`par_do_inspetor`]. Devolve a resposta do cabeçalho (`clicked()` ao
/// alternar; Enter/Espaço com foco também).
pub fn secao_do_inspetor(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    titulo: &str,
    aberta: &mut bool,
    conteudo: impl FnOnce(&mut Ui),
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id: Id = ui.make_persistent_id(id_salt);
    let r = cabecalho_recolhivel(ui, id, titulo, *aberta);
    if r.clicked() {
        *aberta = !*aberta;
    }
    if *aberta {
        ui.indent(id.with("corpo"), |ui| {
            Grid::new(id.with("grade"))
                .num_columns(2)
                .spacing([e.medidas.vao_grupo, e.medidas.vao])
                .show(ui, |ui| conteudo(ui));
        });
    }
    r
}

/// Uma linha da grade: rótulo (suave) e valor desenhado pelo `valor`.
pub fn linha_do_inspetor(ui: &mut Ui, rotulo: &str, valor: impl FnOnce(&mut Ui)) {
    let e = EstiloDs::do_contexto(ui.ctx());
    ui.label(
        RichText::new(rotulo)
            .font(e.fonte_auxiliar())
            .color(e.cor("field-label")),
    );
    valor(ui);
    ui.end_row();
}

/// Uma linha de texto: valor longo é truncado com a dica do valor inteiro; `vazio` aparece suave
/// quando o valor é vazio.
pub fn par_do_inspetor(ui: &mut Ui, rotulo: &str, valor: &str, vazio: &str) {
    let e = EstiloDs::do_contexto(ui.ctx());
    linha_do_inspetor(ui, rotulo, |ui| {
        if valor.is_empty() {
            ui.label(
                RichText::new(vazio)
                    .font(e.fonte_corpo())
                    .color(e.cor("color-text-secondary")),
            );
        } else {
            ui.add(
                egui::Label::new(
                    RichText::new(valor)
                        .font(e.fonte_corpo())
                        .color(e.cor("color-text-primary")),
                )
                .truncate(),
            )
            .on_hover_text(valor);
        }
    });
}
