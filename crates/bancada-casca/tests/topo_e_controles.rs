//! O topo do grupo do menu lateral (`GrupoNavegacao::com_topo`) e os controles à direita da
//! trilha (`AppCasca::desenhar_controles_da_trilha`), sem janela.

mod comum;

use std::sync::{Arc, Mutex};

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, Elo, EstiloMenu, GrupoNavegacao, ItemNavegacao, Local, Pedido,
    Rota, ids, pedir,
};
use comum::app_exemplo::AppExemplo;

type Registro = Arc<Mutex<Vec<String>>>;

/// Dois grupos: "Curso" (com topo e filhos) e "Livre" (sem topo). Registra o que a casca chama.
struct AppTopo {
    registro: Registro,
    com_topo: bool,
}

impl AppCasca for AppTopo {
    fn acoes(&self) -> Vec<Acao> {
        Vec::new()
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        let curso = GrupoNavegacao::novo(
            "Curso",
            vec![
                ItemNavegacao::novo("c:intro", "Introdução", ""),
                ItemNavegacao::pasta("Módulo 1", "")
                    .filhos(vec![ItemNavegacao::novo("c:m1:a", "Aula 1", "")]),
            ],
        )
        .id("curso")
        .recolhivel();
        let curso = if self.com_topo {
            curso.com_topo("seletor-de-curso")
        } else {
            curso
        };
        vec![
            curso,
            GrupoNavegacao::novo("Livre", vec![ItemNavegacao::novo("l:a", "Livre A", "")]),
        ]
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("c:intro")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
    fn desenhar_topo_do_grupo(&mut self, _ui: &mut egui::Ui, id: &str) {
        self.registro
            .lock()
            .expect("registro")
            .push(format!("topo:{id}"));
    }
    fn desenhar_controles_da_trilha(&mut self, _ui: &mut egui::Ui, rota: &Rota, local: Local) {
        self.registro
            .lock()
            .expect("registro")
            .push(format!("trilha:{rota}:{local:?}"));
    }
}

fn entrada(eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    }
}

fn quadro<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context, eventos: Vec<Event>) {
    ctx.run_ui(entrada(eventos), |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn assentar<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context) {
    for _ in 0..3 {
        quadro(c, ctx, Vec::new());
    }
}

fn clicar<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context, rotulo: &str) {
    let pos = c
        .estado
        .linhas_do_menu()
        .iter()
        .find(|l| l.rotulo == rotulo)
        .unwrap_or_else(|| panic!("sem a linha “{rotulo}”"))
        .rect
        .center();
    let botao = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    quadro(c, ctx, vec![Event::PointerMoved(pos)]);
    quadro(c, ctx, vec![botao(true)]);
    quadro(c, ctx, vec![botao(false)]);
    assentar(c, ctx);
}

fn app(com_topo: bool) -> (Casca<AppTopo>, egui::Context, Registro) {
    let registro = Registro::default();
    let app = AppTopo {
        registro: Arc::clone(&registro),
        com_topo,
    };
    let mut c = Casca::nova(app, AppExemplo::config()).expect("tokens do exemplo");
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    (c, ctx, registro)
}

fn com_estilo(com_topo: bool, estilo: EstiloMenu) -> (Casca<AppTopo>, egui::Context, Registro) {
    let (mut c, ctx, registro) = app(com_topo);
    let id = match estilo {
        EstiloMenu::Plano => ids::MENU_PLANO,
        EstiloMenu::Acordeao => ids::MENU_ACORDEAO,
        EstiloMenu::Submenus => ids::MENU_SUBMENUS,
    };
    pedir(&ctx, Pedido::Executar(id.into()));
    assentar(&mut c, &ctx);
    registro.lock().expect("registro").clear();
    (c, ctx, registro)
}

fn chamadas(r: &Registro, prefixo: &str) -> usize {
    r.lock()
        .expect("registro")
        .iter()
        .filter(|c| c.starts_with(prefixo))
        .count()
}

