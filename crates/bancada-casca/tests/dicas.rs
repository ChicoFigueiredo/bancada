//! §7.3: a dica rica com relógio controlado (`RawInput::time`): abre em 550 ms no hover e 300 ms
//! no foco, troca entre vizinhos em 150 ms, fecha 120 ms depois de o ponteiro sair, Escape
//! fecha sem mover o foco e bloqueia a reabertura até sair e voltar; posição e largura.

use std::sync::Arc;

use bancada_casca::egui::{
    self, Event, Id, Key, Modifiers, PointerButton, RawInput, Rect, pos2, vec2,
};
use bancada_casca::overlays::{self, Camada, ConteudoDica, Overlay};
use bancada_casca::tema::CatalogoDeTemas;
use bancada_casca::{Densidade, TemaAtivo};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

const TELA: egui::Vec2 = vec2(800.0, 600.0);

struct Cena {
    ctx: egui::Context,
    a: (Id, Rect),
    b: (Id, Rect),
    c: (Id, Rect),
    descricao_longa: bool,
}

impl Cena {
    fn nova() -> Self {
        let ctx = egui::Context::default();
        let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).expect("tokens do exemplo");
        let tema =
            TemaAtivo::novo(&catalogo, "salvia", Densidade::Confortavel, 1.0).expect("tema salvia");
        Arc::new(tema).aplicar(&ctx);
        let mut cena = Self {
            ctx,
            a: (Id::NULL, Rect::NOTHING),
            b: (Id::NULL, Rect::NOTHING),
            c: (Id::NULL, Rect::NOTHING),
            descricao_longa: false,
        };
        // Dois quadros para as posições existirem (o hover usa as do quadro anterior).
        cena.quadro(1.0, Vec::new());
        cena.quadro(1.01, Vec::new());
        cena
    }

    fn quadro(&mut self, t: f64, eventos: Vec<Event>) {
        let entrada = RawInput {
            time: Some(t),
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), TELA)),
            events: eventos,
            ..Default::default()
        };
        let longa = self.descricao_longa;
        let mut achados = [(Id::NULL, Rect::NOTHING); 3];
        self.ctx
            .run_ui(entrada, |ui| {
                let rects = [
                    Rect::from_min_size(pos2(50.0, 50.0), vec2(100.0, 30.0)),
                    Rect::from_min_size(pos2(160.0, 50.0), vec2(100.0, 30.0)),
                    Rect::from_min_size(pos2(50.0, 560.0), vec2(100.0, 30.0)),
                ];
                for (i, (rect, nome)) in rects.into_iter().zip(["A", "B", "C"]).enumerate() {
                    let r = ui.put(rect, egui::Button::new(nome));
                    let descricao = if longa {
                        "palavra ".repeat(120)
                    } else {
                        format!("Explica {nome}")
                    };
                    let r = overlays::dica(
                        r,
                        ConteudoDica::novo(format!("Dica {nome}"))
                            .atalho("Ctrl+K")
                            .descricao(descricao),
                    );
                    achados[i] = (r.id, r.rect);
                }
            })
            .drop_without_applying_deltas();
        [self.a, self.b, self.c] = achados;
    }

    fn aberta(&self, alvo: Id) -> bool {
        overlays::esta_aberto(&self.ctx, overlays::id_da_dica(alvo))
    }

    fn rect_da_dica(&self, alvo: Id) -> Option<Rect> {
        self.ctx
            .memory(|m| m.area_rect(Id::new(("casca.dica.area", alvo))))
    }
}

fn mover(r: Rect) -> Event {
    Event::PointerMoved(r.center())
}

fn fora() -> Event {
    Event::PointerMoved(pos2(700.0, 300.0))
}

fn esc() -> Event {
    Event::Key {
        key: Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

#[test]
fn hover_estavel_abre_em_550_ms() {
    let mut c = Cena::nova();
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.30, vec![]);
    c.quadro(2.549, vec![]);
    assert!(!c.aberta(c.a.0), "antes dos 550 ms");
    c.quadro(2.55, vec![]);
    assert!(c.aberta(c.a.0), "aos 550 ms");
    c.quadro(2.60, vec![]);
    assert!(!c.aberta(c.b.0));
}

#[test]
fn sair_antes_cancela_e_a_espera_recomeca() {
    let mut c = Cena::nova();
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.4, vec![fora()]);
    c.quadro(2.6, vec![mover(c.a.1)]);
    c.quadro(3.0, vec![]);
    assert!(!c.aberta(c.a.0), "400 ms de hover estável só");
    c.quadro(3.15, vec![]);
    assert!(c.aberta(c.a.0));
}

