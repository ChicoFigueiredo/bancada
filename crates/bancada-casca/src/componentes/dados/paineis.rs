//! Cartões de métrica, legenda de gráfico e linha do tempo.

use crate::componentes::estilo::EstiloDs;
use egui::{
    Align2, Color32, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui,
    WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// O sentido de uma variação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sentido {
    /// Subiu (seta para cima).
    Alta,
    /// Desceu (seta para baixo).
    Baixa,
    /// Estável (traço).
    Estavel,
}

/// A variação de uma métrica. A seta e o texto dizem o sentido; a cor diz se é favorável:
/// nunca só cor.
#[derive(Debug, Clone, Copy)]
pub struct Variacao<'a> {
    /// Texto exibido ("+12,4%").
    pub texto: &'a str,
    /// Sentido do número.
    pub sentido: Sentido,
    /// É bom para o negócio? (`metric-up`/`metric-down`; custo que sobe é desfavorável.)
    pub favoravel: bool,
    /// Descrição para leitores de tela ("alta de 12,4% sobre o mês anterior").
    pub descricao: &'a str,
}

/// Um cartão de métrica.
#[derive(Debug, Clone, Copy)]
pub struct CartaoDeMetrica<'a> {
    /// Rótulo ("Receita").
    pub rotulo: &'a str,
    /// Valor, já formatado.
    pub valor: &'a str,
    /// Variação, se houver.
    pub variacao: Option<Variacao<'a>>,
    /// Linha de apoio ("vs. mês anterior").
    pub apoio: Option<&'a str>,
    /// Esqueleto no lugar do valor.
    pub carregando: bool,
    /// O cartão é clicável (abre o detalhe).
    pub clicavel: bool,
}

impl<'a> CartaoDeMetrica<'a> {
    /// Cartão com rótulo e valor.
    #[must_use]
    pub fn novo(rotulo: &'a str, valor: &'a str) -> Self {
        Self {
            rotulo,
            valor,
            variacao: None,
            apoio: None,
            carregando: false,
            clicavel: false,
        }
    }
}

fn seta(ui: &Ui, c: Pos2, lado: f32, sentido: Sentido, cor: Color32) {
    let m = lado / 2.0;
    let p = ui.painter();
    match sentido {
        Sentido::Alta => {
            p.add(Shape::convex_polygon(
                vec![
                    pos2(c.x - m, c.y + m * 0.6),
                    pos2(c.x + m, c.y + m * 0.6),
                    pos2(c.x, c.y - m * 0.8),
                ],
                cor,
                Stroke::NONE,
            ));
        }
        Sentido::Baixa => {
            p.add(Shape::convex_polygon(
                vec![
                    pos2(c.x - m, c.y - m * 0.6),
                    pos2(c.x + m, c.y - m * 0.6),
                    pos2(c.x, c.y + m * 0.8),
                ],
                cor,
                Stroke::NONE,
            ));
        }
        Sentido::Estavel => {
            p.line_segment(
                [pos2(c.x - m, c.y), pos2(c.x + m, c.y)],
                Stroke::new(lado / 4.0, cor),
            );
        }
    }
}

