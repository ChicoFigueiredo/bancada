//! O topo por item (`ItemNavegacao::com_topo`) e o quarto nível do menu lateral, sem janela.

mod comum;

use std::sync::{Arc, Mutex};

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, Elo, EstiloMenu, GrupoNavegacao, ItemNavegacao, Local, Pedido,
    Rota, ids, pedir,
};
use comum::app_exemplo::AppExemplo;

type Registro = Arc<Mutex<Vec<String>>>;

/// Grupo "Cursos" (topo do grupo) > Curso (topo) > Seção (topo) > Aula > Exercício > Passo.
/// O "Passo" é o quinto nível e não deve aparecer.
struct AppQuatro {
    registro: Registro,
}

impl AppCasca for AppQuatro {
    fn acoes(&self) -> Vec<Acao> {
        Vec::new()
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        let passo = ItemNavegacao::novo("p", "Passo", "");
        let exercicio = ItemNavegacao::novo("e", "Exercício", "").filhos(vec![passo]);
        let aula = ItemNavegacao::novo("a", "Aula", "").filhos(vec![exercicio]);
        let secao = ItemNavegacao::novo("s", "Seção", "")
            .com_topo("topo-secao")
            .filhos(vec![aula]);
        let curso = ItemNavegacao::novo("c", "Curso", "")
            .com_topo("topo-curso")
            .filhos(vec![secao]);
        vec![
            GrupoNavegacao::novo("Cursos", vec![curso, ItemNavegacao::novo("x", "Solto", "")])
                .id("cursos")
                .com_topo("topo-grupo"),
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
    fn desenhar_topo_do_grupo(&mut self, _ui: &mut egui::Ui, id: &str) {
        self.registro.lock().expect("registro").push(id.to_owned());
    }
}

fn entrada(eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    }
}

fn quadro(c: &mut Casca<AppQuatro>, ctx: &egui::Context, eventos: Vec<Event>) {
    ctx.run_ui(entrada(eventos), |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn assentar(c: &mut Casca<AppQuatro>, ctx: &egui::Context) {
    for _ in 0..3 {
        quadro(c, ctx, Vec::new());
    }
}

fn clicar(c: &mut Casca<AppQuatro>, ctx: &egui::Context, rotulo: &str) {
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

fn com_estilo(estilo: EstiloMenu) -> (Casca<AppQuatro>, egui::Context, Registro) {
    let registro = Registro::default();
    let app = AppQuatro {
        registro: Arc::clone(&registro),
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
    (c, ctx, registro)
}

/// O que o app desenhou num quadro, na ordem.
fn um_quadro(c: &mut Casca<AppQuatro>, ctx: &egui::Context, r: &Registro) -> Vec<String> {
    r.lock().expect("registro").clear();
    quadro(c, ctx, Vec::new());
    r.lock().expect("registro").clone()
}

fn rotulos(c: &Casca<AppQuatro>) -> Vec<String> {
    c.estado
        .linhas_do_menu()
        .iter()
        .map(|l| l.rotulo.clone())
        .collect()
}

#[test]
fn submenus_chama_o_topo_do_item_ao_entrar_e_ao_descer_a_um_neto() {
    let (mut c, ctx, r) = com_estilo(EstiloMenu::Submenus);
    assert_eq!(
        um_quadro(&mut c, &ctx, &r),
        ["topo-grupo"],
        "na raiz, só o do grupo"
    );

    clicar(&mut c, &ctx, "Curso");
    assert_eq!(um_quadro(&mut c, &ctx, &r), ["topo-grupo", "topo-curso"]);

    clicar(&mut c, &ctx, "Seção");
    // Sem repetir: cada topo uma vez, o do grupo primeiro.
    assert_eq!(
        um_quadro(&mut c, &ctx, &r),
        ["topo-grupo", "topo-curso", "topo-secao"]
    );

    clicar(&mut c, &ctx, "Aula");
    assert_eq!(
        um_quadro(&mut c, &ctx, &r),
        ["topo-grupo", "topo-curso", "topo-secao"],
        "no neto o topo do item continua"
    );
    assert_eq!(rotulos(&c), ["‹ Aula", "Exercício"]);
}

#[test]
fn submenus_mostra_voltar_do_pai_em_cada_nivel() {
    let (mut c, ctx, _r) = com_estilo(EstiloMenu::Submenus);
    clicar(&mut c, &ctx, "Curso");
    assert_eq!(rotulos(&c), ["‹ Curso", "Seção"]);
    clicar(&mut c, &ctx, "Seção");
    assert_eq!(rotulos(&c), ["‹ Seção", "Aula"]);
    clicar(&mut c, &ctx, "Aula");
    assert_eq!(rotulos(&c), ["‹ Aula", "Exercício"]);
    // O quarto nível é folha: tocar nele não entra em nada.
    clicar(&mut c, &ctx, "‹ Aula");
    assert_eq!(rotulos(&c), ["‹ Seção", "Aula"]);
}

#[test]
fn acordeao_chama_o_topo_do_item_aberto_e_nao_do_fechado() {
    let (mut c, ctx, r) = com_estilo(EstiloMenu::Acordeao);
    assert_eq!(um_quadro(&mut c, &ctx, &r), ["topo-grupo"], "item fechado");

    clicar(&mut c, &ctx, "Curso");
    assert_eq!(um_quadro(&mut c, &ctx, &r), ["topo-grupo", "topo-curso"]);

    clicar(&mut c, &ctx, "Seção");
    assert_eq!(
        um_quadro(&mut c, &ctx, &r),
        ["topo-grupo", "topo-curso", "topo-secao"]
    );

    // Fecha o Curso: os topos dele e dos itens de dentro somem.
    c.estado.menu.definir("cursos>c", false);
    assert_eq!(um_quadro(&mut c, &ctx, &r), ["topo-grupo"]);
}

#[test]
fn plano_chama_o_topo_do_item_sempre_antes_dos_filhos() {
    let (mut c, ctx, r) = com_estilo(EstiloMenu::Plano);
    assert_eq!(
        um_quadro(&mut c, &ctx, &r),
        ["topo-grupo", "topo-curso", "topo-secao"]
    );
}

#[test]
fn o_quarto_nivel_aparece_e_o_quinto_nao() {
    let (mut c, ctx, _r) = com_estilo(EstiloMenu::Plano);
    let v = rotulos(&c);
    for esperado in ["Curso", "Seção", "Aula", "Exercício"] {
        assert!(v.contains(&esperado.to_owned()), "{esperado} em {v:?}");
    }
    assert!(!v.contains(&"Passo".to_owned()), "5º nível: {v:?}");

    // Acordeão: abre até o 4º.
    pedir(&ctx, Pedido::Executar(ids::MENU_ACORDEAO.into()));
    assentar(&mut c, &ctx);
    for rotulo in ["Curso", "Seção", "Aula"] {
        clicar(&mut c, &ctx, rotulo);
    }
    let v = rotulos(&c);
    assert!(v.contains(&"Exercício".to_owned()), "{v:?}");
    assert!(!v.contains(&"Passo".to_owned()), "{v:?}");
}

#[test]
fn o_quinto_nivel_gera_o_aviso() {
    let app = AppQuatro {
        registro: Registro::default(),
    };
    let erros = bancada_casca::navegacao::validar(&app.navegacao());
    assert_eq!(erros.len(), 1, "{erros:?}");
    assert!(erros[0].contains("abaixo do quarto"), "{erros:?}");
}
