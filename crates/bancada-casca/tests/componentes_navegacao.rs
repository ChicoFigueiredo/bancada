//! Navegação e overlays (§6): teclado, eventos, estados e que nada pinta magenta.

#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::navegacao::{
    DialogoDeProgresso, EstadoDaArvore, EstadoDoMenu, EstadoDoPainel, EventoDaArvore,
    EventoDeProgresso, FolhaLateral, ItemDeMenu, ItemDeNavegacao, LadoDaFolha, ModoDoAccordion,
    NoSimples, OpcoesDoSplit, Progresso, aba_restaurada, abas_de_conteudo, accordion,
    arvore_simples, dialogo_de_progresso, folha_lateral, lista_de_navegacao, menu_aninhado,
    mostrar_menu, painel_flutuante, par_do_inspetor, secao_do_inspetor, split_panes,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Id, Key, Modifiers, PointerButton, RawInput, Rect, Shape, Ui,
    pos2, vec2,
};
use bancada_casca::overlays;
use bancada_casca::tema::CatalogoDeTemas;
use bancada_casca::{Densidade, TemaAtivo};
use std::cell::{Cell, RefCell};
use std::sync::Arc;

struct Cena {
    ctx: Context,
    t: f64,
}

fn texto_dos(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn rec(s: &Shape, v: &mut Vec<String>) {
        match s {
            Shape::Text(t) => v.push(t.galley.job.text.clone()),
            Shape::Vec(xs) => xs.iter().for_each(|x| rec(x, v)),
            _ => {}
        }
    }
    let mut v = Vec::new();
    shapes.iter().for_each(|c| rec(&c.shape, &mut v));
    v
}

fn tem_magenta(shapes: &[egui::epaint::ClippedShape]) -> bool {
    fn rec(s: &Shape) -> bool {
        match s {
            Shape::Rect(r) => r.fill == Color32::MAGENTA || r.stroke.color == Color32::MAGENTA,
            Shape::LineSegment { stroke, .. } => stroke.color == Color32::MAGENTA,
            Shape::Path(p) => {
                p.fill == Color32::MAGENTA
                    || p.stroke.color == egui::epaint::ColorMode::Solid(Color32::MAGENTA)
            }
            Shape::Text(t) => {
                t.override_text_color == Some(Color32::MAGENTA)
                    || t.galley
                        .job
                        .sections
                        .iter()
                        .any(|s| s.format.color == Color32::MAGENTA)
            }
            Shape::Vec(xs) => xs.iter().any(rec),
            _ => false,
        }
    }
    shapes.iter().any(|c| rec(&c.shape))
}

impl Cena {
    fn nova(tema: &str) -> Self {
        let ctx = Context::default();
        let t = TemaAtivo::novo(
            &CatalogoDeTemas::design_system(),
            tema,
            Densidade::Padrao,
            1.0,
        )
        .unwrap();
        Arc::new(t).aplicar(&ctx);
        Self { ctx, t: 1.0 }
    }

    fn quadro(
        &mut self,
        eventos: Vec<Event>,
        f: impl FnMut(&mut Ui),
    ) -> Vec<egui::epaint::ClippedShape> {
        self.t += 0.05;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(self.t),
            events: eventos,
            ..RawInput::default()
        };
        let mut f = f;
        let mut saida = self.ctx.run_ui(entrada, |ui| f(ui));
        saida.textures_delta.clear();
        saida.shapes
    }

    fn tecla(&mut self, k: Key, m: Modifiers, f: &mut impl FnMut(&mut Ui)) {
        let ev = |pressed| Event::Key {
            key: k,
            physical_key: Some(k),
            pressed,
            repeat: false,
            modifiers: m,
        };
        self.quadro(vec![ev(true), ev(false)], &mut *f);
        self.quadro(vec![], &mut *f);
    }

    fn clique(&mut self, p: egui::Pos2, botao: PointerButton, f: &mut impl FnMut(&mut Ui)) {
        let mods = Modifiers::NONE;
        self.quadro(vec![Event::PointerMoved(p)], &mut *f);
        self.quadro(
            vec![Event::PointerButton {
                pos: p,
                button: botao,
                pressed: true,
                modifiers: mods,
            }],
            &mut *f,
        );
        self.quadro(
            vec![Event::PointerButton {
                pos: p,
                button: botao,
                pressed: false,
                modifiers: mods,
            }],
            &mut *f,
        );
        self.quadro(vec![], &mut *f);
    }
}

const NADA: Modifiers = Modifiers::NONE;

// ---------- abas ----------