/// Cartão de métrica: rótulo, valor grande e variação (↑/↓ com `metric-up`/`metric-down` mais
/// seta e texto). Devolve a resposta (clique só se `clicavel`).
pub fn cartao_de_metrica(ui: &mut Ui, cartao: &CartaoDeMetrica<'_>, largura: f32) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let inset = e.medidas.inset;
    let vao = e.medidas.vao;
    let tit = e.fonte_titulo();
    let fonte_valor = FontId::new(tit.size * 1.6, tit.family.clone());
    let p = ui.painter();
    let sec = e.cor("color-text-secondary");
    let g_rotulo = p.layout_no_wrap(cartao.rotulo.to_owned(), e.fonte_auxiliar(), sec);
    let g_valor = p.layout_no_wrap(
        cartao.valor.to_owned(),
        fonte_valor.clone(),
        e.cor("color-text-primary"),
    );
    let cor_var = cartao.variacao.map(|v| match (v.sentido, v.favoravel) {
        (Sentido::Estavel, _) => sec,
        (_, true) => e.cor("metric-up"),
        (_, false) => e.cor("metric-down"),
    });
    let g_var = cartao
        .variacao
        .zip(cor_var)
        .map(|(v, c)| p.layout_no_wrap(v.texto.to_owned(), e.fonte_corpo(), c));
    let g_apoio = cartao
        .apoio
        .map(|a| p.layout_no_wrap(a.to_owned(), e.fonte_auxiliar(), sec));
    let altura_valor = g_valor.size().y;
    let linha_extra = g_var
        .as_ref()
        .map_or(0.0, |g| g.size().y)
        .max(g_apoio.as_ref().map_or(0.0, |g| g.size().y));
    let altura = inset * 2.0
        + g_rotulo.size().y
        + vao
        + altura_valor
        + vao
        + linha_extra.max(e.fonte_auxiliar().size);
    let sense = if cartao.clicavel {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(largura, altura), sense);
    let p = ui.painter().with_clip_rect(ui.clip_rect().intersect(rect));
    let raio = e.raio(3);
    if e.elevacao() {
        p.add(e.sombra_popup().as_shape(rect, raio));
    }
    p.rect_filled(rect, raio, e.cor("metric-bg"));
    let fundo_hover = cartao.clicavel && resp.hovered();
    if fundo_hover {
        p.rect_filled(rect, raio, e.cor("table-row-hover"));
    }
    p.rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
        StrokeKind::Inside,
    );
    let x = rect.left() + inset;
    let mut y = rect.top() + inset;
    p.galley(pos2(x, y), g_rotulo.clone(), sec);
    y += g_rotulo.size().y + vao;
    if cartao.carregando {
        let barra = Rect::from_min_size(pos2(x, y), vec2(rect.width() * 0.5, altura_valor * 0.8));
        p.rect_filled(barra, e.raio(1), e.cor("skeleton-bg"));
    } else {
        p.galley(pos2(x, y), g_valor.clone(), e.cor("color-text-primary"));
    }
    y += altura_valor + vao;
    let mut cx = x;
    if let (Some(v), Some(g), Some(cor)) = (cartao.variacao, g_var, cor_var)
        && !cartao.carregando
    {
        let lado = e.medidas.icone_p * 0.6;
        seta(
            ui,
            pos2(cx + lado / 2.0, y + g.size().y / 2.0),
            lado,
            v.sentido,
            cor,
        );
        cx += lado + vao;
        p.galley(pos2(cx, y), g.clone(), cor);
        cx += g.size().x + vao;
    }
    if let Some(g) = g_apoio {
        p.galley(pos2(cx, y), g, sec);
    }
    let leitor = match (cartao.variacao, cartao.carregando) {
        (_, true) => format!("{}: carregando", cartao.rotulo),
        (Some(v), _) => format!(
            "{}: {}, {}",
            cartao.rotulo,
            cartao.valor,
            if v.descricao.is_empty() {
                v.texto
            } else {
                v.descricao
            }
        ),
        (None, _) => format!("{}: {}", cartao.rotulo, cartao.valor),
    };
    resp.widget_info(|| {
        WidgetInfo::labeled(
            if cartao.clicavel {
                WidgetType::Button
            } else {
                WidgetType::Label
            },
            true,
            leitor.clone(),
        )
    });
    if cartao.clicavel {
        e.desenhar_foco(ui, &resp, raio);
    }
    resp
}

/// Forma da amostra de legenda: a forma também distingue a série, não só a cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormaDeAmostra {
    /// Quadrado (barras e áreas).
    Quadrado,
    /// Círculo (pontos).
    Circulo,
    /// Linha contínua.
    Linha,
    /// Linha tracejada.
    Tracejada,
}

/// Um item de legenda.
#[derive(Debug, Clone, Copy)]
pub struct ItemDeLegenda<'a> {
    /// Rótulo da série.
    pub rotulo: &'a str,
    /// Token de cor da série (`chart-1` a `chart-6`).
    pub cor: &'a str,
    /// Forma da amostra.
    pub forma: FormaDeAmostra,
    /// A série está visível (item desligado fica esmaecido e riscado).
    pub ativo: bool,
}

