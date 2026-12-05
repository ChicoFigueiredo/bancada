//! Peças comuns da família `midia`: a resposta com evento, os glifos desenhados à mão (símbolos
//! de mídia preservam o desenho em qualquer tema) e o botão compacto de ícone ou texto.

use crate::componentes::estilo::EstiloDs;
use egui::{
    Color32, Id, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, WidgetInfo, WidgetType,
    pos2, vec2,
};
use std::hash::Hash;

/// O que um componente da família devolve: a [`Response`] do conjunto e, quando algo mudou neste
/// quadro, o evento atômico que o app aplica (e empilha no desfazer).
#[derive(Debug, Clone)]
pub struct RespostaMidia<E> {
    /// A resposta do conjunto (foco, hover, `changed()`).
    pub resposta: Response,
    /// O evento deste quadro, se houve.
    pub evento: Option<E>,
}

impl<E> RespostaMidia<E> {
    pub(crate) fn nova(resposta: Response, evento: Option<E>) -> Self {
        Self { resposta, evento }
    }
}

/// Fase de um gesto contínuo (arraste, scrub). O desfazer empilha só o [`Concluido`](Self::Concluido).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaseDoGesto {
    /// O gesto continua: o app mostra o resultado parcial, sem empilhar.
    Andamento,
    /// O gesto terminou: um passo único de desfazer.
    Concluido,
}

/// Símbolos desenhados com formas (não dependem de fonte nem de catálogo de ícones).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glifo {
    /// Triângulo de tocar/executar.
    Tocar,
    /// Duas barras.
    Pausar,
    /// Quadrado.
    Parar,
    /// Círculo cheio.
    Gravar,
    /// Barra e triângulo para a esquerda.
    Inicio,
    /// Setas em laço.
    Repetir,
    /// Sinal de mais.
    Mais,
    /// Sinal de menos.
    Menos,
    /// Olho aberto.
    Olho,
    /// Olho riscado.
    Oculto,
    /// Cadeado fechado.
    Cadeado,
    /// Cadeado aberto.
    CadeadoAberto,
    /// Divisa para cima.
    Cima,
    /// Divisa para baixo.
    Baixo,
    /// Dois retângulos sobrepostos.
    Duplicar,
    /// Cruz (excluir, fechar).
    Fechar,
    /// Grade de linhas.
    Grade,
    /// Grade com um ponto de encaixe.
    Encaixe,
}

