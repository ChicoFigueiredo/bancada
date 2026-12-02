//! `Acao::dispara_digitando`: com um campo de texto em foco, o atalho sem Ctrl nem Alt só
//! dispara se a Ação pediu (opt-in), e a tecla é consumida antes do campo.

use bancada_casca::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Atalho, Casca, ConfigCasca, Elo, Grupo, GrupoNavegacao, Local, Rota,
};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

/// App com um campo de texto sempre em foco e duas Ações: F5 (opt-in) e F6 (padrão).
struct AppCampo {
    texto: String,
    com_opt_in: bool,
    executadas: Vec<String>,
}

impl AppCasca for AppCampo {
    fn acoes(&self) -> Vec<Acao> {
        let mut f5 = Acao::nova("celula.executar", "Executar").atalho(Atalho::tecla(Key::F5));
        if self.com_opt_in {
            f5 = f5.dispara_digitando();
        }
        vec![
            f5,
            Acao::nova("celula.outra", "Outra").atalho(Atalho::tecla(Key::F6)),
        ]
    }
    fn abas(&self) -> Vec<Aba> {
        vec![Aba::nova("a", "A", "A").grupo(Grupo::novo(
            "g",
            "G",
            &["celula.executar", "celula.outra"],
        ))]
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
    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, _rota: &Rota, _local: Local) {
        let r = ui.add(egui::TextEdit::multiline(&mut self.texto).id(egui::Id::new("campo")));
        r.request_focus();
    }
    fn ao_executar(&mut self, _ctx: &egui::Context, id: &str) {
        self.executadas.push(id.to_owned());
    }
}

fn casca(com_opt_in: bool) -> Casca<AppCampo> {
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.tema_inicial = "salvia".into();
    let app = AppCampo {
        texto: String::new(),
        com_opt_in,
        executadas: Vec::new(),
    };
    Casca::nova(app, config).expect("tokens do exemplo")
}

fn quadro(c: &mut Casca<AppCampo>, ctx: &egui::Context, eventos: Vec<Event>) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn apertar(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

/// Dois quadros para o campo ganhar o foco.
fn com_campo_em_foco(c: &mut Casca<AppCampo>, ctx: &egui::Context) {
    quadro(c, ctx, Vec::new());
    quadro(c, ctx, Vec::new());
    assert!(
        ctx.egui_wants_keyboard_input(),
        "o campo deveria ter o foco"
    );
}

#[test]
fn com_opt_in_o_atalho_dispara_com_o_campo_em_foco() {
    let mut c = casca(true);
    let ctx = egui::Context::default();
    com_campo_em_foco(&mut c, &ctx);
    quadro(&mut c, &ctx, vec![apertar(Key::F5)]);
    assert_eq!(c.app.executadas, vec!["celula.executar".to_owned()]);
}

#[test]
fn sem_opt_in_o_atalho_sem_modificador_nao_dispara_com_o_campo_em_foco() {
    let mut c = casca(false);
    let ctx = egui::Context::default();
    com_campo_em_foco(&mut c, &ctx);
    quadro(&mut c, &ctx, vec![apertar(Key::F5), apertar(Key::F6)]);
    assert!(c.app.executadas.is_empty(), "{:?}", c.app.executadas);
}

#[test]
fn a_tecla_e_consumida_antes_do_campo_e_so_a_acao_com_opt_in_dispara() {
    let mut c = casca(true);
    let ctx = egui::Context::default();
    com_campo_em_foco(&mut c, &ctx);
    quadro(&mut c, &ctx, vec![apertar(Key::F5), apertar(Key::F6)]);
    // F6 não pediu opt-in: segue para o campo e não dispara.
    assert_eq!(c.app.executadas, vec!["celula.executar".to_owned()]);
}

#[test]
fn fora_do_campo_o_atalho_continua_disparando_com_ou_sem_opt_in() {
    for opt_in in [false, true] {
        let mut c = casca(opt_in);
        let ctx = egui::Context::default();
        // Primeiro quadro: o campo ainda não tem foco.
        quadro(&mut c, &ctx, vec![apertar(Key::F5)]);
        assert_eq!(c.app.executadas, vec!["celula.executar".to_owned()]);
    }
}
