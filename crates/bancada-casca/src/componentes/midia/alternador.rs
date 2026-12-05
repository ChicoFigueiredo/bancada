//! Alternador de representação: a mesma informação em "Fórmula | Gráfico | Tabela", num grupo
//! segmentado compacto. O app guarda o buffer de cada vista ([`BuffersPorVista`]); trocar de
//! vista não perde o que se digitou nas outras.

use super::comum::RespostaMidia;
use crate::componentes::estilo::EstiloDs;
use egui::{Key, Rect, Sense, Stroke, Ui, WidgetInfo, WidgetType, pos2, vec2};
use std::hash::Hash;

/// Uma vista do alternador.
#[derive(Debug, Clone, Copy)]
pub struct Representacao<'a> {
    /// Rótulo visível ("Fórmula").
    pub rotulo: &'a str,
    /// Dica ao pairar (pode repetir o rótulo ou explicar a vista).
    pub dica: Option<&'a str>,
    /// A vista está disponível?
    pub habilitada: bool,
    /// Por que não está (dica e descrição acessível quando desabilitada).
    pub motivo: Option<&'a str>,
}

impl<'a> Representacao<'a> {
    /// Uma vista habilitada, sem dica.
    #[must_use]
    pub fn nova(rotulo: &'a str) -> Self {
        Self {
            rotulo,
            dica: None,
            habilitada: true,
            motivo: None,
        }
    }

    /// Acrescenta uma dica.
    #[must_use]
    pub fn com_dica(mut self, dica: &'a str) -> Self {
        self.dica = Some(dica);
        self
    }

    /// Desabilita a vista, dizendo por quê.
    #[must_use]
    pub fn desabilitada(mut self, motivo: &'a str) -> Self {
        self.habilitada = false;
        self.motivo = Some(motivo);
        self
    }
}

/// O que o alternador devolve.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoAlternador {
    /// A vista ativa mudou de `de` para `para` (um passo de desfazer).
    Mudou {
        /// Índice anterior.
        de: usize,
        /// Índice novo.
        para: usize,
    },
}

/// O alternador: um grupo segmentado de uma única parada de Tab; ←/→ (↑/↓), Home e End movem e
/// já selecionam (trocar de vista é barato porque o app preserva os buffers). `rotulo_do_grupo`
/// é o nome acessível ("Representação"). `atual` é atualizado no próprio quadro.
pub fn alternador_de_representacao(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    atual: &mut usize,
    opcoes: &[Representacao<'_>],
    rotulo_do_grupo: &str,
) -> RespostaMidia<EventoAlternador> {
    let e = EstiloDs::do_contexto(ui.ctx());
    if opcoes.is_empty() {
        let (_, r) = ui.allocate_exact_size(vec2(0.0, e.medidas.altura_controle), Sense::hover());
        return RespostaMidia::nova(r, None);
    }
    *atual = (*atual).min(opcoes.len() - 1);
    let anterior = *atual;
    let larguras: Vec<f32> = opcoes
        .iter()
        .map(|o| {
            let g = ui.painter().layout_no_wrap(
                o.rotulo.to_owned(),
                e.fonte_corpo(),
                e.cor("button-fg"),
            );
            g.size().x + 2.0 * e.medidas.respiro_controle
        })
        .collect();
    let total: f32 = larguras.iter().sum();
    let (_, rect) = ui.allocate_space(vec2(total, e.medidas.altura_controle));
    let id = ui.id().with(id_salt);
    let mut resp = ui.interact(rect, id, Sense::click());
    let segmentos = segmentos(rect, &larguras);

    // Ponteiro.
    if resp.clicked()
        && let Some(p) = resp.interact_pointer_pos()
        && let Some(i) = segmentos.iter().position(|s| s.contains(p))
        && opcoes[i].habilitada
    {
        *atual = i;
        resp.request_focus();
    }
    // Teclado.
    if resp.has_focus() {
        let passo = ui.input_mut(|i| {
            let mut p = 0_i32;
            if i.consume_key(egui::Modifiers::NONE, Key::ArrowRight)
                || i.consume_key(egui::Modifiers::NONE, Key::ArrowDown)
            {
                p = 1;
            }
            if i.consume_key(egui::Modifiers::NONE, Key::ArrowLeft)
                || i.consume_key(egui::Modifiers::NONE, Key::ArrowUp)
            {
                p = -1;
            }
            if i.consume_key(egui::Modifiers::NONE, Key::Home) {
                p = i32::MIN;
            }
            if i.consume_key(egui::Modifiers::NONE, Key::End) {
                p = i32::MAX;
            }
            p
        });
        if passo != 0 {
            *atual = mover(opcoes, *atual, passo);
        }
    }
    let n = opcoes.len();
    let info = format!("{rotulo_do_grupo}: {}", opcoes[*atual].rotulo);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::RadioGroup, true, &info));

    if ui.is_rect_visible(rect) {
        pintar(ui, &e, &resp, rect, &segmentos, opcoes, *atual);
    }
    // Dica do segmento sob o ponteiro.
    if let Some(p) = resp.hover_pos()
        && let Some(i) = segmentos.iter().position(|s| s.contains(p))
    {
        let o = &opcoes[i];
        let texto = if o.habilitada { o.dica } else { o.motivo };
        if let Some(t) = texto {
            resp = resp.on_hover_text(t);
        }
    }
    let evento = (*atual != anterior && *atual < n).then_some(EventoAlternador::Mudou {
        de: anterior,
        para: *atual,
    });
    if evento.is_some() {
        resp.mark_changed();
    }
    RespostaMidia::nova(resp, evento)
}

