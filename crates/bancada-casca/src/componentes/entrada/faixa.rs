//! Slider (um polegar) e range (dois polegares), com `slider-*`.
//!
//! O ponteiro age na área toda (clicar no trilho leva o polegar mais próximo até lá; arrastar o
//! move). Cada polegar é um alvo de foco: setas movem um passo, `Shift` ou `PageUp`/`PageDown`
//! dez passos, `Home`/`End` os extremos. No range, os polegares não se cruzam.

use crate::componentes::estilo::EstiloDs;
use egui::{
    EventFilter, Id, Key, Modifiers, Pos2, Response, Sense, Stroke, Ui, WidgetInfo, pos2, vec2,
};
use std::ops::RangeInclusive;

const MINIMO: &str = "Mínimo";
const MAXIMO: &str = "Máximo";

/// Slider de um valor, com passo de um centésimo da faixa.
pub fn deslizante(ui: &mut Ui, valor: &mut f64, faixa: RangeInclusive<f64>) -> Response {
    let passo = (faixa.end() - faixa.start()) / 100.0;
    deslizante_com_passo(ui, valor, faixa, passo)
}

/// Slider de um valor, com `passo` (as setas e o ponteiro acompanham o passo).
pub fn deslizante_com_passo(
    ui: &mut Ui,
    valor: &mut f64,
    faixa: RangeInclusive<f64>,
    passo: f64,
) -> Response {
    let mut v = [*valor];
    let r = faixa_de_polegares(ui, &mut v, &faixa, passo, &["Valor"]);
    *valor = v[0];
    r
}

/// Range de dois valores `(inferior, superior)`, com passo de um centésimo da faixa.
pub fn intervalo(ui: &mut Ui, valores: &mut (f64, f64), faixa: RangeInclusive<f64>) -> Response {
    let passo = (faixa.end() - faixa.start()) / 100.0;
    intervalo_com_passo(ui, valores, faixa, passo)
}

/// Range de dois valores, com `passo`.
pub fn intervalo_com_passo(
    ui: &mut Ui,
    valores: &mut (f64, f64),
    faixa: RangeInclusive<f64>,
    passo: f64,
) -> Response {
    let mut v = [valores.0, valores.1];
    let r = faixa_de_polegares(ui, &mut v, &faixa, passo, &[MINIMO, MAXIMO]);
    *valores = (v[0], v[1]);
    r
}

fn encaixar(v: f64, min: f64, passo: f64) -> f64 {
    if passo > 0.0 {
        ((v - min) / passo).round() * passo + min
    } else {
        v
    }
}

