//! §7.5 e §7.6: abas fixas (Arquivo, Início, Inserir, Exibir) nos três modos, a aba contextual
//! que não rouba a aba atual, os comandos comuns de edição e "Inserir símbolo", sem janela.

use bancada_casca::egui::{self, Event, Key, Modifiers, RawInput, Rect, pos2, vec2};
use bancada_casca::{
    Aba, AbaFixa, Acao, AppCasca, Casca, ConfigCasca, Elo, EstadoEdicao, Grupo, GrupoNavegacao,
    Local, ModoRibbon, Pedido, Rota, ids, pedir,
};

const TOKENS: &str = include_str!("../dados-de-exemplo/tokens.json");
const TEMAS: &str = include_str!("../dados-de-exemplo/temas.json");

#[derive(Default)]
struct AppEdicao {
    edicao: EstadoEdicao,
    selecionado: bool,
    com_campo: bool,
    campo: String,
    executadas: Vec<String>,
    simbolos: u32,
    pode_simbolo: Option<bool>,
    /// Grupos a mais na aba Início, para estourar a largura do Ribbon.
    grupos_extras: u32,
}

impl AppCasca for AppEdicao {
    fn acoes(&self) -> Vec<Acao> {
        vec![
            Acao::nova("app.fazer", "Fazer").keytip("F"),
            Acao::nova("app.grafico", "Estilo do gráfico").keytip("G"),
        ]
    }
    fn abas(&self) -> Vec<Aba> {
        vec![
            // Antes das fixas de propósito: a casca mantém a ordem.
            Aba::nova("dominio", "Domínio", "D").grupo(Grupo::novo("d", "Domínio", &["app.fazer"])),
            (0..self.grupos_extras).fold(
                Aba::fixa(AbaFixa::Inicio).grupo(Grupo::novo("app", "App", &["app.fazer"])),
                |aba, n| aba.grupo(Grupo::novo(format!("extra{n}"), "Extra", &["app.fazer"])),
            ),
            Aba::nova("grafico", "Gráfico", "G")
                .contextual(self.selecionado)
                .grupo(Grupo::novo("g", "Gráfico", &["app.grafico"])),
        ]
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        Vec::new()
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("inicio")
    }
    fn trilha(&self, _rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto("Início")]
    }
    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, _rota: &Rota, _local: Local) {
        if self.com_campo {
            ui.add(egui::TextEdit::singleline(&mut self.campo).id(egui::Id::new("campo")));
        }
    }
    fn estado_edicao(&self) -> EstadoEdicao {
        self.edicao.clone()
    }
    fn pode_inserir_simbolo(&self) -> bool {
        self.pode_simbolo.unwrap_or(true)
    }
    fn ao_executar(&mut self, _ctx: &egui::Context, id: &str) {
        self.executadas.push(id.to_owned());
    }
    fn ao_inserir_simbolo(&mut self, _ctx: &egui::Context) {
        self.simbolos += 1;
    }
}

fn casca() -> Casca<AppEdicao> {
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.tema_inicial = "salvia".into();
    Casca::nova(AppEdicao::default(), config).expect("tokens do exemplo")
}

fn quadro(c: &mut Casca<AppEdicao>, ctx: &egui::Context, eventos: Vec<Event>, mods: Modifiers) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: std::iter::once(Event::ModifiersChanged(mods))
            .chain(eventos)
            .collect(),
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn vazio(c: &mut Casca<AppEdicao>, ctx: &egui::Context) {
    quadro(c, ctx, Vec::new(), Modifiers::NONE);
}