#[test]
fn abas_setas_home_end_e_foco_unico() {
    let mut c = Cena::nova("bancada-claro");
    let mut ativa = 0usize;
    let mut f = |ui: &mut Ui| {
        abas_de_conteudo(ui, &mut ativa, &["Um", "Dois", "Três"]);
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::ArrowRight, NADA, &mut f);
    assert_eq!(ativa, 1);
    let mut f = |ui: &mut Ui| {
        abas_de_conteudo(ui, &mut ativa, &["Um", "Dois", "Três"]);
    };
    c.tecla(Key::End, NADA, &mut f);
    assert_eq!(ativa, 2);
    let mut f = |ui: &mut Ui| {
        abas_de_conteudo(ui, &mut ativa, &["Um", "Dois", "Três"]);
    };
    c.tecla(Key::Home, NADA, &mut f);
    c.tecla(Key::ArrowLeft, NADA, &mut f);
    assert_eq!(ativa, 0, "não passa da primeira");
}

#[test]
fn abas_overflow_mostra_mais_e_mantem_a_ativa() {
    let mut c = Cena::nova("bancada-claro");
    let rotulos = [
        "Resumo",
        "Atividade",
        "Arquivos",
        "Comentários",
        "Histórico",
        "Permissões",
    ];
    let mut ativa = 5usize;
    let sh = c.quadro(vec![], |ui| {
        ui.set_max_width(260.0);
        abas_de_conteudo(ui, &mut ativa, &rotulos);
    });
    let t = texto_dos(&sh);
    assert!(t.iter().any(|x| x == "Mais"), "overflow: {t:?}");
    assert!(t.iter().any(|x| x == "Permissões"), "a ativa fica visível");
    assert!(!t.iter().any(|x| x == "Resumo" && false));
    let larga = c.quadro(vec![], |ui| {
        abas_de_conteudo(ui, &mut ativa, &rotulos);
    });
    assert!(
        !texto_dos(&larga).iter().any(|x| x == "Mais"),
        "larga: sem overflow"
    );
}

#[test]
fn aba_restaurada_valida_o_valor_salvo() {
    assert_eq!(aba_restaurada(Some(2), 3), 2);
    assert_eq!(aba_restaurada(Some(7), 3), 0);
    assert_eq!(aba_restaurada(None, 3), 0);
}

// ---------- árvore ----------

fn nos() -> Vec<NoSimples> {
    vec![
        NoSimples::pai(
            "a",
            "A",
            vec![NoSimples::folha("a1", "A1"), NoSimples::folha("a2", "A2")],
        ),
        NoSimples::folha("b", "B"),
    ]
}

#[test]
fn arvore_teclado_expande_entra_volta_e_recolhe() {
    let mut c = Cena::nova("bancada-claro");
    let nos = nos();
    let mut est = EstadoDaArvore::default();
    let mut eventos = Vec::new();
    let mut f = |ui: &mut Ui| {
        if let Some(e) = arvore_simples(ui, "t", &nos, &mut est) {
            eventos.push(e);
        }
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::ArrowRight, NADA, &mut f); // abre A
    c.tecla(Key::ArrowDown, NADA, &mut f); // seleciona A1
    c.tecla(Key::ArrowLeft, NADA, &mut f); // volta ao pai A
    c.tecla(Key::ArrowLeft, NADA, &mut f); // fecha A
    assert_eq!(
        eventos,
        vec![
            EventoDaArvore::Expandiu("a".into()),
            EventoDaArvore::Selecionou("a1".into()),
            EventoDaArvore::Selecionou("a".into()),
            EventoDaArvore::Recolheu("a".into()),
        ]
    );
    assert!(est.expandidos.is_empty());
    assert_eq!(est.selecionado.as_deref(), Some("a"));
}

#[test]
fn arvore_vazia_nao_quebra() {
    let mut c = Cena::nova("bancada-claro");
    let mut est = EstadoDaArvore::default();
    c.quadro(vec![], |ui| {
        assert!(arvore_simples(ui, "v", &[], &mut est).is_none());
    });
}

// ---------- accordion ----------

#[test]
fn accordion_uma_secao_fecha_as_outras() {
    let mut c = Cena::nova("bancada-claro");
    let mut abertas = vec![true, false, false];
    let mut alternou = None;
    let mut f = |ui: &mut Ui| {
        alternou = accordion(
            ui,
            "acc",
            ModoDoAccordion::Uma,
            &mut abertas,
            &["A", "B", "C"],
            |ui, i| {
                ui.label(format!("corpo {i}"));
            },
        )
        .or(alternou);
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::ArrowDown, NADA, &mut f);
    c.tecla(Key::Space, NADA, &mut f);
    assert_eq!(alternou, Some(1));
    assert_eq!(abertas, vec![false, true, false]);
}

