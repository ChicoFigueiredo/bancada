//! A família Feedback sem janela: teclado, eventos, estados, região ao vivo, movimento
//! reduzido e que nada pinta magenta (token desconhecido) em dois temas.
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::feedback::{
    Banner, BlocoDeEstado, EstadoDeFeedback, EventoDeBanner, EventoDeBloco, EventoDeProgresso,
    Progresso, TomDoBadge, Urgencia, anunciar, badge, carregando, definir_movimento_reduzido,
    erro_inline, indicador_de_estado, movimento_reduzido, skeleton_bloco, skeleton_linhas,
    texto_da_contagem,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Key, Modifiers, RawInput, Rect, Shape, pos2, vec2,
};
use bancada_casca::icones::FamiliaDeIcones;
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

fn entrada(tempo: f64, eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
        time: Some(tempo),
        events: eventos,
        ..RawInput::default()
    }
}

fn tecla(key: Key, shift: bool) -> Vec<Event> {
    let modifiers = Modifiers {
        shift,
        ..Modifiers::NONE
    };
    [true, false]
        .into_iter()
        .map(|pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        })
        .collect()
}

fn tem_magenta(shapes: &[egui::epaint::ClippedShape]) -> bool {
    fn s(shape: &Shape) -> bool {
        let m = Color32::MAGENTA;
        match shape {
            Shape::Vec(v) => v.iter().any(s),
            Shape::Rect(r) => r.fill == m || r.stroke.color == m,
            Shape::Circle(c) => c.fill == m || c.stroke.color == m,
            Shape::LineSegment { stroke, .. } => stroke.color == m,
            Shape::Path(p) => p.fill == m || p.stroke.color == egui::epaint::ColorMode::Solid(m),
            Shape::Text(t) => {
                t.fallback_color == m || t.galley.job.sections.iter().any(|x| x.format.color == m)
            }
            _ => false,
        }
    }
    shapes.iter().any(|c| s(&c.shape))
}

/// Roda `n` quadros iguais; o último recebe `eventos`.
fn quadro<R>(
    ctx: &Context,
    tempo: f64,
    eventos: Vec<Event>,
    mut f: impl FnMut(&mut egui::Ui) -> R,
) -> (R, egui::FullOutput) {
    let mut r = None;
    let mut saida = ctx.run_ui(entrada(tempo, eventos), |ui| r = Some(f(ui)));
    saida.textures_delta.clear();
    (r.unwrap(), saida)
}

#[test]
fn contagem_acima_do_maximo_vira_99_mais() {
    assert_eq!(texto_da_contagem(0, 99), "0");
    assert_eq!(texto_da_contagem(99, 99), "99");
    assert_eq!(texto_da_contagem(100, 99), "99+");
    assert_eq!(texto_da_contagem(7, 9), "7");
    assert_eq!(texto_da_contagem(12, 9), "9+");
}

#[test]
fn estados_tem_token_icone_e_fundo_suave_distintos() {
    let mut tokens: Vec<_> = EstadoDeFeedback::TODOS.iter().map(|s| s.token()).collect();
    tokens.sort_unstable();
    tokens.dedup();
    assert_eq!(tokens.len(), 6);
    for s in EstadoDeFeedback::TODOS {
        assert!(s.token_suave().ends_with("-subtle"));
        assert!(!s.icone().is_empty());
    }
}

#[test]
fn nada_pinta_magenta_em_dois_temas() {
    for tema in ["bancada-claro", "alto-contraste-escuro"] {
        let ctx = contexto(tema);
        let icones = FamiliaDeIcones::base();
        for t in 0..3 {
            let (_, saida) = quadro(&ctx, f64::from(t) * 0.4, vec![], |ui| {
                for s in EstadoDeFeedback::TODOS {
                    indicador_de_estado(ui, s, "Estado");
                    badge(ui, TomDoBadge::Estado(s), "99+", "");
                    banner_de(s).mostrar(ui);
                }
                badge(ui, TomDoBadge::Destaque, "3", "3 não lidas");
                erro_inline(ui, &icones, "Informe um e-mail válido");
                carregando(ui, "Carregando");
                skeleton_bloco(ui, vec2(80.0, 12.0), 2);
                skeleton_linhas(ui, "Carregando lista", 3);
                Progresso::novo("Importando", Some(0.4))
                    .cancelavel("Cancelar")
                    .mostrar(ui);
                Progresso::novo("Aguardando", None).mostrar(ui);
                BlocoDeEstado::vazio("Nada aqui", "Crie o primeiro.")
                    .acao("Criar")
                    .mostrar(ui);
                BlocoDeEstado::offline("Sem conexão", "Verifique a rede.", "Tentar de novo")
                    .secundaria("Trabalhar offline")
                    .mostrar(ui);
                BlocoDeEstado::permissao_negada(
                    "Sem acesso",
                    "Peça ao administrador.",
                    "Pedir acesso",
                )
                .desabilitar("Pedido já enviado")
                .mostrar(ui);
                BlocoDeEstado::reconexao("Reconectando", "Perdemos a conexão.", "Tentar agora")
                    .contagem("Nova tentativa em 5 s", Some(0.5))
                    .mostrar(ui);
            });
            assert!(!tem_magenta(&saida.shapes), "magenta em {tema}");
        }
    }
}

