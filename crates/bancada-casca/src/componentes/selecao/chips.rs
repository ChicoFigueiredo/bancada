//! Chips: o [`ChipDeFiltro`] (alternável e removível) e o desenho que o [`super::MultiSelect`]
//! reaproveita para os valores escolhidos.

use crate::componentes::estilo::EstiloDs;
use crate::vista::glifos;
use egui::{
    Color32, FontId, Galley, Id as IdDoWidget, Key, Modifiers, Pos2, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType, pos2, text::LayoutJob, vec2,
};
use std::hash::Hash;
use std::sync::Arc;

use super::TextosSelecao;

/// Altura de um chip (um pouco menor que a do controle, para caber dentro de um campo).
pub(crate) fn altura_do_chip(e: &EstiloDs) -> f32 {
    (e.medidas.altura_controle - 2.0 * e.medidas.vao).max(e.medidas.altura_linha * 0.8)
}

/// O que um chip mostra.
pub(crate) struct ConteudoDoChip<'a> {
    pub rotulo: &'a str,
    pub icone: Option<&'a str>,
    /// Marca "removida" (a opção deixou de existir), em `color-warning`.
    pub removida: Option<&'a str>,
    pub removivel: bool,
    /// Mostra a marca de selecionado (✓) antes do texto.
    pub marca: bool,
}

/// O chip medido: o texto já em linha e a largura total.
pub(crate) struct ChipMedido {
    galley: Arc<Galley>,
    pub largura: f32,
    pad: f32,
    lado: f32,
}

fn trabalho(
    c: &ConteudoDoChip<'_>,
    e: &EstiloDs,
    fonte: FontId,
    cor: Color32,
    max: f32,
) -> LayoutJob {
    let mut job = LayoutJob::default();
    job.wrap.max_width = max;
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let mut texto = String::new();
    if let Some(i) = c.icone {
        texto.push_str(i);
        texto.push(' ');
    }
    texto.push_str(c.rotulo);
    job.append(&texto, 0.0, egui::TextFormat::simple(fonte.clone(), cor));
    if let Some(t) = c.removida {
        job.append(
            &format!(" {t}"),
            0.0,
            egui::TextFormat::simple(e.fonte_auxiliar(), e.cor("color-warning")),
        );
    }
    job
}

/// Mede um chip com a largura máxima `max` (o texto trunca com reticências).
pub(crate) fn medir_chip(
    ui: &Ui,
    e: &EstiloDs,
    c: &ConteudoDoChip<'_>,
    max: f32,
    cor: Color32,
) -> ChipMedido {
    let pad = e.medidas.vao * 2.0;
    let lado = e.medidas.icone_p;
    let extras = pad * 2.0
        + if c.marca {
            lado + e.medidas.vao / 2.0
        } else {
            0.0
        }
        + if c.removivel {
            lado + e.medidas.vao / 2.0
        } else {
            0.0
        };
    let galley = ui.painter().layout_job(trabalho(
        c,
        e,
        e.fonte_auxiliar(),
        cor,
        (max - extras).max(e.medidas.altura_controle),
    ));
    ChipMedido {
        largura: galley.size().x + extras,
        galley,
        pad,
        lado,
    }
}

/// Estado visual de um chip.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct AspectoDoChip {
    pub selecionado: bool,
    pub hover: bool,
    pub hover_x: bool,
    pub desabilitado: bool,
    pub removida: bool,
}

/// O retângulo do botão de remover de um chip em `rect`.
pub(crate) fn rect_do_x(e: &EstiloDs, rect: Rect) -> Rect {
    let lado = e.medidas.icone_p;
    Rect::from_center_size(
        pos2(
            rect.right() - e.medidas.vao * 2.0 - lado / 2.0 + e.medidas.vao / 2.0,
            rect.center().y,
        ),
        vec2(lado, lado),
    )
}

/// Pinta um chip medido em `rect`.
pub(crate) fn pintar_chip(
    ui: &Ui,
    e: &EstiloDs,
    rect: Rect,
    m: &ChipMedido,
    c: &ConteudoDoChip<'_>,
    a: AspectoDoChip,
) {
    let p = ui.painter();
    let fundo = if a.selecionado {
        e.cor("chip-selected-bg")
    } else if a.hover && !a.desabilitado {
        e.cor("color-control-hover")
    } else {
        e.cor("chip-bg")
    };
    let borda = if a.removida {
        Stroke::new(e.medidas.borda, e.cor("color-warning"))
    } else if a.selecionado {
        Stroke::new(e.medidas.borda * 1.5, e.cor("button-selected-border"))
    } else {
        Stroke::new(e.medidas.borda, e.cor("chip-border"))
    };
    p.rect(rect, e.raio(4), fundo, borda, StrokeKind::Inside);
    let mut x = rect.left() + m.pad;
    let cor = if a.desabilitado {
        e.cor("button-disabled-fg")
    } else {
        e.cor("field-fg")
    };
    if c.marca {
        let r = Rect::from_min_size(
            pos2(x, rect.center().y - m.lado / 2.0),
            vec2(m.lado, m.lado),
        );
        glifos::marca(p, r, cor);
        x += m.lado + e.medidas.vao / 2.0;
    }
    let pos: Pos2 = pos2(x, rect.center().y - m.galley.size().y / 2.0);
    p.galley(pos, Arc::clone(&m.galley), cor);
    if c.removivel {
        let r = rect_do_x(e, rect);
        if a.hover_x && !a.desabilitado {
            p.rect_filled(r.expand(1.0), e.raio(4), e.cor("color-control-pressed"));
        }
        glifos::fechar(p, r, cor);
    }
}

