//! Controles de número e escolha: [`passo_numerico`], [`segmentado`] e [`CampoComSlider`].

use super::{ALTURA_COMPACTA, GRADE, Tinta};
use egui::{
    Align, Color32, FontId, Id, Key, Rect, Response, RichText, Sense, Stroke, Ui, WidgetInfo,
    WidgetType, pos2, vec2,
};
use std::ops::RangeInclusive;

fn botao_do_passo(ui: &mut Ui, sinal: &str, ativo: bool, dica: &str) -> Response {
    let t = Tinta::do_contexto(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(
        vec2(ALTURA_COMPACTA, ALTURA_COMPACTA),
        if ativo {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ativo, dica));
    if ui.is_rect_visible(rect) {
        let fundo = if !ativo {
            Color32::TRANSPARENT
        } else if resp.is_pointer_button_down_on() {
            t.superficie_4
        } else if resp.hovered() {
            t.superficie_3
        } else {
            t.superficie_2
        };
        ui.painter().rect(
            rect,
            t.raio_m,
            fundo,
            Stroke::new(1.0, if ativo { t.borda_forte } else { t.borda }),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            sinal,
            FontId::proportional(15.0),
            if ativo { t.normal } else { t.desabilitada },
        );
        if resp.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(1.0),
                t.raio_m,
                Stroke::new(2.0, t.foco),
                egui::StrokeKind::Outside,
            );
        }
    }
    resp.on_hover_text(dica)
}

/// Passo numérico: `[−] valor [+]`, 24 pt de altura, limitado a `faixa`. `changed()` na resposta
/// diz que o valor mudou (a resposta é a do conjunto; os botões ficam desabilitados nos
/// extremos). As setas do teclado ajustam quando o foco está no `−` ou no `+`.
pub fn passo_numerico(ui: &mut Ui, valor: &mut u32, faixa: RangeInclusive<u32>) -> Response {
    let (min, max) = (*faixa.start(), *faixa.end());
    *valor = (*valor).clamp(min, max);
    let t = Tinta::do_contexto(ui.ctx());
    let mut mudou = false;
    let resposta = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GRADE;
            let menos = botao_do_passo(ui, "−", *valor > min, "−");
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, ALTURA_COMPACTA), Sense::hover());
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                valor.to_string(),
                FontId::monospace(13.0),
                t.normal,
            );
            let mais = botao_do_passo(ui, "+", *valor < max, "+");
            let seta = |k: Key| ui.input(|i| i.key_pressed(k));
            if (menos.clicked() || (menos.has_focus() && seta(Key::ArrowDown))) && *valor > min {
                *valor -= 1;
                mudou = true;
            }
            if (mais.clicked() || (mais.has_focus() && seta(Key::ArrowUp))) && *valor < max {
                *valor += 1;
                mudou = true;
            }
        })
        .response;
    let mut resposta = resposta;
    if mudou {
        resposta.mark_changed();
    }
    resposta
}