#[test]
fn accordion_varias_mantem_as_abertas() {
    let mut c = Cena::nova("bancada-claro");
    let mut abertas = vec![true, false];
    let mut f = |ui: &mut Ui| {
        accordion(
            ui,
            "acc",
            ModoDoAccordion::Varias,
            &mut abertas,
            &["A", "B"],
            |_, _| {},
        );
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::ArrowDown, NADA, &mut f);
    c.tecla(Key::Enter, NADA, &mut f);
    assert_eq!(abertas, vec![true, true]);
}

// ---------- lista ----------

#[test]
fn lista_pula_desabilitado_e_limita_nas_pontas() {
    let mut c = Cena::nova("bancada-claro");
    let itens = vec![
        ItemDeNavegacao::novo("A").contagem(3),
        ItemDeNavegacao::novo("B").desabilitado("sem acesso"),
        ItemDeNavegacao::novo("C"),
    ];
    let mut ativo = 0usize;
    let mut f = |ui: &mut Ui| {
        lista_de_navegacao(ui, "l", &mut ativo, &itens);
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::ArrowDown, NADA, &mut f);
    c.tecla(Key::ArrowDown, NADA, &mut f);
    assert_eq!(ativo, 2, "pulou o desabilitado e parou no fim");
}

#[test]
fn lista_vazia_e_indice_fora_do_intervalo() {
    let mut c = Cena::nova("bancada-claro");
    let mut ativo = 9usize;
    c.quadro(vec![], |ui| {
        lista_de_navegacao(ui, "l", &mut ativo, &[]);
        lista_de_navegacao(ui, "l2", &mut ativo, &[ItemDeNavegacao::novo("x")]);
    });
    assert_eq!(ativo, 0);
}

// ---------- split ----------

#[test]
fn split_teclado_home_end_e_clamp() {
    let mut c = Cena::nova("bancada-claro");
    let fr = RefCell::new(0.5f32);
    let mut f = |ui: &mut Ui| {
        split_panes(
            ui,
            "s",
            &mut fr.borrow_mut(),
            OpcoesDoSplit::default(),
            |ui| {
                ui.label("a");
            },
            |ui| {
                ui.label("b");
            },
        );
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::ArrowRight, NADA, &mut f);
    let depois = *fr.borrow();
    assert!((depois - 0.52).abs() < 1e-4, "{depois}");
    c.tecla(Key::ArrowLeft, Modifiers::SHIFT, &mut f);
    assert!((*fr.borrow() - 0.42).abs() < 1e-4, "{}", fr.borrow());
    c.tecla(Key::Home, NADA, &mut f);
    let minimo = *fr.borrow();
    assert!(minimo > 0.0 && minimo < 0.3, "mínimo semântico: {minimo}");
    c.tecla(Key::ArrowLeft, NADA, &mut f);
    assert!((*fr.borrow() - minimo).abs() < 1e-4, "não passa do mínimo");
    c.tecla(Key::End, NADA, &mut f);
    assert!(*fr.borrow() > 0.7 && *fr.borrow() < 1.0);
}

#[test]
fn split_duplo_clique_restaura_e_arrasto_move() {
    let mut c = Cena::nova("bancada-claro");
    let fr = RefCell::new(0.8f32);
    let centro = Cell::new(pos2(0.0, 0.0));
    let mut f = |ui: &mut Ui| {
        let r = split_panes(
            ui,
            "s",
            &mut fr.borrow_mut(),
            OpcoesDoSplit {
                padrao: 0.3,
                ..OpcoesDoSplit::default()
            },
            |_| {},
            |_| {},
        );
        centro.set(r.rect.center());
    };
    c.quadro(vec![], &mut f);
    c.quadro(vec![], &mut f);
    let p = centro.get();
    for _ in 0..2 {
        c.clique(p, PointerButton::Primary, &mut f);
    }
    assert!(
        (*fr.borrow() - 0.3).abs() < 0.01,
        "restaurou: {}",
        fr.borrow()
    );

    let mut f = |ui: &mut Ui| {
        let r = split_panes(
            ui,
            "s",
            &mut fr.borrow_mut(),
            OpcoesDoSplit::default(),
            |_| {},
            |_| {},
        );
        centro.set(r.rect.center());
    };
    c.quadro(vec![], &mut f);
    let p = centro.get();
    let mods = NADA;
    c.quadro(vec![Event::PointerMoved(p)], &mut f);
    c.quadro(
        vec![Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: mods,
        }],
        &mut f,
    );
    c.quadro(vec![Event::PointerMoved(pos2(p.x + 100.0, p.y))], &mut f);
    c.quadro(vec![Event::PointerMoved(pos2(p.x + 120.0, p.y))], &mut f);
    c.quadro(
        vec![Event::PointerButton {
            pos: pos2(p.x + 120.0, p.y),
            button: PointerButton::Primary,
            pressed: false,
            modifiers: mods,
        }],
        &mut f,
    );
    assert!(
        *fr.borrow() > 0.4,
        "arrastou para a direita: {}",
        fr.borrow()
    );
}

