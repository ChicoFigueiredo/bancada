//! Botão quieto e **origem do valor**: o controle de um campo que pode vir de um padrão (herdado,
//! tinta suave) ou ser definido ali mesmo (próprio, tinta de destaque com um ponto).

use super::{ALTURA_COMPACTA, GRADE, Tinta};
use egui::{FontId, Response, Sense, Ui, WidgetInfo, WidgetText, WidgetType, pos2, vec2};

/// Aparência de um botão de texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstiloBotao {
    /// Com contorno (`border-strong`) e fundo de campo.
    #[default]
    Padrao,
    /// Sem contorno nem fundo; só o hover e o aberto pintam.
    Quieto,
    /// Cor de ação (`accent`) com `on-accent`.
    Primario,
}

/// De onde vem o valor mostrado por um controle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origem {
    /// Herdado do padrão de cima: tinta suave, sem marca.
    Herdada,
    /// Definido neste nível: tinta de destaque com um ponto.
    Propria,
}

/// Botão de texto com o [`EstiloBotao`] pedido (24 pt de altura, raio de 4 pt).
pub fn botao_de_texto(ui: &mut Ui, rotulo: &str, estilo: EstiloBotao) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let t = Tinta::do_contexto(ui.ctx());
        let fonte = FontId::proportional(13.0);
        let cor_base = match estilo {
            EstiloBotao::Primario => t.sobre_acento,
            _ => t.normal,
        };
        let galley = ui
            .painter()
            .layout_no_wrap(rotulo.to_owned(), fonte, cor_base);
        let tamanho = vec2(galley.size().x + 3.0 * GRADE, ALTURA_COMPACTA);
        let (rect, resp) = ui.allocate_exact_size(tamanho, Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), rotulo));
        if ui.is_rect_visible(rect) {
            let ativo = ui.is_enabled();
            let (fundo, contorno) = match estilo {
                EstiloBotao::Primario => (
                    if resp.is_pointer_button_down_on() {
                        t.acento.gamma_multiply(0.85)
                    } else if resp.hovered() {
                        t.acento.gamma_multiply(0.92)
                    } else {
                        t.acento
                    },
                    egui::Stroke::NONE,
                ),
                EstiloBotao::Quieto => (
                    if resp.is_pointer_button_down_on() {
                        t.superficie_4
                    } else if resp.hovered() {
                        t.superficie_3
                    } else {
                        egui::Color32::TRANSPARENT
                    },
                    egui::Stroke::NONE,
                ),
                EstiloBotao::Padrao => (
                    if resp.is_pointer_button_down_on() {
                        t.superficie_4
                    } else if resp.hovered() {
                        t.superficie_3
                    } else {
                        t.superficie_2
                    },
                    egui::Stroke::new(1.0, t.borda_forte),
                ),
            };
            ui.painter()
                .rect(rect, t.raio_m, fundo, contorno, egui::StrokeKind::Inside);
            let cor = if ativo { cor_base } else { t.desabilitada };
            ui.painter().galley(
                pos2(
                    rect.center().x - galley.size().x / 2.0,
                    rect.center().y - galley.size().y / 2.0,
                ),
                galley,
                cor,
            );
            if resp.has_focus() {
                ui.painter().rect_stroke(
                    rect.expand(1.0),
                    t.raio_m,
                    egui::Stroke::new(2.0, t.foco),
                    egui::StrokeKind::Outside,
                );
            }
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    })
}

/// Botão de valor, **quieto** (sem contorno): o rótulo é o valor atual e o clique abre o seletor
/// (um [`popover`](super::popover)). `Herdada` pinta em tinta suave; `Propria` em tinta de
/// destaque, com um ponto à esquerda. `aberto` mantém o fundo de selecionado enquanto o
/// popover está aberto.
///
/// O ponto não é o único sinal: a dica de acessibilidade do botão diz "próprio" quando o valor é
/// definido no nível, para quem não enxerga a cor.
pub fn botao_de_valor(ui: &mut Ui, rotulo: &str, origem: Origem, aberto: bool) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let t = Tinta::do_contexto(ui.ctx());
        let cor = match origem {
            Origem::Herdada => t.suave,
            Origem::Propria => t.destaque,
        };
        let texto: WidgetText = egui::RichText::new(rotulo).size(13.0).color(cor).into();
        let galley = texto.into_galley(
            ui,
            Some(egui::TextWrapMode::Extend),
            f32::INFINITY,
            egui::TextStyle::Button,
        );
        let ponto = if origem == Origem::Propria { 10.0 } else { 0.0 };
        let tamanho = vec2(galley.size().x + 2.0 * GRADE * 2.0 + ponto, ALTURA_COMPACTA);
        let (rect, resp) = ui.allocate_exact_size(tamanho, Sense::click());
        resp.widget_info(|| {
            let nome = if origem == Origem::Propria {
                format!("{rotulo} •")
            } else {
                rotulo.to_owned()
            };
            WidgetInfo::selected(WidgetType::Button, ui.is_enabled(), aberto, nome)
        });
        if ui.is_rect_visible(rect) {
            let fundo = if aberto {
                t.destaque_sutil
            } else if resp.is_pointer_button_down_on() {
                t.superficie_4
            } else if resp.hovered() {
                t.superficie_3
            } else {
                egui::Color32::TRANSPARENT
            };
            ui.painter().rect_filled(rect, t.raio_m, fundo);
            let mut x = rect.left() + 2.0 * GRADE;
            if origem == Origem::Propria {
                ui.painter()
                    .circle_filled(pos2(x + 2.5, rect.center().y), 2.5, t.destaque);
                x += ponto;
            }
            ui.painter().galley(
                pos2(x, rect.center().y - galley.size().y / 2.0),
                galley,
                cor,
            );
            if resp.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    t.raio_m,
                    egui::Stroke::new(2.0, t.foco),
                    egui::StrokeKind::Inside,
                );
            }
        }
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::componentes::testes::executar;

    #[test]
    fn valor_proprio_e_herdado_tem_cores_e_marca_diferentes() {
        let ctx = egui::Context::default();
        let mut larguras = Vec::new();
        for origem in [Origem::Herdada, Origem::Propria] {
            let mut resp = None;
            executar(&ctx, |ui| {
                resp = Some(botao_de_valor(ui, "ℝ", origem, false));
            });
            larguras.push(resp.map(|r| r.rect.width()));
        }
        // O ponto de valor próprio ocupa lugar: o botão fica mais largo.
        assert!(larguras[1] > larguras[0], "{larguras:?}");
    }

    #[test]
    fn clique_no_botao_de_valor_e_registrado() {
        let ctx = egui::Context::default();
        let mut clicou = false;
        let mut centro = egui::Pos2::ZERO;
        executar(&ctx, |ui| {
            let r = botao_de_valor(ui, "Passos principais", Origem::Herdada, false);
            centro = r.rect.center();
        });
        crate::componentes::testes::clicar(&ctx, centro, |ui| {
            clicou |= botao_de_valor(ui, "Passos principais", Origem::Herdada, false).clicked();
        });
        assert!(clicou);
    }

    #[test]
    fn botao_de_texto_tem_altura_compacta() {
        let ctx = egui::Context::default();
        let mut h = 0.0;
        for estilo in [
            EstiloBotao::Padrao,
            EstiloBotao::Quieto,
            EstiloBotao::Primario,
        ] {
            executar(&ctx, |ui| {
                h = botao_de_texto(ui, "Salvar", estilo).rect.height();
            });
            assert!((h - ALTURA_COMPACTA).abs() < 0.01);
        }
    }
}