fn tecla(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

fn toque_alt(c: &mut Casca<AppEdicao>, ctx: &egui::Context) {
    quadro(c, ctx, Vec::new(), Modifiers::ALT);
    vazio(c, ctx);
    vazio(c, ctx);
}

fn executar(c: &mut Casca<AppEdicao>, ctx: &egui::Context, id: &str) {
    pedir(ctx, Pedido::Executar(id.to_owned()));
    vazio(c, ctx);
    vazio(c, ctx);
}

#[test]
fn abas_fixas_na_ordem_nos_tres_modos() {
    for modo in [
        ModoRibbon::Classico,
        ModoRibbon::Simples,
        ModoRibbon::Recolhido,
    ] {
        let mut c = casca();
        let ctx = egui::Context::default();
        c.estado.ribbon.definir_modo(modo);
        vazio(&mut c, &ctx);
        vazio(&mut c, &ctx);
        assert_eq!(
            c.estado.abas_visiveis(),
            [
                ids::ABA_INICIO,
                ids::ABA_INSERIR,
                ids::ABA_EXIBIR,
                "dominio"
            ],
            "{modo:?}"
        );
        // Os KeyTips saem na ordem da faixa: Arquivo, Início, Inserir, Exibir, depois a do app.
        toque_alt(&mut c, &ctx);
        assert_eq!(
            c.estado.keytips_desenhados()[..5],
            ["A", "I", "N", "X", "D"],
            "{modo:?}"
        );
        assert!(c.estado.erros.is_empty(), "{:?}", c.estado.erros);
    }
    assert_eq!(ids::ABA_ARQUIVO, "casca.aba.arquivo");
    assert_eq!(ids::ABA_INICIO, "casca.aba.inicio");
    assert_eq!(ids::ABA_INSERIR, "casca.aba.inserir");
    assert_eq!(ids::ABA_EXIBIR, "casca.aba.exibir");
}

#[test]
fn aba_do_app_com_id_fixo_funde_os_grupos_com_os_da_casca() {
    let mut c = casca();
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    // Alt, I: os KeyTips do Início trazem as Ações do app e as de edição da casca.
    toque_alt(&mut c, &ctx);
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::I, Modifiers::NONE)],
        Modifiers::NONE,
    );
    vazio(&mut c, &ctx);
    let letras = c.estado.keytips_desenhados();
    for esperado in ["F", "V", "X", "C"] {
        assert!(letras.contains(&esperado), "{esperado} em {letras:?}");
    }
}

#[test]
fn contextual_aparece_sem_trocar_a_aba_e_volta_a_ultima_fixa() {
    let mut c = casca();
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    pedir(&ctx, Pedido::AbrirAba(ids::ABA_EXIBIR.into()));
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    // O foco do editor (aqui, o botão da guia Início) não se mexe em todo o ciclo.
    let foco = bancada_casca::ribbon::id_da_guia(ids::ABA_INICIO);
    ctx.memory_mut(|m| m.request_focus(foco));
    vazio(&mut c, &ctx);
    assert_eq!(ctx.memory(|m| m.focused()), Some(foco));

    // Aparece: a aba atual continua sendo Exibir.
    c.app.selecionado = true;
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    assert!(c.estado.abas_visiveis().contains(&"grafico".to_owned()));
    assert_eq!(c.estado.ribbon.aba_ativa.as_deref(), Some(ids::ABA_EXIBIR));

    // Ativação explícita.
    pedir(&ctx, Pedido::AbrirAba("grafico".into()));
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    assert_eq!(c.estado.ribbon.aba_ativa.as_deref(), Some("grafico"));

    // O contexto some com a contextual ativa: volta à última fixa (Exibir), foco intacto.
    c.app.selecionado = false;
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    assert!(!c.estado.abas_visiveis().contains(&"grafico".to_owned()));
    assert_eq!(c.estado.ribbon.aba_ativa.as_deref(), Some(ids::ABA_EXIBIR));
    assert_eq!(ctx.memory(|m| m.focused()), Some(foco));

    // Se o contexto volta, a contextual não reassume sozinha.
    c.app.selecionado = true;
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    assert_eq!(c.estado.ribbon.aba_ativa.as_deref(), Some(ids::ABA_EXIBIR));
}

