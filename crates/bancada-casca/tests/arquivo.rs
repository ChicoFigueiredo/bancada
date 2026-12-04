//! §7.4: a vista Arquivo abre pela guia ou pelo KeyTip, navega pelo teclado, executa as
//! operações do app e volta com Escape ou Voltar, com o foco no controle que a abriu.

use bancada_casca::comandos_comuns::{acao_de_arquivo, arquivo};
use bancada_casca::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_casca::ribbon::id_da_guia;
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, ConfigCasca, Elo, GrupoNavegacao, Local, ModoRibbon, Pedido, Rota,
    SecaoBastidores, Textos, ids, pedir,
};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

#[derive(Default)]
struct AppArquivo {
    documento: String,
    executadas: Vec<String>,
    com_secoes: bool,
}

impl AppCasca for AppArquivo {
    fn acoes(&self) -> Vec<Acao> {
        let t = Textos::pt_br();
        let get = |id: &str| acao_de_arquivo(&t, id).expect("operação comum");
        vec![
            get(arquivo::NOVO),
            get(arquivo::SALVAR).desabilitada("Nada a salvar"),
            get(arquivo::IMPRIMIR),
        ]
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
    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, _rota: &Rota, _local: Local) {
        ui.label(&self.documento);
    }
    fn secoes_bastidores(&self) -> Vec<SecaoBastidores> {
        if self.com_secoes {
            vec![SecaoBastidores::nova("opcoes", "Opções", "")]
        } else {
            Vec::new()
        }
    }
    fn desenhar_bastidores(&mut self, ui: &mut egui::Ui, id: &str) {
        if id == "opcoes" {
            ui.label("Conteúdo das opções");
        }
    }
    fn ao_executar(&mut self, _ctx: &egui::Context, id: &str) {
        self.executadas.push(id.to_owned());
    }
}

fn casca(com_secoes: bool) -> Casca<AppArquivo> {
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.tema_inicial = "salvia".into();
    let app = AppArquivo {
        documento: "alterações em andamento".into(),
        com_secoes,
        ..AppArquivo::default()
    };
    Casca::nova(app, config).expect("tokens do exemplo")
}

fn quadro_em(
    c: &mut Casca<AppArquivo>,
    ctx: &egui::Context,
    largura: f32,
    eventos: Vec<Event>,
    mods: Modifiers,
) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(largura, 800.0))),
        events: std::iter::once(Event::ModifiersChanged(mods))
            .chain(eventos)
            .collect(),
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn vazio(c: &mut Casca<AppArquivo>, ctx: &egui::Context) {
    quadro_em(c, ctx, 1280.0, Vec::new(), Modifiers::NONE);
}

fn apertar(c: &mut Casca<AppArquivo>, ctx: &egui::Context, largura: f32, key: Key) {
    let e = Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    quadro_em(c, ctx, largura, vec![e], Modifiers::NONE);
    quadro_em(c, ctx, largura, Vec::new(), Modifiers::NONE);
}

/// Alt, depois A: o KeyTip da guia Arquivo.
fn abrir_por_keytip(c: &mut Casca<AppArquivo>, ctx: &egui::Context, largura: f32) {
    quadro_em(c, ctx, largura, Vec::new(), Modifiers::ALT);
    quadro_em(c, ctx, largura, Vec::new(), Modifiers::NONE);
    apertar(c, ctx, largura, Key::A);
    quadro_em(c, ctx, largura, Vec::new(), Modifiers::NONE);
}

#[test]
fn abre_navega_por_teclado_e_escape_volta_com_o_foco_na_guia() {
    for modo in [
        ModoRibbon::Classico,
        ModoRibbon::Simples,
        ModoRibbon::Recolhido,
    ] {
        let mut c = casca(true);
        let ctx = egui::Context::default();
        c.estado.ribbon.definir_modo(modo);
        vazio(&mut c, &ctx);
        vazio(&mut c, &ctx);
        abrir_por_keytip(&mut c, &ctx, 1280.0);
        assert!(c.estado.ribbon.bastidores_abertos, "{modo:?}");
        assert_eq!(
            c.estado.secao_bastidores.as_deref(),
            Some(arquivo::NOVO),
            "a primeira opção da casca vem primeiro"
        );
        // Setas movem a seleção na ordem da casca: Novo, Salvar, Imprimir, depois as seções.
        apertar(&mut c, &ctx, 1280.0, Key::ArrowDown);
        assert_eq!(c.estado.secao_bastidores.as_deref(), Some(arquivo::SALVAR));
        apertar(&mut c, &ctx, 1280.0, Key::ArrowDown);
        assert_eq!(
            c.estado.secao_bastidores.as_deref(),
            Some(arquivo::IMPRIMIR)
        );
        apertar(&mut c, &ctx, 1280.0, Key::End);
        assert_eq!(c.estado.secao_bastidores.as_deref(), Some("opcoes"));
        apertar(&mut c, &ctx, 1280.0, Key::Home);
        assert_eq!(c.estado.secao_bastidores.as_deref(), Some(arquivo::NOVO));
        apertar(&mut c, &ctx, 1280.0, Key::ArrowUp);
        assert_eq!(c.estado.secao_bastidores.as_deref(), Some(arquivo::NOVO));
        assert!(c.estado.ribbon.bastidores_abertos);

        apertar(&mut c, &ctx, 1280.0, Key::Escape);
        vazio(&mut c, &ctx);
        assert!(!c.estado.ribbon.bastidores_abertos, "{modo:?}");
        assert_eq!(
            ctx.memory(|m| m.focused()),
            Some(id_da_guia(ids::ABA_ARQUIVO)),
            "o foco volta à guia que abriu ({modo:?})"
        );
        assert_eq!(c.app.documento, "alterações em andamento");
        assert!(c.app.executadas.is_empty());
    }
}

