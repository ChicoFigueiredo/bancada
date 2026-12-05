//! Página da galeria: família `navegacao` (navegação e workspace + overlays, §6).

use crate::ficha::{Estado, Ficha};
use bancada_casca::Tom;
use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::componentes::navegacao::{
    DialogoDeProgresso, EixoDoSplit, EstadoDaArvore, EstadoDoMenu, EstadoDoPainel,
    EventoDeProgresso, FolhaLateral, ItemDeMenu, ItemDeNavegacao, LadoDaFolha, ModoDoAccordion,
    NoSimples, OpcoesDeAbas, OpcoesDoSplit, Progresso, aba_restaurada, abas_de_conteudo,
    abas_de_conteudo_com, accordion, arvore_simples, dialogo_de_progresso, dica_rica,
    folha_lateral, linha_do_inspetor, lista_de_navegacao, menu_aninhado, menu_contextual,
    painel_flutuante, par_do_inspetor, secao_do_inspetor, split_panes,
};
use bancada_casca::componentes::{
    BotaoDoDialogo, DialogoDeConfirmacao, JanelaDeFerramentas, NoDeArvore, janela_de_ferramentas,
    linha_de_arvore, popover, secao,
};
use bancada_casca::egui::{self, Align2, Id, RichText};
use bancada_casca::overlays::{self, Camada, ConteudoDica, Overlay};

const E_COMPOSTO: &[Estado] = &[
    Estado::Padrao,
    Estado::Hover,
    Estado::Pressionado,
    Estado::FocoVisivel,
    Estado::Selecionado,
    Estado::Desabilitado,
    Estado::Vazio,
];
const E_OVERLAY: &[Estado] = &[
    Estado::Padrao,
    Estado::Hover,
    Estado::FocoVisivel,
    Estado::Desabilitado,
    Estado::Carregando,
];

