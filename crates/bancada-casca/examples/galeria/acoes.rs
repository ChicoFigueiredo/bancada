//! Página da galeria: família `acoes` (botões, alternância, dividido, menu, segmentado, barra
//! contextual).

use crate::cartao::icone_ds;
use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::acoes::{
    Botao, TextosDaBarra, Variante, alternancia, barra_contextual, botao_de_menu, botao_dividido,
    botao_dividido_com, botao_icone, grupo_segmentado, item_de_menu, item_de_menu_destrutivo,
};
use bancada_casca::egui;

const E_BOTAO: &[Estado] = &[
    Estado::Padrao,
    Estado::Hover,
    Estado::Pressionado,
    Estado::FocoVisivel,
    Estado::Desabilitado,
    Estado::Carregando,
];

const TECLADO_BOTAO: &str = "Tab/Shift+Tab focam; Enter e Espaço acionam; o botão de ação padrão (padrao(true)) também responde ao Enter quando nenhum outro controle está com o foco. Sem foco inicial próprio; o foco permanece no botão depois do clique.";
const A11Y_BOTAO: &str = "widget_info Button com o rótulo; ocupado e desabilitado saem como não habilitados, e o motivo vai na dica. Só-ícone: o rótulo vira nome acessível e dica. Rótulos vêm do chamador (i18n).";

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Botão primário",
        api: "componentes::acoes::Botao (Variante::Primario)",
        proposito: "A ação principal de uma tela ou diálogo.",
        quando_usar: "Um por contexto, para o desfecho esperado (Salvar, Criar). Não use dois lado a lado; para ações comuns use o secundário.",
        tokens: &[
            "button-primary-bg",
            "button-primary-bg-hover",
            "button-primary-bg-pressed",
            "button-primary-fg",
        ],
        variantes: &["texto", "texto + ícone", "ocupado", "ação padrão"],
        estados: E_BOTAO,
        teclado: TECLADO_BOTAO,
        acessibilidade: A11Y_BOTAO,
        exemplo: "if ui.add(Botao::novo(\"Salvar\").icone(\"★\").padrao(true)).clicked() { salvar(); }",
    },
    Ficha {
        nome: "Botão secundário",
        api: "componentes::acoes::Botao (Variante::Secundario)",
        proposito: "Ação comum com contorno, abaixo do primário na hierarquia.",
        quando_usar: "Cancelar, Exportar, ações paralelas. Não use para ações em série numa barra densa (use o quieto).",
        tokens: &[
            "button-secondary-bg",
            "button-secondary-border",
            "button-quiet-hover",
            "button-fg",
        ],
        variantes: &["texto", "texto + ícone", "ocupado"],
        estados: E_BOTAO,
        teclado: TECLADO_BOTAO,
        acessibilidade: A11Y_BOTAO,
        exemplo: "ui.add(Botao::novo(\"Cancelar\").variante(Variante::Secundario));",
    },
    Ficha {
        nome: "Botão quieto",
        api: "componentes::acoes::Botao (Variante::Quieto)",
        proposito: "Ação discreta, sem fundo até o hover.",
        quando_usar: "Barras de ferramentas, linhas de lista, ações terciárias. Não use como única ação visível de um formulário.",
        tokens: &[
            "button-quiet-hover",
            "button-quiet-pressed",
            "button-fg",
            "button-disabled-fg",
        ],
        variantes: &["texto", "texto + ícone"],
        estados: E_BOTAO,
        teclado: TECLADO_BOTAO,
        acessibilidade: A11Y_BOTAO,
        exemplo: "ui.add(Botao::novo(\"Ver mais\").variante(Variante::Quieto));",
    },
    Ficha {
        nome: "Botão destrutivo",
        api: "componentes::acoes::Botao (Variante::Destrutivo)",
        proposito: "Ação que apaga ou não se desfaz.",
        quando_usar: "Apagar, Remover, Descartar, quase sempre atrás de confirmação. Não use para cancelar.",
        tokens: &[
            "button-destructive-bg",
            "button-destructive-fg",
            "button-disabled-fg",
        ],
        variantes: &["texto", "texto + ícone", "ocupado"],
        estados: E_BOTAO,
        teclado: TECLADO_BOTAO,
        acessibilidade: A11Y_BOTAO,
        exemplo: "ui.add(Botao::novo(\"Apagar\").variante(Variante::Destrutivo));",
    },
    Ficha {
        nome: "Botão de ícone",
        api: "componentes::acoes::botao_icone",
        proposito: "Ação só com ícone, quadrada, em espaço curto.",
        quando_usar: "Barras de ferramentas e linhas com ícone conhecido. O rótulo acessível é obrigatório e vira dica.",
        tokens: &["button-quiet-hover", "button-quiet-pressed", "button-fg"],
        variantes: &[
            "quieto (padrão)",
            "qualquer Variante com somente_icone(true)",
        ],
        estados: E_BOTAO,
        teclado: TECLADO_BOTAO,
        acessibilidade: "O rótulo acessível é o nome para leitores de tela e a dica ao pairar.",
        exemplo: "if botao_icone(ui, \"★\", \"Favoritar\").clicked() { favoritar(); }",
    },
    Ficha {
        nome: "Alternância",
        api: "componentes::acoes::alternancia",
        proposito: "Botão que liga e desliga um estado (Negrito, Fixar).",
        quando_usar: "Estado persistente de uma ferramenta. Para opções de formulário use caixa de seleção ou interruptor.",
        tokens: &[
            "button-selected-bg",
            "button-selected-border",
            "button-secondary-bg",
            "button-fg",
        ],
        variantes: &["desligado", "ligado"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::Pressionado,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Tab foca; Enter e Espaço invertem. changed() diz que o valor mudou.",
        acessibilidade: "widget_info Button com estado marcado (pressionado) e o rótulo.",
        exemplo: "if alternancia(ui, &mut negrito, \"Negrito\").changed() { aplicar(); }",
    },
    Ficha {
        nome: "Botão dividido",
        api: "componentes::acoes::botao_dividido",
        proposito: "Ação principal e uma seta que abre as alternativas.",
        quando_usar: "Quando há uma ação dominante e variantes (Salvar / Salvar como). Não use se nenhuma ação for dominante: use o botão de menu.",
        tokens: &["button-primary-bg", "button-primary-fg", "color-popup"],
        variantes: &["primário", "outra variante (botao_dividido_com)"],
        estados: E_BOTAO,
        teclado: "Tab percorre a ação e a seta; Enter e Espaço acionam; a seta abre o menu com o foco no primeiro item; setas movem nos itens; Esc fecha e o foco volta à seta.",
        acessibilidade: "Dois botões: o da ação (rótulo) e o da seta (nome do chamador).",
        exemplo: "let ev = botao_dividido(ui, \"Salvar\", |ui| { item_de_menu(ui, \"Salvar como…\"); }); if ev.principal { salvar(); }",
    },
    Ficha {
        nome: "Botão de menu",
        api: "componentes::acoes::botao_de_menu",
        proposito: "Botão que abre um menu de ações.",
        quando_usar: "Agrupar ações relacionadas sem ação dominante (Ordenar, Mais). Itens com item_de_menu.",
        tokens: &[
            "button-secondary-bg",
            "button-secondary-border",
            "color-popup",
            "color-border-functional",
        ],
        variantes: &["rótulo + seta"],
        estados: E_BOTAO,
        teclado: "Enter/Espaço abrem com o foco no primeiro item; setas movem; Enter aciona; Esc fecha e devolve o foco ao botão.",
        acessibilidade: "Botão com o rótulo; os itens são botões com o próprio rótulo.",
        exemplo: "botao_de_menu(ui, \"Ordenar\", |ui| { if item_de_menu(ui, \"Por nome\").clicked() { … } });",
    },
    Ficha {
        nome: "Grupo segmentado",
        api: "componentes::acoes::grupo_segmentado",
        proposito: "Escolha exclusiva entre poucas opções, sempre visíveis.",
        quando_usar: "2 a 5 opções curtas (Dia/Semana/Mês). Para listas longas use lista suspensa.",
        tokens: &[
            "segmented-bg",
            "segmented-selected-bg",
            "button-quiet-hover",
            "color-border-functional",
        ],
        variantes: &["texto", "rótulos longos (cortados com …)"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Tab entra no grupo; setas esquerda/direita movem foco e escolha; clique escolhe.",
        acessibilidade: "Cada segmento é um botão de rádio com o rótulo e o estado escolhido.",
        exemplo: "if grupo_segmentado(ui, &mut visao, &[\"Dia\", \"Semana\", \"Mês\"]).changed() { … }",
    },
    Ficha {
        nome: "Barra contextual",
        api: "componentes::acoes::barra_contextual",
        proposito: "Barra flutuante de ações em lote sobre uma seleção.",
        quando_usar: "Quando há itens selecionados numa lista ou tabela. Some com a seleção vazia; para ações sem seleção use a barra de ferramentas.",
        tokens: &[
            "contextbar-bg",
            "color-border-functional",
            "color-text-primary",
        ],
        variantes: &["com ações e menu de lote"],
        estados: &[Estado::Padrao, Estado::Vazio],
        teclado: "Tab percorre as ações; Esc (sem menu aberto) pede para limpar a seleção, assim como o botão de limpar.",
        acessibilidade: "Contagem em texto; o botão de limpar tem rótulo acessível do chamador.",
        exemplo: "barra_contextual(ctx, area, n, TextosDaBarra { contagem: \"3 selecionados\", limpar: \"Limpar seleção\" }, |ui| { … });",
    },
];

/// Estado das demonstrações.
pub struct Demo {
    negrito: bool,
    italico: bool,
    visao: usize,
    visao_longa: usize,
    ocupado: bool,
    nome: String,
    salvos: u32,
    ultimo: String,
    selecao: Vec<bool>,
    mostrar_barra: bool,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            negrito: true,
            italico: false,
            visao: 1,
            visao_longa: 0,
            ocupado: false,
            nome: String::new(),
            salvos: 0,
            ultimo: String::new(),
            selecao: vec![true, false, true, false],
            mostrar_barra: true,
        }
    }
}

