//! [`Stepper`] (assistente de etapas) e [`Paginacao`].

use super::escolha::Select;
use super::popup::{pintar_truncado, travar_teclas};
use super::{EventoSelecao, Opcao, TextosSelecao};
use crate::componentes::estilo::EstiloDs;
use crate::vista::glifos::{self, Direcao};
use egui::{
    Align2, Id as IdDoWidget, Key, Modifiers, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// O estado de uma etapa do [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDaEtapa {
    /// Já passou (`steps-done`, com ✓).
    Concluida,
    /// A etapa em que o usuário está (`steps-current`).
    Atual,
    /// Ainda não chegou (`steps-todo`).
    Futura,
    /// A etapa tem erro a corrigir (`!`, em `field-border-error`).
    Erro,
}

/// Orientação do [`Stepper`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Orientacao {
    /// Etapas lado a lado.
    #[default]
    Horizontal,
    /// Etapas empilhadas.
    Vertical,
}

/// Uma etapa do assistente.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Etapa {
    /// Nome da etapa (do chamador, já traduzido).
    pub rotulo: String,
    /// Texto secundário opcional.
    pub descricao: Option<String>,
    /// A etapa tem erro (só aparece em etapas já visitadas ou na atual).
    pub erro: bool,
}

impl Etapa {
    /// Etapa sem descrição nem erro.
    pub fn nova(rotulo: impl Into<String>) -> Self {
        Self {
            rotulo: rotulo.into(),
            descricao: None,
            erro: false,
        }
    }

    /// Define a descrição.
    #[must_use]
    pub fn com_descricao(mut self, descricao: impl Into<String>) -> Self {
        self.descricao = Some(descricao.into());
        self
    }

    /// Marca a etapa com erro.
    #[must_use]
    pub fn com_erro(mut self) -> Self {
        self.erro = true;
        self
    }
}

/// Stepper: o assistente de etapas. O app guarda a etapa atual (`atual`, de 0); o componente só
/// mostra e devolve `Some(i)` quando o usuário pede para **voltar** à etapa `i` (clique, Enter
/// ou Espaço). Etapas futuras não são clicáveis: avançar é do botão "Próximo" do app, que valida.
///
/// Teclado: Tab percorre as etapas clicáveis; ←/→ (ou ↑/↓ na vertical) movem entre elas.
#[derive(Debug)]
pub struct Stepper<'a> {
    salt: IdDoWidget,
    etapas: &'a [Etapa],
    atual: usize,
    orientacao: Orientacao,
    textos: &'a TextosSelecao,
}

