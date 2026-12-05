//! O corpo virtualizado e navegável que as listas, grades e tabelas compartilham: só as linhas
//! visíveis são desenhadas (`ScrollArea::show_rows`, altura fixa), um único ponto de Tab,
//! cursor do teclado, seleção em lote e disclosure de árvore.

use super::estado::{ModoDeSelecao, NoDaLinha, Selecao, TextosDeDados};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align2, EventFilter, Id, Key, Pos2, Rect, Response, ScrollArea, Sense, Shape, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

/// Como cada item é pintado.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Aspecto {
    /// Linha de lista ou tabela (`table-row-*`).
    Linha,
    /// Cartão de grade (`tile-*`).
    Cartao,
}

/// Parâmetros do corpo.
pub(crate) struct Corpo<'a> {
    pub id: Id,
    pub n: usize,
    /// Itens por linha visual (1 em lista e tabela).
    pub colunas: usize,
    pub largura_item: f32,
    /// Vão horizontal entre itens da mesma linha visual.
    pub vao: f32,
    pub altura_item: f32,
    pub altura_vista: f32,
    pub modo: ModoDeSelecao,
    pub aspecto: Aspecto,
    pub carregando: bool,
    /// Largura reservada à caixa de seleção (0 sem caixa).
    pub caixa: f32,
    /// Recuo por nível de árvore.
    pub recuo: f32,
    pub textos: &'a TextosDeDados,
    pub rotulo: &'a str,
    pub rotulo_de_item: &'a dyn Fn(usize) -> String,
    pub arvore: Option<&'a dyn Fn(usize) -> NoDaLinha>,
}

/// O estado visual de um item na hora de pintar o conteúdo.
#[derive(Debug, Clone, Copy)]
pub struct EstadoDoItem {
    /// Está selecionado.
    pub selecionado: bool,
    /// O cursor do teclado está nele (com o foco no corpo).
    pub ativo: bool,
    /// O ponteiro está sobre ele.
    pub pairando: bool,
}

/// O que o corpo devolve.
pub(crate) struct SaidaCorpo {
    pub mudou: bool,
    pub ativada: Option<usize>,
    pub alternou: Option<(usize, bool)>,
    pub retangulo: Rect,
    pub resposta: Response,
}

/// Lado da caixa de seleção para uma linha de altura `h`.
pub(crate) fn lado_da_caixa(e: &EstiloDs, h: f32) -> f32 {
    (h * 0.55).min(e.medidas.altura_controle)
}

/// Desenha a caixa de seleção (marcada, vazia ou indeterminada).
pub(crate) fn desenhar_caixa(e: &EstiloDs, ui: &Ui, r: Rect, marcada: bool, parcial: bool) {
    let p = ui.painter();
    let raio = e.raio(1);
    if marcada || parcial {
        p.rect_filled(r, raio, e.cor("color-action-primary-bg"));
        let t = Stroke::new(e.medidas.largura_foco, e.cor("color-action-primary-fg"));
        let c = r.center();
        let u = r.width() * 0.22;
        if parcial && !marcada {
            p.line_segment([pos2(c.x - u, c.y), pos2(c.x + u, c.y)], t);
        } else {
            p.line_segment([pos2(c.x - u * 1.2, c.y), pos2(c.x - u * 0.3, c.y + u)], t);
            p.line_segment(
                [pos2(c.x - u * 0.3, c.y + u), pos2(c.x + u * 1.3, c.y - u)],
                t,
            );
        }
    } else {
        p.rect_filled(r, raio, e.cor("color-control-bg"));
    }
    p.rect_stroke(r, raio, e.borda(), StrokeKind::Inside);
}

/// Triângulo de disclosure: aberto aponta para baixo, fechado para a direita.
pub(crate) fn desenhar_disclosure(
    ui: &Ui,
    centro: Pos2,
    lado: f32,
    aberto: bool,
    cor: egui::Color32,
) {
    let m = lado / 2.0;
    let pontos = if aberto {
        vec![
            pos2(centro.x - m, centro.y - m / 2.0),
            pos2(centro.x + m, centro.y - m / 2.0),
            pos2(centro.x, centro.y + m / 2.0 + m / 2.0),
        ]
    } else {
        vec![
            pos2(centro.x - m / 2.0, centro.y - m),
            pos2(centro.x - m / 2.0, centro.y + m),
            pos2(centro.x + m, centro.y),
        ]
    };
    ui.painter()
        .add(Shape::convex_polygon(pontos, cor, Stroke::NONE));
}

/// Retângulo do disclosure de um nó na linha `rect`.
pub(crate) fn rect_do_disclosure(c: &Corpo<'_>, rect: Rect, no: NoDaLinha) -> Rect {
    let x = rect.left() + c.caixa + c.recuo * no.nivel as f32;
    Rect::from_min_size(
        pos2(x, rect.top()),
        vec2(c.recuo.max(c.altura_item * 0.6), rect.height()),
    )
}

