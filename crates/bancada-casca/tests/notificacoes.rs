//! Notificações empilháveis sem janela: quadros com `RawInput` (o tempo avança pelo
//! `RawInput.time`), cliques sintéticos e um KWin falso, para nada tocar o sistema.

mod comum;

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::notificacoes::{Alvo, Bloco, MAX_PILHAS};
use bancada_casca::{
    Ancora, Casca, Kwin, Notificacao, Pedido, Preferencias, Resposta, TipoResposta, Tom, ids,
    notificar, pedir,
};
use comum::app_exemplo::AppExemplo;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn casca() -> Casca<AppExemplo> {
    Casca::nova(AppExemplo::novo(), AppExemplo::config()).expect("tokens do exemplo")
}

fn quadro(c: &mut Casca<AppExemplo>, ctx: &egui::Context, t: f64, eventos: Vec<Event>) {
    let entrada = RawInput {
        time: Some(t),
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    };
    ctx.run_ui(entrada, |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

fn botao(pos: egui::Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    }
}

/// Um clique inteiro: mover, apertar e soltar, em três quadros no mesmo instante.
fn clicar(c: &mut Casca<AppExemplo>, ctx: &egui::Context, t: f64, pos: egui::Pos2) {
    quadro(c, ctx, t, vec![Event::PointerMoved(pos)]);
    quadro(c, ctx, t, vec![botao(pos, true)]);
    quadro(c, ctx, t, vec![botao(pos, false)]);
}

fn centro(c: &Casca<AppExemplo>, alvo: &Alvo) -> egui::Pos2 {
    c.estado
        .notificacoes
        .retangulo_do_alvo(alvo)
        .unwrap_or_else(|| panic!("alvo não desenhado: {alvo:?}"))
        .center()
}

/// Um ponto da Pilha sem botão nem ✕ (o canto de baixo da folha da frente).
fn ponto_da_pilha(c: &Casca<AppExemplo>, assunto: &str) -> egui::Pos2 {
    let r = c
        .estado
        .notificacoes
        .retangulo_do_alvo(&Alvo::Pilha(assunto.into()))
        .expect("Pilha desenhada");
    pos2(r.left() + 30.0, r.bottom() - 3.0)
}

fn clicar_alvo(c: &mut Casca<AppExemplo>, ctx: &egui::Context, t: f64, alvo: &Alvo) {
    let p = centro(c, alvo);
    clicar(c, ctx, t, p);
}

fn clicar_pilha(c: &mut Casca<AppExemplo>, ctx: &egui::Context, t: f64, assunto: &str) {
    let p = ponto_da_pilha(c, assunto);
    clicar(c, ctx, t, p);
}

fn nova(c: &mut Casca<AppExemplo>, ctx: &egui::Context, t: f64, n: Notificacao) -> u64 {
    let id = notificar(ctx, n);
    quadro(c, ctx, t, vec![]);
    id
}

#[derive(Debug, Clone, Default)]
struct KwinFalso {
    instalou: Arc<AtomicBool>,
    falha: bool,
}

impl Kwin for KwinFalso {
    fn aplicavel(&self) -> bool {
        true
    }
    fn regra_existe(&self, _: &str) -> bool {
        self.instalou.load(Ordering::SeqCst)
    }
    fn instalar(&self, _: &str, _: (f32, f32)) -> Result<(), String> {
        if self.falha {
            return Err("sem dbus".into());
        }
        self.instalou.store(true, Ordering::SeqCst);
        Ok(())
    }
}

#[test]
fn emitir_mostra_a_notificacao_e_devolve_id() {
    let ctx = egui::Context::default();
    let mut c = casca();
    quadro(&mut c, &ctx, 0.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
    let id = nova(
        &mut c,
        &ctx,
        0.1,
        Notificacao::nova("Agente", Tom::Aviso, "Olá"),
    );
    let id2 = nova(
        &mut c,
        &ctx,
        0.2,
        Notificacao::nova("Outro", Tom::Aviso, "Oi"),
    );
    assert!(id2 > id);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 2);
    assert!(
        c.estado
            .notificacoes
            .retangulo_do_alvo(&Alvo::Dispensar(id))
            .is_some()
    );
    // Cantos inferiores direitos da janela, a mais recente embaixo.
    let r1 = c
        .estado
        .notificacoes
        .retangulo_do_alvo(&Alvo::Pilha("Agente".into()))
        .unwrap();
    let r2 = c
        .estado
        .notificacoes
        .retangulo_do_alvo(&Alvo::Pilha("Outro".into()))
        .unwrap();
    assert!(r1.bottom() < r2.top() && r2.bottom() < 800.0 && r2.right() < 1280.0);
    assert!(r2.right() > 1200.0);
}

#[test]
fn mesmo_assunto_empilha_e_assuntos_diferentes_viram_pilhas() {
    let ctx = egui::Context::default();
    let mut c = casca();
    for i in 0..3 {
        nova(
            &mut c,
            &ctx,
            0.0,
            Notificacao::nova("Agente", Tom::Aviso, format!("t{i}")),
        );
    }
    nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("Varredura", Tom::Aviso, "x"),
    );
    let pilhas = c.estado.notificacoes.pilhas();
    assert_eq!(pilhas.len(), 2);
    assert_eq!(pilhas[0].folhas.len(), 3);
}

