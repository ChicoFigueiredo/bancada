//! O acesso dos componentes aos tokens do Design System (spec §4, terceiro nível: tokens por
//! componente). Todo componente do inventário §6 pinta só com [`EstiloDs`]: nenhuma cor literal.
//!
//! ```ignore
//! let e = EstiloDs::do_contexto(ui.ctx());
//! let fundo = e.cor("button-primary-bg");
//! let altura = e.medidas.altura_controle;
//! ```
//!
//! Num tema do Design System o nome vem resolvido do próprio tema. Num tema de compatibilidade
//! (temas 1.x do app) o token de componente desce ao semântico de onde vem e o semântico cai no
//! nome legado equivalente (`color-text-primary` → `ink`), então o componente funciona com
//! qualquer tema. Fora da casca (testes, egui puro), cai nos `Visuals`.

use crate::tema::ds::{LEGADO, cor_egui};
use crate::tema::{Densidade, Medidas, TemaAtivo};
use bancada_design::{COMPONENTES, Metricas, Terminacao};
use egui::{Color32, Context, CornerRadius, FontFamily, FontId, Stroke};
use std::sync::Arc;

/// Cores, medidas e métricas da família em vigor, para os componentes.
#[derive(Debug, Clone)]
pub struct EstiloDs {
    tema: Option<Arc<TemaAtivo>>,
    visuals: egui::Visuals,
    /// Medidas na Densidade em vigor (alturas, respiros, raios, foco, borda).
    pub medidas: Medidas,
    pub densidade: Densidade,
}

impl EstiloDs {
    /// O estilo do `Context` (o Tema que a casca aplicou), ou o dos `Visuals` fora da casca.
    #[must_use]
    pub fn do_contexto(ctx: &Context) -> Self {
        let visuals = ctx.global_style().visuals.clone();
        match TemaAtivo::do_contexto(ctx) {
            Some(t) => Self {
                medidas: t.medidas,
                densidade: t.densidade,
                tema: Some(t),
                visuals,
            },
            None => {
                let tokens = crate::tema::Tokens::vazio();
                Self {
                    medidas: Medidas::de(&tokens, Densidade::Padrao),
                    densidade: Densidade::Padrao,
                    tema: None,
                    visuals,
                }
            }
        }
    }

    /// Cor de um token semântico (`color-text-primary`) ou de componente (`button-primary-bg`).
    /// Um nome desconhecido devolve magenta, para o erro aparecer na galeria e nos testes.
    #[must_use]
    pub fn cor(&self, nome: &str) -> Color32 {
        self.tentar_cor(nome).unwrap_or(Color32::MAGENTA)
    }

    /// Como [`EstiloDs::cor`], sem a reserva magenta.
    #[must_use]
    pub fn tentar_cor(&self, nome: &str) -> Option<Color32> {
        if let Some(t) = &self.tema {
            if let Some(ds) = &t.tema.ds
                && let Some(c) = ds.cor(nome)
            {
                return Some(cor_egui(c));
            }
            if let Some(c) = t.tema.cor(nome) {
                return Some(c);
            }
            let semantico = semantico_de(nome);
            if let Some(legado) = legado_de(semantico)
                && let Some(c) = t.tema.cor(legado)
            {
                return Some(c);
            }
            return reserva_sem_legado(semantico, |n| t.tema.cor(n));
        }
        self.cor_dos_visuals(semantico_de(nome))
    }

