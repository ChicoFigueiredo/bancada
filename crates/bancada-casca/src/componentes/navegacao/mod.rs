//! Navegação e workspace + overlays (§6): componentes de organização do espaço de trabalho.
//!
//! O app é dono do estado; o componente desenha com tokens do Design System e devolve resposta
//! ou evento. Já existem na casca e **não** são redefinidos aqui: paleta de comandos
//! (`crate::paleta`), dock (egui_tiles), abas de documento (`componentes::abas`), árvore com
//! arraste (`componentes::ordem::linha_de_arvore`), popover, seletor Unicode, diálogo de
//! confirmação e janela de ferramentas.
//!
//! | Componente | API |
//! |---|---|
//! | Abas de conteúdo | [`abas_de_conteudo`], [`abas_de_conteudo_com`], [`aba_restaurada`] |
//! | Árvore simples | [`arvore_simples`], [`NoSimples`], [`EstadoDaArvore`], [`EventoDaArvore`] |
//! | Accordion | [`accordion`], [`ModoDoAccordion`] |
//! | Lista de navegação | [`lista_de_navegacao`], [`ItemDeNavegacao`] |
//! | Menu contextual e aninhado | [`menu_contextual`], [`menu_aninhado`], [`mostrar_menu`], [`ItemDeMenu`], [`EstadoDoMenu`] |
//! | Split panes | [`split_panes`], [`OpcoesDoSplit`] |
//! | Inspetor | [`secao_do_inspetor`], [`linha_do_inspetor`], [`par_do_inspetor`] |
//! | Painel flutuante | [`painel_flutuante`], [`EstadoDoPainel`] |
//! | Dica rica | [`dica_rica`] |
//! | Diálogo de progresso | [`dialogo_de_progresso`], [`DialogoDeProgresso`] |
//! | Folha lateral | [`folha_lateral`], [`FolhaLateral`] |

mod abas;
mod accordion;
mod arvore;
mod comum;
mod flutuante;
mod inspetor;
mod lista;
mod menus;
mod sobreposicoes;
mod split;

pub use abas::{OpcoesDeAbas, aba_restaurada, abas_de_conteudo, abas_de_conteudo_com};
pub use accordion::{ModoDoAccordion, accordion};
pub use arvore::{EstadoDaArvore, EventoDaArvore, NoSimples, arvore_simples};
pub use flutuante::{EstadoDoPainel, EventoDoPainel, painel_flutuante};
pub use inspetor::{linha_do_inspetor, par_do_inspetor, secao_do_inspetor};
pub use lista::{ItemDeNavegacao, lista_de_navegacao};
pub use menus::{
    AcaoDeMenu, EstadoDoMenu, ItemDeMenu, menu_aninhado, menu_contextual, mostrar_menu,
};
pub use sobreposicoes::{
    DialogoDeProgresso, EventoDeProgresso, FolhaLateral, LadoDaFolha, Progresso,
    dialogo_de_progresso, dica_rica, folha_lateral,
};
pub use split::{EixoDoSplit, OpcoesDoSplit, split_panes};