#[test]
fn repeticao_soma_contador_sem_criar_folha() {
    let ctx = egui::Context::default();
    let mut c = casca();
    nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Aviso, "igual"),
    );
    nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Aviso, "outra"),
    );
    let ultimo = nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Aviso, "igual"),
    );
    let p = &c.estado.notificacoes.pilhas()[0];
    assert_eq!(p.folhas.len(), 2);
    let frente = p.folhas.last().unwrap();
    assert_eq!(
        (
            frente.notificacao.texto.as_str(),
            frente.contagem,
            frente.id
        ),
        ("igual", 2, ultimo)
    );
}

#[test]
fn info_e_sucesso_expiram_e_o_app_recebe_expirou() {
    let ctx = egui::Context::default();
    let mut c = casca();
    quadro(&mut c, &ctx, 0.0, vec![]);
    let info = nova(&mut c, &ctx, 0.0, Notificacao::nova("A", Tom::Info, "i"));
    let aviso = nova(&mut c, &ctx, 0.0, Notificacao::nova("B", Tom::Aviso, "a"));
    let botoes = nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("C", Tom::Sucesso, "s").botao("ok", "Ok"),
    );
    quadro(&mut c, &ctx, 5.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 3, "antes dos 6 s");
    assert!(c.app.respostas.is_empty());
    quadro(&mut c, &ctx, 7.0, vec![]);
    assert_eq!(
        c.estado.notificacoes.total_de_folhas(),
        1,
        "só o Aviso fica"
    );
    let mut ids: Vec<u64> = c.app.respostas.iter().map(|r| r.notificacao).collect();
    ids.sort();
    assert_eq!(ids, [info, botoes]);
    assert!(
        c.app
            .respostas
            .iter()
            .all(|r| r.tipo == TipoResposta::Expirou)
    );
    quadro(&mut c, &ctx, 5000.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 1);
    assert!(c.estado.notificacoes.pilhas()[0].folhas[0].id == aviso);
}

#[test]
fn o_tempo_de_expiracao_e_configuravel_por_acao() {
    let ctx = egui::Context::default();
    let mut c = casca();
    quadro(&mut c, &ctx, 0.0, vec![]);
    pedir(&ctx, Pedido::Executar(ids::expiracao(20)));
    quadro(&mut c, &ctx, 0.0, vec![]);
    assert_eq!(c.preferencias().expiracao_notificacoes_s, 20.0);
    nova(&mut c, &ctx, 0.0, Notificacao::nova("A", Tom::Info, "i"));
    quadro(&mut c, &ctx, 15.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 1);
    quadro(&mut c, &ctx, 21.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
}

#[test]
fn mouse_em_cima_da_pilha_pausa_a_expiracao() {
    let ctx = egui::Context::default();
    let mut c = casca();
    quadro(&mut c, &ctx, 0.0, vec![]);
    nova(&mut c, &ctx, 0.0, Notificacao::nova("A", Tom::Info, "i"));
    let p = ponto_da_pilha(&c, "A");
    quadro(&mut c, &ctx, 1.0, vec![Event::PointerMoved(p)]);
    quadro(&mut c, &ctx, 2.0, vec![]);
    quadro(&mut c, &ctx, 30.0, vec![]);
    assert_eq!(
        c.estado.notificacoes.total_de_folhas(),
        1,
        "pausada com o mouse em cima"
    );
    // Mouse sai: a Expiração segue de onde parou.
    quadro(
        &mut c,
        &ctx,
        31.0,
        vec![Event::PointerMoved(pos2(10.0, 10.0))],
    );
    quadro(&mut c, &ctx, 33.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 1);
    quadro(&mut c, &ctx, 40.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
}

#[test]
fn dispensar_por_clique_devolve_a_resposta_ao_app() {
    let ctx = egui::Context::default();
    let mut c = casca();
    let id = nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Perigo, "falhou"),
    );
    let x = centro(&c, &Alvo::Dispensar(id));
    clicar(&mut c, &ctx, 1.0, x);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
    assert_eq!(
        c.app.respostas,
        vec![Resposta {
            notificacao: id,
            tipo: TipoResposta::Dispensada
        }]
    );
}