/// O corpo. `pintar` desenha o conteúdo de um item dentro do retângulo dado.
pub(crate) fn corpo(
    ui: &mut Ui,
    c: &Corpo<'_>,
    sel: &mut Selecao,
    pintar: &mut dyn FnMut(&mut Ui, usize, Rect, EstadoDoItem),
) -> SaidaCorpo {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id_corpo = c.id.with("corpo");
    let largura_linha = c.largura_item * c.colunas as f32 + c.vao * (c.colunas as f32 - 1.0);
    let mut saida = SaidaCorpo {
        mudou: false,
        ativada: None,
        alternou: None,
        retangulo: Rect::NOTHING,
        resposta: ui.allocate_response(vec2(0.0, 0.0), Sense::hover()),
    };
    if c.n == 0 || c.carregando {
        let (rect, resp) =
            ui.allocate_exact_size(vec2(largura_linha, c.altura_vista), Sense::hover());
        estado_sem_itens(ui, &e, c, rect, &resp);
        saida.retangulo = rect;
        saida.resposta = resp;
        return saida;
    }
    sel.ajustar(c.n);
    let tem_foco = ui.memory(|m| m.has_focus(id_corpo));
    let y_antes: f32 = ui.data(|d| d.get_temp(c.id.with("y"))).unwrap_or(0.0);
    let mut novo_y = None;
    if tem_foco {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                id_corpo,
                EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    tab: false,
                    // Com marcas em lote o Esc é nosso (limpa); sem marcas, sai do corpo.
                    escape: c.modo == ModoDeSelecao::Multipla && !sel.marcadas.is_empty(),
                },
            );
        });
        if sel.ativa.is_none() {
            sel.ativa = Some(0);
        }
        let antes = sel.ativa;
        teclado(ui, c, sel, &mut saida);
        if sel.ativa != antes {
            novo_y = rolar_para(c, sel.ativa, y_antes);
        }
    }
    let inner = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.style_mut().interaction.selectable_labels = false;
        let linhas = c.n.div_ceil(c.colunas);
        let mut area = ScrollArea::vertical()
            .id_salt(c.id)
            .max_height(c.altura_vista)
            .min_scrolled_height(c.altura_vista)
            .auto_shrink([false, false]);
        if let Some(y) = novo_y {
            area = area.vertical_scroll_offset(y);
        }
        area.show_rows(ui, c.altura_item, linhas, |ui, faixa| {
            for r in faixa {
                let (linha, _) =
                    ui.allocate_exact_size(vec2(largura_linha, c.altura_item), Sense::hover());
                for k in 0..c.colunas {
                    let i = r * c.colunas + k;
                    if i >= c.n {
                        break;
                    }
                    let x = linha.left() + k as f32 * (c.largura_item + c.vao);
                    let rect = Rect::from_min_size(
                        pos2(x, linha.top()),
                        vec2(c.largura_item, c.altura_item),
                    );
                    item(ui, &e, c, i, rect, sel, &mut saida, pintar, tem_foco);
                }
            }
        })
    });
    let out = inner.inner;
    ui.data_mut(|d| d.insert_temp(c.id.with("y"), out.state.offset.y));
    let rect = out.inner_rect;
    let resp = ui.interact(rect, id_corpo, Sense::focusable_noninteractive());
    let rotulo = format!(
        "{}: {} itens, {}",
        c.rotulo,
        c.n,
        c.textos.selecionadas(sel.quantidade())
    );
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, rotulo.clone()));
    ui.painter().rect_stroke(
        rect,
        e.raio(2),
        Stroke::new(e.medidas.borda, e.cor("table-grid")),
        StrokeKind::Inside,
    );
    saida.retangulo = rect;
    saida.resposta = resp;
    saida
}

fn estado_sem_itens(ui: &Ui, e: &EstiloDs, c: &Corpo<'_>, rect: Rect, resp: &Response) {
    let p = ui.painter();
    p.rect_filled(rect, e.raio(2), e.cor("color-surface-1"));
    let texto = if c.carregando {
        &c.textos.carregando
    } else {
        &c.textos.vazio
    };
    if c.carregando {
        let barras = ((rect.height() / c.altura_item) as usize).max(1);
        for k in 0..barras {
            let topo = rect.top() + k as f32 * c.altura_item + c.altura_item * 0.25;
            let fracao = 0.45 + 0.5 * (((k * 37) % 50) as f32 / 50.0);
            let r = Rect::from_min_size(
                pos2(rect.left() + c.altura_item * 0.4, topo),
                vec2(
                    (rect.width() - c.altura_item * 0.8) * fracao,
                    c.altura_item * 0.5,
                ),
            );
            p.rect_filled(r, e.raio(1), e.cor("skeleton-bg"));
        }
    } else {
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            texto,
            e.fonte_corpo(),
            e.cor("color-text-secondary"),
        );
    }
    p.rect_stroke(
        rect,
        e.raio(2),
        Stroke::new(e.medidas.borda, e.cor("table-grid")),
        StrokeKind::Inside,
    );
    let rotulo = format!("{}: {texto}", c.rotulo);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, rotulo.clone()));
}

