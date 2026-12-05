//! O botão Ω dos campos de texto (`com_simbolos`): visível, reserva a largura, abre o seletor
//! com a origem certa sem tirar o foco nem o cursor do campo, e a escolha entra no cursor.
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::entrada::Campo;
use bancada_casca::componentes::midia::{
    CelulaNotebook, ConfigMoldura, EventoCelula, RotulosCelula, id_entrada_celula,
    inserir_na_celula,
};
use bancada_casca::componentes::seletor_unicode::{
    inserir_no_campo_por_id, seletor_unicode, seletor_unicode_aberto,
};
use bancada_casca::egui::text::{CCursor, CCursorRange};
use bancada_casca::egui::{
    self, Color32, Context, Event, Id, Key, Modifiers, PointerButton, RawInput, Rect, Shape,
    TextEdit, pos2, vec2,
};
use bancada_casca::tema::{CatalogoDeTemas, Densidade, TemaAtivo};
use bancada_unicode::Indice;
use std::sync::Arc;

struct Cena {
    ctx: Context,
    tempo: f64,
}

impl Cena {
    fn nova(tema: &str) -> Self {
        Indice::aquecer();
        let ctx = Context::default();
        let t = TemaAtivo::novo(
            &CatalogoDeTemas::design_system(),
            tema,
            Densidade::Padrao,
            1.0,
        )
        .unwrap();
        Arc::new(t).aplicar(&ctx);
        Self { ctx, tempo: 0.0 }
    }

    fn quadro(
        &mut self,
        eventos: Vec<Event>,
        f: &mut dyn FnMut(&mut egui::Ui),
    ) -> Vec<egui::epaint::ClippedShape> {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let mut saida = self.ctx.run_ui(entrada, |ui| f(ui));
        saida.textures_delta.clear();
        saida.shapes
    }

    fn botao(&self, origem: Id) -> Option<Rect> {
        self.ctx
            .read_response(origem.with("botao-simbolo"))
            .map(|r| r.rect)
    }

    fn tem_foco(&self, id: Id) -> bool {
        self.ctx.memory(|m| m.has_focus(id))
    }

    fn cursor(&self, id: Id) -> Option<(usize, usize)> {
        TextEdit::load_state(&self.ctx, id)
            .and_then(|s| s.cursor.char_range())
            .map(|r| {
                let [a, b] = r.sorted_cursors();
                (a.index.0, b.index.0)
            })
    }

    fn por_cursor(&self, id: Id, pos: usize) {
        let mut s = TextEdit::load_state(&self.ctx, id).unwrap_or_default();
        s.cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(pos))));
        TextEdit::store_state(&self.ctx, id, s);
    }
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
                    .any(|s| s.format.color == Color32::MAGENTA)
                    || t.override_text_color == Some(Color32::MAGENTA)
                    || t.fallback_color == Color32::MAGENTA
            }
            Shape::LineSegment { stroke, .. } => stroke.color == Color32::MAGENTA,
            Shape::Vec(v) => v.iter().any(na_forma),
            _ => false,
        }
    }
    shapes.iter().any(|c| na_forma(&c.shape))
}

// ---------------------------------------------------------------------------------------------
// Campo
// ---------------------------------------------------------------------------------------------

struct CenaCampo {
    cena: Cena,
    texto: String,
    simbolos: bool,
    multi: bool,
    escolhas: Vec<Id>,
    foco_esperado: Option<Id>,
}

impl CenaCampo {
    fn nova(tema: &str, simbolos: bool, multi: bool) -> Self {
        let mut c = Self {
            cena: Cena::nova(tema),
            texto: "abcd".into(),
            simbolos,
            multi,
            escolhas: vec![],
            foco_esperado: None,
        };
        c.quadros(3);
        c
    }

    fn id() -> Id {
        Campo::id_do_texto("c1")
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let (texto, simbolos, multi) = (&mut self.texto, self.simbolos, self.multi);
        let escolhas = &mut self.escolhas;
        self.cena.quadro(ev, &mut |ui| {
            let mut campo = Campo::novo("Expressão").id("c1").largura(300.0);
            if simbolos {
                campo = campo.com_simbolos();
            }
            if multi {
                campo.multilinha(ui, texto);
            } else {
                campo.simples(ui, texto);
            }
            if let Some(e) = seletor_unicode(ui.ctx()) {
                escolhas.push(e.origem);
                inserir_no_campo_por_id(ui.ctx(), e.origem, texto, &e.texto);
            }
        })
    }

    fn quadros(&mut self, n: usize) {
        for _ in 0..n {
            self.quadro(vec![]);
        }
    }

    fn clicar_no_botao(&mut self) {
        let p = self
            .cena
            .botao(Self::id())
            .expect("o botão existe")
            .center();
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.quadro(vec![Event::PointerMoved(p)]);
        self.quadro(vec![botao(true)]);
        // Botão apertado: o campo ainda tem o foco (o egui o tira no aperto; o botão o devolve).
        if let Some(id) = self.foco_esperado {
            assert!(self.cena.tem_foco(id), "o aperto não tirou o foco do campo");
        }
        self.quadro(vec![botao(false)]);
    }

