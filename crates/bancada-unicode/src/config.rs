//! A configuração do seletor por app e por campo (spec 7.1, "Configuração por app e contexto").

use crate::categoria::Categoria;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Política de memória (recentes, favoritos e frequência). Nunca se grava a consulta digitada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PoliticaHistorico {
    /// Grava recentes, frequência e favoritos.
    #[default]
    Gravar,
    /// Só os favoritos que a pessoa marca; nada de recentes nem de frequência.
    SoFavoritos,
    /// Não grava nada.
    NaoGravar,
}

/// Para onde a escolha vai.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "tipo", content = "id")]
pub enum Destino {
    /// O texto literal, com a sequência preservada, num campo de texto comum.
    #[default]
    TextoLiteral,
    /// Um editor especializado, identificado por um id estável do app (Unicode literal,
    /// operador, snippet CAS ou LaTeX, conforme o editor decidir ao receber o item).
    Editor(String),
    /// A identidade do item, não o texto (menu de seleção de símbolo).
    IdentidadeDoItem,
}

/// Um item que o app cadastra: símbolo ou emoji próprio, com nome e aliases pesquisáveis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemApp {
    /// Identidade estável dentro do provedor.
    pub id: String,
    /// O texto literal de fallback (o que um campo comum recebe).
    pub texto: String,
    /// O nome mostrado e pesquisável.
    pub nome: String,
    /// Sinônimos (pt-BR, en...).
    pub aliases: Vec<String>,
    /// Termos extras de busca.
    pub palavras_chave: Vec<String>,
    /// A aba em que o item aparece; `Símbolos` se `None`.
    pub categoria: Option<Categoria>,
}

impl ItemApp {
    /// Um item com nome e aliases.
    #[must_use]
    pub fn novo(id: &str, texto: &str, nome: &str, aliases: &[&str]) -> Self {
        Self {
            id: id.to_owned(),
            texto: texto.to_owned(),
            nome: nome.to_owned(),
            aliases: aliases.iter().map(|a| (*a).to_owned()).collect(),
            palavras_chave: Vec::new(),
            categoria: None,
        }
    }
}

/// Um provedor de itens do app.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provedor {
    /// Identidade estável.
    pub id: String,
    /// O rótulo humano.
    pub rotulo: String,
    /// Os itens.
    pub itens: Vec<ItemApp>,
}

impl Provedor {
    /// Um provedor com os itens dados.
    #[must_use]
    pub fn novo(id: &str, rotulo: &str, itens: Vec<ItemApp>) -> Self {
        Self {
            id: id.to_owned(),
            rotulo: rotulo.to_owned(),
            itens,
        }
    }
}

/// Configuração do seletor: o app define a padrão e o campo pode ajustar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigSeletor {
    /// O id estável do contexto (`math-derive.editor`, `daag.anotacao`...).
    pub contexto: String,
    /// A aba aberta ao chamar o seletor. Cai na primeira habilitada se estiver desabilitada.
    pub aba_inicial: Categoria,
    /// A ordem das abas. Habilitadas fora da lista vão para o fim, na ordem padrão.
    pub ordem_das_abas: Vec<Categoria>,
    /// Peso de cada categoria no desempate dentro de um degrau da busca (maior primeiro).
    pub peso_por_categoria: BTreeMap<Categoria, i32>,
    /// As categorias que existem neste campo. Vazio significa todas.
    pub categorias_habilitadas: Vec<Categoria>,
    /// Itens do app.
    pub provedores: Vec<Provedor>,
    /// O idioma ativo (`pt-BR`, `en`...): escolhe o nome mostrado.
    pub locale: String,
    /// A política de memória.
    pub historico: PoliticaHistorico,
    /// Para onde a escolha vai.
    pub destino: Destino,
    /// Se o campo aceita formatos invisíveis e marcas combinantes. Sem isto eles aparecem na busca
    /// (com nome, código e amostra), mas não se inserem.
    pub aceita_invisiveis: bool,
    /// Se o seletor esconde os itens que nenhuma fonte carregada desenha (apareceriam como
    /// quadrado ou código hexadecimal). A checagem é do seletor, que conhece as fontes do
    /// `egui::Context`; a busca em si não filtra. Itens do app e invisíveis/combinantes ficam.
    pub so_com_glifo: bool,
}

impl Default for ConfigSeletor {
    fn default() -> Self {
        Self {
            contexto: String::new(),
            aba_inicial: Categoria::Simbolos,
            ordem_das_abas: Categoria::TODAS.to_vec(),
            peso_por_categoria: BTreeMap::new(),
            categorias_habilitadas: Vec::new(),
            provedores: Vec::new(),
            locale: "pt-BR".to_owned(),
            historico: PoliticaHistorico::Gravar,
            destino: Destino::TextoLiteral,
            aceita_invisiveis: false,
            so_com_glifo: false,
        }
    }
}

