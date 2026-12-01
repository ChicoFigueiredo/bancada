//! O menu lateral nos três estilos, sem janela: quadros com `RawInput`, cliques sintéticos nos
//! retângulos que a casca anotou ao desenhar (`Estado::linhas_do_menu`).

mod comum;

use bancada_casca::egui::{self, Event, Modifiers, PointerButton, RawInput, Rect, pos2, vec2};
use bancada_casca::navegacao::{self, Linha};
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, ConfigCasca, Elo, EstiloMenu, GrupoNavegacao, ItemNavegacao, Local,
    Pedido, Preferencias, Rota, ids, pedir,
};
use comum::app_exemplo::{AppExemplo, TEMAS, TOKENS};

fn entrada(eventos: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
        events: eventos,
        ..Default::default()
    }
}

fn quadro<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context, eventos: Vec<Event>) {
    ctx.run_ui(entrada(eventos), |ui| c.desenhar(ui))
        .drop_without_applying_deltas();
}

/// Quadros suficientes para um pedido enfileirado ser atendido e o resultado ser desenhado.
fn assentar<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context) {
    for _ in 0..3 {
        quadro(c, ctx, Vec::new());
    }
}

fn casca_com(config: ConfigCasca) -> Casca<AppExemplo> {
    Casca::nova(AppExemplo::novo(), config).expect("tokens do exemplo")
}

fn casca() -> Casca<AppExemplo> {
    casca_com(AppExemplo::config())
}

fn com_estilo(estilo: EstiloMenu) -> (Casca<AppExemplo>, egui::Context) {
    let mut c = casca();
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    pedir(
        &ctx,
        Pedido::Executar(
            match estilo {
                EstiloMenu::Plano => ids::MENU_PLANO,
                EstiloMenu::Acordeao => ids::MENU_ACORDEAO,
                EstiloMenu::Submenus => ids::MENU_SUBMENUS,
            }
            .into(),
        ),
    );
    assentar(&mut c, &ctx);
    (c, ctx)
}

/// Os rótulos das linhas do menu desenhadas no último quadro.
fn rotulos<A: AppCasca>(c: &Casca<A>) -> Vec<String> {
    c.estado
        .linhas_do_menu()
        .iter()
        .map(|l| l.rotulo.clone())
        .collect()
}

fn centro_de<A: AppCasca>(c: &Casca<A>, rotulo: &str) -> egui::Pos2 {
    c.estado
        .linhas_do_menu()
        .iter()
        .find(|l| l.rotulo == rotulo)
        .unwrap_or_else(|| panic!("sem a linha “{rotulo}” em {:?}", rotulos(c)))
        .rect
        .center()
}

/// Clica no meio da linha com esse rótulo (um quadro para o ponteiro chegar, um para apertar,
/// outro para soltar, e o resto para assentar).
fn clicar<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context, rotulo: &str) {
    clicar_em(c, ctx, centro_de(c, rotulo));
}

fn clicar_em<A: AppCasca>(c: &mut Casca<A>, ctx: &egui::Context, pos: egui::Pos2) {
    let botao = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    quadro(c, ctx, vec![Event::PointerMoved(pos)]);
    quadro(c, ctx, vec![botao(true)]);
    quadro(c, ctx, vec![botao(false)]);
    assentar(c, ctx);
}

fn texto_das(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

/// O app de antes da hierarquia: dois grupos de um nível, um subitem, selo, contadores e um
/// item indisponível. Nada de `filhos`, `recolhivel` ou `pasta`.
struct AppLegado;

impl AppCasca for AppLegado {
    fn acoes(&self) -> Vec<Acao> {
        Vec::new()
    }
    fn abas(&self) -> Vec<Aba> {
        Vec::new()
    }
    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        vec![
            GrupoNavegacao::novo(
                "Acervo",
                vec![
                    ItemNavegacao::novo("inicio", "Início", ""),
                    ItemNavegacao::novo("tarefas", "Tarefas", "").contagem(5),
                    ItemNavegacao::novo("tarefas:concluidas", "Concluídas", "")
                        .contagem(0)
                        .subitem(),
                ],
            )
            .selo("fatia 1"),
            GrupoNavegacao::novo(
                "Mais tarde",
                vec![ItemNavegacao::novo("relatorios", "Relatórios", "").indisponivel("f2", "x")],
            ),
        ]
    }
    fn rota_inicial(&self) -> Rota {
        Rota::nova("inicio")
    }
    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        vec![Elo::texto(rota.como_texto())]
    }
    fn desenhar_pagina(&mut self, _ui: &mut egui::Ui, _rota: &Rota, _local: Local) {}
    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}
}