#[test]
fn foco_por_teclado_abre_em_300_ms() {
    let mut c = Cena::nova();
    let id = c.a.0;
    c.ctx.memory_mut(|m| m.request_focus(id));
    c.quadro(2.0, vec![]);
    c.quadro(2.29, vec![]);
    assert!(!c.aberta(id));
    c.quadro(2.30, vec![]);
    assert!(c.aberta(id), "aos 300 ms de foco");
    // Perder o foco fecha 120 ms depois.
    c.ctx.memory_mut(|m| m.surrender_focus(id));
    c.quadro(3.0, vec![]);
    c.quadro(3.10, vec![]);
    assert!(c.aberta(id));
    c.quadro(3.12, vec![]);
    assert!(!c.aberta(id));
}

#[test]
fn troca_entre_vizinhos_em_150_ms() {
    let mut c = Cena::nova();
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.55, vec![]);
    assert!(c.aberta(c.a.0));
    // O ponteiro passa para o vizinho.
    c.quadro(3.0, vec![mover(c.b.1)]);
    c.quadro(3.10, vec![]);
    assert!(c.aberta(c.a.0), "a anterior fica até os 120 ms");
    c.quadro(3.12, vec![]);
    assert!(!c.aberta(c.a.0));
    c.quadro(3.149, vec![]);
    assert!(!c.aberta(c.b.0), "antes dos 150 ms");
    c.quadro(3.15, vec![]);
    assert!(c.aberta(c.b.0), "troca em 150 ms, não 550");
    assert!(!c.aberta(c.a.0));
}

#[test]
fn fecha_120_ms_depois_de_sair_do_alvo_e_da_dica() {
    let mut c = Cena::nova();
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.55, vec![]);
    assert!(c.aberta(c.a.0));
    c.quadro(3.0, vec![fora()]);
    c.quadro(3.10, vec![]);
    assert!(c.aberta(c.a.0));
    c.quadro(3.12, vec![]);
    assert!(!c.aberta(c.a.0));
}

#[test]
fn ponteiro_sobre_a_propria_dica_a_mantem_aberta() {
    let mut c = Cena::nova();
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.55, vec![]);
    c.quadro(2.60, vec![]);
    let dica = c.rect_da_dica(c.a.0).expect("dica desenhada");
    c.quadro(3.0, vec![Event::PointerMoved(dica.center())]);
    c.quadro(3.5, vec![]);
    c.quadro(4.0, vec![]);
    assert!(c.aberta(c.a.0), "sob o ponteiro, fica");
    c.quadro(4.1, vec![fora()]);
    c.quadro(4.25, vec![]);
    assert!(!c.aberta(c.a.0));
}

#[test]
fn escape_fecha_sem_mover_o_foco_e_bloqueia_a_reabertura() {
    let mut c = Cena::nova();
    let id = c.a.0;
    // Aberta pelo foco; o ponteiro também está em cima.
    c.ctx.memory_mut(|m| m.request_focus(id));
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.55, vec![]);
    assert!(c.aberta(id));
    c.quadro(2.6, vec![esc()]);
    assert!(!c.aberta(id), "Escape fecha");
    assert_eq!(c.ctx.memory(|m| m.focused()), Some(id), "sem mover o foco");
    // Continua fechada enquanto foco e ponteiro seguem ali.
    c.quadro(4.0, vec![]);
    c.quadro(6.0, vec![]);
    assert!(!c.aberta(id), "bloqueada");
    // Sai (foco e ponteiro) e volta: reabre depois do atraso normal.
    c.ctx.memory_mut(|m| m.surrender_focus(id));
    c.quadro(7.0, vec![fora()]);
    c.quadro(7.5, vec![]);
    c.quadro(8.0, vec![mover(c.a.1)]);
    c.quadro(8.54, vec![]);
    assert!(!c.aberta(id));
    c.quadro(8.55, vec![]);
    assert!(c.aberta(id), "só depois de sair e voltar");
}

#[test]
fn clicar_no_controle_dispensa_a_dica_ate_sair_e_voltar() {
    let mut c = Cena::nova();
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.55, vec![]);
    assert!(c.aberta(c.a.0));
    let centro = c.a.1.center();
    let botao = |pressed| Event::PointerButton {
        pos: centro,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    c.quadro(3.0, vec![botao(true)]);
    c.quadro(3.05, vec![botao(false)]);
    assert!(!c.aberta(c.a.0));
    c.quadro(5.0, vec![]);
    assert!(!c.aberta(c.a.0));
}

