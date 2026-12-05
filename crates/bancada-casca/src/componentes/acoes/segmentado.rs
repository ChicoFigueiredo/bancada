//! Grupo segmentado: uma fila de opções exclusivas, uma escolhida.

use crate::componentes::estilo::EstiloDs;
use egui::text::LayoutJob;
use egui::{
    Id, Key, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType, vec2,
};

/// Grupo segmentado de `rotulos`; `escolhido` é o índice da opção em vigor. O clique escolhe;
/// com o foco num segmento, as setas esquerda e direita movem foco e escolha; Tab sai do grupo.
/// `changed()` na resposta diz que `escolhido` mudou. Rótulos longos são cortados com "…" quando
/// o grupo não cabe na largura disponível (a dica traz o rótulo inteiro). Dois grupos no mesmo
/// contêiner com os mesmos rótulos pedem [`grupo_segmentado_com_id`].
pub fn grupo_segmentado(ui: &mut Ui, escolhido: &mut usize, rotulos: &[&str]) -> Response {
    let id = ui.id().with(("bancada-grupo-segmentado", rotulos));
    grupo_segmentado_com_id(ui, id, escolhido, rotulos)
}

/// Como [`grupo_segmentado`], com id explícito.
pub fn grupo_segmentado_com_id(
    ui: &mut Ui,
    id: Id,
    escolhido: &mut usize,
    rotulos: &[&str],
) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let e = EstiloDs::do_contexto(ui.ctx());
        let m = e.medidas;
        let habilitado = ui.is_enabled();
        let anterior = *escolhido;
        if !rotulos.is_empty() {
            *escolhido = (*escolhido).min(rotulos.len() - 1);
        }
        let folga = (m.borda * 2.0).max(2.0);
        let altura_seg = m.altura_controle - 2.0 * folga;
        let fonte = e.fonte_corpo();
        let cor_texto = |sel: bool| {
            if !habilitado {
                e.cor("button-disabled-fg")
            } else if sel {
                e.cor("color-text-primary")
            } else {
                e.cor("color-text-secondary")
            }
        };
        let n = rotulos.len().max(1) as f32;
        let util = ui.available_width() - 2.0 * folga;
        let teto = (util / n).max(m.altura_controle);
        let galleys: Vec<_> = rotulos
            .iter()
            .enumerate()
            .map(|(i, r)| {
                let mut job = LayoutJob::simple_singleline(
                    (*r).to_owned(),
                    fonte.clone(),
                    cor_texto(i == *escolhido),
                );
                job.wrap.max_width = (teto - 2.0 * m.respiro_controle).max(1.0);
                job.wrap.max_rows = 1;
                job.wrap.break_anywhere = true;
                ui.painter().layout_job(job)
            })
            .collect();
        let larguras: Vec<f32> = galleys
            .iter()
            .map(|g| g.size().x + 2.0 * m.respiro_controle)
            .collect();
        let total = larguras.iter().sum::<f32>() + 2.0 * folga;
        let (rect, mut resposta) =
            ui.allocate_exact_size(vec2(total, m.altura_controle), Sense::hover());
        let raio = e.raio(2);
        ui.painter().rect(
            rect,
            raio,
            e.cor("segmented-bg"),
            Stroke::new(m.borda, e.cor("color-border-visual")),
            StrokeKind::Inside,
        );
        let mut x = rect.left() + folga;
        let mut segmentos: Vec<Response> = Vec::with_capacity(rotulos.len());
        for (i, (g, w)) in galleys.into_iter().zip(&larguras).enumerate() {
            let r = Rect::from_min_size(Pos2::new(x, rect.top() + folga), vec2(*w, altura_seg));
            let seg = ui.interact(
                r,
                id.with(i),
                if habilitado {
                    Sense::click()
                } else {
                    Sense::focusable_noninteractive()
                },
            );
            let marcado = i == *escolhido;
            seg.widget_info(|| {
                WidgetInfo::selected(WidgetType::RadioButton, habilitado, marcado, rotulos[i])
            });
            if seg.clicked() {
                *escolhido = i;
                seg.request_focus();
            }
            if seg.has_focus() || seg.clicked() {
                // As setas esquerda/direita são do grupo: o egui não move o foco por conta própria.
                ui.memory_mut(|mem| {
                    mem.set_focus_lock_filter(
                        seg.id,
                        egui::EventFilter {
                            horizontal_arrows: true,
                            ..egui::EventFilter::default()
                        },
                    );
                });
            }
            let ativo = i == *escolhido;
            let raio_seg = e.raio(1);
            if ativo {
                ui.painter().rect(
                    r,
                    raio_seg,
                    e.cor("segmented-selected-bg"),
                    Stroke::new(m.borda, e.cor("color-border-functional")),
                    StrokeKind::Inside,
                );
            } else if habilitado && seg.is_pointer_button_down_on() {
                ui.painter()
                    .rect_filled(r, raio_seg, e.cor("button-quiet-pressed"));
            } else if habilitado && seg.hovered() {
                ui.painter()
                    .rect_filled(r, raio_seg, e.cor("button-quiet-hover"));
            }
            ui.painter()
                .galley(r.center() - g.size() / 2.0, g, cor_texto(ativo));
            e.desenhar_foco(ui, &seg, raio_seg);
            segmentos.push(seg);
            x += w;
        }
        // Setas: o grupo move foco e escolha (o segmento que acabou de ganhar o foco, por Tab ou
        // programaticamente, vira o escolhido).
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
    })
}