/// Controle segmentado: uma fila de rótulos, um escolhido. O clique escolhe; com o foco num
/// segmento, as setas esquerda e direita movem o foco e a escolha. `changed()` na resposta diz que
/// `escolhido` mudou.
pub fn segmentado(
    ui: &mut Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    rotulos: &[&str],
    escolhido: &mut usize,
) -> Response {
    let t = Tinta::do_contexto(ui.ctx());
    let id = Id::new(("bancada-segmentado", id));
    let anterior = *escolhido;
    let fonte = FontId::proportional(13.0);
    let galleys: Vec<_> = rotulos
        .iter()
        .map(|r| {
            ui.painter()
                .layout_no_wrap((*r).to_owned(), fonte.clone(), t.normal)
        })
        .collect();
    let larguras: Vec<f32> = galleys.iter().map(|g| g.size().x + 4.0 * GRADE).collect();
    let total: f32 = larguras.iter().sum::<f32>() + 2.0 * GRADE;
    let (rect, mut resposta) =
        ui.allocate_exact_size(vec2(total, ALTURA_COMPACTA + 2.0 * GRADE), Sense::hover());
    ui.painter().rect_filled(rect, t.raio_l, t.superficie_3);
    let mut x = rect.left() + GRADE;
    let mut segmentos: Vec<Response> = Vec::new();
    for (i, (g, w)) in galleys.into_iter().zip(&larguras).enumerate() {
        let r = Rect::from_min_size(pos2(x, rect.top() + GRADE), vec2(*w, ALTURA_COMPACTA));
        let seg = ui.interact(r, id.with(i), Sense::click());
        seg.widget_info(|| {
            WidgetInfo::selected(WidgetType::RadioButton, true, i == *escolhido, rotulos[i])
        });
        if seg.clicked() {
            *escolhido = i;
            seg.request_focus();
        }
        let ativo = i == *escolhido;
        if ativo {
            ui.painter().rect(
                r,
                t.raio_m,
                t.superficie_1,
                Stroke::new(1.0, t.borda_forte),
                egui::StrokeKind::Inside,
            );
        } else if seg.hovered() {
            ui.painter()
                .rect_filled(r, t.raio_m, t.superficie_4.gamma_multiply(0.6));
        }
        let cor = if ativo { t.destaque } else { t.suave };
        ui.painter().galley(
            pos2(
                r.center().x - g.size().x / 2.0,
                r.center().y - g.size().y / 2.0,
            ),
            g,
            cor,
        );
        if seg.has_focus() {
            ui.painter().rect_stroke(
                r,
                t.raio_m,
                Stroke::new(2.0, t.foco),
                egui::StrokeKind::Inside,
            );
        }
        segmentos.push(seg);
        x += w;
    }
    // As setas movem a escolha e o foco. O egui também move o foco com elas: se isso já
    // aconteceu, o segmento que ganhou o foco é o novo escolhido.
    if let Some(i) = segmentos.iter().position(Response::gained_focus) {
        *escolhido = i;
    } else if let Some(f) = segmentos.iter().position(Response::has_focus) {
        let (esq, dir) = ui.input(|i| {
            (
                i.key_pressed(Key::ArrowLeft),
                i.key_pressed(Key::ArrowRight),
            )
        });
        if esq && f > 0 {
            *escolhido = f - 1;
            segmentos[f - 1].request_focus();
        } else if dir && f + 1 < segmentos.len() {
            *escolhido = f + 1;
            segmentos[f + 1].request_focus();
        }
    }
    if *escolhido != anterior {
        resposta.mark_changed();
    }
    resposta
}

/// O que o [`CampoComSlider`] devolve.
#[derive(Debug)]
pub struct RespostaDoCampo {
    /// O valor mudou neste quadro (slider, caixa ou atalho).
    pub mudou: bool,
    /// O valor está acima do patamar de aviso (`patamar`), se houver um.
    pub acima_do_patamar: bool,
    /// A resposta do conjunto.
    pub resposta: Response,
}

/// Campo numérico com slider, caixa livre e atalhos. O slider cobre só a faixa pedida, mas a
/// caixa aceita qualquer `u64`; o valor acima da faixa fica como está até o usuário mexer no
/// slider. O texto em edição vive na memória do egui, então digitar `2500` não é reformatado
/// no meio do caminho; o valor só vale quando o texto lê como número.
#[derive(Debug)]
pub struct CampoComSlider<'a> {
    valor: &'a mut u64,
    faixa: RangeInclusive<u64>,
    atalhos: Vec<u64>,
    patamar: Option<u64>,
    id: Option<Id>,
}

impl<'a> CampoComSlider<'a> {
    /// Campo sobre `valor`, com slider de 0 a 100.
    pub fn novo(valor: &'a mut u64) -> Self {
        Self {
            valor,
            faixa: 0..=100,
            atalhos: Vec::new(),
            patamar: None,
            id: None,
        }
    }