/// Um item: interação, fundo, caixa, disclosure, conteúdo e anel do cursor.
#[allow(clippy::too_many_arguments)]
fn item(
    ui: &mut Ui,
    e: &EstiloDs,
    c: &Corpo<'_>,
    i: usize,
    rect: Rect,
    sel: &mut Selecao,
    saida: &mut SaidaCorpo,
    pintar: &mut dyn FnMut(&mut Ui, usize, Rect, EstadoDoItem),
    tem_foco: bool,
) {
    let no = c.arvore.map(|f| f(i));
    let detalhe = no.is_some_and(|n| n.detalhe);
    let resp = ui.interact(rect, c.id.with(("item", i)), Sense::CLICK);
    let selecionado = sel.contem(i) && !detalhe;
    let ativo = tem_foco && sel.ativa == Some(i);
    let rotulo = (c.rotulo_de_item)(i);
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Other, true, selecionado, rotulo.clone()));
    if resp.clicked() && !detalhe {
        clique(ui, c, i, rect, no, sel, saida, resp.interact_pointer_pos());
    }
    if resp.double_clicked() && !detalhe {
        saida.ativada = Some(i);
    }
    let (base, marcado) = match c.aspecto {
        Aspecto::Linha => (None, "table-row-selected"),
        Aspecto::Cartao => (Some("tile-bg"), "tile-selected"),
    };
    let p = ui.painter();
    let raio = e.raio(if c.aspecto == Aspecto::Cartao { 3 } else { 0 });
    if let Some(b) = base {
        p.rect_filled(rect, raio, e.cor(b));
    }
    if selecionado {
        p.rect_filled(rect, raio, e.cor(marcado));
        let barra =
            Rect::from_min_size(rect.min, vec2(e.medidas.largura_foco * 1.5, rect.height()));
        p.rect_filled(barra, raio, e.cor("color-action-primary-bg"));
    } else if resp.hovered() && !detalhe {
        p.rect_filled(rect, raio, e.cor("table-row-hover"));
    }
    if c.aspecto == Aspecto::Cartao {
        let cor = if selecionado {
            "color-action-primary-bg"
        } else {
            "color-border-visual"
        };
        p.rect_stroke(
            rect,
            raio,
            Stroke::new(e.medidas.borda, e.cor(cor)),
            StrokeKind::Inside,
        );
    } else {
        let y = rect.bottom() - e.medidas.borda / 2.0;
        p.line_segment(
            [pos2(rect.left(), y), pos2(rect.right(), y)],
            Stroke::new(e.medidas.borda, e.cor("table-grid")),
        );
    }
    if c.caixa > 0.0 && !detalhe {
        let lado = lado_da_caixa(e, rect.height());
        let r = Rect::from_center_size(
            pos2(rect.left() + c.caixa / 2.0, rect.center().y),
            vec2(lado, lado),
        );
        desenhar_caixa(e, ui, r, selecionado, false);
    }
    if let Some(n) = no.filter(|n| n.tem_filhos) {
        let d = rect_do_disclosure(c, rect, n);
        desenhar_disclosure(
            ui,
            d.center(),
            e.medidas.icone_p * 0.6,
            n.aberto,
            e.cor("color-text-secondary"),
        );
    }
    pintar(
        ui,
        i,
        rect,
        EstadoDoItem {
            selecionado,
            ativo,
            pairando: resp.hovered(),
        },
    );
    if ativo {
        ui.painter()
            .rect_stroke(rect, raio, e.anel_de_foco(), StrokeKind::Inside);
    }
}

#[allow(clippy::too_many_arguments)]
fn clique(
    ui: &Ui,
    c: &Corpo<'_>,
    i: usize,
    rect: Rect,
    no: Option<NoDaLinha>,
    sel: &mut Selecao,
    saida: &mut SaidaCorpo,
    ponteiro: Option<Pos2>,
) {
    ui.memory_mut(|m| m.request_focus(c.id.with("corpo")));
    if let (Some(n), Some(p)) = (no, ponteiro)
        && n.tem_filhos
        && rect_do_disclosure(c, rect, n).contains(p)
    {
        sel.ativa = Some(i);
        saida.alternou = Some((i, !n.aberto));
        return;
    }
    let m = ui.input(|s| s.modifiers);
    let na_caixa = c.caixa > 0.0 && ponteiro.is_some_and(|p| p.x < rect.left() + c.caixa);
    let antes = (sel.marcadas.clone(), sel.ativa);
    sel.ativa = Some(i);
    match c.modo {
        ModoDeSelecao::Nenhuma => {}
        ModoDeSelecao::Unica => sel.so(i),
        ModoDeSelecao::Multipla => {
            if m.shift {
                sel.faixa_ate(i);
            } else if m.command || m.ctrl || na_caixa {
                sel.alternar(i);
            } else {
                sel.so(i);
            }
        }
    }
    saida.mudou |= (sel.marcadas.clone(), sel.ativa) != antes;
}

