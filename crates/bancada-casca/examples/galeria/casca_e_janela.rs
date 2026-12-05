//! Página da galeria: família "Casca e janela" (spec §6). Estes itens são da própria casca, não
//! componentes soltos: a página explica cada um, liga as Ações existentes (`casca::ids`) e as
//! fichas descrevem o contrato.

use crate::ficha::{Estado, Ficha};
use bancada_casca::casca::ids;
use bancada_casca::egui::{self, RichText};
use bancada_casca::janela::{CapacidadesDaJanela, HostDeJanela};
use bancada_casca::{
    EstiloDeRolagem, Pedido, abrir_flutuante, definir_rolagem, executar, link_item, pedir,
};

const ESTADOS_BASE: &[Estado] = &[
    Estado::Padrao,
    Estado::Hover,
    Estado::Pressionado,
    Estado::FocoVisivel,
    Estado::Desabilitado,
];

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Barra de título e menu do sistema",
        api: "casca::janela (Moldura, CapacidadesDaJanela, AcaoDeJanela)",
        proposito: "Mover, minimizar, maximizar e fechar a janela, com a moldura própria ou a do sistema.",
        quando_usar: "Sempre presente. Moldura::Propria (padrão) desenha a barra do Bancada; Moldura::Nativa entrega a moldura ao sistema. Não reimplemente controles de janela no app.",
        tokens: &[
            "color-chrome",
            "color-text-primary",
            "color-border-visual",
            "color-focus",
        ],
        variantes: &[
            "Moldura própria (custom)",
            "Moldura nativa (native)",
            "Controles à esquerda (Bruma)",
            "Controles à direita",
        ],
        estados: ESTADOS_BASE,
        teclado: "Alt+Espaço abre o menu de janela; F11 alterna tela cheia; duplo clique na barra maximiza; arraste move (StartDrag do host). Esc fecha o menu.",
        acessibilidade: "Cada controle tem rótulo e dica; o lado dos controles segue a família. O que o host não entrega (Snap no botão Maximizar, menu de sistema nativo) fica em CapacidadesDaJanela::excecoes.",
        exemplo: "let config = ConfigCasca::padrao(\"Meu app\").moldura(Moldura::Nativa);",
    },
    Ficha {
        nome: "Menu de app",
        api: "casca::janela (menu da barra de título)",
        proposito: "Reunir as ações de janela e do app que não cabem no Ribbon (Mover, Restaurar, Fechar, atalhos).",
        quando_usar: "Ações de janela e atalhos globais. Ações de trabalho vão para o Ribbon; não crie um segundo menu com as mesmas ações.",
        tokens: &[
            "color-popup",
            "color-text-primary",
            "color-selection-active",
            "color-shadow",
        ],
        variantes: &[
            "Com ícone",
            "Com atalho à direita",
            "Item desabilitado com motivo",
        ],
        estados: ESTADOS_BASE,
        teclado: "Setas navegam, Enter executa, Esc fecha e devolve o foco ao botão que abriu.",
        acessibilidade: "Itens desabilitados mostram o motivo na dica; o menu espelha só as ações que o host realmente oferece.",
        exemplo: "executar(ctx, ids::MAPA_DE_ATALHOS);",
    },
    Ficha {
        nome: "Barra de acesso rápido",
        api: "AppCasca::acesso_rapido",
        proposito: "Atalhos de um clique para as Ações mais usadas, ao lado do título da janela.",
        quando_usar: "Três a seis Ações frequentes (salvar, desfazer, refazer). Não use para navegação.",
        tokens: &[
            "color-chrome",
            "color-control-hover",
            "color-text-primary",
            "color-focus",
        ],
        variantes: &["Só ícones", "Com Ação desabilitada"],
        estados: ESTADOS_BASE,
        teclado: "Tab entra na barra; Enter ou Espaço executam; os atalhos das Ações continuam valendo.",
        acessibilidade: "O rótulo da Ação vira a dica e o nome acessível; a Ação desabilitada diz por quê.",
        exemplo: "fn acesso_rapido(&self) -> Vec<IdAcao> { vec![\"arquivo.salvar\".into(), \"editar.desfazer\".into()] }",
    },
    Ficha {
        nome: "Toolbar",
        api: "casca::vista::botao_acao",
        proposito: "Uma linha de botões de Ação dentro de uma página ou painel (altura_toolbar da Densidade).",
        quando_usar: "Ações do conteúdo da página. As da janela inteira ficam no Ribbon.",
        tokens: &[
            "button-secondary-bg",
            "button-secondary-fg",
            "color-border-functional",
            "color-focus",
        ],
        variantes: &[
            "Só ícone",
            "Ícone e rótulo",
            "Divisor de grupo",
            "Overflow em menu",
        ],
        estados: ESTADOS_BASE,
        teclado: "Tab percorre os botões; Enter e Espaço executam.",
        acessibilidade: "Botão só com ícone leva rótulo na dica e em widget_info.",
        exemplo: "botao_acao(ui, &acao, TamanhoBotao::Medio, &icones, &paleta);",
    },
    Ficha {
        nome: "Ribbon clássico, simples e recolhido",
        api: "AppCasca::abas, ribbon::{Aba, Grupo}, ModoRibbon",
        proposito: "Organizar todas as Ações do app em abas e grupos, em três densidades de apresentação.",
        quando_usar: "Apps com muitas Ações. Clássico: três linhas; simples: uma linha; recolhido: só as abas (Ctrl+F1).",
        tokens: &[
            "color-chrome",
            "color-surface-1",
            "color-selection-active",
            "color-text-primary",
            "color-border-visual",
        ],
        variantes: &[
            "Clássico",
            "Simples",
            "Recolhido",
            "Aba contextual",
            "Controle do app no grupo",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::Pressionado,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Ctrl+F1 recolhe; Alt mostra os KeyTips; setas trocam de aba e de botão; Esc fecha menus.",
        acessibilidade: "Grupos que não cabem se reduzem por prioridade até virar um botão com menu; nenhuma Ação some sem aparecer na Paleta (Ctrl+K).",
        exemplo: "Aba::nova(\"inicio\", \"Início\", \"I\").grupo(Grupo::novo(\"g\", \"Grupo\", &[\"a.id\"]))",
    },
    Ficha {
        nome: "Vista Arquivo",
        api: "AppCasca::secoes_bastidores, desenhar_bastidores, vista::opcoes_de_aparencia",
        proposito: "Os bastidores: operações de arquivo (arquivo.*), opções e aparência, em tela cheia sobre o app.",
        quando_usar: "Tudo que não é trabalho no documento: abrir, salvar, exportar, preferências. Existe sempre (§7.6).",
        tokens: &[
            "color-surface-1",
            "color-chrome",
            "color-selection-active",
            "color-text-primary",
        ],
        variantes: &[
            "Operação de arquivo",
            "Seção do app",
            "Aparência (Tema, Densidade, Escala)",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Selecionado,
            Estado::FocoVisivel,
            Estado::Desabilitado,
        ],
        teclado: "Esc volta ao app; setas escolhem a seção; Enter abre.",
        acessibilidade: "Operações sem implementação mostram o resumo da Ação e o motivo em vez de sumir.",
        exemplo: "pedir(ctx, Pedido::AbrirAba(ids::ABA_ARQUIVO.into()));",
    },
    Ficha {
        nome: "KeyTips",
        api: "Acao::keytip, Aba::nova(.., keytip)",
        proposito: "Letras sobre os botões que permitem usar o Ribbon inteiro só com o teclado (Alt).",
        quando_usar: "Declare um KeyTip em toda Ação do Ribbon e em toda aba; únicos entre irmãos.",
        tokens: &[
            "color-text-inverse",
            "color-text-primary",
            "color-surface-2",
            "color-border-functional",
        ],
        variantes: &["Nível das abas", "Nível das Ações", "Nível do menu"],
        estados: &[Estado::Padrao, Estado::Desabilitado],
        teclado: "Alt (solto) mostra; a letra escolhe; Esc volta um nível; qualquer outra tecla cancela.",
        acessibilidade: "KeyTip de Ação desabilitada aparece esmaecido e não executa.",
        exemplo: "Acao::nova(\"triagem.descartar\", \"Descartar\").keytip(\"X\")",
    },
    Ficha {
        nome: "Abas de janela e de documento",
        api: "Pedido::AbrirFlutuante, pedidos::abrir_flutuante, link_item",
        proposito: "Abrir várias páginas ao mesmo tempo: painéis flutuantes (Ctrl+clique) que podem virar janelas do sistema.",
        quando_usar: "Comparar ou consultar sem perder o lugar. Cada painel tem histórico próprio.",
        tokens: &[
            "color-popup",
            "color-border-visual",
            "color-shadow",
            "color-focus",
        ],
        variantes: &[
            "Flutuante dentro da janela",
            "Destacado em janela do sistema",
        ],
        estados: &[Estado::Padrao, Estado::FocoVisivel, Estado::Selecionado],
        teclado: "Ctrl+clique num link de item abre flutuante; Esc fecha o painel focado.",
        acessibilidade: "O título do painel vem de AppCasca::titulo_da_rota; no web ficam dentro do canvas.",
        exemplo: "abrir_flutuante(ctx, \"fornecedor:energia\");",
    },
    Ficha {
        nome: "Sidebar (menu lateral)",
        api: "AppCasca::navegacao, GrupoNavegacao, ItemNavegacao, EstiloMenu",
        proposito: "Navegar entre as páginas do app, em grupos, com contagens e marcas.",
        quando_usar: "Navegação principal. Estilos: Plano, Acordeão, Submenus; até 4 níveis (PROFUNDIDADE_MAXIMA).",
        tokens: &[
            "color-surface-1",
            "color-selection-active",
            "color-text-primary",
            "color-text-secondary",
        ],
        variantes: &[
            "Plano",
            "Acordeão",
            "Submenus",
            "Item indisponível com motivo",
            "Topo do grupo",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::Selecionado,
            Estado::FocoVisivel,
            Estado::Desabilitado,
        ],
        teclado: "Setas navegam; Enter abre; Direita/Esquerda expandem e recolhem; Ctrl+clique abre flutuante.",
        acessibilidade: "Item indisponível mostra selo e motivo; a seleção usa forma além de cor.",
        exemplo: "ItemNavegacao::novo(\"fornecedores\", \"Fornecedores\", \"store\").contagem(12)",
    },
    Ficha {
        nome: "Breadcrumb (trilha)",
        api: "AppCasca::trilha, Elo",
        proposito: "Mostrar onde o usuário está numa hierarquia e permitir subir um nível.",
        quando_usar: "Páginas de entidades dentro de listas. O último elo é a página atual.",
        tokens: &[
            "color-link",
            "color-text-primary",
            "color-text-secondary",
            "color-focus",
        ],
        variantes: &["Elo link", "Elo texto (atual)", "Controles à direita"],
        estados: &[Estado::Padrao, Estado::Hover, Estado::FocoVisivel],
        teclado: "Tab percorre os elos; Enter abre; Alt+← e Alt+→ voltam e avançam no histórico.",
        acessibilidade: "O último elo não é link e leva aria-current implícito pelo papel de texto.",
        exemplo: "vec![Elo::link(\"Fornecedores\", \"fornecedores\"), Elo::texto(\"Energia Exemplo\")]",
    },
    Ficha {
        nome: "Barra de status",
        api: "AppCasca::status, SegmentoStatus, Tom",
        proposito: "Informações de estado do app e da sessão, no rodapé, sem interromper.",
        quando_usar: "Estado persistente (conexão, contagem, modo). Mensagens que pedem atenção usam Notificação.",
        tokens: &[
            "color-chrome",
            "color-text-secondary",
            "color-info",
            "color-warning",
            "color-danger",
        ],
        variantes: &[
            "Segmento de texto",
            "Com ícone",
            "Clicável",
            "Tom Aviso e Perigo",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Aviso,
            Estado::Erro,
        ],
        teclado: "Segmentos clicáveis entram na ordem de Tab; Enter executa ao_clicar_status.",
        acessibilidade: "Tom nunca é o único sinal: segmento de aviso leva ícone ou palavra.",
        exemplo: "SegmentoStatus::novo(\"sync\", \"Sincronizado\").icone(\"nuvem\").clicavel()",
    },
    Ficha {
        nome: "Zoom e Escala",
        api: "Pedido::Escala, ConfigCasca::escala, acompanhar_zoom",
        proposito: "Ampliar toda a interface (Escala) sem mudar proporções; é a única forma de ampliar a UI.",
        quando_usar: "Preferência do usuário (Ctrl+= e Ctrl+−). Densidade muda o respiro; Escala muda o tamanho de tudo.",
        tokens: &["color-text-primary", "color-surface-2"],
        variantes: &["85%", "100%", "125%", "150%", "200%"],
        estados: &[Estado::Padrao, Estado::FocoVisivel],
        teclado: "Ctrl+= aumenta; Ctrl+− diminui; Ctrl+0 restaura (zoom do egui, acompanhado pela casca).",
        acessibilidade: "Alvos mínimos de toque seguem a Densidade e crescem com a Escala; a Escala é gravada nas Preferências.",
        exemplo: "pedir(ctx, Pedido::Escala(1.25));",
    },
    Ficha {
        nome: "Barras de rolagem",
        api: "ConfigCasca::rolagem, Pedido::DefinirRolagem, definir_rolagem, EstiloDeRolagem",
        proposito: "Barra de rolagem sempre visível nas áreas roláveis (`egui::ScrollArea`), com largura da Densidade.",
        quando_usar: "Sólida (padrão) reserva espaço e nunca some; Flutuante cobre o conteúdo, fina, e engrossa no hover.",
        tokens: &["color-control-bg", "color-text-primary"],
        variantes: &["Sólida", "Flutuante"],
        estados: &[Estado::Padrao, Estado::Hover, Estado::Pressionado],
        teclado: "Roda do mouse e arrastar a alça; PageUp/PageDown e setas dentro da área.",
        acessibilidade: "A alça parada tem contraste de pelo menos 3:1 com o trilho em todos os temas.",
        exemplo: "definir_rolagem(ctx, EstiloDeRolagem::Flutuante);",
    },
];

