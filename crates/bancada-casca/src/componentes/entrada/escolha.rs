//! Escolhas: caixa triestado, grupo de radio e interruptor (switch).

use crate::componentes::estilo::EstiloDs;
use egui::{
    EventFilter, Id, Key, Modifiers, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};

/// Estado de uma caixa de seleção com três valores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Triestado {
    /// Desmarcada.
    #[default]
    Desmarcado,
    /// Marcada.
    Marcado,
    /// Parte dos filhos marcada (a caixa "selecionar tudo").
    Indeterminado,
}

impl Triestado {
    /// O estado depois de um clique: marcada ↔ desmarcada; indeterminada vira marcada.
    #[must_use]
    pub const fn proximo(self) -> Self {
        match self {
            Self::Marcado => Self::Desmarcado,
            Self::Desmarcado | Self::Indeterminado => Self::Marcado,
        }
    }

    /// Resume filhos: todos marcados, nenhum, ou indeterminado.
    #[must_use]
    pub fn de_filhos(filhos: &[bool]) -> Self {
        let n = filhos.iter().filter(|f| **f).count();
        if n == 0 {
            Self::Desmarcado
        } else if n == filhos.len() {
            Self::Marcado
        } else {
            Self::Indeterminado
        }
    }
}

impl From<bool> for Triestado {
    fn from(b: bool) -> Self {
        if b { Self::Marcado } else { Self::Desmarcado }
    }
}

/// Um controle (caixa, bolinha, trilho) com o rótulo à direita. Devolve a resposta da linha
/// toda e o retângulo do controle.
fn com_rotulo(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    controle: egui::Vec2,
    rotulo: &str,
    sentido: Sense,
) -> (Response, Rect) {
    let cor = if ui.is_enabled() {
        e.cor("field-label")
    } else {
        e.cor("color-text-disabled")
    };
    let vao = if rotulo.is_empty() {
        0.0
    } else {
        e.medidas.vao
    };
    let g = ui.painter().layout(
        rotulo.to_owned(),
        e.fonte_corpo(),
        cor,
        (ui.available_width() - controle.x - vao).max(controle.x),
    );
    let altura = controle.y.max(g.size().y).max(e.medidas.altura_linha);
    let (rect, _) =
        ui.allocate_exact_size(vec2(controle.x + vao + g.size().x, altura), Sense::hover());
    let resp = ui.interact(rect, id, sentido);
    let ctrl = Rect::from_min_size(
        pos2(rect.left(), rect.center().y - controle.y / 2.0),
        controle,
    );
    if ui.is_rect_visible(rect) {
        ui.painter().galley(
            pos2(
                rect.left() + controle.x + vao,
                rect.center().y - g.size().y / 2.0,
            ),
            g,
            cor,
        );
    }
    (resp, ctrl)
}

fn anel(ui: &Ui, e: &EstiloDs, resp: &Response, rect: Rect, raio: egui::CornerRadius) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(e.medidas.afastamento_foco + e.medidas.largura_foco / 2.0),
            raio,
            e.anel_de_foco(),
            StrokeKind::Middle,
        );
    }
}

/// Caixa de seleção com três estados (`check-*`). O clique, Espaço e Enter alternam
/// ([`Triestado::proximo`]); `changed()` diz que o estado mudou.
pub fn caixa_triestado(ui: &mut Ui, estado: &mut Triestado, rotulo: &str) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let e = EstiloDs::do_contexto(ui.ctx());
        let lado = e.medidas.icone_p;
        let id = ui.auto_id_with("bancada-triestado");
        let (mut resp, c) = com_rotulo(ui, &e, id, vec2(lado, lado), rotulo, Sense::click());
        let ativo = ui.is_enabled();
        if resp.clicked() {
            *estado = estado.proximo();
            resp.mark_changed();
        }
        let atual = *estado;
        resp.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::Checkbox,
                ativo,
                atual == Triestado::Marcado,
                rotulo,
            )
        });
        if ui.is_rect_visible(c) {
            let ligado = *estado != Triestado::Desmarcado;
            let raio = e.raio(1);
            let (fundo, borda) = if !ativo {
                (e.cor("check-bg"), e.cor("color-text-disabled"))
            } else if ligado {
                (e.cor("check-on-bg"), e.cor("check-on-bg"))
            } else if resp.hovered() {
                (e.cor("button-quiet-hover"), e.cor("color-text-secondary"))
            } else {
                (e.cor("check-bg"), e.cor("check-border"))
            };
            ui.painter().rect(
                c,
                raio,
                fundo,
                Stroke::new(e.medidas.borda, borda),
                StrokeKind::Inside,
            );
            let marca = Stroke::new(
                (e.medidas.borda * 1.5).max(1.5),
                if ativo {
                    e.cor("check-on-fg")
                } else {
                    e.cor("color-text-disabled")
                },
            );
            let p = |x: f32, y: f32| pos2(c.left() + x * c.width(), c.top() + y * c.height());
            match *estado {
                Triestado::Marcado => {
                    ui.painter()
                        .line_segment([p(0.22, 0.52), p(0.42, 0.72)], marca);
                    ui.painter()
                        .line_segment([p(0.42, 0.72), p(0.78, 0.30)], marca);
                }
                Triestado::Indeterminado => {
                    ui.painter()
                        .line_segment([p(0.25, 0.5), p(0.75, 0.5)], marca);
                }
                Triestado::Desmarcado => {}
            }
            anel(ui, &e, &resp, c, raio);
        }
        resp
    })
}