impl<'a> Stepper<'a> {
    /// Stepper com `salt`, as `etapas` e a etapa `atual` (índice de 0).
    pub fn new(salt: impl Hash + std::fmt::Debug, etapas: &'a [Etapa], atual: usize) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-stepper", salt)),
            etapas,
            atual,
            orientacao: Orientacao::Horizontal,
            textos: TextosSelecao::padrao(),
        }
    }

    /// Etapas empilhadas.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.orientacao = Orientacao::Vertical;
        self
    }

    /// Textos fixos (tradução).
    #[must_use]
    pub fn textos(mut self, textos: &'a TextosSelecao) -> Self {
        self.textos = textos;
        self
    }

    /// O estado da etapa `i`.
    #[must_use]
    pub fn estado(&self, i: usize) -> EstadoDaEtapa {
        estado_da_etapa(self.etapas, self.atual, i)
    }

    /// Desenha o stepper; devolve a etapa a que o usuário pediu para voltar.
    pub fn mostrar(self, ui: &mut Ui) -> (Response, Option<usize>) {
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(self.salt);
        let n = self.etapas.len();
        let atual = self.atual.min(n.saturating_sub(1));
        let ids: Vec<IdDoWidget> = (0..n).map(|i| id.with(i)).collect();
        let clicaveis: Vec<bool> = (0..n).map(|i| i < atual).collect();
        let horizontal = self.orientacao == Orientacao::Horizontal;

        if let Some(foco) = ids.iter().position(|i| ctx.memory(|m| m.has_focus(*i))) {
            let (menos, mais) = if horizontal {
                (Key::ArrowLeft, Key::ArrowRight)
            } else {
                (Key::ArrowUp, Key::ArrowDown)
            };
            let passo = ui.input_mut(|i| {
                isize::from(i.consume_key(Modifiers::NONE, mais))
                    - isize::from(i.consume_key(Modifiers::NONE, menos))
            });
            if passo != 0
                && let Some(d) = super::vizinho_habilitado(&clicaveis, Some(foco), passo)
                && d != foco
            {
                ctx.memory_mut(|m| m.request_focus(ids[d]));
            }
        }

        let diametro = e.medidas.altura_controle * 0.8;
        let mut voltar = None;
        let mut grupo: Option<Response> = None;
        let largura_total = ui.available_width();
        let altura_linha = if self.etapas.iter().any(|x| x.descricao.is_some()) {
            diametro + e.medidas.vao + e.fonte_auxiliar().size
        } else {
            diametro
        };
        let area_h = if horizontal {
            altura_linha
        } else {
            (altura_linha + e.medidas.vao * 3.0) * n as f32
        };
        let (area, _) =
            ui.allocate_exact_size(vec2(largura_total, area_h.max(diametro)), Sense::hover());
        for (i, etapa) in self.etapas.iter().enumerate() {
            let estado = estado_da_etapa(self.etapas, atual, i);
            let celula = if horizontal {
                let w = area.width() / n as f32;
                Rect::from_min_size(
                    pos2(area.left() + w * i as f32, area.top()),
                    vec2(w, altura_linha),
                )
            } else {
                let h = altura_linha + e.medidas.vao * 3.0;
                Rect::from_min_size(
                    pos2(area.left(), area.top() + h * i as f32),
                    vec2(area.width(), h),
                )
            };
            let r = ui.interact(
                celula,
                ids[i],
                if clicaveis[i] {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            let estado_txt = match estado {
                EstadoDaEtapa::Concluida => &self.textos.etapa_concluida,
                EstadoDaEtapa::Atual => &self.textos.etapa_atual,
                EstadoDaEtapa::Futura => &self.textos.etapa_futura,
                EstadoDaEtapa::Erro => &self.textos.etapa_com_erro,
            };
            r.widget_info(|| {
                WidgetInfo::selected(
                    WidgetType::Button,
                    clicaveis[i],
                    estado == EstadoDaEtapa::Atual,
                    format!(
                        "{} {} de {n}: {}, {estado_txt}",
                        self.textos.etapa,
                        i + 1,
                        etapa.rotulo
                    ),
                )
            });
            let r = if estado == EstadoDaEtapa::Futura {
                r.on_hover_text(&self.textos.etapa_so_voltar)
            } else {
                r.on_hover_text(format!("{}: {estado_txt}", etapa.rotulo))
            };
            if r.clicked() && clicaveis[i] {
                voltar = Some(i);
            }
            if ui.is_rect_visible(celula) {
                pintar_etapa(
                    ui,
                    &e,
                    celula,
                    diametro,
                    i,
                    n,
                    etapa,
                    estado,
                    horizontal,
                    r.hovered() && clicaveis[i],
                );
                e.desenhar_foco(ui, &r, e.raio(2));
            }
            grupo = Some(match grupo.take() {
                Some(g) => g.union(r),
                None => r,
            });
        }
        for i in &ids {
            travar_teclas(&ctx, *i, horizontal, !horizontal, false);
        }
        let resp = grupo.unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()));
        (resp, voltar)
    }
}

fn estado_da_etapa(etapas: &[Etapa], atual: usize, i: usize) -> EstadoDaEtapa {
    let erro = etapas.get(i).is_some_and(|x| x.erro);
    if i > atual {
        EstadoDaEtapa::Futura
    } else if erro {
        EstadoDaEtapa::Erro
    } else if i == atual {
        EstadoDaEtapa::Atual
    } else {
        EstadoDaEtapa::Concluida
    }
}

