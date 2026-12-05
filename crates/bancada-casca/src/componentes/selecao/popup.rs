//! O que `select`, `combobox`, `multi-select` e `autocomplete` têm em comum: o estado do popup,
//! as teclas de navegação, a lista em popup e a moldura do campo.

use crate::componentes::estilo::EstiloDs;
use crate::vista::glifos::{self, Direcao};
use egui::{
    Align2, Area, Color32, Context, FontId, Frame, Id, Key, Margin, Modifiers, Order, Rect,
    Response, ScrollArea, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2,
};

/// Estado de um campo com popup, guardado na memória temporária do egui pelo id do campo.
#[derive(Debug, Clone, Default)]
pub(crate) struct EstadoPopup {
    pub aberto: bool,
    /// Linha ativa (a que o Enter aceita), em índice da lista mostrada.
    pub ativo: Option<usize>,
    /// Rolar até a linha ativa no próximo desenho.
    pub rolar: bool,
    /// O campo tinha o foco no quadro anterior.
    pub tinha_foco: bool,
    /// Onde o popup foi desenhado no quadro anterior.
    pub rect: Option<Rect>,
    /// Busca por digitação.
    pub busca: super::busca::BuscaDigitada,
    /// Listbox: onde a seleção por intervalo começou.
    pub ancora: Option<usize>,
}

impl EstadoPopup {
    pub fn ler(ctx: &Context, id: Id) -> Self {
        ctx.data(|d| d.get_temp::<Self>(id)).unwrap_or_default()
    }

    pub fn gravar(self, ctx: &Context, id: Id) {
        ctx.data_mut(|d| d.insert_temp(id, self));
    }

    pub fn abrir(&mut self, ativo: Option<usize>) {
        self.aberto = true;
        self.ativo = ativo;
        self.rolar = true;
    }

    pub fn fechar(&mut self) {
        self.aberto = false;
        self.ativo = None;
    }
}

/// As teclas de navegação de um campo com popup, já consumidas neste quadro.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Teclas {
    pub cima: bool,
    pub baixo: bool,
    pub inicio: bool,
    pub fim: bool,
    pub pagina_cima: bool,
    pub pagina_baixo: bool,
    pub enter: bool,
    pub espaco: bool,
    pub escape: bool,
    pub apagar: bool,
}

impl Teclas {
    /// Consome as teclas do campo focado. `texto`: o campo é de texto (Home/End, Espaço e
    /// Backspace ficam para a edição); `aberto`: o Esc só é consumido com o popup aberto.
    pub fn consumir(ui: &Ui, texto: bool, aberto: bool) -> Self {
        ui.input_mut(|i| {
            let n = Modifiers::NONE;
            Self {
                cima: i.consume_key(n, Key::ArrowUp),
                baixo: i.consume_key(n, Key::ArrowDown),
                inicio: !texto && i.consume_key(n, Key::Home),
                fim: !texto && i.consume_key(n, Key::End),
                pagina_cima: i.consume_key(n, Key::PageUp),
                pagina_baixo: i.consume_key(n, Key::PageDown),
                enter: i.consume_key(n, Key::Enter),
                espaco: !texto && i.consume_key(n, Key::Space),
                escape: aberto && i.consume_key(n, Key::Escape),
                apagar: !texto && i.consume_key(n, Key::Backspace),
            }
        })
    }

    /// Alguma tecla de navegação foi apertada?
    pub fn navegou(&self) -> bool {
        self.cima || self.baixo || self.inicio || self.fim || self.pagina_cima || self.pagina_baixo
    }
}

/// Move a linha ativa conforme as teclas (entre as habilitadas). Devolve se mudou.
pub(crate) fn navegar(
    st: &mut EstadoPopup,
    t: &Teclas,
    habilitadas: &[bool],
    pagina: usize,
) -> bool {
    use super::{extremo_habilitado, vizinho_habilitado};
    let antes = st.ativo;
    let n = habilitadas.len();
    if t.inicio {
        st.ativo = extremo_habilitado(habilitadas, true);
    }
    if t.fim {
        st.ativo = extremo_habilitado(habilitadas, false);
    }
    if t.baixo {
        st.ativo = vizinho_habilitado(habilitadas, st.ativo, 1);
    }
    if t.cima {
        st.ativo = vizinho_habilitado(habilitadas, st.ativo, -1);
    }
    if t.pagina_baixo && n > 0 {
        let de = st.ativo.unwrap_or(0);
        let alvo = (de + pagina).min(n - 1);
        st.ativo = (de..=alvo).rev().find(|&i| habilitadas[i]).or(st.ativo);
    }
    if t.pagina_cima && n > 0 {
        let de = st.ativo.unwrap_or(0).min(n - 1);
        let alvo = de.saturating_sub(pagina);
        st.ativo = (alvo..=de).find(|&i| habilitadas[i]).or(st.ativo);
    }
    st.rolar = true;
    st.ativo != antes
}