#[test]
fn plano_e_o_padrao_e_mostra_os_mesmos_itens_de_sempre() {
    let mut c = Casca::nova(AppLegado, ConfigCasca::nova("legado", TOKENS, TEMAS)).unwrap();
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    assert_eq!(c.estado.estilo_menu(), EstiloMenu::Plano);
    assert_eq!(
        rotulos(&c),
        texto_das(&[
            "Acervo",
            "Início",
            "Tarefas",
            "Concluídas",
            "Mais tarde",
            "Relatórios"
        ])
    );
    // Sem setas: nenhum grupo recolhe e nenhum item abre. O subitem continua recuado.
    let nav = navegacao::normalizar(&c.app.navegacao());
    let linhas = navegacao::linhas(&nav, EstiloMenu::Plano, &c.estado.menu, None);
    assert!(linhas.iter().all(|l| match l {
        Linha::Grupo { seta, .. } | Linha::Item { seta, .. } => *seta == navegacao::Seta::Nenhuma,
        Linha::Voltar { .. } => false,
    }));
    let recuo = |rotulo: &str| {
        c.estado
            .linhas_do_menu()
            .iter()
            .find(|l| l.rotulo == rotulo)
            .map(|l| l.rect.left())
    };
    assert_eq!(recuo("Início"), recuo("Tarefas"));
    // O recuo do subitem é interno ao retângulo da linha; a linha ocupa a mesma largura.
    let largura = |rotulo: &str| {
        c.estado
            .linhas_do_menu()
            .iter()
            .find(|l| l.rotulo == rotulo)
            .map(|l| l.rect.width())
    };
    assert_eq!(largura("Concluídas"), largura("Tarefas"));
    // Clicar abre a rota, como sempre.
    clicar(&mut c, &ctx, "Tarefas");
    assert_eq!(c.estado.historico.atual(), &Rota::nova("tarefas"));
    // Item indisponível não navega.
    clicar(&mut c, &ctx, "Relatórios");
    assert_eq!(c.estado.historico.atual(), &Rota::nova("tarefas"));
}

#[test]
fn plano_com_hierarquia_mostra_tudo_recuado_e_o_grupo_comum_nao_recolhe() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Plano);
    let r = rotulos(&c);
    for esperado in [
        "Documentos",
        "Arquivo",
        "Recebidos",
        "Fiscais",
        "Contratos",
        "Enviados",
        "Modelos",
        "Ajuda",
    ] {
        assert!(r.contains(&esperado.to_owned()), "{esperado} em {r:?}");
    }
    // O grupo comum não reage ao clique no cabeçalho.
    let antes = rotulos(&c);
    clicar(&mut c, &ctx, "Documentos");
    assert_eq!(rotulos(&c), antes);
    // "Ajuda" pediu para começar recolhido: sem itens, e o clique abre.
    assert!(!r.contains(&"Atalhos".to_owned()));
    clicar(&mut c, &ctx, "Ajuda");
    assert!(rotulos(&c).contains(&"Atalhos".to_owned()));
}

