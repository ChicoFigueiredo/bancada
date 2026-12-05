//! Régua de zoom/pan: régua horizontal com marcas, zoom por Ctrl+roda e controle `− / 100 % / +`,
//! pan por arraste. O estado é [`Vista`] (`deslocamento`, `zoom`), do app.
//!
//! O zoom da [`Vista`] é o do **conteúdo** e é independente da escala da interface
//! (`pixels_per_point`): trocar a escala da UI não muda o `zoom` nem o `deslocamento`, e as
//! marcas e rótulos mantêm o tamanho do texto da família.

use super::comum::{
    BotaoCompacto, Conteudo, FaseDoGesto, Glifo, RespostaMidia, SETAS_H, botao_compacto,
    casas_decimais, coalescer, foco_em, reter_teclas,
};
use crate::componentes::estilo::EstiloDs;
use egui::{CursorIcon, Id, Key, Modifiers, Rect, Sense, Stroke, Ui, Vec2, WidgetInfo, pos2, vec2};
use std::hash::Hash;

/// A janela de visualização de um conteúdo linear: o que está na borda esquerda e o aumento.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vista {
    /// Posição do conteúdo (na unidade do app: segundos, compassos, pontos) na borda esquerda.
    pub deslocamento: f32,
    /// Fator de aumento do conteúdo; `1.0` é 100 %.
    pub zoom: f32,
}

impl Default for Vista {
    fn default() -> Self {
        Self {
            deslocamento: 0.0,
            zoom: 1.0,
        }
    }
}

impl Vista {
    /// Pontos (px lógicos da UI) por unidade do conteúdo, dada a base a 100 %.
    #[must_use]
    pub fn escala(&self, base: f32) -> f32 {
        base * self.zoom
    }

    /// Posição horizontal, a partir da borda esquerda da área, de uma posição do conteúdo.
    #[must_use]
    pub fn para_tela(&self, unidade: f32, base: f32) -> f32 {
        (unidade - self.deslocamento) * self.escala(base)
    }

    /// Posição do conteúdo sob um ponto `x` da área (a partir da borda esquerda).
    #[must_use]
    pub fn para_unidade(&self, x: f32, base: f32) -> f32 {
        x / self.escala(base) + self.deslocamento
    }

    /// Muda o zoom mantendo fixo o que está sob `ancora_x` (a partir da borda esquerda). O novo
    /// zoom fica entre `minimo` e `maximo`.
    #[must_use]
    pub fn com_zoom_em(
        self,
        ancora_x: f32,
        novo: f32,
        base: f32,
        minimo: f32,
        maximo: f32,
    ) -> Self {
        let zoom = novo.clamp(minimo, maximo);
        let sob = self.para_unidade(ancora_x, base);
        Self {
            deslocamento: sob - ancora_x / (base * zoom),
            zoom,
        }
    }

    /// O zoom em porcentagem inteira (125 para 1,25).
    #[must_use]
    pub fn percentual(&self) -> u32 {
        (self.zoom * 100.0).round().max(0.0) as u32
    }
}

/// [`Vista`] de duas dimensões, para o [`canvas`](super::canvas): deslocamento em x e y.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vista2D {
    /// Posição do conteúdo no canto superior esquerdo.
    pub deslocamento: Vec2,
    /// Fator de aumento; `1.0` é 100 %.
    pub zoom: f32,
}

impl Default for Vista2D {
    fn default() -> Self {
        Self {
            deslocamento: Vec2::ZERO,
            zoom: 1.0,
        }
    }
}

impl Vista2D {
    /// A parte horizontal, para dirigir uma [`regua_de_zoom`].
    #[must_use]
    pub fn horizontal(&self) -> Vista {
        Vista {
            deslocamento: self.deslocamento.x,
            zoom: self.zoom,
        }
    }

    /// Aplica uma [`Vista`] horizontal (mantém o deslocamento vertical).
    #[must_use]
    pub fn com_horizontal(self, v: Vista) -> Self {
        Self {
            deslocamento: vec2(v.deslocamento, self.deslocamento.y),
            zoom: v.zoom,
        }
    }
}