/// Desenha um glifo centrado em `c`, em um quadrado de `lado`.
pub(crate) fn desenhar_glifo(p: &Painter, g: Glifo, c: Pos2, lado: f32, cor: Color32, traco: f32) {
    let h = lado * 0.5 * 0.8;
    let t = Stroke::new(traco, cor);
    let cheio = |pts: Vec<Pos2>| p.add(Shape::convex_polygon(pts, cor, Stroke::NONE));
    let seg = |a: Pos2, b: Pos2| {
        p.line_segment([a, b], t);
    };
    match g {
        Glifo::Tocar => {
            cheio(vec![
                pos2(c.x - h * 0.6, c.y - h),
                pos2(c.x - h * 0.6, c.y + h),
                pos2(c.x + h * 0.9, c.y),
            ]);
        }
        Glifo::Pausar => {
            let l = h * 0.55;
            for dx in [-h * 0.55, h * 0.55] {
                p.rect_filled(
                    Rect::from_center_size(pos2(c.x + dx, c.y), vec2(l, h * 2.0)),
                    0.0,
                    cor,
                );
            }
        }
        Glifo::Parar => {
            p.rect_filled(Rect::from_center_size(c, vec2(h * 1.6, h * 1.6)), 0.0, cor);
        }
        Glifo::Gravar => {
            p.circle_filled(c, h * 0.85, cor);
        }
        Glifo::Inicio => {
            p.rect_filled(
                Rect::from_center_size(pos2(c.x - h * 0.8, c.y), vec2(h * 0.3, h * 2.0)),
                0.0,
                cor,
            );
            cheio(vec![
                pos2(c.x + h * 0.9, c.y - h),
                pos2(c.x + h * 0.9, c.y + h),
                pos2(c.x - h * 0.45, c.y),
            ]);
        }
        Glifo::Repetir => desenhar_laco(p, c, h, cor, t),
        Glifo::Mais => {
            seg(pos2(c.x - h, c.y), pos2(c.x + h, c.y));
            seg(pos2(c.x, c.y - h), pos2(c.x, c.y + h));
        }
        Glifo::Menos => seg(pos2(c.x - h, c.y), pos2(c.x + h, c.y)),
        Glifo::Olho | Glifo::Oculto => {
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let x = -1.0 + 2.0 * i as f32 / 16.0;
                    pos2(c.x + x * h, c.y - 0.6 * h * (1.0 - x * x))
                })
                .collect();
            p.add(Shape::line(pts, t));
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let x = -1.0 + 2.0 * i as f32 / 16.0;
                    pos2(c.x + x * h, c.y + 0.6 * h * (1.0 - x * x))
                })
                .collect();
            p.add(Shape::line(pts, t));
            p.circle_filled(c, h * 0.28, cor);
            if g == Glifo::Oculto {
                seg(pos2(c.x - h, c.y + h * 0.9), pos2(c.x + h, c.y - h * 0.9));
            }
        }
        Glifo::Cadeado | Glifo::CadeadoAberto => {
            let corpo = Rect::from_center_size(pos2(c.x, c.y + h * 0.35), vec2(h * 1.6, h * 1.1));
            p.rect_filled(corpo, 1.0, cor);
            let dx = if g == Glifo::CadeadoAberto {
                h * 0.5
            } else {
                0.0
            };
            let y0 = corpo.top();
            let arco: Vec<Pos2> = (0..=10)
                .map(|i| {
                    let a = std::f32::consts::PI * i as f32 / 10.0;
                    pos2(c.x + dx - h * 0.5 * a.cos(), y0 - h * 0.5 * a.sin())
                })
                .collect();
            p.add(Shape::line(arco, t));
            seg(
                pos2(c.x + dx - h * 0.5, y0),
                pos2(c.x + dx - h * 0.5, y0 + h * 0.2),
            );
            if g == Glifo::Cadeado {
                seg(pos2(c.x + h * 0.5, y0), pos2(c.x + h * 0.5, y0 + h * 0.2));
            }
        }
        Glifo::Cima => {
            seg(pos2(c.x - h * 0.8, c.y + h * 0.4), pos2(c.x, c.y - h * 0.4));
            seg(pos2(c.x, c.y - h * 0.4), pos2(c.x + h * 0.8, c.y + h * 0.4));
        }
        Glifo::Baixo => {
            seg(pos2(c.x - h * 0.8, c.y - h * 0.4), pos2(c.x, c.y + h * 0.4));
            seg(pos2(c.x, c.y + h * 0.4), pos2(c.x + h * 0.8, c.y - h * 0.4));
        }
        Glifo::Duplicar => {
            let a =
                Rect::from_center_size(pos2(c.x - h * 0.2, c.y - h * 0.2), vec2(h * 1.3, h * 1.3));
            let b = a.translate(vec2(h * 0.55, h * 0.55));
            p.rect_stroke(a, 1.0, t, egui::StrokeKind::Middle);
            p.rect_stroke(b, 1.0, t, egui::StrokeKind::Middle);
        }
        Glifo::Fechar => {
            seg(
                pos2(c.x - h * 0.7, c.y - h * 0.7),
                pos2(c.x + h * 0.7, c.y + h * 0.7),
            );
            seg(
                pos2(c.x - h * 0.7, c.y + h * 0.7),
                pos2(c.x + h * 0.7, c.y - h * 0.7),
            );
        }
        Glifo::Grade | Glifo::Encaixe => {
            for k in [-1.0_f32 / 3.0, 1.0 / 3.0] {
                seg(
                    pos2(c.x + k * h * 2.0, c.y - h),
                    pos2(c.x + k * h * 2.0, c.y + h),
                );
                seg(
                    pos2(c.x - h, c.y + k * h * 2.0),
                    pos2(c.x + h, c.y + k * h * 2.0),
                );
            }
            if g == Glifo::Encaixe {
                p.circle_filled(pos2(c.x + h / 1.5, c.y + h / 1.5), h * 0.3, cor);
            }
        }
    }
}

/// O laço do glifo de repetir: um arco quase completo com uma ponta de seta.
fn desenhar_laco(p: &Painter, c: Pos2, h: f32, cor: Color32, t: Stroke) {
    use std::f32::consts::PI;
    let r = h * 0.8;
    let (a0, a1) = (0.35 * PI, 2.0 * PI - 0.05 * PI);
    let pts: Vec<Pos2> = (0..=18)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / 18.0;
            pos2(c.x + r * a.cos(), c.y - r * a.sin())
        })
        .collect();
    let fim = pts[pts.len() - 1];
    p.add(Shape::line(pts, t));
    p.add(Shape::convex_polygon(
        vec![
            pos2(fim.x - h * 0.45, fim.y - h * 0.15),
            pos2(fim.x + h * 0.45, fim.y - h * 0.15),
            pos2(fim.x, fim.y + h * 0.5),
        ],
        cor,
        Stroke::NONE,
    ));
}