const TECLADO_SETAS: &str = "Uma parada de Tab (o item ativo); setas movem, Home/End vão às pontas, Enter/Espaço acionam, o clique seleciona. Foco inicial: o item ativo; ao sair, o foco fica onde estava.";
const A11Y_PADRAO: &str = "widget_info com papel, rótulo e estado (selecionado/aberto); desabilitado com motivo na descrição. Rótulos e motivos vêm do chamador (i18n). Setas ←/→ espelham em RTL nas abas.";

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Abas de conteúdo",
        api: "componentes::navegacao::abas_de_conteudo",
        proposito: "Alternar entre painéis irmãos de um mesmo contexto, com overflow no menu \"mais\".",
        quando_usar: "Poucas visões do mesmo objeto. Para documentos abertos use `componentes::abas`; para mais de ~7 opções, lista de navegação.",
        tokens: &[
            "tab-fg",
            "tab-active-fg",
            "tab-indicator",
            "button-quiet-hover",
            "menu-bg",
        ],
        variantes: &[
            "padrão",
            "com abas desabilitadas",
            "com overflow (menu \"mais\")",
        ],
        estados: E_COMPOSTO,
        teclado: "Tab entra na aba ativa; ←/→ trocam (a seleção segue o foco), Home/End; Enter/Espaço selecionam; no \"mais\", ↓ abre o menu. A aba ativa nunca vai ao overflow. A última aba é um `usize` do app (`aba_restaurada` valida o valor salvo).",
        acessibilidade: A11Y_PADRAO,
        exemplo: "abas_de_conteudo(ui, &mut self.aba, &[\"Resumo\", \"Atividade\", \"Arquivos\"]);",
    },
    Ficha {
        nome: "Árvore simples",
        api: "componentes::navegacao::arvore_simples",
        proposito: "Navegar uma hierarquia por teclado, sem arraste.",
        quando_usar: "Pastas, seções, estruturas. Para reordenar por arraste use `componentes::ordem::linha_de_arvore` (abaixo).",
        tokens: &[
            "option-hover",
            "option-selected",
            "option-active-outline",
            "color-text-primary",
        ],
        variantes: &["padrão", "com nó longo (truncado)", "vazia"],
        estados: E_COMPOSTO,
        teclado: "↑/↓ movem; → abre ou entra no primeiro filho; ← fecha ou volta ao pai; Home/End; Enter/Espaço ativam; clique na seta ou duplo clique abre/fecha.",
        acessibilidade: A11Y_PADRAO,
        exemplo: "if let Some(EventoDaArvore::Ativou(id)) = arvore_simples(ui, \"pastas\", &nos, &mut self.arvore) { abrir(id); }",
    },
    Ficha {
        nome: "Accordion",
        api: "componentes::navegacao::accordion",
        proposito: "Seções que se recolhem, para reduzir a rolagem de painéis longos.",
        quando_usar: "Configurações e filtros agrupados. Não esconda a ação principal numa seção recolhida.",
        tokens: &[
            "button-quiet-hover",
            "color-border-visual",
            "color-text-primary",
        ],
        variantes: &["uma seção aberta", "várias abertas"],
        estados: E_COMPOSTO,
        teclado: "Tab entre cabeçalhos; ↑/↓/Home/End também; Enter/Espaço alternam.",
        acessibilidade: "CollapsingHeader com `selected` = aberto.",
        exemplo: "accordion(ui, \"filtros\", ModoDoAccordion::Uma, &mut self.abertas, &[\"Data\", \"Tipo\"], |ui, i| corpo(ui, i));",
    },
    Ficha {
        nome: "Lista de navegação",
        api: "componentes::navegacao::lista_de_navegacao",
        proposito: "Menu vertical de seções com ícone, contagem e item ativo.",
        quando_usar: "Navegação lateral de um módulo ou configurações. Para hierarquia use a árvore.",
        tokens: &[
            "nav-current-bg",
            "nav-current-mark",
            "option-hover",
            "button-disabled-fg",
        ],
        variantes: &[
            "com ícone",
            "com contagem",
            "desabilitado com motivo",
            "rótulo longo (truncado)",
        ],
        estados: E_COMPOSTO,
        teclado: TECLADO_SETAS,
        acessibilidade: A11Y_PADRAO,
        exemplo: "lista_de_navegacao(ui, \"secoes\", &mut self.secao, &itens);",
    },
    Ficha {
        nome: "Menu contextual",
        api: "componentes::navegacao::menu_contextual",
        proposito: "Ações do objeto sob o ponteiro ou com foco.",
        quando_usar: "Atalhos para ações que também existem em menus ou barras. Nunca a única via.",
        tokens: &[
            "menu-bg",
            "menu-item-hover",
            "menu-shortcut",
            "color-danger",
            "button-disabled-fg",
        ],
        variantes: &[
            "com atalho",
            "marcado",
            "destrutivo",
            "desabilitado com motivo",
            "borda da janela (vira)",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Desabilitado,
        ],
        teclado: "Botão secundário ou Shift+F10 abrem; ↑/↓/Home/End; Enter/Espaço acionam; Esc fecha e devolve o foco ao acionador; Tab fecha. O menu é a camada `Menu` do gestor de overlays.",
        acessibilidade: "Cada item é Button com o rótulo (e o motivo, se desabilitado). Itens desabilitados continuam navegáveis.",
        exemplo: "if let Some(id) = menu_contextual(ui, &resp, &mut self.menu, &itens) { executar(id); }",
    },
    Ficha {
        nome: "Menu aninhado",
        api: "componentes::navegacao::menu_aninhado",
        proposito: "Menu com submenus, abrindo à direita ou, perto da borda, à esquerda.",
        quando_usar: "Grupos de ações relacionadas, até dois níveis. Mais fundo que isso pede outra navegação.",
        tokens: &[
            "menu-bg",
            "menu-item-hover",
            "menu-shortcut",
            "button-secondary-bg",
            "button-secondary-border",
        ],
        variantes: &[
            "abre à direita",
            "vira à esquerda perto da borda",
            "submenu desabilitado",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Pressionado,
            Estado::Desabilitado,
        ],
        teclado: "Enter/Espaço/↓ no botão abrem; → abre o submenu e entra; ← ou Esc fecham só o submenu; Esc no nível 0 fecha o menu e devolve o foco ao botão.",
        acessibilidade: "Como o menu contextual; submenus anunciam a seta visual por rótulo (o egui não expõe aria-haspopup).",
        exemplo: "if let Some(id) = menu_aninhado(ui, \"Arquivo\", &mut self.menu, &itens) { executar(id); }",
    },
    Ficha {
        nome: "Paleta de comandos (existente)",
        api: "paleta (casca)",
        proposito: "Buscar e executar qualquer ação do app pelo teclado.",
        quando_usar: "Já vem na casca (Ctrl+Shift+P). Não reescrever.",
        tokens: &["palette-bg"],
        variantes: &["na casca"],
        estados: &[Estado::Padrao, Estado::FocoVisivel, Estado::Vazio],
        teclado: "Ver a ficha da casca: abre com o atalho, ↑/↓ percorrem, Enter executa, Esc fecha.",
        acessibilidade: "Refletida no gestor de overlays como `Modal` (a dica não abre por baixo).",
        exemplo: "// Ctrl+Shift+P na casca",
    },
    Ficha {
        nome: "Dock (existente)",
        api: "casca: PainelDock (egui_tiles)",
        proposito: "Painéis reposicionáveis do workspace.",
        quando_usar: "Já vem na casca; o app declara os painéis. Alternativa por teclado: menu Exibir.",
        tokens: &["dock-bg", "dock-header-bg"],
        variantes: &["na casca"],
        estados: &[Estado::Padrao, Estado::FocoVisivel],
        teclado: "Ver a casca.",
        acessibilidade: "Ver a casca.",
        exemplo: "// AppCasca::paineis_dock",
    },
    Ficha {
        nome: "Split panes",
        api: "componentes::navegacao::split_panes",
        proposito: "Dois painéis com divisor arrastável (lista e detalhe, editor e prévia).",
        quando_usar: "Quando o usuário precisa ajustar a divisão. Para painéis reposicionáveis use o dock.",
        tokens: &["splitter-bg", "splitter-active", "color-focus"],
        variantes: &[
            "horizontal",
            "vertical",
            "mínimo semântico",
            "restaurar (duplo clique)",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::Pressionado,
            Estado::FocoVisivel,
        ],
        teclado: "Tab foca o divisor; setas movem 2% (Shift 10%); Home/End vão aos mínimos; duplo clique restaura a fração padrão. A fração é um `f32` do app (persista-o).",
        acessibilidade: "Slider com o valor em % e o nome dado pelo chamador. Cursor de redimensionar no hover.",
        exemplo: "split_panes(ui, \"mestre\", &mut self.fracao, OpcoesDoSplit::default(), |ui| lista(ui), |ui| detalhe(ui));",
    },
    Ficha {
        nome: "Inspetor",
        api: "componentes::navegacao::secao_do_inspetor",
        proposito: "Pares rótulo/valor em grade, por seção recolhível.",
        quando_usar: "Propriedades do item selecionado (detalhe do mestre–detalhe).",
        tokens: &[
            "field-label",
            "color-text-primary",
            "color-text-secondary",
            "button-quiet-hover",
        ],
        variantes: &[
            "valor curto",
            "valor longo (truncado com dica)",
            "valor vazio",
            "seção recolhida",
        ],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Vazio,
            Estado::SomenteLeitura,
        ],
        teclado: "Cabeçalho de seção: Tab, Enter/Espaço alternam. Os valores são texto selecionável do egui.",
        acessibilidade: "Cabeçalho como CollapsingHeader; rótulo e valor em colunas.",
        exemplo: "secao_do_inspetor(ui, \"geral\", \"Geral\", &mut self.aberta, |ui| par_do_inspetor(ui, \"Nome\", \"Ana\", \"—\"));",
    },
    Ficha {
        nome: "Painel flutuante",
        api: "componentes::navegacao::painel_flutuante",
        proposito: "Painel não modal que o usuário move sem sair do trabalho.",
        quando_usar: "Ferramentas auxiliares (cores, camadas). Para uma janela de ferramentas padrão use `janela_de_ferramentas`.",
        tokens: &["float-bg", "dock-header-bg", "color-border-functional"],
        variantes: &["aberto", "perto da borda (contido na tela)"],
        estados: &[Estado::Padrao, Estado::Hover, Estado::FocoVisivel],
        teclado: "Foco na barra: Alt+setas movem 8 pt (Shift 32); Esc (foco dentro) fecha e devolve o foco ao acionador; o botão × fecha. Arrasto pela barra.",
        acessibilidade: "Barra e fechar como Button; o título dá o nome.",
        exemplo: "let (r, ev) = painel_flutuante(ctx, id, \"Cores\", \"Fechar\", 240.0, &mut self.painel, |ui| conteudo(ui));",
    },
    Ficha {
        nome: "Janela de ferramentas (existente)",
        api: "componentes::janela_de_ferramentas",
        proposito: "Diálogo não modal ancorado a um canto.",
        quando_usar: "Já existe; ver `componentes::janelas`.",
        tokens: &["panel-bg", "panel-border"],
        variantes: &["ancorada"],
        estados: &[Estado::Padrao, Estado::FocoVisivel],
        teclado: "Esc fecha só com o foco dentro.",
        acessibilidade: "Botão de fechar rotulado.",
        exemplo: "janela_de_ferramentas(ctx, &JanelaDeFerramentas { .. }, &mut aberta, |ui| ..);",
    },
    Ficha {
        nome: "Dica rica",
        api: "componentes::navegacao::dica_rica",
        proposito: "Explicar um controle com título, uma ou duas frases e atalho.",
        quando_usar: "Descrição e atalho. Conteúdo clicável vai em popover; instrução essencial fica visível no contexto.",
        tokens: &["tooltip-rich-bg", "tooltip-rich-fg"],
        variantes: &[
            "título",
            "título + corpo",
            "com atalho",
            "desabilitado com motivo",
        ],
        estados: E_OVERLAY,
        teclado: "Foco por teclado abre em 300 ms; Esc fecha sem mover o foco e só reabre depois de sair e voltar (§7.3).",
        acessibilidade: "Sem foco e sem armadilha; nome e descrição ficam no controle.",
        exemplo: "dica_rica(ui.button(\"Salvar\"), \"Salvar\", \"Grava as alterações.\", Some(\"Ctrl+S\"));",
    },
    Ficha {
        nome: "Popover (existente)",
        api: "componentes::popover",
        proposito: "Painel com conteúdo clicável junto de um controle.",
        quando_usar: "Já existe; ver `componentes::popover`.",
        tokens: &["popover-bg"],
        variantes: &["abaixo da âncora"],
        estados: &[Estado::Padrao, Estado::FocoVisivel],
        teclado: "Esc e clique fora fecham.",
        acessibilidade: "Âncora é o botão.",
        exemplo: "popover(ui, &ancora, \"id\", |ui| ..);",
    },
    Ficha {
        nome: "Seletor Unicode (existente)",
        api: "componentes::seletor_unicode",
        proposito: "Inserir caracteres e emojis.",
        quando_usar: "Já existe (§7.1); demonstrado na página de Entrada e por Ctrl+Shift+U.",
        tokens: &["unicode-cell-active"],
        variantes: &["na casca"],
        estados: &[Estado::Padrao, Estado::FocoVisivel, Estado::Vazio],
        teclado: "Ver §7.1.",
        acessibilidade: "Ver §7.1.",
        exemplo: "abrir_seletor_unicode(ctx, ancora, origem, config);",
    },
    Ficha {
        nome: "Diálogo de confirmação (existente)",
        api: "componentes::DialogoDeConfirmacao",
        proposito: "Confirmar uma ação com consequências.",
        quando_usar: "Já existe; ver `componentes::janelas`. Empilha sobre a folha lateral (demonstração abaixo).",
        tokens: &["dialog-bg", "color-scrim"],
        variantes: &["primário + cancelar"],
        estados: &[Estado::Padrao, Estado::FocoVisivel],
        teclado: "Esc aciona o botão que cancela.",
        acessibilidade: "Modal com véu.",
        exemplo: "DialogoDeConfirmacao { titulo, texto, botoes }.mostrar(ctx);",
    },
    Ficha {
        nome: "Diálogo de progresso",
        api: "componentes::navegacao::dialogo_de_progresso",
        proposito: "Acompanhar uma operação demorada que bloqueia o contexto.",
        quando_usar: "Quando o usuário precisa esperar. Operações em segundo plano usam o toast ou a barra de progresso inline.",
        tokens: &[
            "dialog-bg",
            "progress-track",
            "progress-fill",
            "color-scrim",
            "button-secondary-bg",
        ],
        variantes: &[
            "determinado (%)",
            "indeterminado",
            "não cancelável",
            "movimento reduzido",
        ],
        estados: &[Estado::Padrao, Estado::Carregando, Estado::FocoVisivel],
        teclado: "Foco inicial no Cancelar; Esc cancela (se cancelável) e devolve `EventoDeProgresso::Cancelado`; ao concluir o app põe `aberto = false` e o foco volta ao acionador.",
        acessibilidade: "ProgressIndicator com título e percentual; a mensagem muda sem roubar foco.",
        exemplo: "if let Some(EventoDeProgresso::Cancelado) = dialogo_de_progresso(ctx, id, &mut self.aberto, &d) { parar(); }",
    },
    Ficha {
        nome: "Folha lateral",
        api: "componentes::navegacao::folha_lateral",
        proposito: "Painel que desliza da borda sobre o conteúdo para tarefas secundárias.",
        quando_usar: "Formulários e detalhes que não merecem uma tela. Para confirmações use diálogo.",
        tokens: &["sheet-bg", "color-scrim", "color-border-functional"],
        variantes: &["direita", "esquerda", "com diálogo empilhado"],
        estados: &[Estado::Padrao, Estado::FocoVisivel],
        teclado: "Ao abrir, o foco vai ao botão de fechar e o Tab não sai da folha; Esc, clique no véu e × fecham e devolvem o foco ao acionador.",
        acessibilidade: "Modal; o título é o primeiro rótulo.",
        exemplo: "folha_lateral(ctx, &FolhaLateral { id, titulo: \"Filtros\", rotulo_fechar: \"Fechar\", lado: LadoDaFolha::Direita, largura: 360.0, acionador: Some(btn.id) }, &mut self.aberta, |ui| ..);",
    },
];