/// Configuração da régua.
#[derive(Debug, Clone, Copy)]
pub struct ConfigRegua<'a> {
    /// Pontos por unidade do conteúdo a 100 % (a "base" da vista).
    pub base: f32,
    /// Sufixo das marcas ("s", "px"); vazio para nenhum.
    pub unidade: &'a str,
    /// Menor zoom aceito.
    pub zoom_min: f32,
    /// Maior zoom aceito.
    pub zoom_max: f32,
    /// Fator de cada clique em `−`/`+` e de cada `+`/`-` do teclado.
    pub passo_zoom: f32,
    /// Extensão do conteúdo (início, fim), para o pan não passar dos extremos.
    pub limites: Option<(f32, f32)>,
}

impl Default for ConfigRegua<'_> {
    fn default() -> Self {
        Self {
            base: 40.0,
            unidade: "",
            zoom_min: 0.1,
            zoom_max: 16.0,
            passo_zoom: 1.25,
            limites: None,
        }
    }
}

/// Textos da régua (vêm do chamador, i18n).
#[derive(Debug, Clone, Copy)]
pub struct RotulosRegua<'a> {
    /// Nome da régua ("Régua de zoom").
    pub regua: &'a str,
    /// Nome do botão `−` ("Reduzir zoom").
    pub reduzir: &'a str,
    /// Nome do botão `+` ("Ampliar zoom").
    pub ampliar: &'a str,
    /// Nome do botão do valor ("Voltar a 100 %").
    pub redefinir: &'a str,
}

impl RotulosRegua<'static> {
    /// Textos em português do Brasil.
    pub const PT_BR: Self = Self {
        regua: "Régua de zoom",
        reduzir: "Reduzir zoom",
        ampliar: "Ampliar zoom",
        redefinir: "Voltar a 100 %",
    };
}

/// O que a régua devolve. Um gesto contínuo (arraste, roda) dá vários `Alterando` e um só
/// `Concluido`, com a vista de antes do gesto: é o que o app empilha no desfazer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventoRegua {
    /// O gesto continua; `vista` já está aplicada.
    Alterando {
        /// A vista deste quadro.
        vista: Vista,
    },
    /// O passo terminou (clique, tecla ou fim do gesto): um item de desfazer.
    Concluido {
        /// A vista antes do passo.
        antes: Vista,
        /// A vista depois.
        depois: Vista,
    },
}

/// A régua com seus controles. Desenha `[régua][−][100 %][+]` na largura disponível.
pub fn regua_de_zoom(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    vista: &mut Vista,
    cfg: &ConfigRegua<'_>,
    rotulos: &RotulosRegua<'_>,
) -> RespostaMidia<EventoRegua> {
    regua_de_zoom_com_rotulos(ui, id_salt, vista, cfg, rotulos, &|u, casas| {
        if cfg.unidade.is_empty() {
            format!("{u:.casas$}")
        } else {
            format!("{u:.casas$} {}", cfg.unidade)
        }
    })
}