    /// A cor de um papel no egui puro (sem casca).
    fn cor_dos_visuals(&self, semantico: &str) -> Option<Color32> {
        let v = &self.visuals;
        let w = &v.widgets;
        Some(match semantico {
            "color-canvas" | "color-surface-0" => v.panel_fill,
            "color-surface-1" | "color-panel" | "color-chrome" => v.panel_fill,
            "color-popup" => v.window_fill,
            "color-surface-2" | "color-control-bg" | "color-control-readonly" => v.extreme_bg_color,
            "color-surface-3" | "color-control-hover" => w.hovered.weak_bg_fill,
            "color-surface-4" | "color-control-pressed" => w.active.weak_bg_fill,
            "color-text-primary" => v.text_color(),
            "color-text-secondary" => v.weak_text_color(),
            "color-text-disabled" => v.weak_text_color().gamma_multiply(0.6),
            "color-text-inverse" | "color-action-primary-fg" | "color-action-destructive-fg" => {
                v.panel_fill
            }
            "color-link" => v.hyperlink_color,
            "color-border-visual" => w.noninteractive.bg_stroke.color,
            "color-border-functional" => w.inactive.bg_stroke.color,
            "color-action-primary-bg"
            | "color-action-primary-bg-hover"
            | "color-action-primary-bg-pressed"
            | "color-focus"
            | "color-focus-on-busy"
            | "color-info" => v.selection.stroke.color,
            "color-selection-active" | "color-selection-inactive" => v.selection.bg_fill,
            "color-danger" | "color-action-destructive-bg" => v.error_fg_color,
            "color-warning" | "color-pending" => v.warn_fg_color,
            "color-success" => Color32::from_rgb(0x2e, 0x7d, 0x32),
            "color-neutral" => v.weak_text_color(),
            "color-scrim" => Color32::from_black_alpha(110),
            "color-shadow" => v.popup_shadow.color,
            n if n.ends_with("-subtle") => v.faint_bg_color,
            _ => return None,
        })
    }

    /// Métricas da família (fonte, pesos, traço, terminação, lado dos controles). `None` num
    /// tema de compatibilidade.
    #[must_use]
    pub fn metricas(&self) -> Option<&Metricas> {
        self.tema
            .as_ref()
            .and_then(|t| t.tema.ds.as_ref())
            .map(|d| &d.metricas)
    }

    /// A família do tema em vigor (`bancada`, `bruma`…; vazio fora da casca).
    #[must_use]
    pub fn familia(&self) -> &str {
        self.tema.as_ref().map_or("", |t| t.tema.familia.as_str())
    }

    /// O tema é claro?
    #[must_use]
    pub fn claro(&self) -> bool {
        match &self.tema {
            Some(t) => t.tema.base == crate::tema::Base::Clara,
            None => !self.visuals.dark_mode,
        }
    }

    /// Raios 1 a 4 (pequeno, médio, grande, extra).
    #[must_use]
    pub fn raio(&self, nivel: u8) -> CornerRadius {
        let m = &self.medidas;
        let px = match nivel {
            0 => 0.0,
            1 => m.raio_s,
            2 => m.raio_m,
            3 => m.raio_l,
            _ => m.raio_xl,
        };
        CornerRadius::same(px.round().clamp(0.0, 255.0) as u8)
    }

    /// Traço de borda de controle (`border-functional`, espessura da família).
    #[must_use]
    pub fn borda(&self) -> Stroke {
        Stroke::new(self.medidas.borda, self.cor("color-border-functional"))
    }

    /// Traço do anel de foco (largura da família, `color-focus`).
    #[must_use]
    pub fn anel_de_foco(&self) -> Stroke {
        Stroke::new(self.medidas.largura_foco, self.cor("color-focus"))
    }

    /// Desenha o anel de foco em volta de `rect` (afastamento da família), só com foco por
    /// teclado visível.
    pub fn desenhar_foco(&self, ui: &egui::Ui, resposta: &egui::Response, raio: CornerRadius) {
        if resposta.has_focus() {
            let r = resposta
                .rect
                .expand(self.medidas.afastamento_foco + self.medidas.largura_foco / 2.0);
            ui.painter()
                .rect_stroke(r, raio, self.anel_de_foco(), egui::StrokeKind::Middle);
        }
    }

    /// Fonte do corpo de texto.
    #[must_use]
    pub fn fonte_corpo(&self) -> FontId {
        FontId::new(
            self.metricas().map_or(14.0, |m| m.texto),
            FontFamily::Proportional,
        )
    }

    /// Fonte auxiliar (legendas, rótulos de Ribbon, ajuda de campo).
    #[must_use]
    pub fn fonte_auxiliar(&self) -> FontId {
        FontId::new(
            self.metricas().map_or(12.0, |m| m.auxiliar),
            FontFamily::Proportional,
        )
    }

    /// Fonte de título de seção/diálogo.
    #[must_use]
    pub fn fonte_titulo(&self) -> FontId {
        FontId::new(
            self.metricas().map_or(20.0, |m| m.titulo),
            FontFamily::Proportional,
        )
    }

