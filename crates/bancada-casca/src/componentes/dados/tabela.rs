//! A tabela de dados: cabeçalhos acessíveis e ordenáveis, colunas redimensionáveis, filtro por
//! coluna, seleção em lote, linhas expansíveis e treegrid, sobre o corpo virtualizado.

use super::corpo::{Aspecto, Corpo, EstadoDoItem, corpo, desenhar_caixa, lado_da_caixa};
use super::estado::{DirecaoDeOrdem, ModoDeSelecao, NoDaLinha, Ordenacao, Selecao, TextosDeDados};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align, CursorIcon, EventFilter, Id, Key, Layout, Modifiers, Rect, Response, ScrollArea, Sense,
    Shape, Stroke, TextEdit, Ui, UiBuilder, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// Uma coluna da tabela.
#[derive(Debug, Clone, Copy)]
pub struct Coluna<'a> {
    /// Rótulo do cabeçalho (vem do app, i18n).
    pub rotulo: &'a str,
    /// O clique ou Enter no cabeçalho ordena.
    pub ordenavel: bool,
    /// Mostra o campo de filtro desta coluna (exige `EstadoDaTabela::filtros`).
    pub filtravel: bool,
}

impl<'a> Coluna<'a> {
    /// Coluna só de leitura, sem ordenação nem filtro.
    #[must_use]
    pub fn nova(rotulo: &'a str) -> Self {
        Self {
            rotulo,
            ordenavel: false,
            filtravel: false,
        }
    }

    /// Torna a coluna ordenável.
    #[must_use]
    pub fn ordenavel(mut self) -> Self {
        self.ordenavel = true;
        self
    }

    /// Torna a coluna filtrável.
    #[must_use]
    pub fn filtravel(mut self) -> Self {
        self.filtravel = true;
        self
    }
}

/// Configuração de [`tabela`].
pub struct ConfigTabela<'a> {
    /// As colunas.
    pub colunas: &'a [Coluna<'a>],
    /// Linhas (já filtradas e ordenadas pelo app).
    pub n_linhas: usize,
    /// Nome da tabela, para leitores de tela.
    pub rotulo: &'a str,
    /// Seleção: `Multipla` mostra a coluna de caixas.
    pub modo: ModoDeSelecao,
    /// Mostra o esqueleto de carregamento no lugar das linhas.
    pub carregando: bool,
    /// Altura do corpo, em linhas.
    pub linhas_visiveis: usize,
    /// Textos do componente.
    pub textos: &'a TextosDeDados,
    /// Treegrid e linhas expansíveis: o nó de cada linha visível.
    pub arvore: Option<&'a dyn Fn(usize) -> NoDaLinha>,
    /// Rótulo acessível de cada linha (padrão: "Linha N de M").
    pub rotulo_de_linha: Option<&'a dyn Fn(usize) -> String>,
}

impl<'a> ConfigTabela<'a> {
    /// Configuração mínima: seleção única, 10 linhas visíveis.
    #[must_use]
    pub fn nova(
        colunas: &'a [Coluna<'a>],
        n_linhas: usize,
        rotulo: &'a str,
        textos: &'a TextosDeDados,
    ) -> Self {
        Self {
            colunas,
            n_linhas,
            rotulo,
            modo: ModoDeSelecao::Unica,
            carregando: false,
            linhas_visiveis: 10,
            textos,
            arvore: None,
            rotulo_de_linha: None,
        }
    }
}

/// O estado da tabela, que é do app.
#[derive(Debug)]
pub struct EstadoDaTabela<'a> {
    /// Largura de cada coluna (ajustada ao número de colunas se faltar).
    pub larguras: &'a mut Vec<f32>,
    /// A ordenação aplicada.
    pub ordem: &'a mut Option<Ordenacao>,
    /// A seleção.
    pub selecao: &'a mut Selecao,
    /// Texto do filtro de cada coluna; `None` esconde a linha de filtros.
    pub filtros: Option<&'a mut Vec<String>>,
}

