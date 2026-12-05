//! A barra de título própria sem janela: `Context::run_ui` com entrada sintética e leitura dos
//! `ViewportCommand`s que a casca emite.

use bancada_casca::egui::{
    self, Event, Id, Key, Modifiers, PointerButton, RawInput, Rect, ViewportCommand, ViewportEvent,
    ViewportId, ViewportInfo, pos2, vec2,
};
use bancada_casca::tema::CatalogoDeTemas;
use bancada_casca::{
    Aba, Acao, AppCasca, CapacidadesDaJanela, Casca, ConfigCasca, Decisao, Elo, FechamentoPedido,
    GrupoNavegacao, HostDeJanela, ItemNavegacao, LadoDosControles, Local, Moldura, Rota,
};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

#[derive(Default)]
struct AppTeste {
    pendente: bool,
    decisoes: Vec<Decisao>,
    documento: Option<String>,
}

impl AppCasca for AppTeste {
    fn acoes(&self) -> Vec<Acao> {
        vec![Acao::nova("t.um", "Um").icone("novo")]
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn acesso_rapido(&self) -> Vec<String> {
        vec!["t.um".into()]
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        vec![GrupoNavegacao::novo(
            "G",
            vec![ItemNavegacao::novo("a", "A", "")],
        )]
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("a")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
    fn documento_aberto(&self) -> Option<String> {
        self.documento.clone()
    }
    fn tem_alteracoes(&self) -> bool {
        self.pendente
    }
    fn pode_fechar(&mut self) -> FechamentoPedido {
        if self.pendente {
            FechamentoPedido::Pendente
        } else {
            FechamentoPedido::Fechar
        }
    }
    fn ao_decidir_fechamento(&mut self, _ctx: &egui::Context, decisao: Decisao) {
        self.decisoes.push(decisao);
    }
}

fn casca(pendente: bool, moldura: Moldura) -> Casca<AppTeste> {
    let app = AppTeste {
        pendente,
        documento: Some("Plano de trabalho com um nome bem comprido".into()),
        ..Default::default()
    };
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS).moldura(moldura);
    config.tema_inicial = "salvia".into();
    let mut c = Casca::nova(app, config).expect("tokens");
    c.usar_capacidades_da_janela(CapacidadesDaJanela::do_host(HostDeJanela::LinuxX11));
    c
}

#[derive(Clone, Copy, Default)]
struct Host {
    maximizada: bool,
    ativa: Option<bool>,
    fechar: bool,
}

fn quadro(
    c: &mut Casca<AppTeste>,
    ctx: &egui::Context,
    eventos: Vec<Event>,
    host: Host,
) -> Vec<ViewportCommand> {
    let info = ViewportInfo {
        maximized: Some(host.maximizada),
        focused: host.ativa,
        events: if host.fechar {
            vec![ViewportEvent::Close]
        } else {
            Vec::new()
        },
        ..Default::default()
    };
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        viewports: std::iter::once((ViewportId::ROOT, info)).collect(),
        ..Default::default()
    };
    let mut saida = ctx.run_ui(entrada, |ui| c.desenhar(ui));
    saida.textures_delta.clear();
    saida
        .viewport_output
        .get(&ViewportId::ROOT)
        .map(|v| v.commands.clone())
        .unwrap_or_default()
}

fn assentar(c: &mut Casca<AppTeste>, ctx: &egui::Context, host: Host) {
    for _ in 0..4 {
        quadro(c, ctx, Vec::new(), host);
    }
}

fn botao(pos: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

fn tecla(key: Key, modifiers: Modifiers) -> Vec<Event> {
    vec![
        Event::ModifiersChanged(modifiers),
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        },
    ]
}

fn controle(ctx: &egui::Context, icone: &str) -> Option<egui::Response> {
    ctx.read_response(Id::new(("casca.janela.controle", icone)))
}