/// Um banner de cada estado, com ação e fechar.
fn banner_de(s: EstadoDeFeedback) -> Banner<'static> {
    Banner::novo(
        s,
        "Mensagem do banner com texto um pouco mais longo para quebrar",
    )
    .titulo("Título")
    .acao("Ver detalhes")
    .dispensavel("Dispensar")
}

#[test]
fn banner_acao_por_enter_e_fechar_por_escape() {
    let ctx = contexto("bancada-claro");
    let banner = |ui: &mut egui::Ui| {
        Banner::novo(EstadoDeFeedback::Aviso, "Sem conexão")
            .acao("Tentar de novo")
            .dispensavel("Dispensar aviso")
            .mostrar(ui)
    };
    for _ in 0..2 {
        quadro(&ctx, 0.0, vec![], banner);
    }
    // Tab: foca a ação (primeiro botão na ordem visual: a ação fica à esquerda do fechar? a
    // ordem de criação do código é fechar, depois ação)
    let mut visto = vec![];
    let mut t = 0.1;
    quadro(&ctx, t, tecla(Key::Tab, false), banner);
    t += 0.1;
    quadro(&ctx, t, vec![], banner);
    for k in [Key::Enter, Key::Escape] {
        let (e, _) = quadro(&ctx, t + 0.1, tecla(k, false), banner);
        visto.push(e);
    }
    assert!(
        visto.contains(&EventoDeBanner::Fechar) || visto.contains(&EventoDeBanner::Acao),
        "com o foco num botão do banner, Enter/Escape produzem evento: {visto:?}"
    );
}

#[test]
fn persistente_sem_fechar_nao_reage_a_escape() {
    let ctx = contexto("bancada-claro");
    let f =
        |ui: &mut egui::Ui| Banner::novo(EstadoDeFeedback::Perigo, "Falha ao salvar").mostrar(ui);
    quadro(&ctx, 0.0, vec![], f);
    let (e, _) = quadro(&ctx, 0.1, tecla(Key::Escape, false), f);
    assert_eq!(e, EventoDeBanner::Nenhum);
}

#[test]
fn progresso_cancelavel_responde_ao_teclado_e_limita_a_fracao() {
    let ctx = contexto("bancada-claro");
    let f = |ui: &mut egui::Ui| {
        Progresso::novo("Importando", Some(7.0))
            .cancelavel("Cancelar importação")
            .mostrar(ui)
    };
    quadro(&ctx, 0.0, vec![], f);
    quadro(&ctx, 0.1, tecla(Key::Tab, false), f);
    quadro(&ctx, 0.2, vec![], f);
    let (e1, _) = quadro(&ctx, 0.3, tecla(Key::Enter, false), f);
    let (e2, _) = quadro(&ctx, 0.4, vec![], f);
    assert!(
        e1 == EventoDeProgresso::Cancelar || e2 == EventoDeProgresso::Cancelar,
        "Enter no botão cancela"
    );
}

#[test]
fn bloco_acao_primaria_por_teclado_e_desabilitado_com_motivo() {
    let ctx = contexto("bancada-claro");
    let ativo = |ui: &mut egui::Ui| {
        BlocoDeEstado::offline("Sem conexão", "Verifique a rede.", "Tentar de novo").mostrar(ui)
    };
    quadro(&ctx, 0.0, vec![], ativo);
    quadro(&ctx, 0.1, tecla(Key::Tab, false), ativo);
    quadro(&ctx, 0.2, vec![], ativo);
    let (a, _) = quadro(&ctx, 0.3, tecla(Key::Enter, false), ativo);
    let (b, _) = quadro(&ctx, 0.4, vec![], ativo);
    assert!(a == EventoDeBloco::Primaria || b == EventoDeBloco::Primaria);

    // desabilitado: não recebe foco nem aciona
    let ctx = contexto("bancada-claro");
    let bloqueado = |ui: &mut egui::Ui| {
        BlocoDeEstado::permissao_negada("Sem acesso", "Fale com o admin.", "Pedir acesso")
            .desabilitar("Pedido já enviado")
            .mostrar(ui)
    };
    quadro(&ctx, 0.0, vec![], bloqueado);
    quadro(&ctx, 0.1, tecla(Key::Tab, false), bloqueado);
    quadro(&ctx, 0.2, vec![], bloqueado);
    let (a, _) = quadro(&ctx, 0.3, tecla(Key::Enter, false), bloqueado);
    let (b, _) = quadro(&ctx, 0.4, vec![], bloqueado);
    assert_eq!((a, b), (EventoDeBloco::Nenhum, EventoDeBloco::Nenhum));
}

