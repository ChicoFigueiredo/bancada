//! Demonstração da casca com dados fictícios e genéricos:
//! `cargo run -p bancada-casca --example demonstracao`.
//!
//! Experimente: Alt (KeyTips), Ctrl+K (Paleta), Ctrl+F1 (recolher o Ribbon), Ctrl+/ (Mapa de
//! atalhos), Alt+←/→ e os botões laterais do mouse (histórico), Ctrl+clique num nome (painel
//! flutuante) e "Destacar em janela" no cabeçalho do painel flutuante. O estilo do menu lateral
//! (Plano, Acordeão, Submenus) troca pelas Ações "Menu …" da aba Exibir.
//!
//! Para conferência visual sem mexer na janela: `BANCADA_CAPTURA=/caminho/tela.ppm` grava uma
//! captura (PNG, ou PPM se a extensão for `.ppm`) depois de alguns quadros e fecha. `BANCADA_CENA` escolhe o que mostrar:
//! `paleta`, `keytips`, `menu`, `destacado`, `simples`, `recolhido`, `bastidores`, `flutuante`, `escuro`,
//! `grupo` (painel de um grupo recolhido), `acordeao` e `submenus` (estilos do menu lateral; o
//! grupo Documentos tem três níveis e o Ajuda é recolhível), `notificacoes` e `notificacoes-longa`.
//! `BANCADA_LARGURA=<pontos>` define a largura inicial da janela (para ver a redução do
//! Ribbon: 1280, 1000, 800, 600); `BANCADA_ALTURA` faz o mesmo com a altura. O mecanismo é o
//! módulo público `bancada_casca::captura` (veja "Capturas de referência" no README).
//! A Ação "Notificar" (aba Início) dispara Notificações de vários Tons e Assuntos; as Ações de
//! Âncora e Expiração das Notificações ficam no mesmo grupo.

#[path = "../tests/comum/app_exemplo.rs"]
mod app_exemplo;

use app_exemplo::AppExemplo;
use bancada_casca::captura::{OpcoesDeCaptura, executar_com_captura, fixar_ponteiro};
use bancada_casca::{Casca, EstiloMenu, Local, ModoRibbon, Pedido, egui, pedir};

struct Demonstracao;

impl Demonstracao {
    fn preparar_cena(casca: &mut Casca<AppExemplo>, ctx: &egui::Context, cena: &str) {
        let e = &mut casca.estado;
        match cena {
            "paleta" => {
                e.paleta.abrir();
                e.paleta.busca = "pro".into();
            }
            "keytips" => casca.mostrar_keytips(),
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
                casca.app.selecionado = Some("jardim".into());
            }
            "acordeao" => {
                casca.definir_estilo_menu(EstiloMenu::Acordeao);
                pedir(
                    ctx,
                    Pedido::Abrir {
                        rota: "docs:recebidos:fiscais".into(),
                        local: Local::Centro,
                    },
                );
            }
            "submenus" => {
                casca.definir_estilo_menu(EstiloMenu::Submenus);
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
                e.ribbon.aba_ativa = Some(bancada_casca::ids::ABA_INICIO.into());
                fixar_ponteiro(ctx, egui::pos2(243.0, 92.0));
                if cena == "dica-escuro" {
                    casca.definir_aparencia(Some("noite"), None, None);
                }
            }
            "dica-desabilitada" => {
                // "Enviar ao servidor" fica desabilitada, com o motivo na dica.
                e.ribbon.aba_ativa = Some("triagem".into());
                fixar_ponteiro(ctx, egui::pos2(203.0, 92.0));
            }
            "dica-erro" => {
                // A Chave "Origem" em Erro.
                e.ribbon.aba_ativa = Some("estados".into());
                fixar_ponteiro(ctx, egui::pos2(233.0, 92.0));
            }
            "lancador" | "lancador-escuro" => {
                e.ribbon.aba_ativa = Some(bancada_casca::ids::ABA_INICIO.into());
                if cena == "lancador-escuro" {
                    casca.definir_aparencia(Some("noite"), None, None);
                }
                // Com BANCADA_X e BANCADA_Y o ponteiro repousa sobre o lançador.
            }
            "estados" => {
                casca.app.italico = false;
                e.ribbon.aba_ativa = Some("estados".into());
            }
            "estados-escuro" => {
                e.ribbon.aba_ativa = Some("estados".into());
                casca.definir_aparencia(Some("noite"), None, None);
            }
            "estados-menu" => {
                e.ribbon.aba_ativa = Some("estados".into());
                pedir(ctx, Pedido::AbrirMenu("estado.salvar".into()));
            }
            _ if cena.starts_with("tema:") || cena == "escuro" => {
                let id = cena.strip_prefix("tema:").unwrap_or("noite");
                casca.definir_aparencia(Some(id), None, None);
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let casca = Casca::nova(AppExemplo::novo(), AppExemplo::config())?;
    let Some(opcoes) = OpcoesDeCaptura::do_ambiente() else {
        casca.executar()?;
        return Ok(());
    };
    executar_com_captura(casca, opcoes, Demonstracao::preparar_cena)?;
    Ok(())
}