/// O que [`tabela`] devolve.
#[derive(Debug)]
pub struct RespostaDaTabela {
    /// Nova ordenação pedida (já gravada em `EstadoDaTabela::ordem`): o app reordena.
    pub ordenou: Option<Ordenacao>,
    /// A seleção mudou.
    pub selecao_mudou: bool,
    /// Coluna cujo filtro mudou.
    pub filtro_mudou: Option<usize>,
    /// Linha ativada (Enter ou duplo clique).
    pub ativada: Option<usize>,
    /// Linha cujo disclosure pede abrir (`true`) ou fechar (`false`): o app muda o seu estado.
    pub alternou: Option<(usize, bool)>,
    /// Alguma coluna mudou de largura.
    pub redimensionou: bool,
    /// A resposta do corpo (foco e acessibilidade).
    pub resposta: Response,
}

/// Desenha a tabela. `celula(ui, linha, coluna)` desenha uma célula; numa linha de detalhe
/// (`NoDaLinha::detalhe`) é chamada uma vez, com a coluna 0 e a largura da linha toda.
///
/// Teclado: Tab chega a cada cabeçalho ordenável (Enter/Espaço ordena; Shift+←/→ redimensiona)
/// e ao corpo (↑/↓, PgUp/PgDn, Home/End, Espaço, Ctrl+A, Enter, ←/→ de árvore, Esc).
pub fn tabela(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    cfg: &ConfigTabela<'_>,
    estado: EstadoDaTabela<'_>,
    mut celula: impl FnMut(&mut Ui, usize, usize),
) -> RespostaDaTabela {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let EstadoDaTabela {
        larguras,
        ordem,
        selecao,
        filtros: mut filtros_do_app,
    } = estado;
    let n_col = cfg.colunas.len();
    let caixa_prevista = if cfg.modo == ModoDeSelecao::Multipla {
        e.medidas.altura_linha
    } else {
        0.0
    };
    let util = ui.available_width() - ui.spacing().scroll.allocated_width() - caixa_prevista;
    let padrao = (util / n_col.max(1) as f32).max(e.medidas.altura_linha * 3.0);
    larguras.resize(n_col, padrao);
    let minima = e.medidas.altura_linha * 2.5;
    for l in larguras.iter_mut() {
        *l = l.max(minima);
    }
    let modo = cfg.modo;
    let caixa = if modo == ModoDeSelecao::Multipla {
        e.medidas.altura_linha
    } else {
        0.0
    };
    let total = caixa + larguras.iter().sum::<f32>();
    let mut conteudo = |ui: &mut Ui| {
        ui.set_width(total);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut r = RespostaDaTabela {
            ordenou: None,
            selecao_mudou: false,
            filtro_mudou: None,
            ativada: None,
            alternou: None,
            redimensionou: false,
            resposta: ui.allocate_response(vec2(0.0, 0.0), Sense::hover()),
        };
        cabecalho(
            ui,
            &e,
            id,
            cfg,
            &mut r,
            (larguras, ordem, selecao),
            caixa,
            total,
        );
        filtros(
            ui,
            &e,
            cfg,
            &mut r,
            filtros_do_app.as_deref_mut(),
            larguras,
            caixa,
            total,
        );
        let n = cfg.n_linhas;
        let rotulo_padrao = move |i: usize| format!("Linha {} de {n}", i + 1);
        let rotulo_de_item: &dyn Fn(usize) -> String = match cfg.rotulo_de_linha {
            Some(f) => f,
            None => &rotulo_padrao,
        };
        let c = Corpo {
            id: id.with("c"),
            n,
            colunas: 1,
            largura_item: total,
            vao: 0.0,
            altura_item: e.medidas.altura_linha,
            altura_vista: e.medidas.altura_linha * cfg.linhas_visiveis as f32,
            modo,
            aspecto: Aspecto::Linha,
            carregando: cfg.carregando,
            caixa,
            recuo: e.medidas.altura_linha * 0.8,
            textos: cfg.textos,
            rotulo: cfg.rotulo,
            rotulo_de_item,
            arvore: cfg.arvore,
        };
        let l: &[f32] = larguras;
        let s = corpo(ui, &c, selecao, &mut |ui, i, rect, est| {
            celulas(ui, &e, &c, l, rect, i, est, &mut celula);
        });
        r.selecao_mudou |= s.mudou;
        r.ativada = s.ativada;
        r.alternou = s.alternou;
        r.resposta = s.resposta;
        r
    };
    if total > ui.available_width() {
        ScrollArea::horizontal()
            .id_salt(id.with("h"))
            .show(ui, |ui| conteudo(ui))
            .inner
    } else {
        conteudo(ui)
    }
}