#[test]
fn nao_abre_durante_ime_nem_com_overlay_capturando_nem_arrastando() {
    // IME em composição.
    let mut c = Cena::nova();
    let preedit = Event::Ime(egui::ImeEvent::Preedit {
        text: "あ".into(),
        active_range_chars: None,
    });
    c.quadro(1.5, vec![preedit]);
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(3.0, vec![]);
    assert!(!c.aberta(c.a.0), "IME");
    c.quadro(3.1, vec![Event::Ime(egui::ImeEvent::Commit("あ".into()))]);
    c.quadro(3.2, vec![]);
    c.quadro(3.8, vec![]);
    assert!(c.aberta(c.a.0), "depois do IME");

    // Outro overlay capturando.
    let mut c = Cena::nova();
    let modal = Overlay::novo(Camada::Modal, Id::new("dialogo"));
    overlays::abrir(&c.ctx, modal);
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(3.0, vec![]);
    assert!(!c.aberta(c.a.0), "overlay capturando");
    overlays::fechar(&c.ctx, modal.id);
    c.quadro(3.1, vec![]);
    c.quadro(3.2, vec![]);
    assert!(!c.aberta(c.a.0));
    c.quadro(3.7, vec![]);
    assert!(c.aberta(c.a.0), "reabre 550 ms depois de o overlay sair");

    // Arrasto vindo de fora e passando por cima do alvo.
    let mut c = Cena::nova();
    let bota = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    c.quadro(
        2.0,
        vec![
            Event::PointerMoved(pos(700.0, 300.0)),
            bota(pos(700.0, 300.0), true),
        ],
    );
    c.quadro(2.1, vec![mover(c.a.1)]);
    c.quadro(3.0, vec![]);
    assert!(!c.aberta(c.a.0), "arrastando");
}

fn pos(x: f32, y: f32) -> egui::Pos2 {
    pos2(x, y)
}

#[test]
fn posicao_distancia_de_8_flip_na_borda_e_largura_maxima() {
    let mut c = Cena::nova();
    c.descricao_longa = true;
    // Embaixo do alvo, a 8 de distância.
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.55, vec![]);
    c.quadro(2.6, vec![]);
    c.quadro(2.7, vec![]);
    let alvo = c.a.1;
    let dica = c.rect_da_dica(c.a.0).expect("dica");
    assert!(
        (dica.top() - (alvo.bottom() + overlays::DISTANCIA)).abs() < 1.0,
        "{dica:?}"
    );
    assert!((dica.left() - alvo.left()).abs() < 1.0);
    let em = c.ctx.global_style().text_styles[&egui::TextStyle::Body].size;
    assert!(
        dica.width() <= overlays::LARGURA_MAXIMA_EM * em + 24.0,
        "{} > 32 em",
        dica.width()
    );
    assert!(
        dica.width() > 20.0 * em,
        "descrição longa ocupa a largura máxima"
    );

    // Na borda de baixo: vira para cima e continua dentro do retângulo útil.
    let mut c = Cena::nova();
    c.descricao_longa = true;
    c.quadro(2.0, vec![mover(c.c.1)]);
    c.quadro(2.55, vec![]);
    c.quadro(2.6, vec![]);
    c.quadro(2.7, vec![]);
    let alvo = c.c.1;
    let dica = c.rect_da_dica(c.c.0).expect("dica");
    assert!(
        dica.bottom() <= alvo.top() - overlays::DISTANCIA + 1.0,
        "{dica:?}"
    );
    assert!(
        Rect::from_min_size(pos2(0.0, 0.0), TELA).contains_rect(dica),
        "{dica:?}"
    );
}

#[test]
fn tempos_do_tema_ficam_na_faixa_comum() {
    let mut c = Cena::nova();
    overlays::definir_tempos(
        &c.ctx,
        overlays::TemposDeDica {
            hover_s: 0.1,
            ..overlays::TemposDeDica::PADRAO
        },
    );
    assert_eq!(overlays::tempos(&c.ctx).hover_s, 0.30, "limitado à faixa");
    c.quadro(2.0, vec![mover(c.a.1)]);
    c.quadro(2.29, vec![]);
    assert!(!c.aberta(c.a.0));
    c.quadro(2.30, vec![]);
    assert!(c.aberta(c.a.0));
}
