//! Recentes, favoritos e frequência de uso, conforme a política configurada.
//!
//! A memória guarda só o texto dos itens escolhidos. Nunca guarda a consulta digitada nem
//! conteúdo de trabalho do campo.

use crate::config::PoliticaHistorico;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// O máximo de itens em Recentes.
pub const LIMITE_RECENTES: usize = 48;

/// Memória de uso do seletor, serializável para o app guardar onde quiser.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Memoria {
    recentes: Vec<String>,
    favoritos: Vec<String>,
    uso: BTreeMap<String, u32>,
}

impl Memoria {
    /// Memória vazia.
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }

    /// Registra a escolha de `texto` se a política deixar (`Gravar`). Devolve se gravou.
    pub fn registrar_uso(&mut self, texto: &str, politica: PoliticaHistorico) -> bool {
        if politica != PoliticaHistorico::Gravar || texto.is_empty() {
            return false;
        }
        self.recentes.retain(|t| t != texto);
        self.recentes.insert(0, texto.to_owned());
        self.recentes.truncate(LIMITE_RECENTES);
        let n = self.uso.entry(texto.to_owned()).or_insert(0);
        *n = n.saturating_add(1);
        true
    }

    /// Marca ou desmarca um favorito, se a política deixar (`Gravar` ou `SoFavoritos`).
    /// Devolve o novo estado (`Some(true)` favorito) ou `None` se a política não deixou.
    pub fn alternar_favorito(&mut self, texto: &str, politica: PoliticaHistorico) -> Option<bool> {
        if politica == PoliticaHistorico::NaoGravar || texto.is_empty() {
            return None;
        }
        if let Some(p) = self.favoritos.iter().position(|t| t == texto) {
            self.favoritos.remove(p);
            Some(false)
        } else {
            self.favoritos.push(texto.to_owned());
            Some(true)
        }
    }

    /// Esquece tudo: recentes, favoritos e frequência.
    pub fn limpar(&mut self) {
        *self = Self::default();
    }

    /// Esquece só os recentes e a frequência, mantendo os favoritos.
    pub fn limpar_recentes(&mut self) {
        self.recentes.clear();
        self.uso.clear();
    }

    /// Os recentes, do mais novo ao mais antigo.
    #[must_use]
    pub fn recentes(&self) -> &[String] {
        &self.recentes
    }

    /// Os favoritos, na ordem em que foram marcados.
    #[must_use]
    pub fn favoritos(&self) -> &[String] {
        &self.favoritos
    }

    /// Se `texto` é favorito.
    #[must_use]
    pub fn eh_favorito(&self, texto: &str) -> bool {
        self.favoritos.iter().any(|t| t == texto)
    }

    /// Quantas vezes `texto` foi escolhido.
    #[must_use]
    pub fn uso(&self, texto: &str) -> u32 {
        self.uso.get(texto).copied().unwrap_or(0)
    }

    /// A posição em Recentes (0 é o mais novo).
    #[must_use]
    pub fn posicao_recente(&self, texto: &str) -> Option<usize> {
        self.recentes.iter().position(|t| t == texto)
    }

    /// Se não há nada guardado.
    #[must_use]
    pub fn vazia(&self) -> bool {
        self.recentes.is_empty() && self.favoritos.is_empty() && self.uso.is_empty()
    }
}