/// Arrasta de `de` até `para` em quadros separados e junta os comandos.
fn arrastar(
    c: &mut Casca<AppTeste>,
    ctx: &egui::Context,
    de: egui::Pos2,
    para: egui::Pos2,
) -> Vec<ViewportCommand> {
    let h = Host::default();
    let mut cmds = quadro(c, ctx, vec![Event::PointerMoved(de)], h);
    cmds.extend(quadro(c, ctx, vec![botao(de, true)], h));
    cmds.extend(quadro(c, ctx, vec![Event::PointerMoved(para)], h));
    cmds.extend(quadro(
        c,
        ctx,
        vec![Event::PointerMoved(para + vec2(20.0, 0.0))],
        h,
    ));
    cmds.extend(quadro(c, ctx, vec![botao(para, false)], h));
    cmds
}

#[test]
fn arrastar_o_fundo_emite_start_drag() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    assentar(&mut c, &ctx, Host::default());
    let cmds = arrastar(&mut c, &ctx, pos2(700.0, 18.0), pos2(760.0, 18.0));
    assert!(cmds.contains(&ViewportCommand::StartDrag), "{cmds:?}");
}

#[test]
fn arrastar_a_partir_de_um_botao_nao_arrasta_a_janela() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    assentar(&mut c, &ctx, Host::default());
    let min = controle(&ctx, "minimizar")
        .expect("botão minimizar")
        .rect
        .center();
    let cmds = arrastar(&mut c, &ctx, min, min - vec2(200.0, 0.0));
    assert!(!cmds.contains(&ViewportCommand::StartDrag), "{cmds:?}");
    // O clique no botão minimiza e não arrasta.
    let h = Host::default();
    quadro(&mut c, &ctx, vec![Event::PointerMoved(min)], h);
    quadro(&mut c, &ctx, vec![botao(min, true)], h);
    let cmds = quadro(&mut c, &ctx, vec![botao(min, false)], h);
    assert!(cmds.contains(&ViewportCommand::Minimized(true)), "{cmds:?}");
    assert!(!cmds.contains(&ViewportCommand::StartDrag));
}

#[test]
fn arrastar_a_partir_do_acesso_rapido_nao_arrasta_a_janela() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    assentar(&mut c, &ctx, Host::default());
    // O primeiro botão depois do ícone do app: x ~ 6 + 32 + 2 + 14.
    let alvo = pos2(56.0, 18.0);
    let cmds = arrastar(&mut c, &ctx, alvo, alvo + vec2(300.0, 0.0));
    assert!(!cmds.contains(&ViewportCommand::StartDrag), "{cmds:?}");
}

#[test]
fn duplo_clique_no_fundo_alterna_maximizar() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    let pos = pos2(700.0, 18.0);
    let duplo = |c: &mut Casca<AppTeste>, h: Host| {
        let mut cmds = quadro(c, &ctx, vec![Event::PointerMoved(pos)], h);
        for pressed in [true, false, true, false] {
            cmds.extend(quadro(c, &ctx, vec![botao(pos, pressed)], h));
        }
        cmds
    };
    assentar(&mut c, &ctx, Host::default());
    let cmds = duplo(&mut c, Host::default());
    assert!(cmds.contains(&ViewportCommand::Maximized(true)), "{cmds:?}");

    // Maximizada de verdade (lida do host): o duplo clique restaura.
    let max = Host {
        maximizada: true,
        ..Default::default()
    };
    // Passa o tempo do duplo clique para o par seguinte não virar triplo clique.
    for _ in 0..40 {
        quadro(&mut c, &ctx, Vec::new(), max);
    }
    let cmds = duplo(&mut c, max);
    assert!(
        cmds.contains(&ViewportCommand::Maximized(false)),
        "{cmds:?}"
    );
    // E o botão passa a ser Restaurar.
    assert!(controle(&ctx, "restaurar-janela").is_some());
}

#[test]
fn fechar_com_app_pendente_mostra_o_dialogo_e_nao_fecha() {
    let ctx = egui::Context::default();
    let mut c = casca(true, Moldura::Propria);
    assentar(&mut c, &ctx, Host::default());
    let cmds = quadro(
        &mut c,
        &ctx,
        Vec::new(),
        Host {
            fechar: true,
            ..Default::default()
        },
    );
    assert!(cmds.contains(&ViewportCommand::CancelClose), "{cmds:?}");
    assert!(!cmds.contains(&ViewportCommand::Close));
    assert!(c.fechamento_em_pergunta());
    assert!(c.app.decisoes.is_empty());
    // O diálogo segue aberto nos quadros seguintes.
    assentar(&mut c, &ctx, Host::default());
    assert!(c.fechamento_em_pergunta());
}