/// Núcleo de slider e range: 1 ou 2 polegares em `valores`.
fn faixa_de_polegares(
    ui: &mut Ui,
    valores: &mut [f64],
    faixa: &RangeInclusive<f64>,
    passo: f64,
    nomes: &[&str],
) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let e = EstiloDs::do_contexto(ui.ctx());
        let (min, max) = (*faixa.start(), *faixa.end());
        let n = valores.len();
        let base: Id = ui.auto_id_with("bancada-faixa");
        let ativo = ui.is_enabled();
        // Entrada do app: limita, encaixa e ordena.
        for v in valores.iter_mut() {
            *v = if v.is_nan() { min } else { v.clamp(min, max) };
        }
        if n == 2 && valores[0] > valores[1] {
            valores.swap(0, 1);
        }
        let lado = e.medidas.altura_controle;
        let largura = ui.available_width().min(lado * 8.0).max(lado * 2.0);
        let (rect, _) = ui.allocate_exact_size(vec2(largura, lado), Sense::hover());
        let mut area = ui.interact(rect, base, Sense::CLICK | Sense::DRAG);
        let raio_p = lado * 0.3;
        let (x0, x1) = (rect.left() + raio_p, rect.right() - raio_p);
        let cy = rect.center().y;
        let x_de = |v: f64| -> f32 {
            if max > min {
                x0 + ((v - min) / (max - min)) as f32 * (x1 - x0)
            } else {
                x0
            }
        };
        let v_de = |x: f32| -> f64 {
            if x1 > x0 {
                min + f64::from(((x - x0) / (x1 - x0)).clamp(0.0, 1.0)) * (max - min)
            } else {
                min
            }
        };
        let limites = |valores: &[f64], i: usize| -> (f64, f64) {
            match (n, i) {
                (2, 0) => (min, valores[1]),
                (2, _) => (valores[0], max),
                _ => (min, max),
            }
        };
        let antes = valores.to_vec();
        let id_ativo = base.with("polegar-ativo");
        let polegares: Vec<Response> = (0..n)
            .map(|i| {
                let r = egui::Rect::from_center_size(
                    pos2(x_de(valores[i]), cy),
                    vec2(raio_p * 2.0, raio_p * 2.0),
                );
                ui.interact(r, base.with(i), Sense::FOCUSABLE)
            })
            .collect();
        // Ponteiro.
        if ativo && area.is_pointer_button_down_on() {
            if let Some(p) = area.interact_pointer_pos() {
                let i = ui
                    .data(|d| d.get_temp::<usize>(id_ativo))
                    .unwrap_or_else(|| mais_proximo(valores, p, &x_de));
                ui.data_mut(|d| d.insert_temp(id_ativo, i));
                let (lo, hi) = limites(valores, i);
                valores[i] = encaixar(v_de(p.x), min, passo).clamp(lo, hi);
                ui.memory_mut(|m| m.request_focus(base.with(i)));
            }
        } else {
            ui.data_mut(|d| d.remove::<usize>(id_ativo));
        }
        // Teclado.
        for (i, pol) in polegares.iter().enumerate() {
            if !(ativo && pol.has_focus()) {
                continue;
            }
            ui.memory_mut(|m| {
                m.set_focus_lock_filter(
                    pol.id,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        tab: false,
                        escape: false,
                    },
                );
            });
            let (lo, hi) = limites(valores, i);
            let delta = ui.input_mut(|inp| {
                let grande = passo * 10.0;
                if inp.consume_key(Modifiers::SHIFT, Key::ArrowRight)
                    || inp.consume_key(Modifiers::SHIFT, Key::ArrowUp)
                    || inp.consume_key(Modifiers::NONE, Key::PageUp)
                {
                    Some(grande)
                } else if inp.consume_key(Modifiers::SHIFT, Key::ArrowLeft)
                    || inp.consume_key(Modifiers::SHIFT, Key::ArrowDown)
                    || inp.consume_key(Modifiers::NONE, Key::PageDown)
                {
                    Some(-grande)
                } else if inp.consume_key(Modifiers::NONE, Key::ArrowRight)
                    || inp.consume_key(Modifiers::NONE, Key::ArrowUp)
                {
                    Some(passo)
                } else if inp.consume_key(Modifiers::NONE, Key::ArrowLeft)
                    || inp.consume_key(Modifiers::NONE, Key::ArrowDown)
                {
                    Some(-passo)
                } else {
                    None
                }
            });
            if let Some(d) = delta {
                valores[i] = encaixar(valores[i] + d, min, passo).clamp(lo, hi);
            }
            if ui.input_mut(|inp| inp.consume_key(Modifiers::NONE, Key::Home)) {
                valores[i] = lo;
            }
            if ui.input_mut(|inp| inp.consume_key(Modifiers::NONE, Key::End)) {
                valores[i] = hi;
            }
        }
        // Pintura.
        if ui.is_rect_visible(rect) {
            let esp = (lado * 0.16).max(e.medidas.borda * 2.0);
            let (trilho, enchimento) = if ativo {
                (e.cor("slider-track"), e.cor("slider-fill"))
            } else {
                (e.cor("slider-track"), e.cor("color-text-disabled"))
            };
            let barra = |a: f32, b: f32| {
                egui::Rect::from_min_max(pos2(a, cy - esp / 2.0), pos2(b, cy + esp / 2.0))
            };
            let raio = egui::CornerRadius::same(255);
            let p = ui.painter();
            p.rect_filled(barra(x0, x1), raio, trilho);
            let (ini, fim) = if n == 2 {
                (x_de(valores[0]), x_de(valores[1]))
            } else {
                (x0, x_de(valores[0]))
            };
            p.rect_filled(barra(ini, fim), raio, enchimento);
            for (i, pol) in polegares.iter().enumerate() {
                let c: Pos2 = pos2(x_de(valores[i]), cy);
                let realce = ativo && (pol.has_focus() || area.hovered());
                let borda = if realce {
                    e.cor("field-border-focus")
                } else {
                    e.cor("slider-thumb-border")
                };
                p.circle(
                    c,
                    raio_p - e.medidas.borda,
                    if ativo {
                        e.cor("slider-thumb")
                    } else {
                        e.cor("color-surface-3")
                    },
                    Stroke::new(e.medidas.borda * 2.0, borda),
                );
                if pol.has_focus() {
                    p.circle_stroke(
                        c,
                        raio_p + e.medidas.afastamento_foco + e.medidas.largura_foco / 2.0,
                        e.anel_de_foco(),
                    );
                }
            }
        }
        for (i, pol) in polegares.iter().enumerate() {
            let (valor, nome) = (valores[i], nomes[i]);
            pol.widget_info(|| WidgetInfo::slider(ativo, valor, nome));
        }
        if valores != antes.as_slice() {
            area.mark_changed();
        }
        area
    })
}

/// Índice do polegar mais perto do ponteiro (empate: o do lado do ponteiro).
fn mais_proximo(valores: &[f64], p: Pos2, x_de: &dyn Fn(f64) -> f32) -> usize {
    if valores.len() == 1 {
        return 0;
    }
    let (a, b) = (x_de(valores[0]), x_de(valores[1]));
    let (da, db) = ((p.x - a).abs(), (p.x - b).abs());
    if (da - db).abs() < f32::EPSILON {
        usize::from(p.x > a)
    } else {
        usize::from(db < da)
    }
}