    /// Fonte monoespaçada (código, valores tabulares).
    #[must_use]
    pub fn fonte_mono(&self) -> FontId {
        FontId::new(
            self.metricas().map_or(12.0, |m| m.auxiliar),
            FontFamily::Monospace,
        )
    }

    /// Terminação do traço da família (ícones e formas).
    #[must_use]
    pub fn terminacao(&self) -> Terminacao {
        self.metricas()
            .map_or(Terminacao::Redonda, |m| m.terminacao)
    }

    /// A família pede elevação (sombra) no cromo? Vem de `elevacao_cromo` em
    /// `design-system.json`: hoje só a Bruma; as demais usam contorno.
    #[must_use]
    pub fn elevacao(&self) -> bool {
        self.metricas().is_none_or(|m| m.elevacao_cromo)
    }

    /// Sombra de popup/menu (ou nenhuma, se a família não usa elevação).
    #[must_use]
    pub fn sombra_popup(&self) -> egui::Shadow {
        if self.elevacao() {
            egui::Shadow {
                offset: [0, 4],
                blur: 12,
                spread: 0,
                color: self.cor("color-shadow"),
            }
        } else {
            egui::Shadow::NONE
        }
    }
}

/// O semântico de onde vem um token de componente (o próprio nome se já for semântico).
#[must_use]
pub fn semantico_de(nome: &str) -> &str {
    COMPONENTES
        .iter()
        .find(|(c, _)| *c == nome)
        .map_or(nome, |(_, s)| s)
}

/// O nome legado (1.x) de um semântico, se houver.
#[must_use]
pub fn legado_de(semantico: &str) -> Option<&'static str> {
    // O primeiro par que aponta para o semântico é o canônico (`accent`, não `accent-border`).
    LEGADO
        .iter()
        .find(|(_, s)| *s == semantico)
        .map(|(l, _)| *l)
}

/// Semânticos sem par legado direto: a melhor aproximação nos tokens 1.x.
fn reserva_sem_legado(semantico: &str, cor: impl Fn(&str) -> Option<Color32>) -> Option<Color32> {
    let reserva = match semantico {
        "color-surface-0" => "surface-0",
        "color-surface-3" => "surface-3",
        "color-surface-4" => "surface-4",
        "color-popup" | "color-panel" | "color-chrome" => "surface-1",
        "color-text-inverse" => "on-accent",
        "color-action-destructive-bg" => "danger",
        "color-action-destructive-fg" => "on-accent",
        "color-control-bg" | "color-control-readonly" => "surface-2",
        "color-selection-inactive" => "surface-3",
        "color-focus-on-busy" => "focus-ring",
        "color-pending" => "warning",
        "color-pending-subtle" => "warning-subtle",
        "color-neutral" => "ink-muted",
        "color-neutral-subtle" => "surface-3",
        "color-shadow" => "scrim",
        _ => return None,
    };
    cor(reserva)
}

/// Num layout que quebra linha (`horizontal_wrapped`), passa para a linha de baixo se o que
/// resta na atual é menor que `largura`. Um campo desenhado num `vertical` não quebra sozinho:
/// ele só recebe o que sobrou da linha, e rótulo e caixa saíam espremidos ou cortados. Fora de
/// um layout que quebra linha não faz nada.
pub(crate) fn caber_na_linha(ui: &mut egui::Ui, largura: f32) {
    let layout = *ui.layout();
    if layout.is_horizontal() && layout.main_wrap && largura_visivel(ui) < largura {
        ui.end_row();
    }
}

/// A largura que ainda se vê a partir do cursor: o menor entre o espaço disponível e o que
/// resta até a borda do recorte. Dentro de áreas roláveis ou mais largas que a janela, o
/// `available_width` passa da borda visível e o campo saía cortado.
pub(crate) fn largura_visivel(ui: &egui::Ui) -> f32 {
    let ate_a_borda = ui.clip_rect().right() - ui.cursor().left();
    ui.available_width().min(ate_a_borda).max(0.0)
}