#[test]
fn comandos_de_edicao_seguem_o_estado_do_app() {
    let mut c = casca();
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    // Padrão: tudo desabilitado, nada chega ao app.
    for id in [
        "editar.recortar",
        "editar.copiar",
        "editar.colar",
        "editar.colar-especial",
        "editar.desfazer",
        "editar.refazer",
    ] {
        executar(&mut c, &ctx, id);
    }
    assert!(c.app.executadas.is_empty(), "{:?}", c.app.executadas);

    c.app.edicao = EstadoEdicao {
        pode_copiar: true,
        pode_colar: true,
        ..EstadoEdicao::default()
    }
    .formato("latex", "Colar como LaTeX");
    vazio(&mut c, &ctx);
    for id in [
        "editar.recortar",
        "editar.copiar",
        "editar.colar",
        "editar.colar-especial.latex",
        "editar.desfazer",
    ] {
        executar(&mut c, &ctx, id);
    }
    assert_eq!(
        c.app.executadas,
        [
            "editar.copiar",
            "editar.colar",
            "editar.colar-especial.latex"
        ]
    );
    assert!(c.estado.erros.is_empty(), "{:?}", c.estado.erros);
}

#[test]
fn desfazer_e_refazer_entram_na_barra_de_acesso_rapido_quando_disponiveis() {
    let mut c = casca();
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    toque_alt(&mut c, &ctx);
    assert!(!c.estado.keytips_desenhados().contains(&"1"));
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::Escape, Modifiers::NONE)],
        Modifiers::NONE,
    );
    c.app.edicao.pode_desfazer = true;
    vazio(&mut c, &ctx);
    toque_alt(&mut c, &ctx);
    let letras = c.estado.keytips_desenhados();
    assert!(
        letras.contains(&"1") && !letras.contains(&"2"),
        "{letras:?}"
    );
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::Escape, Modifiers::NONE)],
        Modifiers::NONE,
    );
    c.app.edicao.pode_refazer = true;
    vazio(&mut c, &ctx);
    toque_alt(&mut c, &ctx);
    let letras = c.estado.keytips_desenhados();
    assert!(letras.contains(&"1") && letras.contains(&"2"), "{letras:?}");
    // O número 1 é o Desfazer.
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::Num1, Modifiers::NONE)],
        Modifiers::NONE,
    );
    assert_eq!(c.app.executadas, ["editar.desfazer"]);
}

#[test]
fn atalhos_de_edicao_sem_campo_chegam_ao_app() {
    let mut c = casca();
    let ctx = egui::Context::default();
    c.app.edicao = EstadoEdicao::completo().formato("texto", "Colar como texto");
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    // O egui-winit entrega Ctrl+X/C/V como eventos, não como teclas.
    quadro(&mut c, &ctx, vec![Event::Cut], Modifiers::COMMAND);
    quadro(&mut c, &ctx, vec![Event::Copy], Modifiers::COMMAND);
    quadro(
        &mut c,
        &ctx,
        vec![Event::Paste("x".into())],
        Modifiers::COMMAND,
    );
    // Ctrl+Z, Ctrl+Y e Ctrl+Shift+Z chegam como teclas.
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::Z, Modifiers::COMMAND)],
        Modifiers::COMMAND,
    );
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::Y, Modifiers::COMMAND)],
        Modifiers::COMMAND,
    );
    let cs = Modifiers::COMMAND | Modifiers::SHIFT;
    quadro(&mut c, &ctx, vec![tecla(Key::Z, cs)], cs);
    // Ctrl+Alt+V: o Paste vira o atalho do Colar especial.
    let ca = Modifiers::COMMAND | Modifiers::ALT;
    quadro(&mut c, &ctx, vec![Event::Paste("x".into())], ca);
    assert_eq!(
        c.app.executadas,
        [
            "editar.recortar",
            "editar.copiar",
            "editar.colar",
            "editar.desfazer",
            "editar.refazer",
            "editar.refazer",
            "editar.colar-especial"
        ]
    );
}