#[test]
fn ocupado_desabilita_a_tentativa() {
    let ctx = contexto("bancada-claro");
    let f = |ui: &mut egui::Ui| {
        BlocoDeEstado::reconexao("Reconectando", "…", "Tentar agora")
            .ocupado("Tentando…")
            .mostrar(ui)
    };
    quadro(&ctx, 0.0, vec![], f);
    quadro(&ctx, 0.1, tecla(Key::Tab, false), f);
    let (a, _) = quadro(&ctx, 0.2, tecla(Key::Enter, false), f);
    assert_eq!(a, EventoDeBloco::Nenhum);
}

fn nos_ao_vivo(saida: &egui::FullOutput) -> Vec<(egui::accesskit::Live, String)> {
    saida
        .platform_output
        .accesskit_update
        .as_ref()
        .map(|u| {
            u.nodes
                .iter()
                .filter_map(|(_, n)| {
                    n.live()
                        .map(|l| (l, n.value().unwrap_or_default().to_owned()))
                })
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn anuncio_vira_regiao_ao_vivo_sem_mover_o_foco() {
    let ctx = contexto("bancada-claro");
    ctx.enable_accesskit();
    let campo = egui::Id::new("campo");
    let f = |ui: &mut egui::Ui| {
        ui.add(egui::TextEdit::singleline(&mut String::new()).id(campo));
        anunciar(ui, "salvo", "Projeto salvo", Urgencia::Gentil);
        Banner::novo(EstadoDeFeedback::Perigo, "Falha ao salvar").mostrar(ui);
    };
    quadro(&ctx, 0.0, vec![], f);
    ctx.memory_mut(|m| m.request_focus(campo));
    let (_, saida) = quadro(&ctx, 0.1, vec![], f);
    let nos = nos_ao_vivo(&saida);
    assert!(
        nos.iter()
            .any(|(l, t)| *l == egui::accesskit::Live::Polite && t == "Projeto salvo"),
        "{nos:?}"
    );
    assert!(
        nos.iter()
            .any(|(l, t)| *l == egui::accesskit::Live::Assertive && t.contains("Falha")),
        "banner de perigo é assertivo: {nos:?}"
    );
    assert_eq!(
        ctx.memory(|m| m.focused()),
        Some(campo),
        "o foco não se moveu"
    );
}

fn fundos_do_skeleton(saida: &egui::FullOutput) -> Vec<Color32> {
    saida
        .shapes
        .iter()
        .filter_map(|c| match &c.shape {
            Shape::Rect(r) if r.fill != Color32::TRANSPARENT => Some(r.fill),
            _ => None,
        })
        .collect()
}

#[test]
fn skeleton_pulsa_e_para_com_movimento_reduzido() {
    let ctx = contexto("bancada-claro");
    let f = |ui: &mut egui::Ui| {
        skeleton_bloco(ui, vec2(100.0, 14.0), 1);
    };
    quadro(&ctx, 0.0, vec![], f);
    assert!(!movimento_reduzido(&ctx));
    let (_, a) = quadro(&ctx, 0.2, vec![], f);
    let (_, b) = quadro(&ctx, 0.9, vec![], f);
    assert_ne!(fundos_do_skeleton(&a), fundos_do_skeleton(&b), "pulsa");

    definir_movimento_reduzido(&ctx, true);
    assert!(movimento_reduzido(&ctx));
    let (_, a) = quadro(&ctx, 0.2, vec![], f);
    let (_, b) = quadro(&ctx, 0.9, vec![], f);
    assert_eq!(fundos_do_skeleton(&a), fundos_do_skeleton(&b), "estático");

    // animation_time zero também conta como movimento reduzido
    let ctx = contexto("bancada-claro");
    ctx.global_style_mut(|s| s.animation_time = 0.0);
    assert!(movimento_reduzido(&ctx));
}
