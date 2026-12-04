//! As abas do seletor e a forma de apresentação de um item.

use serde::{Deserialize, Serialize};

/// Categoria (aba) do seletor. As doze primeiras são as padrão da especificação (7.1); `Outras`
/// guarda o que não cabe nelas (marcas combinantes sem escrita, formatos invisíveis, separadores).
///
/// `Recentes` e `Favoritos` são abas virtuais: nenhum item do índice as tem como categoria; elas
/// listam o que a [`Memoria`](crate::Memoria) guardou.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Categoria {
    Recentes,
    Favoritos,
    Emojis,
    Matematica,
    Conjuntos,
    Algebra,
    LetrasGregas,
    Escritas,
    Pontuacao,
    Moedas,
    Setas,
    Simbolos,
    Outras,
}

impl Categoria {
    /// Todas as categorias, na ordem padrão das abas.
    pub const TODAS: [Categoria; 13] = [
        Categoria::Recentes,
        Categoria::Favoritos,
        Categoria::Emojis,
        Categoria::Matematica,
        Categoria::Conjuntos,
        Categoria::Algebra,
        Categoria::LetrasGregas,
        Categoria::Escritas,
        Categoria::Pontuacao,
        Categoria::Moedas,
        Categoria::Setas,
        Categoria::Simbolos,
        Categoria::Outras,
    ];

    /// O identificador estável (o mesmo do serde e do arquivo de dados).
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Categoria::Recentes => "recentes",
            Categoria::Favoritos => "favoritos",
            Categoria::Emojis => "emojis",
            Categoria::Matematica => "matematica",
            Categoria::Conjuntos => "conjuntos",
            Categoria::Algebra => "algebra",
            Categoria::LetrasGregas => "letras_gregas",
            Categoria::Escritas => "escritas",
            Categoria::Pontuacao => "pontuacao",
            Categoria::Moedas => "moedas",
            Categoria::Setas => "setas",
            Categoria::Simbolos => "simbolos",
            Categoria::Outras => "outras",
        }
    }

    /// Lê o identificador estável.
    #[must_use]
    pub fn de_id(id: &str) -> Option<Self> {
        Self::TODAS.into_iter().find(|c| c.id() == id)
    }

    /// Se é uma aba virtual (sem itens próprios no índice).
    #[must_use]
    pub fn eh_virtual(self) -> bool {
        matches!(self, Categoria::Recentes | Categoria::Favoritos)
    }

    /// O rótulo no idioma (`pt...` ou qualquer outro, que cai no inglês).
    #[must_use]
    pub fn rotulo(self, locale: &str) -> &'static str {
        let pt = locale.to_ascii_lowercase().starts_with("pt");
        match (self, pt) {
            (Categoria::Recentes, true) => "Recentes",
            (Categoria::Recentes, false) => "Recent",
            (Categoria::Favoritos, true) => "Favoritos",
            (Categoria::Favoritos, false) => "Favorites",
            (Categoria::Emojis, _) => "Emojis",
            (Categoria::Matematica, true) => "Matemática",
            (Categoria::Matematica, false) => "Math",
            (Categoria::Conjuntos, true) => "Conjuntos",
            (Categoria::Conjuntos, false) => "Sets",
            (Categoria::Algebra, true) => "Álgebra",
            (Categoria::Algebra, false) => "Algebra",
            (Categoria::LetrasGregas, true) => "Letras gregas",
            (Categoria::LetrasGregas, false) => "Greek letters",
            (Categoria::Escritas, true) => "Escritas",
            (Categoria::Escritas, false) => "Scripts",
            (Categoria::Pontuacao, true) => "Pontuação",
            (Categoria::Pontuacao, false) => "Punctuation",
            (Categoria::Moedas, true) => "Moedas",
            (Categoria::Moedas, false) => "Currency",
            (Categoria::Setas, true) => "Setas",
            (Categoria::Setas, false) => "Arrows",
            (Categoria::Simbolos, true) => "Símbolos",
            (Categoria::Simbolos, false) => "Symbols",
            (Categoria::Outras, true) => "Outras",
            (Categoria::Outras, false) => "Other",
        }
    }
}

/// Como o item aparece: só texto, só emoji, ou sem versão alternativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Apresentacao {
    /// O caractere tem versão emoji e este item é a textual (sem seletor de variação).
    Texto,
    /// Sequência emoji completa (com FE0F, ZWJ, bandeira ou tom de pele).
    Emoji,
    /// Sem versão emoji: nada a distinguir.
    Neutra,
}

impl Apresentacao {
    /// Rótulo curto, para distinguir ❤ de ❤️.
    #[must_use]
    pub fn rotulo(self, locale: &str) -> &'static str {
        let pt = locale.to_ascii_lowercase().starts_with("pt");
        match (self, pt) {
            (Apresentacao::Texto, true) => "texto",
            (Apresentacao::Texto, false) => "text",
            (Apresentacao::Emoji, true) => "emoji",
            (Apresentacao::Emoji, false) => "emoji",
            (Apresentacao::Neutra, _) => "",
        }
    }
}
