//! [`lista_ordenavel`] (mover por botões ou arrasto) e [`linha_de_arvore`] (recuo, seta de
//! abrir e fechar).

use super::{ALTURA_COMPACTA, GRADE, Tinta};
use egui::{
    Color32, CursorIcon, Id, Rect, Response, Sense, Stroke, Ui, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// Um pedido de mover o item `de` para a posição `para` (ambos base 0, na lista **antes** da
/// troca): quem guarda a ordem faz `lista.remove(de)` e `lista.insert(para, item)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mover {
    /// Posição de origem.
    pub de: usize,
    /// Posição de destino.
    pub para: usize,
}

/// Triângulo pequeno (cima, baixo, direita ou direita rotacionada para baixo).
fn triangulo(ui: &Ui, centro: egui::Pos2, lado: f32, direcao: Direcao, cor: Color32) {
    let m = lado / 2.0;
    let pontos = match direcao {
        Direcao::Cima => vec![
            pos2(centro.x - m, centro.y + m * 0.6),
            pos2(centro.x + m, centro.y + m * 0.6),
            pos2(centro.x, centro.y - m * 0.8),
        ],
        Direcao::Baixo => vec![
            pos2(centro.x - m, centro.y - m * 0.6),
            pos2(centro.x + m, centro.y - m * 0.6),
            pos2(centro.x, centro.y + m * 0.8),
        ],
        Direcao::Direita => vec![
            pos2(centro.x - m * 0.6, centro.y - m),
            pos2(centro.x - m * 0.6, centro.y + m),
            pos2(centro.x + m * 0.8, centro.y),
        ],
    };
    ui.painter()
        .add(egui::Shape::convex_polygon(pontos, cor, Stroke::NONE));
}

#[derive(Clone, Copy)]
enum Direcao {
    Cima,
    Baixo,
    Direita,
}

fn botao_seta(ui: &mut Ui, direcao: Direcao, ativo: bool, dica: &str) -> Response {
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
        if ativo && resp.hovered() {
            ui.painter().rect_filled(rect, t.raio_m, t.superficie_3);
        }
        let cor = if ativo {
            t.suave
        } else {
            t.desabilitada.gamma_multiply(0.6)
        };
        triangulo(ui, rect.center(), 8.0, direcao, cor);
        if resp.has_focus() {
            ui.painter().rect_stroke(
                rect,
                t.raio_m,
                Stroke::new(2.0, t.foco),
                egui::StrokeKind::Inside,
            );
        }
    }
    resp.on_hover_text(dica)
}

/// Lista de `n` linhas que o usuário reordena pelos botões ▲ ▼ ou arrastando a alça. O app
/// guarda a ordem e desenha o conteúdo de cada linha em `linha(ui, i)`; o componente devolve o
/// [`Mover`] pedido (no máximo um por quadro) e desenha o indicador de soltura durante o arrasto.
pub fn lista_ordenavel(
    ui: &mut Ui,
    id: impl Hash + std::fmt::Debug,
    n: usize,
    mut linha: impl FnMut(&mut Ui, usize),
) -> Option<Mover> {
    let t = Tinta::do_contexto(ui.ctx());
    let id = Id::new(("bancada-lista-ordenavel", id));
    let estado_id = id.with("estado");
    let (anteriores, mut arrastando): (Vec<Rect>, Option<usize>) = ui
        .data(|d| d.get_temp(estado_id))
        .unwrap_or((Vec::new(), None));
    let mut pedido: Option<Mover> = None;
    let mut retangulos = Vec::with_capacity(n);
    for i in 0..n {
        let linha_resp = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GRADE;
            // Alça de arrasto: seis pontos.
            let (alca, r) = ui.allocate_exact_size(vec2(16.0, ALTURA_COMPACTA), Sense::drag());
            r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "mover"));
            let cor = if r.hovered() || r.dragged() {
                t.normal
            } else {
                t.suave
            };
            for (dx, dy) in [
                (-2.5, -4.0),
                (2.5, -4.0),
                (-2.5, 0.0),
                (2.5, 0.0),
                (-2.5, 4.0),
                (2.5, 4.0),
            ] {
                ui.painter()
                    .circle_filled(alca.center() + vec2(dx, dy), 1.2, cor);
            }
            if r.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::Grab);
            }
            if r.dragged() {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
                arrastando = Some(i);
            }
            if r.drag_stopped() {
                let y = ui
                    .input(|inp| inp.pointer.interact_pos())
                    .map_or(alca.center().y, |p| p.y);
                if let Some(para) = alvo_da_soltura(&anteriores, y)
                    && para != i
                {
                    pedido = Some(Mover { de: i, para });
                }
                arrastando = None;
            }
            // Setas à direita da linha, o conteúdo ocupa o meio.
            let largura = ui.available_width() - 2.0 * ALTURA_COMPACTA - GRADE;
            ui.allocate_ui_with_layout(
                vec2(largura.max(0.0), ALTURA_COMPACTA),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| linha(ui, i),
            );
            if botao_seta(ui, Direcao::Cima, i > 0, "↑").clicked() && i > 0 {
                pedido = Some(Mover { de: i, para: i - 1 });
            }
            if botao_seta(ui, Direcao::Baixo, i + 1 < n, "↓").clicked() && i + 1 < n {
                pedido = Some(Mover { de: i, para: i + 1 });
            }
        });
        retangulos.push(linha_resp.response.rect);
    }
    // Indicador de soltura: uma linha na borda onde o item cairia.
    if let Some(de) = arrastando
        && let Some(y) = ui.input(|inp| inp.pointer.interact_pos()).map(|p| p.y)
        && let Some(para) = alvo_da_soltura(&retangulos, y)
        && para != de
    {
        let r = retangulos[para];
        let linha_y = if para > de { r.bottom() } else { r.top() };
        ui.painter().line_segment(
            [pos2(r.left(), linha_y), pos2(r.right(), linha_y)],
            Stroke::new(2.0, t.destaque),
        );
    }
    ui.data_mut(|d| d.insert_temp(estado_id, (retangulos, arrastando)));
    pedido
}