/// O que o chip avisa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDoChip {
    /// O chip alternou; o novo valor está em `selecionado`.
    Alternou(bool),
    /// O usuário pediu para remover o chip (×, Delete ou Backspace).
    Removeu,
}

/// A resposta de um [`ChipDeFiltro`].
#[derive(Debug, Clone)]
pub struct RespostaDoChip {
    /// A resposta do chip.
    pub resposta: Response,
    /// O que aconteceu neste quadro.
    pub evento: Option<EventoDoChip>,
}

/// Chip de filtro: alterna (Espaço, Enter ou clique) e, se removível, remove (×, Delete ou
/// Backspace). O app guarda o `bool`. Selecionado = fundo `chip-selected-bg`, borda mais grossa
/// e marca ✓ (não só cor). Desabilitado leva o motivo como dica.
#[derive(Debug)]
pub struct ChipDeFiltro<'a> {
    salt: IdDoWidget,
    rotulo: &'a str,
    selecionado: &'a mut bool,
    icone: Option<&'a str>,
    removivel: bool,
    desabilitado: Option<&'a str>,
    textos: &'a TextosSelecao,
}

impl<'a> ChipDeFiltro<'a> {
    /// Chip com `salt`, o `rotulo` e o estado alternável.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        rotulo: &'a str,
        selecionado: &'a mut bool,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-chip", salt)),
            rotulo,
            selecionado,
            icone: None,
            removivel: false,
            desabilitado: None,
            textos: TextosSelecao::padrao(),
        }
    }

    /// Ícone como texto, antes do rótulo.
    #[must_use]
    pub fn icone(mut self, icone: &'a str) -> Self {
        self.icone = Some(icone);
        self
    }

    /// Mostra o × de remover.
    #[must_use]
    pub fn removivel(mut self, sim: bool) -> Self {
        self.removivel = sim;
        self
    }

    /// Desabilita o chip, com o motivo (dica).
    #[must_use]
    pub fn desabilitado(mut self, motivo: &'a str) -> Self {
        self.desabilitado = Some(motivo);
        self
    }

    /// Textos fixos (tradução).
    #[must_use]
    pub fn textos(mut self, textos: &'a TextosSelecao) -> Self {
        self.textos = textos;
        self
    }

    /// Desenha o chip.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaDoChip {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = ui.make_persistent_id(self.salt);
        let habilitado = self.desabilitado.is_none();
        let conteudo = ConteudoDoChip {
            rotulo: self.rotulo,
            icone: self.icone,
            removida: None,
            removivel: self.removivel,
            marca: *self.selecionado,
        };
        let m = medir_chip(ui, &e, &conteudo, ui.available_width(), e.cor("field-fg"));
        let (rect, _) = ui.allocate_exact_size(vec2(m.largura, altura_do_chip(&e)), Sense::hover());
        let mut resp = ui.interact(
            rect,
            id,
            if habilitado {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if let Some(motivo) = self.desabilitado {
            resp = resp.on_hover_text(motivo);
        }
        let x = rect_do_x(&e, rect);
        let ponteiro = resp.hover_pos();
        let hover_x = self.removivel && ponteiro.is_some_and(|p| x.expand(2.0).contains(p));
        let mut evento = None;
        if habilitado && resp.clicked() {
            let no_x = self.removivel
                && resp
                    .interact_pointer_pos()
                    .is_some_and(|p| x.expand(2.0).contains(p));
            if no_x {
                evento = Some(EventoDoChip::Removeu);
            } else {
                *self.selecionado = !*self.selecionado;
                evento = Some(EventoDoChip::Alternou(*self.selecionado));
                resp.mark_changed();
            }
        }
        if habilitado && self.removivel && resp.has_focus() {
            let tira = ui.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Delete)
                    || i.consume_key(Modifiers::NONE, Key::Backspace)
            });
            if tira {
                evento = Some(EventoDoChip::Removeu);
            }
        }
        let conteudo = ConteudoDoChip {
            marca: *self.selecionado,
            ..conteudo
        };
        if ui.is_rect_visible(rect) {
            let a = AspectoDoChip {
                selecionado: *self.selecionado,
                hover: resp.hovered(),
                hover_x,
                desabilitado: !habilitado,
                removida: false,
            };
            pintar_chip(ui, &e, rect, &m, &conteudo, a);
            e.desenhar_foco(ui, &resp, e.raio(4));
        }
        let (rotulo, removivel, remover) = (self.rotulo, self.removivel, &self.textos.remover);
        let sel = *self.selecionado;
        resp.widget_info(|| {
            let mut w = WidgetInfo::selected(WidgetType::Checkbox, habilitado, sel, rotulo);
            if removivel {
                w.hint_text = Some(format!("{remover}: Delete"));
            }
            w
        });
        RespostaDoChip {
            resposta: resp,
            evento,
        }
    }
}