    /// Faixa do slider.
    #[must_use]
    pub fn slider(mut self, faixa: RangeInclusive<u64>) -> Self {
        self.faixa = faixa;
        self
    }

    /// Botões de atalho que gravam o valor.
    #[must_use]
    pub fn atalhos(mut self, atalhos: &[u64]) -> Self {
        self.atalhos = atalhos.to_vec();
        self
    }

    /// Valor acima do qual `acima_do_patamar` é verdadeiro.
    #[must_use]
    pub fn patamar(mut self, patamar: u64) -> Self {
        self.patamar = Some(patamar);
        self
    }

    /// Identidade do campo (necessária quando há mais de um no mesmo `Ui`).
    #[must_use]
    pub fn id(mut self, id: impl std::hash::Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::new(("bancada-campo-slider", id)));
        self
    }

    /// Desenha o campo.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaDoCampo {
        let Self {
            valor,
            faixa,
            atalhos,
            patamar,
            id,
        } = self;
        let t = Tinta::do_contexto(ui.ctx());
        let id = id.unwrap_or_else(|| ui.next_auto_id());
        let id_texto = id.with("texto");
        let anterior = *valor;
        let saida = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 2.0 * GRADE;
            // Slider sobre uma cópia limitada: o valor acima da faixa só muda se o slider mexer.
            let mut no_slider = (*valor).clamp(*faixa.start(), *faixa.end());
            ui.spacing_mut().slider_width = 140.0;
            let s = ui.add(
                egui::Slider::new(&mut no_slider, faixa.clone())
                    .show_value(false)
                    .handle_shape(egui::style::HandleShape::Circle),
            );
            if s.changed() {
                *valor = no_slider;
                ui.data_mut(|d| d.remove::<String>(id_texto));
            }
            // Caixa livre: o texto em edição fica na memória enquanto o campo tem o foco.
            let mut texto: String = ui
                .data(|d| d.get_temp::<String>(id_texto))
                .unwrap_or_else(|| valor.to_string());
            let caixa = ui.add(
                egui::TextEdit::singleline(&mut texto)
                    .id(id.with("caixa"))
                    .desired_width(56.0)
                    .font(FontId::monospace(13.0))
                    .horizontal_align(Align::Max),
            );
            if caixa.changed() {
                let limpo: String = texto.chars().filter(char::is_ascii_digit).collect();
                if let Ok(n) = limpo.parse::<u64>() {
                    *valor = n;
                }
                ui.data_mut(|d| d.insert_temp(id_texto, texto));
            } else if caixa.has_focus() {
                ui.data_mut(|d| d.insert_temp(id_texto, texto));
            } else {
                ui.data_mut(|d| d.remove::<String>(id_texto));
            }
            for a in &atalhos {
                let escolhido = *valor == *a;
                let rotulo = RichText::new(a.to_string()).size(12.0).color(if escolhido {
                    t.destaque
                } else {
                    t.suave
                });
                let b = ui.add(
                    egui::Button::new(rotulo)
                        .min_size(vec2(0.0, ALTURA_COMPACTA))
                        .fill(if escolhido {
                            t.destaque_sutil
                        } else {
                            Color32::TRANSPARENT
                        })
                        .stroke(Stroke::NONE)
                        .corner_radius(t.raio_m),
                );
                if b.clicked() {
                    *valor = *a;
                    ui.data_mut(|d| d.remove::<String>(id_texto));
                }
            }
        });
        let mudou = *valor != anterior;
        let mut resposta = saida.response;
        if mudou {
            resposta.mark_changed();
        }
        RespostaDoCampo {
            mudou,
            acima_do_patamar: patamar.is_some_and(|p| *valor > p),
            resposta,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::componentes::testes::{clicar, executar, tecla};

    #[test]
    fn passo_numerico_respeita_a_faixa() {
        let ctx = egui::Context::default();
        let mut v = 0_u32;
        let mut mais = egui::Pos2::ZERO;
        let mut menos = egui::Pos2::ZERO;
        executar(&ctx, |ui| {
            let r = passo_numerico(ui, &mut v, 0..=2);
            menos = pos2(r.rect.left() + 12.0, r.rect.center().y);
            mais = pos2(r.rect.right() - 12.0, r.rect.center().y);
        });
        // No mínimo, o `−` não faz nada.
        clicar(&ctx, menos, |ui| {
            passo_numerico(ui, &mut v, 0..=2);
        });
        assert_eq!(v, 0);
        for esperado in [1, 2, 2] {
            clicar(&ctx, mais, |ui| {
                passo_numerico(ui, &mut v, 0..=2);
            });
            assert_eq!(v, esperado);
        }
        clicar(&ctx, menos, |ui| {
            passo_numerico(ui, &mut v, 0..=2);
        });
        assert_eq!(v, 1);
    }

    #[test]
    fn passo_numerico_marca_changed() {
        let ctx = egui::Context::default();
        let mut v = 1_u32;
        let mut mais = egui::Pos2::ZERO;
        executar(&ctx, |ui| {
            let r = passo_numerico(ui, &mut v, 0..=9);
            mais = pos2(r.rect.right() - 12.0, r.rect.center().y);
        });
        let mut mudou = false;
        clicar(&ctx, mais, |ui| {
            mudou |= passo_numerico(ui, &mut v, 0..=9).changed();
        });
        assert!(mudou);
        assert_eq!(v, 2);
    }

    #[test]
    fn segmentado_escolhe_por_clique_e_seta() {
        let ctx = egui::Context::default();
        let rotulos = ["0", "1", "2", "3"];
        let mut escolhido = 1_usize;
        let mut rect = Rect::NOTHING;
        executar(&ctx, |ui| {
            rect = segmentado(ui, "prof", &rotulos, &mut escolhido).rect;
        });
        let quarto = rect.width() / 4.0;
        let alvo = pos2(rect.left() + quarto * 3.5, rect.center().y);
        let mut mudou = false;
        clicar(&ctx, alvo, |ui| {
            mudou |= segmentado(ui, "prof", &rotulos, &mut escolhido).changed();
        });
        assert_eq!(escolhido, 3);
        assert!(mudou);
        // Seta para a esquerda, com o foco no segmento 3 (o clique o focou).
        tecla(&ctx, Key::ArrowLeft, |ui| {
            segmentado(ui, "prof", &rotulos, &mut escolhido);
        });
        assert_eq!(escolhido, 2);
    }

    #[test]
    fn campo_com_slider_atalho_e_patamar() {
        let ctx = egui::Context::default();
        let mut v = 10_u64;
        let ultimo = std::cell::Cell::new((false, Rect::NOTHING));
        let desenha = |ui: &mut Ui, v: &mut u64| {
            let r = CampoComSlider::new_para_teste(v).mostrar(ui);
            ultimo.set((r.acima_do_patamar, r.resposta.rect));
            r.mudou
        };
        executar(&ctx, |ui| {
            desenha(ui, &mut v);
        });
        let (acima, rect) = ultimo.get();
        assert!(!acima);
        // O último atalho (1000) fica na ponta direita da linha.
        let alvo = pos2(rect.right() - 10.0, rect.center().y);
        clicar(&ctx, alvo, |ui| {
            desenha(ui, &mut v);
        });
        assert_eq!(v, 1000);
        // Acima do patamar (999) só com valor maior.
        v = 2500;
        executar(&ctx, |ui| {
            desenha(ui, &mut v);
        });
        assert!(ultimo.get().0);
        assert_eq!(v, 2500, "valor acima da faixa do slider não é cortado");
    }

    impl<'a> CampoComSlider<'a> {
        fn new_para_teste(v: &'a mut u64) -> Self {
            Self::novo(v)
                .slider(0..=100)
                .atalhos(&[10, 100, 1000])
                .patamar(999)
                .id("teste")
        }
    }
}