/// Uma linha do popup.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ItemPopup<'a> {
    pub rotulo: &'a str,
    pub icone: Option<&'a str>,
    /// A linha é a escolha atual (marca à direita, ou caixa marcada se `caixa`).
    pub marcada: bool,
    /// Desenha caixa de seleção (multi-select).
    pub caixa: bool,
    /// Desabilitada, com o motivo (dica).
    pub motivo: Option<&'a str>,
    /// Marca ("removida") em `color-warning`.
    pub etiqueta: Option<&'a str>,
}

/// Desenha o popup de linhas sob (ou sobre) `campo`. Devolve a linha clicada e onde ficou.
#[allow(clippy::too_many_arguments)]
pub(crate) fn popup_de_linhas(
    ctx: &Context,
    id: Id,
    campo: Rect,
    itens: &[ItemPopup<'_>],
    ativo: Option<usize>,
    rolar: bool,
    vazio: Option<&str>,
    max_linhas: usize,
    e: &EstiloDs,
) -> (Option<usize>, Rect) {
    let linha_h = e.medidas.altura_linha.max(e.medidas.altura_controle * 0.85);
    let linhas = itens.len().max(1).min(max_linhas.max(1));
    let altura = linha_h * linhas as f32 + 2.0 * e.medidas.vao + 2.0 * e.medidas.borda;
    let tela = ctx.content_rect();
    let cabe_abaixo = campo.bottom() + e.medidas.vao + altura <= tela.bottom();
    let acima = !cabe_abaixo && campo.top() - altura > tela.top();
    let (pos, pivo) = if acima {
        (
            pos2(campo.left(), campo.top() - e.medidas.vao),
            Align2::LEFT_BOTTOM,
        )
    } else {
        (
            pos2(campo.left(), campo.bottom() + e.medidas.vao),
            Align2::LEFT_TOP,
        )
    };
    let mut clicada = None;
    let moldura = Frame::new()
        .fill(e.cor("menu-bg"))
        .stroke(Stroke::new(
            e.medidas.borda,
            e.cor("color-border-functional"),
        ))
        .corner_radius(e.raio(3))
        .inner_margin(Margin::same(e.medidas.vao.round().clamp(0.0, 127.0) as i8))
        .shadow(e.sombra_popup());
    let resp = Area::new(id.with("popup"))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .pivot(pivo)
        .constrain(true)
        .show(ctx, |ui| {
            moldura.show(ui, |ui| {
                ui.set_min_width(campo.width() - 2.0 * e.medidas.vao);
                ui.set_max_width((campo.width() - 2.0 * e.medidas.vao).max(1.0));
                ScrollArea::vertical()
                    .max_height(linha_h * max_linhas as f32)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        if itens.is_empty() {
                            texto_de_aviso(ui, e, vazio.unwrap_or(""), linha_h);
                        }
                        for (i, item) in itens.iter().enumerate() {
                            if linha_do_popup(ui, e, item, linha_h, ativo == Some(i), rolar)
                                .clicked()
                            {
                                clicada = Some(i);
                            }
                        }
                    });
            });
        })
        .response;
    (clicada, resp.rect)
}

fn texto_de_aviso(ui: &mut Ui, e: &EstiloDs, texto: &str, altura: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), altura), Sense::hover());
    ui.painter().text(
        rect.left_center() + vec2(e.medidas.respiro_controle, 0.0),
        Align2::LEFT_CENTER,
        texto,
        e.fonte_corpo(),
        e.cor("field-placeholder"),
    );
}

