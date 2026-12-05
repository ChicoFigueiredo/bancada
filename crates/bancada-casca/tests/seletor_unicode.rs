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
    // `emoji_primeiro()` esconde sequências (o egui não as monta); sem `so_com_glifo` a bandeira
    // aparece e se insere.
    let mut config = ConfigSeletor::emoji_primeiro();
    config.so_com_glifo = false;
    cena.abrir(config);
    cena.digitar("bandeira brasil");
    let escolha = cena.tecla(Key::Enter, Modifiers::NONE).expect("insere");
    assert_eq!(escolha.texto, "🇧🇷");
    assert_eq!(escolha.selecao_original, Some((2, 4)));
    cena.quadros(2);
    assert_eq!(cena.texto, "ab🇧🇷ef");
}

// -- reexportações, atalho, texto fora do quadro, busca por código, itens do app ---------------

#[test]
fn a_casca_reexporta_o_crate_e_os_tipos_do_seletor() {
    // O app usa só `bancada_casca`: os mesmos tipos por três caminhos.
    let a: bancada_casca::bancada_unicode::ConfigSeletor = ConfigSeletor::math();
    let b: bancada_casca::componentes::seletor_unicode::ConfigSeletor = a.clone();
    let c: bancada_casca::componentes::ConfigSeletor = b;
    let _: Option<bancada_casca::componentes::Item> = None;
    let _: bancada_casca::componentes::Memoria = bancada_casca::bancada_unicode::Memoria::nova();
    let _: Option<bancada_casca::componentes::Destino> = None;
    assert_eq!(c, a);
}

#[test]
fn a_acao_inserir_simbolo_leva_o_atalho_padrao_sem_conflito() {
    use bancada_casca::acoes::ListaDeAcoes;
    use bancada_casca::comandos_comuns::acao_inserir_simbolo;
    use bancada_casca::componentes::ATALHO_PADRAO;
    let acao = acao_inserir_simbolo(&bancada_casca::Textos::pt_br(), true);
    let atalho = acao.atalho.expect("a Ação já traz o atalho");
    assert!(atalho.bate(ATALHO_PADRAO.logical_key, ATALHO_PADRAO.modifiers));
    let lista = ListaDeAcoes::nova(vec![acao]).expect("sem conflito");
    assert_eq!(
        lista
            .por_atalho(ATALHO_PADRAO.logical_key, ATALHO_PADRAO.modifiers)
            .map(|a| a.id.as_str()),
        Some("inserir.simbolo")
    );
}

#[test]
fn o_atalho_padrao_e_consumido_uma_vez_so() {
    let ctx = Context::default();
    let ev = Event::Key {
        key: Key::Space,
        physical_key: Some(Key::Space),
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND | Modifiers::SHIFT,
    };
    let entrada = RawInput {
        events: vec![ev],
        ..RawInput::default()
    };
    let (mut primeira, mut segunda) = (false, false);
    let mut saida = ctx.run_ui(entrada, |_ui| {
        primeira = bancada_casca::componentes::consumir_atalho_padrao(&ctx);
        segunda = bancada_casca::componentes::consumir_atalho_padrao(&ctx);
    });
    saida.textures_delta.clear();
    assert!(primeira && !segunda);
}

#[test]
fn inserir_no_texto_usa_indices_em_caracteres() {
    use bancada_casca::componentes::{inserir_em_intervalo, inserir_na_selecao, inserir_no_texto};
    use egui::text::{CCursor, CCursorRange};
    // multibyte antes do cursor: "çã" ocupa 4 bytes, mas 2 caracteres
    let mut t = "çãb".to_owned();
    let mut cursor = 2;
    assert!(inserir_no_texto(&mut t, &mut cursor, "ℵ"));
    assert_eq!(t, "çãℵb");
    assert_eq!(cursor, 3);
    // fim do texto e cursor além do fim
    let mut cursor = 99;
    assert!(inserir_no_texto(&mut t, &mut cursor, "🇧🇷"));
    assert_eq!(t, "çãℵb🇧🇷");
    assert_eq!(
        cursor,
        4 + 2,
        "o cursor conta caracteres (a bandeira tem 2)"
    );
    // vazio não mexe
    let mut cursor = 1;
    assert!(!inserir_no_texto(&mut t, &mut cursor, ""));
    assert_eq!((t.as_str(), cursor), ("çãℵb🇧🇷", 1));
    // texto vazio
    let (mut vazio, mut c) = (String::new(), 0);
    assert!(inserir_no_texto(&mut vazio, &mut c, "α"));
    assert_eq!((vazio.as_str(), c), ("α", 1));
    // seleção substituída, inclusive invertida
    let mut t = "aéb→cd".to_owned();
    let mut sel = CCursorRange::two(CCursor::new(4), CCursor::new(1));
    assert!(inserir_na_selecao(&mut t, &mut sel, "∑"));
    assert_eq!(t, "a∑cd");
    assert_eq!(sel, CCursorRange::one(CCursor::new(2)));
    // seleção recolhida insere no cursor
    let mut sel = CCursorRange::one(CCursor::new(1));
    assert!(inserir_na_selecao(&mut t, &mut sel, "é"));
    assert_eq!(t, "aé∑cd");
    // intervalo fora do texto é limitado
    let mut t = "ab".to_owned();
    assert_eq!(inserir_em_intervalo(&mut t, 1, 50, "Z"), 2);
    assert_eq!(t, "aZ");
}

