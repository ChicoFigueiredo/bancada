//! A largura do menu lateral é do usuário: o conteúdo (combo largo, rótulo longo) não a muda,
//! ela volta das Preferências e só o arrastar da borda a grava. Sem janela.

mod comum;

use std::sync::{Arc, Mutex};

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, Elo, GrupoNavegacao, ItemNavegacao, Local, Preferencias, Rota,
};
use comum::app_exemplo::AppExemplo;

type Gravadas = Arc<Mutex<Vec<Preferencias>>>;

/// Um grupo com topo que desenha um widget de 600 px e um item de rótulo enorme.
struct AppLargo {
    gravadas: Gravadas,
    topo_largo: bool,
}

impl AppCasca for AppLargo {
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
                ItemNavegacao::novo("c:a", "Introdução", ""),
                ItemNavegacao::novo(
                    "c:b",
                    "Seção com um nome absurdamente longo que não cabe em painel nenhum deste mundo",
                    "",
                ),
            ],
        )
        .id("curso");
        vec![if self.topo_largo {
            curso.com_topo("largo")
        } else {
            curso
        }]
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("c:a")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
    fn desenhar_topo_do_grupo(&mut self, ui: &mut egui::Ui, _id: &str) {
        ui.allocate_space(vec2(600.0, 20.0));
    }
    fn ao_mudar_preferencias(&mut self, p: &Preferencias) {
        self.gravadas.lock().expect("gravadas").push(p.clone());
    }
}

fn quadro(c: &mut Casca<AppLargo>, ctx: &egui::Context, eventos: Vec<Event>) {
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    };
    ctx.run_ui(raw, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn assentar(c: &mut Casca<AppLargo>, ctx: &egui::Context) {
    for _ in 0..3 {
        quadro(c, ctx, Vec::new());
    }
}

fn nova(topo_largo: bool) -> (Casca<AppLargo>, egui::Context, Gravadas) {
    let gravadas = Gravadas::default();
    let app = AppLargo {
        gravadas: Arc::clone(&gravadas),
        topo_largo,
    };
    let c = Casca::nova(app, AppExemplo::config()).expect("tokens do exemplo");
    (c, egui::Context::default(), gravadas)
}

/// Arrasta a borda direita do menu até `x`, soltando no fim.
fn arrastar_borda(c: &mut Casca<AppLargo>, ctx: &egui::Context, x: f32) {
    let borda = c.estado.largura_do_menu();
    let (de, para) = (pos2(borda, 400.0), pos2(x, 400.0));
    let botao = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    quadro(c, ctx, vec![Event::PointerMoved(de)]);
    quadro(c, ctx, vec![botao(de, true)]);
    quadro(c, ctx, vec![Event::PointerMoved(para)]);
    quadro(c, ctx, vec![Event::PointerMoved(para)]);
    quadro(c, ctx, vec![botao(para, false)]);
    assentar(c, ctx);
}

#[test]
fn widget_de_600_px_no_topo_nao_alarga_o_menu() {
    let (mut c, ctx, _) = nova(true);
    assentar(&mut c, &ctx);
    let largura = c.estado.largura_do_menu();
    assert!((largura - 232.0).abs() < 1.0, "largura inicial {largura}");
    for _ in 0..5 {
        quadro(&mut c, &ctx, Vec::new());
        assert_eq!(c.estado.largura_do_menu(), largura, "o menu cresceu");
    }
}

#[test]
fn rotulo_longo_nao_alarga_o_menu_nem_vaza_das_linhas() {
    let (mut c, ctx, _) = nova(false);
    assentar(&mut c, &ctx);
    assert!((c.estado.largura_do_menu() - 232.0).abs() < 1.0);
    for l in c.estado.linhas_do_menu() {
        assert!(l.rect.width() <= 232.0, "linha {} larga demais", l.rotulo);
    }
}

#[test]
fn largura_das_preferencias_volta_e_o_conteudo_nao_a_muda() {
    let (mut c, ctx, _) = nova(true);
    c.aplicar_preferencias(&Preferencias {
        largura_menu: Some(300.0),
        ..Default::default()
    });
    assentar(&mut c, &ctx);
    assert!((c.estado.largura_do_menu() - 300.0).abs() < 1.0);
    assert_eq!(c.preferencias().largura_menu, Some(300.0));
    assentar(&mut c, &ctx);
    assert!((c.estado.largura_do_menu() - 300.0).abs() < 1.0);
}

#[test]
fn largura_fora_da_faixa_e_limitada() {
    let (mut c, ctx, _) = nova(false);
    c.aplicar_preferencias(&Preferencias {
        largura_menu: Some(5000.0),
        ..Default::default()
    });
    assentar(&mut c, &ctx);
    assert_eq!(c.preferencias().largura_menu, Some(420.0));
    assert!((c.estado.largura_do_menu() - 420.0).abs() < 1.0);
}

#[test]
fn sem_mexer_a_preferencia_fica_vazia_mesmo_com_topo_largo() {
    let (mut c, ctx, gravadas) = nova(true);
    assentar(&mut c, &ctx);
    assert_eq!(c.preferencias().largura_menu, None);
    assert!(gravadas.lock().expect("gravadas").is_empty());
}

#[test]
fn arrastar_a_borda_grava_a_largura_e_avisa_o_app() {
    let (mut c, ctx, gravadas) = nova(true);
    assentar(&mut c, &ctx);
    arrastar_borda(&mut c, &ctx, 330.0);
    let largura = c
        .preferencias()
        .largura_menu
        .expect("o usuário redimensionou");
    assert!((largura - 330.0).abs() < 4.0, "largura {largura}");
    assert!((c.estado.largura_do_menu() - largura).abs() < 1.0);
    let ultima = gravadas.lock().expect("gravadas").last().cloned();
    assert_eq!(ultima.and_then(|p| p.largura_menu), Some(largura));
    // E o conteúdo largo não a muda depois.
    assentar(&mut c, &ctx);
    assert_eq!(c.preferencias().largura_menu, Some(largura));
    assert!((c.estado.largura_do_menu() - largura).abs() < 1.0);
}

#[test]
fn json_antigo_sem_largura_carrega() {
    let p: Preferencias = serde_json::from_str(
        r#"{"tema":"noite","densidade":"compacta","escala":1.0,"modo_ribbon":"simples","paineis_visiveis":{}}"#,
    )
    .expect("JSON antigo");
    assert_eq!(p.largura_menu, None);
}