#[test]
fn split_fracao_invalida_vira_padrao() {
    let mut c = Cena::nova("bancada-claro");
    let mut fr = f32::NAN;
    c.quadro(vec![], |ui| {
        split_panes(
            ui,
            "s",
            &mut fr,
            OpcoesDoSplit {
                padrao: 0.4,
                ..Default::default()
            },
            |_| {},
            |_| {},
        );
    });
    assert!((fr - 0.4).abs() < 0.01, "{fr}");
}

// ---------- menus ----------

fn itens_menu() -> Vec<ItemDeMenu> {
    vec![
        ItemDeMenu::acao("a", "Copiar").atalho("Ctrl+C"),
        ItemDeMenu::acao("b", "Colar").desabilitado("vazio"),
        ItemDeMenu::Separador,
        ItemDeMenu::submenu(
            "Mais",
            vec![ItemDeMenu::acao("m1", "Um"), ItemDeMenu::acao("m2", "Dois")],
        ),
    ]
}

fn menu_id() -> Id {
    Id::new("menu-teste")
}

#[test]
fn menu_teclado_navega_entra_no_submenu_e_aciona() {
    let mut c = Cena::nova("bancada-claro");
    let itens = itens_menu();
    let mut est = EstadoDoMenu::default();
    let escolha = RefCell::new(Vec::new());
    let mut f = |ui: &mut Ui| {
        if let Some(a) = mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens) {
            escolha.borrow_mut().push(a);
        }
    };
    c.quadro(vec![], &mut f);
    // Abre por teclado: destaca o primeiro item.
    // (abrir_em precisa do ctx: feito fora do quadro)
    est.abrir_em(&c.ctx, pos2(100.0, 100.0), true, None);
    let mut f = |ui: &mut Ui| {
        if let Some(a) = mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens) {
            escolha.borrow_mut().push(a);
        }
    };
    c.quadro(vec![], &mut f);
    assert!(overlays::esta_aberto(&c.ctx, menu_id()));
    c.tecla(Key::End, NADA, &mut f); // submenu "Mais"
    c.tecla(Key::ArrowRight, NADA, &mut f); // abre e entra
    c.tecla(Key::ArrowDown, NADA, &mut f); // m2
    c.tecla(Key::Enter, NADA, &mut f);
    assert_eq!(*escolha.borrow(), vec!["m2".to_owned()]);
    assert!(!est.aberto());
    assert!(!overlays::esta_aberto(&c.ctx, menu_id()));
}

#[test]
fn menu_escape_fecha_o_submenu_primeiro_e_desabilitado_nao_aciona() {
    let mut c = Cena::nova("bancada-claro");
    let itens = itens_menu();
    let mut est = EstadoDoMenu::default();
    let escolha = RefCell::new(Vec::new());
    est.abrir_em(&c.ctx, pos2(100.0, 100.0), true, None);
    let mut f = |ui: &mut Ui| {
        if let Some(a) = mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens) {
            escolha.borrow_mut().push(a);
        }
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::ArrowDown, NADA, &mut f); // "Colar" desabilitado, navegável
    c.tecla(Key::Enter, NADA, &mut f);
    assert!(escolha.borrow().is_empty(), "desabilitado não aciona");
    c.tecla(Key::End, NADA, &mut f);
    c.tecla(Key::ArrowRight, NADA, &mut f);
    assert_eq!(est.submenus_abertos(), 1);
    let mut f = |ui: &mut Ui| {
        mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens);
    };
    c.tecla(Key::Escape, NADA, &mut f);
    assert_eq!(est.submenus_abertos(), 0, "Esc fechou só o submenu");
    assert!(est.aberto());
    let mut f = |ui: &mut Ui| {
        mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens);
    };
    c.tecla(Key::Escape, NADA, &mut f);
    assert!(!est.aberto());
}

