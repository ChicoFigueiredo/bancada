//! O cartão da ficha ao lado da demonstração, o índice de busca e utilitários de layout.

use crate::eixos::nome_do_estado;
use crate::ficha::Ficha;
use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::egui::{self, Align, Layout, RichText, vec2};

/// Uma ficha com a família onde mora (para a busca).
#[derive(Clone, Copy)]
pub struct Entrada {
    pub familia_id: &'static str,
    pub familia: &'static str,
    pub ficha: &'static Ficha,
}

impl Entrada {
    /// O texto onde a busca procura: nome, API, tokens, variantes, estados e propósito.
    pub fn palheiro(&self) -> String {
        let f = self.ficha;
        let estados: Vec<String> = f
            .estados
            .iter()
            .flat_map(|e| [nome_do_estado(*e).to_owned(), format!("{e:?}")])
            .collect();
        format!(
            "{} {} {} {} {} {} {}",
            f.nome,
            f.api,
            f.tokens.join(" "),
            f.variantes.join(" "),
            estados.join(" "),
            f.proposito,
            self.familia
        )
        .to_lowercase()
    }
}

/// Todas as palavras da consulta aparecem no palheiro (sem distinguir maiúsculas).
pub fn casa(palheiro: &str, consulta: &str) -> bool {
    consulta
        .to_lowercase()
        .split_whitespace()
        .all(|p| palheiro.contains(p))
}

/// Desenha o cartão de uma ficha, com o botão "Copiar exemplo".
pub fn cartao(ui: &mut egui::Ui, f: &Ficha) {
    let e = EstiloDs::do_contexto(ui.ctx());
    egui::Frame::new()
        .fill(e.cor("color-surface-2"))
        .stroke(egui::Stroke::new(
            e.medidas.borda,
            e.cor("color-border-visual"),
        ))
        .corner_radius(e.raio(3))
        .inner_margin(egui::Margin::same(e.medidas.inset.round() as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(f.nome).font(e.fonte_titulo()).strong());
            ui.label(
                RichText::new(f.api)
                    .font(e.fonte_mono())
                    .color(e.cor("color-text-secondary")),
            );
            ui.add_space(e.medidas.vao);
            ui.label(f.proposito);
            secao(ui, &e, "Quando usar", |ui| {
                ui.label(f.quando_usar);
            });
            if !f.variantes.is_empty() {
                secao(ui, &e, "Variantes", |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for v in f.variantes {
                            chip(ui, &e, v);
                        }
                    });
                });
            }
            if !f.estados.is_empty() {
                secao(ui, &e, "Estados aplicáveis", |ui| {
                    ui.horizontal_wrapped(|ui| {
                        for s in f.estados {
                            chip(ui, &e, nome_do_estado(*s));
                        }
                    });
                });
            }
            if !f.tokens.is_empty() {
                secao(ui, &e, "Tokens", |ui| tokens(ui, &e, f.tokens));
            }
            secao(ui, &e, "Teclado e ponteiro", |ui| {
                ui.label(f.teclado);
            });
            secao(ui, &e, "Acessibilidade e i18n", |ui| {
                ui.label(f.acessibilidade);
            });
            secao(ui, &e, "Exemplo", |ui| {
                ui.label(RichText::new(f.exemplo).font(e.fonte_mono()));
                if ui
                    .button("Copiar exemplo")
                    .on_hover_text("Copia o código para a área de transferência")
                    .clicked()
                {
                    ui.ctx().copy_text(f.exemplo.to_owned());
                }
            });
        });
}

fn secao(ui: &mut egui::Ui, e: &EstiloDs, titulo: &str, corpo: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(e.medidas.vao);
    ui.label(
        RichText::new(titulo)
            .font(e.fonte_auxiliar())
            .strong()
            .color(e.cor("color-text-secondary")),
    );
    corpo(ui);
}

fn chip(ui: &mut egui::Ui, e: &EstiloDs, texto: &str) {
    egui::Frame::new()
        .fill(e.cor("color-neutral-subtle"))
        .corner_radius(e.raio(1))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(texto).font(e.fonte_auxiliar()));
        });
}

/// Os tokens com a amostra da cor resolvida no tema em vigor (um nome que o tema não conhece
/// aparece riscado, sem amostra).
fn tokens(ui: &mut egui::Ui, e: &EstiloDs, nomes: &[&str]) {
    ui.horizontal_wrapped(|ui| {
        for n in nomes {
            let cor = e.tentar_cor(n);
            let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
            if let Some(c) = cor {
                ui.painter().rect_filled(r, e.raio(1), c);
                ui.painter().rect_stroke(
                    r,
                    e.raio(1),
                    egui::Stroke::new(1.0, e.cor("color-border-visual")),
                    egui::StrokeKind::Inside,
                );
            }
            let t = RichText::new(*n).font(e.fonte_mono());
            ui.label(if cor.is_some() { t } else { t.strikethrough() });
        }
    });
}

/// Duas colunas rolantes lado a lado (a primeira com `fracao` da largura). `espelhar` troca a
/// ordem (RTL simulado).
pub fn duas_colunas(
    ui: &mut egui::Ui,
    fracao: f32,
    espelhar: bool,
    mut principal: impl FnMut(&mut egui::Ui),
    mut lateral: impl FnMut(&mut egui::Ui),
) {
    let vao = ui.spacing().item_spacing.x;
    let total = ui.available_width() - vao;
    let altura = ui.available_height().clamp(240.0, 4000.0);
    let (w1, w2) = (total * fracao, total * (1.0 - fracao));
    let ordem = if espelhar {
        Layout::right_to_left(Align::Min)
    } else {
        Layout::left_to_right(Align::Min)
    };
    ui.with_layout(ordem, |ui| {
        let coluna = |ui: &mut egui::Ui, w: f32, id: &str, f: &mut dyn FnMut(&mut egui::Ui)| {
            ui.allocate_ui_with_layout(vec2(w, altura), Layout::top_down(Align::Min), |ui| {
                egui::ScrollArea::vertical()
                    .id_salt(id)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(w - 12.0);
                        f(ui);
                    });
            });
        };
        coluna(ui, w1, "coluna-principal", &mut principal);
        coluna(ui, w2, "coluna-lateral", &mut lateral);
    });
}