/// Teclado do corpo com o foco: setas, Home/End, PgUp/PgDn, Espaço, Enter, Ctrl+A, Esc, e
/// ←/→ de árvore.
fn teclado(ui: &mut Ui, c: &Corpo<'_>, sel: &mut Selecao, saida: &mut SaidaCorpo) {
    let m = ui.input(|s| s.modifiers);
    let tecla = |k: Key| ui.input_mut(|s| s.consume_key(m, k));
    let n = c.n;
    let atual = sel.ativa.unwrap_or(0).min(n - 1);
    let cols = c.colunas;
    let pagina = (((c.altura_vista / c.altura_item) as usize).saturating_sub(1)).max(1) * cols;
    let mut destino = None;
    if tecla(Key::ArrowDown) {
        destino = Some((atual + cols).min(n - 1));
    } else if tecla(Key::ArrowUp) {
        destino = Some(atual.saturating_sub(cols));
    } else if tecla(Key::PageDown) {
        destino = Some((atual + pagina).min(n - 1));
    } else if tecla(Key::PageUp) {
        destino = Some(atual.saturating_sub(pagina));
    } else if tecla(Key::Home) {
        destino = Some(0);
    } else if tecla(Key::End) {
        destino = Some(n - 1);
    } else if let Some(arvore) = c.arvore {
        let no = arvore(atual);
        if tecla(Key::ArrowRight) {
            if no.tem_filhos && !no.aberto {
                saida.alternou = Some((atual, true));
            } else if atual + 1 < n {
                destino = Some(atual + 1);
            }
        } else if tecla(Key::ArrowLeft) {
            if no.tem_filhos && no.aberto {
                saida.alternou = Some((atual, false));
            } else if let Some(pai) = (0..atual).rev().find(|&j| arvore(j).nivel < no.nivel) {
                destino = Some(pai);
            }
        }
    } else if cols > 1 {
        if tecla(Key::ArrowRight) {
            destino = Some((atual + 1).min(n - 1));
        } else if tecla(Key::ArrowLeft) {
            destino = Some(atual.saturating_sub(1));
        }
    }
    if let Some(d) = destino {
        mover(c, sel, atual, d, m.shift, saida);
    }
    if tecla(Key::Space) {
        match c.modo {
            ModoDeSelecao::Multipla => sel.alternar(atual),
            ModoDeSelecao::Unica => sel.so(atual),
            ModoDeSelecao::Nenhuma => {}
        }
        saida.mudou = c.modo != ModoDeSelecao::Nenhuma;
    }
    if tecla(Key::Enter) {
        saida.ativada = Some(atual);
    }
    if c.modo == ModoDeSelecao::Multipla && (m.command || m.ctrl) && tecla(Key::A) {
        sel.selecionar_tudo(n);
        saida.mudou = true;
    }
    if tecla(Key::Escape) && !sel.marcadas.is_empty() && c.modo == ModoDeSelecao::Multipla {
        sel.limpar();
        saida.mudou = true;
    }
}

fn mover(
    c: &Corpo<'_>,
    sel: &mut Selecao,
    de: usize,
    para: usize,
    shift: bool,
    saida: &mut SaidaCorpo,
) {
    match c.modo {
        ModoDeSelecao::Nenhuma => sel.ativa = Some(para),
        ModoDeSelecao::Unica => {
            sel.so(para);
            saida.mudou = true;
        }
        ModoDeSelecao::Multipla if shift => {
            if sel.ancora.is_none() {
                sel.ancora = Some(de);
            }
            sel.faixa_ate(para);
            saida.mudou = true;
        }
        ModoDeSelecao::Multipla => {
            sel.ativa = Some(para);
            sel.ancora = Some(para);
        }
    }
}

/// O deslocamento que mostra a linha do cursor, se ela estiver fora da vista.
fn rolar_para(c: &Corpo<'_>, ativa: Option<usize>, y: f32) -> Option<f32> {
    let i = ativa?;
    let topo = (i / c.colunas) as f32 * c.altura_item;
    let base = topo + c.altura_item;
    if topo < y {
        Some(topo)
    } else if base > y + c.altura_vista {
        Some(base - c.altura_vista)
    } else {
        None
    }
}