#[test]
fn definir_busca_preenche_a_busca_por_codigo() {
    use bancada_casca::componentes::{
        abrir_seletor_unicode_com_busca, busca_do_seletor, definir_busca_do_seletor,
    };
    let mut cena = Cena::nova("");
    abrir_seletor_unicode_com_busca(
        &cena.ctx,
        cena.ancora,
        cena.origem,
        ConfigSeletor::math(),
        "U+2135",
    );
    cena.quadros(4);
    assert_eq!(busca_do_seletor(&cena.ctx), "U+2135");
    let escolha = cena.tecla(Key::Enter, Modifiers::NONE).expect("insere");
    assert_eq!(escolha.texto, "ℵ");

    // depois de aberto, também se define a busca
    cena.abrir(ConfigSeletor::math());
    definir_busca_do_seletor(&cena.ctx, "U+03B1");
    cena.quadros(3);
    let escolha = cena.tecla(Key::Enter, Modifiers::NONE).expect("insere");
    assert_eq!(escolha.texto, "α");

    // fechado, não faz nada
    definir_busca_do_seletor(&cena.ctx, "x");
    assert_eq!(busca_do_seletor(&cena.ctx), "U+03B1");
}

fn config_com_itens_do_app() -> ConfigSeletor {
    use bancada_casca::componentes::{ItemApp, Provedor};
    let mut config = ConfigSeletor::math();
    config.provedores.push(Provedor {
        id: "app".to_owned(),
        rotulo: "App".to_owned(),
        itens: vec![
            ItemApp::novo("raiz", "sqrt(x)", "Raiz quadrada", &["raiz"]),
            ItemApp::novo("pw", "piecewise", "Função por partes", &["piecewise"]),
        ],
    });
    config
}

#[test]
fn itens_do_app_longos_desenham_e_inserem_o_texto() {
    let mut cena = Cena::nova("");
    cena.abrir(config_com_itens_do_app());
    cena.digitar("piecewise");
    cena.quadros(3); // grade e detalhe desenhados com o item do app
    let escolha = cena.tecla(Key::Enter, Modifiers::NONE).expect("insere");
    assert_eq!(escolha.texto, "piecewise");
    assert!(matches!(
        escolha.item.fonte,
        bancada_casca::componentes::seletor_unicode::Fonte::App { .. }
    ));
}

// ---------------------------------------------------------------------------------------------
// Emojis sem glifo: `so_com_glifo` testa as mesmas famílias com que a grade desenha.
// ---------------------------------------------------------------------------------------------