/// As células de uma linha.
#[allow(clippy::too_many_arguments)]
fn celulas(
    ui: &mut Ui,
    e: &EstiloDs,
    c: &Corpo<'_>,
    larguras: &[f32],
    rect: Rect,
    i: usize,
    _est: EstadoDoItem,
    celula: &mut impl FnMut(&mut Ui, usize, usize),
) {
    let no = c.arvore.map(|f| f(i));
    let respiro = e.medidas.respiro_controle;
    let mut desenhar = |ui: &mut Ui, area: Rect, coluna: usize| {
        let util = Rect::from_min_max(
            pos2((area.left() + respiro).min(area.right()), area.top()),
            pos2((area.right() - respiro).max(area.left()), area.bottom()),
        );
        let clip = ui.clip_rect().intersect(area);
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(util)
                .layout(Layout::left_to_right(Align::Center)),
            |ui| {
                ui.set_clip_rect(clip);
                celula(ui, i, coluna);
            },
        );
    };
    if let Some(n) = no.filter(|n| n.detalhe) {
        let x = rect.left() + c.caixa + c.recuo * (n.nivel + 1) as f32;
        desenhar(
            ui,
            Rect::from_min_max(pos2(x, rect.top()), rect.right_bottom()),
            0,
        );
        return;
    }
    let mut x = rect.left() + c.caixa;
    for (k, l) in larguras.iter().enumerate() {
        let mut area = Rect::from_min_size(pos2(x, rect.top()), vec2(*l, rect.height()));
        if k == 0
            && let Some(n) = no
        {
            area.min.x = (area.min.x + c.recuo * (n.nivel + 1) as f32).min(area.max.x);
        }
        desenhar(ui, area, k);
        x += l;
    }
}

/// O cabeçalho: caixa de "selecionar tudo", cabeçalhos ordenáveis e alças de redimensionar.
#[allow(clippy::too_many_arguments)]
fn cabecalho(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    cfg: &ConfigTabela<'_>,
    r: &mut RespostaDaTabela,
    (larguras, ordem, selecao): (&mut [f32], &mut Option<Ordenacao>, &mut Selecao),
    caixa: f32,
    total: f32,
) {
    let h = e.medidas.altura_linha;
    let (faixa, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    let p = ui.painter();
    p.rect_filled(faixa, e.raio(0), e.cor("table-header-bg"));
    let grade = Stroke::new(e.medidas.borda, e.cor("table-grid"));
    p.line_segment([faixa.left_bottom(), faixa.right_bottom()], grade);
    if caixa > 0.0 {
        cabecalho_da_caixa(ui, e, id, cfg, r, selecao, faixa, caixa);
    }
    let mut x = faixa.left() + caixa;
    for i in 0..cfg.colunas.len() {
        let largura = larguras[i];
        let celula = Rect::from_min_size(pos2(x, faixa.top()), vec2(largura, h));
        cabecalho_da_coluna(ui, e, id, cfg, r, (&mut *larguras, &mut *ordem), i, celula);
        x += largura;
    }
}

/// A caixa tri-estado do cabeçalho.
#[allow(clippy::too_many_arguments)]
fn cabecalho_da_caixa(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    cfg: &ConfigTabela<'_>,
    r: &mut RespostaDaTabela,
    sel: &mut Selecao,
    faixa: Rect,
    caixa: f32,
) {
    let area = Rect::from_min_size(faixa.min, vec2(caixa, faixa.height()));
    let resp = ui.interact(area, id.with("cab-tudo"), Sense::click());
    let n = sel.quantidade();
    let todas = cfg.n_linhas > 0 && n == cfg.n_linhas;
    let rotulo = cfg.textos.selecionar_tudo.clone();
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, todas, rotulo.clone()));
    if resp.hovered() {
        ui.painter()
            .rect_filled(area, e.raio(0), e.cor("table-row-hover"));
    }
    let lado = lado_da_caixa(e, faixa.height());
    desenhar_caixa(
        e,
        ui,
        Rect::from_center_size(area.center(), vec2(lado, lado)),
        todas,
        n > 0,
    );
    e.desenhar_foco(ui, &resp, e.raio(1));
    if resp.clicked() {
        if todas || n > 0 && !todas && n == cfg.n_linhas {
            sel.limpar();
        } else {
            sel.selecionar_tudo(cfg.n_linhas);
        }
        r.selecao_mudou = true;
    }
}

