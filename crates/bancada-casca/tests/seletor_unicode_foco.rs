//! O seletor de caracteres com dois campos na tela: a escolha tem de cair no campo em que o
//! usuário estava digitando quando o seletor abriu, nunca em outro.
//!
//! Reproduz o relato do math-derive: o app abria o seletor (atalho) com a `origem` tirada do
//! próprio estado ("célula ativa") enquanto o foco estava noutra caixa. O símbolo entrava na
//! caixa guardada e o cursor voltava para a caixa em foco.

use bancada_casca::componentes::{
    InsercaoUnicode, abrir_seletor_unicode, aplicar_insercao_como_digitada, foco_do_teclado,
    inserir_como_digitado, inserir_no_campo_por_id, seletor_unicode, seletor_unicode_aberto,
};
use bancada_casca::egui::{self, Context, Event, Id, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_unicode::{ConfigSeletor, Indice};

struct Cena {
    ctx: Context,
    a: String,
    b: String,
    tempo: f64,
}

const A: &str = "campo-a";
const B: &str = "campo-b";

fn id(nome: &str) -> Id {
    Id::new(nome)
}

impl Cena {
    fn nova() -> Self {
        Indice::aquecer();
        let mut cena = Self {
            ctx: Context::default(),
            a: "a=".to_owned(),
            b: "b=".to_owned(),
            tempo: 0.0,
        };
        cena.quadros(2);
        cena
    }

    /// Um quadro como um app fora da casca: a pendência "como digitada" primeiro, os dois campos,
    /// depois o seletor. A escolha volta para quem a trata.
    fn quadro(&mut self, eventos: Vec<Event>) -> Option<InsercaoUnicode> {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let ctx = self.ctx.clone();
        let (a, b) = (&mut self.a, &mut self.b);
        let mut escolha = None;
        let mut saida = self.ctx.run_ui(entrada, |ui| {
            aplicar_insercao_como_digitada(&ctx);
            ui.add(egui::TextEdit::singleline(a).id(id(A)));
            ui.add(egui::TextEdit::singleline(b).id(id(B)));
            escolha = seletor_unicode(&ctx);
        });
        saida.textures_delta.clear();
        escolha
    }

    fn quadros(&mut self, n: usize) {
        for _ in 0..n {
            self.quadro(vec![]);
        }
    }

    fn focar(&mut self, nome: &str) {
        self.ctx.memory_mut(|m| m.request_focus(id(nome)));
        self.quadros(2);
    }

    fn escolher(&mut self, busca: &str) -> InsercaoUnicode {
        self.quadro(vec![Event::Text(busca.to_owned())]);
        self.quadros(2);
        let ev = |pressed| Event::Key {
            key: Key::Enter,
            physical_key: Some(Key::Enter),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let r = self.quadro(vec![ev(true)]);
        let r2 = self.quadro(vec![ev(false)]);
        r.or(r2).expect("Enter insere o realçado")
    }

    fn foco(&self) -> Option<Id> {
        self.ctx.memory(|m| m.focused())
    }
}

#[test]
fn origem_tirada_do_estado_do_app_poe_o_texto_numa_caixa_e_o_cursor_noutra() {
    // O defeito, como acontecia: o foco está em B, o app abre com a origem A.
    let mut cena = Cena::nova();
    cena.focar(B);
    abrir_seletor_unicode(&cena.ctx, Rect::NOTHING, id(A), ConfigSeletor::math());
    cena.quadros(3);
    let escolha = cena.escolher("alef");
    assert_eq!(escolha.origem, id(A));
    assert_eq!(
        escolha.foco_na_abertura,
        Some(id(B)),
        "a escolha diz onde estava o foco ao abrir"
    );
    inserir_no_campo_por_id(&cena.ctx, escolha.origem, &mut cena.a, &escolha.texto);
    cena.quadros(2);
    assert_eq!(cena.a, "a=ℵ", "o texto entrou na caixa A...");
    assert_eq!(cena.foco(), Some(id(B)), "...mas o cursor voltou para B");
}

#[test]
fn abrir_com_o_foco_do_teclado_insere_na_caixa_em_uso() {
    let mut cena = Cena::nova();
    cena.focar(A);
    cena.focar(B);
    let origem = foco_do_teclado(&cena.ctx).expect("B tem o foco");
    assert_eq!(origem, id(B));
    abrir_seletor_unicode(&cena.ctx, Rect::NOTHING, origem, ConfigSeletor::math());
    cena.quadros(3);
    assert_eq!(
        foco_do_teclado(&cena.ctx),
        None,
        "as zonas do seletor não contam"
    );
    let escolha = cena.escolher("alef");
    assert_eq!(escolha.origem, id(B));
    assert_eq!(escolha.foco_na_abertura, Some(id(B)));
    inserir_no_campo_por_id(&cena.ctx, escolha.origem, &mut cena.b, &escolha.texto);
    cena.quadros(2);
    assert_eq!((cena.a.as_str(), cena.b.as_str()), ("a=", "b=ℵ"));
    assert_eq!(cena.foco(), Some(id(B)));
}

#[test]
fn inserir_como_digitado_entra_no_campo_so_pelo_id() {
    let mut cena = Cena::nova();
    cena.focar(B);
    abrir_seletor_unicode(&cena.ctx, Rect::NOTHING, id(B), ConfigSeletor::math());
    cena.quadros(3);
    assert!(seletor_unicode_aberto(&cena.ctx));
    let escolha = cena.escolher("alef");
    assert!(inserir_como_digitado(
        &cena.ctx,
        escolha.origem,
        &escolha.texto
    ));
    cena.quadros(2);
    assert_eq!((cena.a.as_str(), cena.b.as_str()), ("a=", "b=ℵ"));
    assert_eq!(cena.foco(), Some(id(B)));
}

#[test]
fn inserir_como_digitado_nao_cai_noutra_caixa_se_o_foco_mudou() {
    let mut cena = Cena::nova();
    cena.focar(B);
    assert!(inserir_como_digitado(&cena.ctx, id(B), "ℵ"));
    // Antes do quadro seguinte o foco foi para A (um clique, um Tab): nada entra em lugar nenhum.
    cena.ctx.memory_mut(|m| m.request_focus(id(A)));
    cena.quadros(2);
    assert_eq!((cena.a.as_str(), cena.b.as_str()), ("a=", "b="));
}