/// Grupo de radio na direção do layout atual: a bolinha escolhida é `escolhido` (índice em
/// `opcoes`). `↑`/`←` e `↓`/`→` movem foco e escolha, dando a volta. Só o item escolhido recebe
/// Tab (os demais, só as setas). `changed()` diz que a escolha mudou.
pub fn grupo_radio(ui: &mut Ui, escolhido: &mut usize, opcoes: &[&str]) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let e = EstiloDs::do_contexto(ui.ctx());
        let base = ui.auto_id_with("bancada-radio");
        let lado = e.medidas.icone_p;
        let ativo = ui.is_enabled();
        let n = opcoes.len();
        if n == 0 {
            return ui.allocate_response(vec2(0.0, 0.0), Sense::hover());
        }
        let ponto_de_tab = if *escolhido < n { *escolhido } else { 0 };
        let mut grupo: Option<Response> = None;
        let mut mudou = false;
        let mut mover: Option<usize> = None;
        for (i, rotulo) in opcoes.iter().enumerate() {
            let sentido = if i == ponto_de_tab {
                Sense::click()
            } else {
                Sense::CLICK
            };
            let id: Id = base.with(i);
            let (resp, c) = com_rotulo(ui, &e, id, vec2(lado, lado), rotulo, sentido);
            let marcado = i == *escolhido;
            resp.widget_info(|| {
                WidgetInfo::selected(WidgetType::RadioButton, ativo, marcado, *rotulo)
            });
            if resp.clicked() && !marcado {
                *escolhido = i;
                mudou = true;
            }
            if resp.has_focus() {
                ui.memory_mut(|m| {
                    m.set_focus_lock_filter(
                        resp.id,
                        EventFilter {
                            horizontal_arrows: true,
                            vertical_arrows: true,
                            tab: false,
                            escape: false,
                        },
                    );
                });
                let delta = ui.input_mut(|inp| {
                    if inp.consume_key(Modifiers::NONE, Key::ArrowDown)
                        || inp.consume_key(Modifiers::NONE, Key::ArrowRight)
                    {
                        1
                    } else if inp.consume_key(Modifiers::NONE, Key::ArrowUp)
                        || inp.consume_key(Modifiers::NONE, Key::ArrowLeft)
                    {
                        n - 1
                    } else {
                        0
                    }
                });
                if delta != 0 {
                    mover = Some((i + delta) % n);
                }
            }
            if ui.is_rect_visible(c) {
                let centro = c.center();
                let raio = lado / 2.0;
                let (fundo, borda) = if !ativo {
                    (e.cor("check-bg"), e.cor("color-text-disabled"))
                } else if marcado {
                    (e.cor("check-bg"), e.cor("check-on-bg"))
                } else if resp.hovered() {
                    (e.cor("button-quiet-hover"), e.cor("color-text-secondary"))
                } else {
                    (e.cor("check-bg"), e.cor("check-border"))
                };
                let p = ui.painter();
                p.circle(
                    centro,
                    raio - e.medidas.borda / 2.0,
                    fundo,
                    Stroke::new(e.medidas.borda, borda),
                );
                if marcado {
                    p.circle_filled(
                        centro,
                        raio * 0.5,
                        if ativo {
                            e.cor("check-on-bg")
                        } else {
                            e.cor("color-text-disabled")
                        },
                    );
                }
                if resp.has_focus() {
                    p.circle_stroke(
                        centro,
                        raio + e.medidas.afastamento_foco + e.medidas.largura_foco / 2.0,
                        e.anel_de_foco(),
                    );
                }
            }
            grupo = Some(match grupo {
                None => resp,
                Some(g) => g.union(resp),
            });
        }
        if let Some(novo) = mover {
            *escolhido = novo;
            mudou = true;
            ui.memory_mut(|m| m.request_focus(base.with(novo)));
        }
        let mut grupo =
            grupo.unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()));
        if mudou {
            grupo.mark_changed();
        }
        grupo
    })
}

/// Interruptor (switch, `switch-*`): efeito imediato, ao contrário da caixa (que espera
/// confirmação). Clique, Espaço e Enter alternam; `changed()` diz que mudou.
pub fn interruptor(ui: &mut Ui, ligado: &mut bool, rotulo: &str) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let e = EstiloDs::do_contexto(ui.ctx());
        let alt = e.medidas.icone_p * 1.25;
        let id = ui.auto_id_with("bancada-interruptor");
        let (mut resp, c) = com_rotulo(ui, &e, id, vec2(alt * 1.8, alt), rotulo, Sense::click());
        let ativo = ui.is_enabled();
        if resp.clicked() {
            *ligado = !*ligado;
            resp.mark_changed();
        }
        let on = *ligado;
        resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, ativo, on, rotulo));
        if ui.is_rect_visible(c) {
            let raio = egui::CornerRadius::same(255);
            let trilho = if !ativo {
                e.cor("color-surface-3")
            } else if on {
                e.cor("switch-track-on")
            } else {
                e.cor("switch-track")
            };
            let p = ui.painter();
            p.rect_filled(c, raio, trilho);
            if !on {
                p.rect_stroke(
                    c,
                    raio,
                    Stroke::new(
                        e.medidas.borda,
                        if ativo {
                            e.cor("check-border")
                        } else {
                            e.cor("color-text-disabled")
                        },
                    ),
                    StrokeKind::Inside,
                );
            }
            let folga = alt * 0.16;
            let d = alt - 2.0 * folga;
            let x = if on {
                c.right() - folga - d / 2.0
            } else {
                c.left() + folga + d / 2.0
            };
            let centro: Pos2 = pos2(x, c.center().y);
            p.circle_filled(
                centro,
                d / 2.0,
                if ativo {
                    e.cor("switch-thumb")
                } else {
                    e.cor("color-text-disabled")
                },
            );
            anel(ui, &e, &resp, c, raio);
        }
        resp
    })
}