/// Estado das demonstrações.
pub struct Demo {
    aba: usize,
    aba_salva: Option<usize>,
    arvore: EstadoDaArvore,
    arvore_evento: String,
    acc_uma: Vec<bool>,
    acc_varias: Vec<bool>,
    nav: usize,
    menu_ctx: EstadoDoMenu,
    menu_arq: EstadoDoMenu,
    menu_borda: EstadoDoMenu,
    ultima_acao: String,
    fracao_h: f32,
    fracao_v: f32,
    mestre: usize,
    secoes_inspetor: [bool; 3],
    painel: EstadoDoPainel,
    sheet: bool,
    sheet_esquerda: bool,
    confirmar: bool,
    progresso_det: bool,
    progresso_ind: bool,
    progresso_valor: f32,
    progresso_msg: String,
    janela: bool,
    arvore_arraste_abertos: Vec<String>,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            aba: 0,
            aba_salva: None,
            arvore: EstadoDaArvore::default(),
            arvore_evento: String::new(),
            acc_uma: vec![true, false, false],
            acc_varias: vec![true, true, false],
            nav: 0,
            menu_ctx: EstadoDoMenu::default(),
            menu_arq: EstadoDoMenu::default(),
            menu_borda: EstadoDoMenu::default(),
            ultima_acao: String::new(),
            fracao_h: 0.35,
            fracao_v: 0.5,
            mestre: 0,
            secoes_inspetor: [true, true, false],
            painel: EstadoDoPainel::em(egui::pos2(520.0, 160.0)),
            sheet: false,
            sheet_esquerda: false,
            confirmar: false,
            progresso_det: false,
            progresso_ind: false,
            progresso_valor: 0.0,
            progresso_msg: String::new(),
            janela: false,
            arvore_arraste_abertos: vec!["a".into()],
        }
    }
}

