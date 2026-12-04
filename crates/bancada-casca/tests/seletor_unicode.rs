//! O seletor de caracteres, sem janela: digita "alef", aperta Enter e confere a inserção, o
//! foco de volta no campo, a política de histórico e a circulação do Tab.

use bancada_casca::componentes::{
    InsercaoUnicode, abrir_seletor_unicode, fechar_seletor_unicode, inserir_no_campo,
    memoria_do_seletor, seletor_unicode, seletor_unicode_aberto,
};
use bancada_casca::egui::{self, Context, Event, Id, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_unicode::{Categoria, ConfigSeletor, Indice, PoliticaHistorico};

struct Cena {
    ctx: Context,
    texto: String,
    origem: Id,
    ancora: Rect,
    tempo: f64,
}

impl Cena {
    fn nova(texto: &str) -> Self {
        Indice::aquecer();
        let ctx = Context::default();
        let mut cena = Self {
            ctx,
            texto: texto.to_owned(),
            origem: Id::new("campo-de-origem"),
            ancora: Rect::from_min_size(pos2(20.0, 20.0), vec2(200.0, 24.0)),
            tempo: 0.0,
        };
        // Dois quadros para o campo existir; foco no campo, cursor no fim.
        cena.quadro(vec![]);
        cena.ctx.memory_mut(|m| m.request_focus(cena.origem));
        cena.quadro(vec![]);
        cena
    }

    /// Um quadro: o campo de origem e depois o seletor, como um app faria.
    fn quadro(&mut self, eventos: Vec<Event>) -> Option<InsercaoUnicode> {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let (origem, ctx) = (self.origem, self.ctx.clone());
        let texto = &mut self.texto;
        let ancora = &mut self.ancora;
        let mut escolha = None;
        let mut saida = self.ctx.run_ui(entrada, |ui| {
            let r = ui.add(egui::TextEdit::singleline(texto).id(origem));
            *ancora = r.rect;
            escolha = seletor_unicode(&ctx);
            if let Some(e) = &escolha {
                assert_eq!(e.origem, origem);
                let texto_novo = e.texto.clone();
                assert!(inserir_no_campo(ui, &r, texto, &texto_novo));
            }
        });
        saida.textures_delta.clear();
        escolha
    }

    fn quadros(&mut self, n: usize) {
        for _ in 0..n {
            self.quadro(vec![]);
        }
    }

    fn digitar(&mut self, s: &str) {
        self.quadro(vec![Event::Text(s.to_owned())]);
        self.quadros(2);
    }

    fn tecla(&mut self, key: Key, mods: Modifiers) -> Option<InsercaoUnicode> {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: mods,
        };
        let r = self.quadro(vec![ev(true)]);
        let r2 = self.quadro(vec![ev(false)]);
        r.or(r2)
    }

    fn abrir(&mut self, config: ConfigSeletor) {
        abrir_seletor_unicode(&self.ctx, self.ancora, self.origem, config);
        self.quadros(4);
    }

    fn foco(&self) -> Option<Id> {
        self.ctx.memory(|m| m.focused())
    }
}

#[test]
fn digitar_alef_e_enter_insere_o_item_e_devolve_o_foco() {
    let mut cena = Cena::nova("olá ");
    cena.abrir(ConfigSeletor::math());
    assert!(seletor_unicode_aberto(&cena.ctx));
    let busca = cena.foco().expect("a busca tem o foco ao abrir");
    assert_ne!(busca, cena.origem, "o foco saiu do campo para a busca");

    cena.digitar("alef");
    let escolha = cena
        .tecla(Key::Enter, Modifiers::NONE)
        .expect("Enter insere o realçado");
    // no contexto matemático, ℵ (Matemática) vem antes de א (Hebraico)
    assert_eq!(escolha.texto, "ℵ");
    assert_eq!(escolha.item.codigos, vec![0x2135]);
    assert_eq!(escolha.origem, cena.origem);
    assert!(!seletor_unicode_aberto(&cena.ctx));

    cena.quadros(2);
    assert_eq!(cena.texto, "olá ℵ", "uma só inserção, no cursor");
    assert_eq!(cena.foco(), Some(cena.origem), "o foco voltou ao campo");
    // o seletor devolve a escolha uma vez só
    assert!(cena.quadro(vec![]).is_none());
    // recentes gravados pela política padrão, sem a consulta
    let m = memoria_do_seletor(&cena.ctx);
    assert_eq!(m.recentes(), ["ℵ"]);
    assert!(
        !serde_json::to_string(&m)
            .unwrap_or_default()
            .contains("alef")
    );
}