/// Como [`regua_de_zoom`], com o texto de cada marca maior escrito pelo app:
/// `rotulo(valor_na_unidade, casas_decimais_sugeridas)`. Serve para escalas que não são a
/// unidade linear do conteúdo, como porcentagem (`|u, _| format!("{:.0} %", u * 100.0)`),
/// tempo em mm:ss ou notas musicais.
pub fn regua_de_zoom_com_rotulos(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    vista: &mut Vista,
    cfg: &ConfigRegua<'_>,
    rotulos: &RotulosRegua<'_>,
    rotulo: &dyn Fn(f64, usize) -> String,
) -> RespostaMidia<EventoRegua> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let inicial = *vista;
    let mut discreto = false;
    let mut resp_regua = None;
    let mut continuo = false;
    let mut gesto_acabou = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = e.medidas.vao;
        let largura_controles = 3.0 * e.medidas.altura_controle * 1.6 + 2.0 * e.medidas.vao;
        let largura =
            (ui.available_width() - largura_controles).max(e.medidas.altura_controle * 3.0);
        let (_, rect) = ui.allocate_space(vec2(largura, e.medidas.altura_controle));
        let resp = ui.interact(rect, id, Sense::click_and_drag());
        resp.widget_info(|| WidgetInfo::slider(true, f64::from(vista.percentual()), rotulos.regua));
        // Pan por arraste.
        if resp.dragged() {
            vista.deslocamento -= resp.drag_delta().x / vista.escala(cfg.base);
            continuo = true;
        }
        gesto_acabou |= resp.drag_stopped();
        if resp.hovered() {
            ui.ctx().set_cursor_icon(if resp.dragged() {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }
        // Ctrl+roda: zoom ancorado no ponteiro.
        if let Some(p) = resp.hover_pos() {
            let fator = ui.input(|i| i.zoom_delta());
            if (fator - 1.0).abs() > f32::EPSILON {
                *vista = vista.com_zoom_em(
                    p.x - rect.left(),
                    vista.zoom * fator,
                    cfg.base,
                    cfg.zoom_min,
                    cfg.zoom_max,
                );
                continuo = true;
            }
        }
        reter_teclas(ui, id, SETAS_H);
        discreto |= teclas(ui, &resp, vista, cfg, rect.width());
        resp_regua = Some((resp, rect));
        discreto |= controles(ui, &e, id, vista, cfg, rotulos, rect.width());
    });
    let (resp, rect) = resp_regua.expect("a régua sempre é alocada");

    if let Some((a, b)) = cfg.limites {
        let visivel = rect.width() / vista.escala(cfg.base);
        let max = (b - visivel).max(a);
        vista.deslocamento = vista.deslocamento.clamp(a, max);
    }
    vista.zoom = vista.zoom.clamp(cfg.zoom_min, cfg.zoom_max);

    if ui.is_rect_visible(rect) {
        pintar(ui, &e, &resp, rect, vista, cfg, rotulo);
    }

    // Eventos: gestos contínuos coalescem num passo de desfazer.
    let evento = coalescer(
        ui,
        id.with("antes"),
        inicial,
        *vista,
        (continuo, discreto, gesto_acabou, resp.dragged()),
    )
    .map(|(antes, fase)| match fase {
        FaseDoGesto::Andamento => EventoRegua::Alterando { vista: *vista },
        FaseDoGesto::Concluido => EventoRegua::Concluido {
            antes,
            depois: *vista,
        },
    });
    let mut resp = resp;
    if evento.is_some() {
        resp.mark_changed();
    }
    RespostaMidia::nova(resp, evento)
}

/// Teclado da régua em foco: ← → panoramam, `+`/`-` ampliam/reduzem, `0` volta a 100 %.
fn teclas(
    ui: &Ui,
    resp: &egui::Response,
    v: &mut Vista,
    cfg: &ConfigRegua<'_>,
    largura: f32,
) -> bool {
    if !resp.has_focus() {
        return false;
    }
    let antes = *v;
    let passo_pan = largura * 0.1 / v.escala(cfg.base);
    let ancora = largura / 2.0;
    ui.input_mut(|i| {
        let tecla = |i: &mut egui::InputState, k: Key| {
            i.consume_key(Modifiers::NONE, k) | i.consume_key(Modifiers::COMMAND, k)
        };
        if i.consume_key(Modifiers::SHIFT, Key::ArrowRight) {
            v.deslocamento += passo_pan * 5.0;
        } else if tecla(i, Key::ArrowRight) {
            v.deslocamento += passo_pan;
        }
        if i.consume_key(Modifiers::SHIFT, Key::ArrowLeft) {
            v.deslocamento -= passo_pan * 5.0;
        } else if tecla(i, Key::ArrowLeft) {
            v.deslocamento -= passo_pan;
        }
        if tecla(i, Key::Plus) || tecla(i, Key::Equals) {
            *v = v.com_zoom_em(
                ancora,
                v.zoom * cfg.passo_zoom,
                cfg.base,
                cfg.zoom_min,
                cfg.zoom_max,
            );
        }
        if tecla(i, Key::Minus) {
            *v = v.com_zoom_em(
                ancora,
                v.zoom / cfg.passo_zoom,
                cfg.base,
                cfg.zoom_min,
                cfg.zoom_max,
            );
        }
        if tecla(i, Key::Num0) {
            *v = v.com_zoom_em(ancora, 1.0, cfg.base, cfg.zoom_min, cfg.zoom_max);
        }
        if tecla(i, Key::Home) {
            v.deslocamento = cfg.limites.map_or(0.0, |l| l.0);
        }
    });
    *v != antes
}