#[test]
fn botao_da_notificacao_responde_e_dispara_a_acao() {
    let ctx = egui::Context::default();
    let mut c = casca();
    let id = nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Aviso, "Tentar?")
            .botao("de-novo", "Tentar de novo")
            .acao("geral.atualizar"),
    );
    let b = centro(&c, &Alvo::Botao(id, 0));
    clicar(&mut c, &ctx, 1.0, b);
    assert_eq!(
        c.app.respostas,
        vec![Resposta {
            notificacao: id,
            tipo: TipoResposta::Botao("de-novo".into())
        }]
    );
    assert!(c.app.executadas.contains(&"geral.atualizar".to_owned()));
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
}

#[test]
fn link_de_rota_abre_a_pagina() {
    let ctx = egui::Context::default();
    let mut c = casca();
    let id = nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Aviso, "Veja").link_rota("Abrir", "projeto:jardim"),
    );
    let antes = c.app.rotas_abertas.len();
    clicar_alvo(&mut c, &ctx, 1.0, &Alvo::Botao(id, 0));
    assert!(c.app.rotas_abertas.len() > antes);
    assert_eq!(
        c.app.rotas_abertas.last().unwrap().0.como_texto(),
        "projeto:jardim"
    );
    assert_eq!(
        c.app.respostas[0].tipo,
        TipoResposta::Botao("projeto:jardim".into())
    );
}

#[test]
fn clicar_na_pilha_abre_o_leque_e_esc_ou_clique_fora_fecham() {
    let ctx = egui::Context::default();
    let mut c = casca();
    for i in 0..3 {
        nova(
            &mut c,
            &ctx,
            0.0,
            Notificacao::nova("A", Tom::Aviso, format!("texto {i}")),
        );
    }
    clicar_pilha(&mut c, &ctx, 1.0, "A");
    assert_eq!(c.estado.notificacoes.leque_aberto(), Some("A"));
    quadro(&mut c, &ctx, 1.0, vec![]);
    let alvos = c.estado.notificacoes.alvos();
    assert_eq!(
        alvos
            .iter()
            .filter(|(a, _)| matches!(a, Alvo::Dispensar(_)))
            .count(),
        3,
        "todas as folhas legíveis, cada uma com o ✕"
    );
    assert!(
        alvos
            .iter()
            .any(|(a, _)| matches!(a, Alvo::DispensarTudo(_)))
    );
    // Esc fecha.
    let esc = Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    quadro(&mut c, &ctx, 2.0, vec![esc]);
    assert_eq!(c.estado.notificacoes.leque_aberto(), None);
    quadro(&mut c, &ctx, 2.0, vec![]);
    // Abre de novo e fecha clicando fora.
    clicar_pilha(&mut c, &ctx, 3.0, "A");
    assert_eq!(c.estado.notificacoes.leque_aberto(), Some("A"));
    clicar(&mut c, &ctx, 4.0, pos2(300.0, 300.0));
    assert_eq!(c.estado.notificacoes.leque_aberto(), None);
    assert_eq!(
        c.estado.notificacoes.total_de_folhas(),
        3,
        "fechar não dispensa"
    );
}