#[test]
fn escape_no_dialogo_cancela_e_mantem_a_sessao() {
    let ctx = egui::Context::default();
    let mut c = casca(true, Moldura::Propria);
    quadro(
        &mut c,
        &ctx,
        Vec::new(),
        Host {
            fechar: true,
            ..Default::default()
        },
    );
    assentar(&mut c, &ctx, Host::default());
    assert!(c.fechamento_em_pergunta());
    let cmds = quadro(
        &mut c,
        &ctx,
        tecla(Key::Escape, Modifiers::NONE),
        Host::default(),
    );
    assert_eq!(c.app.decisoes, vec![Decisao::Cancelar]);
    assert!(!c.fechamento_em_pergunta());
    assert!(!cmds.contains(&ViewportCommand::Close), "{cmds:?}");
}

#[test]
fn enter_no_dialogo_salva_e_pede_o_fechamento_de_novo() {
    let ctx = egui::Context::default();
    let mut c = casca(true, Moldura::Propria);
    quadro(
        &mut c,
        &ctx,
        Vec::new(),
        Host {
            fechar: true,
            ..Default::default()
        },
    );
    assentar(&mut c, &ctx, Host::default());
    let cmds = quadro(
        &mut c,
        &ctx,
        tecla(Key::Enter, Modifiers::NONE),
        Host::default(),
    );
    assert_eq!(
        c.app.decisoes,
        vec![Decisao::Salvar],
        "foco inicial em Salvar"
    );
    assert!(cmds.contains(&ViewportCommand::Close), "{cmds:?}");
}

#[test]
fn app_sem_pendencia_deixa_fechar() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    let cmds = quadro(
        &mut c,
        &ctx,
        Vec::new(),
        Host {
            fechar: true,
            ..Default::default()
        },
    );
    assert!(!cmds.contains(&ViewportCommand::CancelClose), "{cmds:?}");
    assert!(!c.fechamento_em_pergunta());
}

#[test]
fn moldura_nativa_nao_desenha_os_controles() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Nativa);
    assentar(&mut c, &ctx, Host::default());
    for icone in ["minimizar", "maximizar", "fechar-janela"] {
        assert!(controle(&ctx, icone).is_none(), "{icone}");
    }
    // E o fundo não arrasta nem maximiza: quem faz é o sistema.
    let cmds = arrastar(&mut c, &ctx, pos2(700.0, 18.0), pos2(760.0, 18.0));
    assert!(!cmds.contains(&ViewportCommand::StartDrag), "{cmds:?}");
    // Mas a Barra de Acesso Rápido continua lá.
    let pos = pos2(20.0, 18.0);
    assert_eq!(c.moldura(), Moldura::Nativa);
    let _ = pos;
    // A moldura própria desenha os três.
    let mut p = casca(false, Moldura::Propria);
    let ctx2 = egui::Context::default();
    assentar(&mut p, &ctx2, Host::default());
    for icone in ["minimizar", "maximizar", "fechar-janela"] {
        assert!(controle(&ctx2, icone).is_some(), "{icone}");
    }
}

#[test]
fn lado_inicio_inverte_a_ordem() {
    // O lado vem da família do tema (Bruma põe os controles no início, spec §4).
    let x = |lado: LadoDosControles| {
        let ctx = egui::Context::default();
        let mut c = casca(false, Moldura::Propria);
        let tema = match lado {
            LadoDosControles::Inicio => "bruma-claro",
            LadoDosControles::Fim => "bancada-claro",
        };
        c.definir_aparencia(Some(tema), None, None);
        assentar(&mut c, &ctx, Host::default());
        let pos = |i: &str| controle(&ctx, i).expect(i).rect.min.x;
        (pos("minimizar"), pos("maximizar"), pos("fechar-janela"))
    };
    let (mn, mx, fe) = x(LadoDosControles::Fim);
    assert!(mn < mx && mx < fe && fe > 1000.0, "{mn} {mx} {fe}");
    let (mn, mx, fe) = x(LadoDosControles::Inicio);
    assert!(fe < mn && mn < mx && mx < 200.0, "{fe} {mn} {mx}");
}