/// Roda `pintar` com a opacidade do `Ui` restaurada quando ele está desabilitado.
///
/// `Ui::disable` multiplica a opacidade do pintor por `Visuals::disabled_alpha` (0,5): os
/// widgets nativos do egui esmaecem assim. Os componentes do Design System já escolhem as cores
/// do estado desabilitado nos próprios tokens (`color-text-disabled`, `button-disabled-fg`);
/// deixar o multiplicador agir de novo daria alfa ao quadrado e apagaria o texto (no alto
/// contraste, AAA, ficava ilegível). A opacidade volta ao valor anterior ao fim, então os
/// irmãos nativos no mesmo `Ui` continuam esmaecidos.
pub(crate) fn sem_esmaecer_de_novo<R>(
    ui: &mut egui::Ui,
    pintar: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let antes = ui.opacity();
    if !ui.is_enabled() {
        ui.set_opacity(1.0);
    }
    let r = pintar(ui);
    ui.set_opacity(antes);
    r
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod testes {
    use super::*;
    use crate::tema::CatalogoDeTemas;

    fn estilo_de(cat: &CatalogoDeTemas, id: &str) -> EstiloDs {
        let ctx = Context::default();
        let t = Arc::new(TemaAtivo::novo(cat, id, Densidade::Padrao, 1.0).unwrap());
        t.aplicar(&ctx);
        EstiloDs::do_contexto(&ctx)
    }

    #[test]
    fn todo_token_de_componente_resolve_em_todo_tema() {
        let tokens = include_str!("../../dados-de-exemplo/tokens.json");
        let temas = include_str!("../../dados-de-exemplo/temas.json");
        let cat = CatalogoDeTemas::com_design_system(CatalogoDeTemas::ler(tokens, temas).unwrap());
        for t in cat.temas() {
            let e = estilo_de(&cat, &t.id);
            for (nome, _) in COMPONENTES {
                assert!(e.tentar_cor(nome).is_some(), "{} sem {nome}", t.id);
            }
            for nome in bancada_design::SEMANTICOS_OBRIGATORIOS {
                assert!(e.tentar_cor(nome).is_some(), "{} sem {nome}", t.id);
            }
        }
    }

    #[test]
    fn com_design_system_o_desabilitado_nativo_esmaece() {
        let tokens = include_str!("../../dados-de-exemplo/tokens.json");
        let temas = include_str!("../../dados-de-exemplo/temas.json");
        let cat = CatalogoDeTemas::com_design_system(CatalogoDeTemas::ler(tokens, temas).unwrap());
        for t in cat.temas() {
            let ctx = Context::default();
            let a = Arc::new(TemaAtivo::novo(&cat, &t.id, Densidade::Padrao, 1.0).unwrap());
            a.aplicar(&ctx);
            let alfa = ctx.global_style().visuals.disabled_alpha;
            assert!(
                alfa < 1.0,
                "{}: widget nativo desabilitado não esmaece",
                t.id
            );
        }
    }

    #[test]
    fn componente_do_ds_desabilitado_nao_aplica_o_alfa_duas_vezes() {
        use crate::componentes::testes::executar;
        let tokens = include_str!("../../dados-de-exemplo/tokens.json");
        let temas = include_str!("../../dados-de-exemplo/temas.json");
        let cat = CatalogoDeTemas::com_design_system(CatalogoDeTemas::ler(tokens, temas).unwrap());
        let ctx = Context::default();
        let id = cat.temas()[0].id.clone();
        Arc::new(TemaAtivo::novo(&cat, &id, Densidade::Padrao, 1.0).unwrap()).aplicar(&ctx);
        executar(&ctx, |ui| {
            ui.add_enabled_ui(false, |ui| {
                let nativo = ui.opacity();
                assert!(nativo < 1.0, "o Ui desabilitado esmaece o nativo");
                let dentro = sem_esmaecer_de_novo(ui, |ui| ui.opacity());
                assert!(
                    (dentro - 1.0).abs() < f32::EPSILON,
                    "o DS pinta sem 2o alfa"
                );
                assert!(
                    (ui.opacity() - nativo).abs() < f32::EPSILON,
                    "restaura ao sair"
                );
            });
        });
    }

    #[test]
    fn fora_da_casca_cai_nos_visuals() {
        let ctx = Context::default();
        let e = EstiloDs::do_contexto(&ctx);
        for (nome, _) in COMPONENTES {
            assert!(e.tentar_cor(nome).is_some(), "sem {nome}");
        }
    }
}
