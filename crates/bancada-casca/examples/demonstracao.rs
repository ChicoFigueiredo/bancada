//! Demonstração da casca com dados fictícios e genéricos:
//! `cargo run -p bancada-casca --example demonstracao`.
//!
//! Experimente: Alt (KeyTips), Ctrl+K (Paleta), Ctrl+F1 (recolher o Ribbon), Ctrl+/ (Mapa de
//! atalhos), Alt+←/→ e os botões laterais do mouse (histórico), Ctrl+clique num nome (painel
//! flutuante) e "Destacar em janela" no cabeçalho do painel flutuante. O estilo do menu lateral
//! (Plano, Acordeão, Submenus) troca pelas Ações "Menu …" da aba Exibir.
//!
//! Para conferência visual sem mexer na janela: `BANCADA_CAPTURA=/caminho/tela.ppm` grava uma
//! captura (PPM) depois de alguns quadros e fecha. `BANCADA_CENA` escolhe o que mostrar:
//! `paleta`, `keytips`, `menu`, `destacado`, `simples`, `recolhido`, `bastidores`, `flutuante`, `escuro`,
//! `grupo` (painel de um grupo recolhido), `acordeao` e `submenus` (estilos do menu lateral; o
//! grupo Documentos tem três níveis e o Ajuda é recolhível), `notificacoes` e `notificacoes-longa`.
//! `BANCADA_LARGURA=<pontos>` define a largura inicial da janela (para ver a redução do
//! Ribbon: 1280, 1000, 800, 600).
//! A Ação "Notificar" (aba Início) dispara Notificações de vários Tons e Assuntos; as Ações de
//! Âncora e Expiração das Notificações ficam no mesmo grupo.

#[path = "../tests/comum/app_exemplo.rs"]
mod app_exemplo;

use app_exemplo::AppExemplo;
use bancada_casca::{Casca, EstiloMenu, Local, ModoRibbon, Pedido, eframe, egui, pedir};

struct Demonstracao {
    casca: Casca<AppExemplo>,
    captura: Option<String>,
    cena: String,
    quadros: u32,
    /// Onde o ponteiro repousa, nas cenas "dica-*" (a dica só abre com o ponteiro parado).
    ponteiro: Option<egui::Pos2>,
    /// Instante do 1º quadro, para esperar o atraso da dica antes da captura.
    t0: Option<f64>,
    pediu: bool,
}