/// Uma linha de lista (do popup ou da listbox); devolve a resposta dela.
pub(crate) fn linha_do_popup(
    ui: &mut Ui,
    e: &EstiloDs,
    item: &ItemPopup<'_>,
    altura: f32,
    ativa: bool,
    rolar: bool,
) -> Response {
    let habilitada = item.motivo.is_none();
    let sentido = if habilitada {
        Sense::CLICK
    } else {
        Sense::HOVER
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), altura), sentido);
    if ativa && rolar {
        resp.scroll_to_me(None);
    }
    let resp = match item.motivo {
        Some(m) => resp.on_hover_text(m),
        None => resp,
    };
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            if item.caixa {
                egui::WidgetType::Checkbox
            } else {
                egui::WidgetType::SelectableLabel
            },
            habilitada,
            item.marcada,
            item.rotulo,
        )
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fundo = if item.marcada && !item.caixa {
            Some(e.cor("option-selected"))
        } else if resp.hovered() && habilitada {
            Some(e.cor("option-hover"))
        } else {
            None
        };
        if let Some(f) = fundo {
            p.rect_filled(rect, e.raio(2), f);
        }
        if ativa {
            p.rect_stroke(
                rect.shrink(e.medidas.borda),
                e.raio(2),
                Stroke::new(
                    e.medidas.largura_foco.max(1.0),
                    e.cor("option-active-outline"),
                ),
                StrokeKind::Inside,
            );
        }
        let cor = if habilitada {
            e.cor("field-fg")
        } else {
            e.cor("button-disabled-fg")
        };
        let mut x = rect.left() + e.medidas.respiro_controle;
        if item.caixa {
            let lado = e.medidas.icone_p;
            caixa_de_marcacao(
                p,
                e,
                Rect::from_center_size(pos2(x + lado / 2.0, rect.center().y), vec2(lado, lado)),
                item.marcada,
                habilitada,
            );
            x += lado + e.medidas.vao;
        }
        if let Some(ic) = item.icone {
            let g = p.text(
                pos2(x, rect.center().y),
                Align2::LEFT_CENTER,
                ic,
                e.fonte_corpo(),
                cor,
            );
            x = g.right() + e.medidas.vao;
        }
        let mut direita = rect.right() - e.medidas.respiro_controle;
        if item.marcada && !item.caixa {
            let lado = e.medidas.icone_p;
            glifos::marca(
                p,
                Rect::from_center_size(
                    pos2(direita - lado / 2.0, rect.center().y),
                    vec2(lado, lado),
                ),
                e.cor("color-text-primary"),
            );
            direita -= lado + e.medidas.vao;
        }
        if let Some(t) = item.etiqueta {
            let g = p.text(
                pos2(direita, rect.center().y),
                Align2::RIGHT_CENTER,
                t,
                e.fonte_auxiliar(),
                e.cor("color-warning"),
            );
            direita = g.left() - e.medidas.vao;
        }
        pintar_truncado(
            p,
            item.rotulo,
            e.fonte_corpo(),
            cor,
            pos2(x, rect.center().y),
            (direita - x).max(1.0),
        );
    }
    resp
}

/// Pinta o texto à esquerda, com reticências se passar de `largura`.
pub(crate) fn pintar_truncado(
    p: &egui::Painter,
    texto: &str,
    fonte: FontId,
    cor: Color32,
    esquerda_centro: egui::Pos2,
    largura: f32,
) {
    let mut job = egui::text::LayoutJob::simple(texto.to_owned(), fonte, cor, largura);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let g = p.layout_job(job);
    let pos = pos2(esquerda_centro.x, esquerda_centro.y - g.size().y / 2.0);
    p.add(Shape::galley(pos, g, cor));
}

/// Caixa de seleção (check) do multi-select e da listbox múltipla.
pub(crate) fn caixa_de_marcacao(
    p: &egui::Painter,
    e: &EstiloDs,
    rect: Rect,
    marcada: bool,
    habilitada: bool,
) {
    let (fundo, borda) = if marcada && habilitada {
        (e.cor("check-on-bg"), e.cor("check-on-bg"))
    } else {
        (e.cor("check-bg"), e.cor("check-border"))
    };
    p.rect(
        rect,
        e.raio(1),
        fundo,
        Stroke::new(e.medidas.borda, borda),
        StrokeKind::Inside,
    );
    if marcada {
        let cor = if habilitada {
            e.cor("check-on-fg")
        } else {
            e.cor("button-disabled-fg")
        };
        glifos::marca(p, rect, cor);
    }
}

/// O estado visual de um campo.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct AspectoDoCampo {
    pub foco: bool,
    pub aberto: bool,
    pub desabilitado: bool,
    pub somente_leitura: bool,
    pub erro: bool,
}

