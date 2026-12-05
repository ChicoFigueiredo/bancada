//! Lista virtualizada, grade de itens (cartões em grade responsiva) e painel de arquivos com
//! prévia. Todas só desenham as linhas visíveis: milhares de itens custam o mesmo que dez.

use super::corpo::{Aspecto, Corpo, corpo};
use super::estado::{ModoDeSelecao, Selecao, TextosDeDados};
use crate::componentes::estilo::EstiloDs;
use egui::{Align, Align2, Layout, Rect, Response, Sense, StrokeKind, Ui, UiBuilder, pos2, vec2};
use std::hash::Hash;

/// O que as listas e grades devolvem.
#[derive(Debug)]
pub struct RespostaDaLista {
    /// A seleção mudou.
    pub mudou: bool,
    /// Item ativado (Enter ou duplo clique).
    pub ativada: Option<usize>,
    /// A resposta do corpo (foco e acessibilidade).
    pub resposta: Response,
}

/// Configuração de [`lista_virtual`].
pub struct ConfigLista<'a> {
    /// Número de itens (milhares, sem custo extra).
    pub n: usize,
    /// Nome da lista, para leitores de tela.
    pub rotulo: &'a str,
    /// Seleção.
    pub modo: ModoDeSelecao,
    /// Esqueleto de carregamento no lugar dos itens.
    pub carregando: bool,
    /// Altura da lista, em linhas.
    pub linhas_visiveis: usize,
    /// Textos do componente.
    pub textos: &'a TextosDeDados,
    /// Rótulo acessível de cada item (padrão: "Item N de M").
    pub rotulo_de_item: Option<&'a dyn Fn(usize) -> String>,
}

impl<'a> ConfigLista<'a> {
    /// Lista de seleção única, 8 linhas visíveis.
    #[must_use]
    pub fn nova(n: usize, rotulo: &'a str, textos: &'a TextosDeDados) -> Self {
        Self {
            n,
            rotulo,
            modo: ModoDeSelecao::Unica,
            carregando: false,
            linhas_visiveis: 8,
            textos,
            rotulo_de_item: None,
        }
    }
}

/// Largura útil para um corpo rolável (desconta a barra).
fn largura_util(ui: &Ui) -> f32 {
    (ui.available_width() - ui.spacing().scroll.allocated_width()).max(0.0)
}

/// Lista virtualizada de uma coluna com altura de linha da Densidade (`altura_linha`).
/// `item(ui, i, rect)` desenha o conteúdo do item `i` (já recuado e centralizado
/// verticalmente). Teclado: ↑/↓, PgUp/PgDn, Home/End, Espaço, Enter, Ctrl+A, Esc.
pub fn lista_virtual(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    cfg: &ConfigLista<'_>,
    sel: &mut Selecao,
    mut item: impl FnMut(&mut Ui, usize, Rect),
) -> RespostaDaLista {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let n = cfg.n;
    let padrao = move |i: usize| format!("Item {} de {n}", i + 1);
    let rotulo_de_item: &dyn Fn(usize) -> String = match cfg.rotulo_de_item {
        Some(f) => f,
        None => &padrao,
    };
    let c = Corpo {
        id,
        n,
        colunas: 1,
        largura_item: largura_util(ui),
        vao: 0.0,
        altura_item: e.medidas.altura_linha,
        altura_vista: e.medidas.altura_linha * cfg.linhas_visiveis as f32,
        modo: cfg.modo,
        aspecto: Aspecto::Linha,
        carregando: cfg.carregando,
        caixa: 0.0,
        recuo: 0.0,
        textos: cfg.textos,
        rotulo: cfg.rotulo,
        rotulo_de_item,
        arvore: None,
    };
    let respiro = e.medidas.respiro_controle;
    let s = corpo(ui, &c, sel, &mut |ui, i, rect, _| {
        conteudo_centrado(ui, rect.shrink2(vec2(respiro, 0.0)), |ui| item(ui, i, rect));
    });
    RespostaDaLista {
        mudou: s.mudou,
        ativada: s.ativada,
        resposta: s.resposta,
    }
}

/// Executa `f` num Ui filho em `rect`, alinhado ao centro vertical e recortado.
fn conteudo_centrado(ui: &mut Ui, rect: Rect, f: impl FnOnce(&mut Ui)) {
    let clip = ui.clip_rect().intersect(rect);
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::left_to_right(Align::Center)),
        |ui| {
            ui.set_clip_rect(clip);
            f(ui);
        },
    );
}

