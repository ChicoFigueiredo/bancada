//! Página da galeria: família `feedback`.

use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::feedback::{
    Banner, BlocoDeEstado, EstadoDeFeedback, EventoDeBanner, EventoDeBloco, EventoDeProgresso,
    Progresso, TomDoBadge, Urgencia, anunciar, badge, carregando, definir_movimento_reduzido,
    erro_inline, indicador_de_estado, movimento_reduzido, skeleton_bloco, skeleton_linhas,
    texto_da_contagem,
};
use bancada_casca::egui::{self, RichText, vec2};
use bancada_casca::icones::FamiliaDeIcones;

const TOKENS_ESTADO: &[&str] = &[
    "color-info",
    "color-success",
    "color-warning",
    "color-danger",
    "color-pending",
    "color-neutral",
    "color-info-subtle",
    "color-success-subtle",
    "color-warning-subtle",
    "color-danger-subtle",
    "color-pending-subtle",
    "color-neutral-subtle",
    "color-text-primary",
];

/// As fichas da família, na ordem das demonstrações.
pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Indicador de estado",
        api: "componentes::feedback::indicador_de_estado",
        proposito: "Dizer em duas palavras em que pé algo está (ponto + texto).",
        quando_usar: "Linha de lista, cabeçalho de item, status de sincronização. Não use ponto sozinho: o texto é obrigatório.",
        tokens: TOKENS_ESTADO,
        variantes: &[
            "info",
            "sucesso",
            "aviso",
            "perigo",
            "pendente (anel)",
            "neutro (anel)",
        ],
        estados: &[Estado::Padrao, Estado::Sucesso, Estado::Aviso, Estado::Erro],
        teclado: "Não interativo; não entra na ordem de Tab. Quem o contém (linha, botão) decide foco e ação.",
        acessibilidade: "O texto do chamador é o nome acessível e já diz o estado. O ponto muda de forma (anel) para pendente e neutro, então a cor não é o único sinal. Texto vem do i18n do app.",
        exemplo: "indicador_de_estado(ui, EstadoDeFeedback::Sucesso, \"Sincronizado\");",
    },
    Ficha {
        nome: "Badge informativo",
        api: "componentes::feedback::badge",
        proposito: "Marcar um item com uma contagem ou uma palavra curta.",
        quando_usar: "Não lidas, pendências, \"Novo\". Contagem acima do limite vira \"99+\". Para estado de um objeto prefira o indicador de estado.",
        tokens: &[
            "badge-bg",
            "badge-fg",
            "color-text-primary",
            "color-info-subtle",
            "color-success-subtle",
            "color-warning-subtle",
            "color-danger-subtle",
            "color-neutral-subtle",
        ],
        variantes: &[
            "destaque (badge-*)",
            "estado (6 tons)",
            "contagem",
            "99+",
            "texto",
        ],
        estados: &[Estado::Padrao, Estado::Vazio],
        teclado: "Não interativo. Contagem zero: o app simplesmente não desenha o badge.",
        acessibilidade: "Passe o rótulo completo (\"3 mensagens não lidas\"); sem ele, o texto visível é o nome. Mudança de contagem não é anunciada por si: use anunciar() se importar.",
        exemplo: "badge(ui, TomDoBadge::Destaque, &texto_da_contagem(120, 99), \"120 não lidas\");",
    },
    Ficha {
        nome: "Banner",
        api: "componentes::feedback::Banner",
        proposito: "Avisar algo que vale para a tela toda, no topo do conteúdo, com ação.",
        quando_usar: "Persistente: condição que dura (sem conexão, licença vencendo). Dispensável: novidade ou aviso que o usuário pode dispensar. Evento pontual vai para toast.",
        tokens: TOKENS_ESTADO,
        variantes: &[
            "persistente",
            "dispensável",
            "com título",
            "com ação",
            "6 estados",
        ],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Aviso,
            Estado::Erro,
            Estado::Sucesso,
        ],
        teclado: "Tab percorre ação e fechar; Enter/Espaço aciona; Escape com o foco no fechar dispensa. Não rouba foco ao aparecer.",
        acessibilidade: "Região ao vivo: gentil (status) nos tons comuns, assertiva (alerta) no perigo. O botão fechar tem rótulo do chamador. Texto longo quebra em largura estreita.",
        exemplo: "match Banner::novo(EstadoDeFeedback::Aviso, \"Sem conexão\").acao(\"Tentar de novo\").dispensavel(\"Dispensar\").icones(&icones).mostrar(ui) {\n    EventoDeBanner::Fechar => dispensado = true,\n    EventoDeBanner::Acao => tentar(),\n    EventoDeBanner::Nenhum => {}\n}",
    },
    Ficha {
        nome: "Erro inline",
        api: "componentes::feedback::erro_inline",
        proposito: "Dizer, logo abaixo do campo, o que está errado e como corrigir.",
        quando_usar: "Validação de campo. Erro do formulário inteiro vai em banner. Escreva a correção (\"Informe um e-mail válido\"), não só \"inválido\".",
        tokens: &["color-danger"],
        variantes: &[
            "com ícone",
            "sem fonte de ícones (só texto)",
            "texto longo quebrado",
        ],
        estados: &[Estado::Erro],
        teclado: "Não interativo; o foco fica no campo.",
        acessibilidade: "O texto precisa ser completo sozinho (o egui 0.36 não liga erro ao campo por aria-describedby; documente o erro também no rótulo do campo, se preciso). Anuncie com anunciar() ao validar no envio.",
        exemplo: "if invalido { erro_inline(ui, &icones, \"Informe um e-mail válido\"); }",
    },
    Ficha {
        nome: "Carregando",
        api: "componentes::feedback::carregando",
        proposito: "Mostrar que algo está sendo buscado, sem prazo conhecido.",
        quando_usar: "Espera curta e sem etapas. Com etapas ou duração conhecida use progresso; para conteúdo com forma conhecida use skeleton.",
        tokens: &["progress-track", "progress-fill", "color-text-secondary"],
        variantes: &["giratório", "movimento reduzido (estático)"],
        estados: &[Estado::Carregando],
        teclado: "Não interativo.",
        acessibilidade: "Rótulo obrigatório (\"Carregando projetos…\"), anunciado como região ao vivo gentil. Com animation_time 0 ou definir_movimento_reduzido(true) o arco fica parado.",
        exemplo: "carregando(ui, \"Carregando projetos…\");",
    },
    Ficha {
        nome: "Skeleton",
        api: "componentes::feedback::skeleton_bloco / skeleton_linhas",
        proposito: "Reservar o espaço do conteúdo que está chegando, no formato dele.",
        quando_usar: "Listas, cartões e textos que carregam por inteiro. Não use por mais de alguns segundos sem outro sinal; depois, erro ou vazio.",
        tokens: &["skeleton-bg", "color-surface-4"],
        variantes: &[
            "bloco",
            "linhas de texto",
            "avatar (raio 4)",
            "movimento reduzido (estático)",
        ],
        estados: &[Estado::Carregando],
        teclado: "Não interativo.",
        acessibilidade: "O conjunto leva um rótulo acessível (\"Carregando lista de projetos\"). Pulsa devagar (skeleton-bg para color-surface-4); com animation_time 0 ou definir_movimento_reduzido(true) fica estático e não pede repintura.",
        exemplo: "skeleton_linhas(ui, \"Carregando lista\", 3);\nskeleton_bloco(ui, vec2(40.0, 40.0), 4);",
    },
    Ficha {
        nome: "Progresso",
        api: "componentes::feedback::Progresso",
        proposito: "Mostrar quanto falta de uma tarefa, e deixar cancelar.",
        quando_usar: "Importar, exportar, sincronizar. Determinada quando há fração real; indeterminada quando só há \"em andamento\".",
        tokens: &[
            "progress-track",
            "progress-fill",
            "color-text-primary",
            "color-text-secondary",
            "button-secondary-bg",
            "button-secondary-border",
        ],
        variantes: &[
            "determinada",
            "indeterminada",
            "com valor customizado",
            "cancelável",
            "concluída",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Carregando,
            Estado::Sucesso,
            Estado::Erro,
            Estado::Desabilitado,
        ],
        teclado: "Tab até Cancelar; Enter/Espaço ou Escape (com o foco nele) devolvem EventoDeProgresso::Cancelar. O app para o trabalho e mostra o resultado (restaurar, tentar de novo).",
        acessibilidade: "Nó de indicador de progresso com valor 0 a 100 e rótulo; ao chegar a 100% anuncia a conclusão (região ao vivo gentil). Indeterminada fica estática com movimento reduzido.",
        exemplo: "if Progresso::novo(\"Importando\", Some(0.42)).valor(\"12 de 40\").cancelavel(\"Cancelar importação\").mostrar(ui) == EventoDeProgresso::Cancelar { parar(); }",
    },
    Ficha {
        nome: "Estado vazio",
        api: "componentes::feedback::BlocoDeEstado::vazio",
        proposito: "Explicar por que não há nada aqui e oferecer o primeiro passo.",
        quando_usar: "Lista, busca ou painel sem itens. Para busca sem resultado, diga o filtro aplicado e ofereça limpar.",
        tokens: &[
            "color-neutral-subtle",
            "color-text-secondary",
            "color-text-primary",
            "button-primary-bg",
            "button-primary-fg",
        ],
        variantes: &["com ação primária", "com ação secundária", "sem ícones"],
        estados: &[Estado::Vazio, Estado::Desabilitado],
        teclado: "Tab percorre as ações; Enter/Espaço aciona. Desabilitada, a ação mostra o motivo na dica.",
        acessibilidade: "Título e explicação formam o nome do bloco. Verbo e objeto na ação (\"Criar projeto\").",
        exemplo: "if BlocoDeEstado::vazio(\"Nenhum projeto\", \"Crie o primeiro.\").acao(\"Criar projeto\").icones(&icones).mostrar(ui) == EventoDeBloco::Primaria { novo(); }",
    },
    Ficha {
        nome: "Offline",
        api: "componentes::feedback::BlocoDeEstado::offline",
        proposito: "Dizer que não há conexão e o que continua funcionando.",
        quando_usar: "Quando o conteúdo depende da rede e não há cópia local. Se há cópia, prefira banner persistente.",
        tokens: &[
            "color-warning",
            "color-warning-subtle",
            "color-text-primary",
            "color-text-secondary",
        ],
        variantes: &[
            "tentar de novo",
            "tentar + trabalhar offline",
            "tentando (ocupado)",
        ],
        estados: &[Estado::Aviso, Estado::Carregando, Estado::Desabilitado],
        teclado: "Tab, Enter/Espaço. Durante a tentativa a primária fica desabilitada com o motivo.",
        acessibilidade: "Anunciado como região ao vivo gentil ao aparecer, sem mover o foco.",
        exemplo: "BlocoDeEstado::offline(\"Sem conexão\", \"Seus dados locais continuam disponíveis.\", \"Tentar de novo\").mostrar(ui);",
    },
    Ficha {
        nome: "Permissão negada",
        api: "componentes::feedback::BlocoDeEstado::permissao_negada",
        proposito: "Explicar que o usuário não tem acesso e como obtê-lo.",
        quando_usar: "Recurso restrito por papel. Diga quem pode liberar; não esconda o recurso se o usuário precisa saber que existe.",
        tokens: &[
            "color-warning",
            "color-warning-subtle",
            "color-text-primary",
            "color-text-secondary",
        ],
        variantes: &[
            "pedir acesso",
            "trocar de conta",
            "pedido já enviado (desabilitado com motivo)",
        ],
        estados: &[Estado::Aviso, Estado::Desabilitado],
        teclado: "Tab, Enter/Espaço; a ação desabilitada explica o motivo.",
        acessibilidade: "Anunciado como região ao vivo gentil. Texto sem culpar o usuário.",
        exemplo: "BlocoDeEstado::permissao_negada(\"Sem acesso\", \"Peça ao administrador.\", \"Pedir acesso\").mostrar(ui);",
    },
    Ficha {
        nome: "Reconexão",
        api: "componentes::feedback::BlocoDeEstado::reconexao",
        proposito: "Mostrar que o app está tentando voltar, quando tenta de novo e deixar tentar já.",
        quando_usar: "Conexão perdida com retentativa automática. O app conduz a contagem; o componente só a mostra.",
        tokens: &[
            "color-pending",
            "color-pending-subtle",
            "progress-track",
            "progress-fill",
            "color-text-primary",
        ],
        variantes: &["contagem regressiva com barra", "tentando agora", "falhou"],
        estados: &[Estado::Padrao, Estado::Carregando, Estado::Erro],
        teclado: "Tab, Enter/Espaço em \"Tentar de novo agora\"; desabilitado enquanto tenta.",
        acessibilidade: "O texto da contagem vem do app já localizado e muda a cada segundo: não é anunciado a cada tick (só o bloco, ao aparecer). Tentativa em curso tem rótulo próprio.",
        exemplo: "BlocoDeEstado::reconexao(\"Reconectando\", \"Perdemos a conexão.\", \"Tentar agora\").contagem(&format!(\"Nova tentativa em {s} s\"), Some(frac)).mostrar(ui);",
    },
    Ficha {
        nome: "Anúncio sem roubar foco",
        api: "componentes::feedback::anunciar",
        proposito: "Fazer o leitor de tela falar uma mudança de estado sem mover o foco.",
        quando_usar: "Salvo, erro de envio, resultado de busca, conclusão de tarefa. Assertiva só para o que bloqueia.",
        tokens: &[],
        variantes: &["gentil (status)", "assertiva (alerta)"],
        estados: &[Estado::Padrao],
        teclado: "Nenhum: não é focável e não altera o foco.",
        acessibilidade: "Nó AccessKit com live polite/assertive (o egui 0.36 expõe accesskit_node_builder). Só existe com tecnologia assistiva conectada; o egui não tem fala imediata, o leitor decide quando falar a mudança. Toast e centro de notificações (crate::notificacoes) já usam esse caminho.",
        exemplo: "anunciar(ui, \"salvo\", \"Projeto salvo\", Urgencia::Gentil);",
    },
];