/// Um cabeçalho de coluna: rótulo, indicador de ordem e alça de redimensionar.
#[allow(clippy::too_many_arguments)]
fn cabecalho_da_coluna(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    cfg: &ConfigTabela<'_>,
    r: &mut RespostaDaTabela,
    (larguras, ordem): (&mut [f32], &mut Option<Ordenacao>),
    i: usize,
    celula: Rect,
) {
    let col = cfg.colunas[i];
    let t = cfg.textos;
    let sentido = (*ordem).filter(|o| o.coluna == i);
    let sufixo = match (col.ordenavel, sentido) {
        (false, _) => None,
        (true, None) => Some(&t.sem_ordem),
        (true, Some(o)) if o.direcao == DirecaoDeOrdem::Crescente => Some(&t.ordem_crescente),
        (true, Some(_)) => Some(&t.ordem_decrescente),
    };
    let rotulo = match sufixo {
        Some(s) => format!("{}, {s}", col.rotulo),
        None => col.rotulo.to_owned(),
    };
    let sense = if col.ordenavel {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(celula, id.with(("cab", i)), sense);
    if col.ordenavel {
        resp.widget_info(|| {
            WidgetInfo::selected(WidgetType::Button, true, sentido.is_some(), rotulo.clone())
        });
    } else {
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, rotulo.clone()));
    }
    let p = ui.painter().clone();
    if resp.hovered() && col.ordenavel {
        p.rect_filled(celula, e.raio(0), e.cor("table-row-hover"));
    }
    let respiro = e.medidas.respiro_controle;
    let lado = e.medidas.icone_p * 0.6;
    let reserva = if sentido.is_some() {
        lado + respiro
    } else {
        0.0
    };
    let area = Rect::from_min_max(
        pos2(celula.left(), celula.top()),
        pos2(celula.right() - reserva, celula.bottom()),
    );
    p.with_clip_rect(area.intersect(ui.clip_rect())).text(
        pos2(celula.left() + respiro, celula.center().y),
        egui::Align2::LEFT_CENTER,
        col.rotulo,
        e.fonte_corpo(),
        e.cor("color-text-primary"),
    );
    if let Some(o) = sentido {
        let c = pos2(celula.right() - respiro - lado / 2.0, celula.center().y);
        let m = lado / 2.0;
        let pontos = if o.direcao == DirecaoDeOrdem::Crescente {
            vec![
                pos2(c.x - m, c.y + m / 2.0),
                pos2(c.x + m, c.y + m / 2.0),
                pos2(c.x, c.y - m / 2.0),
            ]
        } else {
            vec![
                pos2(c.x - m, c.y - m / 2.0),
                pos2(c.x + m, c.y - m / 2.0),
                pos2(c.x, c.y + m / 2.0),
            ]
        };
        p.add(Shape::convex_polygon(
            pontos,
            e.cor("color-text-primary"),
            Stroke::NONE,
        ));
    }
    e.desenhar_foco(ui, &resp, e.raio(1));
    if col.ordenavel && resp.clicked() {
        let nova = Ordenacao::alternada(*ordem, i);
        *ordem = Some(nova);
        r.ordenou = Some(nova);
    }
    alca(ui, e, id, cfg, r, larguras, i, celula, &resp);
}

