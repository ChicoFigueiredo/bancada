//! Escopos: de quem é o valor guardado.

use crate::guid::Guid;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Tipo do escopo, gravado em `escopo_tipo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoEscopo {
    /// Do app para o perfil (zoom da UI, tema). `escopo_id` vazio.
    App,
    /// Do perfil, acompanhando o usuário (acessibilidade). `escopo_id` é o próprio perfil.
    Perfil,
    /// De um workspace (`escopo_id` = id durável do workspace).
    Workspace,
    /// De um documento (`escopo_id` = id durável do documento).
    Documento,
    /// De um dispositivo (`escopo_id` = id durável do dispositivo).
    Dispositivo,
}

impl TipoEscopo {
    /// Texto gravado no banco e no JSON.
    #[must_use]
    pub const fn como_texto(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::Perfil => "perfil",
            Self::Workspace => "workspace",
            Self::Documento => "documento",
            Self::Dispositivo => "dispositivo",
        }
    }

    /// Inverso de [`como_texto`](Self::como_texto).
    #[must_use]
    pub fn de_texto(texto: &str) -> Option<Self> {
        Some(match texto {
            "app" => Self::App,
            "perfil" => Self::Perfil,
            "workspace" => Self::Workspace,
            "documento" => Self::Documento,
            "dispositivo" => Self::Dispositivo,
            _ => return None,
        })
    }
}

/// App e perfil: a fronteira que o armazenamento carrega de uma vez.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct EscopoBase {
    /// Identificador estável do app.
    pub app_id: String,
    /// Identificador do perfil interno.
    pub perfil_id: String,
}

impl EscopoBase {
    /// Nova base.
    #[must_use]
    pub fn novo(app_id: impl Into<String>, perfil_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            perfil_id: perfil_id.into(),
        }
    }
}

/// Escopo completo de uma preferência.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Escopo {
    /// Identificador estável do app.
    pub app_id: String,
    /// Identificador do perfil interno.
    pub perfil_id: String,
    /// Tipo do escopo.
    pub tipo: TipoEscopo,
    /// Identidade durável do documento/workspace/dispositivo; vazio em `App`.
    pub escopo_id: String,
}

impl Escopo {
    /// Escopo `App` (app + perfil).
    #[must_use]
    pub fn app(app_id: impl Into<String>, perfil_id: impl Into<String>) -> Self {
        Self {
            app_id: app_id.into(),
            perfil_id: perfil_id.into(),
            tipo: TipoEscopo::App,
            escopo_id: String::new(),
        }
    }

    /// Escopo `Perfil`: acompanha o usuário; `escopo_id` é o perfil.
    #[must_use]
    pub fn perfil(app_id: impl Into<String>, perfil_id: impl Into<String>) -> Self {
        let perfil_id = perfil_id.into();
        Self {
            app_id: app_id.into(),
            escopo_id: perfil_id.clone(),
            perfil_id,
            tipo: TipoEscopo::Perfil,
        }
    }

    fn com(
        tipo: TipoEscopo,
        app_id: impl Into<String>,
        perfil_id: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self {
            app_id: app_id.into(),
            perfil_id: perfil_id.into(),
            tipo,
            escopo_id: id.into(),
        }
    }

    /// Escopo de workspace.
    #[must_use]
    pub fn workspace(
        app_id: impl Into<String>,
        perfil_id: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self::com(TipoEscopo::Workspace, app_id, perfil_id, id)
    }

    /// Escopo de documento.
    #[must_use]
    pub fn documento(
        app_id: impl Into<String>,
        perfil_id: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self::com(TipoEscopo::Documento, app_id, perfil_id, id)
    }

    /// Escopo de dispositivo.
    #[must_use]
    pub fn dispositivo(
        app_id: impl Into<String>,
        perfil_id: impl Into<String>,
        id: impl Into<String>,
    ) -> Self {
        Self::com(TipoEscopo::Dispositivo, app_id, perfil_id, id)
    }

    /// App e perfil deste escopo.
    #[must_use]
    pub fn base(&self) -> EscopoBase {
        EscopoBase::novo(&self.app_id, &self.perfil_id)
    }
}

/// Identidade completa de uma preferência: escopo + GUID do componente + propriedade.
/// É a chave primária da tabela `ui_preferencia`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Chave {
    /// De quem é.
    pub escopo: Escopo,
    /// GUID do componente.
    pub guid: Guid,
    /// Propriedade do componente.
    pub propriedade: String,
}

impl Chave {
    /// Nova chave.
    #[must_use]
    pub fn nova(escopo: Escopo, guid: Guid, propriedade: impl Into<String>) -> Self {
        Self {
            escopo,
            guid,
            propriedade: propriedade.into(),
        }
    }
}

impl fmt::Display for Chave {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}/{}/{}:{}/{}.{}",
            self.escopo.app_id,
            self.escopo.perfil_id,
            self.escopo.tipo.como_texto(),
            self.escopo.escopo_id,
            self.guid,
            self.propriedade
        )
    }
}