/// Configuração de [`grade_de_itens`].
pub struct ConfigGrade<'a> {
    /// Número de itens.
    pub n: usize,
    /// Nome da grade, para leitores de tela.
    pub rotulo: &'a str,
    /// Seleção.
    pub modo: ModoDeSelecao,
    /// Esqueleto de carregamento.
    pub carregando: bool,
    /// Largura mínima de um cartão; as colunas se ajustam à largura disponível.
    pub largura_minima: f32,
    /// Altura de um cartão.
    pub altura_cartao: f32,
    /// Altura da grade, em linhas de cartões.
    pub linhas_visiveis: usize,
    /// Textos do componente.
    pub textos: &'a TextosDeDados,
    /// Rótulo acessível de cada cartão (padrão: "Cartão N de M").
    pub rotulo_de_item: Option<&'a dyn Fn(usize) -> String>,
}

impl<'a> ConfigGrade<'a> {
    /// Grade de seleção única, cartões de ~10 e 6 linhas de Densidade, 3 linhas visíveis.
    #[must_use]
    pub fn nova(n: usize, rotulo: &'a str, textos: &'a TextosDeDados, e: &EstiloDs) -> Self {
        Self {
            n,
            rotulo,
            modo: ModoDeSelecao::Unica,
            carregando: false,
            largura_minima: e.medidas.altura_linha * 6.0,
            altura_cartao: e.medidas.altura_linha * 3.0,
            linhas_visiveis: 3,
            textos,
            rotulo_de_item: None,
        }
    }
}

/// Quantas colunas cabem em `largura` com cartões de no mínimo `minima` e vão `vao`.
#[must_use]
pub fn colunas_da_grade(largura: f32, minima: f32, vao: f32) -> usize {
    (((largura + vao) / (minima + vao)).floor() as usize).max(1)
}

/// Grade responsiva de cartões virtualizada por linha. `cartao(ui, i, rect)` desenha o conteúdo
/// de um cartão (o fundo, a borda e a seleção são da grade). Teclado: setas movem o cursor em 2D.
pub fn grade_de_itens(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    cfg: &ConfigGrade<'_>,
    sel: &mut Selecao,
    mut cartao: impl FnMut(&mut Ui, usize, Rect),
) -> RespostaDaLista {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let vao = e.medidas.vao_grupo;
    let largura = largura_util(ui);
    let colunas = colunas_da_grade(largura, cfg.largura_minima, vao);
    let largura_item = (largura - vao * (colunas as f32 - 1.0)) / colunas as f32;
    let n = cfg.n;
    let padrao = move |i: usize| format!("Cartão {} de {n}", i + 1);
    let rotulo_de_item: &dyn Fn(usize) -> String = match cfg.rotulo_de_item {
        Some(f) => f,
        None => &padrao,
    };
    let c = Corpo {
        id,
        n,
        colunas,
        largura_item,
        vao,
        altura_item: cfg.altura_cartao,
        altura_vista: cfg.altura_cartao * cfg.linhas_visiveis as f32,
        modo: cfg.modo,
        aspecto: Aspecto::Cartao,
        carregando: cfg.carregando,
        caixa: 0.0,
        recuo: 0.0,
        textos: cfg.textos,
        rotulo: cfg.rotulo,
        rotulo_de_item,
        arvore: None,
    };
    let inset = e.medidas.inset;
    let s = corpo(ui, &c, sel, &mut |ui, i, rect, _| {
        conteudo_centrado(ui, rect.shrink(inset), |ui| cartao(ui, i, rect));
    });
    RespostaDaLista {
        mudou: s.mudou,
        ativada: s.ativada,
        resposta: s.resposta,
    }
}

/// Um arquivo do [`painel_de_arquivos`]; os textos de metadados (tamanho, data) já formatados.
#[derive(Debug, Clone, Copy)]
pub struct ArquivoInfo<'a> {
    /// Nome.
    pub nome: &'a str,
    /// Tipo ("PDF", "Pasta").
    pub tipo: &'a str,
    /// Tamanho formatado ("1,2 MB").
    pub tamanho: &'a str,
    /// Data de modificação formatada.
    pub modificado: &'a str,
}