/// Pinta a moldura de um campo e devolve a cor do texto.
pub(crate) fn pintar_campo(
    ui: &Ui,
    e: &EstiloDs,
    rect: Rect,
    a: AspectoDoCampo,
    hover: bool,
) -> Color32 {
    let fundo = if a.desabilitado || a.somente_leitura {
        e.cor("field-bg-readonly")
    } else if hover && !a.aberto {
        e.cor("color-control-hover")
    } else {
        e.cor("field-bg")
    };
    let borda = if a.erro {
        e.cor("field-border-error")
    } else if a.foco || a.aberto {
        e.cor("field-border-focus")
    } else {
        e.cor("field-border")
    };
    let largura = if a.erro || a.foco {
        e.medidas.borda * 1.5
    } else {
        e.medidas.borda
    };
    ui.painter().rect(
        rect,
        e.raio(2),
        fundo,
        Stroke::new(largura, borda),
        StrokeKind::Inside,
    );
    if a.desabilitado {
        e.cor("button-disabled-fg")
    } else {
        e.cor("field-fg")
    }
}

/// O chevron do campo (baixo, ou cima se aberto).
pub(crate) fn pintar_seta(ui: &Ui, e: &EstiloDs, rect: Rect, aberto: bool, cor: Color32) {
    let lado = e.medidas.icone_p;
    let r = Rect::from_center_size(
        pos2(
            rect.right() - e.medidas.respiro_controle - lado / 2.0,
            rect.center().y,
        ),
        vec2(lado, lado),
    );
    glifos::chevron(
        ui.painter(),
        r,
        if aberto {
            Direcao::Cima
        } else {
            Direcao::Baixo
        },
        cor,
    );
}

/// Rótulo do campo, acima dele (persistente: não some ao digitar).
pub(crate) fn rotulo_do_campo(
    ui: &mut Ui,
    e: &EstiloDs,
    rotulo: &str,
    obrigatorio_desabilitado: bool,
) {
    if rotulo.is_empty() {
        return;
    }
    let cor = if obrigatorio_desabilitado {
        e.cor("button-disabled-fg")
    } else {
        e.cor("field-label")
    };
    // Sem quebra: o rótulo do campo é curto e nunca deve virar uma letra por linha, mesmo
    // quando o campo cai num contêiner que sobrou estreito.
    ui.add(
        egui::Label::new(
            egui::RichText::new(rotulo)
                .font(e.fonte_auxiliar())
                .color(cor),
        )
        .wrap_mode(egui::TextWrapMode::Extend),
    );
}

/// Ajuda ou erro sob o campo. O erro leva ícone textual para não depender só da cor.
pub(crate) fn rodape_do_campo(ui: &mut Ui, e: &EstiloDs, ajuda: Option<&str>, erro: Option<&str>) {
    if let Some(m) = erro {
        ui.label(
            egui::RichText::new(format!("\u{26A0} {m}"))
                .font(e.fonte_auxiliar())
                .color(e.cor("field-border-error")),
        );
    } else if let Some(a) = ajuda {
        ui.label(
            egui::RichText::new(a)
                .font(e.fonte_auxiliar())
                .color(e.cor("field-help")),
        );
    }
}

/// O clique caiu fora do campo e do popup? (fecha o popup)
pub(crate) fn clique_fora(ctx: &Context, campo: Rect, popup: Option<Rect>) -> bool {
    ctx.input(|i| {
        i.pointer.any_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !campo.contains(p) && !popup.is_some_and(|r| r.contains(p)))
    })
}

/// O foco saiu do campo por outro meio que não o clique no popup? (fecha o popup)
pub(crate) fn perdeu_o_foco(ctx: &Context, st: &EstadoPopup, tem_foco: bool) -> bool {
    if !st.aberto || !st.tinha_foco || tem_foco {
        return false;
    }
    let no_popup = ctx.input(|i| {
        i.pointer
            .interact_pos()
            .is_some_and(|p| st.rect.is_some_and(|r| r.contains(p)))
    });
    !no_popup
}

/// O clique foi do mouse (e não a ativação por Enter/Espaço, que o egui também conta como clique)?
pub(crate) fn clique_do_mouse(resp: &Response) -> bool {
    resp.clicked() && resp.interact_pointer_pos().is_some()
}

/// Devolve o foco ao campo (depois de escolher no popup).
pub(crate) fn devolver_foco(resp: &Response) {
    resp.request_focus();
}

/// Pede ao egui que as setas (e o Esc) cheguem ao widget focado em vez de mover o foco entre
/// widgets. Vale para o quadro seguinte; chame todo quadro em que o widget tem foco.
pub(crate) fn travar_teclas(ctx: &Context, id: Id, horizontal: bool, vertical: bool, escape: bool) {
    if ctx.memory(|m| m.has_focus(id)) {
        ctx.memory_mut(|m| {
            m.set_focus_lock_filter(
                id,
                egui::EventFilter {
                    tab: false,
                    horizontal_arrows: horizontal,
                    vertical_arrows: vertical,
                    escape,
                },
            );
        });
    }
}