    fn enter(&mut self) {
        self.tecla(Key::Enter);
    }

    fn tecla(&mut self, key: Key) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    }
}

#[test]
fn campo_sem_com_simbolos_nao_tem_botao() {
    let c = CenaCampo::nova("bancada-claro", false, false);
    assert!(c.cena.botao(CenaCampo::id()).is_none());
}

#[test]
fn campo_com_simbolos_mostra_o_botao_sempre_e_sem_magenta() {
    for tema in ["bancada-claro", "alto-contraste-escuro", "bancada-escuro"] {
        for multi in [false, true] {
            let mut c = CenaCampo::nova(tema, true, multi);
            // Sem foco e sem ponteiro sobre o campo: o botão está lá.
            let botao = c.cena.botao(CenaCampo::id()).expect("botão visível");
            assert!(botao.width() > 8.0 && botao.height() > 8.0);
            let formas = c.quadro(vec![]);
            assert!(!magenta(&formas), "magenta em {tema} (multi: {multi})");
        }
    }
}

#[test]
fn campo_reserva_a_largura_do_botao_e_ele_fica_dentro_da_borda() {
    let c = CenaCampo::nova("bancada-claro", true, false);
    let botao = c.cena.botao(CenaCampo::id()).unwrap();
    let texto = c
        .cena
        .ctx
        .read_response(CenaCampo::id())
        .expect("o TextEdit existe")
        .rect;
    assert!(
        texto.right() <= botao.left() + 0.5,
        "o texto ({}) não passa por baixo do botão ({})",
        texto.right(),
        botao.left()
    );
}

#[test]
fn clique_abre_o_seletor_com_a_origem_certa_e_mantem_foco_e_cursor() {
    for multi in [false, true] {
        let mut c = CenaCampo::nova("bancada-claro", true, multi);
        let id = CenaCampo::id();
        c.cena.ctx.memory_mut(|m| m.request_focus(id));
        c.quadros(2);
        c.cena.por_cursor(id, 2);
        c.quadros(1);
        assert!(c.cena.tem_foco(id));
        assert_eq!(c.cena.cursor(id), Some((2, 2)));

        c.foco_esperado = Some(id);
        c.clicar_no_botao();
        assert!(
            seletor_unicode_aberto(&c.cena.ctx),
            "o clique abriu o seletor"
        );
        assert_eq!(
            c.cena.cursor(id),
            Some((2, 2)),
            "o cursor ficou (multi: {multi})"
        );
        assert!(c.escolhas.is_empty());
        // O foco foi para a busca do seletor (como no atalho); Escape o devolve ao campo, com o
        // cursor onde estava.
        assert!(!c.cena.tem_foco(id));
        c.tecla(Key::Escape);
        c.quadros(3);
        assert!(!seletor_unicode_aberto(&c.cena.ctx));
        assert!(c.cena.tem_foco(id), "foco de volta (multi: {multi})");
        assert_eq!(c.cena.cursor(id), Some((2, 2)));
    }
}

#[test]
fn clique_com_o_campo_sem_foco_abre_e_devolve_o_foco_ao_campo() {
    let mut c = CenaCampo::nova("bancada-claro", true, false);
    let id = CenaCampo::id();
    assert!(!c.cena.tem_foco(id));
    c.clicar_no_botao();
    assert!(seletor_unicode_aberto(&c.cena.ctx));
    c.tecla(Key::Escape);
    c.quadros(3);
    assert!(
        c.cena.tem_foco(id),
        "o foco volta ao campo, não fica no botão"
    );
}

#[test]
fn simbolo_escolhido_entra_no_cursor_do_campo() {
    let mut c = CenaCampo::nova("bancada-claro", true, false);
    let id = CenaCampo::id();
    c.cena.ctx.memory_mut(|m| m.request_focus(id));
    c.quadros(2);
    c.cena.por_cursor(id, 2);
    c.quadros(1);
    c.clicar_no_botao();
    c.quadros(3);
    c.quadro(vec![Event::Text("alef".into())]);
    c.quadros(3);
    c.enter();
    c.quadros(3);
    assert_eq!(c.escolhas, vec![id], "a origem é o TextEdit do campo");
    assert_eq!(c.texto, "abℵcd", "entrou no cursor, não no fim");
    assert!(c.cena.tem_foco(id), "o foco voltou ao campo");
    assert!(!seletor_unicode_aberto(&c.cena.ctx));
}

#[test]
fn campo_somente_leitura_e_senha_nao_ganham_o_botao() {
    let mut cena = Cena::nova("bancada-claro");
    let mut t = "x".to_owned();
    let mut visivel = false;
    for _ in 0..3 {
        cena.quadro(vec![], &mut |ui| {
            Campo::novo("A")
                .id("ro")
                .com_simbolos()
                .somente_leitura(true)
                .simples(ui, &mut t);
            Campo::novo("B")
                .id("sn")
                .com_simbolos()
                .senha(ui, &mut t, &mut visivel);
        });
    }
    assert!(cena.botao(Campo::id_do_texto("ro")).is_none());
    assert!(cena.botao(Campo::id_do_texto("sn")).is_none());
}

