//! Carregando (spinner com rótulo), skeleton e barra de progresso.
//!
//! **Movimento.** O egui 0.36 não lê a preferência de "reduzir movimento" do sistema; o que ele
//! tem é `Style::animation_time` (zero desliga as transições do próprio egui). Estes
//! componentes tratam `animation_time == 0` ou [`definir_movimento_reduzido`] como movimento
//! reduzido: spinner, skeleton e progresso indeterminado ficam estáticos (e não pedem repintura).

use super::comum::{Urgencia, anunciar, botao, movimento_reduzido};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Key, Pos2, Response, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo,
    WidgetType, vec2,
};
use std::time::Duration;

#[allow(unused_imports)]
use super::comum::definir_movimento_reduzido;

/// Período do giro do spinner, do pulso do skeleton e da ida e volta do indeterminado.
const PERIODO_S: f64 = 1.2;

fn pedir_quadro(ui: &Ui) {
    ui.ctx().request_repaint_after(Duration::from_millis(33));
}

/// Spinner com rótulo ("Carregando projetos…"). O rótulo é obrigatório: o giro não diz o quê.
/// Estático com movimento reduzido. Anuncia o rótulo como região ao vivo gentil.
pub fn carregando(ui: &mut Ui, rotulo: &str) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let lado = e.fonte_corpo().size * 1.3;
    let reduzido = movimento_reduzido(ui.ctx());
    let r = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = e.medidas.vao_grupo;
            let (rect, _) = ui.allocate_exact_size(vec2(lado, lado), Sense::hover());
            if ui.is_rect_visible(rect) {
                let fase = if reduzido {
                    0.0
                } else {
                    pedir_quadro(ui);
                    (ui.input(|i| i.time) / PERIODO_S).fract() * std::f64::consts::TAU
                };
                let traco = (lado / 8.0).max(2.0);
                let raio = lado / 2.0 - traco;
                ui.painter().circle_stroke(
                    rect.center(),
                    raio,
                    Stroke::new(traco, e.cor("progress-track")),
                );
                let pontos: Vec<Pos2> = (0..=24)
                    .map(|k| {
                        let a = fase + std::f64::consts::PI * 1.5 * f64::from(k) / 24.0;
                        rect.center() + raio * vec2(a.cos() as f32, a.sin() as f32)
                    })
                    .collect();
                ui.painter().add(Shape::line(
                    pontos,
                    Stroke::new(traco, e.cor("progress-fill")),
                ));
            }
            ui.label(RichText::new(rotulo).color(e.cor("color-text-secondary")));
        })
        .response;
    r.widget_info(|| WidgetInfo::labeled(WidgetType::ProgressIndicator, true, rotulo));
    anunciar(ui, ("carregando", rotulo), rotulo, Urgencia::Gentil);
    r
}

/// A cor do skeleton neste instante: `skeleton-bg`, pulsando devagar até `color-surface-4`
/// (parada com movimento reduzido).
fn cor_do_skeleton(ui: &Ui, e: &EstiloDs) -> egui::Color32 {
    let base = e.cor("skeleton-bg");
    if movimento_reduzido(ui.ctx()) {
        return base;
    }
    pedir_quadro(ui);
    let t = (ui.input(|i| i.time) / (PERIODO_S * 1.5)).fract() * std::f64::consts::TAU;
    let f = ((t.sin() as f32) * 0.5 + 0.5) * 0.6;
    base.lerp_to_gamma(e.cor("color-surface-4"), f)
}

/// Um bloco de skeleton do tamanho do conteúdo que vai chegar. `nivel_raio` 0 a 4 (0 reto, 4
/// quase círculo para avatares quadrados). Decorativo: use dentro de [`skeleton_linhas`] ou
/// rotule o conjunto no app.
pub fn skeleton_bloco(ui: &mut Ui, tamanho: Vec2, nivel_raio: u8) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let (rect, r) = ui.allocate_exact_size(tamanho, Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect_filled(rect, e.raio(nivel_raio), cor_do_skeleton(ui, &e));
    }
    r
}

/// `linhas` barras de texto de skeleton (a última com 60% da largura). `rotulo` é o nome
/// acessível do conjunto ("Carregando lista de projetos").
pub fn skeleton_linhas(ui: &mut Ui, rotulo: &str, linhas: usize) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let altura = e.fonte_corpo().size;
    let r = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing.y = e.medidas.vao_grupo;
            let largura = ui.available_width();
            for k in 0..linhas {
                let w = if k + 1 == linhas && linhas > 1 {
                    largura * 0.6
                } else {
                    largura
                };
                skeleton_bloco(ui, vec2(w, altura), 1);
            }
        })
        .response;
    r.widget_info(|| WidgetInfo::labeled(WidgetType::ProgressIndicator, true, rotulo));
    r
}

/// O que aconteceu com a barra de progresso neste quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDeProgresso {
    /// Nada.
    Nenhum,
    /// O usuário pediu para cancelar (botão ou Escape com o foco nele). O app interrompe o
    /// trabalho e decide o que mostrar (restaurar, descartar parcial).
    Cancelar,
}

