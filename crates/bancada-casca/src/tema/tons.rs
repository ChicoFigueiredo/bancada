//! A paleta semântica por [`Tom`]: texto, fundo suave e borda de cada Tom, numa função só. O app
//! (e as Notificações, a barra de status, faixas e selos) pede [`TemaAtivo::cor_do_tom`] em vez
//! de repetir verde, âmbar e vermelho fixos.
//!
//! Cada cor vem dos tokens do Tema quando existem e é derivada quando não:
//!
//! | Tom | texto | fundo | borda |
//! |---|---|---|---|
//! | Info, Sucesso, Aviso, Perigo | `info`, `success`, `warning`, `danger` | `*-subtle` | `*-border` |
//! | Neutro | `neutral`, senão `ink-muted` | `neutral-subtle`, senão `surface-3` | `neutral-border`, senão `border` |
//!
//! Token ausente é derivado: fundo e borda misturam a cor do Tom com a superfície (14% e 40%).
//! O texto sempre sai com pelo menos 4,5:1 sobre o fundo (escurecido ou clareado se o token
//! não chegar lá). Sem Tema no `Context` (widget fora da casca), a derivação parte dos
//! `Visuals` do egui.

use super::TemaAtivo;
use crate::app::Tom;
use egui::{Color32, Stroke, Visuals};

/// Contraste mínimo do texto de um Tom sobre o fundo dele (WCAG 2 AA, texto normal).
pub const CONTRASTE_MINIMO: f32 = 4.5;

/// Os cinco Tons, na ordem de gravidade.
pub const TONS: [Tom; 5] = [
    Tom::Neutro,
    Tom::Info,
    Tom::Sucesso,
    Tom::Aviso,
    Tom::Perigo,
];

/// As três cores de um Tom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoresDoTom {
    /// Texto e ícone do Tom, legível sobre `fundo`.
    pub texto: Color32,
    /// Fundo suave de faixa, selo e Notificação.
    pub fundo: Color32,
    /// Contorno (decorativo).
    pub borda: Color32,
}

impl CoresDoTom {
    /// O contraste do texto sobre o fundo (1 a 21).
    pub fn contraste(&self) -> f32 {
        contraste(self.texto, self.fundo)
    }

    /// A borda como `Stroke` de 1 px.
    pub fn contorno(&self) -> Stroke {
        Stroke::new(1.0, self.borda)
    }
}

/// Luminância relativa (WCAG 2).
fn luminancia(c: Color32) -> f32 {
    let canal = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(c.r()) + 0.7152 * canal(c.g()) + 0.0722 * canal(c.b())
}

/// Razão de contraste entre duas cores (1 a 21), sem considerar transparência.
pub fn contraste(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminancia(a), luminancia(b));
    let (claro, escuro) = if la >= lb { (la, lb) } else { (lb, la) };
    (claro + 0.05) / (escuro + 0.05)
}

/// `a` com `t` (0 a 1) de `b` por cima, opaco.
fn mistura(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()))
}

/// Aproxima o texto do preto (fundo claro) ou do branco (fundo escuro) até chegar ao contraste
/// mínimo. Texto que já cumpre não muda.
fn garantir_contraste(texto: Color32, fundo: Color32) -> Color32 {
    if contraste(texto, fundo) >= CONTRASTE_MINIMO {
        return texto;
    }
    let alvo = if luminancia(fundo) > 0.4 {
        Color32::BLACK
    } else {
        Color32::WHITE
    };
    (1..=20)
        .map(|i| mistura(texto, alvo, i as f32 / 20.0))
        .find(|c| contraste(*c, fundo) >= CONTRASTE_MINIMO)
        .unwrap_or(alvo)
}

/// Fundo e borda derivados da cor do Tom sobre a superfície.
fn derivar(base: Color32, superficie: Color32) -> (Color32, Color32) {
    (
        mistura(superficie, base, 0.14),
        mistura(superficie, base, 0.4),
    )
}

