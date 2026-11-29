//! O menu de contexto (botão direito) por item do menu lateral, sem janela.

mod comum;

use std::sync::{Arc, Mutex};

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, Elo, EstiloMenu, GrupoNavegacao, ItemNavegacao, Local, Pedido,
    Rota, ids, pedir,
};
use comum::app_exemplo::AppExemplo;

type Registro = Arc<Mutex<Vec<String>>>;

/// Grupo > Curso > Seção > Aula (3 níveis) e um item solto. Só `querem` têm menu.
struct AppMenu {
    querem: Vec<&'static str>,
    chamadas: Registro,
}

impl AppCasca for AppMenu {
    fn acoes(&self) -> Vec<Acao> {
        Vec::new()
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        let aula = ItemNavegacao::novo("a", "Aula", "");
        let secao = ItemNavegacao::novo("s", "Seção", "").filhos(vec![aula]);
        let curso = ItemNavegacao::novo("c", "Curso", "").filhos(vec![secao]);
        vec![
            GrupoNavegacao::novo("Cursos", vec![curso, ItemNavegacao::novo("x", "Solto", "")])
                .id("cursos"),
        ]
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("x")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
    fn item_tem_menu_de_contexto(&self, rota: &Rota) -> bool {
        self.querem.contains(&rota.como_texto())
    }
    fn menu_de_contexto_do_item(&mut self, ui: &mut egui::Ui, rota: &Rota) {
        self.chamadas
            .lock()
            .expect("registro")
            .push(rota.como_texto().to_owned());
        ui.label("Menu do item");
    }
}

/// App que não implementa nada de menu de contexto: vale o padrão.
struct AppPadrao;

impl AppCasca for AppPadrao {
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
        Rota::nova("x")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
}

fn entrada(eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    }
}

fn quadro(c: &mut Casca<AppMenu>, ctx: &egui::Context, eventos: Vec<Event>) {
    ctx.run_ui(entrada(eventos), |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn assentar(c: &mut Casca<AppMenu>, ctx: &egui::Context) {
    for _ in 0..3 {
        quadro(c, ctx, Vec::new());
    }
}

fn botao_direito(c: &mut Casca<AppMenu>, ctx: &egui::Context, rotulo: &str) {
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
        button: PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    quadro(c, ctx, vec![Event::PointerMoved(pos)]);
    quadro(c, ctx, vec![botao(true)]);
    quadro(c, ctx, vec![botao(false)]);
    assentar(c, ctx);
}

fn montar(
    estilo: EstiloMenu,
    querem: Vec<&'static str>,
) -> (Casca<AppMenu>, egui::Context, Registro) {
    let chamadas = Registro::default();
    let app = AppMenu {
        querem,
        chamadas: Arc::clone(&chamadas),
    };
    let mut c = Casca::nova(app, AppExemplo::config()).expect("tokens do exemplo");
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    let id = match estilo {
        EstiloMenu::Plano => ids::MENU_PLANO,
        EstiloMenu::Acordeao => ids::MENU_ACORDEAO,
        EstiloMenu::Submenus => ids::MENU_SUBMENUS,
    };
    pedir(&ctx, Pedido::Executar(id.into()));
    assentar(&mut c, &ctx);
    (c, ctx, chamadas)
}

fn chamadas(r: &Registro) -> Vec<String> {
    let mut v = r.lock().expect("registro").clone();
    v.dedup();
    v
}

#[test]
fn o_padrao_nao_quer_menu_e_nao_desenha_nada() {
    let mut app = AppPadrao;
    assert!(!app.item_tem_menu_de_contexto(&Rota::nova("qualquer")));
    let ctx = egui::Context::default();
    ctx.run_ui(RawInput::default(), |ui| {
        app.menu_de_contexto_do_item(ui, &Rota::nova("qualquer"));
    })
    .drop_without_applying_deltas();
}

#[test]
fn app_sem_menu_nao_e_chamado_com_botao_direito() {
    let (mut c, ctx, r) = montar(EstiloMenu::Plano, Vec::new());
    botao_direito(&mut c, &ctx, "Solto");
    assert!(chamadas(&r).is_empty());
}

#[test]
fn plano_chama_o_hook_so_do_item_que_quer() {
    let (mut c, ctx, r) = montar(EstiloMenu::Plano, vec!["s"]);
    botao_direito(&mut c, &ctx, "Solto");
    assert!(chamadas(&r).is_empty(), "Solto não quer menu");
    botao_direito(&mut c, &ctx, "Seção");
    assert_eq!(chamadas(&r), ["s"]);
}

#[test]
fn acordeao_chama_o_hook_do_item_com_filhos() {
    let (mut c, ctx, r) = montar(EstiloMenu::Acordeao, vec!["c"]);
    botao_direito(&mut c, &ctx, "Curso");
    assert_eq!(chamadas(&r), ["c"]);
}

#[test]
fn plano_chama_o_hook_em_qualquer_profundidade() {
    let (mut c, ctx, r) = montar(EstiloMenu::Plano, vec!["a"]);
    botao_direito(&mut c, &ctx, "Aula");
    assert_eq!(chamadas(&r), ["a"]);
}

#[test]
fn submenus_chama_o_hook_na_raiz() {
    let (mut c, ctx, r) = montar(EstiloMenu::Submenus, vec!["c"]);
    botao_direito(&mut c, &ctx, "Curso");
    assert_eq!(chamadas(&r), ["c"]);
}