impl Demonstracao {
    fn preparar_cena(&mut self, ctx: &egui::Context) {
        let e = &mut self.casca.estado;
        match self.cena.as_str() {
            "paleta" => {
                e.paleta.abrir();
                e.paleta.busca = "pro".into();
            }
            "keytips" => self.casca.mostrar_keytips(),
            "menu" => pedir(ctx, Pedido::Executar("filtro.estado".into())),
            "destacado" => {
                let id = e.flutuantes.abrir("contato:ana".into());
                e.flutuantes.destacar(id, true);
            }
            "simples" => e.ribbon.definir_modo(ModoRibbon::Simples),
            "recolhido" => {
                e.ribbon.definir_modo(ModoRibbon::Recolhido);
                e.ribbon.aba_ativa = Some("triagem".into());
                e.ribbon.corpo_aberto = true;
            }
            "grupo" => {
                // Painel de um grupo recolhido (use uma largura estreita, `BANCADA_LARGURA=520`).
                e.ribbon.grupo_aberto = Some("inicio/exibicao".into());
            }
            "bastidores" => {
                e.ribbon.bastidores_abertos = true;
                e.secao_bastidores = Some("opcoes".into());
            }
            "flutuante" => {
                pedir(
                    ctx,
                    Pedido::Abrir {
                        rota: "projeto:jardim".into(),
                        local: Local::Centro,
                    },
                );
                pedir(ctx, Pedido::AbrirFlutuante("contato:ana".into()));
                self.casca.app.selecionado = Some("jardim".into());
            }
            "acordeao" => {
                self.casca.definir_estilo_menu(EstiloMenu::Acordeao);
                pedir(
                    ctx,
                    Pedido::Abrir {
                        rota: "docs:recebidos:fiscais".into(),
                        local: Local::Centro,
                    },
                );
            }
            "submenus" => {
                self.casca.definir_estilo_menu(EstiloMenu::Submenus);
                pedir(
                    ctx,
                    Pedido::Abrir {
                        rota: "docs:recebidos:fiscais".into(),
                        local: Local::Centro,
                    },
                );
            }
            "notificacoes" => {
                app_exemplo::disparar_notificacoes(ctx, 1);
                app_exemplo::disparar_notificacoes(ctx, 2);
            }
            "notificacoes-longa" => {
                use bancada_casca::{Notificacao, Tom, notificar};
                notificar(
                    ctx,
                    Notificacao::nova(
                        "Importação de documentos",
                        Tom::Aviso,
                        "A pasta de doações tem 14 arquivos que o leitor não conseguiu abrir porque estão \
                         protegidos por senha ou corrompidos. Confira cada um deles na lista de pendências, \
                         informe a senha no cofre quando ela existir e tente a leitura de novo; os que \
                         continuarem com erro podem ser movidos para a quarentena sem perda de dados.",
                    ),
                );
                notificar(
                    ctx,
                    Notificacao::nova("Verificação", Tom::Info, "Concluída em 3 s."),
                );
            }
            "dica" | "dica-escuro" => {
                // Ação comum com atalho e KeyTip: "Novo item" (Ctrl+N), na aba Início.
                e.ribbon.aba_ativa = Some("inicio".into());
                self.ponteiro = Some(egui::pos2(
                    env_f32("BANCADA_X", 330.0),
                    env_f32("BANCADA_Y", 130.0),
                ));
                if self.cena == "dica-escuro" {
                    self.casca.definir_aparencia(Some("noite"), None, None);
                }
            }
            "dica-desabilitada" => {
                // "Enviar ao servidor" fica desabilitada, com o motivo na dica.
                e.ribbon.aba_ativa = Some("triagem".into());
                self.ponteiro = Some(egui::pos2(
                    env_f32("BANCADA_X", 330.0),
                    env_f32("BANCADA_Y", 130.0),
                ));
            }
            "dica-erro" => {
                // A Chave "Origem" em Erro.
                e.ribbon.aba_ativa = Some("estados".into());
                self.ponteiro = Some(egui::pos2(
                    env_f32("BANCADA_X", 330.0),
                    env_f32("BANCADA_Y", 130.0),
                ));
            }
            "lancador" | "lancador-escuro" => {
                e.ribbon.aba_ativa = Some("inicio".into());
                if self.cena == "lancador-escuro" {
                    self.casca.definir_aparencia(Some("noite"), None, None);
                }
                // Com BANCADA_X e BANCADA_Y o ponteiro repousa sobre o lançador.
                if std::env::var("BANCADA_X").is_ok() {
                    self.ponteiro = Some(egui::pos2(
                        env_f32("BANCADA_X", 0.0),
                        env_f32("BANCADA_Y", 0.0),
                    ));
                }
            }
            "estados" => {
                self.casca.app.italico = false;
                e.ribbon.aba_ativa = Some("estados".into());
            }
            "estados-escuro" => {
                e.ribbon.aba_ativa = Some("estados".into());
                self.casca.definir_aparencia(Some("noite"), None, None);
            }
            "estados-menu" => {
                e.ribbon.aba_ativa = Some("estados".into());
                pedir(ctx, Pedido::AbrirMenu("estado.salvar".into()));
            }
            "escuro" => {
                self.casca.definir_aparencia(Some("noite"), None, None);
                pedir(
                    ctx,
                    Pedido::Abrir {
                        rota: "projetos".into(),
                        local: Local::Centro,
                    },
                );
            }
            _ => {}
        }
    }
}

fn env_f32(nome: &str, padrao: f32) -> f32 {
    std::env::var(nome)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(padrao)
}

impl eframe::App for Demonstracao {
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // Só move o ponteiro se ele não estiver lá: movimento a cada quadro o impediria de
        // ficar "parado", e a dica só abre com ele parado.
        if let Some(pos) = self.ponteiro
            && self.quadros >= 2
            && ctx.input(|i| i.pointer.latest_pos()) != Some(pos)
        {
            raw_input.events.push(egui::Event::PointerMoved(pos));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.quadros == 1 {
            self.preparar_cena(&ctx);
        }
        self.casca.desenhar(ui);
        self.quadros += 1;
        let Some(caminho) = &self.captura else {
            return;
        };
        let agora = ctx.input(|i| i.time);
        let t0 = *self.t0.get_or_insert(agora);
        // Com o ponteiro parado, espera passar o atraso da dica antes de capturar.
        let pronto = if self.ponteiro.is_some() {
            agora - t0 > 2.0
        } else {
            self.quadros == 12
        };
        if pronto && !self.pediu {
            self.pediu = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let imagem = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = imagem {
            let mut ppm = format!("P6\n{} {}\n255\n", img.size[0], img.size[1]).into_bytes();
            for p in &img.pixels {
                ppm.extend_from_slice(&[p.r(), p.g(), p.b()]);
            }
            if let Err(erro) = std::fs::write(caminho, ppm) {
                eprintln!("não gravei a captura: {erro}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let casca = Casca::nova(AppExemplo::novo(), AppExemplo::config())?;
    let captura = std::env::var("BANCADA_CAPTURA").ok();
    let cena = std::env::var("BANCADA_CENA").unwrap_or_default();
    if captura.is_none() && cena.is_empty() {
        casca.executar()?;
        return Ok(());
    }
    let largura = std::env::var("BANCADA_LARGURA")
        .ok()
        .and_then(|l| l.parse::<f32>().ok())
        .unwrap_or(1280.0);
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([largura, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Demonstração da bancada",
        opcoes,
        Box::new(move |_cc| {
            Ok(Box::new(Demonstracao {
                casca,
                captura,
                cena,
                quadros: 0,
                ponteiro: None,
                t0: None,
                pediu: false,
            }))
        }),
    )?;
    Ok(())
}