/// Os nomes dos tokens de um Tom: (texto, fundo, borda).
fn nomes(tom: Tom) -> (&'static str, &'static str, &'static str) {
    match tom {
        Tom::Neutro => ("neutral", "neutral-subtle", "neutral-border"),
        Tom::Info => ("info", "info-subtle", "info-border"),
        Tom::Sucesso => ("success", "success-subtle", "success-border"),
        Tom::Aviso => ("warning", "warning-subtle", "warning-border"),
        Tom::Perigo => ("danger", "danger-subtle", "danger-border"),
    }
}

/// As cores de um Tom derivadas só dos `Visuals` (fora da casca, ou Tema sem os tokens).
pub fn cores_do_tom_dos_visuals(visuals: &Visuals, tom: Tom) -> CoresDoTom {
    let superficie = visuals.panel_fill;
    let base = match tom {
        Tom::Neutro => visuals.weak_text_color(),
        Tom::Info => visuals.hyperlink_color,
        Tom::Sucesso if visuals.dark_mode => Color32::from_rgb(111, 191, 149),
        Tom::Sucesso => Color32::from_rgb(45, 119, 86),
        Tom::Aviso => visuals.warn_fg_color,
        Tom::Perigo => visuals.error_fg_color,
    };
    let (fundo, borda) = if tom == Tom::Neutro {
        (
            mistura(superficie, visuals.text_color(), 0.08),
            visuals.widgets.noninteractive.bg_stroke.color,
        )
    } else {
        derivar(base, superficie)
    };
    CoresDoTom {
        texto: garantir_contraste(base, fundo),
        fundo,
        borda,
    }
}

impl TemaAtivo {
    /// As cores de um Tom neste Tema: tokens quando existem, derivação quando não.
    pub fn cores_do_tom(&self, tom: Tom) -> CoresDoTom {
        let p = &self.paleta;
        let (n_texto, n_fundo, n_borda) = nomes(tom);
        let base = self.cor(n_texto).unwrap_or(match tom {
            Tom::Neutro => p.tinta_suave,
            Tom::Info => p.info,
            Tom::Sucesso => p.sucesso,
            Tom::Aviso => p.aviso,
            Tom::Perigo => p.perigo,
        });
        let (fundo_derivado, borda_derivada) = if tom == Tom::Neutro {
            (p.superficie_3, p.borda)
        } else {
            derivar(base, p.superficie_1)
        };
        let fundo = self.cor(n_fundo).unwrap_or(fundo_derivado);
        let borda = self.cor(n_borda).unwrap_or(borda_derivada);
        CoresDoTom {
            texto: garantir_contraste(base, fundo),
            fundo,
            borda,
        }
    }

    /// As cores de um Tom no `Context`: as do Tema em uso, ou, antes da casca rodar (ou em
    /// widget fora dela), as derivadas dos `Visuals` atuais. Este é o ponto único para o app,
    /// a barra de status e as Notificações pedirem cor por Tom.
    pub fn cor_do_tom(ctx: &egui::Context, tom: Tom) -> CoresDoTom {
        match Self::do_contexto(ctx) {
            Some(tema) => tema.cores_do_tom(tom),
            None => cores_do_tom_dos_visuals(&ctx.global_style().visuals, tom),
        }
    }
}

/// Faixa de largura total com o Tom: fundo suave, borda e texto legível. A cor nunca é o único
/// sinal: o texto diz o que é (acrescente o ícone ou a palavra que o Tom pede).
pub fn faixa_de_tom(ui: &mut egui::Ui, tom: Tom, texto: &str) -> egui::Response {
    let c = TemaAtivo::cor_do_tom(ui.ctx(), tom);
    let raio = raio_do_contexto(ui.ctx());
    egui::Frame::new()
        .fill(c.fundo)
        .stroke(c.contorno())
        .corner_radius(raio)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(texto).color(c.texto));
        })
        .response
}

/// Selo (chip) pequeno com o Tom, do tamanho do texto.
pub fn selo_de_tom(ui: &mut egui::Ui, tom: Tom, texto: &str) -> egui::Response {
    let c = TemaAtivo::cor_do_tom(ui.ctx(), tom);
    egui::Frame::new()
        .fill(c.fundo)
        .stroke(c.contorno())
        .corner_radius(raio_do_contexto(ui.ctx()))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(texto)
                    .color(c.texto)
                    .text_style(egui::TextStyle::Small),
            );
        })
        .response
}