/// Índice da linha sobre a qual `y` cai (a mais próxima, se estiver fora de todas).
fn alvo_da_soltura(retangulos: &[Rect], y: f32) -> Option<usize> {
    retangulos
        .iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| {
            let da = (a.center().y - y).abs();
            let db = (b.center().y - y).abs();
            da.total_cmp(&db)
        })
        .map(|(i, _)| i)
}

/// Um nó de [`linha_de_arvore`].
#[derive(Debug, Clone, Copy)]
pub struct NoDeArvore<'a> {
    /// Identidade do nó (única na árvore).
    pub id: &'a str,
    /// Profundidade, a partir de 0: cada nível recua 16 pt.
    pub nivel: usize,
    /// O nó tem filhos (mostra a seta).
    pub tem_filhos: bool,
    /// Está aberto (a seta aponta para baixo).
    pub aberto: bool,
}

/// O que [`linha_de_arvore`] devolve.
#[derive(Debug)]
pub struct RespostaDoNo {
    /// O clique na seta (ou nela com Enter) pediu abrir ou fechar.
    pub alternou: bool,
    /// A resposta da linha.
    pub resposta: Response,
}

/// Linha de árvore: recuo por nível, seta de abrir e fechar (quando há filhos) e o conteúdo.
/// O app guarda quais nós estão abertos e desenha os filhos só se o nó estiver aberto.
pub fn linha_de_arvore(
    ui: &mut Ui,
    no: NoDeArvore<'_>,
    conteudo: impl FnOnce(&mut Ui),
) -> RespostaDoNo {
    let t = Tinta::do_contexto(ui.ctx());
    let mut alternou = false;
    let r = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GRADE;
        ui.add_space(16.0 * no.nivel as f32);
        let (rect, seta) = ui.allocate_exact_size(
            vec2(16.0, ALTURA_COMPACTA),
            if no.tem_filhos {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if no.tem_filhos {
            seta.widget_info(|| {
                WidgetInfo::selected(WidgetType::Button, true, no.aberto, no.id.to_owned())
            });
            let direcao = if no.aberto {
                Direcao::Baixo
            } else {
                Direcao::Direita
            };
            triangulo(
                ui,
                rect.center(),
                7.0,
                direcao,
                if seta.hovered() { t.normal } else { t.suave },
            );
            if seta.clicked() {
                alternou = true;
            }
            if seta.has_focus() {
                ui.painter().rect_stroke(
                    rect,
                    t.raio_m,
                    Stroke::new(2.0, t.foco),
                    egui::StrokeKind::Inside,
                );
            }
        }
        conteudo(ui);
    });
    RespostaDoNo {
        alternou,
        resposta: r.response,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::componentes::testes::{arrastar, clicar, executar};

    fn desenha(ui: &mut Ui, ordem: &[&str]) -> Option<Mover> {
        lista_ordenavel(ui, "conexoes", ordem.len(), |ui, i| {
            ui.label(ordem[i]);
        })
    }

    fn alca_da_linha(ui_rects: &[Rect], i: usize) -> egui::Pos2 {
        pos2(ui_rects[i].left() + 8.0, ui_rects[i].center().y)
    }

    #[test]
    fn botao_descer_pede_mover_para_baixo() {
        let ctx = egui::Context::default();
        let ordem = ["A", "B", "C"];
        let mut linhas: Vec<Rect> = Vec::new();
        executar(&ctx, |ui| {
            desenha(ui, &ordem);
            linhas = ctx
                .data(|d| {
                    d.get_temp::<(Vec<Rect>, Option<usize>)>(
                        Id::new(("bancada-lista-ordenavel", "conexoes")).with("estado"),
                    )
                })
                .map(|e| e.0)
                .unwrap_or_default();
        });
        assert_eq!(linhas.len(), 3);
        // O botão ▼ da primeira linha: segundo botão a partir da direita.
        let r = linhas[0];
        let baixo = pos2(r.right() - ALTURA_COMPACTA / 2.0, r.center().y);
        let mut pedido = None;
        clicar(&ctx, baixo, |ui| {
            pedido = pedido.or(desenha(ui, &ordem));
        });
        assert_eq!(pedido, Some(Mover { de: 0, para: 1 }));
    }

    #[test]
    fn primeiro_nao_sobe_e_ultimo_nao_desce() {
        let ctx = egui::Context::default();
        let ordem = ["A", "B"];
        let mut linhas: Vec<Rect> = Vec::new();
        executar(&ctx, |ui| {
            desenha(ui, &ordem);
            linhas = ctx
                .data(|d| {
                    d.get_temp::<(Vec<Rect>, Option<usize>)>(
                        Id::new(("bancada-lista-ordenavel", "conexoes")).with("estado"),
                    )
                })
                .map(|e| e.0)
                .unwrap_or_default();
        });
        let r = linhas[0];
        let cima = pos2(
            r.right() - 3.0 * ALTURA_COMPACTA / 2.0 - GRADE,
            r.center().y,
        );
        let mut pedido = None;
        clicar(&ctx, cima, |ui| {
            pedido = pedido.or(desenha(ui, &ordem));
        });
        assert_eq!(pedido, None);
    }

    #[test]
    fn arrastar_a_alca_para_baixo_move_o_item() {
        let ctx = egui::Context::default();
        let ordem = ["A", "B", "C"];
        let mut linhas: Vec<Rect> = Vec::new();
        executar(&ctx, |ui| {
            desenha(ui, &ordem);
            linhas = ctx
                .data(|d| {
                    d.get_temp::<(Vec<Rect>, Option<usize>)>(
                        Id::new(("bancada-lista-ordenavel", "conexoes")).with("estado"),
                    )
                })
                .map(|e| e.0)
                .unwrap_or_default();
        });
        let de = alca_da_linha(&linhas, 0);
        let para = pos2(de.x, linhas[2].center().y);
        let mut pedido = None;
        arrastar(&ctx, de, para, |ui| {
            pedido = pedido.or(desenha(ui, &ordem));
        });
        assert_eq!(pedido, Some(Mover { de: 0, para: 2 }));
    }

    #[test]
    fn linha_de_arvore_alterna_so_com_filhos() {
        let ctx = egui::Context::default();
        let mut rect = Rect::NOTHING;
        executar(&ctx, |ui| {
            rect = linha_de_arvore(
                ui,
                NoDeArvore {
                    id: "p1",
                    nivel: 1,
                    tem_filhos: true,
                    aberto: false,
                },
                |ui| {
                    ui.label("passo");
                },
            )
            .resposta
            .rect;
        });
        let seta = pos2(rect.left() + 16.0 + 8.0, rect.center().y);
        let mut alternou = false;
        clicar(&ctx, seta, |ui| {
            alternou |= linha_de_arvore(
                ui,
                NoDeArvore {
                    id: "p1",
                    nivel: 1,
                    tem_filhos: true,
                    aberto: false,
                },
                |ui| {
                    ui.label("passo");
                },
            )
            .alternou;
        });
        assert!(alternou);
        // Folha: o mesmo clique não alterna.
        let mut alternou = false;
        clicar(&ctx, seta, |ui| {
            alternou |= linha_de_arvore(
                ui,
                NoDeArvore {
                    id: "p1",
                    nivel: 1,
                    tem_filhos: false,
                    aberto: false,
                },
                |ui| {
                    ui.label("passo");
                },
            )
            .alternou;
        });
        assert!(!alternou);
    }
}