#[test]
fn grupo_recolhido_soma_os_contadores_e_lembra_nas_preferencias() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Plano);
    let nav = navegacao::normalizar(&c.app.navegacao());
    let linhas = navegacao::linhas(&nav, EstiloMenu::Plano, &c.estado.menu, None);
    let ajuda = linhas
        .iter()
        .find_map(|l| match l {
            Linha::Grupo { grupo, soma, .. } if grupo.rotulo == "Ajuda" => Some(*soma),
            _ => None,
        })
        .expect("grupo Ajuda");
    assert_eq!(ajuda, Some(4), "3 + 1");
    // O que o usuário abriu vai para as preferências, e volta numa casca nova.
    clicar(&mut c, &ctx, "Ajuda");
    let p = c.preferencias();
    assert_eq!(p.menu_aberto.get("Ajuda"), Some(&true));
    let json = serde_json::to_string(&p).unwrap();
    let mut outra = casca();
    outra.aplicar_preferencias(&serde_json::from_str(&json).unwrap());
    let ctx2 = egui::Context::default();
    assentar(&mut outra, &ctx2);
    assert!(rotulos(&outra).contains(&"Atalhos".to_owned()));
    assert_eq!(outra.preferencias(), p);
    // Recolher de novo.
    clicar(&mut c, &ctx, "Ajuda");
    assert!(!rotulos(&c).contains(&"Atalhos".to_owned()));
    assert_eq!(c.preferencias().menu_aberto.get("Ajuda"), Some(&false));
}

#[test]
fn grupo_recolhido_com_a_pagina_ativa_dentro_fica_destacado() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Plano);
    clicar(&mut c, &ctx, "Ajuda");
    pedir(
        &ctx,
        Pedido::Abrir {
            rota: "ajuda:atalhos".into(),
            local: Local::Centro,
        },
    );
    assentar(&mut c, &ctx);
    clicar(&mut c, &ctx, "Ajuda"); // recolhe com o ativo dentro
    let nav = navegacao::normalizar(&c.app.navegacao());
    let caminho = navegacao::caminho_ativo(&nav, c.estado.historico.atual());
    let linhas = navegacao::linhas(&nav, EstiloMenu::Plano, &c.estado.menu, caminho.as_ref());
    assert!(linhas.iter().any(|l| matches!(
        l,
        Linha::Grupo { grupo, contem_ativo: true, soma: Some(4), .. } if grupo.rotulo == "Ajuda"
    )));
}

#[test]
fn acordeao_abre_e_fecha_no_lugar() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Acordeao);
    let r = rotulos(&c);
    assert!(r.contains(&"Arquivo".to_owned()));
    assert!(!r.contains(&"Recebidos".to_owned()), "pasta fechada: {r:?}");
    // A pasta só abre e fecha; não navega.
    let rota = c.estado.historico.atual().clone();
    clicar(&mut c, &ctx, "Arquivo");
    assert!(rotulos(&c).contains(&"Recebidos".to_owned()));
    assert!(rotulos(&c).contains(&"Enviados".to_owned()));
    assert!(!rotulos(&c).contains(&"Fiscais".to_owned()));
    assert_eq!(c.estado.historico.atual(), &rota);
    // Item com rota e filhos: abre a página e se abre.
    clicar(&mut c, &ctx, "Recebidos");
    assert_eq!(c.estado.historico.atual(), &Rota::nova("docs:recebidos"));
    assert!(rotulos(&c).contains(&"Fiscais".to_owned()));
    // Fechar a pasta esconde tudo o que está dentro, e abrir de novo lembra o que estava aberto.
    clicar(&mut c, &ctx, "Arquivo");
    assert!(!rotulos(&c).contains(&"Recebidos".to_owned()));
    assert!(!rotulos(&c).contains(&"Fiscais".to_owned()));
    clicar(&mut c, &ctx, "Arquivo");
    assert!(rotulos(&c).contains(&"Fiscais".to_owned()));
    // Todo grupo recolhe no acordeão.
    clicar(&mut c, &ctx, "Documentos");
    assert!(!rotulos(&c).contains(&"Arquivo".to_owned()));
}