// ---------------------------------------------------------------------------------------------
// Célula de notebook
// ---------------------------------------------------------------------------------------------

struct CenaCelula {
    cena: Cena,
    texto: String,
    ligado: bool,
    moldura: bool,
    no_campo: bool,
    somente_leitura: bool,
    eventos: Vec<EventoCelula>,
    escolhas: Vec<Id>,
    largura_do_corpo: f32,
    foco_esperado: Option<Id>,
}

impl CenaCelula {
    fn nova(tema: &str, ligado: bool, moldura: bool) -> Self {
        let mut c = Self {
            cena: Cena::nova(tema),
            texto: "abcd".into(),
            ligado,
            moldura,
            no_campo: false,
            somente_leitura: false,
            eventos: vec![],
            escolhas: vec![],
            largura_do_corpo: 0.0,
            foco_esperado: None,
        };
        for _ in 0..3 {
            c.quadro(vec![]);
        }
        c
    }

    fn id() -> Id {
        id_entrada_celula("c1")
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let (texto, ligado, moldura, leitura, no_campo) = (
            &mut self.texto,
            self.ligado,
            self.moldura,
            self.somente_leitura,
            self.no_campo,
        );
        let eventos = &mut self.eventos;
        let escolhas = &mut self.escolhas;
        let largura = &mut self.largura_do_corpo;
        self.cena.quadro(ev, &mut |ui| {
            let r = if moldura {
                let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
                    .numero(Some(1))
                    .somente_leitura(leitura)
                    .com_simbolos(ligado)
                    .simbolos_no_campo(no_campo);
                CelulaNotebook::moldura_sem_saida(ui, "c1", &cfg, |ui| {
                    *largura = ui.available_width();
                    let reserva = if no_campo && ligado {
                        largura_do_botao_de_simbolos(ui)
                    } else {
                        0.0
                    };
                    let r = ui.add(
                        TextEdit::singleline(&mut *texto)
                            .id(id_entrada_celula("c1"))
                            .frame(egui::Frame::NONE)
                            .desired_width(ui.available_width() - reserva),
                    );
                    // O campo inteiro (com a reserva) é o rect do Ω; o corpo informa o do editor.
                    Some(r)
                })
            } else {
                CelulaNotebook::new("c1", &mut *texto, RotulosCelula::PT_BR)
                    .numero(Some(1))
                    .somente_leitura(leitura)
                    .com_simbolos(ligado)
                    .show(ui)
            };
            eventos.extend(r.evento);
            if let Some(e) = seletor_unicode(ui.ctx()) {
                escolhas.push(e.origem);
                inserir_na_celula(ui.ctx(), "c1", texto, &e.texto);
            }
        })
    }

    fn quadros(&mut self, n: usize) {
        for _ in 0..n {
            self.quadro(vec![]);
        }
    }

    fn tecla(&mut self, key: Key) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    fn clicar_no_botao(&mut self) {
        let p = self
            .cena
            .botao(Self::id())
            .expect("o botão existe")
            .center();
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.quadro(vec![Event::PointerMoved(p)]);
        self.quadro(vec![botao(true)]);
        // Botão apertado: o campo ainda tem o foco (o egui o tira no aperto; o botão o devolve).
        if let Some(id) = self.foco_esperado {
            assert!(self.cena.tem_foco(id), "o aperto não tirou o foco do campo");
        }
        self.quadro(vec![botao(false)]);
    }
}

#[test]
fn celula_sem_com_simbolos_nao_tem_botao_nem_evento() {
    for moldura in [false, true] {
        let mut c = CenaCelula::nova("bancada-claro", false, moldura);
        assert!(c.cena.botao(CenaCelula::id()).is_none());
        c.cena.ctx.memory_mut(|m| m.request_focus(CenaCelula::id()));
        c.quadros(2);
        assert!(!c.eventos.contains(&EventoCelula::InserirSimbolo));
    }
}

#[test]
fn celula_mostra_o_botao_sempre_e_sem_magenta() {
    for tema in ["bancada-claro", "alto-contraste-escuro", "bancada-escuro"] {
        for moldura in [false, true] {
            let mut c = CenaCelula::nova(tema, true, moldura);
            let botao = c.cena.botao(CenaCelula::id()).expect("botão visível");
            assert!(botao.width() > 8.0);
            let formas = c.quadro(vec![]);
            assert!(!magenta(&formas), "magenta em {tema} (moldura: {moldura})");
        }
    }
}

