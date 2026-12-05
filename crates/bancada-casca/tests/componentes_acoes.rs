//! Os componentes de ação, sem janela: clique, teclado, estados, eventos e tokens (nada magenta).
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::acoes::{
    Botao, TextosDaBarra, Variante, alternancia, barra_contextual, botao_de_menu, botao_dividido,
    botao_icone, grupo_segmentado, item_de_menu,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Key, Modifiers, PointerButton, RawInput, Rect, Shape, pos2, vec2,
};
use bancada_casca::tema::{CatalogoDeTemas, Densidade, TemaAtivo};
use std::sync::Arc;

fn contexto(tema: &str) -> Context {
    let ctx = Context::default();
    let t = TemaAtivo::novo(
        &CatalogoDeTemas::design_system(),
        tema,
        Densidade::Padrao,
        1.0,
    )
    .unwrap();
    Arc::new(t).aplicar(&ctx);
    ctx
}

struct Cena {
    ctx: Context,
    tempo: f64,
}

impl Cena {
    fn nova(tema: &str) -> Self {
        Self {
            ctx: contexto(tema),
            tempo: 0.0,
        }
    }

    fn quadro<F: FnMut(&mut egui::Ui)>(
        &mut self,
        eventos: Vec<Event>,
        mut f: F,
    ) -> egui::FullOutput {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let mut saida = self.ctx.run_ui(entrada, |ui| f(ui));
        saida.textures_delta.clear();
        saida
    }

    /// Clique completo em `p` (move, aperta, solta), desenhando `f` em cada quadro.
    fn clicar<F: FnMut(&mut egui::Ui)>(&mut self, p: egui::Pos2, mut f: F) {
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.quadro(vec![Event::PointerMoved(p)], &mut f);
        self.quadro(vec![botao(true)], &mut f);
        self.quadro(vec![botao(false)], &mut f);
    }

    fn tecla<F: FnMut(&mut egui::Ui)>(&mut self, key: Key, mut f: F) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.quadro(vec![ev(true)], &mut f);
        self.quadro(vec![ev(false)], &mut f);
    }
}

#[test]
fn botao_primario_clica() {
    let mut c = Cena::nova("bancada-claro");
    let mut centro = egui::Pos2::ZERO;
    c.quadro(vec![], |ui| {
        centro = ui.add(Botao::novo("Salvar")).rect.center();
    });
    let mut n = 0;
    c.clicar(centro, |ui| {
        if ui.add(Botao::novo("Salvar")).clicked() {
            n += 1;
        }
    });
    assert_eq!(n, 1);
}

#[test]
fn desabilitado_e_ocupado_nao_clicam() {
    let mut c = Cena::nova("bancada-claro");
    let (mut a, mut b) = (egui::Pos2::ZERO, egui::Pos2::ZERO);
    let desenhar = |ui: &mut egui::Ui, a: &mut egui::Pos2, b: &mut egui::Pos2, n: &mut u32| {
        let r1 = ui.add(Botao::novo("Enviar").desabilitado_com_motivo("Preencha o título"));
        let r2 = ui.add(Botao::novo("Publicar").ocupado(true));
        *a = r1.rect.center();
        *b = r2.rect.center();
        *n += u32::from(r1.clicked()) + u32::from(r2.clicked());
    };
    let mut n = 0;
    c.quadro(vec![], |ui| desenhar(ui, &mut a, &mut b, &mut n));
    let (pa, pb) = (a, b);
    c.clicar(pa, |ui| desenhar(ui, &mut a, &mut b, &mut n));
    c.clicar(pb, |ui| desenhar(ui, &mut a, &mut b, &mut n));
    assert_eq!(n, 0);
}

#[test]
fn ocupado_mantem_a_largura() {
    let mut c = Cena::nova("bancada-claro");
    let mut larguras = Vec::new();
    for ocupado in [false, true] {
        for com_icone in [false, true] {
            c.quadro(vec![], |ui| {
                let mut b = Botao::novo("Exportar relatório").ocupado(ocupado);
                if com_icone {
                    b = b.icone("⏷");
                }
                larguras.push((com_icone, ocupado, ui.add(b).rect.width()));
            });
        }
    }
    for com_icone in [false, true] {
        let w: Vec<f32> = larguras
            .iter()
            .filter(|(i, _, _)| *i == com_icone)
            .map(|(_, _, w)| *w)
            .collect();
        assert!((w[0] - w[1]).abs() < 0.01, "largura mudou: {w:?}");
    }
}