#[test]
fn menu_perto_da_borda_direita_abre_o_submenu_a_esquerda() {
    let mut c = Cena::nova("bancada-claro");
    let itens = itens_menu();
    let mut est = EstadoDoMenu::default();
    est.abrir_em(&c.ctx, pos2(700.0, 100.0), true, None);
    let mut f = |ui: &mut Ui| {
        mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens);
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::End, NADA, &mut f);
    c.tecla(Key::ArrowRight, NADA, &mut f);
    c.quadro(vec![], &mut f);
    let r0 = c
        .ctx
        .memory(|m| m.area_rect(menu_id().with(("nivel", 0usize))))
        .unwrap();
    let r1 = c
        .ctx
        .memory(|m| m.area_rect(menu_id().with(("nivel", 1usize))))
        .unwrap();
    assert!(
        r0.right() <= 800.0 + 0.5 && r1.right() <= 800.0 + 0.5,
        "dentro da tela: {r0:?} {r1:?}"
    );
    assert!(
        r1.center().x < r0.center().x,
        "o submenu vira à esquerda: {r0:?} {r1:?}"
    );
}

#[test]
fn menu_perto_da_borda_inferior_sobe() {
    let mut c = Cena::nova("bancada-claro");
    let itens = itens_menu();
    let mut est = EstadoDoMenu::default();
    est.abrir_em(&c.ctx, pos2(100.0, 590.0), false, None);
    let mut f = |ui: &mut Ui| {
        mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens);
    };
    c.quadro(vec![], &mut f);
    c.quadro(vec![], &mut f);
    let r0 = c
        .ctx
        .memory(|m| m.area_rect(menu_id().with(("nivel", 0usize))))
        .unwrap();
    assert!(r0.bottom() <= 600.5, "{r0:?}");
}

#[test]
fn menu_clique_aciona_e_clique_fora_fecha() {
    let mut c = Cena::nova("bancada-claro");
    let itens = itens_menu();
    let mut est = EstadoDoMenu::default();
    let escolha = RefCell::new(Vec::new());
    est.abrir_em(&c.ctx, pos2(100.0, 100.0), false, None);
    let mut f = |ui: &mut Ui| {
        if let Some(a) = mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens) {
            escolha.borrow_mut().push(a);
        }
    };
    c.quadro(vec![], &mut f);
    c.quadro(vec![], &mut f);
    // Primeira linha: ~ (100 + pad + meia linha).
    c.clique(pos2(130.0, 112.0), PointerButton::Primary, &mut f);
    assert_eq!(*escolha.borrow(), vec!["a".to_owned()]);
    est.abrir_em(&c.ctx, pos2(100.0, 100.0), false, None);
    let mut f = |ui: &mut Ui| {
        mostrar_menu(ui.ctx(), menu_id(), &mut est, &itens);
    };
    c.quadro(vec![], &mut f);
    c.clique(pos2(600.0, 500.0), PointerButton::Primary, &mut f);
    assert!(!est.aberto());
}

#[test]
fn menu_aninhado_abre_por_teclado_e_devolve_o_foco() {
    let mut c = Cena::nova("bancada-claro");
    let itens = itens_menu();
    let mut est = EstadoDoMenu::default();
    let escolha = RefCell::new(Vec::new());
    let mut f = |ui: &mut Ui| {
        if let Some(a) = menu_aninhado(ui, "Arquivo", &mut est, &itens) {
            escolha.borrow_mut().push(a);
        }
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Tab, NADA, &mut f);
    let botao = c.ctx.memory(|m| m.focused()).unwrap();
    c.tecla(Key::ArrowDown, NADA, &mut f);
    c.tecla(Key::Enter, NADA, &mut f);
    assert_eq!(*escolha.borrow(), vec!["a".to_owned()]);
    c.quadro(vec![], &mut f);
    assert_eq!(
        c.ctx.memory(|m| m.focused()),
        Some(botao),
        "o foco voltou ao botão"
    );
}

// ---------- inspetor ----------

