//! Barras de rolagem do tema: visíveis por padrão, largura pela Densidade, troca por API.

mod comum;

use bancada_casca::egui::{self, Color32, RawInput, Rect, pos2, vec2};
use bancada_casca::tema::CatalogoDeTemas;
use bancada_casca::tema::tons::contraste;
use bancada_casca::{Casca, ConfigCasca, Densidade, EstiloDeRolagem, TemaAtivo, definir_rolagem};
use comum::app_exemplo::AppExemplo;

/// Tema do Design System (o padrão da casca), não os de compatibilidade do app de exemplo.
fn config() -> ConfigCasca {
    let mut c = AppExemplo::config();
    c.tema_inicial = String::new();
    c
}

fn casca() -> Casca<AppExemplo> {
    Casca::nova(AppExemplo::novo(), config()).expect("tokens do exemplo")
}

fn quadro(c: &mut Casca<AppExemplo>, ctx: &egui::Context, tempo: f64) {
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        time: Some(tempo),
        ..Default::default()
    };
    ctx.run_ui(raw, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

#[test]
fn padrao_e_barra_solida_visivel_e_larga() {
    let (mut c, ctx) = (casca(), egui::Context::default());
    quadro(&mut c, &ctx, 0.0);
    let s = ctx.global_style().spacing.scroll;
    assert!(s.bar_width >= 10.0, "largura {}", s.bar_width);
    assert!(s.floating_width >= 10.0, "sem estado fino/dormente");
    assert!(s.allocated_width() >= s.bar_width, "reserva espaço");
    assert!(s.dormant_handle_opacity >= 0.4, "alça parada visível");
    assert!(s.dormant_background_opacity > 0.0, "trilho visível");
    assert!(s.foreground_color, "a cor vem da tinta do tema");
}

#[test]
fn flutuante_visivel_nao_some_parado() {
    let (mut c, ctx) = (casca(), egui::Context::default());
    quadro(&mut c, &ctx, 0.0);
    definir_rolagem(&ctx, EstiloDeRolagem::Flutuante);
    quadro(&mut c, &ctx, 1.0);
    quadro(&mut c, &ctx, 2.0);
    let s = ctx.global_style().spacing.scroll;
    assert!(s.floating);
    assert_eq!(s.floating_allocated_width, 0.0);
    assert!(s.dormant_handle_opacity >= 0.4);
    assert!(s.floating_width >= 3.0);
    // Volta ao padrão.
    c.definir_rolagem(EstiloDeRolagem::Solida);
    quadro(&mut c, &ctx, 3.0);
    assert!(ctx.global_style().spacing.scroll.floating_width >= 10.0);
}

#[test]
fn trocar_densidade_ou_tema_preserva_o_estilo_de_rolagem() {
    let (mut c, ctx) = (casca(), egui::Context::default());
    quadro(&mut c, &ctx, 0.0);
    c.definir_rolagem(EstiloDeRolagem::Flutuante);
    c.definir_aparencia(None, Some(Densidade::Compacta), None);
    quadro(&mut c, &ctx, 1.0);
    quadro(&mut c, &ctx, 2.0);
    assert!(ctx.global_style().spacing.scroll.floating_allocated_width == 0.0);
}

#[test]
fn config_escolhe_o_estilo_inicial() {
    let mut c = Casca::nova(
        AppExemplo::novo(),
        config().rolagem(EstiloDeRolagem::Flutuante),
    )
    .expect("tokens");
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    assert_eq!(
        ctx.global_style().spacing.scroll.floating_allocated_width,
        0.0
    );
}

#[test]
fn largura_escala_com_a_densidade() {
    let (mut c, ctx) = (casca(), egui::Context::default());
    let mut larguras = Vec::new();
    for (i, d) in Densidade::TODAS.into_iter().enumerate() {
        c.definir_aparencia(None, Some(d), None);
        quadro(&mut c, &ctx, i as f64);
        larguras.push(ctx.global_style().spacing.scroll.bar_width);
    }
    assert!(
        larguras[0] < larguras[1] && larguras[1] < larguras[2],
        "{larguras:?}"
    );
    assert!(larguras[0] >= 6.0);
}

/// Mistura `frente` com opacidade `a` sobre `fundo` (o que o egui faz com `gamma_multiply`).
fn sobre(frente: Color32, a: f32, fundo: Color32) -> Color32 {
    let f = frente.gamma_multiply(a);
    let (fa, ta) = (f.a() as f32 / 255.0, 1.0 - f.a() as f32 / 255.0);
    let m = |x: u8, y: u8| (x as f32 * fa + y as f32 * ta).round() as u8;
    Color32::from_rgb(
        m(f.r(), fundo.r()),
        m(f.g(), fundo.g()),
        m(f.b(), fundo.b()),
    )
}

#[test]
fn alca_parada_se_destaca_do_trilho_em_todos_os_temas() {
    let catalogo = CatalogoDeTemas::com_design_system(
        CatalogoDeTemas::ler(comum::app_exemplo::TOKENS, comum::app_exemplo::TEMAS).expect("json"),
    );
    for t in catalogo.temas() {
        let tema = TemaAtivo::novo(&catalogo, &t.id, Densidade::Padrao, 1.0).expect("tema");
        let st = bancada_casca::tema::montar_estilo(&tema);
        let s = &st.spacing.scroll;
        let v = &st.visuals;
        let trilho = v.extreme_bg_color;
        let alca = sobre(
            v.widgets.inactive.fg_stroke.color,
            s.dormant_handle_opacity,
            trilho,
        );
        assert!(
            contraste(alca, trilho) >= 3.0,
            "{}: alça/trilho {:.2}",
            t.id,
            contraste(alca, trilho)
        );
    }
}