#[test]
fn com_um_campo_de_texto_em_foco_os_atalhos_de_edicao_sao_do_campo() {
    let mut c = casca();
    let ctx = egui::Context::default();
    c.app.com_campo = true;
    c.app.edicao = EstadoEdicao::completo().formato("texto", "Colar como texto");
    vazio(&mut c, &ctx);
    ctx.memory_mut(|m| m.request_focus(egui::Id::new("campo")));
    vazio(&mut c, &ctx);
    vazio(&mut c, &ctx);
    assert!(ctx.text_edit_focused(), "o campo deveria ter o foco");

    // A colagem nativa chega ao campo e a Ação não dispara.
    quadro(
        &mut c,
        &ctx,
        vec![Event::Paste("abc".into())],
        Modifiers::COMMAND,
    );
    assert_eq!(c.app.campo, "abc");
    quadro(&mut c, &ctx, vec![Event::Copy], Modifiers::COMMAND);
    quadro(
        &mut c,
        &ctx,
        vec![tecla(Key::Z, Modifiers::COMMAND)],
        Modifiers::COMMAND,
    );
    assert!(c.app.executadas.is_empty(), "{:?}", c.app.executadas);
    // O Colar especial (Ctrl+Alt+V) o campo não tem: dispara mesmo digitando, e o campo não cola.
    let ca = Modifiers::COMMAND | Modifiers::ALT;
    quadro(&mut c, &ctx, vec![Event::Paste("def".into())], ca);
    assert_eq!(c.app.executadas, ["editar.colar-especial"]);
    // (O Ctrl+Z de antes desfez a colagem no próprio campo: o campo é dono dele.)
    assert!(!c.app.campo.contains("def"), "{:?}", c.app.campo);
    c.app.executadas.clear();

    // A mesma Ação pela Ribbon (clique, Paleta, pedido) segue funcionando.
    executar(&mut c, &ctx, "editar.copiar");
    assert_eq!(c.app.executadas, ["editar.copiar"]);
}

#[test]
fn inserir_simbolo_chega_ao_gancho_e_respeita_a_disponibilidade() {
    let mut c = casca();
    let ctx = egui::Context::default();
    vazio(&mut c, &ctx);
    executar(&mut c, &ctx, "inserir.simbolo");
    assert_eq!(c.app.simbolos, 1);
    c.app.pode_simbolo = Some(false);
    vazio(&mut c, &ctx);
    executar(&mut c, &ctx, "inserir.simbolo");
    assert_eq!(c.app.simbolos, 1, "desabilitada não executa");
    assert!(c.app.executadas.is_empty());
}

fn quadro_largo(c: &mut Casca<AppEdicao>, ctx: &egui::Context, largura: f32) {
    let entrada = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(largura, 800.0))),
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

#[test]
fn pedido_abre_o_grupo_recolhido_e_sobrevive_ao_primeiro_quadro() {
    let mut c = casca();
    c.app.grupos_extras = 8;
    let ctx = egui::Context::default();
    // Muitos grupos na aba Início: o primeiro (Edição) recolhe.
    quadro_largo(&mut c, &ctx, 600.0);
    quadro_largo(&mut c, &ctx, 600.0);
    assert!(c.estado.ribbon.grupo_aberto.is_none());
    bancada_casca::abrir_grupo_recolhido(&ctx, "casca.aba.inicio", "edicao");
    for _ in 0..3 {
        quadro_largo(&mut c, &ctx, 600.0);
    }
    assert_eq!(
        c.estado.ribbon.grupo_aberto.as_deref(),
        Some("casca.aba.inicio/edicao")
    );
    assert!(c.estado.ribbon.grupo_pedido.is_none());
}

#[test]
fn pedido_de_grupo_que_nao_recolhe_expira_sem_abrir() {
    let mut c = casca();
    let ctx = egui::Context::default();
    bancada_casca::abrir_grupo_recolhido(&ctx, "casca.aba.inicio", "edicao");
    for _ in 0..10 {
        quadro_largo(&mut c, &ctx, 2400.0);
    }
    assert!(c.estado.ribbon.grupo_aberto.is_none());
    assert!(c.estado.ribbon.grupo_pedido.is_none());
}