#[test]
fn enter_executa_a_operacao_do_app_e_volta_mas_desabilitada_nao() {
    let mut c = casca(false);
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    pedir(&ctx, Pedido::AbrirAba(ids::ABA_ARQUIVO.into()));
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    assert!(c.estado.ribbon.bastidores_abertos);

    // Salvar está desabilitada, com o motivo: Enter não a executa nem fecha a vista.
    apertar(&mut c, &ctx, 1280.0, Key::ArrowDown);
    assert_eq!(c.estado.secao_bastidores.as_deref(), Some(arquivo::SALVAR));
    apertar(&mut c, &ctx, 1280.0, Key::Enter);
    assert!(c.app.executadas.is_empty(), "{:?}", c.app.executadas);
    assert!(c.estado.ribbon.bastidores_abertos);

    // Novo: o app não desenha nada, então Enter a executa direto e volta ao documento.
    apertar(&mut c, &ctx, 1280.0, Key::ArrowUp);
    apertar(&mut c, &ctx, 1280.0, Key::Enter);
    vazio(&mut c, &ctx);
    assert_eq!(c.app.executadas, [arquivo::NOVO]);
    assert!(!c.estado.ribbon.bastidores_abertos);
    assert_eq!(c.app.documento, "alterações em andamento");
}

#[test]
fn em_largura_estreita_todas_as_opcoes_continuam_acessiveis() {
    let mut c = casca(true);
    let ctx = egui::Context::default();
    for _ in 0..2 {
        quadro_em(&mut c, &ctx, 560.0, Vec::new(), Modifiers::NONE);
    }
    abrir_por_keytip(&mut c, &ctx, 560.0);
    assert!(c.estado.ribbon.bastidores_abertos);
    let mut vistas = vec![c.estado.secao_bastidores.clone().unwrap()];
    for _ in 0..4 {
        apertar(&mut c, &ctx, 560.0, Key::ArrowDown);
        let atual = c.estado.secao_bastidores.clone().unwrap();
        if vistas.last() != Some(&atual) {
            vistas.push(atual);
        }
    }
    assert_eq!(
        vistas,
        [arquivo::NOVO, arquivo::SALVAR, arquivo::IMPRIMIR, "opcoes"]
    );
    apertar(&mut c, &ctx, 560.0, Key::Escape);
    quadro_em(&mut c, &ctx, 560.0, Vec::new(), Modifiers::NONE);
    assert!(!c.estado.ribbon.bastidores_abertos);
}

#[test]
fn o_foco_volta_ao_controle_que_tinha_o_foco_se_a_vista_abriu_sem_a_guia() {
    let mut c = casca(false);
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    let origem = id_da_guia(ids::ABA_INICIO);
    ctx.memory_mut(|m| m.request_focus(origem));
    vazio(&mut c, &ctx);
    c.estado.ribbon.bastidores_abertos = true;
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    apertar(&mut c, &ctx, 1280.0, Key::Escape);
    vazio(&mut c, &ctx);
    assert!(!c.estado.ribbon.bastidores_abertos);
    assert_eq!(ctx.memory(|m| m.focused()), Some(origem));
}

#[test]
fn sem_operacoes_nem_secoes_a_casca_oferece_a_aparencia() {
    let mut c = casca(false);
    struct Nada;
    impl AppCasca for Nada {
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
        fn trilha(&self, _: &Rota) -> Vec<Elo> {
            Vec::new()
        }
        fn desenhar_pagina(&mut self, _: &mut egui::Ui, _: &Rota, _: Local) {}
        fn ao_executar(&mut self, _: &egui::Context, _: &str) {}
    }
    let _ = &mut c;
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.tema_inicial = "salvia".into();
    let mut n = Casca::nova(Nada, config).unwrap();
    let ctx = egui::Context::default();
    let quadro = |n: &mut Casca<Nada>, ctx: &egui::Context| {
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
            ..Default::default()
        };
        ctx.run_ui(entrada, |ui| n.desenhar(ui))
            .drop_without_applying_deltas();
    };
    n.estado.ribbon.bastidores_abertos = true;
    quadro(&mut n, &ctx);
    quadro(&mut n, &ctx);
    assert_eq!(
        n.estado.secao_bastidores.as_deref(),
        Some("casca.arquivo.aparencia")
    );
}