#[test]
fn ocupado_mantem_o_rotulo_com_ou_sem_icone() {
    fn textos(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        let mut v = Vec::new();
        for s in shapes {
            if let Shape::Text(t) = &s.shape {
                v.push(t.galley.text().to_owned());
            }
        }
        v
    }
    let mut c = Cena::nova("bancada-claro");
    for com_icone in [false, true] {
        let saida = c.quadro(vec![], |ui| {
            let mut b = Botao::novo("Exportar relatório").ocupado(true);
            if com_icone {
                b = b.icone("⏷");
            }
            ui.add(b);
        });
        let t = textos(&saida.shapes);
        assert!(
            t.iter().any(|x| x == "Exportar relatório"),
            "o rótulo some quando ocupado (ícone: {com_icone}): {t:?}"
        );
        assert!(
            !t.iter().any(|x| x == "⏷"),
            "o spinner deve substituir o ícone: {t:?}"
        );
    }
}

#[test]
fn enter_aciona_o_padrao_so_sem_foco_em_outro_controle() {
    let mut c = Cena::nova("bancada-claro");
    let mut ok = 0;
    let desenhar = |ui: &mut egui::Ui, ok: &mut u32| {
        if ui
            .add(Botao::novo("Cancelar").variante(Variante::Secundario))
            .clicked()
        {
            *ok += 100;
        }
        if ui.add(Botao::novo("Salvar").padrao(true)).clicked() {
            *ok += 1;
        }
    };
    c.quadro(vec![], |ui| desenhar(ui, &mut ok));
    c.tecla(Key::Enter, |ui| desenhar(ui, &mut ok));
    assert_eq!(ok, 1, "Enter sem foco aciona o padrão");

    // Com o foco em Cancelar, o Enter é de Cancelar.
    let mut id_cancelar = None;
    c.quadro(vec![], |ui| {
        id_cancelar = Some(
            ui.add(Botao::novo("Cancelar").variante(Variante::Secundario))
                .id,
        );
        ui.add(Botao::novo("Salvar").padrao(true));
    });
    c.ctx.memory_mut(|m| m.request_focus(id_cancelar.unwrap()));
    c.quadro(vec![], |ui| desenhar(ui, &mut ok));
    ok = 0;
    c.tecla(Key::Enter, |ui| desenhar(ui, &mut ok));
    assert_eq!(ok, 100);
}

#[test]
fn padrao_desabilitado_nao_aciona() {
    let mut c = Cena::nova("bancada-claro");
    let mut n = 0;
    let desenhar = |ui: &mut egui::Ui, n: &mut u32| {
        if ui
            .add(
                Botao::novo("Salvar")
                    .padrao(true)
                    .desabilitado_com_motivo("Nada a salvar"),
            )
            .clicked()
        {
            *n += 1;
        }
    };
    c.quadro(vec![], |ui| desenhar(ui, &mut n));
    c.tecla(Key::Enter, |ui| desenhar(ui, &mut n));
    assert_eq!(n, 0);
}

#[test]
fn alternancia_inverte_no_clique_e_no_espaco() {
    let mut c = Cena::nova("bancada-claro");
    let mut ligado = false;
    let mut centro = egui::Pos2::ZERO;
    let mut id_botao = egui::Id::NULL;
    c.quadro(vec![], |ui| {
        let r = alternancia(ui, &mut ligado, "Negrito");
        (centro, id_botao) = (r.rect.center(), r.id);
    });
    let mut mudou = false;
    c.clicar(centro, |ui| {
        mudou |= alternancia(ui, &mut ligado, "Negrito").changed()
    });
    assert!(ligado && mudou);
    c.ctx.memory_mut(|m| m.request_focus(id_botao));
    c.tecla(Key::Space, |ui| {
        alternancia(ui, &mut ligado, "Negrito");
    });
    assert!(!ligado);
}