#[test]
fn acordeao_abre_os_pais_da_rota_e_respeita_o_grupo_que_o_usuario_recolheu() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Acordeao);
    pedir(
        &ctx,
        Pedido::Abrir {
            rota: "docs:recebidos:fiscais".into(),
            local: Local::Centro,
        },
    );
    assentar(&mut c, &ctx);
    let r = rotulos(&c);
    assert!(r.contains(&"Fiscais".to_owned()), "pais abertos: {r:?}");
    // Recolhe o grupo e navega para outra página funda: o grupo não reabre sozinho.
    clicar(&mut c, &ctx, "Documentos");
    pedir(
        &ctx,
        Pedido::Abrir {
            rota: "docs:recebidos:contratos".into(),
            local: Local::Centro,
        },
    );
    assentar(&mut c, &ctx);
    assert!(!rotulos(&c).contains(&"Contratos".to_owned()));
}

#[test]
fn submenus_entra_nos_filhos_e_volta() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Submenus);
    let raiz = rotulos(&c);
    assert!(raiz.contains(&"Arquivo".to_owned()));
    assert!(!raiz.contains(&"Recebidos".to_owned()));
    // Pasta: só entra.
    let rota = c.estado.historico.atual().clone();
    clicar(&mut c, &ctx, "Arquivo");
    assert_eq!(
        rotulos(&c),
        texto_das(&["‹ Arquivo", "Recebidos", "Enviados"])
    );
    assert_eq!(c.estado.historico.atual(), &rota);
    // Item com rota e filhos: entra e abre a página.
    clicar(&mut c, &ctx, "Recebidos");
    assert_eq!(c.estado.historico.atual(), &Rota::nova("docs:recebidos"));
    assert_eq!(
        rotulos(&c),
        texto_das(&["‹ Recebidos", "Fiscais", "Contratos"])
    );
    // Folha: abre e fica no nível.
    clicar(&mut c, &ctx, "Fiscais");
    assert_eq!(
        c.estado.historico.atual(),
        &Rota::nova("docs:recebidos:fiscais")
    );
    assert_eq!(rotulos(&c)[0], "‹ Recebidos");
    // Voltar, duas vezes, até a raiz.
    clicar(&mut c, &ctx, "‹ Recebidos");
    assert_eq!(rotulos(&c)[0], "‹ Arquivo");
    clicar(&mut c, &ctx, "‹ Arquivo");
    assert_eq!(rotulos(&c), raiz);
}

#[test]
fn submenus_vai_ao_nivel_do_item_ao_abrir_uma_rota_funda() {
    let (mut c, ctx) = com_estilo(EstiloMenu::Submenus);
    pedir(
        &ctx,
        Pedido::Abrir {
            rota: "docs:recebidos:contratos".into(),
            local: Local::Centro,
        },
    );
    assentar(&mut c, &ctx);
    assert_eq!(
        rotulos(&c),
        texto_das(&["‹ Recebidos", "Fiscais", "Contratos"])
    );
    // Uma rota de outro ramo traz o menu de volta à raiz.
    pedir(
        &ctx,
        Pedido::Abrir {
            rota: "projetos".into(),
            local: Local::Centro,
        },
    );
    assentar(&mut c, &ctx);
    assert_eq!(rotulos(&c)[0], "Acervo");
}

#[test]
fn a_paleta_acha_itens_filhos_e_nao_acha_pastas() {
    use bancada_casca::egui::Key;
    let mut c = casca();
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    let tecla = |key| Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    quadro(
        &mut c,
        &ctx,
        vec![
            Event::ModifiersChanged(Modifiers::COMMAND),
            Event::Key {
                key: Key::K,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            },
        ],
    );
    quadro(&mut c, &ctx, vec![Event::ModifiersChanged(Modifiers::NONE)]);
    assert!(c.estado.paleta.aberta);
    c.estado.paleta.busca = "fiscais".into();
    quadro(&mut c, &ctx, Vec::new());
    quadro(&mut c, &ctx, vec![tecla(Key::Enter)]);
    assentar(&mut c, &ctx);
    assert_eq!(
        c.estado.historico.atual(),
        &Rota::nova("docs:recebidos:fiscais")
    );
}

