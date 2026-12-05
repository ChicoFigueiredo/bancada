//! O item do seletor: um caractere ou sequência (um grafema) do Unicode, ou um recurso do app.

use crate::categoria::{Apresentacao, Categoria};
use crate::escritas::nome_da_escrita;
use serde::{Deserialize, Serialize};

/// De onde vem o item. A inserção de um item `App` depende dos formatos que o campo aceita.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Fonte {
    /// Do índice embutido (UCD, emoji, CLDR).
    Unicode,
    /// Cadastrado por um [`Provedor`](crate::Provedor) do app.
    App {
        /// `id` do provedor.
        provedor: String,
        /// `id` do item dentro do provedor.
        id: String,
    },
}

/// Um item do seletor. O `texto` é um só grafema (UAX #29) para os itens do Unicode.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// O texto a inserir, com os seletores de apresentação que a escolha exige (`❤` ≠ `❤️`).
    pub texto: String,
    /// Os pontos de código de `texto`, na ordem.
    pub codigos: Vec<u32>,
    /// O nome oficial (UCD) ou o nome emoji do Unicode (em inglês).
    pub nome: String,
    /// O nome localizado em português, quando o CLDR ou os dados curados o têm.
    pub nome_pt: Option<String>,
    /// O nome localizado em inglês (CLDR), quando difere do oficial.
    pub nome_en: Option<String>,
    /// A categoria principal.
    pub categoria: Categoria,
    /// Outras abas em que o item também aparece (por exemplo, ∩ em Matemática).
    pub tambem_em: Vec<Categoria>,
    /// O bloco Unicode (em inglês, como no `Blocks.txt`); vazio para sequências emoji e itens do app.
    pub bloco: String,
    /// A escrita (propriedade Script, em inglês): `Hebrew`, `Greek`, `Common`...
    pub escrita: String,
    /// A família emoji (`Grupo/subgrupo` do emoji-test); vazio fora dos emojis.
    pub grupo: String,
    /// Sinônimos, nomes antigos e aliases curados (pt-BR e en).
    pub aliases: Vec<String>,
    /// Palavras-chave do CLDR (pt e en) e termos do app.
    pub palavras_chave: Vec<String>,
    /// Sequência emoji (ou caractere com apresentação emoji padrão).
    pub eh_emoji: bool,
    /// Textual, emoji ou sem distinção.
    pub apresentacao: Apresentacao,
    /// Formato invisível, espaço ou marca combinante: tem representação textual e só se insere
    /// por escolha explícita em contexto que o aceita.
    pub invisivel_ou_combinante: bool,
    /// Só o formato invisível ou espaço.
    pub invisivel: bool,
    /// Só a marca combinante.
    pub combinante: bool,
    /// Do índice ou do app.
    pub fonte: Fonte,
}

impl Item {
    /// O nome para o idioma: o localizado se existir, senão o oficial.
    #[must_use]
    pub fn nome_para(&self, locale: &str) -> &str {
        let local = if locale.to_ascii_lowercase().starts_with("pt") {
            self.nome_pt.as_deref()
        } else {
            self.nome_en.as_deref()
        };
        local.filter(|n| !n.is_empty()).unwrap_or(&self.nome)
    }

    /// Os códigos como `U+2764 U+FE0F`.
    #[must_use]
    pub fn rotulo_codigos(&self) -> String {
        self.codigos
            .iter()
            .map(|c| format!("U+{c:04X}"))
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// O rótulo de origem: o nome da escrita para as Escritas (`Hebraico`), senão o da categoria.
    #[must_use]
    pub fn rotulo(&self, locale: &str) -> String {
        if self.categoria == Categoria::Escritas
            && !matches!(
                self.escrita.as_str(),
                "" | "Common" | "Inherited" | "Unknown"
            )
        {
            return nome_da_escrita(&self.escrita, locale);
        }
        self.categoria.rotulo(locale).to_owned()
    }

    /// A amostra para exibir: o próprio texto, ou uma representação textual para o que não se
    /// vê (`‹U+200D›`) e o círculo pontilhado sob as marcas combinantes (`◌́`).
    #[must_use]
    pub fn amostra(&self) -> String {
        if self.invisivel {
            return format!("\u{2039}{}\u{203A}", self.rotulo_codigos());
        }
        if self.combinante {
            return format!("\u{25CC}{}", self.texto);
        }
        self.texto.clone()
    }

    /// Se é um item do índice Unicode.
    #[must_use]
    pub fn eh_unicode(&self) -> bool {
        self.fonte == Fonte::Unicode
    }
}