/// Área de prévia: fundo `preview-bg`, borda, conteúdo recortado; sem item mostra `vazio`.
pub fn area_de_previa(
    ui: &mut Ui,
    altura: f32,
    vazio: &str,
    tem_item: bool,
    conteudo: impl FnOnce(&mut Ui),
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), altura), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, e.raio(2), e.cor("preview-bg"));
    p.rect_stroke(rect, e.raio(2), e.borda(), StrokeKind::Inside);
    if tem_item {
        let dentro = rect.shrink(e.medidas.inset);
        let clip = ui.clip_rect().intersect(rect);
        ui.scope_builder(UiBuilder::new().max_rect(dentro), |ui| {
            ui.set_clip_rect(clip);
            conteudo(ui);
        });
    } else {
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            vazio,
            e.fonte_corpo(),
            e.cor("color-text-secondary"),
        );
    }
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Other, true, "Prévia".to_owned())
    });
    resp
}

/// Painel de arquivo: lista de arquivos com metadados à esquerda e a prévia à direita.
/// `previa(ui, i)` desenha a prévia do arquivo com o cursor (o app carrega o conteúdo).
pub fn painel_de_arquivos(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    arquivos: &[ArquivoInfo<'_>],
    cfg: &ConfigLista<'_>,
    sel: &mut Selecao,
    mut previa: impl FnMut(&mut Ui, usize),
) -> RespostaDaLista {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let vao = e.medidas.vao_grupo;
    let metade = ((ui.available_width() - vao) / 2.0).max(0.0);
    let altura = e.medidas.altura_linha * cfg.linhas_visiveis as f32;
    let mut saida = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = vao;
        ui.allocate_ui(vec2(metade, altura), |ui| {
            ui.set_width(metade);
            let rotulo = |i: usize| {
                let a = arquivos[i];
                format!("{}, {}, {}, {}", a.nome, a.tipo, a.tamanho, a.modificado)
            };
            let cfg2 = ConfigLista {
                n: arquivos.len(),
                rotulo: cfg.rotulo,
                modo: cfg.modo,
                carregando: cfg.carregando,
                linhas_visiveis: cfg.linhas_visiveis,
                textos: cfg.textos,
                rotulo_de_item: Some(&rotulo),
            };
            let respiro = e.medidas.respiro_controle;
            saida = Some(lista_virtual(ui, id, &cfg2, sel, |ui, i, rect| {
                let a = arquivos[i];
                let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
                let secundaria = e.cor("color-text-secondary");
                let meta = p.layout_no_wrap(
                    format!("{} · {}", a.tamanho, a.modificado),
                    e.fonte_auxiliar(),
                    secundaria,
                );
                let x1 = rect.right() - respiro;
                let largura_meta = meta.size().x;
                let y = rect.center().y;
                p.galley(
                    pos2(x1 - largura_meta, y - meta.size().y / 2.0),
                    meta,
                    secundaria,
                );
                let nome = Rect::from_min_max(
                    pos2(rect.left() + respiro, rect.top()),
                    pos2(
                        (x1 - largura_meta - e.medidas.vao).max(rect.left()),
                        rect.bottom(),
                    ),
                );
                p.with_clip_rect(nome).text(
                    pos2(nome.left(), y),
                    Align2::LEFT_CENTER,
                    a.nome,
                    e.fonte_corpo(),
                    e.cor("color-text-primary"),
                );
            }));
        });
        let atual = sel.ativa.filter(|&i| i < arquivos.len());
        ui.allocate_ui(vec2(metade, altura), |ui| {
            area_de_previa(ui, altura, &cfg.textos.sem_previa, atual.is_some(), |ui| {
                if let Some(i) = atual {
                    previa(ui, i);
                }
            });
        });
    });
    saida.unwrap_or_else(|| RespostaDaLista {
        mudou: false,
        ativada: None,
        resposta: ui.allocate_response(vec2(0.0, 0.0), Sense::hover()),
    })
}

impl std::fmt::Debug for ConfigLista<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigLista")
            .field("n", &self.n)
            .field("rotulo", &self.rotulo)
            .field("modo", &self.modo)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for ConfigGrade<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ConfigGrade")
            .field("n", &self.n)
            .field("rotulo", &self.rotulo)
            .field("modo", &self.modo)
            .finish_non_exhaustive()
    }
}