#[test]
fn acoes_da_casca_trocam_o_estilo_e_a_escolha_vai_para_as_preferencias() {
    let mut c = casca();
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    assert_eq!(c.estado.estilo_menu(), EstiloMenu::Plano);
    assert_eq!(c.preferencias().estilo_menu, None, "ainda não escolheu");
    for (id, estilo) in [
        (ids::MENU_ACORDEAO, EstiloMenu::Acordeao),
        (ids::MENU_SUBMENUS, EstiloMenu::Submenus),
        (ids::MENU_PLANO, EstiloMenu::Plano),
    ] {
        pedir(&ctx, Pedido::Executar(id.into()));
        assentar(&mut c, &ctx);
        assert_eq!(c.estado.estilo_menu(), estilo);
        assert_eq!(c.preferencias().estilo_menu, Some(estilo));
        assert!(c.app.preferencias_gravadas.last().unwrap().estilo_menu == Some(estilo));
    }
}

#[test]
fn o_app_define_o_padrao_e_preferencia_antiga_nao_o_apaga() {
    let mut config = AppExemplo::config();
    config.estilo_menu = EstiloMenu::Acordeao;
    let mut c = casca_com(config);
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    assert_eq!(c.estado.estilo_menu(), EstiloMenu::Acordeao);
    // Arquivo gravado antes do menu em níveis: sem `estilo_menu` nem `menu_aberto`.
    let antigo = r#"{"tema":"salvia","densidade":"confortavel","escala":1.0,
        "modo_ribbon":"classico","paineis_visiveis":{}}"#;
    let p: Preferencias = serde_json::from_str(antigo).unwrap();
    assert_eq!(p.estilo_menu, None);
    assert!(p.menu_aberto.is_empty());
    c.aplicar_preferencias(&p);
    assert_eq!(c.estado.estilo_menu(), EstiloMenu::Acordeao);
    // Já a escolha do usuário vale por cima do padrão do app.
    let escolhido = r#"{"tema":"salvia","densidade":"confortavel","escala":1.0,
        "modo_ribbon":"classico","paineis_visiveis":{},"estilo_menu":"submenus",
        "menu_aberto":{"Ajuda":true}}"#;
    c.aplicar_preferencias(&serde_json::from_str(escolhido).unwrap());
    assert_eq!(c.estado.estilo_menu(), EstiloMenu::Submenus);
    assert_eq!(c.estado.menu.abertos().get("Ajuda"), Some(&true));
}

#[test]
fn mais_de_quatro_niveis_viram_erro_na_barra_de_status_sem_derrubar_a_janela() {
    struct Fundo(AppExemplo);
    impl AppCasca for Fundo {
        fn acoes(&self) -> Vec<Acao> {
            self.0.acoes()
        }
        fn abas(&self) -> Vec<Aba> {
            self.0.abas()
        }
        fn navegacao(&self) -> Vec<GrupoNavegacao> {
            let n = |r: &str| ItemNavegacao::novo(r, r, "");
            vec![GrupoNavegacao::novo(
                "Fundo",
                vec![n("a").filhos(vec![
                    n("b").filhos(vec![n("c").filhos(vec![n("d").filhos(vec![n("e")])])]),
                ])],
            )]
        }
        fn rota_inicial(&self) -> Rota {
            Rota::nova("a")
        }
        fn trilha(&self, rota: &Rota) -> Vec<Elo> {
            self.0.trilha(rota)
        }
        fn desenhar_pagina(&mut self, ui: &mut egui::Ui, rota: &Rota, local: Local) {
            self.0.desenhar_pagina(ui, rota, local);
        }
        fn ao_executar(&mut self, ctx: &egui::Context, id: &str) {
            self.0.ao_executar(ctx, id);
        }
    }
    let mut config = AppExemplo::config();
    config.estilo_menu = EstiloMenu::Plano;
    let mut c = Casca::nova(Fundo(AppExemplo::novo()), config).unwrap();
    let ctx = egui::Context::default();
    assentar(&mut c, &ctx);
    assert!(
        c.estado.erros.iter().any(|e| e.contains("níveis")),
        "{:?}",
        c.estado.erros
    );
    let r = rotulos(&c);
    assert!(r.contains(&"d".to_owned()));
    assert!(!r.contains(&"e".to_owned()), "o quinto nível não aparece");
}