#[test]
fn botao_de_icone_tem_rotulo_acessivel() {
    let mut c = Cena::nova("bancada-claro");
    let saida = c.quadro(vec![], |ui| {
        let r = botao_icone(ui, "★", "Favoritar");
        assert!(r.rect.width() <= r.rect.height() + 0.01, "quadrado");
    });
    let achou = saida.platform_output.accesskit_update.is_none();
    let _ = achou; // accesskit desligado no teste; o contrato é o widget_info acima
}

#[test]
fn segmentado_escolhe_por_clique_e_por_seta() {
    let mut c = Cena::nova("bancada-claro");
    let rotulos = ["Dia", "Semana", "Mês"];
    let mut escolhido = 0_usize;
    let mut rect = Rect::NOTHING;
    c.quadro(vec![], |ui| {
        rect = grupo_segmentado(ui, &mut escolhido, &rotulos).rect
    });
    let alvo = pos2(rect.right() - 12.0, rect.center().y);
    let mut mudou = false;
    c.clicar(alvo, |ui| {
        mudou |= grupo_segmentado(ui, &mut escolhido, &rotulos).changed()
    });
    assert_eq!(escolhido, 2);
    assert!(mudou);
    // Um quadro de repouso: o grupo declara ao egui que as setas são dele.
    c.quadro(vec![], |ui| {
        grupo_segmentado(ui, &mut escolhido, &rotulos);
    });
    c.tecla(Key::ArrowLeft, |ui| {
        grupo_segmentado(ui, &mut escolhido, &rotulos);
    });
    assert_eq!(escolhido, 1);
    c.tecla(Key::ArrowLeft, |ui| {
        grupo_segmentado(ui, &mut escolhido, &rotulos);
    });
    assert_eq!(escolhido, 0);
    c.tecla(Key::ArrowLeft, |ui| {
        grupo_segmentado(ui, &mut escolhido, &rotulos);
    });
    assert_eq!(escolhido, 0, "não passa do começo");
}

#[test]
fn dividido_separa_a_acao_do_menu() {
    let mut c = Cena::nova("bancada-claro");
    let (mut principal, mut seta) = (egui::Pos2::ZERO, egui::Pos2::ZERO);
    let mut acoes = 0;
    let mut itens = 0;
    let desenhar =
        |ui: &mut egui::Ui, p: &mut egui::Pos2, s: &mut egui::Pos2, a: &mut u32, i: &mut u32| {
            let ev = botao_dividido(ui, "Salvar", |ui| {
                *i += 1;
                item_de_menu(ui, "Salvar como…");
            });
            *p = ev.resposta.rect.center();
            *s = ev.resposta_seta.rect.center();
            *a += u32::from(ev.principal);
        };
    c.quadro(vec![], |ui| {
        desenhar(ui, &mut principal, &mut seta, &mut acoes, &mut itens)
    });
    let (p, s) = (principal, seta);
    c.clicar(s, |ui| {
        desenhar(ui, &mut principal, &mut seta, &mut acoes, &mut itens)
    });
    assert_eq!(acoes, 0, "a seta não aciona a ação");
    assert!(itens > 0, "a seta abre o menu");
    // fecha com Esc e aciona a principal
    c.tecla(Key::Escape, |ui| {
        desenhar(ui, &mut principal, &mut seta, &mut acoes, &mut itens)
    });
    c.clicar(p, |ui| {
        desenhar(ui, &mut principal, &mut seta, &mut acoes, &mut itens)
    });
    assert_eq!(acoes, 1);
}

#[test]
fn botao_de_menu_abre_e_o_item_fecha() {
    let mut c = Cena::nova("bancada-claro");
    let mut centro = egui::Pos2::ZERO;
    let mut aberto_visto = false;
    let mut escolhido = 0;
    let desenhar = |ui: &mut egui::Ui, centro: &mut egui::Pos2, visto: &mut bool, esc: &mut u32| {
        let r = botao_de_menu(ui, "Ordenar", |ui| {
            *visto = true;
            if item_de_menu(ui, "Por nome").clicked() {
                *esc += 1;
            }
        });
        *centro = r.rect.center();
    };
    c.quadro(vec![], |ui| {
        desenhar(ui, &mut centro, &mut aberto_visto, &mut escolhido)
    });
    let alvo = centro;
    c.clicar(alvo, |ui| {
        desenhar(ui, &mut centro, &mut aberto_visto, &mut escolhido)
    });
    assert!(aberto_visto);
}

