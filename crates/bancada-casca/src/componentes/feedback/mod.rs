//! Inventário §6 do Design System, família **Feedback**: o que o app diz sobre o que está
//! acontecendo. (Toast e centro de notificações já existem em [`crate::notificacoes`]; selos e
//! faixas de Tom em [`crate::tema::tons`].)
//!
//! | Módulo | O que traz |
//! |---|---|
//! | [`estado`] | [`EstadoDeFeedback`], [`indicador_de_estado`], [`badge`], [`texto_da_contagem`], [`erro_inline`] |
//! | [`banner`] | [`Banner`], [`EventoDeBanner`] |
//! | [`progresso`] | [`carregando`], [`skeleton_bloco`], [`skeleton_linhas`], [`Progresso`], [`EventoDeProgresso`] |
//! | [`bloco`] | [`BlocoDeEstado`] (vazio, offline, permissão negada, reconexão), [`EventoDeBloco`] |
//! | [`comum`] | [`anunciar`] (região ao vivo), [`movimento_reduzido`], [`definir_movimento_reduzido`] |
//!
//! Regras comuns: pinta só com [`EstiloDs`](super::estilo::EstiloDs); a cor nunca é o único sinal
//! (todo estado leva texto, e ícone quando a família de ícones está pronta); rótulos vêm do
//! chamador (i18n); o app é dono do estado e da contagem regressiva.

pub mod banner;
pub mod bloco;
pub mod comum;
pub mod estado;
pub mod progresso;

pub use banner::{Banner, EventoDeBanner};
pub use bloco::{BlocoDeEstado, EventoDeBloco};
pub use comum::{Urgencia, anunciar, definir_movimento_reduzido, movimento_reduzido};
pub use estado::{
    EstadoDeFeedback, TomDoBadge, badge, erro_inline, indicador_de_estado, texto_da_contagem,
};
pub use progresso::{EventoDeProgresso, Progresso, carregando, skeleton_bloco, skeleton_linhas};