#[allow(clippy::too_many_arguments)]
fn pintar_etapa(
    ui: &Ui,
    e: &EstiloDs,
    celula: Rect,
    d: f32,
    i: usize,
    n: usize,
    etapa: &Etapa,
    estado: EstadoDaEtapa,
    horizontal: bool,
    hover: bool,
) {
    let p = ui.painter();
    if hover {
        p.rect_filled(celula.shrink(1.0), e.raio(2), e.cor("color-control-hover"));
    }
    let centro = pos2(
        celula.left() + d / 2.0 + e.medidas.vao,
        celula.top() + d / 2.0,
    );
    let (fundo, contorno, simbolo_cor) = match estado {
        EstadoDaEtapa::Concluida => (Some("steps-done"), "steps-done", "color-text-inverse"),
        EstadoDaEtapa::Atual => (Some("steps-current"), "steps-current", "button-primary-fg"),
        EstadoDaEtapa::Futura => (None, "steps-todo", "color-text-secondary"),
        EstadoDaEtapa::Erro => (
            Some("field-border-error"),
            "field-border-error",
            "color-text-inverse",
        ),
    };
    if let Some(f) = fundo {
        p.circle_filled(centro, d / 2.0, e.cor(f));
    }
    p.circle_stroke(
        centro,
        d / 2.0,
        Stroke::new(e.medidas.borda * 1.5, e.cor(contorno)),
    );
    let r_simbolo = Rect::from_center_size(centro, vec2(d * 0.6, d * 0.6));
    match estado {
        EstadoDaEtapa::Concluida => glifos::marca(p, r_simbolo, e.cor(simbolo_cor)),
        EstadoDaEtapa::Erro => {
            p.text(
                centro,
                Align2::CENTER_CENTER,
                "!",
                e.fonte_corpo(),
                e.cor(simbolo_cor),
            );
        }
        _ => {
            p.text(
                centro,
                Align2::CENTER_CENTER,
                (i + 1).to_string(),
                e.fonte_auxiliar(),
                e.cor(simbolo_cor),
            );
        }
    }
    // Rótulo (e descrição) ao lado do círculo.
    let x = centro.x + d / 2.0 + e.medidas.vao * 2.0;
    let reserva_conector = if horizontal && i + 1 < n {
        e.medidas.altura_controle
    } else {
        0.0
    };
    let largura =
        (celula.right() - x - reserva_conector - e.medidas.vao).max(e.medidas.altura_controle);
    let cor_rotulo = match estado {
        EstadoDaEtapa::Futura => e.cor("color-text-secondary"),
        EstadoDaEtapa::Erro => e.cor("color-danger"),
        _ => e.cor("color-text-primary"),
    };
    pintar_truncado(
        p,
        &etapa.rotulo,
        e.fonte_corpo(),
        cor_rotulo,
        pos2(x, centro.y),
        largura,
    );
    if let Some(desc) = &etapa.descricao {
        pintar_truncado(
            p,
            desc,
            e.fonte_auxiliar(),
            e.cor("color-text-secondary"),
            pos2(
                x,
                centro.y + d / 2.0 + e.medidas.vao + e.fonte_auxiliar().size / 2.0 - e.medidas.vao,
            ),
            largura,
        );
    }
    // Conector até a próxima etapa.
    if i + 1 < n {
        let cor = if matches!(estado, EstadoDaEtapa::Concluida) {
            e.cor("steps-done")
        } else {
            e.cor("steps-todo")
        };
        let traco = Stroke::new(e.medidas.borda * 1.5, cor);
        if horizontal {
            let rotulo_w = p
                .layout_no_wrap(etapa.rotulo.clone(), e.fonte_corpo(), cor_rotulo)
                .size()
                .x
                .min(largura);
            let de = pos2(x + rotulo_w + e.medidas.vao * 2.0, centro.y);
            let ate = pos2(celula.right() - e.medidas.vao, centro.y);
            if ate.x - de.x > e.medidas.vao {
                p.line_segment([de, ate], traco);
            }
        } else {
            p.line_segment(
                [
                    pos2(centro.x, centro.y + d / 2.0 + 1.0),
                    pos2(centro.x, celula.bottom() + d / 2.0 - d / 2.0),
                ],
                traco,
            );
        }
    }
}

/// Um item da fileira de números da [`Paginacao`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItemDePaginacao {
    /// Uma página (de 1).
    Pagina(usize),
    /// "…" (páginas omitidas).
    Reticencias,
}

