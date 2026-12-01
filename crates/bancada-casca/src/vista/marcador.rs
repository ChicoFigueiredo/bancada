//! Marcador neutro da Ação Grande sem ícone (C12): um círculo pequeno vazado, em tinta suave,
//! no lugar do ícone. Nunca um quadrado, que parece caixa de seleção. Fica à parte do
//! `botao_acao` para não mexer no desenho do botão: o ramo `Grande` só o chama.

use crate::tema::{Medidas, Paleta};
use egui::{Painter, Pos2, Stroke};

/// Desenha o marcador no centro da célula do ícone (ou do botão só-ícone).
pub(super) fn pintar_marcador_sem_icone(
    painter: &Painter,
    centro: Pos2,
    medidas: &Medidas,
    paleta: &Paleta,
    habilitada: bool,
) {
    let raio = (medidas.icone_g * 0.2).clamp(3.0, 7.0);
    let cor = if habilitada {
        paleta.tinta_suave
    } else {
        paleta.tinta_desabilitada
    };
    painter.circle_stroke(centro, raio, Stroke::new(1.5, cor));
}