/// Legenda de gráfico: amostra e rótulo por série, em linha (quebra) ou em coluna. Com
/// `interativa`, cada item é um botão de alternar e a função devolve o clicado.
pub fn legenda(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    itens: &[ItemDeLegenda<'_>],
    vertical: bool,
    interativa: bool,
) -> Option<usize> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let mut clicado = None;
    let mut desenhar = |ui: &mut Ui| {
        for (i, it) in itens.iter().enumerate() {
            if item_da_legenda(ui, &e, id, i, it, interativa).clicked() {
                clicado = Some(i);
            }
        }
    };
    if vertical {
        ui.vertical(|ui| desenhar(ui));
    } else {
        ui.horizontal_wrapped(|ui| desenhar(ui));
    }
    clicado
}

/// Legenda contínua: barra de escala de cor de `minimo` a `maximo`, para gráficos que colorem
/// por uma variável contínua (a 4ª dimensão de um gráfico 3D, um mapa de calor). As cores são
/// tokens (`chart-1`…, semânticos), interpoladas em linha na ordem dada; com um só token, a
/// barra vai do fundo do gráfico (`color-surface-2`) até ele. `rotulo` é o nome da variável;
/// `minimo`/`maximo` já vêm formatados pelo app (unidade, casas, locale).
pub fn legenda_continua(
    ui: &mut Ui,
    rotulo: &str,
    minimo: &str,
    maximo: &str,
    cores: &[&str],
    largura: f32,
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let fonte = e.fonte_auxiliar();
    let cor_txt = e.cor("color-text-secondary");
    let altura_barra = e.medidas.icone_p * 0.6;
    let mut paradas: Vec<Color32> = cores.iter().map(|t| e.cor(t)).collect();
    if paradas.len() == 1 {
        paradas.insert(0, e.cor("color-surface-2"));
    }
    let resp = ui
        .vertical(|ui| {
            ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
            if !rotulo.is_empty() {
                ui.label(
                    egui::RichText::new(rotulo)
                        .font(fonte.clone())
                        .color(cor_txt),
                );
            }
            let (rect, _) = ui.allocate_exact_size(vec2(largura, altura_barra), Sense::hover());
            if paradas.len() >= 2 {
                let mut malha = egui::Mesh::default();
                let n = paradas.len() - 1;
                for (i, c) in paradas.iter().enumerate() {
                    let x = rect.left() + rect.width() * i as f32 / n as f32;
                    malha.colored_vertex(pos2(x, rect.top()), *c);
                    malha.colored_vertex(pos2(x, rect.bottom()), *c);
                    if i > 0 {
                        let b = (2 * i) as u32;
                        malha.add_triangle(b - 2, b - 1, b);
                        malha.add_triangle(b - 1, b + 1, b);
                    }
                }
                ui.painter().add(Shape::mesh(malha));
            }
            ui.painter().rect_stroke(
                rect,
                e.raio(1),
                Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
                StrokeKind::Inside,
            );
            ui.horizontal(|ui| {
                ui.set_width(largura);
                ui.label(
                    egui::RichText::new(minimo)
                        .font(fonte.clone())
                        .color(cor_txt),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(maximo)
                            .font(fonte.clone())
                            .color(cor_txt),
                    );
                });
            });
        })
        .response;
    let texto = format!("{rotulo}: {minimo} a {maximo}");
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &texto));
    resp
}