/// O nome do host como o usuário o conhece (o `Debug` da enumeração escreveria "MacOs").
fn nome_do_host(h: HostDeJanela) -> &'static str {
    match h {
        HostDeJanela::Windows => "Windows",
        HostDeJanela::MacOs => "macOS",
        HostDeJanela::LinuxWayland => "Linux (Wayland)",
        HostDeJanela::LinuxX11 => "Linux (X11)",
        HostDeJanela::LinuxOutro => "Linux",
        HostDeJanela::Web => "Web",
        HostDeJanela::Outro => "Outro",
    }
}

#[derive(Default)]
pub struct Demo {}

impl Demo {
    /// Desenha as demonstrações dos componentes da família.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        cabecalho(ui, 0);
        let c = CapacidadesDaJanela::detectar();
        ui.label(format!(
            "Host detectado: {}. A moldura é escolhida ao abrir a janela (ConfigCasca::moldura).",
            nome_do_host(c.host)
        ));
        for x in &c.excecoes {
            ui.label(format!("• {x}"));
        }
        cabecalho(ui, 1);
        ui.label("O menu da janela abre com Alt+Espaço (ou clique direito na barra de título).");
        cabecalho(ui, 2);
        ui.label("Fica na barra de título deste app quando AppCasca::acesso_rapido devolve Ações; esta galeria não declara nenhuma.");
        cabecalho(ui, 3);
        ui.horizontal(|ui| {
            if ui.button("Paleta de comandos").clicked() {
                executar(&ctx, ids::PALETA);
            }
            if ui.button("Mapa de atalhos").clicked() {
                executar(&ctx, ids::MAPA_DE_ATALHOS);
            }
        });
        cabecalho(ui, 4);
        ui.horizontal(|ui| {
            if ui.button("Clássico").clicked() {
                executar(&ctx, ids::RIBBON_CLASSICO);
            }
            if ui.button("Simples").clicked() {
                executar(&ctx, ids::RIBBON_SIMPLES);
            }
            if ui.button("Recolher ou expandir").clicked() {
                executar(&ctx, ids::RIBBON_RECOLHER);
            }
        });
        cabecalho(ui, 5);
        if ui.button("Abrir a vista Arquivo").clicked() {
            pedir(&ctx, Pedido::AbrirAba(ids::ABA_ARQUIVO.into()));
        }
        cabecalho(ui, 6);
        ui.label("Aperte e solte Alt: as letras aparecem sobre as abas; a letra de uma aba abre os KeyTips das Ações dela.");
        cabecalho(ui, 7);
        if ui.button("Abrir a Busca num painel flutuante").clicked() {
            abrir_flutuante(&ctx, "busca");
        }
        cabecalho(ui, 8);
        ui.horizontal(|ui| {
            for (rotulo, id) in [
                ("Plano", ids::MENU_PLANO),
                ("Acordeão", ids::MENU_ACORDEAO),
                ("Submenus", ids::MENU_SUBMENUS),
            ] {
                if ui.button(rotulo).clicked() {
                    executar(&ctx, id);
                }
            }
        });
        cabecalho(ui, 9);
        ui.horizontal(|ui| {
            ui.label("Trilha:");
            link_item(ui, "Galeria do Bancada", "inicio");
            ui.label("›");
            ui.label("Casca e janela");
        });
        cabecalho(ui, 10);
        ui.horizontal(|ui| {
            if ui.button("Tela cheia").clicked() {
                executar(&ctx, ids::TELA_CHEIA);
            }
            if ui.button("Modo foco").clicked() {
                executar(&ctx, ids::MODO_FOCO);
            }
        });
        cabecalho(ui, 11);
        ui.horizontal(|ui| {
            for s in [0.85_f32, 1.0, 1.25, 1.5, 2.0] {
                if ui.button(format!("{:.0}%", s * 100.0)).clicked() {
                    pedir(&ctx, Pedido::Escala(s));
                }
            }
        });
        cabecalho(ui, 12);
        ui.horizontal(|ui| {
            if ui.button("Sólida").clicked() {
                definir_rolagem(&ctx, EstiloDeRolagem::Solida);
            }
            if ui.button("Flutuante").clicked() {
                definir_rolagem(&ctx, EstiloDeRolagem::Flutuante);
            }
        });
        egui::ScrollArea::vertical()
            .id_salt("demo-rolagem")
            .max_height(96.0)
            .show(ui, |ui| {
                for i in 1..=20 {
                    ui.label(format!("Linha {i} da área rolável"));
                }
            });
    }
}

fn cabecalho(ui: &mut egui::Ui, i: usize) {
    ui.add_space(10.0);
    ui.label(RichText::new(FICHAS[i].nome).strong().size(16.0));
    ui.label(FICHAS[i].proposito);
}
