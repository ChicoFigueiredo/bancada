//! Pedidos do app à casca, feitos de dentro do desenho só com o `egui::Context`: abrir uma rota,
//! abrir num painel flutuante, executar uma Ação, trocar o Tema. Ficam numa fila no `Context` e
//! a casca os atende no fim do quadro. E o widget de **link de item**, que todo nome usa.

use crate::i18n::Idioma;
use crate::navegacao::{Local, Rota};
use crate::tema::{Densidade, EstiloDeRolagem};
use egui::{Response, Ui};

/// Um pedido à casca.
#[derive(Debug, Clone, PartialEq)]
pub enum Pedido {
    /// Abre a rota num lugar (o centro ou um painel flutuante já aberto).
    Abrir {
        rota: Rota,
        local: Local,
    },
    /// Abre a rota num painel flutuante novo.
    AbrirFlutuante(Rota),
    Voltar(Local),
    Avancar(Local),
    /// Executa uma Ação da lista (do app ou `casca.*`).
    Executar(String),
    /// Abre (ou fecha) o menu de uma Ação com menu ou dividida, sem executá-la.
    AbrirMenu(String),
    Tema(String),
    Densidade(Densidade),
    Escala(f32),
    AbrirPaleta,
    FecharBastidores,
    /// Torna ativa uma aba do Ribbon (por exemplo a contextual que acabou de aparecer).
    AbrirAba(String),
    /// Torna ativa a aba e abre o painel de um grupo que o Ribbon recolheu por falta de largura
    /// (para capturas de tela e testes). Se o grupo não está recolhido nos primeiros quadros
    /// (a medição ainda não rodou ou a janela é larga), o pedido expira sem abrir nada.
    AbrirGrupoRecolhido {
        aba: String,
        grupo: String,
    },
    /// Mostra um painel do dock e o torna a aba ativa da pilha dele.
    MostrarPainel(String),
    /// Maximiza um painel do dock (pelo id dele) ou uma região do app (qualquer outro id, que a
    /// casca desenha com [`crate::AppCasca::desenhar_regiao`]) no centro da janela. O Esc
    /// restaura. Maximizar outro id troca o maximizado.
    Maximizar(String),
    /// Desfaz o maximizado (sem efeito se não há nada maximizado).
    Restaurar,
    /// Troca o idioma dos textos da casca em tempo de execução: refaz os [`Textos`] mantendo os
    /// recursos que o app acrescentou (o mesmo que [`Casca::definir_idioma`]). Os rótulos das
    /// Ações comuns e os textos fixos dos componentes mudam no quadro seguinte.
    ///
    /// [`Textos`]: crate::i18n::Textos
    /// [`Casca::definir_idioma`]: crate::Casca::definir_idioma
    DefinirIdioma(Idioma),
    /// Troca o estilo das barras de rolagem (sólida ou flutuante visível); vale no quadro
    /// seguinte (o mesmo que [`Casca::definir_rolagem`]).
    ///
    /// [`Casca::definir_rolagem`]: crate::Casca::definir_rolagem
    DefinirRolagem(EstiloDeRolagem),
}

fn id_fila() -> egui::Id {
    egui::Id::new("bancada-casca.pedidos")
}

fn id_maximizado() -> egui::Id {
    egui::Id::new("bancada-casca.maximizado")
}

fn id_local() -> egui::Id {
    egui::Id::new("bancada-casca.local-atual")
}

/// Põe um pedido na fila.
pub fn pedir(ctx: &egui::Context, pedido: Pedido) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<Pedido>>(id_fila())
            .push(pedido);
    });
    ctx.request_repaint();
}

/// Abre a rota no centro.
pub fn abrir(ctx: &egui::Context, rota: impl Into<Rota>) {
    pedir(
        ctx,
        Pedido::Abrir {
            rota: rota.into(),
            local: Local::Centro,
        },
    );
}

/// Abre a rota num painel flutuante novo.
pub fn abrir_flutuante(ctx: &egui::Context, rota: impl Into<Rota>) {
    pedir(ctx, Pedido::AbrirFlutuante(rota.into()));
}

/// Abre o painel de um grupo recolhido do Ribbon (ver [`Pedido::AbrirGrupoRecolhido`]).
pub fn abrir_grupo_recolhido(
    ctx: &egui::Context,
    aba: impl Into<String>,
    grupo: impl Into<String>,
) {
    pedir(
        ctx,
        Pedido::AbrirGrupoRecolhido {
            aba: aba.into(),
            grupo: grupo.into(),
        },
    );
}

/// Mostra o painel do dock (por id) e o torna a aba ativa da pilha dele.
pub fn mostrar_painel(ctx: &egui::Context, id: impl Into<String>) {
    pedir(ctx, Pedido::MostrarPainel(id.into()));
}

