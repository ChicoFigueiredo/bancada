//! Identidade estável dos componentes: GUID fixo ou UUID v5 determinístico.

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

/// GUID de um componente (UUID). Nunca aleatório por execução: ou é uma constante publicada
/// ou sai de [`Guid::v5`] com um namespace de app e um caminho estável.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Guid(Uuid);

/// Namespace raiz do Bancada; o namespace de cada app sai dele por [`Guid::namespace_do_app`].
pub const NAMESPACE_BANCADA: Guid = Guid::de_u128(0x8b0c_6f0e_5d3a_4c1e_9a57_2f61_0d4b_7c93);

/// Texto que não é um GUID.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` não é um GUID válido")]
pub struct ErroDeGuid(pub String);

impl Guid {
    /// GUID de constante (para o registro de constantes fixas).
    #[must_use]
    pub const fn de_u128(valor: u128) -> Self {
        Self(Uuid::from_u128(valor))
    }

    /// UUID v5 de `caminho_estavel` dentro do `namespace` (do app). Mesma entrada, mesmo GUID.
    #[must_use]
    pub fn v5(namespace: &Guid, caminho_estavel: &str) -> Self {
        Self(Uuid::new_v5(&namespace.0, caminho_estavel.as_bytes()))
    }

    /// Namespace de um app: `v5(NAMESPACE_BANCADA, app_id)`.
    #[must_use]
    pub fn namespace_do_app(app_id: &str) -> Self {
        Self::v5(&NAMESPACE_BANCADA, app_id)
    }

    /// Lê o texto canônico (`8-4-4-4-12`).
    ///
    /// # Errors
    /// [`ErroDeGuid`] se o texto não for um UUID.
    pub fn parse(texto: &str) -> Result<Self, ErroDeGuid> {
        Uuid::parse_str(texto)
            .map(Self)
            .map_err(|_| ErroDeGuid(texto.to_owned()))
    }

    /// Os 128 bits.
    #[must_use]
    pub const fn como_u128(&self) -> u128 {
        self.0.as_u128()
    }
}

impl fmt::Display for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0.hyphenated())
    }
}

impl fmt::Debug for Guid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Guid({})", self.0.hyphenated())
    }
}

impl std::str::FromStr for Guid {
    type Err = ErroDeGuid;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}