/// Conteúdo de um botão compacto.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Conteudo<'a> {
    Glifo(Glifo),
    /// Texto monoespaçado (valores, "100 %").
    Mono(&'a str),
}

/// Aparência e estado de um botão compacto.
#[derive(Debug, Clone, Copy)]
pub(crate) struct BotaoCompacto<'a> {
    pub conteudo: Conteudo<'a>,
    /// Nome acessível (e dica).
    pub rotulo: &'a str,
    /// Aperta/seleciona (toggle ligado).
    pub selecionado: bool,
    pub habilitado: bool,
    /// Por que está desabilitado (dica e descrição acessível).
    pub motivo: Option<&'a str>,
    /// Cor de destaque do glifo (gravar usa `color-danger`).
    pub tom_perigo: bool,
}

impl<'a> BotaoCompacto<'a> {
    pub(crate) fn novo(conteudo: Conteudo<'a>, rotulo: &'a str) -> Self {
        Self {
            conteudo,
            rotulo,
            selecionado: false,
            habilitado: true,
            motivo: None,
            tom_perigo: false,
        }
    }
    pub(crate) fn selecionado(mut self, v: bool) -> Self {
        self.selecionado = v;
        self
    }
    pub(crate) fn habilitado(mut self, v: bool, motivo: Option<&'a str>) -> Self {
        self.habilitado = v;
        self.motivo = motivo;
        self
    }
    pub(crate) fn perigo(mut self, v: bool) -> Self {
        self.tom_perigo = v;
        self
    }
}

/// Botão quadrado (ou da largura do texto) na altura de controle. Desabilitado continua
/// focável, para o motivo ser lido por quem navega por teclado, mas não dispara `clicked()`.
pub(crate) fn botao_compacto(
    ui: &mut Ui,
    e: &EstiloDs,
    id_salt: impl Hash + std::fmt::Debug,
    b: BotaoCompacto<'_>,
) -> Response {
    let lado = e.medidas.altura_controle;
    let cor_texto = if b.habilitado {
        e.cor("button-fg")
    } else {
        e.cor("button-disabled-fg")
    };
    let galley = match b.conteudo {
        Conteudo::Mono(t) => Some(ui.painter().layout_no_wrap(
            t.to_owned(),
            e.fonte_mono(),
            cor_texto,
        )),
        Conteudo::Glifo(_) => None,
    };
    let largura = galley.as_ref().map_or(lado, |g| {
        (g.size().x + 2.0 * e.medidas.respiro_controle).max(lado)
    });
    let (_, rect) = ui.allocate_space(vec2(largura, lado));
    let sense = if b.habilitado {
        Sense::click()
    } else {
        Sense::focusable_noninteractive()
    };
    let id: Id = ui.id().with(id_salt);
    let resp = ui.interact(rect, id, sense);
    let nome = match (b.habilitado, b.motivo) {
        (false, Some(m)) => format!("{} ({m})", b.rotulo),
        _ => b.rotulo.to_owned(),
    };
    resp.widget_info(|| {
        if b.selecionado || matches!(b.conteudo, Conteudo::Glifo(Glifo::Grade | Glifo::Encaixe)) {
            WidgetInfo::selected(WidgetType::Button, b.habilitado, b.selecionado, &nome)
        } else {
            WidgetInfo::labeled(WidgetType::Button, b.habilitado, &nome)
        }
    });
    if ui.is_rect_visible(rect) {
        let raio = e.raio(2);
        let fundo = if !b.habilitado {
            Color32::TRANSPARENT
        } else if resp.is_pointer_button_down_on() {
            e.cor("button-quiet-pressed")
        } else if b.selecionado {
            e.cor("button-selected-bg")
        } else if resp.hovered() {
            e.cor("button-quiet-hover")
        } else {
            Color32::TRANSPARENT
        };
        ui.painter().rect_filled(rect, raio, fundo);
        if b.selecionado && b.habilitado {
            ui.painter().rect_stroke(
                rect,
                raio,
                Stroke::new(e.medidas.borda, e.cor("button-selected-border")),
                egui::StrokeKind::Inside,
            );
        }
        match (b.conteudo, galley) {
            (Conteudo::Glifo(g), _) => {
                let cor = if !b.habilitado {
                    cor_texto
                } else if b.tom_perigo {
                    e.cor("color-danger")
                } else {
                    cor_texto
                };
                let traco = e.metricas().map_or(1.5, |m| m.traco_icone);
                desenhar_glifo(
                    ui.painter(),
                    g,
                    rect.center(),
                    e.medidas.icone_p,
                    cor,
                    traco,
                );
            }
            (_, Some(galley)) => {
                let pos = rect.center() - galley.size() / 2.0;
                ui.painter().galley(pos, galley, cor_texto);
            }
            _ => {}
        }
        e.desenhar_foco(ui, &resp, raio);
    }
    let dica = if b.habilitado { b.rotulo } else { &nome };
    resp.on_hover_text(dica)
}