#[test]
fn dispensar_tudo_do_leque_responde_cada_folha() {
    let ctx = egui::Context::default();
    let mut c = casca();
    let ids_: Vec<u64> = (0..3)
        .map(|i| {
            nova(
                &mut c,
                &ctx,
                0.0,
                Notificacao::nova("A", Tom::Aviso, format!("t{i}")),
            )
        })
        .collect();
    clicar_pilha(&mut c, &ctx, 1.0, "A");
    quadro(&mut c, &ctx, 1.0, vec![]);
    clicar_alvo(&mut c, &ctx, 2.0, &Alvo::DispensarTudo("A".into()));
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
    let mut resp: Vec<u64> = c.app.respostas.iter().map(|r| r.notificacao).collect();
    resp.sort();
    assert_eq!(resp, ids_);
    assert!(
        c.app
            .respostas
            .iter()
            .all(|r| r.tipo == TipoResposta::Dispensada)
    );
}

#[test]
fn dispensar_uma_folha_dentro_do_leque() {
    let ctx = egui::Context::default();
    let mut c = casca();
    let a = nova(&mut c, &ctx, 0.0, Notificacao::nova("A", Tom::Aviso, "um"));
    nova(
        &mut c,
        &ctx,
        0.0,
        Notificacao::nova("A", Tom::Aviso, "dois"),
    );
    clicar_pilha(&mut c, &ctx, 1.0, "A");
    quadro(&mut c, &ctx, 1.0, vec![]);
    clicar_alvo(&mut c, &ctx, 2.0, &Alvo::Dispensar(a));
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 1);
    assert_eq!(c.app.respostas.len(), 1);
    assert_eq!(c.app.respostas[0].notificacao, a);
}

#[test]
fn acima_de_quatro_pilhas_as_antigas_viram_mais_n_e_clicar_expande() {
    let ctx = egui::Context::default();
    let mut c = casca();
    for i in 0..(MAX_PILHAS + 2) {
        nova(
            &mut c,
            &ctx,
            0.0,
            Notificacao::nova(format!("Assunto {i}"), Tom::Aviso, "x"),
        );
    }
    let pilhas_desenhadas = |c: &Casca<AppExemplo>| {
        c.estado
            .notificacoes
            .alvos()
            .iter()
            .filter(|(a, _)| matches!(a, Alvo::Pilha(_)))
            .count()
    };
    assert_eq!(pilhas_desenhadas(&c), MAX_PILHAS);
    assert_eq!(c.estado.notificacoes.pilhas_ocultas(), 2);
    clicar_alvo(&mut c, &ctx, 1.0, &Alvo::Mais);
    quadro(&mut c, &ctx, 1.0, vec![]);
    assert!(c.estado.notificacoes.mais_expandido());
    assert_eq!(pilhas_desenhadas(&c), MAX_PILHAS + 2);
    let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0));
    let blocos = c.estado.notificacoes.disposicao(area, &|_, _| 60.0);
    assert!(blocos.iter().any(|b| matches!(
        b,
        Bloco::Mais {
            expandido: true,
            ..
        }
    )));
}

#[test]
fn ancora_e_expiracao_sao_preferencias_e_arquivos_antigos_carregam() {
    let ctx = egui::Context::default();
    let mut c = casca();
    c.usar_kwin(Box::new(KwinFalso::default()));
    quadro(&mut c, &ctx, 0.0, vec![]);
    assert_eq!(c.preferencias().ancora_notificacoes, Ancora::Janela);
    assert_eq!(c.preferencias().expiracao_notificacoes_s, 6.0);
    pedir(&ctx, Pedido::Executar(ids::NOTIFICACOES_MONITOR.into()));
    pedir(&ctx, Pedido::Executar(ids::expiracao(10)));
    quadro(&mut c, &ctx, 0.0, vec![]);
    let p = c.preferencias();
    assert_eq!(p.ancora_notificacoes, Ancora::Monitor);
    assert_eq!(p.expiracao_notificacoes_s, 10.0);
    // Vai e volta em JSON e aplica noutra casca.
    let volta: Preferencias = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    let mut outra = casca();
    outra.aplicar_preferencias(&volta);
    assert_eq!(outra.preferencias().ancora_notificacoes, Ancora::Monitor);
    assert_eq!(outra.preferencias().expiracao_notificacoes_s, 10.0);
    // Arquivo antigo, sem os campos novos.
    let antigo = r#"{"tema":"salvia","densidade":"confortavel","escala":1.0,
        "modo_ribbon":"classico","paineis_visiveis":{}}"#;
    let p: Preferencias = serde_json::from_str(antigo).unwrap();
    assert_eq!(p.ancora_notificacoes, Ancora::Janela);
    assert_eq!(p.expiracao_notificacoes_s, 6.0);
}

