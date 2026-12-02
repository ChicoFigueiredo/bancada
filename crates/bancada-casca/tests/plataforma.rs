//! A Plataforma injetada na casca: o app a alcança só com o `egui::Context`, e Ctrl+Alt+V lê a
//! área de transferência sob demanda (o egui só entrega `Event::Paste` no Ctrl+V).

use bancada_casca::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Atalho, Casca, ConfigCasca, Elo, FiltroArquivo, Grupo, GrupoNavegacao,
    Local, PlataformaEmMemoria, Rota, plataforma,
};
use std::sync::Arc;

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

const CTRL_ALT: Modifiers = Modifiers {
    alt: true,
    ctrl: true,
    shift: false,
    mac_cmd: false,
    command: true,
};

/// App com um campo de texto sempre em foco e a Ação "colar especial" em Ctrl+Alt+V.
#[derive(Default)]
struct AppColar {
    campo: String,
    lido: Vec<Option<String>>,
    salvo: Option<String>,
    aberto: Option<(String, Vec<u8>)>,
}

impl AppCasca for AppColar {
    fn acoes(&self) -> Vec<Acao> {
        vec![
            Acao::nova("editar.colar-especial", "Colar especial").atalho(Atalho {
                ctrl: true,
                alt: true,
                shift: false,
                tecla: Key::V,
            }),
            Acao::nova("arquivo.abrir", "Abrir"),
            Acao::nova("arquivo.salvar", "Salvar"),
        ]
    }
    fn abas(&self) -> Vec<Aba> {
        vec![Aba::nova("a", "A", "A").grupo(Grupo::novo(
            "g",
            "G",
            &["editar.colar-especial", "arquivo.abrir", "arquivo.salvar"],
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
        let r = ui.text_edit_multiline(&mut self.campo);
        r.request_focus();
    }
    fn ao_executar(&mut self, ctx: &egui::Context, id: &str) {
        let p = plataforma(ctx);
        let filtros = [FiltroArquivo::novo("Texto", &["txt"])];
        match id {
            "editar.colar-especial" => self.lido.push(p.ler_texto()),
            "arquivo.abrir" => self.aberto = p.abrir_arquivo(&filtros),
            "arquivo.salvar" => self.salvo = p.salvar_arquivo("nota.txt", b"ola", &filtros),
            _ => {}
        }
    }
}

fn casca(mem: &Arc<PlataformaEmMemoria>) -> Casca<AppColar> {
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS).plataforma(mem.clone());
    config.tema_inicial = "salvia".into();
    Casca::nova(AppColar::default(), config).expect("tokens do exemplo")
}

fn quadro(c: &mut Casca<AppColar>, ctx: &egui::Context, eventos: Vec<Event>, mods: Modifiers) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: std::iter::once(Event::ModifiersChanged(mods))
            .chain(eventos)
            .collect(),
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn com_campo_em_foco(c: &mut Casca<AppColar>, ctx: &egui::Context) {
    quadro(c, ctx, vec![], Modifiers::NONE);
    quadro(c, ctx, vec![], Modifiers::NONE);
    assert!(ctx.egui_wants_keyboard_input());
}

#[test]
fn o_app_alcanca_a_plataforma_injetada_pelo_contexto() {
    let mem = Arc::new(PlataformaEmMemoria::nova().com_texto("da área"));
    let mut c = casca(&mem);
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![], Modifiers::NONE);
    assert_eq!(plataforma(&ctx).ler_texto().as_deref(), Some("da área"));
    assert!(plataforma(&ctx).copiar_texto("novo"));
    assert_eq!(mem.texto().as_deref(), Some("novo"));
    assert_eq!(
        c.plataforma().ler_texto().as_deref(),
        Some("novo"),
        "a mesma instância"
    );
}

#[test]
fn ctrl_alt_v_le_a_area_de_transferencia_sob_demanda_e_nao_cola_no_campo() {
    let mem = Arc::new(PlataformaEmMemoria::nova().com_texto("conteúdo"));
    let mut c = casca(&mem);
    let ctx = egui::Context::default();
    com_campo_em_foco(&mut c, &ctx);
    // O egui-winit manda só `Event::Paste` (sem a tecla) no Ctrl+V; com Alt é o mesmo.
    quadro(
        &mut c,
        &ctx,
        vec![Event::Paste("conteúdo".into())],
        CTRL_ALT,
    );
    assert_eq!(c.app.lido, vec![Some("conteúdo".to_owned())]);
    assert_eq!(c.app.campo, "", "o Paste foi consumido pela casca");
}

#[test]
fn ctrl_v_simples_continua_colando_no_campo() {
    let mem = Arc::new(PlataformaEmMemoria::nova().com_texto("colado"));
    let mut c = casca(&mem);
    let ctx = egui::Context::default();
    com_campo_em_foco(&mut c, &ctx);
    quadro(
        &mut c,
        &ctx,
        vec![Event::Paste("colado".into())],
        Modifiers::COMMAND,
    );
    quadro(&mut c, &ctx, vec![], Modifiers::NONE);
    assert!(c.app.lido.is_empty());
    assert_eq!(c.app.campo, "colado");
}

#[test]
fn tecla_e_paste_juntos_disparam_uma_vez_so() {
    let mem = Arc::new(PlataformaEmMemoria::nova().com_texto("x"));
    let mut c = casca(&mem);
    let ctx = egui::Context::default();
    com_campo_em_foco(&mut c, &ctx);
    let tecla = Event::Key {
        key: Key::V,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: CTRL_ALT,
    };
    quadro(
        &mut c,
        &ctx,
        vec![Event::Paste("x".into()), tecla],
        CTRL_ALT,
    );
    assert_eq!(c.app.lido.len(), 1);
}

#[test]
fn abrir_e_salvar_arquivo_pela_plataforma() {
    let mem =
        Arc::new(PlataformaEmMemoria::nova().com_arquivo_para_abrir("n.txt", b"abc".to_vec()));
    let mut c = casca(&mem);
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![], Modifiers::NONE);
    bancada_casca::executar(&ctx, "arquivo.abrir");
    bancada_casca::executar(&ctx, "arquivo.salvar");
    quadro(&mut c, &ctx, vec![], Modifiers::NONE);
    assert_eq!(c.app.aberto, Some(("n.txt".to_owned(), b"abc".to_vec())));
    assert_eq!(c.app.salvo.as_deref(), Some("nota.txt"));
    assert_eq!(mem.salvos(), vec![("nota.txt".to_owned(), b"ola".to_vec())]);
    assert_eq!(mem.filtros_vistos().len(), 2);
}

#[test]
fn sem_configurar_a_casca_usa_a_plataforma_padrao() {
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.tema_inicial = "salvia".into();
    let mut c = Casca::nova(AppColar::default(), config).expect("tokens");
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, vec![], Modifiers::NONE);
    // Não toca o sistema: só confere que há uma Plataforma e que o contexto a entrega.
    let a = Arc::as_ptr(c.plataforma()).cast::<()>();
    let b = Arc::as_ptr(&plataforma(&ctx)).cast::<()>();
    assert_eq!(a, b);
}