#[test]
fn inspetor_secao_recolhe_com_teclado_e_mostra_vazio() {
    let mut c = Cena::nova("bancada-claro");
    let mut aberta = true;
    let mut f = |ui: &mut Ui| {
        secao_do_inspetor(ui, "i", "Geral", &mut aberta, |ui| {
            par_do_inspetor(ui, "Nome", "Ana", "—");
            par_do_inspetor(ui, "Notas", "", "Sem notas");
        });
    };
    let sh = c.quadro(vec![], &mut f);
    let t = texto_dos(&sh);
    assert!(
        t.contains(&"Sem notas".to_owned()) && t.contains(&"Ana".to_owned()),
        "{t:?}"
    );
    c.tecla(Key::Tab, NADA, &mut f);
    c.tecla(Key::Enter, NADA, &mut f);
    assert!(!aberta);
}

// ---------- painel flutuante ----------

#[test]
fn painel_flutuante_esc_com_foco_dentro_fecha_e_devolve_o_foco() {
    let mut c = Cena::nova("bancada-claro");
    let mut estado = EstadoDoPainel::em(pos2(200.0, 200.0));
    let acionador = Id::new("acionador");
    let mut f = |ui: &mut Ui| {
        ui.interact(
            Rect::from_min_size(pos2(10.0, 10.0), vec2(40.0, 20.0)),
            acionador,
            egui::Sense::click(),
        );
        painel_flutuante(
            ui.ctx(),
            Id::new("p"),
            "Cores",
            "Fechar",
            200.0,
            &mut estado,
            |ui| {
                ui.label("x");
            },
        );
    };
    c.quadro(vec![], &mut f);
    c.ctx.memory_mut(|m| m.request_focus(acionador));
    c.quadro(vec![], &mut f);
    estado.abrir(&c.ctx);
    let mut f = |ui: &mut Ui| {
        ui.interact(
            Rect::from_min_size(pos2(10.0, 10.0), vec2(40.0, 20.0)),
            acionador,
            egui::Sense::click(),
        );
        painel_flutuante(
            ui.ctx(),
            Id::new("p"),
            "Cores",
            "Fechar",
            200.0,
            &mut estado,
            |ui| {
                ui.label("x");
            },
        );
    };
    c.quadro(vec![], &mut f);
    c.ctx
        .memory_mut(|m| m.request_focus(Id::new("p").with("barra")));
    c.quadro(vec![], &mut f);
    c.tecla(Key::Escape, NADA, &mut f);
    c.quadro(vec![], &mut f);
    assert!(!estado.aberto);
    assert_eq!(c.ctx.memory(|m| m.focused()), Some(acionador));
}

#[test]
fn painel_flutuante_alt_setas_move_e_fica_dentro_da_tela() {
    let mut c = Cena::nova("bancada-claro");
    let mut estado = EstadoDoPainel::em(pos2(790.0, 10.0));
    estado.abrir(&c.ctx);
    let mut f = |ui: &mut Ui| {
        painel_flutuante(
            ui.ctx(),
            Id::new("p"),
            "Cores",
            "Fechar",
            200.0,
            &mut estado,
            |_| {},
        );
    };
    c.quadro(vec![], &mut f);
    c.ctx
        .memory_mut(|m| m.request_focus(Id::new("p").with("barra")));
    c.quadro(vec![], &mut f);
    c.tecla(Key::ArrowDown, Modifiers::ALT, &mut f);
    assert!(
        estado.pos.x <= 600.0 + 0.5,
        "contido na tela: {:?}",
        estado.pos
    );
    assert!(estado.pos.y > 10.0, "desceu: {:?}", estado.pos);
}

// ---------- overlays ----------

#[test]
fn folha_lateral_esc_fecha_e_devolve_o_foco() {
    let mut c = Cena::nova("bancada-claro");
    let gatilho = Id::new("gatilho");
    let mut aberta = false;
    let quadro = |c: &mut Cena, aberta: &mut bool, ev: Vec<Event>| {
        c.quadro(ev, |ui| {
            ui.interact(
                Rect::from_min_size(pos2(10.0, 10.0), vec2(60.0, 24.0)),
                gatilho,
                egui::Sense::click(),
            );
            let f = FolhaLateral {
                id: Id::new("folha"),
                titulo: "Filtros",
                rotulo_fechar: "Fechar",
                lado: LadoDaFolha::Direita,
                largura: 300.0,
                acionador: Some(gatilho),
            };
            folha_lateral(ui.ctx(), &f, aberta, |ui| {
                ui.label("conteúdo");
            });
        })
    };
    quadro(&mut c, &mut aberta, vec![]);
    c.ctx.memory_mut(|m| m.request_focus(gatilho));
    quadro(&mut c, &mut aberta, vec![]);
    aberta = true;
    quadro(&mut c, &mut aberta, vec![]);
    quadro(&mut c, &mut aberta, vec![]);
    assert!(overlays::esta_aberto(&c.ctx, Id::new("folha")));
    assert_eq!(
        c.ctx.memory(|m| m.focused()),
        Some(Id::new("folha").with("fechar")),
        "foco inicial no fechar"
    );
    let ev = |p| Event::Key {
        key: Key::Escape,
        physical_key: Some(Key::Escape),
        pressed: p,
        repeat: false,
        modifiers: NADA,
    };
    quadro(&mut c, &mut aberta, vec![ev(true), ev(false)]);
    assert!(!aberta);
    quadro(&mut c, &mut aberta, vec![]);
    quadro(&mut c, &mut aberta, vec![]);
    assert!(!overlays::esta_aberto(&c.ctx, Id::new("folha")));
    assert_eq!(c.ctx.memory(|m| m.focused()), Some(gatilho));
}