#[test]
fn escolher_o_monitor_oferece_a_regra_e_so_instala_no_clique() {
    let ctx = egui::Context::default();
    let mut c = casca();
    let kwin = KwinFalso::default();
    let instalou = Arc::clone(&kwin.instalou);
    c.usar_kwin(Box::new(kwin));
    quadro(&mut c, &ctx, 0.0, vec![]);
    assert_eq!(
        c.estado.notificacoes.total_de_folhas(),
        0,
        "Janela: nada a oferecer"
    );
    pedir(&ctx, Pedido::Executar(ids::NOTIFICACOES_MONITOR.into()));
    quadro(&mut c, &ctx, 1.0, vec![]);
    quadro(&mut c, &ctx, 1.0, vec![]);
    assert!(!instalou.load(Ordering::SeqCst), "nunca instala sozinha");
    let oferta = &c.estado.notificacoes.pilhas()[0].folhas[0];
    assert_eq!(oferta.notificacao.tom, Tom::Aviso, "fica até Dispensar");
    assert_eq!(
        oferta.notificacao.botoes[0].rotulo,
        "Instalar regra do KWin"
    );
    let id = oferta.id;
    quadro(&mut c, &ctx, 100.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 1);
    clicar_alvo(&mut c, &ctx, 101.0, &Alvo::Botao(id, 0));
    assert!(instalou.load(Ordering::SeqCst), "o clique instala");
    assert!(
        c.app.respostas.is_empty(),
        "a Resposta da casca não vai ao app"
    );
    quadro(&mut c, &ctx, 101.0, vec![]);
    // O resultado vem como outra Notificação de Sucesso.
    let f = &c.estado.notificacoes.pilhas()[0].folhas[0];
    assert_eq!(f.notificacao.tom, Tom::Sucesso);
    // O mouse sai de cima (em cima, a Expiração fica pausada).
    quadro(
        &mut c,
        &ctx,
        101.0,
        vec![Event::PointerMoved(pos2(10.0, 10.0))],
    );
    // Com a regra instalada, escolher o Monitor de novo não oferece nada.
    pedir(&ctx, Pedido::Executar(ids::NOTIFICACOES_JANELA.into()));
    quadro(&mut c, &ctx, 102.0, vec![]);
    quadro(&mut c, &ctx, 120.0, vec![]);
    pedir(&ctx, Pedido::Executar(ids::NOTIFICACOES_MONITOR.into()));
    quadro(&mut c, &ctx, 121.0, vec![]);
    quadro(&mut c, &ctx, 122.0, vec![]);
    assert_eq!(c.estado.notificacoes.total_de_folhas(), 0);
}

#[test]
fn erro_ao_instalar_a_regra_vira_notificacao_de_perigo_legivel() {
    let ctx = egui::Context::default();
    let mut c = casca();
    c.usar_kwin(Box::new(KwinFalso {
        falha: true,
        ..Default::default()
    }));
    pedir(&ctx, Pedido::Executar(ids::NOTIFICACOES_MONITOR.into()));
    quadro(&mut c, &ctx, 0.0, vec![]);
    quadro(&mut c, &ctx, 0.0, vec![]);
    let id = c.estado.notificacoes.pilhas()[0].folhas[0].id;
    clicar_alvo(&mut c, &ctx, 1.0, &Alvo::Botao(id, 0));
    quadro(&mut c, &ctx, 1.0, vec![]);
    let f = &c.estado.notificacoes.pilhas()[0].folhas[0];
    assert_eq!(f.notificacao.tom, Tom::Perigo);
    assert!(
        f.notificacao.texto.contains("sem dbus"),
        "{}",
        f.notificacao.texto
    );
}

#[test]
fn a_acao_de_demonstracao_dispara_varios_tons_e_assuntos() {
    let ctx = egui::Context::default();
    let mut c = casca();
    quadro(&mut c, &ctx, 0.0, vec![]);
    pedir(&ctx, Pedido::Executar("notif.demo".into()));
    quadro(&mut c, &ctx, 0.0, vec![]);
    quadro(&mut c, &ctx, 0.0, vec![]);
    let assuntos: Vec<&str> = c
        .estado
        .notificacoes
        .pilhas()
        .iter()
        .map(|p| p.assunto.as_str())
        .collect();
    assert_eq!(assuntos.len(), 3);
    assert!(c.estado.notificacoes.total_de_folhas() >= 5);
}
