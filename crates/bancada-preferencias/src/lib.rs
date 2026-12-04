//! Preferências tipadas por GUID (seção 8 da especificação do design system).
//!
//! - **Núcleo puro** (sem E/S, compila em `wasm32`): [`Guid`], [`Escopo`], [`Declaracao`],
//!   [`RegistroDePreferencias`], [`Preferencias`] (store em memória com revisão e CAS),
//!   [`Snapshot`] (JSON portátil), [`MapaDeLegado`], [`Debounce`].
//! - **Contrato de backend**: [`Armazenamento`] e [`Persistente`].
//! - **Backends**: SQLite (`feature = "sqlite"`, fora do wasm; sobre o `bancada-armazem`) e
//!   IndexedDB (`wasm32`).

mod armazenamento;
pub mod casca;
mod declaracao;
mod escopo;
mod guid;
mod legado;
mod persistente;
mod registro;
mod relogio;
mod snapshot;
mod store;

#[cfg(target_arch = "wasm32")]
mod indexeddb;
#[cfg(all(feature = "sqlite", not(target_arch = "wasm32")))]
mod sqlite;

#[cfg(not(target_arch = "wasm32"))]
pub use armazenamento::bloquear;
pub use armazenamento::{
    Armazenamento, ArmazenamentoEmMemoria, Desfecho, ErroDeArmazenamento, Falhas, Gravacao,
    Leitura, Registro, TipoDeFalha,
};
pub use declaracao::{Declaracao, MotivoDeRecusa, OrigemDoValor, Resolvido, sem_migracao};
pub use escopo::{Chave, Escopo, EscopoBase, TipoEscopo};
pub use guid::{ErroDeGuid, Guid, NAMESPACE_BANCADA};
pub use legado::{ErroDeLegado, MapaDeLegado, RegraDeLegado, RelatorioDeLegado, ResultadoDeLegado};
pub use persistente::{
    Aviso, ErroDoPersistente, EstadoDePersistencia, OfertaDeRecuperacao, Persistente,
    PoliticaDeConflito, RelatorioDeDescarga,
};
pub use registro::{Descritor, ErroDeRegistro, RegistroDePreferencias};
pub use relogio::{
    ATRASO_MAXIMO_MS, ATRASO_MINIMO_MS, ATRASO_PADRAO_MS, Debounce, ESPERA_MAXIMA_MS,
    PoliticaDeDebounce, Relogio, RelogioDoSistema, RelogioManual,
};
pub use snapshot::{
    ConflitoDeImportacao, ErroDeSnapshot, EscolhaDeConflito, EscolhaDeConflitos, FORMATO_ATUAL,
    ItemPlanejado, ItemSnapshot, OpcoesDeImportacao, PlanoDeImportacao, Recusa,
    RelatorioDeImportacao, Snapshot,
};
pub use store::{AlvoDeReset, ErroDeGravacao, Preferencias};

#[cfg(target_arch = "wasm32")]
pub use indexeddb::ArmazenamentoIndexedDb;
#[cfg(all(feature = "sqlite", not(target_arch = "wasm32")))]
pub use sqlite::{
    ArmazenamentoSqlite, ConfigSqlite, ESCADA_UI_PREFERENCIA, MIGRACAO_UI_PREFERENCIA,
    SQL_UI_PREFERENCIA,
};