fn item_da_legenda(
    ui: &mut Ui,
    e: &EstiloDs,
    id: egui::Id,
    i: usize,
    it: &ItemDeLegenda<'_>,
    interativa: bool,
) -> Response {
    let lado = e.medidas.icone_p * 0.7;
    let vao = e.medidas.vao;
    let cor_txt = if it.ativo {
        e.cor("color-text-primary")
    } else {
        e.cor("color-text-disabled")
    };
    let g = ui
        .painter()
        .layout_no_wrap(it.rotulo.to_owned(), e.fonte_auxiliar(), cor_txt);
    let amostra_w = if matches!(it.forma, FormaDeAmostra::Linha | FormaDeAmostra::Tracejada) {
        lado * 1.8
    } else {
        lado
    };
    let largura = amostra_w + vao + g.size().x + vao;
    let altura = e.medidas.altura_controle.max(g.size().y);
    let sense = if interativa {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(largura, altura), sense);
    let _ = id.with(i);
    let cor = if it.ativo {
        e.cor(it.cor)
    } else {
        e.cor("color-text-disabled")
    };
    let p = ui.painter();
    if resp.hovered() && interativa {
        p.rect_filled(rect, e.raio(1), e.cor("table-row-hover"));
    }
    let c = pos2(rect.left() + amostra_w / 2.0, rect.center().y);
    match it.forma {
        FormaDeAmostra::Quadrado => {
            let r = Rect::from_center_size(c, vec2(lado, lado));
            if it.ativo {
                p.rect_filled(r, e.raio(1), cor);
            } else {
                p.rect_stroke(
                    r,
                    e.raio(1),
                    Stroke::new(e.medidas.borda, cor),
                    StrokeKind::Inside,
                );
            }
        }
        FormaDeAmostra::Circulo => {
            if it.ativo {
                p.circle_filled(c, lado / 2.0, cor);
            } else {
                p.circle_stroke(c, lado / 2.0, Stroke::new(e.medidas.borda, cor));
            }
        }
        FormaDeAmostra::Linha => {
            p.line_segment(
                [
                    pos2(c.x - amostra_w / 2.0, c.y),
                    pos2(c.x + amostra_w / 2.0, c.y),
                ],
                Stroke::new(e.medidas.largura_foco, cor),
            );
        }
        FormaDeAmostra::Tracejada => {
            let passo = amostra_w / 5.0;
            for k in [0.0_f32, 2.0, 4.0] {
                let x = c.x - amostra_w / 2.0 + k * passo;
                p.line_segment(
                    [pos2(x, c.y), pos2(x + passo, c.y)],
                    Stroke::new(e.medidas.largura_foco, cor),
                );
            }
        }
    }
    let tx = rect.left() + amostra_w + vao;
    p.galley(
        pos2(tx, rect.center().y - g.size().y / 2.0),
        g.clone(),
        cor_txt,
    );
    if !it.ativo {
        p.line_segment(
            [
                pos2(tx, rect.center().y),
                pos2(tx + g.size().x, rect.center().y),
            ],
            Stroke::new(e.medidas.borda, cor_txt),
        );
    }
    if interativa {
        resp.widget_info(|| {
            WidgetInfo::selected(WidgetType::Checkbox, true, it.ativo, it.rotulo.to_owned())
        });
        e.desenhar_foco(ui, &resp, e.raio(1));
    } else {
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, it.rotulo.to_owned()));
    }
    resp
}

/// Estado de um evento da linha do tempo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstadoDoEvento {
    /// Concluído (círculo cheio com visto).
    Concluido,
    /// Em andamento (anel com ponto).
    Atual,
    /// Pendente (anel vazio).
    Pendente,
    /// Falhou (círculo com ×).
    Erro,
    /// Requer atenção (losango).
    Aviso,
}

/// Um evento da linha do tempo.
#[derive(Debug, Clone, Copy)]
pub struct EventoDeTempo<'a> {
    /// Data (ou hora) já formatada.
    pub data: &'a str,
    /// Título.
    pub titulo: &'a str,
    /// Descrição (quebra de linha automática; vazia = sem descrição).
    pub descricao: &'a str,
    /// Estado, que escolhe o marcador (forma e cor).
    pub estado: EstadoDoEvento,
    /// Texto do estado para leitores de tela ("concluído").
    pub estado_texto: &'a str,
}