/// Os números a mostrar: a primeira, a última e `vizinhas` de cada lado da `atual`; entre os
/// blocos vão reticências, exceto se faltar só uma página (aí ela própria aparece).
#[must_use]
pub fn janela_de_paginas(atual: usize, total: usize, vizinhas: usize) -> Vec<ItemDePaginacao> {
    if total == 0 {
        return Vec::new();
    }
    let atual = atual.clamp(1, total);
    let mut paginas: Vec<usize> = vec![1, total];
    paginas.extend(atual.saturating_sub(vizinhas).max(1)..=(atual + vizinhas).min(total));
    paginas.sort_unstable();
    paginas.dedup();
    let mut itens = Vec::with_capacity(paginas.len() + 2);
    let mut anterior = 0;
    for p in paginas {
        match p - anterior {
            0 | 1 => {}
            2 => itens.push(ItemDePaginacao::Pagina(anterior + 1)),
            _ => itens.push(ItemDePaginacao::Reticencias),
        }
        itens.push(ItemDePaginacao::Pagina(p));
        anterior = p;
    }
    itens
}

/// O que a [`Paginacao`] avisa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDePaginacao {
    /// A página mudou (de 1); o app já tem o valor novo em `pagina`.
    Pagina(usize),
    /// O tamanho da página mudou; a página foi ajustada para manter o primeiro item à vista.
    Tamanho(usize),
}

/// Paginação: anterior/próxima, números com reticências e tamanho de página. O app guarda a
/// `pagina` (de 1) e o `tamanho`; o componente os ajusta e avisa por [`EventoDePaginacao`].
/// Uma página fora do intervalo (os dados encolheram) é corrigida e avisada.
///
/// Teclado: Tab percorre os botões; ←/→ movem o foco entre os habilitados; Enter/Espaço ativam.
#[derive(Debug)]
pub struct Paginacao<'a> {
    salt: IdDoWidget,
    total_de_itens: usize,
    pagina: &'a mut usize,
    tamanho: &'a mut usize,
    tamanhos: &'a [usize],
    vizinhas: usize,
    resumo: Option<&'a str>,
    desabilitado: Option<&'a str>,
    textos: &'a TextosSelecao,
}

