//! Registro de declarações: erro em duplicidade de GUID + propriedade.

use crate::declaracao::{Declaracao, MotivoDeRecusa, para_json};
use crate::guid::Guid;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

type Normalizador = dyn Fn(u32, &Value) -> Result<Value, MotivoDeRecusa> + Send + Sync;

/// Duplicidade no manifesto.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("preferência duplicada no registro: {guid} / {propriedade}")]
pub struct ErroDeRegistro {
    /// GUID duplicado.
    pub guid: Guid,
    /// Propriedade duplicada.
    pub propriedade: String,
}

/// A declaração sem o tipo: o que importação, migração e reset precisam saber.
#[derive(Clone)]
pub struct Descritor {
    /// GUID do componente.
    pub guid: Guid,
    /// Propriedade.
    pub propriedade: &'static str,
    /// Versão atual do valor.
    pub versao: u32,
    /// GUIDs antigos do componente.
    pub guids_anteriores: &'static [Guid],
    normalizar: Arc<Normalizador>,
}

impl fmt::Debug for Descritor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Descritor")
            .field("guid", &self.guid)
            .field("propriedade", &self.propriedade)
            .field("versao", &self.versao)
            .finish_non_exhaustive()
    }
}

impl Descritor {
    /// Migra, tipa, valida e devolve o JSON na versão atual (canônico).
    ///
    /// # Errors
    /// [`MotivoDeRecusa`] se o valor não for aproveitável.
    pub fn normalizar(&self, versao: u32, valor: &Value) -> Result<Value, MotivoDeRecusa> {
        (self.normalizar)(versao, valor)
    }
}

/// Todas as declarações de um app (casca + componentes). Recusa GUID + propriedade repetidos.
#[derive(Debug, Clone, Default)]
pub struct RegistroDePreferencias {
    descritores: BTreeMap<(Guid, String), Descritor>,
}

impl RegistroDePreferencias {
    /// Registro vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    /// Registra uma declaração.
    ///
    /// # Errors
    /// [`ErroDeRegistro`] se o par GUID + propriedade já estiver registrado.
    pub fn registrar<T>(&mut self, declaracao: &Declaracao<T>) -> Result<(), ErroDeRegistro>
    where
        T: Serialize + DeserializeOwned + 'static,
    {
        let chave = (declaracao.guid, declaracao.propriedade.to_owned());
        if self.descritores.contains_key(&chave) {
            return Err(ErroDeRegistro {
                guid: declaracao.guid,
                propriedade: chave.1,
            });
        }
        let decl = *declaracao;
        let normalizar: Arc<Normalizador> = Arc::new(move |versao, valor| {
            let (tipado, _) = decl.conferir(versao, valor)?;
            para_json(&tipado).ok_or(MotivoDeRecusa::TipoIncompativel)
        });
        self.descritores.insert(
            chave,
            Descritor {
                guid: declaracao.guid,
                propriedade: declaracao.propriedade,
                versao: declaracao.versao,
                guids_anteriores: declaracao.guids_anteriores,
                normalizar,
            },
        );
        Ok(())
    }

    /// O descritor de um par, se registrado.
    #[must_use]
    pub fn descritor(&self, guid: &Guid, propriedade: &str) -> Option<&Descritor> {
        self.descritores.get(&(*guid, propriedade.to_owned()))
    }

    /// Todos os descritores, em ordem de GUID e propriedade.
    pub fn descritores(&self) -> impl Iterator<Item = &Descritor> {
        self.descritores.values()
    }

    /// Quantidade de declarações.
    #[must_use]
    pub fn len(&self) -> usize {
        self.descritores.len()
    }

    /// Sem declarações?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.descritores.is_empty()
    }
}