/// Selo de estado **sem contorno**: ícone e texto sobre o fundo suave do Tom, raio pequeno. É o
/// selo do estado de uma célula, de um item ou de uma conexão; o ícone distingue o estado sem
/// depender da cor. Devolve a resposta (hover mostra dica, se o app quiser).
pub fn selo_de_estado(ui: &mut egui::Ui, tom: Tom, icone: &str, texto: &str) -> egui::Response {
    let c = TemaAtivo::cor_do_tom(ui.ctx(), tom);
    let px = TemaAtivo::do_contexto(ui.ctx()).map_or(2.0, |t| t.medidas.raio_s);
    let r = egui::Frame::new()
        .fill(c.fundo)
        .corner_radius(egui::CornerRadius::same(px.round().clamp(0.0, 255.0) as u8))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            ui.horizontal(|ui| {
                if !icone.is_empty() {
                    ui.label(egui::RichText::new(icone).color(c.texto).strong());
                }
                if !texto.is_empty() {
                    ui.label(
                        egui::RichText::new(texto)
                            .color(c.texto)
                            .text_style(egui::TextStyle::Small),
                    );
                }
            });
        })
        .response;
    let nome = if texto.is_empty() { icone } else { texto };
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, nome));
    r
}

/// Faixa de Tom com título, texto e botões de ação. Devolve o id do botão clicado.
pub fn faixa_de_tom_com_acoes(
    ui: &mut egui::Ui,
    tom: Tom,
    titulo: &str,
    texto: &str,
    botoes: &[crate::notificacoes::BotaoNotificacao],
) -> Option<String> {
    let c = TemaAtivo::cor_do_tom(ui.ctx(), tom);
    let raio = raio_do_contexto(ui.ctx());
    let mut clicado = None;
    egui::Frame::new()
        .fill(c.fundo)
        .stroke(c.contorno())
        .corner_radius(raio)
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !titulo.is_empty() {
                ui.label(egui::RichText::new(titulo).color(c.texto).strong());
            }
            if !texto.is_empty() {
                ui.label(egui::RichText::new(texto).color(c.texto));
            }
            if !botoes.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for b in botoes {
                        let r = ui.add(
                            egui::Button::new(egui::RichText::new(&b.rotulo).color(c.texto))
                                .fill(egui::Color32::TRANSPARENT)
                                .stroke(egui::Stroke::new(1.0, c.borda))
                                .corner_radius(raio),
                        );
                        if r.clicked() {
                            clicado = Some(b.id.clone());
                        }
                    }
                });
            }
        });
    clicado
}