/// Maximiza um painel do dock ou uma região do app no centro da janela (ver
/// [`Pedido::Maximizar`]).
pub fn maximizar(ctx: &egui::Context, id: impl Into<String>) {
    pedir(ctx, Pedido::Maximizar(id.into()));
}

/// Restaura o que está maximizado.
pub fn restaurar(ctx: &egui::Context) {
    pedir(ctx, Pedido::Restaurar);
}

/// O id do painel ou da região maximizada neste quadro, se há.
pub fn maximizado(ctx: &egui::Context) -> Option<String> {
    ctx.data(|d| d.get_temp::<Option<String>>(id_maximizado()))
        .flatten()
}

pub(crate) fn publicar_maximizado(ctx: &egui::Context, id: Option<&str>) {
    let valor = id.map(str::to_owned);
    ctx.data_mut(|d| d.insert_temp(id_maximizado(), valor));
}

/// Troca o idioma dos textos da casca (ver [`Pedido::DefinirIdioma`]).
pub fn definir_idioma(ctx: &egui::Context, idioma: Idioma) {
    pedir(ctx, Pedido::DefinirIdioma(idioma));
}

/// Troca o estilo das barras de rolagem (ver [`Pedido::DefinirRolagem`]).
pub fn definir_rolagem(ctx: &egui::Context, rolagem: EstiloDeRolagem) {
    pedir(ctx, Pedido::DefinirRolagem(rolagem));
}

/// Executa uma Ação da lista única.
pub fn executar(ctx: &egui::Context, id: impl Into<String>) {
    pedir(ctx, Pedido::Executar(id.into()));
}

/// Tira todos os pedidos da fila (a casca chama no fim do quadro).
pub fn drenar(ctx: &egui::Context) -> Vec<Pedido> {
    ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Vec<Pedido>>(id_fila())))
}

/// Em que lugar a página sendo desenhada está (a casca define antes de chamar o app).
pub fn local_atual(ctx: &egui::Context) -> Local {
    ctx.data(|d| d.get_temp::<Local>(id_local()))
        .unwrap_or(Local::Centro)
}

pub(crate) fn definir_local(ctx: &egui::Context, local: Local) {
    ctx.data_mut(|d| d.insert_temp(id_local(), local));
}

/// O que um clique num link pede, dado o lugar onde o link está e se o Ctrl estava apertado.
/// Clique normal abre no mesmo lugar (no centro, ou no próprio painel flutuante, para navegar
/// nele em paralelo); Ctrl+clique (ou clique do meio) abre num painel flutuante novo.
pub fn pedido_do_clique(rota: Rota, local: Local, ctrl: bool) -> Pedido {
    if ctrl {
        Pedido::AbrirFlutuante(rota)
    } else {
        Pedido::Abrir { rota, local }
    }
}

/// Link de item: o nome de uma entidade, clicável. Clique abre a página; Ctrl+clique (ou o
/// botão do meio) abre num painel flutuante. Use em qualquer lugar: tabela, cabeçalho, dock.
pub fn link_item(
    ui: &mut Ui,
    rotulo: impl Into<egui::WidgetText>,
    rota: impl Into<Rota>,
) -> Response {
    let rota = rota.into();
    let resposta = ui
        .add(egui::Link::new(rotulo))
        .on_hover_text(rota.to_string());
    let ctrl = ui.input(|i| i.modifiers.command);
    if resposta.clicked() {
        let local = local_atual(ui.ctx());
        pedir(ui.ctx(), pedido_do_clique(rota, local, ctrl));
    } else if resposta.middle_clicked() {
        pedir(ui.ctx(), Pedido::AbrirFlutuante(rota));
    }
    resposta
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn clique_abre_no_lugar_e_ctrl_clique_abre_flutuante() {
        let r = Rota::nova("fornecedor:energia");
        assert_eq!(
            pedido_do_clique(r.clone(), Local::Centro, false),
            Pedido::Abrir {
                rota: r.clone(),
                local: Local::Centro
            }
        );
        assert_eq!(
            pedido_do_clique(r.clone(), Local::Flutuante(3), false),
            Pedido::Abrir {
                rota: r.clone(),
                local: Local::Flutuante(3)
            }
        );
        assert_eq!(
            pedido_do_clique(r.clone(), Local::Centro, true),
            Pedido::AbrirFlutuante(r)
        );
    }

    #[test]
    fn fila_de_pedidos_no_contexto() {
        let ctx = egui::Context::default();
        abrir(&ctx, "a");
        executar(&ctx, "x");
        let p = drenar(&ctx);
        assert_eq!(p.len(), 2);
        assert!(drenar(&ctx).is_empty());
    }
}