impl<'a> Paginacao<'a> {
    /// Paginação de `total_de_itens` com a `pagina` (de 1) e o `tamanho` do app.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        total_de_itens: usize,
        pagina: &'a mut usize,
        tamanho: &'a mut usize,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-paginacao", salt)),
            total_de_itens,
            pagina,
            tamanho,
            tamanhos: &[10, 25, 50, 100],
            vizinhas: 1,
            resumo: None,
            desabilitado: None,
            textos: TextosSelecao::padrao(),
        }
    }

    /// Os tamanhos de página oferecidos (vazio = sem seletor de tamanho).
    #[must_use]
    pub fn tamanhos(mut self, tamanhos: &'a [usize]) -> Self {
        self.tamanhos = tamanhos;
        self
    }

    /// Páginas vizinhas da atual mostradas de cada lado (padrão 1).
    #[must_use]
    pub fn vizinhas(mut self, n: usize) -> Self {
        self.vizinhas = n;
        self
    }

    /// Texto de resumo ("21–40 de 135"), do chamador.
    #[must_use]
    pub fn resumo(mut self, texto: &'a str) -> Self {
        self.resumo = Some(texto);
        self
    }

    /// Desabilita a paginação (por exemplo, carregando), com o motivo.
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

    /// O total de páginas para este total de itens e tamanho.
    #[must_use]
    pub fn total_de_paginas(total_de_itens: usize, tamanho: usize) -> usize {
        total_de_itens.div_ceil(tamanho.max(1)).max(1)
    }

    /// Desenha a paginação; devolve a resposta do conjunto e os eventos do quadro.
    pub fn mostrar(self, ui: &mut Ui) -> (Response, Vec<EventoDePaginacao>) {
        let Self {
            salt,
            total_de_itens,
            pagina,
            tamanho,
            tamanhos,
            vizinhas,
            resumo,
            desabilitado,
            textos,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let mut eventos = Vec::new();
        *tamanho = (*tamanho).max(1);
        let total = Self::total_de_paginas(total_de_itens, *tamanho);
        let corrigida = (*pagina).clamp(1, total);
        if corrigida != *pagina {
            *pagina = corrigida;
            eventos.push(EventoDePaginacao::Pagina(corrigida));
        }
        let habilitado = desabilitado.is_none();
        let itens = janela_de_paginas(*pagina, total, vizinhas);

        // Ordem de foco: anterior, números, próxima.
        let id_ant = id.with("anterior");
        let id_prox = id.with("proxima");
        let mut ordem: Vec<(IdDoWidget, bool)> = vec![(id_ant, habilitado && *pagina > 1)];
        for it in &itens {
            if let ItemDePaginacao::Pagina(p) = it {
                ordem.push((id.with(("p", *p)), habilitado));
            }
        }
        ordem.push((id_prox, habilitado && *pagina < total));
        if let Some(foco) = ordem
            .iter()
            .position(|(i, _)| ctx.memory(|m| m.has_focus(*i)))
        {
            let passo = ui.input_mut(|i| {
                isize::from(i.consume_key(Modifiers::NONE, Key::ArrowRight))
                    - isize::from(i.consume_key(Modifiers::NONE, Key::ArrowLeft))
            });
            let hab: Vec<bool> = ordem.iter().map(|(_, h)| *h).collect();
            if passo != 0
                && let Some(d) = super::vizinho_habilitado(&hab, Some(foco), passo)
                && d != foco
            {
                ctx.memory_mut(|m| m.request_focus(ordem[d].0));
            }
        }

        let mut nova_pagina: Option<usize> = None;
        let mut novo_tamanho: Option<usize> = None;
        let mut grupo: Option<Response> = None;
        let junta = |g: &mut Option<Response>, r: Response| {
            *g = Some(match g.take() {
                Some(x) => x.union(r),
                None => r,
            });
        };
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = e.medidas.vao;
            if let Some(t) = resumo {
                ui.label(
                    egui::RichText::new(t)
                        .font(e.fonte_corpo())
                        .color(e.cor("color-text-secondary")),
                );
            }
            if !tamanhos.is_empty() {
                let opcoes: Vec<Opcao<usize>> = tamanhos
                    .iter()
                    .map(|t| Opcao::nova(*t, t.to_string()))
                    .collect();
                let mut valor = Some(*tamanho);
                let rotulo_pers = tamanho.to_string();
                let mut s = Select::new((salt, "tamanho"), &opcoes, &mut valor)
                    .rotulo(&textos.por_pagina)
                    .rotulo_oculto()
                    .rotulo_persistido(&rotulo_pers)
                    .largura(e.medidas.altura_controle * 2.5)
                    .textos(textos);
                if let Some(m) = desabilitado {
                    s = s.desabilitado(m);
                }
                let r = s.mostrar(ui);
                for ev in &r.eventos {
                    if let EventoSelecao::Escolhida(n) = ev {
                        novo_tamanho = Some(*n);
                    }
                }
                junta(&mut grupo, r.resposta);
            }
            let ant = botao_de_pagina(
                ui,
                &e,
                id_ant,
                Conteudo::Seta(Direcao::Esquerda, &textos.anterior),
                false,
                habilitado && *pagina > 1,
            );
            if ant.clicked() {
                nova_pagina = Some(*pagina - 1);
            }
            junta(&mut grupo, ant);
            for it in &itens {
                match it {
                    ItemDePaginacao::Pagina(p) => {
                        let texto = p.to_string();
                        let r = botao_de_pagina(
                            ui,
                            &e,
                            id.with(("p", *p)),
                            Conteudo::Numero(&texto, &textos.pagina),
                            *p == *pagina,
                            habilitado,
                        );
                        if r.clicked() && *p != *pagina {
                            nova_pagina = Some(*p);
                        }
                        junta(&mut grupo, r);
                    }
                    ItemDePaginacao::Reticencias => {
                        let (rect, r) = ui.allocate_exact_size(
                            vec2(e.medidas.altura_controle * 0.7, e.medidas.altura_controle),
                            Sense::hover(),
                        );
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            "…",
                            e.fonte_corpo(),
                            e.cor("color-text-secondary"),
                        );
                        junta(&mut grupo, r);
                    }
                }
            }
            let prox = botao_de_pagina(
                ui,
                &e,
                id_prox,
                Conteudo::Seta(Direcao::Direita, &textos.proxima),
                false,
                habilitado && *pagina < total,
            );
            if prox.clicked() {
                nova_pagina = Some(*pagina + 1);
            }
            junta(&mut grupo, prox);
        });
        let mut resp =
            grupo.unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()));
        if let Some(t) = desabilitado {
            resp = resp.on_hover_text(t);
        }
        if let Some(n) = novo_tamanho
            && n != *tamanho
        {
            let primeiro_item = (*pagina - 1) * *tamanho;
            *tamanho = n;
            let nova_total = Self::total_de_paginas(total_de_itens, n);
            *pagina = (primeiro_item / n + 1).min(nova_total);
            eventos.push(EventoDePaginacao::Tamanho(n));
            eventos.push(EventoDePaginacao::Pagina(*pagina));
            resp.mark_changed();
        }
        if let Some(p) = nova_pagina
            && (1..=total).contains(&p)
        {
            *pagina = p;
            eventos.push(EventoDePaginacao::Pagina(p));
            resp.mark_changed();
        }
        for (i, _) in &ordem {
            travar_teclas(&ctx, *i, true, false, false);
        }
        resp.widget_info(|| {
            WidgetInfo::labeled(WidgetType::RadioGroup, habilitado, &textos.pagina)
        });
        (resp, eventos)
    }
}

