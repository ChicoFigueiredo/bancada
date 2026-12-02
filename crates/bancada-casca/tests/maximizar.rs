//! Maximizar: um painel do dock ou uma região de conteúdo do app ocupa o centro da janela
//! (Ribbon e barra de status ficam) e o Esc restaura.

use bancada_casca::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, ConfigCasca, Elo, GrupoNavegacao, Local, PainelDock, Pedido, Rota,
    maximizado, pedir,
};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

#[derive(Default)]
struct AppRegioes {
    paginas: u32,
    paineis: u32,
    regioes: Vec<String>,
    /// O que o app leu de `maximizado(ctx)` ao desenhar a página.
    visto_na_pagina: Vec<Option<String>>,
    com_campo_em_foco: bool,
    texto: String,
}

impl AppCasca for AppRegioes {
    fn acoes(&self) -> Vec<Acao> {
        Vec::new()
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        Vec::new()
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("inicio")
    }
    fn trilha(&self, _rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto("Início")]
    }
    fn paineis(&self) -> Vec<PainelDock> {
        vec![PainelDock::novo("detalhe", "Detalhe", 0)]
    }
    fn desenhar_painel(&mut self, _ui: &mut egui::Ui, _id: &str) {
        self.paineis += 1;
    }
    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, _rota: &Rota, _local: Local) {
        self.paginas += 1;
        self.visto_na_pagina.push(maximizado(ui.ctx()));
    }
    fn desenhar_regiao(&mut self, ui: &mut egui::Ui, id: &str) {
        self.regioes.push(id.to_owned());
        if self.com_campo_em_foco {
            let r = ui.text_edit_multiline(&mut self.texto);
            r.request_focus();
        }
    }
    fn titulo_da_regiao(&self, id: &str) -> String {
        format!("Região {id}")
    }
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
}

fn casca() -> Casca<AppRegioes> {
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.tema_inicial = "salvia".into();
    Casca::nova(AppRegioes::default(), config).expect("tokens do exemplo")
}

fn quadro(c: &mut Casca<AppRegioes>, ctx: &egui::Context, eventos: Vec<Event>) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn esc() -> Event {
    Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn maximizar_regiao_do_app_troca_o_centro_e_esc_restaura() {
    let mut c = casca();
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![]);
    quadro(&mut c, &ctx, vec![]);
    assert_eq!(c.maximizado(), None);
    assert_eq!(maximizado(&ctx), None);
    let paginas = c.app.paginas;
    assert!(paginas > 0 && c.app.regioes.is_empty());

    // O pedido vale no fim do quadro em que foi feito; a página ainda é desenhada nele.
    pedir(&ctx, Pedido::Maximizar("celula:3".into()));
    quadro(&mut c, &ctx, vec![]);
    let paginas = c.app.paginas;
    quadro(&mut c, &ctx, vec![]);
    assert_eq!(c.maximizado(), Some("celula:3"));
    assert_eq!(maximizado(&ctx).as_deref(), Some("celula:3"));
    assert_eq!(c.app.regioes.last().map(String::as_str), Some("celula:3"));
    assert_eq!(
        c.app.paginas, paginas,
        "a página não é desenhada maximizada"
    );

    quadro(&mut c, &ctx, vec![esc()]);
    assert_eq!(c.maximizado(), None, "Esc restaura");
    assert_eq!(maximizado(&ctx), None);
    quadro(&mut c, &ctx, vec![]);
    assert!(c.app.paginas > paginas, "a página voltou");
    assert_eq!(c.app.visto_na_pagina.last(), Some(&None));
}

#[test]
fn maximizar_painel_do_dock_desenha_so_o_painel() {
    let mut c = casca();
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![]);
    quadro(&mut c, &ctx, vec![]);
    assert!(c.app.paineis > 0, "o dock desenha o painel normalmente");

    pedir(&ctx, Pedido::Maximizar("detalhe".into()));
    quadro(&mut c, &ctx, vec![]);
    let (paginas, paineis) = (c.app.paginas, c.app.paineis);
    quadro(&mut c, &ctx, vec![]);
    assert_eq!(c.maximizado(), Some("detalhe"));
    assert!(c.app.paineis > paineis, "o painel continua sendo desenhado");
    assert!(c.app.regioes.is_empty(), "painel do dock não vira região");
    assert_eq!(c.app.paginas, paginas);

    pedir(&ctx, Pedido::Restaurar);
    quadro(&mut c, &ctx, vec![]);
    assert_eq!(c.maximizado(), None);
}

#[test]
fn esc_restaura_mesmo_com_campo_de_texto_em_foco() {
    let mut c = casca();
    c.app.com_campo_em_foco = true;
    let ctx = egui::Context::default();
    pedir(&ctx, Pedido::Maximizar("celula:1".into()));
    for _ in 0..3 {
        quadro(&mut c, &ctx, vec![]);
    }
    assert!(ctx.egui_wants_keyboard_input());
    quadro(&mut c, &ctx, vec![esc()]);
    assert_eq!(c.maximizado(), None);
}

#[test]
fn esc_fecha_primeiro_a_paleta_e_so_depois_restaura() {
    let mut c = casca();
    let ctx = egui::Context::default();
    pedir(&ctx, Pedido::Maximizar("celula:1".into()));
    quadro(&mut c, &ctx, vec![]);
    quadro(&mut c, &ctx, vec![]);
    c.estado.paleta.abrir();
    quadro(&mut c, &ctx, vec![]);
    quadro(&mut c, &ctx, vec![esc()]);
    assert!(!c.estado.paleta.aberta, "o Esc fechou a Paleta");
    assert_eq!(c.maximizado(), Some("celula:1"), "e não restaurou");
    quadro(&mut c, &ctx, vec![esc()]);
    assert_eq!(c.maximizado(), None);
}

#[test]
fn esc_sem_nada_maximizado_nao_e_consumido_pela_casca() {
    let mut c = casca();
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![]);
    // O Esc segue para quem o quiser (o app lê da entrada).
    let mut visto = false;
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: vec![esc()],
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| {
        c.desenhar(ui);
        visto = ui.ctx().input(|i| i.key_pressed(Key::Escape));
    })
    .drop_without_applying_deltas();
    assert!(visto);
}

#[test]
fn metodos_diretos_da_casca() {
    let mut c = casca();
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![]);
    c.maximizar("celula:9");
    assert_eq!(c.maximizado(), Some("celula:9"));
    c.restaurar();
    assert_eq!(c.maximizado(), None);
}

#[test]
fn esc_que_restaura_e_consumido_pela_casca() {
    let mut c = casca();
    let ctx = egui::Context::default();
    c.maximizar("celula:1");
    quadro(&mut c, &ctx, vec![]);
    let mut visto = true;
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: vec![esc()],
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| {
        c.desenhar(ui);
        visto = ui.ctx().input(|i| i.key_pressed(Key::Escape));
    })
    .drop_without_applying_deltas();
    assert!(!visto, "a casca consumiu o Esc");
    assert_eq!(c.maximizado(), None);
}