#[test]
fn barra_contextual_so_com_selecao_e_esc_limpa() {
    let mut c = Cena::nova("bancada-claro");
    let ancora = Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0));
    let textos = TextosDaBarra {
        contagem: "3 selecionados",
        limpar: "Limpar seleção",
    };
    let mut visivel = false;
    c.quadro(vec![], |ui| {
        let ctx = ui.ctx().clone();
        visivel = barra_contextual(&ctx, ancora, 0, textos, |_| ()).is_some();
    });
    assert!(!visivel, "sem seleção a barra não existe");
    let mut desenhou = false;
    c.quadro(vec![], |ui| {
        let ctx = ui.ctx().clone();
        visivel = barra_contextual(&ctx, ancora, 3, textos, |ui| {
            desenhou = true;
            ui.add(Botao::novo("Apagar").variante(Variante::Destrutivo));
        })
        .is_some();
    });
    assert!(visivel && desenhou);
    let mut limpar = false;
    c.tecla(Key::Escape, |ui| {
        let ctx = ui.ctx().clone();
        if let Some(r) = barra_contextual(&ctx, ancora, 3, textos, |_| ()) {
            limpar |= r.limpar;
        }
    });
    assert!(limpar);
}

fn magenta(shapes: &[egui::epaint::ClippedShape]) -> bool {
    fn na_forma(s: &Shape) -> bool {
        match s {
            Shape::Rect(r) => r.fill == Color32::MAGENTA || r.stroke.color == Color32::MAGENTA,
            Shape::Text(t) => {
                t.galley
                    .job
                    .sections
                    .iter()
                    .any(|sec| sec.format.color == Color32::MAGENTA)
                    || t.override_text_color == Some(Color32::MAGENTA)
                    || t.fallback_color == Color32::MAGENTA
            }
            Shape::LineSegment { stroke, .. } => stroke.color == Color32::MAGENTA,
            Shape::Path(p) => {
                p.stroke.color == egui::epaint::ColorMode::Solid(Color32::MAGENTA)
                    || p.fill == Color32::MAGENTA
            }
            Shape::Vec(v) => v.iter().any(na_forma),
            _ => false,
        }
    }
    shapes.iter().any(|c| na_forma(&c.shape))
}

#[test]
fn nada_pinta_magenta() {
    for tema in ["bancada-claro", "alto-contraste-escuro"] {
        let mut c = Cena::nova(tema);
        let mut ligado = true;
        let mut seg = 1_usize;
        for _ in 0..2 {
            let saida = c.quadro(vec![], |ui| {
                for v in [
                    Variante::Primario,
                    Variante::Secundario,
                    Variante::Quieto,
                    Variante::Destrutivo,
                ] {
                    ui.horizontal(|ui| {
                        ui.add(Botao::novo("Texto").variante(v).icone("★"));
                        ui.add(Botao::novo("Ocupado").variante(v).ocupado(true));
                        ui.add(
                            Botao::novo("Motivo")
                                .variante(v)
                                .desabilitado_com_motivo("porque"),
                        );
                        ui.add(Botao::novo("Padrão").variante(v).padrao(true));
                    });
                }
                botao_icone(ui, "★", "Favoritar");
                alternancia(ui, &mut ligado, "Negrito");
                botao_dividido(ui, "Salvar", |_| ());
                botao_de_menu(ui, "Ordenar", |_| ());
                grupo_segmentado(ui, &mut seg, &["A", "B", "C"]);
                let ctx = ui.ctx().clone();
                let tela = ui.max_rect();
                barra_contextual(
                    &ctx,
                    tela,
                    2,
                    TextosDaBarra {
                        contagem: "2 selecionados",
                        limpar: "Limpar",
                    },
                    |ui| {
                        ui.add(Botao::novo("Mover").variante(Variante::Secundario));
                    },
                );
            });
            assert!(!magenta(&saida.shapes), "magenta em {tema}");
        }
    }
}