enum Conteudo<'a> {
    Numero(&'a str, &'a str),
    Seta(Direcao, &'a str),
}

fn botao_de_pagina(
    ui: &mut Ui,
    e: &EstiloDs,
    id: IdDoWidget,
    c: Conteudo<'_>,
    atual: bool,
    habilitado: bool,
) -> Response {
    let (texto, rotulo_a11y) = match &c {
        Conteudo::Numero(t, p) => ((*t).to_owned(), format!("{p} {t}")),
        Conteudo::Seta(_, t) => ((*t).to_owned(), (*t).to_owned()),
    };
    let g = ui
        .painter()
        .layout_no_wrap(texto, e.fonte_corpo(), e.cor("button-fg"));
    let seta = matches!(c, Conteudo::Seta(..));
    let lado = e.medidas.icone_p;
    let largura = if seta {
        g.size().x + lado + e.medidas.vao + e.medidas.respiro_controle * 2.0
    } else {
        (g.size().x + e.medidas.respiro_controle * 2.0).max(e.medidas.altura_controle)
    };
    let (rect, _) =
        ui.allocate_exact_size(vec2(largura, e.medidas.altura_controle), Sense::hover());
    let r = ui.interact(
        rect,
        id,
        if habilitado {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    r.widget_info(|| WidgetInfo::selected(WidgetType::Button, habilitado, atual, &rotulo_a11y));
    if ui.is_rect_visible(rect) {
        let fundo = if atual {
            e.cor("button-selected-bg")
        } else if r.is_pointer_button_down_on() && habilitado {
            e.cor("button-quiet-pressed")
        } else if r.hovered() && habilitado {
            e.cor("button-quiet-hover")
        } else {
            e.cor("button-secondary-bg")
        };
        let borda = if atual {
            Stroke::new(e.medidas.borda * 2.0, e.cor("button-selected-border"))
        } else {
            Stroke::new(e.medidas.borda, e.cor("button-secondary-border"))
        };
        ui.painter()
            .rect(rect, e.raio(2), fundo, borda, StrokeKind::Inside);
        let cor = if habilitado {
            e.cor("button-fg")
        } else {
            e.cor("button-disabled-fg")
        };
        match c {
            Conteudo::Numero(..) => {
                ui.painter().galley(
                    pos2(
                        rect.center().x - g.size().x / 2.0,
                        rect.center().y - g.size().y / 2.0,
                    ),
                    g,
                    cor,
                );
            }
            Conteudo::Seta(d, _) => {
                let (r_seta, x_texto) = if d == Direcao::Esquerda {
                    let x = rect.left() + e.medidas.respiro_controle;
                    (
                        Rect::from_center_size(
                            pos2(x + lado / 2.0, rect.center().y),
                            vec2(lado, lado),
                        ),
                        x + lado + e.medidas.vao,
                    )
                } else {
                    let x = rect.right() - e.medidas.respiro_controle;
                    (
                        Rect::from_center_size(
                            pos2(x - lado / 2.0, rect.center().y),
                            vec2(lado, lado),
                        ),
                        rect.left() + e.medidas.respiro_controle,
                    )
                };
                glifos::chevron(ui.painter(), r_seta, d, cor);
                ui.painter()
                    .galley(pos2(x_texto, rect.center().y - g.size().y / 2.0), g, cor);
            }
        }
        e.desenhar_foco(ui, &r, e.raio(2));
    }
    r
}