const VARIANTES: [(&str, Variante); 4] = [
    ("Primário", Variante::Primario),
    ("Secundário", Variante::Secundario),
    ("Quieto", Variante::Quieto),
    ("Destrutivo", Variante::Destrutivo),
];

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.botoes(ui);
        ui.heading(FICHAS[4].nome);
        ui.horizontal(|ui| {
            for (g, r) in [
                ("estrela", "Favoritar"),
                ("editar", "Editar"),
                ("lixeira", "Apagar"),
            ] {
                botao_icone(ui, icone_ds(ui, g), r);
            }
            ui.add(
                Botao::novo("Fixar")
                    .icone(icone_ds(ui, "estrela"))
                    .somente_icone(true)
                    .variante(Variante::Primario),
            );
            ui.add(
                Botao::novo("Sem permissão")
                    .icone(icone_ds(ui, "editar"))
                    .somente_icone(true)
                    .desabilitado_com_motivo("Você não pode editar"),
            );
        });
        ui.add_space(12.0);
        ui.heading(FICHAS[5].nome);
        ui.horizontal(|ui| {
            alternancia(ui, &mut self.negrito, "Negrito");
            alternancia(ui, &mut self.italico, "Itálico");
            ui.label(format!(
                "negrito: {}, itálico: {}",
                self.negrito, self.italico
            ));
        });
        ui.add_space(12.0);
        self.menus(ui);
        ui.heading(FICHAS[8].nome);
        ui.horizontal(|ui| {
            grupo_segmentado(ui, &mut self.visao, &["Dia", "Semana", "Mês"]);
            ui.label(format!("escolhido: {}", self.visao));
        });
        ui.add_space(4.0);
        ui.label("Rótulos longos em largura estreita:");
        ui.scope(|ui| {
            ui.set_max_width(220.0);
            grupo_segmentado(
                ui,
                &mut self.visao_longa,
                &[
                    "Relatório mensal consolidado",
                    "Previsão trimestral",
                    "Anual",
                ],
            );
        });
        ui.add_space(12.0);
        self.barra(ui);
    }

    fn botoes(&mut self, ui: &mut egui::Ui) {
        for (i, (nome, v)) in VARIANTES.into_iter().enumerate() {
            ui.heading(FICHAS[i].nome);
            ui.horizontal_wrapped(|ui| {
                ui.add(Botao::novo(nome).variante(v));
                ui.add(Botao::novo(nome).variante(v).icone(icone_ds(ui, "estrela")));
                ui.add(Botao::novo(nome).variante(v).ocupado(true));
                ui.add(
                    Botao::novo(nome)
                        .variante(v)
                        .icone(icone_ds(ui, "estrela"))
                        .ocupado(true),
                );
                ui.add(
                    Botao::novo(nome)
                        .variante(v)
                        .desabilitado_com_motivo("Selecione um item antes"),
                );
                ui.add(Botao::novo("Texto de rótulo bem longo para testar a largura").variante(v));
            });
            if i == 0 {
                self.padrao(ui);
            }
            ui.add_space(12.0);
        }
    }

    /// Ação padrão: Enter no campo aciona "Salvar".
    fn padrao(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Ação padrão (Enter):");
            ui.text_edit_singleline(&mut self.nome);
            let motivo = self.nome.trim().is_empty().then_some("Digite um nome");
            if ui
                .add(Botao::novo("Salvar").padrao(true).desabilitado_se(motivo))
                .clicked()
            {
                self.salvos += 1;
                self.ocupado = true;
            }
            ui.add(
                Botao::novo("Salvando")
                    .ocupado(self.ocupado)
                    .variante(Variante::Secundario),
            );
            ui.label(format!("salvos: {}", self.salvos));
        });
    }

    fn menus(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[6].nome);
        ui.horizontal(|ui| {
            let ev = botao_dividido(ui, "Salvar", |ui| {
                if item_de_menu(ui, "Salvar como…").clicked() {
                    self.ultimo = "Salvar como".into();
                }
                if item_de_menu(ui, "Salvar cópia").clicked() {
                    self.ultimo = "Salvar cópia".into();
                }
            });
            if ev.principal {
                self.ultimo = "Salvar".into();
            }
            let ev = botao_dividido_com(
                ui,
                Botao::novo("Exportar").variante(Variante::Secundario),
                "Mais formatos de exportação",
                |ui| {
                    item_de_menu(ui, "PDF");
                    item_de_menu(ui, "CSV");
                },
            );
            if ev.principal {
                self.ultimo = "Exportar".into();
            }
            ui.add_enabled_ui(false, |ui| {
                botao_dividido(ui, "Indisponível", |_| ());
            });
            ui.label(format!("última ação: {}", self.ultimo));
        });
        ui.add_space(12.0);
        ui.heading(FICHAS[7].nome);
        ui.horizontal(|ui| {
            botao_de_menu(ui, "Ordenar", |ui| {
                for r in ["Por nome", "Por data", "Por tamanho"] {
                    if item_de_menu(ui, r).clicked() {
                        self.ultimo = format!("Ordenar {r}");
                    }
                }
            });
            botao_de_menu(ui, "Mais", |ui| {
                item_de_menu(ui, "Duplicar");
                if item_de_menu_destrutivo(ui, "Apagar").clicked() {
                    self.ultimo = "Apagar".into();
                }
            });
        });
        ui.add_space(12.0);
    }

    fn barra(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[9].nome);
        ui.checkbox(
            &mut self.mostrar_barra,
            "Mostrar a barra (limpe a seleção com Esc)",
        );
        let n_itens = self.selecao.len() as f32;
        let area = ui
            .group(|ui| {
                // Os itens ficam no alto e o fundo é livre para a barra (que flutua sobre o
                // rodapé desta área e não cobre nada que esteja fora dela).
                let altura_da_barra = 72.0;
                ui.set_min_size(egui::vec2(
                    ui.available_width(),
                    n_itens * ui.spacing().interact_size.y + altura_da_barra,
                ));
                for (i, marcado) in self.selecao.iter_mut().enumerate() {
                    ui.checkbox(marcado, format!("Item {}", i + 1));
                }
            })
            .response
            .rect;
        // Só a parte visível da área serve de âncora: com o rodapé fora da tela a barra sumiria.
        let area = area.intersect(ui.clip_rect());
        let n = self.selecao.iter().filter(|s| **s).count();
        if !self.mostrar_barra {
            return;
        }
        let contagem = format!("{n} selecionados");
        let ctx = ui.ctx().clone();
        let mut ultimo = None;
        let r = barra_contextual(
            &ctx,
            area,
            n,
            TextosDaBarra {
                contagem: &contagem,
                limpar: "Limpar seleção",
            },
            |ui| {
                ui.add(Botao::novo("Mover").variante(Variante::Secundario));
                botao_de_menu(ui, "Mais ações", |ui| {
                    if item_de_menu(ui, "Arquivar").clicked() {
                        ultimo = Some("Arquivar");
                    }
                    if item_de_menu_destrutivo(ui, "Apagar").clicked() {
                        ultimo = Some("Apagar");
                    }
                });
            },
        );
        if r.is_some_and(|r| r.limpar) {
            self.selecao.iter_mut().for_each(|s| *s = false);
        }
        if let Some(u) = ultimo {
            self.ultimo = format!("{u} (lote)");
        }
    }
}
