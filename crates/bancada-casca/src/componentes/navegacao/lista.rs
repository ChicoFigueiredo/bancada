//! Lista de navegação (menu lateral de seções): ícone, rótulo, contagem e item ativo.

use super::comum::{consumir, cortar, texto_esq, travar_setas};
use crate::componentes::estilo::EstiloDs;
use egui::{Align2, Key, Rect, Response, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};
use std::hash::Hash;

/// Um item da lista de navegação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemDeNavegacao {
    /// Rótulo.
    pub rotulo: String,
    /// Glifo do ícone (já resolvido pelo chamador, por exemplo via `FamiliaDeIcones`).
    pub icone: Option<String>,
    /// Contagem (pendências, itens).
    pub contagem: Option<u32>,
    /// `Some(motivo)`: desabilitado.
    pub desabilitado: Option<String>,
}

impl ItemDeNavegacao {
    /// Item com rótulo.
    pub fn novo(rotulo: impl Into<String>) -> Self {
        Self {
            rotulo: rotulo.into(),
            icone: None,
            contagem: None,
            desabilitado: None,
        }
    }

    /// Com ícone.
    #[must_use]
    pub fn icone(mut self, glifo: impl Into<String>) -> Self {
        self.icone = Some(glifo.into());
        self
    }

    /// Com contagem.
    #[must_use]
    pub fn contagem(mut self, n: u32) -> Self {
        self.contagem = Some(n);
        self
    }

    /// Desabilitado, com o motivo.
    #[must_use]
    pub fn desabilitado(mut self, motivo: impl Into<String>) -> Self {
        self.desabilitado = Some(motivo.into());
        self
    }
}

/// Lista de navegação. `ativo` é o índice do item atual. Uma parada de Tab; ↑/↓ movem (pulando
/// desabilitados), Home/End, Enter/Espaço ou clique ativam. A resposta marca `changed()` quando
/// o item ativo mudou.
pub fn lista_de_navegacao(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    ativo: &mut usize,
    itens: &[ItemDeNavegacao],
) -> Response {
    let base = ui.make_persistent_id(id_salt);
    let antes = *ativo;
    let mut geral = ui
        .scope(|ui| corpo_da_lista(ui, base, ativo, itens))
        .response;
    if *ativo != antes {
        geral.mark_changed();
    }
    geral
}

fn corpo_da_lista(ui: &mut Ui, base: egui::Id, ativo: &mut usize, itens: &[ItemDeNavegacao]) {
    let e = EstiloDs::do_contexto(ui.ctx());
    if itens.is_empty() {
        return;
    }
    *ativo = (*ativo).min(itens.len() - 1);
    let ligado = |i: usize| itens[i].desabilitado.is_none();
    let id_de = |i: usize| base.with(i);
    travar_setas(ui, id_de(*ativo), false, true);
    if ui.memory(|m| m.has_focus(id_de(*ativo))) {
        let a = *ativo;
        let alvo = if consumir(ui, Key::ArrowDown) {
            (a + 1..itens.len()).find(|i| ligado(*i))
        } else if consumir(ui, Key::ArrowUp) {
            (0..a).rev().find(|i| ligado(*i))
        } else if consumir(ui, Key::Home) {
            (0..itens.len()).find(|i| ligado(*i))
        } else if consumir(ui, Key::End) {
            (0..itens.len()).rev().find(|i| ligado(*i))
        } else {
            None
        };
        if let Some(n) = alvo {
            *ativo = n;
            ui.memory_mut(|m| m.request_focus(id_de(n)));
        }
    }
    let fonte = e.fonte_corpo();
    let pad = e.medidas.respiro_controle;
    for (i, it) in itens.iter().enumerate() {
        let (rect, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), e.medidas.altura_controle),
            Sense::hover(),
        );
        let sel = i == *ativo;
        let sense = match (ligado(i), sel) {
            (false, _) => Sense::hover(),
            (true, true) => Sense::click(),
            (true, false) => Sense::CLICK,
        };
        let resp = ui.interact(rect, id_de(i), sense);
        let rotulo_acc = match (&it.desabilitado, it.contagem) {
            (Some(m), _) => format!("{} ({m})", it.rotulo),
            (None, Some(n)) => format!("{}, {n}", it.rotulo),
            _ => it.rotulo.clone(),
        };
        resp.widget_info(|| {
            WidgetInfo::selected(
                WidgetType::SelectableLabel,
                ligado(i),
                sel,
                rotulo_acc.clone(),
            )
        });
        if resp.clicked() && ligado(i) {
            *ativo = i;
            ui.memory_mut(|m| m.request_focus(id_de(i)));
        }
        let p = ui.painter().clone();
        if sel {
            p.rect_filled(rect, e.raio(2), e.cor("nav-current-bg"));
            p.rect_filled(
                Rect::from_min_size(rect.min + vec2(0.0, 4.0), vec2(3.0, rect.height() - 8.0)),
                e.raio(1),
                e.cor("nav-current-mark"),
            );
        } else if resp.hovered() && ligado(i) {
            p.rect_filled(rect, e.raio(2), e.cor("option-hover"));
        }
        let cor = if ligado(i) {
            e.cor("color-text-primary")
        } else {
            e.cor("button-disabled-fg")
        };
        let mut x = rect.left() + pad;
        if let Some(g) = &it.icone {
            p.text(
                pos2(x + e.medidas.icone_p / 2.0, rect.center().y),
                Align2::CENTER_CENTER,
                g,
                egui::FontId::proportional(e.medidas.icone_p),
                cor,
            );
            x += e.medidas.icone_p + e.medidas.vao;
        }
        let reserva = it.contagem.map_or(0.0, |_| 3.0 * e.medidas.icone_p);
        let rotulo = cortar(ui, &it.rotulo, &fonte, rect.right() - x - pad - reserva);
        texto_esq(&p, x, rect.center().y, &rotulo, fonte.clone(), cor);
        if let Some(n) = it.contagem {
            p.text(
                pos2(rect.right() - pad, rect.center().y),
                Align2::RIGHT_CENTER,
                n.to_string(),
                e.fonte_auxiliar(),
                e.cor("color-text-secondary"),
            );
        }
        e.desenhar_foco(ui, &resp, e.raio(2));
        if let Some(m) = &it.desabilitado {
            resp.on_hover_text(m);
        }
    }
}