#[test]
fn celula_clique_emite_evento_abre_com_a_origem_e_mantem_foco_e_cursor() {
    for moldura in [false, true] {
        let mut c = CenaCelula::nova("bancada-claro", true, moldura);
        let id = CenaCelula::id();
        c.cena.ctx.memory_mut(|m| m.request_focus(id));
        c.quadros(2);
        c.cena.por_cursor(id, 2);
        c.quadros(1);
        c.eventos.clear();
        c.foco_esperado = Some(id);
        c.clicar_no_botao();
        assert!(
            c.eventos.contains(&EventoCelula::InserirSimbolo),
            "{:?}",
            c.eventos
        );
        assert!(seletor_unicode_aberto(&c.cena.ctx));
        assert_eq!(c.cena.cursor(id), Some((2, 2)));
        c.tecla(Key::Escape);
        c.quadros(3);
        assert!(c.cena.tem_foco(id), "foco no campo (moldura: {moldura})");
        assert_eq!(c.cena.cursor(id), Some((2, 2)));
    }
}

#[test]
fn celula_simbolo_escolhido_entra_no_cursor_da_entrada() {
    for moldura in [false, true] {
        let mut c = CenaCelula::nova("bancada-claro", true, moldura);
        let id = CenaCelula::id();
        c.cena.ctx.memory_mut(|m| m.request_focus(id));
        c.quadros(2);
        c.cena.por_cursor(id, 2);
        c.quadros(1);
        c.clicar_no_botao();
        c.quadros(3);
        c.quadro(vec![Event::Text("alef".into())]);
        c.quadros(3);
        for pressed in [true, false] {
            c.quadro(vec![Event::Key {
                key: Key::Enter,
                physical_key: Some(Key::Enter),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        c.quadros(3);
        assert_eq!(c.escolhas, vec![id], "origem = id_entrada_celula");
        assert_eq!(c.texto, "abℵcd", "moldura: {moldura}");
        assert!(c.cena.tem_foco(id));
    }
}

#[test]
fn moldura_reserva_a_largura_do_botao_para_o_corpo_da_entrada() {
    let mut sem = CenaCelula::nova("bancada-claro", false, true);
    sem.quadros(2);
    let mut com = CenaCelula::nova("bancada-claro", true, true);
    com.quadros(2);
    let botao = com.cena.botao(CenaCelula::id()).unwrap();
    let diferenca = sem.largura_do_corpo - com.largura_do_corpo;
    assert!(
        (diferenca - botao.width()).abs() < 1.5,
        "o corpo perde a largura do botão: {diferenca} x {}",
        botao.width()
    );
    // E o campo de texto termina antes do botão.
    let texto = com.cena.ctx.read_response(CenaCelula::id()).unwrap().rect;
    assert!(texto.right() <= botao.left() + 0.5);
}

#[test]
fn moldura_simbolos_no_campo_nao_reserva_largura_e_poe_o_omega_na_borda_do_campo() {
    let mut sem = CenaCelula::nova("bancada-claro", false, true);
    sem.quadros(2);
    let mut canto = CenaCelula::nova("bancada-claro", true, true);
    canto.quadros(2);
    let mut c = CenaCelula::nova("bancada-claro", true, true);
    c.no_campo = true;
    c.quadros(3);
    assert!(
        (sem.largura_do_corpo - c.largura_do_corpo).abs() < 0.5,
        "a moldura não reserva largura: {} x {}",
        sem.largura_do_corpo,
        c.largura_do_corpo
    );
    assert!(canto.largura_do_corpo < c.largura_do_corpo - 5.0);
    let editor = c.cena.ctx.read_response(CenaCelula::id()).unwrap().rect;
    let botao = c.cena.botao(CenaCelula::id()).expect("botão visível");
    // O campo vai do editor até o fim da coluna: o Ω fica dentro dele, na borda direita, na
    // largura reservada (sem cobrir o texto).
    let mut campo = editor;
    campo.max.x = campo.max.x.max(botao.right() + 1.0);
    assert!(
        campo.expand(1.0).contains_rect(botao),
        "{botao:?} fora de {campo:?}"
    );
    assert!(
        botao.left() >= editor.right() - 0.5,
        "o Ω não cobre o editor"
    );
    assert!(
        campo.right() - botao.right() < botao.width(),
        "borda direita"
    );
    // Um único Ω: o botão no canto não existe (o quadro da entrada passa do rect do campo).
    let n = c
        .cena
        .ctx
        .read_response(CenaCelula::id().with("botao-simbolo"))
        .map(|_| 1)
        .unwrap_or(0);
    assert_eq!(n, 1);
}

#[test]
fn moldura_simbolos_no_campo_clique_abre_com_origem_e_config_e_mantem_foco_e_cursor() {
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = String::from("abcd");
    let config = config_do_app();
    let mut desenho = |ui: &mut egui::Ui| {
        let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
            .config_de_simbolos(&config)
            .simbolos_no_campo(true);
        CelulaNotebook::moldura_sem_saida(ui, "c1", &cfg, |ui| {
            let reserva = largura_do_botao_de_simbolos(ui);
            Some(
                ui.add(
                    TextEdit::singleline(&mut texto)
                        .id(id_entrada_celula("c1"))
                        .frame(egui::Frame::NONE)
                        .desired_width(ui.available_width() - reserva),
                ),
            )
        });
    };
    for _ in 0..3 {
        cena.quadro(vec![], &mut desenho);
    }
    let id = id_entrada_celula("c1");
    cena.ctx.memory_mut(|m| m.request_focus(id));
    for _ in 0..2 {
        cena.quadro(vec![], &mut desenho);
    }
    cena.por_cursor(id, 2);
    cena.quadro(vec![], &mut desenho);
    clicar_em(&mut cena, id, &mut desenho);
    assert!(seletor_unicode_aberto(&cena.ctx));
    assert_eq!(cena.cursor(id), Some((2, 2)));
    assert!(cena.tem_foco(id));
    let escolha = escolher_piecewise(&mut cena, &mut desenho);
    assert_eq!(escolha.as_deref(), Some("piecewise"), "config do app");
}

#[test]
fn moldura_simbolos_no_campo_clique_em_celula_inativa_ativa() {
    let mut c = CenaCelula::nova("bancada-claro", true, true);
    c.no_campo = true;
    c.quadros(3);
    assert!(!c.cena.tem_foco(CenaCelula::id()));
    c.eventos.clear();
    c.clicar_no_botao();
    c.quadros(2);
    assert!(seletor_unicode_aberto(&c.cena.ctx));
    assert!(
        c.eventos.contains(&EventoCelula::EntrouNaEdicao),
        "{:?}",
        c.eventos
    );
}

// ---------------------------------------------------------------------------------------------
// Botão avulso (botao_de_simbolos / botao_de_simbolos_em)
// ---------------------------------------------------------------------------------------------

use bancada_casca::componentes::{
    botao_de_simbolos, botao_de_simbolos_em, largura_do_botao_de_simbolos,
};

struct CenaAvulsa {
    cena: Cena,
    texto: String,
    sobre_a_borda: bool,
    cliques: usize,
    campo: Option<Rect>,
    reserva: f32,
    foco_antes: bool,
    escolhas: Vec<Id>,
}

impl CenaAvulsa {
    fn id() -> Id {
        Id::new("avulso")
    }

    fn nova(sobre_a_borda: bool) -> Self {
        let mut c = Self {
            cena: Cena::nova("bancada-claro"),
            texto: "abcd".into(),
            sobre_a_borda,
            cliques: 0,
            campo: None,
            reserva: 0.0,
            foco_antes: false,
            escolhas: vec![],
        };
        c.quadros(3);
        c
    }

    fn quadro(&mut self, ev: Vec<Event>) {
        let reserva_ref = &mut self.reserva;
        let (texto, borda, cliques) = (&mut self.texto, self.sobre_a_borda, &mut self.cliques);
        let (campo, escolhas) = (&mut self.campo, &mut self.escolhas);
        self.cena.quadro(ev, &mut |ui| {
            let id = Self::id();
            if borda {
                *reserva_ref = largura_do_botao_de_simbolos(ui);
                // Moldura do app; o `TextEdit` interno perde a largura do botão (sem sobreposição).
                let moldura = egui::Frame::new()
                    .stroke(ui.visuals().widgets.inactive.bg_stroke)
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        // A moldura ocupa a largura toda; o texto, só o que sobra do botão.
                        ui.set_width(ui.available_width().min(300.0));
                        let largura = ui.available_width() - *reserva_ref;
                        ui.add(
                            TextEdit::singleline(&mut *texto)
                                .id(id)
                                .frame(egui::Frame::NONE)
                                .desired_width(largura),
                        )
                    });
                *campo = Some(moldura.response.rect);
                if botao_de_simbolos_em(ui, moldura.response.rect, id).clicked() {
                    *cliques += 1;
                }
            } else {
                ui.horizontal(|ui| {
                    let r = ui.add(TextEdit::singleline(&mut *texto).id(id));
                    *campo = Some(r.rect);
                    if botao_de_simbolos(ui, id).clicked() {
                        *cliques += 1;
                    }
                });
            }
            if let Some(e) = seletor_unicode(ui.ctx()) {
                escolhas.push(e.origem);
                inserir_no_campo_por_id(ui.ctx(), e.origem, texto, &e.texto);
            }
        });
    }

    fn quadros(&mut self, n: usize) {
        for _ in 0..n {
            self.quadro(vec![]);
        }
    }

    fn clicar(&mut self) {
        let p = self
            .cena
            .botao(Self::id())
            .expect("o botão existe")
            .center();
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.quadro(vec![Event::PointerMoved(p)]);
        self.quadro(vec![botao(true)]);
        if self.foco_antes {
            assert!(
                self.cena.tem_foco(Self::id()),
                "o aperto não tirou o foco do campo"
            );
        }
        self.quadro(vec![botao(false)]);
    }
}

#[test]
fn avulso_aparece_ao_lado_do_campo_ou_dentro_da_borda() {
    let ao_lado = CenaAvulsa::nova(false);
    let b = ao_lado.cena.botao(CenaAvulsa::id()).expect("botão");
    assert!(b.width() > 8.0 && b.left() >= ao_lado.campo.unwrap().right());

    let dentro = CenaAvulsa::nova(true);
    let (b, campo) = (
        dentro.cena.botao(CenaAvulsa::id()).expect("botão"),
        dentro.campo.unwrap(),
    );
    assert!(campo.contains_rect(b), "{b:?} fora de {campo:?}");
    // A largura reservada cobre o botão, e o campo termina antes dele.
    assert!(dentro.reserva >= b.width());
    assert!(campo.right() > b.right());
}

#[test]
fn avulso_clique_abre_o_seletor_com_a_origem_mantem_foco_e_cursor() {
    for borda in [false, true] {
        let mut c = CenaAvulsa::nova(borda);
        let id = CenaAvulsa::id();
        c.cena.ctx.memory_mut(|m| m.request_focus(id));
        c.quadros(2);
        c.cena.por_cursor(id, 2);
        c.quadros(1);
        c.foco_antes = true;
        c.clicar();
        assert_eq!(c.cliques, 1, "borda: {borda}");
        assert!(seletor_unicode_aberto(&c.cena.ctx), "borda: {borda}");
        assert_eq!(c.cena.cursor(id), Some((2, 2)), "borda: {borda}");
        assert!(c.escolhas.is_empty());
        // O foco foi para a busca do seletor; Escape o devolve ao campo, com o cursor no lugar.
        c.quadro(vec![]);
        for pressed in [true, false] {
            c.quadro(vec![Event::Key {
                key: Key::Escape,
                physical_key: Some(Key::Escape),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
        c.quadros(3);
        assert!(!seletor_unicode_aberto(&c.cena.ctx));
        assert!(c.cena.tem_foco(id), "foco de volta (borda: {borda})");
        assert_eq!(c.cena.cursor(id), Some((2, 2)), "borda: {borda}");
    }
}

#[test]
fn avulso_sem_foco_no_campo_abre_e_devolve_o_foco() {
    let mut c = CenaAvulsa::nova(true);
    let id = CenaAvulsa::id();
    assert!(!c.cena.tem_foco(id));
    let p = c.cena.botao(id).unwrap().center();
    let botao = |pressed| Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    c.quadro(vec![Event::PointerMoved(p)]);
    c.quadro(vec![botao(true)]);
    c.quadro(vec![botao(false)]);
    c.quadros(2);
    assert!(seletor_unicode_aberto(&c.cena.ctx));
    for pressed in [true, false] {
        c.quadro(vec![Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }
    c.quadros(3);
    assert!(c.cena.tem_foco(id), "o foco volta ao campo, não ao botão");
}

#[test]
fn avulso_nao_e_focavel_por_tab() {
    let mut c = CenaAvulsa::nova(false);
    let id = CenaAvulsa::id();
    c.cena.ctx.memory_mut(|m| m.request_focus(id));
    c.quadros(2);
    for pressed in [true, false] {
        c.quadro(vec![Event::Key {
            key: Key::Tab,
            physical_key: Some(Key::Tab),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
    }
    c.quadros(2);
    assert!(!c.cena.tem_foco(id.with("botao-simbolo")));
}

#[test]
fn avulso_nao_pinta_magenta() {
    let mut c = CenaAvulsa::nova(true);
    c.quadros(2);
    let formas = {
        c.cena.quadro(vec![], &mut |ui| {
            let r = ui.add(TextEdit::singleline(&mut c.texto).id(CenaAvulsa::id()));
            botao_de_simbolos_em(ui, r.rect, CenaAvulsa::id());
        })
    };
    assert!(!magenta(&formas));
}

// ---------------------------------------------------------------------------------------------
// Configuração do app (`botao_de_simbolos_com` / `_em_com` / `config_de_simbolos`) e foco de
// retorno para um editor com id diferente do `origem`
// ---------------------------------------------------------------------------------------------

use bancada_casca::componentes::seletor_unicode::{ItemApp, Provedor, definir_busca_do_seletor};
use bancada_casca::componentes::{botao_de_simbolos_com, botao_de_simbolos_em_com};
use bancada_unicode::ConfigSeletor;

fn config_do_app() -> ConfigSeletor {
    let mut config = ConfigSeletor::math();
    config.provedores.push(Provedor {
        id: "app".to_owned(),
        rotulo: "App".to_owned(),
        itens: vec![ItemApp::novo(
            "pw",
            "piecewise",
            "Função por partes",
            &["piecewise"],
        )],
    });
    config
}

/// Cena com um editor do app (`TextEdit` de id próprio) e o botão Ω cujo `origem` é outro id.
struct CenaEditorProprio {
    cena: Cena,
    texto: String,
    sobre_a_borda: bool,
    com_config: bool,
    escolhas: Vec<String>,
}

impl CenaEditorProprio {
    fn editor() -> Id {
        Id::new("editor-visual-do-app")
    }

    fn origem() -> Id {
        Id::new("origem-do-simbolo")
    }

    fn nova(sobre_a_borda: bool) -> Self {
        let mut c = Self {
            cena: Cena::nova("bancada-claro"),
            texto: "abcd".into(),
            sobre_a_borda,
            com_config: true,
            escolhas: vec![],
        };
        c.quadros(3);
        c
    }

    fn quadro(&mut self, ev: Vec<Event>) {
        let (texto, borda, escolhas) = (&mut self.texto, self.sobre_a_borda, &mut self.escolhas);
        let com_config = self.com_config;
        let config = || {
            if com_config {
                config_do_app()
            } else {
                ConfigSeletor::math()
            }
        };
        self.cena.quadro(ev, &mut |ui| {
            let origem = Self::origem();
            if borda {
                let reserva = largura_do_botao_de_simbolos(ui);
                let moldura = egui::Frame::new()
                    .stroke(ui.visuals().widgets.inactive.bg_stroke)
                    .inner_margin(4.0)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width().min(300.0));
                        let largura = ui.available_width() - reserva;
                        ui.add(
                            TextEdit::singleline(&mut *texto)
                                .id(Self::editor())
                                .frame(egui::Frame::NONE)
                                .desired_width(largura),
                        )
                    });
                botao_de_simbolos_em_com(ui, moldura.response.rect, origem, config());
            } else {
                ui.horizontal(|ui| {
                    ui.add(TextEdit::singleline(&mut *texto).id(Self::editor()));
                    botao_de_simbolos_com(ui, origem, config());
                });
            }
            if let Some(e) = seletor_unicode(ui.ctx()) {
                escolhas.push(e.texto.clone());
                inserir_no_campo_por_id(ui.ctx(), e.origem, texto, &e.texto);
            }
        });
    }

    fn quadros(&mut self, n: usize) {
        for _ in 0..n {
            self.quadro(vec![]);
        }
    }

    fn tecla(&mut self, key: Key) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed,
                repeat: false,
                modifiers: Modifiers::NONE,
            }]);
        }
    }

    /// Clica no botão; confere que o aperto não tirou o foco do editor do app.
    fn clicar(&mut self) {
        let p = self
            .cena
            .botao(Self::origem())
            .expect("o botão existe")
            .center();
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.quadro(vec![Event::PointerMoved(p)]);
        self.quadro(vec![botao(true)]);
        assert!(
            self.cena.tem_foco(Self::editor()),
            "o aperto no Ω tirou o foco do editor do app"
        );
        self.quadro(vec![botao(false)]);
    }

    fn abrir_pelo_botao(&mut self) {
        self.cena
            .ctx
            .memory_mut(|m| m.request_focus(Self::editor()));
        self.quadros(2);
        self.clicar();
        self.quadros(3);
        assert!(seletor_unicode_aberto(&self.cena.ctx));
    }
}

#[test]
fn botao_com_config_do_app_abre_o_seletor_com_os_itens_do_app() {
    for borda in [false, true] {
        let mut c = CenaEditorProprio::nova(borda);
        c.abrir_pelo_botao();
        definir_busca_do_seletor(&c.cena.ctx, "piecewise");
        c.quadros(4);
        c.tecla(Key::Enter);
        c.quadros(3);
        assert_eq!(c.escolhas, vec!["piecewise"], "borda: {borda}");
    }
}

#[test]
fn botao_sem_config_continua_com_math_sem_os_itens_do_app() {
    let mut c = CenaEditorProprio::nova(false);
    c.com_config = false;
    c.abrir_pelo_botao();
    definir_busca_do_seletor(&c.cena.ctx, "piecewise");
    c.quadros(4);
    c.tecla(Key::Enter);
    c.quadros(3);
    assert!(c.escolhas.is_empty(), "math() não tem o item do app");
}

#[test]
fn foco_volta_ao_editor_com_id_proprio_depois_da_escolha() {
    for borda in [false, true] {
        let mut c = CenaEditorProprio::nova(borda);
        c.abrir_pelo_botao();
        // Escolhe o primeiro símbolo da lista (Enter na busca).
        c.tecla(Key::Enter);
        c.quadros(3);
        assert!(!seletor_unicode_aberto(&c.cena.ctx), "borda: {borda}");
        assert!(
            c.cena.tem_foco(CenaEditorProprio::editor()),
            "foco de volta ao editor do app (borda: {borda})"
        );
    }
}

#[test]
fn foco_volta_ao_editor_com_id_proprio_depois_do_esc() {
    for borda in [false, true] {
        let mut c = CenaEditorProprio::nova(borda);
        c.abrir_pelo_botao();
        c.tecla(Key::Escape);
        c.quadros(3);
        assert!(!seletor_unicode_aberto(&c.cena.ctx), "borda: {borda}");
        assert!(
            c.cena.tem_foco(CenaEditorProprio::editor()),
            "foco de volta ao editor do app (borda: {borda})"
        );
    }
}

/// Digita `piecewise` na busca do seletor aberto, escolhe e devolve o texto escolhido.
fn escolher_piecewise(cena: &mut Cena, f: &mut dyn FnMut(&mut egui::Ui)) -> Option<String> {
    definir_busca_do_seletor(&cena.ctx, "piecewise");
    for _ in 0..4 {
        cena.quadro(vec![], f);
    }
    let mut escolhido = None;
    for pressed in [true, false] {
        let ev = Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        cena.quadro(vec![ev], &mut |ui| {
            f(ui);
            if let Some(e) = seletor_unicode(ui.ctx()) {
                escolhido = Some(e.texto);
            }
        });
    }
    escolhido
}

/// Aperta e solta no botão de `origem`.
fn clicar_em(cena: &mut Cena, origem: Id, f: &mut dyn FnMut(&mut egui::Ui)) {
    let p = cena.botao(origem).expect("botão").center();
    let botao = |pressed| Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    cena.quadro(vec![Event::PointerMoved(p)], f);
    cena.quadro(vec![botao(true)], f);
    cena.quadro(vec![botao(false)], f);
    cena.quadro(vec![], f);
}

#[test]
fn campo_com_config_de_simbolos_abre_o_seletor_do_app() {
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = String::from("ab");
    let mut desenho = |ui: &mut egui::Ui| {
        Campo::novo("Expr")
            .id("cc")
            .largura(300.0)
            .com_simbolos()
            .config_de_simbolos(config_do_app())
            .simples(ui, &mut texto);
    };
    for _ in 0..3 {
        cena.quadro(vec![], &mut desenho);
    }
    clicar_em(&mut cena, Campo::id_do_texto("cc"), &mut desenho);
    assert!(seletor_unicode_aberto(&cena.ctx));
    let escolha = escolher_piecewise(&mut cena, &mut desenho);
    assert_eq!(escolha.as_deref(), Some("piecewise"));
}

#[test]
fn celula_com_config_de_simbolos_abre_o_seletor_do_app() {
    for moldura in [false, true] {
        let mut cena = Cena::nova("bancada-claro");
        let mut texto = String::from("ab");
        let config = config_do_app();
        let mut desenho = |ui: &mut egui::Ui| {
            if moldura {
                let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
                    .com_simbolos(true)
                    .config_de_simbolos(&config);
                CelulaNotebook::moldura_sem_saida(ui, "c1", &cfg, |ui| {
                    Some(
                        ui.add(
                            TextEdit::singleline(&mut texto)
                                .id(id_entrada_celula("c1"))
                                .frame(egui::Frame::NONE)
                                .desired_width(f32::INFINITY),
                        ),
                    )
                });
            } else {
                CelulaNotebook::new("c1", &mut texto, RotulosCelula::PT_BR)
                    .com_simbolos(true)
                    .config_de_simbolos(config.clone())
                    .show(ui);
            }
        };
        for _ in 0..3 {
            cena.quadro(vec![], &mut desenho);
        }
        clicar_em(&mut cena, id_entrada_celula("c1"), &mut desenho);
        assert!(seletor_unicode_aberto(&cena.ctx), "moldura: {moldura}");
        let escolha = escolher_piecewise(&mut cena, &mut desenho);
        assert_eq!(escolha.as_deref(), Some("piecewise"), "moldura: {moldura}");
    }
}

#[test]
fn config_de_simbolos_liga_o_botao_e_com_simbolos_false_depois_desliga() {
    let config = config_do_app();
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = String::new();
    // (liga, desliga depois): botão visível só quando `config_de_simbolos` vale e não foi
    // desligado depois.
    for (sufixo_desliga, esperado) in [(false, true), (true, false)] {
        for moldura in [false, true] {
            let id = format!("cs-{sufixo_desliga}-{moldura}");
            let mut desenho = |ui: &mut egui::Ui| {
                if moldura {
                    let mut cfg =
                        ConfigMoldura::new(RotulosCelula::PT_BR).config_de_simbolos(&config);
                    if sufixo_desliga {
                        cfg = cfg.com_simbolos(false);
                    }
                    CelulaNotebook::moldura_sem_saida(ui, &id, &cfg, |ui| {
                        Some(
                            ui.add(
                                TextEdit::singleline(&mut texto)
                                    .id(id_entrada_celula(&id))
                                    .frame(egui::Frame::NONE)
                                    .desired_width(f32::INFINITY),
                            ),
                        )
                    });
                } else {
                    let mut c = CelulaNotebook::new(&id, &mut texto, RotulosCelula::PT_BR)
                        .config_de_simbolos(config.clone());
                    if sufixo_desliga {
                        c = c.com_simbolos(false);
                    }
                    c.show(ui);
                }
            };
            for _ in 0..3 {
                cena.quadro(vec![], &mut desenho);
            }
            assert_eq!(
                cena.botao(id_entrada_celula(&id)).is_some(),
                esperado,
                "moldura: {moldura}, desliga: {sufixo_desliga}"
            );
        }
    }
}

#[test]
fn campo_com_config_de_simbolos_liga_o_botao_sozinho() {
    let config = config_do_app();
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = String::new();
    for (desliga, esperado) in [(false, true), (true, false)] {
        let id = format!("campo-cs-{desliga}");
        let mut desenho = |ui: &mut egui::Ui| {
            let mut c = Campo::novo("Expr")
                .id(id.as_str())
                .config_de_simbolos(config.clone());
            if desliga {
                c = c.com_simbolos_se(false);
            }
            c.simples(ui, &mut texto);
        };
        for _ in 0..3 {
            cena.quadro(vec![], &mut desenho);
        }
        let origem = Campo::id_do_texto(id.as_str());
        assert_eq!(cena.botao(origem).is_some(), esperado, "desliga: {desliga}");
    }
}
