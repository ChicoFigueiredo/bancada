//! Ajudas compartilhadas pelos componentes de navegação: teclas, travamento das setas,
//! medição de texto, setas desenhadas e linha de lista pintada com tokens.

use crate::componentes::estilo::EstiloDs;
use egui::{Align2, Color32, EventFilter, Id, Key, Modifiers, Painter, Pos2, Rect, Ui, pos2};

/// Consome a tecla (sem modificadores) e diz se ela foi apertada neste quadro.
pub(crate) fn consumir(ui: &Ui, tecla: Key) -> bool {
    ui.input_mut(|i| i.consume_key(Modifiers::NONE, tecla))
}

/// Como [`consumir`], com Shift.
pub(crate) fn consumir_shift(ui: &Ui, tecla: Key) -> bool {
    ui.input_mut(|i| i.consume_key(Modifiers::SHIFT, tecla))
}

/// Faz as setas pertencerem ao widget `id` enquanto ele tem o foco (o egui não move o foco).
pub(crate) fn travar_setas(ui: &Ui, id: Id, horizontal: bool, vertical: bool) {
    ui.memory_mut(|m| {
        if m.has_focus(id) {
            m.set_focus_lock_filter(
                id,
                EventFilter {
                    tab: false,
                    horizontal_arrows: horizontal,
                    vertical_arrows: vertical,
                    escape: false,
                },
            );
        }
    });
}

/// Largura de um texto numa fonte, sem quebra.
pub(crate) fn largura_do_texto(ui: &Ui, texto: &str, fonte: egui::FontId) -> f32 {
    ui.painter()
        .layout_no_wrap(texto.to_owned(), fonte, Color32::PLACEHOLDER)
        .size()
        .x
}

/// Direção de uma seta desenhada.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lado {
    Baixo,
    Direita,
}

/// Triângulo pequeno apontando para `lado`.
pub(crate) fn seta(p: &Painter, c: Pos2, lado: f32, para: Lado, cor: Color32) {
    let m = lado / 2.0;
    let pontos = match para {
        Lado::Baixo => [
            pos2(c.x - m, c.y - m * 0.6),
            pos2(c.x + m, c.y - m * 0.6),
            pos2(c.x, c.y + m * 0.8),
        ],
        Lado::Direita => [
            pos2(c.x - m * 0.6, c.y - m),
            pos2(c.x - m * 0.6, c.y + m),
            pos2(c.x + m * 0.8, c.y),
        ],
    };
    p.add(egui::Shape::convex_polygon(
        pontos.to_vec(),
        cor,
        egui::Stroke::NONE,
    ));
}

/// Pinta o fundo de uma linha de lista: selecionada, em hover ou nada.
pub(crate) fn fundo_da_linha(
    p: &Painter,
    e: &EstiloDs,
    rect: Rect,
    selecionada: bool,
    hover: bool,
) {
    let cor = if selecionada {
        e.cor("option-selected")
    } else if hover {
        e.cor("option-hover")
    } else {
        return;
    };
    p.rect_filled(rect, e.raio(2), cor);
}

/// Desenha texto à esquerda, centrado na vertical, a partir de `x`.
pub(crate) fn texto_esq(
    p: &Painter,
    x: f32,
    cy: f32,
    texto: &str,
    fonte: egui::FontId,
    cor: Color32,
) {
    p.text(pos2(x, cy), Align2::LEFT_CENTER, texto, fonte, cor);
}

/// Corta `texto` com reticências para caber em `largura`.
pub(crate) fn cortar(ui: &Ui, texto: &str, fonte: &egui::FontId, largura: f32) -> String {
    if largura_do_texto(ui, texto, fonte.clone()) <= largura {
        return texto.to_owned();
    }
    let mut s: Vec<char> = texto.chars().collect();
    while !s.is_empty() {
        s.pop();
        let t: String = s.iter().collect::<String>() + "…";
        if largura_do_texto(ui, &t, fonte.clone()) <= largura {
            return t;
        }
    }
    "…".to_owned()
}
