//! Itens vivos do menu lateral (`marca`, `acao_final`, `monoespacado`), sem janela: o clique no
//! botão do fim executa a Ação do app e não abre a rota; o clique no resto da linha abre a rota.

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, ConfigCasca, Elo, GrupoNavegacao, ItemNavegacao, Local, Rota, Tom,
};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

#[derive(Default)]
struct AppDocs {
    executadas: Vec<String>,
    abertas: Vec<String>,
}

impl AppCasca for AppDocs {
    fn acoes(&self) -> Vec<Acao> {
        vec![Acao::nova("abas.fechar.d1", "Fechar d1")]
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        vec![GrupoNavegacao::novo(
            "Documentos abertos",
            vec![
                ItemNavegacao::novo("notebook/d1", "aula.ipynb", "documento")
                    .marca(Tom::Aviso, "alterado")
                    .acao_final("fechar", "abas.fechar.d1"),
                ItemNavegacao::novo("notebook/d2", "limpo.ipynb", "documento")
                    .acao_final("fechar", "abas.fechar.d2"),
                ItemNavegacao::novo("notebook/d1#c1", "#1  x^2 + 1", "sucesso").monoespacado(),
            ],
        )]
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("notebook/d2")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, id: &str) {
        self.executadas.push(id.to_owned());
    }
    fn ao_abrir_rota(&mut self, _ctx: &egui::Context, rota: &Rota, _local: Local) {
        self.abertas.push(rota.como_texto().to_owned());
    }
}

fn entrada(eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    }
}

fn quadro(c: &mut Casca<AppDocs>, ctx: &egui::Context, eventos: Vec<Event>) {
    ctx.run_ui(entrada(eventos), |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn assentar(c: &mut Casca<AppDocs>, ctx: &egui::Context) {
    for _ in 0..3 {
        quadro(c, ctx, Vec::new());
    }
}

fn clicar_em(c: &mut Casca<AppDocs>, ctx: &egui::Context, pos: egui::Pos2) {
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

fn nova() -> (Casca<AppDocs>, egui::Context) {
    let mut c = Casca::nova(
        AppDocs::default(),
        ConfigCasca::nova("itens-vivos", TOKENS, TEMAS),
    )
    .expect("tokens do exemplo");
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    (c, ctx)
}

fn linha(c: &Casca<AppDocs>, rotulo: &str) -> Rect {
    c.estado
        .linhas_do_menu()
        .iter()
        .find(|l| l.rotulo == rotulo)
        .unwrap_or_else(|| panic!("sem a linha {rotulo}"))
        .rect
}

#[test]
fn o_botao_do_fim_executa_a_acao_e_nao_abre_a_rota() {
    let (mut c, ctx) = nova();
    let r = linha(&c, "aula.ipynb");
    // O botão do fim fica na ponta direita (a linha não tem setinha no estilo Plano).
    clicar_em(&mut c, &ctx, pos2(r.right() - 17.0, r.center().y));
    assert_eq!(c.app.executadas, vec!["abas.fechar.d1".to_owned()]);
    assert!(
        !c.app.abertas.iter().any(|a| a == "notebook/d1"),
        "o clique no × não abre o documento: {:?}",
        c.app.abertas
    );
}

#[test]
fn o_clique_no_resto_da_linha_abre_a_rota_sem_executar_a_acao() {
    let (mut c, ctx) = nova();
    let r = linha(&c, "aula.ipynb");
    clicar_em(&mut c, &ctx, pos2(r.left() + 40.0, r.center().y));
    assert!(c.app.abertas.iter().any(|a| a == "notebook/d1"));
    assert!(c.app.executadas.is_empty());
}

#[test]
fn acao_final_de_uma_acao_que_o_app_nao_lista_e_ignorada() {
    // `abas.fechar.d2` não está em `acoes()`: a casca não executa Ação desconhecida.
    let (mut c, ctx) = nova();
    let r = linha(&c, "limpo.ipynb");
    clicar_em(&mut c, &ctx, pos2(r.right() - 17.0, r.center().y));
    assert!(c.app.executadas.is_empty());
}

#[test]
fn linha_de_celula_monoespacada_abre_a_rota_com_ancora() {
    let (mut c, ctx) = nova();
    let r = linha(&c, "#1  x^2 + 1");
    clicar_em(&mut c, &ctx, r.center());
    assert!(c.app.abertas.iter().any(|a| a == "notebook/d1#c1"));
}

#[test]
fn os_construtores_guardam_marca_acao_e_fonte() {
    let i = ItemNavegacao::novo("r", "R", "")
        .marca(Tom::Aviso, "alterado")
        .acao_final("fechar", "x.fechar")
        .monoespacado();
    assert_eq!(i.marca, Some((Tom::Aviso, "alterado".to_owned())));
    assert_eq!(
        i.acao_final,
        Some(("fechar".to_owned(), "x.fechar".to_owned()))
    );
    assert!(i.monoespacado);
    let limpo = ItemNavegacao::novo("r", "R", "");
    assert!(limpo.marca.is_none() && limpo.acao_final.is_none() && !limpo.monoespacado);
}
