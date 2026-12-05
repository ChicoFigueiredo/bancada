//! Split panes: dois painéis com divisor arrastável, por teclado e restaurável.

use super::comum::{consumir, consumir_shift, travar_setas};
use crate::componentes::estilo::EstiloDs;
use egui::{CursorIcon, Key, Rect, Response, Sense, Stroke, Ui, UiBuilder, WidgetInfo, pos2, vec2};
use std::hash::Hash;

/// Como os painéis se dispõem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EixoDoSplit {
    /// Lado a lado; o divisor é vertical e as setas ←/→ o movem.
    #[default]
    Horizontal,
    /// Um sobre o outro; o divisor é horizontal e as setas ↑/↓ o movem.
    Vertical,
}

/// Opções de [`split_panes`].
#[derive(Debug, Clone, Copy)]
pub struct OpcoesDoSplit<'a> {
    /// Disposição.
    pub eixo: EixoDoSplit,
    /// Fração restaurada pelo duplo clique (0 a 1).
    pub padrao: f32,
    /// Tamanho mínimo de cada painel, em pontos (mínimo semântico).
    pub minimo: f32,
    /// Altura usada quando o espaço disponível é ilimitado (dentro de rolagem).
    pub altura_reserva: f32,
    /// Nome acessível do divisor (i18n).
    pub rotulo: &'a str,
}

impl Default for OpcoesDoSplit<'_> {
    fn default() -> Self {
        Self {
            eixo: EixoDoSplit::Horizontal,
            padrao: 0.5,
            minimo: 96.0,
            altura_reserva: 240.0,
            rotulo: "Divisor",
        }
    }
}

/// Dois painéis separados por um divisor. `fracao` (0 a 1: parte do primeiro painel) é do app,
/// que a persiste. Arrastar move; com o foco no divisor, as setas movem 2% (Shift: 10%), Home e
/// End vão aos mínimos; o duplo clique restaura `padrao`. Devolve a resposta do divisor.
pub fn split_panes(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    fracao: &mut f32,
    opcoes: OpcoesDoSplit<'_>,
    primeiro: impl FnOnce(&mut Ui),
    segundo: impl FnOnce(&mut Ui),
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.make_persistent_id(id_salt);
    let mut tam = ui.available_size_before_wrap();
    if !tam.y.is_finite() {
        tam.y = opcoes.altura_reserva;
    }
    if !tam.x.is_finite() {
        tam.x = 480.0;
    }
    let (total, _) = ui.allocate_exact_size(tam, Sense::hover());
    let horiz = opcoes.eixo == EixoDoSplit::Horizontal;
    let espessura = e.medidas.vao_grupo;
    let comprimento = if horiz { total.width() } else { total.height() } - espessura;
    let (lo, hi) = if comprimento >= 2.0 * opcoes.minimo {
        (
            opcoes.minimo / comprimento,
            1.0 - opcoes.minimo / comprimento,
        )
    } else {
        (0.5, 0.5)
    };
    if !fracao.is_finite() {
        *fracao = opcoes.padrao;
    }
    *fracao = fracao.clamp(lo, hi);
    let primeiro_len = (*fracao * comprimento).round();
    let div = if horiz {
        Rect::from_min_size(
            pos2(total.left() + primeiro_len, total.top()),
            vec2(espessura, total.height()),
        )
    } else {
        Rect::from_min_size(
            pos2(total.left(), total.top() + primeiro_len),
            vec2(total.width(), espessura),
        )
    };
    let resp = ui.interact(div, id, Sense::click_and_drag());
    let passo_neg = if horiz { Key::ArrowLeft } else { Key::ArrowUp };
    let passo_pos = if horiz {
        Key::ArrowRight
    } else {
        Key::ArrowDown
    };
    travar_setas(ui, id, horiz, !horiz);
    if resp.has_focus() {
        if consumir_shift(ui, passo_neg) {
            *fracao -= 0.10;
        } else if consumir_shift(ui, passo_pos) {
            *fracao += 0.10;
        } else if consumir(ui, passo_neg) {
            *fracao -= 0.02;
        } else if consumir(ui, passo_pos) {
            *fracao += 0.02;
        } else if consumir(ui, Key::Home) {
            *fracao = lo;
        } else if consumir(ui, Key::End) {
            *fracao = hi;
        }
    }
    if resp.dragged()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let rel = if horiz {
            p.x - total.left()
        } else {
            p.y - total.top()
        } - espessura / 2.0;
        *fracao = rel / comprimento;
    }
    if resp.double_clicked() {
        *fracao = opcoes.padrao;
    }
    *fracao = fracao.clamp(lo, hi);
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(if horiz {
            CursorIcon::ResizeHorizontal
        } else {
            CursorIcon::ResizeVertical
        });
    }
    resp.widget_info(|| WidgetInfo::slider(true, f64::from(*fracao * 100.0), opcoes.rotulo));

    let primeiro_len = (*fracao * comprimento).round();
    let (r1, r2) = if horiz {
        (
            Rect::from_min_size(total.min, vec2(primeiro_len, total.height())),
            Rect::from_min_max(
                pos2(total.left() + primeiro_len + espessura, total.top()),
                total.max,
            ),
        )
    } else {
        (
            Rect::from_min_size(total.min, vec2(total.width(), primeiro_len)),
            Rect::from_min_max(
                pos2(total.left(), total.top() + primeiro_len + espessura),
                total.max,
            ),
        )
    };
    let mut a = ui.new_child(
        UiBuilder::new()
            .max_rect(r1.shrink(e.medidas.vao))
            .id_salt((id, 0)),
    );
    a.set_clip_rect(r1.intersect(ui.clip_rect()));
    primeiro(&mut a);
    let mut b = ui.new_child(
        UiBuilder::new()
            .max_rect(r2.shrink(e.medidas.vao))
            .id_salt((id, 1)),
    );
    b.set_clip_rect(r2.intersect(ui.clip_rect()));
    segundo(&mut b);

    let ativo = resp.hovered() || resp.dragged() || resp.has_focus();
    let p = ui.painter();
    let (cor, larg) = if ativo {
        (e.cor("splitter-active"), 2.0)
    } else {
        (e.cor("splitter-bg"), e.medidas.borda)
    };
    if horiz {
        p.vline(div.center().x, div.y_range(), Stroke::new(larg, cor));
    } else {
        p.hline(div.x_range(), div.center().y, Stroke::new(larg, cor));
    }
    e.desenhar_foco(ui, &resp, e.raio(1));
    resp
}