#[test]
fn politica_nao_gravar_nao_guarda_nada() {
    let mut cena = Cena::nova("");
    let mut config = ConfigSeletor::math();
    config.historico = PoliticaHistorico::NaoGravar;
    cena.abrir(config);
    cena.digitar("alfa");
    let escolha = cena.tecla(Key::Enter, Modifiers::NONE).expect("insere");
    assert_eq!(escolha.texto, "α");
    assert!(memoria_do_seletor(&cena.ctx).vazia());
}

#[test]
fn escape_fecha_sem_inserir_e_devolve_o_foco() {
    let mut cena = Cena::nova("abc");
    cena.abrir(ConfigSeletor::math());
    cena.digitar("alef");
    assert!(cena.tecla(Key::Escape, Modifiers::NONE).is_none());
    cena.quadros(2);
    assert!(!seletor_unicode_aberto(&cena.ctx));
    assert_eq!(cena.foco(), Some(cena.origem));
    assert_eq!(cena.texto, "abc", "nada foi inserido");
}

#[test]
fn tab_circula_busca_abas_grade_detalhe_e_volta() {
    let mut cena = Cena::nova("");
    cena.abrir(ConfigSeletor::math());
    let busca = cena.foco().unwrap();
    let mut vistos = vec![busca];
    for _ in 0..4 {
        cena.tecla(Key::Tab, Modifiers::NONE);
        cena.quadros(1);
        let f = cena.foco().unwrap();
        vistos.push(f);
        assert_ne!(f, cena.origem, "o Tab não sai do seletor");
    }
    assert_eq!(vistos[4], vistos[0], "quatro Tabs voltam à busca");
    assert_eq!(
        vistos[..4]
            .iter()
            .collect::<std::collections::HashSet<_>>()
            .len(),
        4,
        "quatro paradas distintas"
    );
    // Shift+Tab volta
    cena.tecla(Key::Tab, Modifiers::SHIFT);
    cena.quadros(1);
    assert_eq!(cena.foco().unwrap(), vistos[3]);
    fechar_seletor_unicode(&cena.ctx);
    cena.quadros(2);
    assert_eq!(cena.foco(), Some(cena.origem));
}

#[test]
fn setas_movem_o_realce_na_grade_e_enter_insere() {
    let mut cena = Cena::nova("");
    cena.abrir(ConfigSeletor::math());
    // Tab, Tab: grade. Primeiro item da aba Matemática, depois uma seta para a direita.
    cena.tecla(Key::Tab, Modifiers::NONE);
    cena.tecla(Key::Tab, Modifiers::NONE);
    cena.quadros(1);
    let primeiro = cena.tecla(Key::ArrowRight, Modifiers::NONE);
    assert!(primeiro.is_none());
    let escolha = cena
        .tecla(Key::Enter, Modifiers::NONE)
        .expect("Enter na grade insere");
    let itens = bancada_unicode::itens_da_aba(
        Indice::embutido(),
        &ConfigSeletor::math(),
        &bancada_unicode::Memoria::nova(),
        Categoria::Matematica,
    );
    assert_eq!(
        escolha.texto, itens[1].texto,
        "a seta moveu do primeiro para o segundo"
    );
    cena.quadros(2);
    assert_eq!(cena.texto, itens[1].texto);
}

#[test]
fn invisivel_nao_insere_onde_o_campo_nao_aceita() {
    let mut cena = Cena::nova("x");
    cena.abrir(ConfigSeletor::math());
    cena.digitar("zwj");
    assert!(cena.tecla(Key::Enter, Modifiers::NONE).is_none());
    assert!(
        seletor_unicode_aberto(&cena.ctx),
        "continua aberto, com o aviso"
    );
    assert_eq!(cena.texto, "x");

    let mut cena = Cena::nova("x");
    cena.abrir(ConfigSeletor::texto_multilingue());
    cena.digitar("zwj");
    let escolha = cena
        .tecla(Key::Enter, Modifiers::NONE)
        .expect("este contexto aceita");
    assert_eq!(escolha.item.codigos, vec![0x200D]);
}

#[test]
fn inserir_no_campo_troca_a_selecao_em_uma_edicao() {
    use egui::text::{CCursor, CCursorRange};
    let mut cena = Cena::nova("abcdef");
    // seleciona "cd"
    let mut estado = egui::TextEdit::load_state(&cena.ctx, cena.origem).unwrap_or_default();
    estado
        .cursor
        .set_char_range(Some(CCursorRange::two(CCursor::new(2), CCursor::new(4))));
    egui::TextEdit::store_state(&cena.ctx, cena.origem, estado);
    cena.abrir(ConfigSeletor::emoji_primeiro());
    cena.digitar("bandeira brasil");
    let escolha = cena.tecla(Key::Enter, Modifiers::NONE).expect("insere");
    assert_eq!(escolha.texto, "🇧🇷");
    assert_eq!(escolha.selecao_original, Some((2, 4)));
    cena.quadros(2);
    assert_eq!(cena.texto, "ab🇧🇷ef");
}
