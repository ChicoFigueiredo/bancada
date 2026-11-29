//! Marcador neutro da Ação Grande sem ícone (C12): um círculo pequeno vazado, em tinta suave,
//! no lugar do ícone. Nunca um quadrado, que parece caixa de seleção. Fica à parte do
//! `botao_acao` para não mexer no desenho do botão: o ramo `Grande` só o chama.

use crate::tema::{Medidas, Paleta};
use egui::{Painter, Rect, Stroke, pos2};

/// Desenha o marcador onde o ícone ficaria (topo do botão) e devolve o `y` onde o rótulo deve
/// começar, abaixo dele.
pub(super) fn pintar_marcador_sem_icone(
    painter: &Painter,
    rect: Rect,
    paleta: &Paleta,
    medidas: &Medidas,
    habilitada: bool,
) -> f32 {
    let topo = rect.top() + 6.0;
    let altura_icone = medidas.icone_g;
    let raio = (altura_icone * 0.2).clamp(3.0, 7.0);
    let cor = if habilitada {
        paleta.tinta_suave
    } else {
        paleta.tinta_desabilitada
    };
    painter.circle_stroke(
        pos2(rect.center().x, topo + altura_icone / 2.0),
        raio,
        Stroke::new(1.5, cor),
    );
    topo + altura_icone + 2.0
}