/// A alça de redimensionar na borda direita do cabeçalho (arrastar; Shift+←/→ com o foco).
#[allow(clippy::too_many_arguments)]
fn alca(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    cfg: &ConfigTabela<'_>,
    r: &mut RespostaDaTabela,
    larguras: &mut [f32],
    i: usize,
    celula: Rect,
    cabecalho: &Response,
) {
    let largura_alca = e.medidas.vao;
    let area = Rect::from_center_size(
        pos2(celula.right(), celula.center().y),
        vec2(largura_alca, celula.height()),
    );
    let resp = ui.interact(area, id.with(("alca", i)), Sense::DRAG);
    let rotulo = format!("{}: {}", cfg.textos.redimensionar, cfg.colunas[i].rotulo);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::ResizeHandle, true, rotulo.clone()));
    if resp.hovered() || resp.dragged() {
        ui.output_mut(|o| o.cursor_icon = CursorIcon::ResizeColumn);
    }
    let cor = if resp.hovered() || resp.dragged() {
        "color-focus"
    } else {
        "table-grid"
    };
    ui.painter().line_segment(
        [
            pos2(celula.right(), celula.top()),
            pos2(celula.right(), celula.bottom()),
        ],
        Stroke::new(e.medidas.borda, e.cor(cor)),
    );
    let mut delta = if resp.dragged() {
        resp.drag_delta().x
    } else {
        0.0
    };
    if cabecalho.has_focus() {
        let passo = e.medidas.altura_linha / 2.0;
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                cabecalho.id,
                EventFilter {
                    horizontal_arrows: true,
                    ..EventFilter::default()
                },
            );
        });
        if ui.input_mut(|s| s.consume_key(Modifiers::SHIFT, Key::ArrowRight)) {
            delta += passo;
        }
        if ui.input_mut(|s| s.consume_key(Modifiers::SHIFT, Key::ArrowLeft)) {
            delta -= passo;
        }
    }
    if delta != 0.0 {
        let minima = e.medidas.altura_linha * 2.5;
        larguras[i] = (larguras[i] + delta).max(minima);
        r.redimensionou = true;
    }
}

/// A linha de filtros (campos de texto por coluna filtrável).
#[allow(clippy::too_many_arguments)]
fn filtros(
    ui: &mut Ui,
    e: &EstiloDs,
    cfg: &ConfigTabela<'_>,
    r: &mut RespostaDaTabela,
    filtros: Option<&mut Vec<String>>,
    larguras: &[f32],
    caixa: f32,
    total: f32,
) {
    let Some(filtros) = filtros else { return };
    if !cfg.colunas.iter().any(|c| c.filtravel) {
        return;
    }
    filtros.resize(cfg.colunas.len(), String::new());
    let h = e.medidas.altura_controle + e.medidas.vao;
    let (faixa, _) = ui.allocate_exact_size(vec2(total, h), Sense::hover());
    ui.painter()
        .rect_filled(faixa, e.raio(0), e.cor("color-surface-1"));
    let mut x = faixa.left() + caixa;
    for (i, col) in cfg.colunas.iter().enumerate() {
        let area = Rect::from_min_size(pos2(x, faixa.top()), vec2(larguras[i], h));
        x += larguras[i];
        if !col.filtravel {
            continue;
        }
        let campo = area.shrink2(vec2(e.medidas.vao / 2.0, e.medidas.vao / 2.0));
        let dica = format!("{} {}", cfg.textos.filtrar, col.rotulo.to_lowercase());
        let resp = ui.put(
            campo,
            TextEdit::singleline(&mut filtros[i])
                .hint_text(dica.clone())
                .desired_width(campo.width()),
        );
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, dica.clone()));
        if resp.changed() {
            r.filtro_mudou = Some(i);
        }
    }
}

impl std::fmt::Debug for ConfigTabela<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigTabela")
            .field("colunas", &self.colunas)
            .field("n_linhas", &self.n_linhas)
            .field("modo", &self.modo)
            .finish_non_exhaustive()
    }
}
