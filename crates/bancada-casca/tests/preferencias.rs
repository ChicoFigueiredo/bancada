//! Preferências pela casca (arquivo JSON, rota, zoom, janela) e paleta por Tom, sem janela:
//! `egui::Context::run_ui` com entrada sintética e relógio controlado por `RawInput::time`.

mod comum;

use bancada_casca::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_casca::persistencia::{gravar_arquivo, ler_arquivo};
use bancada_casca::{
    Casca, ConfigCasca, Densidade, EstiloDeRolagem, JanelaSalva, Preferencias, Rota, TemaAtivo,
    Tom, abrir,
};
use comum::app_exemplo::AppExemplo;
use std::path::PathBuf;

/// Pasta temporária própria do teste, apagada ao sair.
struct Pasta(PathBuf);

impl Pasta {
    fn nova(nome: &str) -> Self {
        let p = std::env::temp_dir().join(format!("bancada-casca-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).expect("teste");
        Self(p)
    }
    fn arquivo(&self) -> PathBuf {
        self.0.join("app").join("casca.json")
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn casca_com(config: ConfigCasca) -> Casca<AppExemplo> {
    Casca::nova(AppExemplo::novo(), config).expect("tokens do exemplo")
}

fn entrada(tempo: f64, eventos: Vec<Event>, mods: Modifiers) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        time: Some(tempo),
        events: std::iter::once(Event::ModifiersChanged(mods))
            .chain(eventos)
            .collect(),
        ..Default::default()
    }
}

fn quadro(c: &mut Casca<AppExemplo>, ctx: &egui::Context, tempo: f64) {
    quadro_com(c, ctx, entrada(tempo, Vec::new(), Modifiers::NONE));
}

fn quadro_com(c: &mut Casca<AppExemplo>, ctx: &egui::Context, raw: RawInput) {
    ctx.run_ui(raw, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

// ---- JSON antigo ----

#[test]
fn json_antigo_sem_os_campos_novos_carrega() {
    let antigo = r#"{
        "tema": "noite", "densidade": "compacta", "escala": 1.25,
        "modo_ribbon": "simples", "paineis_visiveis": {"detalhe": false}
    }"#;
    let p: Preferencias = serde_json::from_str(antigo).expect("JSON antigo");
    assert_eq!(p.tema, "noite");
    assert_eq!(p.densidade, Densidade::Compacta);
    assert_eq!(p.ultima_rota, None);
    assert_eq!(p.janela, None);
    assert!(!p.tela_cheia && !p.modo_foco && p.dock.is_none());
    assert_eq!(p.rolagem, None);
}

#[test]
fn rolagem_vai_e_volta_pelo_json_e_arquivo_antigo_deixa_o_do_app() {
    let p = Preferencias {
        rolagem: Some(EstiloDeRolagem::Flutuante),
        ..Default::default()
    };
    let json = serde_json::to_string(&p).expect("teste");
    let volta: Preferencias = serde_json::from_str(&json).expect("teste");
    assert_eq!(volta.rolagem, Some(EstiloDeRolagem::Flutuante));

    // Arquivo sem o campo: o estilo do app (ConfigCasca) continua valendo.
    let pasta = Pasta::nova("rolagem-antigo");
    std::fs::create_dir_all(pasta.arquivo().parent().expect("teste")).expect("teste");
    std::fs::write(
        pasta.arquivo(),
        r#"{"tema":"noite","densidade":"compacta","escala":1.0,
            "modo_ribbon":"simples","paineis_visiveis":{}}"#,
    )
    .expect("teste");
    let c = casca_com(
        AppExemplo::config()
            .arquivo_de_preferencias(pasta.arquivo())
            .rolagem(EstiloDeRolagem::Flutuante),
    );
    assert_eq!(c.tema().rolagem, EstiloDeRolagem::Flutuante);
}

#[test]
fn rolagem_escolhida_e_gravada_e_restaurada_ao_reabrir() {
    let pasta = Pasta::nova("rolagem-volta");
    let config = || AppExemplo::config().arquivo_de_preferencias(pasta.arquivo());
    let mut c = casca_com(config());
    assert_eq!(c.preferencias().rolagem, None);
    c.definir_rolagem(EstiloDeRolagem::Flutuante);
    assert_eq!(c.preferencias().rolagem, Some(EstiloDeRolagem::Flutuante));
    assert_eq!(c.gravar_preferencias_agora(), None);
    let c2 = casca_com(config());
    assert_eq!(c2.tema().rolagem, EstiloDeRolagem::Flutuante);

    // Pelo Pedido também grava.
    let ctx = egui::Context::default();
    bancada_casca::definir_rolagem(&ctx, EstiloDeRolagem::Solida);
    quadro(&mut c, &ctx, 1.0);
    assert_eq!(c.preferencias().rolagem, Some(EstiloDeRolagem::Solida));
}

#[test]
fn janela_salva_aceita_so_tamanho() {
    let j: JanelaSalva =
        serde_json::from_str(r#"{"largura": 1000, "altura": 700}"#).expect("teste");
    assert_eq!((j.x, j.y, j.maximizada), (None, None, false));
}

#[test]
fn arquivo_corrompido_ou_ausente_vale_nada() {
    let pasta = Pasta::nova("corrompido");
    assert!(ler_arquivo(&pasta.arquivo()).is_none());
    std::fs::create_dir_all(pasta.arquivo().parent().expect("teste")).expect("teste");
    std::fs::write(pasta.arquivo(), "{ isto não é json").expect("teste");
    assert!(ler_arquivo(&pasta.arquivo()).is_none());
    // A casca abre com o padrão e não derruba nada.
    let mut c = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    quadro(&mut c, &egui::Context::default(), 0.0);
}

// ---- arquivo, debounce e saída ----

#[test]
fn sem_arquivo_nada_e_gravado_e_o_callback_segue() {
    let mut c = casca_com(AppExemplo::config());
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    c.definir_aparencia(None, Some(Densidade::Compacta), None);
    quadro(&mut c, &ctx, 1.0);
    quadro(&mut c, &ctx, 2.0);
    assert_eq!(
        c.app.preferencias_gravadas.len(),
        1,
        "ao_mudar_preferencias"
    );
    assert_eq!(c.preferencias().ultima_rota, None, "opt-in: nada de rota");
    assert_eq!(c.preferencias().janela, None, "opt-in: nada de janela");
}

#[test]
fn grava_com_debounce_e_o_callback_continua() {
    let pasta = Pasta::nova("debounce");
    let mut c = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    c.definir_aparencia(Some("noite"), None, None);
    quadro(&mut c, &ctx, 1.0);
    assert_eq!(c.app.preferencias_gravadas.len(), 1, "callback imediato");
    // Ainda dentro da espera: o arquivo guarda o estado do início (ou nem existe).
    let dentro = ler_arquivo(&pasta.arquivo());
    assert!(dentro.is_none_or(|p| p.tema != "noite"));
    quadro(&mut c, &ctx, 1.2);
    assert!(ler_arquivo(&pasta.arquivo()).is_none_or(|p| p.tema != "noite"));
    quadro(&mut c, &ctx, 3.0);
    let gravado = ler_arquivo(&pasta.arquivo()).expect("gravou depois da espera");
    assert_eq!(gravado.tema, "noite");
    assert!(!pasta.arquivo().with_extension("json.tmp").exists());
}

#[test]
fn varias_mudancas_seguidas_viram_uma_gravacao_so() {
    let pasta = Pasta::nova("varias");
    let mut c = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    for (i, tema) in ["noite", "ocre", "azul"].into_iter().enumerate() {
        c.definir_aparencia(Some(tema), None, None);
        quadro(&mut c, &ctx, 1.0 + i as f64 * 0.1);
    }
    assert!(ler_arquivo(&pasta.arquivo()).is_none_or(|p| p.tema == "salvia"));
    quadro(&mut c, &ctx, 4.0);
    assert_eq!(ler_arquivo(&pasta.arquivo()).expect("teste").tema, "azul");
}

#[test]
fn fechar_a_janela_grava_na_hora() {
    let pasta = Pasta::nova("saida");
    let mut c = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    c.definir_aparencia(Some("grafite"), None, None);
    quadro(&mut c, &ctx, 0.1);
    // Pedido de fechar: grava sem esperar o debounce.
    let mut raw = entrada(0.2, Vec::new(), Modifiers::NONE);
    raw.viewports
        .entry(egui::ViewportId::ROOT)
        .or_default()
        .events
        .push(egui::ViewportEvent::Close);
    quadro_com(&mut c, &ctx, raw);
    assert_eq!(
        ler_arquivo(&pasta.arquivo()).expect("teste").tema,
        "grafite"
    );
}

#[test]
fn gravar_agora_e_reabrir_restaura_tema_e_densidade() {
    let pasta = Pasta::nova("roundtrip");
    let config = || AppExemplo::config().arquivo_de_preferencias(pasta.arquivo());
    let mut c = casca_com(config());
    c.definir_aparencia(Some("noite"), Some(Densidade::Compacta), Some(1.25));
    assert_eq!(c.gravar_preferencias_agora(), None);
    let c2 = casca_com(config());
    assert_eq!(c2.tema().tema.id, "noite");
    assert_eq!(c2.tema().densidade, Densidade::Compacta);
    assert!((c2.tema().escala - 1.25).abs() < 1e-6);
}

#[test]
fn erro_de_gravacao_nao_derruba_e_fica_disponivel() {
    let pasta = Pasta::nova("erro");
    // O "arquivo" é uma pasta: não dá para gravar por cima.
    std::fs::create_dir_all(pasta.arquivo()).expect("teste");
    let mut c = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    assert!(c.gravar_preferencias_agora().is_some());
}

// ---- rota ----

#[test]
fn restaura_a_ultima_rota_e_avisa_o_app() {
    let pasta = Pasta::nova("rota");
    let config = || {
        AppExemplo::config()
            .arquivo_de_preferencias(pasta.arquivo())
            .restaurar_rota(true)
    };
    let mut c = casca_com(config());
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    abrir(&ctx, "projeto:alfa");
    quadro(&mut c, &ctx, 0.1);
    assert_eq!(
        c.preferencias().ultima_rota.as_deref(),
        Some("projeto:alfa")
    );
    assert_eq!(c.gravar_preferencias_agora(), None);

    let mut c2 = casca_com(config());
    let ctx2 = egui::Context::default();
    quadro(&mut c2, &ctx2, 0.0);
    assert_eq!(c2.estado.historico.atual(), &Rota::nova("projeto:alfa"));
    assert!(
        c2.app
            .rotas_abertas
            .iter()
            .any(|(r, _)| r.como_texto() == "projeto:alfa"),
        "ao_abrir_rota chegou ao app"
    );
}

#[test]
fn sem_restaurar_rota_o_arquivo_nao_leva_a_rota() {
    let pasta = Pasta::nova("sem-rota");
    let mut c = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    abrir(&ctx, "projeto:alfa");
    quadro(&mut c, &ctx, 0.1);
    c.gravar_preferencias_agora();
    assert_eq!(
        ler_arquivo(&pasta.arquivo()).expect("teste").ultima_rota,
        None
    );
    // Mesmo um arquivo com rota é ignorado se a restauração está desligada.
    let mut p = c.preferencias();
    p.ultima_rota = Some("contatos".into());
    gravar_arquivo(&pasta.arquivo(), &p).expect("teste");
    let mut c2 = casca_com(AppExemplo::config().arquivo_de_preferencias(pasta.arquivo()));
    quadro(&mut c2, &egui::Context::default(), 0.0);
    assert_eq!(c2.estado.historico.atual(), &Rota::nova("inicio"));
}

// ---- zoom ----

fn ctrl_menos() -> Vec<Event> {
    vec![Event::Key {
        key: Key::Minus,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]
}

#[test]
fn ctrl_menos_e_percebido_e_vira_escala_sem_laco() {
    let mut c = casca_com(AppExemplo::config());
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    quadro(&mut c, &ctx, 0.1);
    assert!((c.tema().escala - 1.0).abs() < 1e-6);
    let antes = c.app.preferencias_gravadas.len();

    quadro_com(&mut c, &ctx, entrada(0.2, ctrl_menos(), Modifiers::COMMAND));
    quadro(&mut c, &ctx, 0.3);
    quadro(&mut c, &ctx, 0.4);
    let zoom = ctx.zoom_factor();
    assert!(zoom < 1.0, "o egui reduziu o zoom: {zoom}");
    assert!((c.tema().escala - zoom).abs() < 1e-3, "escala segue o zoom");
    assert!((c.preferencias().escala - zoom).abs() < 1e-3);
    assert_eq!(c.app.preferencias_gravadas.len(), antes + 1, "um aviso só");

    // Estável: mais quadros não mexem em nada.
    for i in 5..9 {
        quadro(&mut c, &ctx, f64::from(i) * 0.1);
    }
    assert!((ctx.zoom_factor() - zoom).abs() < 1e-6);
    assert_eq!(c.app.preferencias_gravadas.len(), antes + 1);
}

#[test]
fn pedido_de_escala_continua_valendo_e_nao_e_desfeito_pelo_acompanhamento() {
    let mut c = casca_com(AppExemplo::config());
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    bancada_casca::pedir(&ctx, bancada_casca::Pedido::Escala(1.5));
    quadro(&mut c, &ctx, 0.1);
    quadro(&mut c, &ctx, 0.2);
    quadro(&mut c, &ctx, 0.3);
    assert!((ctx.zoom_factor() - 1.5).abs() < 1e-6);
    assert!((c.tema().escala - 1.5).abs() < 1e-6);
}

#[test]
fn acompanhar_zoom_desligado_deixa_a_escala_como_antes() {
    let mut c = casca_com(AppExemplo::config().acompanhar_zoom(false));
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    quadro(&mut c, &ctx, 0.1);
    ctx.set_zoom_factor(1.4);
    quadro(&mut c, &ctx, 0.2);
    assert!((c.tema().escala - 1.0).abs() < 1e-6);
}

// ---- janela ----

fn com_janela(tempo: f64, largura: f32, altura: f32, maximizada: bool) -> RawInput {
    let mut raw = entrada(tempo, Vec::new(), Modifiers::NONE);
    let info = raw.viewports.entry(egui::ViewportId::ROOT).or_default();
    info.inner_rect = Some(Rect::from_min_size(pos2(40.0, 60.0), vec2(largura, altura)));
    info.outer_rect = Some(Rect::from_min_size(pos2(30.0, 30.0), vec2(largura, altura)));
    info.maximized = Some(maximizada);
    raw
}

#[test]
fn lembra_tamanho_e_posicao_depois_de_assentar_e_nao_a_cada_quadro() {
    let pasta = Pasta::nova("janela");
    let mut c = casca_com(
        AppExemplo::config()
            .arquivo_de_preferencias(pasta.arquivo())
            .lembrar_janela(true),
    );
    let ctx = egui::Context::default();
    // O usuário arrasta a borda: um tamanho novo por quadro.
    for i in 0..10 {
        let tempo = f64::from(i) * 0.05;
        quadro_com(
            &mut c,
            &ctx,
            com_janela(tempo, 1000.0 + i as f32, 700.0, false),
        );
    }
    assert_eq!(c.preferencias().janela, None, "ainda arrastando");
    assert!(c.app.preferencias_gravadas.is_empty());
    quadro_com(&mut c, &ctx, com_janela(2.0, 1009.0, 700.0, false));
    let j = c.preferencias().janela.expect("assentou");
    assert_eq!((j.largura, j.altura), (1009.0, 700.0));
    assert_eq!((j.x, j.y), (Some(30.0), Some(30.0)));
    assert!(!j.maximizada);
    quadro_com(&mut c, &ctx, com_janela(4.0, 1009.0, 700.0, false));
    assert_eq!(
        ler_arquivo(&pasta.arquivo()).expect("teste").janela,
        Some(j)
    );
}

#[test]
fn maximizada_guarda_o_tamanho_restaurado() {
    let mut c = casca_com(AppExemplo::config().lembrar_janela(true));
    let ctx = egui::Context::default();
    quadro_com(&mut c, &ctx, com_janela(0.0, 1000.0, 700.0, false));
    quadro_com(&mut c, &ctx, com_janela(1.0, 1000.0, 700.0, false));
    quadro_com(&mut c, &ctx, com_janela(2.0, 1920.0, 1080.0, true));
    quadro_com(&mut c, &ctx, com_janela(3.0, 1920.0, 1080.0, true));
    let j = c.preferencias().janela.expect("teste");
    assert!(j.maximizada);
    assert_eq!((j.largura, j.altura), (1000.0, 700.0));
}

#[test]
fn janela_do_arquivo_alimenta_a_abertura() {
    let pasta = Pasta::nova("janela-volta");
    let p = Preferencias {
        janela: Some(JanelaSalva {
            largura: 1111.0,
            altura: 777.0,
            x: Some(5.0),
            y: Some(6.0),
            maximizada: true,
        }),
        ..Default::default()
    };
    gravar_arquivo(&pasta.arquivo(), &p).expect("teste");
    let c = casca_com(
        AppExemplo::config()
            .arquivo_de_preferencias(pasta.arquivo())
            .lembrar_janela(true),
    );
    assert_eq!(c.preferencias().janela, p.janela);
    let vp = p
        .janela
        .expect("teste")
        .aplicar(egui::ViewportBuilder::default());
    assert_eq!(vp.inner_size, Some(vec2(1111.0, 777.0)));
    assert_eq!(vp.position, Some(pos2(5.0, 6.0)));
    assert_eq!(vp.maximized, Some(true));
}

// ---- paleta por Tom na casca ----

#[test]
fn cor_do_tom_pelo_contexto_acompanha_o_tema_ativo() {
    let mut c = casca_com(AppExemplo::config());
    let ctx = egui::Context::default();
    quadro(&mut c, &ctx, 0.0);
    quadro(&mut c, &ctx, 0.1);
    let claro = TemaAtivo::cor_do_tom(&ctx, Tom::Perigo);
    c.definir_aparencia(Some("noite"), None, None);
    quadro(&mut c, &ctx, 0.2);
    let escuro = TemaAtivo::cor_do_tom(&ctx, Tom::Perigo);
    assert_ne!(claro, escuro);
    for tom in [
        Tom::Neutro,
        Tom::Info,
        Tom::Sucesso,
        Tom::Aviso,
        Tom::Perigo,
    ] {
        assert!(
            TemaAtivo::cor_do_tom(&ctx, tom).contraste() >= 4.5,
            "{tom:?}"
        );
    }
}

#[test]
fn tema_gravado_que_sumiu_cai_no_tema_inicial_do_app() {
    let mut config = bancada_casca::ConfigCasca::padrao("T");
    config.tema_inicial = "estudio-escuro".into();
    let mut c = bancada_casca::Casca::nova(AppExemplo::novo(), config).expect("casca");
    c.definir_aparencia(Some("tema-que-nao-existe"), None, None);
    assert_eq!(c.preferencias().tema, "estudio-escuro");
}