/// Linha do tempo vertical: coluna de marcadores ligados por `timeline-line`, data, título e
/// descrição. Com `interativa`, cada evento é um botão e o clicado é devolvido.
pub fn linha_do_tempo(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    eventos: &[EventoDeTempo<'_>],
    interativa: bool,
) -> Option<usize> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let coluna = e.medidas.altura_linha;
    let vao = e.medidas.vao;
    let largura = ui.available_width();
    let mut clicado = None;
    for (i, ev) in eventos.iter().enumerate() {
        let sec = e.cor("color-text-secondary");
        let p = ui.painter();
        let espaco = (largura - coluna).max(0.0);
        let g_data = p.layout(ev.data.to_owned(), e.fonte_auxiliar(), sec, espaco);
        let g_tit = p.layout(
            ev.titulo.to_owned(),
            e.fonte_corpo(),
            e.cor("color-text-primary"),
            espaco,
        );
        let g_desc = (!ev.descricao.is_empty())
            .then(|| p.layout(ev.descricao.to_owned(), e.fonte_corpo(), sec, espaco));
        let mut h = g_data.size().y + g_tit.size().y + vao * 2.0;
        if let Some(g) = &g_desc {
            h += g.size().y + vao;
        }
        h = h.max(coluna);
        let sense = if interativa {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(vec2(largura, h), sense);
        if interativa && resp.clicked() {
            clicado = Some(i);
        }
        let _ = id.with(i);
        let p = ui.painter().clone();
        if interativa && resp.hovered() {
            p.rect_filled(rect, e.raio(1), e.cor("table-row-hover"));
        }
        let cx = rect.left() + coluna / 2.0;
        let cy = rect.top() + coluna / 2.0;
        let linha = Stroke::new(e.medidas.largura_foco, e.cor("timeline-line"));
        if i > 0 {
            p.line_segment([pos2(cx, rect.top()), pos2(cx, cy)], linha);
        }
        if i + 1 < eventos.len() {
            p.line_segment([pos2(cx, cy), pos2(cx, rect.bottom())], linha);
        }
        marcador(ui, &e, pos2(cx, cy), ev.estado);
        let tx = rect.left() + coluna;
        let mut y = rect.top() + vao;
        let altura_data = g_data.size().y;
        p.galley(pos2(tx, y), g_data, sec);
        y += altura_data + 0.0;
        let altura_tit = g_tit.size().y;
        p.galley(pos2(tx, y), g_tit, e.cor("color-text-primary"));
        y += altura_tit + vao;
        if let Some(g) = g_desc {
            p.galley(pos2(tx, y), g, sec);
        }
        let leitor = format!(
            "{}, {}: {}. {}",
            ev.data, ev.estado_texto, ev.titulo, ev.descricao
        );
        resp.widget_info(|| {
            WidgetInfo::labeled(
                if interativa {
                    WidgetType::Button
                } else {
                    WidgetType::Label
                },
                true,
                leitor.clone(),
            )
        });
        if interativa {
            e.desenhar_foco(ui, &resp, e.raio(1));
        }
    }
    clicado
}

/// O marcador de um evento: a forma varia com o estado, além da cor.
fn marcador(ui: &Ui, e: &EstiloDs, c: Pos2, estado: EstadoDoEvento) {
    let r = e.medidas.icone_p * 0.5;
    let p = ui.painter();
    let fundo = e.cor("color-surface-1");
    let borda = |cor: Color32| Stroke::new(e.medidas.largura_foco, cor);
    match estado {
        EstadoDoEvento::Concluido => {
            let cor = e.cor("color-success");
            p.circle_filled(c, r, cor);
            let t = Stroke::new(e.medidas.largura_foco, fundo);
            p.line_segment(
                [pos2(c.x - r * 0.5, c.y), pos2(c.x - r * 0.1, c.y + r * 0.4)],
                t,
            );
            p.line_segment(
                [
                    pos2(c.x - r * 0.1, c.y + r * 0.4),
                    pos2(c.x + r * 0.55, c.y - r * 0.4),
                ],
                t,
            );
        }
        EstadoDoEvento::Atual => {
            let cor = e.cor("color-action-primary-bg");
            p.circle_filled(c, r, fundo);
            p.circle_stroke(c, r, borda(cor));
            p.circle_filled(c, r * 0.5, cor);
        }
        EstadoDoEvento::Pendente => {
            p.circle_filled(c, r, fundo);
            p.circle_stroke(c, r, borda(e.cor("color-neutral")));
        }
        EstadoDoEvento::Erro => {
            let cor = e.cor("color-danger");
            p.circle_filled(c, r, cor);
            let t = Stroke::new(e.medidas.largura_foco, fundo);
            let u = r * 0.4;
            p.line_segment([pos2(c.x - u, c.y - u), pos2(c.x + u, c.y + u)], t);
            p.line_segment([pos2(c.x - u, c.y + u), pos2(c.x + u, c.y - u)], t);
        }
        EstadoDoEvento::Aviso => {
            let cor = e.cor("color-warning");
            p.add(Shape::convex_polygon(
                vec![
                    pos2(c.x, c.y - r),
                    pos2(c.x + r, c.y),
                    pos2(c.x, c.y + r),
                    pos2(c.x - r, c.y),
                ],
                cor,
                Stroke::NONE,
            ));
            let _ = Align2::CENTER_CENTER;
        }
    }
}