/// `[−] [100 %] [+]`.
fn controles(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    v: &mut Vista,
    cfg: &ConfigRegua<'_>,
    r: &RotulosRegua<'_>,
    largura_regua: f32,
) -> bool {
    let mut discreto = false;
    let ancora = largura_regua / 2.0;
    let menos = botao_compacto(
        ui,
        e,
        (id, "menos"),
        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Menos), r.reduzir)
            .habilitado(v.zoom > cfg.zoom_min + f32::EPSILON, Some("Zoom mínimo")),
    );
    if menos.clicked() {
        *v = v.com_zoom_em(
            ancora,
            v.zoom / cfg.passo_zoom,
            cfg.base,
            cfg.zoom_min,
            cfg.zoom_max,
        );
        discreto = true;
    }
    let texto = format!("{} %", v.percentual());
    let rotulo = format!("{} ({texto})", r.redefinir);
    let cem = botao_compacto(
        ui,
        e,
        (id, "cem"),
        BotaoCompacto::novo(Conteudo::Mono(&texto), &rotulo),
    );
    if cem.clicked() {
        *v = v.com_zoom_em(ancora, 1.0, cfg.base, cfg.zoom_min, cfg.zoom_max);
        discreto = true;
    }
    let mais = botao_compacto(
        ui,
        e,
        (id, "mais"),
        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Mais), r.ampliar)
            .habilitado(v.zoom < cfg.zoom_max - f32::EPSILON, Some("Zoom máximo")),
    );
    if mais.clicked() {
        *v = v.com_zoom_em(
            ancora,
            v.zoom * cfg.passo_zoom,
            cfg.base,
            cfg.zoom_min,
            cfg.zoom_max,
        );
        discreto = true;
    }
    discreto
}

/// Passo "redondo" (1, 2 ou 5 × 10ⁿ) que não é menor que `minimo`, e quantas subdivisões leva.
pub(crate) fn passo_redondo(minimo: f64) -> (f64, u32) {
    let minimo = minimo.max(1e-9);
    let pot = 10f64.powf(minimo.log10().floor());
    for (m, sub) in [(1.0, 5), (2.0, 4), (5.0, 5), (10.0, 5)] {
        if m * pot >= minimo * (1.0 - 1e-9) {
            return (m * pot, sub);
        }
    }
    (10.0 * pot, 5)
}

fn pintar(
    ui: &Ui,
    e: &EstiloDs,
    resp: &egui::Response,
    rect: Rect,
    v: &Vista,
    cfg: &ConfigRegua<'_>,
    rotulo: &dyn Fn(f64, usize) -> String,
) {
    let raio = e.raio(2);
    ui.painter().rect_filled(rect, raio, e.cor("ruler-bg"));
    let p = ui.painter().with_clip_rect(rect);
    let escala = f64::from(v.escala(cfg.base));
    let inicio = f64::from(v.deslocamento);
    let fim = inicio + f64::from(rect.width()) / escala;
    let (passo, sub) = passo_redondo(f64::from(e.medidas.altura_controle) * 2.5 / escala);
    let menor = passo / f64::from(sub);
    let tique = Stroke::new(e.medidas.borda, e.cor("ruler-tick"));
    let casas = casas_decimais(passo);
    let mut k = (inicio / menor).floor() as i64;
    let fundo = rect.bottom();
    while (k as f64) * menor <= fim {
        let u = k as f64 * menor;
        let x = rect.left() + ((u - inicio) * escala) as f32;
        let maior = k % i64::from(sub) == 0;
        let altura = if maior { 0.55 } else { 0.28 } * rect.height();
        p.line_segment([pos2(x, fundo), pos2(x, fundo - altura)], tique);
        if maior {
            let t = rotulo(u, casas);
            p.text(
                pos2(
                    x + e.medidas.borda * 3.0,
                    rect.top() + e.medidas.borda * 2.0,
                ),
                egui::Align2::LEFT_TOP,
                t,
                e.fonte_mono(),
                e.cor("ruler-tick"),
            );
        }
        k += 1;
    }
    ui.painter().rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
        egui::StrokeKind::Inside,
    );
    if resp.has_focus() {
        foco_em(ui, e, rect, raio);
    }
}