fn rotulos<A: AppCasca>(c: &Casca<A>) -> Vec<String> {
    c.estado
        .linhas_do_menu()
        .iter()
        .map(|l| l.rotulo.clone())
        .collect()
}

#[test]
fn plano_chama_o_topo_com_o_id_do_grupo_aberto() {
    let (mut c, ctx, r) = com_estilo(true, EstiloMenu::Plano);
    quadro(&mut c, &ctx, Vec::new());
    let v = r.lock().expect("registro").clone();
    assert!(v.contains(&"topo:seletor-de-curso".to_owned()), "{v:?}");
    // Só o grupo com topo chama (um por quadro).
    assert_eq!(chamadas(&r, "topo:"), 1);
}

#[test]
fn acordeao_chama_o_topo_aberto_e_nao_o_recolhido() {
    let (mut c, ctx, r) = com_estilo(true, EstiloMenu::Acordeao);
    quadro(&mut c, &ctx, Vec::new());
    assert_eq!(chamadas(&r, "topo:seletor-de-curso"), 1);
    // Recolhe o grupo: o topo some.
    clicar(&mut c, &ctx, "Curso");
    r.lock().expect("registro").clear();
    quadro(&mut c, &ctx, Vec::new());
    assert_eq!(
        chamadas(&r, "topo:"),
        0,
        "grupo recolhido não desenha o topo"
    );
}

#[test]
fn plano_recolhivel_recolhido_nao_chama_o_topo() {
    let (mut c, ctx, r) = com_estilo(true, EstiloMenu::Plano);
    clicar(&mut c, &ctx, "Curso");
    r.lock().expect("registro").clear();
    quadro(&mut c, &ctx, Vec::new());
    assert_eq!(chamadas(&r, "topo:"), 0);
}

#[test]
fn submenus_mantem_o_topo_dentro_do_item_com_filhos() {
    let (mut c, ctx, r) = com_estilo(true, EstiloMenu::Submenus);
    clicar(&mut c, &ctx, "Módulo 1");
    assert!(
        rotulos(&c).contains(&"‹ Módulo 1".to_owned()),
        "{:?}",
        rotulos(&c)
    );
    r.lock().expect("registro").clear();
    quadro(&mut c, &ctx, Vec::new());
    assert_eq!(
        chamadas(&r, "topo:seletor-de-curso"),
        1,
        "topo no alto do painel"
    );
}

#[test]
fn controles_da_trilha_chegam_com_a_rota_atual() {
    let (mut c, ctx, r) = app(true);
    r.lock().expect("registro").clear();
    quadro(&mut c, &ctx, Vec::new());
    let v = r.lock().expect("registro").clone();
    assert!(v.contains(&"trilha:c:intro:Centro".to_owned()), "{v:?}");
    pedir(
        &ctx,
        Pedido::Abrir {
            rota: "l:a".into(),
            local: Local::Centro,
        },
    );
    assentar(&mut c, &ctx);
    r.lock().expect("registro").clear();
    quadro(&mut c, &ctx, Vec::new());
    let v = r.lock().expect("registro").clone();
    assert!(v.contains(&"trilha:l:a:Centro".to_owned()), "{v:?}");
}

#[test]
fn sem_topo_o_menu_desenha_as_mesmas_linhas_de_antes() {
    let (mut sem, ctx1, r) = app(false);
    let (mut com, ctx2, _) = app(true);
    quadro(&mut sem, &ctx1, Vec::new());
    quadro(&mut com, &ctx2, Vec::new());
    assert_eq!(chamadas(&r, "topo:"), 0, "sem `com_topo` nada é chamado");
    let esperado = [
        "Curso",
        "Introdução",
        "Módulo 1",
        "Aula 1",
        "Livre",
        "Livre A",
    ];
    assert_eq!(rotulos(&sem), esperado);
    // O topo é desenhado pelo app, não é linha do menu: o modelo continua o mesmo.
    assert_eq!(rotulos(&com), esperado);
}