/// Quantas casas do passo cabem em `valor` (para formatar marcas de régua sem ruído).
pub(crate) fn casas_decimais(passo: f64) -> usize {
    if passo >= 1.0 {
        0
    } else {
        (-passo.log10().floor()).clamp(0.0, 6.0) as usize
    }
}

/// O anel de foco em volta de `rect` (como [`EstiloDs::desenhar_foco`], para áreas que não são
/// o retângulo da resposta: o segmento ativo, a célula ativa).
pub(crate) fn foco_em(ui: &Ui, e: &EstiloDs, rect: Rect, raio: egui::CornerRadius) {
    let r = rect.expand(e.medidas.afastamento_foco + e.medidas.largura_foco / 2.0);
    ui.painter()
        .rect_stroke(r, raio, e.anel_de_foco(), egui::StrokeKind::Middle);
}

/// Diz ao egui quais teclas o widget em foco trata sozinho (senão Tab, setas e Esc movem ou
/// tiram o foco antes de o componente vê-las). Chamar a cada quadro, com o widget em foco.
pub(crate) fn reter_teclas(ui: &Ui, id: Id, filtro: egui::EventFilter) {
    if ui.memory(|m| m.has_focus(id)) {
        ui.memory_mut(|m| m.set_focus_lock_filter(id, filtro));
    }
}

/// Filtro com as setas (as duas direções), Tab e Esc tratados pelo widget.
pub(crate) const TUDO: egui::EventFilter = egui::EventFilter {
    tab: true,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};

/// Filtro só com as setas horizontais.
pub(crate) const SETAS_H: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: false,
    escape: false,
};

/// Filtro com as duas direções de setas.
pub(crate) const SETAS: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: false,
};

/// Gesto em curso: o valor de antes do gesto, guardado entre quadros.
#[derive(Debug, Clone, Copy)]
struct Antes<T>(T);

/// Coalesce gestos contínuos num único passo de desfazer. Devolve o valor de antes do gesto e
/// a fase: `Andamento` enquanto o gesto muda `atual`, `Concluido` uma vez no fim (ou na hora,
/// para passos discretos: clique, tecla).
///
/// - `continuo`: este quadro mudou o valor por um gesto (arraste, roda).
/// - `discreto`: este quadro mudou o valor por um passo único.
/// - `terminou`: o gesto acabou neste quadro (soltou o botão).
/// - `em_gesto`: o ponteiro ainda está arrastando.
pub(crate) fn coalescer<T: Copy + PartialEq + Send + Sync + 'static>(
    ui: &Ui,
    id: Id,
    inicial: T,
    atual: T,
    (continuo, discreto, terminou, em_gesto): (bool, bool, bool, bool),
) -> Option<(T, FaseDoGesto)> {
    let pendente: Option<Antes<T>> = ui.data(|d| d.get_temp(id));
    if discreto && atual != inicial {
        ui.data_mut(|d| d.remove::<Antes<T>>(id));
        return Some((pendente.map_or(inicial, |p| p.0), FaseDoGesto::Concluido));
    }
    if continuo && atual != inicial {
        let antes = pendente.map_or(inicial, |p| p.0);
        if pendente.is_none() {
            ui.data_mut(|d| d.insert_temp(id, Antes(inicial)));
        }
        if !em_gesto {
            // Roda: o passo fecha quando ela parar; precisa de mais um quadro.
            ui.ctx().request_repaint();
        }
        return Some((antes, FaseDoGesto::Andamento));
    }
    if let Some(Antes(antes)) = pendente
        && (terminou || (!continuo && !em_gesto))
    {
        ui.data_mut(|d| d.remove::<Antes<T>>(id));
        return Some((antes, FaseDoGesto::Concluido));
    }
    None
}

/// Filtro com as duas direções de setas e Esc (o campo de edição do notebook).
pub(crate) const SETAS_ESC: egui::EventFilter = egui::EventFilter {
    tab: false,
    horizontal_arrows: true,
    vertical_arrows: true,
    escape: true,
};