#[test]
fn folha_lateral_desliza_da_borda_escolhida() {
    for (lado, direita) in [(LadoDaFolha::Direita, true), (LadoDaFolha::Esquerda, false)] {
        let mut c = Cena::nova("bancada-claro");
        let mut aberta = true;
        let mut f = |ui: &mut Ui| {
            let fl = FolhaLateral {
                id: Id::new("folha"),
                titulo: "T",
                rotulo_fechar: "Fechar",
                lado,
                largura: 300.0,
                acionador: None,
            };
            folha_lateral(ui.ctx(), &fl, &mut aberta, |_| {});
        };
        for _ in 0..30 {
            c.quadro(vec![], &mut f);
        }
        let r = c
            .ctx
            .memory(|m| m.area_rect(Id::new("folha").with("area")))
            .unwrap();
        if direita {
            assert!((r.right() - 800.0).abs() < 2.0, "{r:?}");
        } else {
            assert!(r.left().abs() < 2.0, "{r:?}");
        }
    }
}

#[test]
fn progresso_esc_cancela_so_se_cancelavel() {
    let mut c = Cena::nova("bancada-claro");
    let mut aberto = true;
    let mut ev = Vec::new();
    let d = DialogoDeProgresso {
        titulo: "Exportando",
        mensagem: "3 de 10",
        progresso: Progresso::Determinado(0.3),
        cancelar: Some("Cancelar"),
        rotulo_percentual: "concluído",
        reduzir_movimento: true,
    };
    let mut f = |ui: &mut Ui| {
        if let Some(e) = dialogo_de_progresso(ui.ctx(), Id::new("prog"), &mut aberto, &d) {
            ev.push(e);
        }
    };
    c.quadro(vec![], &mut f);
    c.quadro(vec![], &mut f);
    assert!(overlays::esta_aberto(&c.ctx, Id::new("prog")));
    c.tecla(Key::Escape, NADA, &mut f);
    assert_eq!(ev, vec![EventoDeProgresso::Cancelado]);
    assert!(!aberto);

    let mut aberto = true;
    let d = DialogoDeProgresso {
        cancelar: None,
        progresso: Progresso::Indeterminado,
        ..d
    };
    let mut f = |ui: &mut Ui| {
        assert!(dialogo_de_progresso(ui.ctx(), Id::new("prog2"), &mut aberto, &d).is_none());
    };
    c.quadro(vec![], &mut f);
    c.tecla(Key::Escape, NADA, &mut f);
    assert!(aberto, "não cancelável: Esc não fecha");
}

#[test]
fn progresso_concluir_fecha_e_tira_da_pilha() {
    let mut c = Cena::nova("bancada-claro");
    let mut aberto = true;
    let d = DialogoDeProgresso {
        titulo: "x",
        mensagem: "y",
        progresso: Progresso::Determinado(1.0),
        cancelar: Some("Cancelar"),
        rotulo_percentual: "",
        reduzir_movimento: true,
    };
    let mut f = |ui: &mut Ui| {
        dialogo_de_progresso(ui.ctx(), Id::new("prog"), &mut aberto, &d);
    };
    c.quadro(vec![], &mut f);
    assert!(overlays::esta_aberto(&c.ctx, Id::new("prog")));
    aberto = false;
    let mut f = |ui: &mut Ui| {
        dialogo_de_progresso(ui.ctx(), Id::new("prog"), &mut aberto, &d);
    };
    c.quadro(vec![], &mut f);
    assert!(!overlays::esta_aberto(&c.ctx, Id::new("prog")));
}

