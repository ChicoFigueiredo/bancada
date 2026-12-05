//! Ações (spec §6, linha "Ações"): botões, alternância, botão dividido, botão de menu, grupo
//! segmentado e barra contextual. O app é dono do estado; o componente desenha e devolve a
//! [`egui::Response`] (ou um evento). Tudo é pintado só com os tokens `button-*`, `segmented-*` e
//! `contextbar-bg` do Tema, via [`EstiloDs`](super::estilo::EstiloDs).
//!
//! | Componente | O que traz |
//! |---|---|
//! | [`botao`] | [`Botao`] (primário, secundário, quieto, destrutivo; texto + ícone; ocupado; desabilitado com motivo; ação padrão), [`botao_icone`], [`alternancia`], [`item_de_menu`] |
//! | [`menus`] | [`botao_dividido`], [`botao_dividido_com`], [`EventoDividido`], [`botao_de_menu`] |
//! | [`segmentado`] | [`grupo_segmentado`], [`grupo_segmentado_com_id`] |
//! | [`contextual`] | [`barra_contextual`], [`TextosDaBarra`], [`RespostaDaBarra`] |

pub mod botao;
pub mod contextual;
pub mod menus;
pub mod segmentado;

pub use botao::{Botao, Variante, alternancia, botao_icone, item_de_menu, item_de_menu_destrutivo};
pub use contextual::{RespostaDaBarra, TextosDaBarra, barra_contextual};
pub use menus::{EventoDividido, botao_de_menu, botao_dividido, botao_dividido_com};
pub use segmentado::{grupo_segmentado, grupo_segmentado_com_id};