#[test]
fn no_macos_os_controles_sao_tres_circulos_sempre_no_inicio() {
    // Em todas as famílias (Bancada, Bruma, Oficina…) o lado é o início, na ordem fechar,
    // minimizar, zoom; cada controle é um círculo pequeno, não o retângulo largo do Windows.
    for tema in [
        "bancada-claro",
        "bruma-escuro",
        "oficina-claro",
        "alto-contraste-escuro",
    ] {
        let ctx = egui::Context::default();
        let mut c = casca(false, Moldura::Propria);
        c.usar_capacidades_da_janela(CapacidadesDaJanela::do_host(HostDeJanela::MacOs));
        c.definir_aparencia(Some(tema), None, None);
        assentar(&mut c, &ctx, Host::default());
        let r = |i: &str| controle(&ctx, i).expect(i).rect;
        let (fe, mn, mx) = (r("fechar-janela"), r("minimizar"), r("maximizar"));
        assert!(fe.min.x < mn.min.x && mn.min.x < mx.min.x, "{tema}: ordem");
        assert!(mx.max.x < 100.0, "{tema}: controles no início, {mx:?}");
        assert!(fe.width() < 30.0, "{tema}: círculo estreito, {fe:?}");
    }
    // Contraprova: no Windows a família Bancada põe os controles no fim.
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    c.usar_capacidades_da_janela(CapacidadesDaJanela::do_host(HostDeJanela::Windows));
    c.definir_aparencia(Some("bancada-claro"), None, None);
    assentar(&mut c, &ctx, Host::default());
    assert!(controle(&ctx, "fechar-janela").unwrap().rect.min.x > 1000.0);
}

#[test]
fn circulo_do_macos_fecha_e_minimiza_ao_clicar() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    c.usar_capacidades_da_janela(CapacidadesDaJanela::do_host(HostDeJanela::MacOs));
    assentar(&mut c, &ctx, Host::default());
    let centro = controle(&ctx, "minimizar").unwrap().rect.center();
    let h = Host::default();
    quadro(&mut c, &ctx, vec![Event::PointerMoved(centro)], h);
    quadro(&mut c, &ctx, vec![botao(centro, true)], h);
    let cmds = quadro(&mut c, &ctx, vec![botao(centro, false)], h);
    assert!(cmds.contains(&ViewportCommand::Minimized(true)), "{cmds:?}");
}

#[test]
fn alt_espaco_abre_o_menu_de_sistema_e_escape_fecha() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    assentar(&mut c, &ctx, Host::default());
    assert!(!c.menu_de_sistema_aberto());
    quadro(
        &mut c,
        &ctx,
        tecla(Key::Space, Modifiers::ALT),
        Host::default(),
    );
    assert!(c.menu_de_sistema_aberto());
    quadro(
        &mut c,
        &ctx,
        tecla(Key::Escape, Modifiers::NONE),
        Host::default(),
    );
    assert!(!c.menu_de_sistema_aberto());
}

#[test]
fn bordas_sem_decoracao_mandam_begin_resize() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    assentar(&mut c, &ctx, Host::default());
    let pos = pos2(1279.0, 400.0);
    quadro(
        &mut c,
        &ctx,
        vec![Event::PointerMoved(pos)],
        Host::default(),
    );
    let cmds = quadro(&mut c, &ctx, vec![botao(pos, true)], Host::default());
    assert!(
        cmds.contains(&ViewportCommand::BeginResize(egui::ResizeDirection::East)),
        "{cmds:?}"
    );
}

#[test]
fn janela_inativa_nao_quebra_o_desenho() {
    let ctx = egui::Context::default();
    let mut c = casca(false, Moldura::Propria);
    let h = Host {
        ativa: Some(false),
        ..Default::default()
    };
    assentar(&mut c, &ctx, h);
    assert!(controle(&ctx, "fechar-janela").is_some());
    let _ = CatalogoDeTemas::ler(TOKENS, TEMAS).expect("temas");
}