fn segmentos(rect: Rect, larguras: &[f32]) -> Vec<Rect> {
    let mut x = rect.left();
    larguras
        .iter()
        .map(|w| {
            let r = Rect::from_min_max(pos2(x, rect.top()), pos2(x + w, rect.bottom()));
            x += w;
            r
        })
        .collect()
}

/// O próximo índice habilitado na direção do passo (extremos: `i32::MIN`/`MAX`).
fn mover(opcoes: &[Representacao<'_>], atual: usize, passo: i32) -> usize {
    let n = opcoes.len() as i32;
    let (mut i, d) = match passo {
        i32::MIN => (-1, 1),
        i32::MAX => (n, -1),
        p => (atual as i32, p.signum()),
    };
    loop {
        i += d;
        if i < 0 || i >= n {
            return atual;
        }
        if opcoes[i as usize].habilitada {
            return i as usize;
        }
    }
}

fn pintar(
    ui: &Ui,
    e: &EstiloDs,
    resp: &egui::Response,
    rect: Rect,
    segs: &[Rect],
    opcoes: &[Representacao<'_>],
    atual: usize,
) {
    let p = ui.painter();
    let raio = e.raio(2);
    p.rect_filled(rect, raio, e.cor("segmented-bg"));
    for (i, (s, o)) in segs.iter().zip(opcoes).enumerate() {
        let sel = i == atual;
        let cor = if !o.habilitada {
            e.cor("button-disabled-fg")
        } else {
            e.cor("button-fg")
        };
        if sel {
            let miolo = s.shrink(e.medidas.borda);
            p.rect_filled(miolo, raio, e.cor("segmented-selected-bg"));
            p.rect_stroke(
                miolo,
                raio,
                Stroke::new(e.medidas.borda, e.cor("button-selected-border")),
                egui::StrokeKind::Inside,
            );
        } else if o.habilitada && resp.hover_pos().is_some_and(|h| s.contains(h)) {
            p.rect_filled(s.shrink(e.medidas.borda), raio, e.cor("button-quiet-hover"));
        }
        p.text(
            s.center(),
            egui::Align2::CENTER_CENTER,
            o.rotulo,
            e.fonte_corpo(),
            cor,
        );
    }
    p.rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("field-border")),
        egui::StrokeKind::Inside,
    );
    if resp.has_focus() {
        // O foco fica no segmento ativo, não no grupo todo.
        super::comum::foco_em(ui, e, segs[atual], raio);
    }
}

/// Um buffer por vista: o app troca de vista sem perder o que foi digitado nas outras.
///
/// ```ignore
/// let mut b = BuffersPorVista::novo(vec![formula, grafico, tabela]);
/// let mut i = b.atual();
/// if let Some(EventoAlternador::Mudou { para, .. }) = alternador_de_representacao(ui, "v", &mut i, &op, "Vista").evento {
///     b.selecionar(para);
/// }
/// ui.text_edit_multiline(b.buffer_mut());
/// ```
#[derive(Debug, Clone, Default)]
pub struct BuffersPorVista<T> {
    atual: usize,
    buffers: Vec<T>,
}

impl<T> BuffersPorVista<T> {
    /// Um buffer por vista, na ordem do alternador; a primeira vista começa ativa.
    #[must_use]
    pub fn novo(buffers: Vec<T>) -> Self {
        Self { atual: 0, buffers }
    }

    /// Índice da vista ativa.
    #[must_use]
    pub fn atual(&self) -> usize {
        self.atual
    }

    /// Ativa a vista `i`; `false` se não existe (nada muda).
    pub fn selecionar(&mut self, i: usize) -> bool {
        if i < self.buffers.len() {
            self.atual = i;
            true
        } else {
            false
        }
    }

    /// O buffer da vista ativa.
    #[must_use]
    pub fn buffer(&self) -> Option<&T> {
        self.buffers.get(self.atual)
    }

    /// O buffer da vista ativa, mutável.
    pub fn buffer_mut(&mut self) -> Option<&mut T> {
        self.buffers.get_mut(self.atual)
    }

    /// O buffer de uma vista qualquer (a prévia de uma vista inativa, por exemplo).
    #[must_use]
    pub fn de(&self, i: usize) -> Option<&T> {
        self.buffers.get(i)
    }

    /// Quantas vistas há.
    #[must_use]
    pub fn len(&self) -> usize {
        self.buffers.len()
    }

    /// Não há vistas?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.buffers.is_empty()
    }
}