/// Chips de código (texto monoespaçado em corpo 9, o que a grade usa quando não há glifo).
fn chips_de_codigo(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
    fn coleta(s: &egui::Shape, fora: &mut Vec<String>) {
        match s {
            egui::Shape::Text(t) => {
                let chip = t.galley.job.sections.iter().any(|sec| {
                    sec.format.font_id.family == egui::FontFamily::Monospace
                        && (sec.format.font_id.size - 9.0).abs() < 0.01
                });
                if chip {
                    fora.push(t.galley.job.text.clone());
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| coleta(s, fora)),
            _ => {}
        }
    }
    let mut fora = Vec::new();
    shapes.iter().for_each(|c| coleta(&c.shape, &mut fora));
    fora
}

/// Os textos desenhados com a família de cada um.
fn textos_com_familia(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, egui::FontFamily)> {
    fn coleta(s: &egui::Shape, fora: &mut Vec<(String, egui::FontFamily)>) {
        match s {
            egui::Shape::Text(t) => {
                for sec in &t.galley.job.sections {
                    fora.push((t.galley.job.text.clone(), sec.format.font_id.family.clone()));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| coleta(s, fora)),
            _ => {}
        }
    }
    let mut fora = Vec::new();
    shapes.iter().for_each(|c| coleta(&c.shape, &mut fora));
    fora
}

/// Um quadro com o seletor aberto pela busca `busca`: os desenhos do último quadro.
fn desenhos_da_busca(ctx: &Context, busca: &str) -> Vec<egui::epaint::ClippedShape> {
    desenhos_da_busca_com(ctx, busca, ConfigSeletor::math())
}

/// Como [`desenhos_da_busca`], com a configuração escolhida (busca vazia: a aba inicial).
fn desenhos_da_busca_com(
    ctx: &Context,
    busca: &str,
    config: ConfigSeletor,
) -> Vec<egui::epaint::ClippedShape> {
    let origem = Id::new("emoji-origem");
    let ancora = Rect::from_min_size(pos2(20.0, 20.0), vec2(200.0, 24.0));
    let mut tempo = 10.0;
    let mut quadro = |ctx: &Context| {
        tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(tempo),
            ..RawInput::default()
        };
        let mut saida = ctx.run_ui(entrada, |_| {
            let _ = seletor_unicode(ctx);
        });
        saida.textures_delta.clear();
        saida.shapes
    };
    Indice::aquecer();
    quadro(ctx);
    abrir_seletor_unicode(ctx, ancora, origem, config);
    bancada_casca::componentes::definir_busca_do_seletor(ctx, busca);
    // O índice carrega em segundo plano: espera a grade aparecer (no máximo ~10 s).
    let mut shapes = Vec::new();
    for _ in 0..1000 {
        shapes = quadro(ctx);
        let carregando = textos_com_familia(&shapes)
            .iter()
            .any(|(t, _)| t.starts_with("Carregando"));
        if !carregando {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    for _ in 0..3 {
        shapes = quadro(ctx);
    }
    fechar_seletor_unicode(ctx);
    shapes
}

fn so_emoji_e_chips(
    shapes: &[egui::epaint::ClippedShape],
) -> (Vec<String>, Vec<(String, egui::FontFamily)>) {
    let emojis = textos_com_familia(shapes)
        .into_iter()
        // Só as amostras (não os rótulos da interface, como "☆ Favorito").
        .filter(|(t, _)| {
            t.chars().any(|c| c as u32 >= 0x2600) && !t.chars().any(|c| c.is_ascii_alphabetic())
        })
        .collect();
    (chips_de_codigo(shapes), emojis)
}

fn so_fontes_ubuntu() -> egui::FontDefinitions {
    let mut defs = egui::FontDefinitions::default();
    for lista in defs.families.values_mut() {
        lista.retain(|k| k.starts_with("Ubuntu") || k == "Hack");
    }
    defs
}

#[test]
fn so_com_glifo_nao_deixa_emoji_sem_glifo_virar_chip_de_codigo() {
    // Fontes padrão do egui: o que a busca "raiz" mostra tem glifo; nada vira chip hex.
    let ctx = Context::default();
    let (chips, _) = so_emoji_e_chips(&desenhos_da_busca(&ctx, "raiz"));
    assert!(chips.is_empty(), "chips de código: {chips:?}");
}

#[test]
fn so_com_glifo_esconde_emoji_quando_nenhuma_familia_instalada_cobre() {
    // Sem nenhuma fonte de emoji nas famílias, o emoji da busca some em vez de aparecer como
    // chip com o código hexadecimal.
    let ctx = Context::default();
    ctx.set_fonts(so_fontes_ubuntu());
    let (chips, emojis) = so_emoji_e_chips(&desenhos_da_busca(&ctx, "chuva"));
    assert!(chips.is_empty(), "chips de código: {chips:?}");
    assert!(emojis.is_empty(), "emojis sem glifo desenhados: {emojis:?}");
}

#[test]
fn so_com_glifo_aceita_emoji_de_familia_nomeada() {
    // A fonte de emoji vem de uma família nomeada do app (fora da proporcional e da
    // monoespaçada): o emoji aparece, desenhado nessa família, sem chip.
    let ctx = Context::default();
    let mut defs = so_fontes_ubuntu();
    let nome = egui::FontFamily::Name("emoji-do-app".into());
    defs.families.insert(
        nome.clone(),
        vec!["NotoEmoji-Regular".to_owned(), "emoji-icon-font".to_owned()],
    );
    ctx.set_fonts(defs);
    let (chips, emojis) = so_emoji_e_chips(&desenhos_da_busca(&ctx, "chuva"));
    assert!(chips.is_empty(), "chips de código: {chips:?}");
    assert!(
        emojis.iter().any(|(_, f)| *f == nome),
        "o emoji deveria ser desenhado na família do app: {emojis:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// Fontes de reserva (`fontes-de-simbolos`) e sequências emoji.
// ---------------------------------------------------------------------------------------------

/// Contexto com as fontes da família `bancada` (e, com a feature, as reservas Noto).
fn contexto_com_familia() -> Context {
    let ctx = Context::default();
    ctx.set_fonts(bancada_casca::fontes::definicoes_com_familia(
        "bancada",
        egui::FontDefinitions::default(),
    ));
    ctx
}

#[test]
fn aba_de_emojis_padrao_nao_mostra_chip_de_codigo() {
    // A aba inicial do `emoji_primeiro()` (Emojis, sem busca): nada de chip com código.
    let ctx = contexto_com_familia();
    let (chips, emojis) = so_emoji_e_chips(&desenhos_da_busca_com(
        &ctx,
        "",
        ConfigSeletor::emoji_primeiro(),
    ));
    assert!(chips.is_empty(), "chips de código: {chips:?}");
    assert!(!emojis.is_empty(), "a aba de emojis não desenhou emoji");
}

#[test]
fn busca_por_emoji_de_sequencia_some_em_vez_de_virar_letras_soltas() {
    // Bandeira (indicadores regionais), família (ZWJ), tom de pele e keycap exigem shaping, que
    // o egui não faz: o seletor não os mostra (o emoji base continua).
    let ctx = contexto_com_familia();
    for busca in [
        "bandeira brasil",
        "familia",
        "joinha tom de pele",
        "teclas 1",
    ] {
        let shapes = desenhos_da_busca_com(&ctx, busca, ConfigSeletor::emoji_primeiro());
        let (chips, emojis) = so_emoji_e_chips(&shapes);
        assert!(chips.is_empty(), "{busca}: chips {chips:?}");
        for (t, _) in emojis
            .iter()
            .filter(|(t, _)| t.chars().all(|c| !c.is_ascii() && !c.is_alphabetic()))
        {
            let n = t
                .chars()
                .filter(|c| !matches!(*c, '\u{FE0F}' | '\u{FE0E}'))
                .count();
            assert!(
                n <= 1 && !t.contains(['\u{200D}', '\u{20E3}']),
                "{busca}: sequência desenhada: {t:?}"
            );
        }
    }
}

#[cfg(feature = "fontes-de-simbolos")]
#[test]
fn busca_raiz_com_as_reservas_nao_tem_chip() {
    let ctx = contexto_com_familia();
    let (chips, _) = so_emoji_e_chips(&desenhos_da_busca(&ctx, "raiz"));
    assert!(chips.is_empty(), "chips de código: {chips:?}");
}

#[test]
fn emoji_da_noto_emoji_aparece_mesmo_sendo_a_fonte_do_glifo_de_substituicao() {
    // O egui 0.36 responde `has_glyph == false` para tudo o que a fonte do ◻ (a NotoEmoji)
    // desenha; o seletor lê a `cmap` e mostra o 😀 em vez de escondê-lo ou virar chip.
    let ctx = Context::default();
    let (chips, emojis) = so_emoji_e_chips(&desenhos_da_busca(&ctx, "grinning face"));
    assert!(chips.is_empty(), "chips de código: {chips:?}");
    assert!(
        emojis.iter().any(|(t, _)| t.contains('😀')),
        "😀 sumiu: {emojis:?}"
    );
}

#[cfg(feature = "fontes-de-simbolos")]
#[test]
fn lista_filtrada_e_refeita_quando_as_fontes_de_reserva_chegam_depois() {
    // O seletor abre com as fontes padrão do egui (sem ℘); as reservas chegam depois, sem a
    // busca mudar: a lista filtrada por `so_com_glifo` tem de ser refeita e mostrar o ℘.
    let ctx = Context::default();
    let mut tempo = 10.0;
    let mut quadro = |ctx: &Context| {
        tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(tempo),
            ..RawInput::default()
        };
        let mut saida = ctx.run_ui(entrada, |_| {
            let _ = seletor_unicode(ctx);
        });
        saida.textures_delta.clear();
        textos_com_familia(&saida.shapes)
    };
    let tem_p = |t: &[(String, egui::FontFamily)]| t.iter().any(|(t, _)| t.contains('\u{2118}'));
    Indice::aquecer();
    quadro(&ctx);
    let ancora = Rect::from_min_size(pos2(20.0, 20.0), vec2(200.0, 24.0));
    abrir_seletor_unicode(&ctx, ancora, Id::new("origem-p"), ConfigSeletor::math());
    bancada_casca::componentes::definir_busca_do_seletor(&ctx, "U+2118");
    for _ in 0..1000 {
        let t = quadro(&ctx);
        if !t.iter().any(|(t, _)| t.starts_with("Carregando")) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let antes = quadro(&ctx);
    assert!(!tem_p(&antes), "℘ apareceu sem as reservas");
    assert!(antes.iter().any(|(t, _)| t == "U+2118"), "o seletor fechou");
    ctx.set_fonts(bancada_casca::fontes::definicoes_com_familia(
        "bancada",
        egui::FontDefinitions::default(),
    ));
    let visto = (0..5).any(|_| tem_p(&quadro(&ctx)));
    assert!(visto, "a lista não foi refeita quando as fontes chegaram");
}