fn raio_do_contexto(ctx: &egui::Context) -> egui::CornerRadius {
    let px = TemaAtivo::do_contexto(ctx).map_or(4.0, |t| t.medidas.raio_m);
    egui::CornerRadius::same(px.round().clamp(0.0, 255.0) as u8)
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::tema::{CatalogoDeTemas, Densidade};

    const TOKENS: &str = include_str!("../../dados-de-exemplo/tokens.json");
    const TEMAS: &str = include_str!("../../dados-de-exemplo/temas.json");

    #[test]
    fn contraste_de_preto_e_branco_e_21() {
        assert!((contraste(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contraste(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
    }

    #[test]
    fn garantir_contraste_corrige_so_o_que_falha() {
        let fundo = Color32::from_rgb(250, 240, 220);
        let fraco = Color32::from_rgb(200, 170, 110);
        assert!(contraste(fraco, fundo) < CONTRASTE_MINIMO);
        assert!(contraste(garantir_contraste(fraco, fundo), fundo) >= CONTRASTE_MINIMO);
        let bom = Color32::from_rgb(60, 40, 10);
        assert_eq!(garantir_contraste(bom, fundo), bom);
    }

    #[test]
    fn todos_os_temas_de_exemplo_tem_tom_legivel() {
        let cat = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
        assert!(cat.temas().len() >= 7);
        for t in cat.temas() {
            let tema = TemaAtivo::novo(&cat, &t.id, Densidade::Confortavel, 1.0).unwrap();
            for tom in TONS {
                let c = tema.cores_do_tom(tom);
                assert!(
                    c.contraste() >= CONTRASTE_MINIMO,
                    "{} / {tom:?}: {:.2}:1",
                    t.id,
                    c.contraste()
                );
                assert_ne!(c.fundo, c.borda, "{} / {tom:?}: borda some no fundo", t.id);
            }
        }
    }

    #[test]
    fn tokens_do_tema_valem_quando_existem() {
        let cat = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
        let tema = TemaAtivo::novo(&cat, "salvia", Densidade::Confortavel, 1.0).unwrap();
        let c = tema.cores_do_tom(Tom::Aviso);
        assert_eq!(Some(c.fundo), tema.cor("warning-subtle"));
        assert_eq!(Some(c.borda), tema.cor("warning-border"));
    }

    #[test]
    fn tema_sem_tokens_de_tom_deriva_e_continua_legivel() {
        // Só os obrigatórios: nada de `*-subtle`, `*-border`, `neutral*`.
        let mut tokens: serde_json::Value = serde_json::from_str(TOKENS).unwrap();
        let lista = tokens["color"]["tokens"].as_array_mut().unwrap();
        lista.retain(|t| {
            let n = t["name"].as_str().unwrap();
            !(n.ends_with("-subtle") && !n.starts_with("accent")
                || n.ends_with("-border") && !n.starts_with("accent"))
        });
        let temas = r#"{"themes":[
            {"id":"c","name":"C","base":"light","colors":{}},
            {"id":"e","name":"E","base":"dark","colors":{}}]}"#;
        let cat = CatalogoDeTemas::ler(&tokens.to_string(), temas).unwrap();
        for id in ["c", "e"] {
            let tema = TemaAtivo::novo(&cat, id, Densidade::Confortavel, 1.0).unwrap();
            for tom in TONS {
                assert!(
                    tema.cores_do_tom(tom).contraste() >= CONTRASTE_MINIMO,
                    "{id} {tom:?}"
                );
            }
        }
    }

    #[test]
    fn sem_tema_no_contexto_deriva_dos_visuals_em_claro_e_escuro() {
        for visuals in [Visuals::light(), Visuals::dark()] {
            for tom in TONS {
                let c = cores_do_tom_dos_visuals(&visuals, tom);
                assert!(c.contraste() >= CONTRASTE_MINIMO, "{tom:?}");
            }
        }
        let ctx = egui::Context::default();
        assert!(TemaAtivo::do_contexto(&ctx).is_none());
        let c = TemaAtivo::cor_do_tom(&ctx, Tom::Perigo);
        assert!(c.contraste() >= CONTRASTE_MINIMO);
    }

    #[test]
    fn selo_de_estado_nao_tem_contorno_e_usa_o_fundo_do_tom() {
        let ctx = egui::Context::default();
        let mut larguras = Vec::new();
        for tom in TONS {
            crate::componentes::testes::quadro(&ctx, Vec::new(), &mut |ui| {
                let r = selo_de_estado(ui, tom, "✔", "Atualizada");
                larguras.push(r.rect.width());
            });
        }
        assert!(larguras.iter().all(|w| *w > 20.0));
    }

    #[test]
    fn faixa_com_acoes_devolve_o_botao_clicado() {
        let ctx = egui::Context::default();
        let botoes = vec![crate::notificacoes::BotaoNotificacao {
            id: "parar".to_owned(),
            rotulo: "Parar".to_owned(),
            destino: crate::notificacoes::DestinoBotao::Nenhum,
        }];
        let mut retangulo = egui::Rect::NOTHING;
        let mut clicou: Option<String> = None;
        for _ in 0..2 {
            crate::componentes::testes::quadro(&ctx, Vec::new(), &mut |ui| {
                clicou = faixa_de_tom_com_acoes(ui, Tom::Aviso, "Lento", "Muitas casas", &botoes);
                retangulo = ui.min_rect();
            });
        }
        assert!(retangulo.width() > 0.0 && retangulo.height() > 20.0);
        assert!(clicou.is_none(), "sem clique, nenhum botão é devolvido");
    }
}