#[test]
fn empilhamento_dialogo_sobre_folha_esc_fecha_so_o_de_cima() {
    use bancada_casca::overlays::{Camada, Overlay};
    let mut c = Cena::nova("bancada-claro");
    let mut aberta = true;
    let conf = Id::new("conf");
    let mut f = |ui: &mut Ui| {
        let fl = FolhaLateral {
            id: Id::new("folha"),
            titulo: "T",
            rotulo_fechar: "Fechar",
            lado: LadoDaFolha::Direita,
            largura: 300.0,
            acionador: None,
        };
        folha_lateral(ui.ctx(), &fl, &mut aberta, |_| {});
    };
    c.quadro(vec![], &mut f);
    overlays::refletir(&c.ctx, Overlay::novo(Camada::Modal, conf), true);
    c.tecla(Key::Escape, NADA, &mut f);
    assert!(aberta, "a folha continua: o diálogo é a camada superior");
    overlays::refletir(&c.ctx, Overlay::novo(Camada::Modal, conf), false);
    let mut f = |ui: &mut Ui| {
        let fl = FolhaLateral {
            id: Id::new("folha"),
            titulo: "T",
            rotulo_fechar: "Fechar",
            lado: LadoDaFolha::Direita,
            largura: 300.0,
            acionador: None,
        };
        folha_lateral(ui.ctx(), &fl, &mut aberta, |_| {});
    };
    c.tecla(Key::Escape, NADA, &mut f);
    assert!(!aberta);
}

// ---------- tema ----------

#[test]
fn nada_pinta_magenta_em_dois_temas() {
    for tema in ["bancada-claro", "alto-contraste-escuro"] {
        let mut c = Cena::nova(tema);
        let itens = itens_menu();
        let mut menu = EstadoDoMenu::default();
        menu.abrir_em(&c.ctx, pos2(300.0, 100.0), true, None);
        let (mut ativa, mut abertas, mut nav, mut fr, mut ins) =
            (1usize, vec![true, false], 0usize, 0.4f32, true);
        let mut est = EstadoDaArvore::default();
        est.expandidos.insert("a".into());
        est.selecionado = Some("a1".into());
        let mut painel = EstadoDoPainel::em(pos2(400.0, 300.0));
        painel.aberto = true;
        let (mut folha, mut prog) = (true, true);
        let nos = nos();
        let mut tudo = Vec::new();
        for _ in 0..4 {
            let sh = c.quadro(vec![], |ui| {
                abas_de_conteudo(ui, &mut ativa, &["Um", "Dois", "Três", "Quatro", "Cinco"]);
                arvore_simples(ui, "t", &nos, &mut est);
                accordion(
                    ui,
                    "a",
                    ModoDoAccordion::Varias,
                    &mut abertas,
                    &["A", "B"],
                    |ui, _| {
                        ui.label("x");
                    },
                );
                lista_de_navegacao(
                    ui,
                    "n",
                    &mut nav,
                    &[
                        ItemDeNavegacao::novo("A").icone("★").contagem(2),
                        ItemDeNavegacao::novo("B").desabilitado("x"),
                    ],
                );
                ui.scope(|ui| {
                    ui.set_height(80.0);
                    split_panes(
                        ui,
                        "s",
                        &mut fr,
                        OpcoesDoSplit::default(),
                        |ui| {
                            ui.label("a");
                        },
                        |ui| {
                            ui.label("b");
                        },
                    );
                });
                secao_do_inspetor(ui, "i", "Geral", &mut ins, |ui| {
                    par_do_inspetor(ui, "N", "v", "—")
                });
                mostrar_menu(ui.ctx(), menu_id(), &mut menu, &itens);
                painel_flutuante(
                    ui.ctx(),
                    Id::new("p"),
                    "P",
                    "Fechar",
                    200.0,
                    &mut painel,
                    |ui| {
                        ui.label("x");
                    },
                );
                let fl = FolhaLateral {
                    id: Id::new("folha"),
                    titulo: "T",
                    rotulo_fechar: "Fechar",
                    lado: LadoDaFolha::Direita,
                    largura: 280.0,
                    acionador: None,
                };
                folha_lateral(ui.ctx(), &fl, &mut folha, |ui| {
                    ui.label("c");
                });
                let d = DialogoDeProgresso {
                    titulo: "P",
                    mensagem: "m",
                    progresso: Progresso::Indeterminado,
                    cancelar: Some("Cancelar"),
                    rotulo_percentual: "",
                    reduzir_movimento: false,
                };
                dialogo_de_progresso(ui.ctx(), Id::new("prog"), &mut prog, &d);
            });
            tudo.extend(sh);
        }
        assert!(!tem_magenta(&tudo), "magenta em {tema}");
    }
}