/// Fases da tarefa simulada.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Fase {
    #[default]
    Parada,
    Andando(f64),
    Cancelada,
    Falhou,
    Concluida,
}

#[derive(Default)]
pub struct Demo {
    icones: Option<FamiliaDeIcones>,
    contagem: u32,
    banner_dispensado: bool,
    email: String,
    movimento_reduzido: bool,
    tarefa: Fase,
    falhar: bool,
    anuncio: Option<(f64, bool)>,
    reconexao: Option<Reconexao>,
}

/// A contagem de reconexão que o app conduz.
#[derive(Debug, Clone, Copy)]
struct Reconexao {
    /// Quando a próxima tentativa começa.
    proxima: f64,
    /// Quando a tentativa em curso termina (`None`: contando).
    tentando_ate: Option<f64>,
}

const ESPERA_S: f64 = 8.0;

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let icones = self
            .icones
            .get_or_insert_with(FamiliaDeIcones::base)
            .clone();
        if !icones.pronta(&ctx) {
            for i in icones.insercoes() {
                ctx.add_font(i);
            }
        }
        let agora = ui.input(|i| i.time);
        ui.label("Toast e centro de notificações vivem em crate::notificacoes; selos e faixas de Tom, em crate::tema::tons.");
        ui.checkbox(
            &mut self.movimento_reduzido,
            "Movimento reduzido (spinner, skeleton e indeterminado ficam estáticos)",
        );
        definir_movimento_reduzido(&ctx, self.movimento_reduzido);
        ui.label(format!(
            "movimento_reduzido(ctx) = {}",
            movimento_reduzido(&ctx)
        ));

        self.cabecalho(ui, 0);
        for s in EstadoDeFeedback::TODOS {
            let texto = match s {
                EstadoDeFeedback::Info => "Informação: 3 novidades",
                EstadoDeFeedback::Sucesso => "Sincronizado",
                EstadoDeFeedback::Aviso => "Atenção: espaço quase cheio",
                EstadoDeFeedback::Perigo => "Falhou: sem permissão de escrita",
                EstadoDeFeedback::Pendente => "Pendente: aguardando revisão",
                EstadoDeFeedback::Neutro => "Rascunho",
            };
            indicador_de_estado(ui, s, texto);
        }

        self.cabecalho(ui, 1);
        ui.horizontal(|ui| {
            ui.add(egui::DragValue::new(&mut self.contagem).range(0..=500));
            ui.label("contagem");
            if self.contagem > 0 {
                let t = texto_da_contagem(self.contagem, 99);
                badge(
                    ui,
                    TomDoBadge::Destaque,
                    &t,
                    &format!("{} não lidas", self.contagem),
                );
            } else {
                ui.label("(zero: não se desenha o badge)");
            }
        });
        ui.horizontal_wrapped(|ui| {
            badge(ui, TomDoBadge::Destaque, "3", "3 não lidas");
            badge(ui, TomDoBadge::Destaque, "99+", "mais de 99 não lidas");
            for (s, t) in EstadoDeFeedback::TODOS.iter().zip([
                "Rascunho",
                "Novo",
                "Ok",
                "Em espera",
                "Revisar",
                "Erro",
            ]) {
                badge(ui, TomDoBadge::Estado(*s), t, "");
            }
        });

        self.cabecalho(ui, 2);
        if !self.banner_dispensado {
            let b = Banner::novo(
                EstadoDeFeedback::Info,
                "A versão 2.1 traz a nova paleta de comandos.",
            )
            .titulo("Novidade")
            .acao("Ver novidades")
            .dispensavel("Dispensar novidade")
            .icones(&icones)
            .sem_anuncio();
            match b.mostrar(ui) {
                EventoDeBanner::Fechar => self.banner_dispensado = true,
                EventoDeBanner::Acao | EventoDeBanner::Nenhum => {}
            }
        } else if ui.button("Restaurar o banner dispensado").clicked() {
            self.banner_dispensado = false;
        }
        ui.add_space(4.0);
        Banner::novo(
            EstadoDeFeedback::Aviso,
            "Sem conexão. As alterações ficam neste computador até a rede voltar.",
        )
        .acao("Tentar de novo")
        .icones(&icones)
        .sem_anuncio()
        .mostrar(ui);
        ui.add_space(4.0);
        Banner::novo(EstadoDeFeedback::Perigo, "Não foi possível salvar o arquivo \"relatório-trimestral-com-um-nome-muito-comprido-para-testar-a-quebra.xlsx\" porque o disco está cheio.")
            .titulo("Falha ao salvar")
            .acao("Escolher outro local")
            .dispensavel("Dispensar erro")
            .icones(&icones)
            .sem_anuncio()
            .mostrar(ui);
        ui.add_space(4.0);
        Banner::novo(EstadoDeFeedback::Sucesso, "Backup concluído.")
            .icones(&icones)
            .sem_anuncio()
            .mostrar(ui);
        ui.add_space(4.0);
        Banner::novo(
            EstadoDeFeedback::Pendente,
            "Sincronização aguardando a rede.",
        )
        .icones(&icones)
        .sem_anuncio()
        .mostrar(ui);
        ui.add_space(4.0);
        Banner::novo(EstadoDeFeedback::Neutro, "Modo somente leitura.")
            .icones(&icones)
            .sem_anuncio()
            .mostrar(ui);

        self.cabecalho(ui, 3);
        ui.label("E-mail");
        ui.text_edit_singleline(&mut self.email);
        if !self.email.contains('@') {
            let msg = if self.email.is_empty() {
                "Informe o e-mail para continuar."
            } else {
                "Informe um e-mail válido, com @ (ex.: nome@dominio.com)."
            };
            erro_inline(ui, &icones, msg);
        }
        erro_inline(
            ui,
            &FamiliaDeIcones::sem_fonte(),
            "Sem a fonte de ícones: só o texto, ainda legível.",
        );

        self.cabecalho(ui, 4);
        carregando(ui, "Carregando projetos…");

        self.cabecalho(ui, 5);
        ui.horizontal(|ui| {
            skeleton_bloco(ui, vec2(40.0, 40.0), 4);
            ui.vertical(|ui| {
                ui.set_width(260.0);
                skeleton_linhas(ui, "Carregando lista de projetos", 3);
            });
        });

        self.cabecalho(ui, 6);
        self.progresso(ui, agora);

        self.cabecalho(ui, 7);
        if BlocoDeEstado::vazio(
            "Nenhum projeto ainda",
            "Os projetos que você criar aparecem aqui.",
        )
        .acao("Criar projeto")
        .secundaria("Importar projeto")
        .icones(&icones)
        .mostrar(ui)
            == EventoDeBloco::Primaria
        {
            ui.label("Criar projeto acionado.");
        }

        self.cabecalho(ui, 8);
        BlocoDeEstado::offline(
            "Sem conexão",
            "Seus dados locais continuam disponíveis.",
            "Tentar de novo",
        )
        .secundaria("Trabalhar offline")
        .icones(&icones)
        .mostrar(ui);

        self.cabecalho(ui, 9);
        BlocoDeEstado::permissao_negada(
            "Você não tem acesso",
            "Peça a quem administra o espaço para liberar.",
            "Pedir acesso",
        )
        .desabilitar("Você já pediu acesso hoje")
        .secundaria("Trocar de conta")
        .icones(&icones)
        .mostrar(ui);

        self.cabecalho(ui, 10);
        self.reconexao(ui, agora, &icones);

        self.cabecalho(ui, 11);
        ui.horizontal(|ui| {
            if ui.button("Anunciar \"Projeto salvo\"").clicked() {
                self.anuncio = Some((agora, false));
            }
            if ui.button("Anunciar erro (assertivo)").clicked() {
                self.anuncio = Some((agora, true));
            }
        });
        if let Some((t0, assertivo)) = self.anuncio {
            if agora - t0 < 4.0 {
                let (msg, urg) = if assertivo {
                    ("Falha ao salvar o projeto", Urgencia::Assertiva)
                } else {
                    ("Projeto salvo", Urgencia::Gentil)
                };
                anunciar(ui, "demo", msg, urg);
                ui.label(
                    RichText::new(format!(
                        "Região ao vivo ativa: \"{msg}\" (o foco não se move)."
                    ))
                    .weak(),
                );
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_millis(250));
            } else {
                self.anuncio = None;
            }
        }
    }

    fn cabecalho(&self, ui: &mut egui::Ui, i: usize) {
        ui.add_space(14.0);
        ui.heading(FICHAS[i].nome);
        ui.label(RichText::new(FICHAS[i].proposito).weak());
        ui.add_space(4.0);
    }

    /// Tarefa simulada: andando, cancelável, com falha opcional, nova tentativa e conclusão.
    fn progresso(&mut self, ui: &mut egui::Ui, agora: f64) {
        ui.checkbox(&mut self.falhar, "Simular falha aos 60%");
        let (rotulo, valor);
        match self.tarefa {
            Fase::Andando(t0) => {
                let f = ((agora - t0) / 6.0) as f32;
                if self.falhar && f >= 0.6 {
                    self.tarefa = Fase::Falhou;
                } else if f >= 1.0 {
                    self.tarefa = Fase::Concluida;
                } else {
                    rotulo = "Importando 40 arquivos";
                    valor = format!("{} de 40", (f * 40.0) as u32);
                    let e = Progresso::novo(rotulo, Some(f))
                        .valor(&valor)
                        .cancelavel("Cancelar importação")
                        .mostrar(ui);
                    if e == EventoDeProgresso::Cancelar {
                        self.tarefa = Fase::Cancelada;
                    }
                    ui.ctx().request_repaint();
                }
            }
            Fase::Parada => {
                if ui.button("Iniciar importação").clicked() {
                    self.tarefa = Fase::Andando(agora);
                }
            }
            Fase::Cancelada => {
                ui.label("Importação cancelada. Nada foi alterado.");
                if ui.button("Restaurar e começar de novo").clicked() {
                    self.tarefa = Fase::Parada;
                }
            }
            Fase::Falhou => {
                erro_inline(
                    ui,
                    self.icones
                        .as_ref()
                        .unwrap_or(&FamiliaDeIcones::sem_fonte()),
                    "A importação parou em 24 de 40: o servidor não respondeu.",
                );
                if ui.button("Tentar de novo").clicked() {
                    self.tarefa = Fase::Andando(agora);
                    self.falhar = false;
                }
            }
            Fase::Concluida => {
                Progresso::novo("Importação concluída", Some(1.0))
                    .valor("40 de 40")
                    .mostrar(ui);
                if ui.button("Importar de novo").clicked() {
                    self.tarefa = Fase::Parada;
                }
            }
        }
        ui.add_space(8.0);
        Progresso::novo("Procurando atualizações", None).mostrar(ui);
    }

    /// O app conduz: contagem de 8 s, tentativa de 2 s, repete.
    fn reconexao(&mut self, ui: &mut egui::Ui, agora: f64, icones: &FamiliaDeIcones) {
        let r = self.reconexao.get_or_insert(Reconexao {
            proxima: agora + ESPERA_S,
            tentando_ate: None,
        });
        if let Some(fim) = r.tentando_ate {
            if agora >= fim {
                *r = Reconexao {
                    proxima: agora + ESPERA_S,
                    tentando_ate: None,
                };
            }
        } else if agora >= r.proxima {
            r.tentando_ate = Some(agora + 2.0);
        }
        let r = *r;
        let restante = (r.proxima - agora).max(0.0).ceil() as u32;
        let texto = format!("Nova tentativa em {restante} s");
        let fracao = (1.0 - (r.proxima - agora) / ESPERA_S).clamp(0.0, 1.0) as f32;
        let bloco = BlocoDeEstado::reconexao(
            "Reconectando…",
            "Perdemos a conexão com o servidor.",
            "Tentar de novo agora",
        )
        .icones(icones);
        let evento = if r.tentando_ate.is_some() {
            bloco.ocupado("Tentando conectar…").mostrar(ui)
        } else {
            bloco.contagem(&texto, Some(fracao)).mostrar(ui)
        };
        if evento == EventoDeBloco::Primaria
            && let Some(r) = self.reconexao.as_mut()
        {
            r.tentando_ate = Some(agora + 2.0);
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(200));
    }
}