#[test]
fn idioma_en_us_traduz_as_acoes_comuns_sem_perder_os_textos_do_app() {
    use bancada_casca::{Idioma, Textos};
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS).idioma(Idioma::EnUs);
    config.textos.acrescentar("app-x = Texto do app").unwrap();
    let c = Casca::nova(AppEdicao::default(), config).expect("tokens do exemplo");
    let t = c.textos();
    assert_eq!(t.idioma(), Idioma::EnUs);
    assert_eq!(t.t("app-x"), "Texto do app");
    assert_eq!(t.t("casca-inserir-simbolo"), "Insert symbol or emoji");
    // Sem tradução: cai no pt-BR.
    assert_eq!(t.t("casca-voltar"), "Voltar");
    let acao = bancada_casca::comandos_comuns::acao_inserir_simbolo(t, true);
    assert_eq!(acao.rotulo, "Insert symbol or emoji");
    // Todo id das Ações comuns tem tradução.
    let pt = Textos::pt_br();
    let en = Textos::en_us();
    for id in [
        "casca-editar-recortar",
        "casca-editar-copiar",
        "casca-editar-colar",
        "casca-editar-colar-especial",
        "casca-editar-desfazer",
        "casca-editar-refazer",
        "casca-inserir-simbolo",
        "casca-arquivo-novo",
        "casca-arquivo-abrir",
        "casca-arquivo-recentes",
        "casca-arquivo-salvar",
        "casca-arquivo-salvar-como",
        "casca-arquivo-importar",
        "casca-arquivo-exportar",
        "casca-arquivo-imprimir",
    ] {
        assert_ne!(pt.t(id), en.t(id), "{id} sem tradução en-US");
        if id.contains("editar") || id.contains("simbolo") {
            for sufixo in ["-dica", "-motivo"] {
                let k = format!("{id}{sufixo}");
                assert_ne!(pt.t(&k), en.t(&k), "{k} sem tradução en-US");
            }
        }
    }
}

#[test]
fn pedido_define_idioma_em_execucao_e_preserva_os_textos_do_app() {
    use bancada_casca::{Idioma, Pedido};
    let mut config = ConfigCasca::nova("Teste", TOKENS, TEMAS);
    config.textos.acrescentar("app-x = Texto do app").unwrap();
    let mut c = Casca::nova(AppEdicao::default(), config).expect("tokens do exemplo");
    let ctx = egui::Context::default();
    quadro_largo(&mut c, &ctx, 1200.0);
    assert_eq!(c.textos().idioma(), Idioma::PtBr);
    assert_ne!(
        c.textos().t("casca-inserir-simbolo"),
        "Insert symbol or emoji"
    );

    // Pelo Pedido, atendido no fim do quadro.
    bancada_casca::definir_idioma(&ctx, Idioma::EnUs);
    quadro_largo(&mut c, &ctx, 1200.0);
    assert_eq!(c.textos().idioma(), Idioma::EnUs);
    assert_eq!(
        c.textos().t("casca-inserir-simbolo"),
        "Insert symbol or emoji"
    );
    assert_eq!(c.textos().t("app-x"), "Texto do app");
    let acao = bancada_casca::comandos_comuns::acao_inserir_simbolo(c.textos(), true);
    assert_eq!(acao.rotulo, "Insert symbol or emoji");

    // Direto, e de volta; pedir o idioma em uso não muda nada.
    c.definir_idioma(Idioma::PtBr);
    assert_eq!(c.textos().idioma(), Idioma::PtBr);
    assert_eq!(c.textos().t("app-x"), "Texto do app");
    c.definir_idioma(Idioma::PtBr);
    bancada_casca::pedir(&ctx, Pedido::DefinirIdioma(Idioma::EnUs));
    quadro_largo(&mut c, &ctx, 1200.0);
    assert_eq!(c.textos().idioma(), Idioma::EnUs);
}