/// Barra de progresso determinada (`fracao` 0 a 1) ou indeterminada (`None`), com rótulo,
/// valor ("42%", "12 de 40") e cancelamento opcional.
#[derive(Debug, Clone)]
pub struct Progresso<'a> {
    fracao: Option<f32>,
    rotulo: &'a str,
    valor: Option<&'a str>,
    cancelar: &'a str,
}

impl<'a> Progresso<'a> {
    /// Barra com o rótulo ("Importando arquivos"). `fracao` fora de 0 a 1 é limitado.
    #[must_use]
    pub fn novo(rotulo: &'a str, fracao: Option<f32>) -> Self {
        Self {
            fracao: fracao.map(|f| {
                if f.is_finite() {
                    f.clamp(0.0, 1.0)
                } else {
                    0.0
                }
            }),
            rotulo,
            valor: None,
            cancelar: "",
        }
    }

    /// Texto do valor à direita do rótulo, já localizado ("12 de 40", "30 s restantes"). Sem
    /// ele, a barra determinada mostra a porcentagem inteira ("42%").
    #[must_use]
    pub fn valor(mut self, texto: &'a str) -> Self {
        self.valor = Some(texto);
        self
    }

    /// Mostra o botão de cancelar com este rótulo ("Cancelar importação").
    #[must_use]
    pub fn cancelavel(mut self, rotulo: &'a str) -> Self {
        self.cancelar = rotulo;
        self
    }

    /// Desenha na largura disponível.
    pub fn mostrar(self, ui: &mut Ui) -> EventoDeProgresso {
        let e = EstiloDs::do_contexto(ui.ctx());
        let porcentagem = self.fracao.map(|f| (f * 100.0).round() as u32);
        let valor = match (self.valor, porcentagem) {
            (Some(v), _) => v.to_owned(),
            (None, Some(p)) => format!("{p}%"),
            (None, None) => String::new(),
        };
        let mut evento = EventoDeProgresso::Nenhum;
        let r = ui
            .vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(self.rotulo).color(e.cor("color-text-primary")));
                    if !valor.is_empty() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                RichText::new(&valor)
                                    .font(e.fonte_mono())
                                    .color(e.cor("color-text-secondary")),
                            );
                        });
                    }
                });
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = e.medidas.vao_grupo;
                    let reserva = if self.cancelar.is_empty() {
                        0.0
                    } else {
                        let g = ui.painter().layout_no_wrap(
                            self.cancelar.to_owned(),
                            e.fonte_corpo(),
                            egui::Color32::PLACEHOLDER,
                        );
                        g.size().x + 2.0 * e.medidas.respiro_controle + e.medidas.vao_grupo
                    };
                    let largura = (ui.available_width() - reserva).max(40.0);
                    let altura = (e.medidas.vao * 1.25).max(6.0);
                    self.barra(ui, &e, vec2(largura, altura));
                    if !self.cancelar.is_empty() {
                        let b = botao(ui, self.cancelar, false, true, "");
                        if b.clicked()
                            || (b.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)))
                        {
                            evento = EventoDeProgresso::Cancelar;
                        }
                    }
                });
            })
            .response;
        r.widget_info(|| {
            let mut i = WidgetInfo::labeled(WidgetType::ProgressIndicator, true, self.rotulo);
            i.value = self.fracao.map(|f| f64::from(f * 100.0));
            i.current_text_value = Some(valor.clone()).filter(|v| !v.is_empty());
            i
        });
        if porcentagem == Some(100) {
            anunciar(
                ui,
                ("progresso", self.rotulo),
                &format!("{} {valor}", self.rotulo),
                Urgencia::Gentil,
            );
        }
        evento
    }

    fn barra(&self, ui: &mut Ui, e: &EstiloDs, tamanho: Vec2) {
        let (rect, _) = ui.allocate_exact_size(tamanho, Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let raio = rect.height() / 2.0;
        let p = ui.painter();
        p.rect_filled(rect, raio, e.cor("progress-track"));
        let fill = e.cor("progress-fill");
        match self.fracao {
            Some(f) if f > 0.0 => {
                let mut r = rect;
                r.set_width((rect.width() * f).max(rect.height()));
                p.rect_filled(r, raio, fill);
            }
            Some(_) => {}
            None => {
                let largura = rect.width() * 0.35;
                let t = if movimento_reduzido(ui.ctx()) {
                    0.5
                } else {
                    pedir_quadro(ui);
                    let x = (ui.input(|i| i.time) / (PERIODO_S * 2.0)).fract() * 2.0;
                    let x = if x > 1.0 { 2.0 - x } else { x };
                    // suaviza as pontas da ida e volta
                    x * x * (3.0 - 2.0 * x)
                };
                let x0 = rect.left() + (rect.width() - largura) * t as f32;
                let seg = egui::Rect::from_min_size(
                    egui::pos2(x0, rect.top()),
                    vec2(largura, rect.height()),
                );
                p.rect(seg, raio, fill, Stroke::NONE, StrokeKind::Inside);
            }
        }
    }
}