fn pesos(lista: &[(Categoria, i32)]) -> BTreeMap<Categoria, i32> {
    lista.iter().copied().collect()
}

impl ConfigSeletor {
    /// Math Derive: abre em Matemática; empates favorecem conjuntos, álgebra, operadores,
    /// raízes e letras gregas.
    #[must_use]
    pub fn math() -> Self {
        use Categoria::*;
        Self {
            contexto: "math-derive.editor".to_owned(),
            aba_inicial: Matematica,
            ordem_das_abas: vec![
                Recentes,
                Favoritos,
                Matematica,
                Conjuntos,
                Algebra,
                LetrasGregas,
                Setas,
                Simbolos,
                Moedas,
                Pontuacao,
                Emojis,
                Escritas,
            ],
            peso_por_categoria: pesos(&[
                (Conjuntos, 900),
                (Algebra, 800),
                (Matematica, 700),
                (LetrasGregas, 600),
                (Setas, 300),
                (Simbolos, 100),
                (Moedas, 100),
            ]),
            categorias_habilitadas: vec![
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
            ],
            so_com_glifo: true,
            ..Self::default()
        }
    }

    /// DAAG, campo de anotação: abre em Emojis; empates favorecem emojis e recentes, com os
    /// símbolos matemáticos disponíveis na busca.
    #[must_use]
    pub fn emoji_primeiro() -> Self {
        use Categoria::*;
        Self {
            contexto: "daag.anotacao".to_owned(),
            aba_inicial: Emojis,
            ordem_das_abas: vec![
                Recentes,
                Emojis,
                Favoritos,
                Matematica,
                Conjuntos,
                Algebra,
                LetrasGregas,
                Setas,
                Simbolos,
                Pontuacao,
                Moedas,
                Escritas,
            ],
            peso_por_categoria: pesos(&[
                (Emojis, 1000),
                (Recentes, 900),
                (Matematica, 200),
                (Simbolos, 150),
                (Setas, 100),
            ]),
            categorias_habilitadas: vec![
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
            ],
            // A aba de emojis nunca mostra chip de código nem bandeira em letras soltas.
            so_com_glifo: true,
            ..Self::default()
        }
    }

    /// Texto multilíngue: abre em Escritas; empates favorecem escritas e sinais tipográficos.
    /// Aceita marcas direcionais e formatos invisíveis (bidi correto).
    #[must_use]
    pub fn texto_multilingue() -> Self {
        use Categoria::*;
        Self {
            contexto: "texto.multilingue".to_owned(),
            aba_inicial: Escritas,
            ordem_das_abas: vec![
                Recentes,
                Favoritos,
                Escritas,
                Pontuacao,
                LetrasGregas,
                Simbolos,
                Moedas,
                Setas,
                Matematica,
                Emojis,
                Outras,
            ],
            peso_por_categoria: pesos(&[
                (Escritas, 900),
                (Pontuacao, 800),
                (LetrasGregas, 500),
                (Simbolos, 300),
                (Outras, 200),
            ]),
            categorias_habilitadas: Categoria::TODAS.to_vec(),
            aceita_invisiveis: true,
            ..Self::default()
        }
    }

    /// Se a categoria existe neste campo.
    #[must_use]
    pub fn habilita(&self, c: Categoria) -> bool {
        self.categorias_habilitadas.is_empty() || self.categorias_habilitadas.contains(&c)
    }

    /// As abas visíveis, na ordem configurada, seguidas das habilitadas que ficaram de fora
    /// (menos `Outras`, que só aparece se estiver na ordem).
    #[must_use]
    pub fn abas(&self) -> Vec<Categoria> {
        let mut abas: Vec<Categoria> = self
            .ordem_das_abas
            .iter()
            .copied()
            .filter(|c| self.habilita(*c))
            .collect();
        for c in Categoria::TODAS {
            if c != Categoria::Outras && self.habilita(c) && !abas.contains(&c) {
                abas.push(c);
            }
        }
        abas.dedup();
        abas
    }

    /// A aba a abrir: `aba_inicial` se estiver visível, senão a primeira visível.
    #[must_use]
    pub fn aba_a_abrir(&self) -> Categoria {
        let abas = self.abas();
        if abas.contains(&self.aba_inicial) {
            self.aba_inicial
        } else {
            abas.first().copied().unwrap_or(Categoria::Simbolos)
        }
    }

    /// O peso da categoria (0 se não houver).
    #[must_use]
    pub fn peso(&self, c: Categoria) -> i32 {
        self.peso_por_categoria.get(&c).copied().unwrap_or(0)
    }
}