const ABAS_LONGAS: &[&str] = &[
    "Resumo",
    "Atividade",
    "Arquivos",
    "Comentários",
    "Histórico de revisões",
    "Permissões",
    "Integrações",
    "Auditoria",
    "Notificações",
    "Avançado",
];

const MESTRE: &[(&str, &str, &str, &str)] = &[
    (
        "Jardim comunitário",
        "Ana Exemplo",
        "12 tarefas",
        "Canteiros novos na horta da escola, com mutirão aos sábados e a entrega de mudas para os vizinhos.",
    ),
    ("Oficina de bicicletas", "Bruno Fictício", "3 tarefas", ""),
    (
        "Biblioteca de bairro",
        "Carla Modelo",
        "27 tarefas",
        "Catalogação das doações e escala de voluntários.",
    ),
];

fn cabecalho(ui: &mut egui::Ui, f: usize) {
    ui.add_space(12.0);
    ui.heading(FICHAS[f].nome);
}

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.abas(ui);
        self.arvore_e_accordion(ui);
        self.lista_e_mestre(ui);
        self.menus(ui);
        self.split(ui);
        self.inspetor_e_painel(ui);
        self.overlays(ui);
        self.existentes(ui);
    }

    fn abas(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 0);
        ui.label("Larga: cabe tudo. Estreita (320): o excedente vai ao menu \"Mais\" e a aba ativa nunca some.");
        abas_de_conteudo(ui, &mut self.aba, &["Resumo", "Atividade", "Arquivos"]);
        ui.add_space(8.0);
        ui.scope(|ui| {
            ui.set_max_width(320.0);
            abas_de_conteudo_com(
                ui,
                "longas",
                &mut self.aba,
                ABAS_LONGAS,
                OpcoesDeAbas {
                    rotulo_mais: "Mais",
                    desabilitadas: &[2],
                    motivo_desabilitada: "Sem permissão",
                },
            );
        });
        ui.horizontal(|ui| {
            ui.label(format!(
                "Aba atual: {} ({})",
                self.aba,
                ABAS_LONGAS.get(self.aba).copied().unwrap_or("—")
            ));
            if ui.button("Salvar como última").clicked() {
                self.aba_salva = Some(self.aba);
            }
            if ui.button("Simular reabertura").clicked() {
                self.aba = aba_restaurada(self.aba_salva, ABAS_LONGAS.len());
            }
        });
    }

    fn arvore_e_accordion(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 1);
        let nos = vec![
            NoSimples::pai(
                "docs",
                "Documentos",
                vec![
                    NoSimples::folha(
                        "rel",
                        "Relatório anual de atividades da cooperativa de bairro (rótulo bem longo para truncar)",
                    ),
                    NoSimples::pai(
                        "atas",
                        "Atas",
                        vec![
                            NoSimples::folha("a1", "Assembleia de março"),
                            NoSimples::folha("a2", "Assembleia de junho"),
                        ],
                    ),
                ],
            ),
            NoSimples::pai("fotos", "Fotos", vec![NoSimples::folha("f1", "Mutirão")]),
            NoSimples::folha("leia", "LEIA-ME"),
        ];
        ui.scope(|ui| {
            ui.set_max_width(360.0);
            if let Some(ev) = arvore_simples(ui, "arvore", &nos, &mut self.arvore) {
                self.arvore_evento = format!("{ev:?}");
            }
        });
        ui.label(format!("Último evento: {}", self.arvore_evento));
        ui.label("Árvore vazia:");
        arvore_simples(ui, "arvore-vazia", &[], &mut EstadoDaArvore::default());
        ui.label(RichText::new("Com arraste (existente): linha_de_arvore").weak());
        let abertos = &mut self.arvore_arraste_abertos;
        for (id, nivel, filhos) in [("a", 0usize, true), ("b", 1, false), ("c", 0, false)] {
            if nivel == 1 && !abertos.contains(&"a".to_owned()) {
                continue;
            }
            let aberto = abertos.contains(&id.to_owned());
            let r = linha_de_arvore(
                ui,
                NoDeArvore {
                    id,
                    nivel,
                    tem_filhos: filhos,
                    aberto,
                },
                |ui| {
                    ui.label(format!("Nó {id}"));
                },
            );
            if r.alternou {
                if aberto {
                    abertos.retain(|x| x != id);
                } else {
                    abertos.push(id.to_owned());
                }
            }
        }

        cabecalho(ui, 2);
        ui.columns(2, |cols| {
            cols[0].label("Uma seção aberta");
            accordion(
                &mut cols[0],
                "acc1",
                ModoDoAccordion::Uma,
                &mut self.acc_uma,
                &["Data", "Tipo", "Responsável"],
                |ui, i| {
                    ui.label(format!("Filtros da seção {i}."));
                },
            );
            cols[1].label("Várias abertas");
            accordion(
                &mut cols[1],
                "acc2",
                ModoDoAccordion::Varias,
                &mut self.acc_varias,
                &["Aparência", "Atalhos", "Avançado"],
                |ui, i| {
                    ui.label(format!("Opções da seção {i}."));
                },
            );
        });
    }

    fn lista_e_mestre(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 3);
        let itens = vec![
            ItemDeNavegacao::novo("Caixa de entrada")
                .icone("✉")
                .contagem(12),
            ItemDeNavegacao::novo("Enviados").icone("➤"),
            ItemDeNavegacao::novo("Arquivo morto com um nome especialmente comprido para truncar")
                .icone("▣")
                .contagem(1204),
            ItemDeNavegacao::novo("Lixeira")
                .icone("✖")
                .desabilitado("Esvaziada pelo administrador"),
        ];
        ui.scope(|ui| {
            ui.set_max_width(280.0);
            lista_de_navegacao(ui, "nav", &mut self.nav, &itens);
        });
        ui.label("Lista vazia:");
        lista_de_navegacao(ui, "nav-vazia", &mut 0, &[]);
    }

    fn menus(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 4);
        let area = ui.add_sized(
            [280.0, 64.0],
            egui::Button::new("Clique com o botão direito (ou Shift+F10 com foco)"),
        );
        let itens = vec![
            ItemDeMenu::acao("copiar", "Copiar").atalho("Ctrl+C"),
            ItemDeMenu::acao("colar", "Colar")
                .atalho("Ctrl+V")
                .desabilitado("A área de transferência está vazia"),
            ItemDeMenu::acao("negrito", "Negrito").marcado(true),
            ItemDeMenu::Separador,
            ItemDeMenu::acao("excluir", "Excluir")
                .atalho("Del")
                .perigo(),
        ];
        if let Some(id) = menu_contextual(ui, &area, &mut self.menu_ctx, &itens) {
            self.ultima_acao = format!("contextual: {id}");
        }
        cabecalho(ui, 5);
        let sub = |extra: &str| {
            vec![
                ItemDeMenu::acao(format!("{extra}novo"), "Novo").atalho("Ctrl+N"),
                ItemDeMenu::submenu(
                    "Abrir recente",
                    vec![
                        ItemDeMenu::acao(format!("{extra}r1"), "Relatório.txt"),
                        ItemDeMenu::acao(
                            format!("{extra}r2"),
                            "Orçamento com nome muito longo para a largura.csv",
                        ),
                        ItemDeMenu::submenu(
                            "Mais antigos",
                            vec![ItemDeMenu::acao(format!("{extra}r3"), "Rascunho")],
                        ),
                    ],
                ),
                ItemDeMenu::Titulo("Exportar".into()),
                ItemDeMenu::submenu(
                    "Exportar como",
                    vec![
                        ItemDeMenu::acao(format!("{extra}pdf"), "PDF"),
                        ItemDeMenu::acao(format!("{extra}csv"), "CSV"),
                    ],
                ),
                ItemDeMenu::submenu("Compartilhar", vec![]).desabilitado("Sem conta conectada"),
            ]
        };
        ui.horizontal(|ui| {
            if let Some(id) = menu_aninhado(ui, "Arquivo", &mut self.menu_arq, &sub("a:")) {
                self.ultima_acao = format!("aninhado: {id}");
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                if let Some(id) =
                    menu_aninhado(ui, "Perto da borda", &mut self.menu_borda, &sub("b:"))
                {
                    self.ultima_acao = format!("borda: {id}");
                }
            });
        });
        ui.label(format!("Última ação: {}", self.ultima_acao));
    }

    fn split(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 8);
        let e = EstiloDs::do_contexto(ui.ctx());
        ui.label(format!(
            "Fração horizontal: {:.0}% (duplo clique restaura 35%). Mestre–detalhe:",
            self.fracao_h * 100.0
        ));
        let h = &mut self.fracao_h;
        let sel = std::cell::Cell::new(self.mestre);
        ui.scope(|ui| {
            ui.set_height(200.0);
            split_panes(
                ui,
                "mestre-detalhe",
                h,
                OpcoesDoSplit {
                    padrao: 0.35,
                    rotulo: "Largura da lista",
                    ..OpcoesDoSplit::default()
                },
                |ui| {
                    let itens: Vec<_> = MESTRE.iter().map(|m| ItemDeNavegacao::novo(m.0)).collect();
                    let mut m = sel.get();
                    lista_de_navegacao(ui, "mestre", &mut m, &itens);
                    sel.set(m);
                },
                |ui| {
                    let m = MESTRE[sel.get().min(MESTRE.len() - 1)];
                    ui.label(RichText::new(m.0).font(e.fonte_titulo()));
                    ui.label(m.3);
                },
            );
        });
        self.mestre = sel.get();
        ui.add_space(8.0);
        ui.label("Vertical:");
        ui.scope(|ui| {
            ui.set_height(140.0);
            split_panes(
                ui,
                "vertical",
                &mut self.fracao_v,
                OpcoesDoSplit {
                    eixo: EixoDoSplit::Vertical,
                    minimo: 40.0,
                    rotulo: "Altura do painel superior",
                    ..OpcoesDoSplit::default()
                },
                |ui| {
                    ui.label("Superior");
                },
                |ui| {
                    ui.label("Inferior");
                },
            );
        });
    }

    fn inspetor_e_painel(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 9);
        let m = MESTRE[self.mestre.min(MESTRE.len() - 1)];
        ui.scope(|ui| {
            ui.set_max_width(380.0);
            secao_do_inspetor(
                ui,
                "insp-geral",
                "Geral",
                &mut self.secoes_inspetor[0],
                |ui| {
                    par_do_inspetor(ui, "Nome", m.0, "—");
                    par_do_inspetor(ui, "Responsável", m.1, "—");
                    par_do_inspetor(ui, "Descrição", m.3, "Sem descrição");
                },
            );
            secao_do_inspetor(
                ui,
                "insp-metricas",
                "Métricas",
                &mut self.secoes_inspetor[1],
                |ui| {
                    par_do_inspetor(ui, "Tarefas", m.2, "—");
                    linha_do_inspetor(ui, "Progresso", |ui| {
                        ui.label("42%");
                    });
                },
            );
            secao_do_inspetor(
                ui,
                "insp-avancado",
                "Avançado (recolhida)",
                &mut self.secoes_inspetor[2],
                |ui| {
                    par_do_inspetor(ui, "Id", "proj-0001", "—");
                },
            );
        });
        cabecalho(ui, 10);
        let b = ui.button("Abrir painel flutuante");
        if b.clicked() {
            self.painel.abrir(ui.ctx());
        }
        painel_flutuante(
            ui.ctx(),
            Id::new("galeria-painel"),
            "Cores",
            "Fechar",
            240.0,
            &mut self.painel,
            |ui| {
                ui.label("Arraste pela barra, ou foque nela e use Alt+setas. Esc fecha.");
                let _ = ui.button("Um controle");
            },
        );
    }

    fn overlays(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 12);
        ui.horizontal(|ui| {
            dica_rica(
                ui.button("Salvar"),
                "Salvar",
                "Grava as alterações no arquivo atual.",
                Some("Ctrl+S"),
            );
            dica_rica(ui.button("Só título"), "Só título", "", None);
            let desab = ui.add_enabled(false, egui::Button::new("Publicar"));
            overlays::dica(
                desab,
                ConteudoDica::novo("Publicar")
                    .motivo(Tom::Aviso, "Preencha o título antes de publicar."),
            );
        });
        cabecalho(ui, 16);
        ui.horizontal(|ui| {
            if ui.button("Progresso determinado").clicked() {
                self.progresso_det = true;
                self.progresso_valor = 0.0;
                self.progresso_msg = "Exportando 3 de 10 arquivos…".into();
            }
            if ui
                .button("Indeterminado (não cancelável por 4 s)")
                .clicked()
            {
                self.progresso_ind = true;
                self.progresso_valor = 0.0;
            }
        });
        let ctx = ui.ctx().clone();
        let dt = ctx.input(|i| i.stable_dt);
        if self.progresso_det || self.progresso_ind {
            self.progresso_valor += dt * 0.15;
            ctx.request_repaint();
        }
        if self.progresso_det {
            if self.progresso_valor >= 1.0 {
                self.progresso_det = false;
            }
            let d = DialogoDeProgresso {
                titulo: "Exportando",
                mensagem: &self.progresso_msg,
                progresso: Progresso::Determinado(self.progresso_valor),
                cancelar: Some("Cancelar"),
                rotulo_percentual: "concluído",
                reduzir_movimento: false,
            };
            if let Some(EventoDeProgresso::Cancelado) =
                dialogo_de_progresso(&ctx, Id::new("g-prog-det"), &mut self.progresso_det, &d)
            {
                self.ultima_acao = "exportação cancelada".into();
            }
        } else {
            dialogo_de_progresso(
                &ctx,
                Id::new("g-prog-det"),
                &mut false,
                &DialogoDeProgresso {
                    titulo: "",
                    mensagem: "",
                    progresso: Progresso::Indeterminado,
                    cancelar: None,
                    rotulo_percentual: "",
                    reduzir_movimento: false,
                },
            );
        }
        if self.progresso_ind {
            if self.progresso_valor >= 0.6 {
                self.progresso_ind = false;
            }
            let d = DialogoDeProgresso {
                titulo: "Sincronizando",
                mensagem: "Aguardando o servidor…",
                progresso: Progresso::Indeterminado,
                cancelar: None,
                rotulo_percentual: "",
                reduzir_movimento: false,
            };
            dialogo_de_progresso(&ctx, Id::new("g-prog-ind"), &mut self.progresso_ind, &d);
        } else {
            dialogo_de_progresso(
                &ctx,
                Id::new("g-prog-ind"),
                &mut false,
                &DialogoDeProgresso {
                    titulo: "",
                    mensagem: "",
                    progresso: Progresso::Indeterminado,
                    cancelar: None,
                    rotulo_percentual: "",
                    reduzir_movimento: false,
                },
            );
        }

        cabecalho(ui, 17);
        let mut acionador = None;
        ui.horizontal(|ui| {
            let d = ui.button("Abrir folha (direita)");
            if d.clicked() {
                self.sheet = true;
                self.sheet_esquerda = false;
            }
            let e = ui.button("Abrir folha (esquerda)");
            if e.clicked() {
                self.sheet = true;
                self.sheet_esquerda = true;
            }
            acionador = Some(if self.sheet_esquerda { e.id } else { d.id });
        });
        let lado = if self.sheet_esquerda {
            LadoDaFolha::Esquerda
        } else {
            LadoDaFolha::Direita
        };
        let f = FolhaLateral {
            id: Id::new("g-folha"),
            titulo: "Filtros",
            rotulo_fechar: "Fechar",
            lado,
            largura: 360.0,
            acionador,
        };
        let mut abrir_conf = false;
        folha_lateral(&ctx, &f, &mut self.sheet, |ui| {
            ui.label("Esc fecha a folha e o foco volta ao botão que a abriu.");
            if ui.button("Excluir tudo… (empilha um diálogo)").clicked() {
                abrir_conf = true;
            }
        });
        if abrir_conf {
            self.confirmar = true;
        }
        let conf = Id::new("g-confirmar");
        overlays::refletir(&ctx, Overlay::novo(Camada::Modal, conf), self.confirmar);
        if self.confirmar {
            let d = DialogoDeConfirmacao {
                titulo: "Excluir tudo?".into(),
                texto: "Esc fecha só este diálogo; a folha continua aberta por baixo.".into(),
                botoes: vec![
                    BotaoDoDialogo::novo("cancelar", "Cancelar").cancela(),
                    BotaoDoDialogo::novo("ok", "Excluir").primario(),
                ],
            };
            if d.mostrar(&ctx).is_some() {
                self.confirmar = false;
                overlays::refletir(&ctx, Overlay::novo(Camada::Modal, conf), false);
            }
        }
    }

    fn existentes(&mut self, ui: &mut egui::Ui) {
        cabecalho(ui, 11);
        let b = ui.button("Abrir janela de ferramentas");
        if b.clicked() {
            self.janela = true;
        }
        let ctx = ui.ctx().clone();
        let j = JanelaDeFerramentas {
            id: "g-janela",
            titulo: "Ferramentas",
            subtitulo: Some("Não modal"),
            largura: 260.0,
            ancora: Align2::RIGHT_BOTTOM,
        };
        janela_de_ferramentas(&ctx, &j, &mut self.janela, |ui| {
            ui.label("Use o resto do app com ela aberta.");
        });
        cabecalho(ui, 13);
        let a = ui.button("Abrir popover");
        popover(ui, &a, "g-popover", |ui| {
            secao(ui, "Exibir");
            ui.label("Conteúdo clicável vive aqui, não na dica.");
        });
    }
}
