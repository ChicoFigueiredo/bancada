//! Estado e textos comuns dos componentes de dados: a seleção (do app) e os rótulos (do app).

use std::collections::BTreeSet;

/// Quantos itens podem estar selecionados.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModoDeSelecao {
    /// Só navega e ativa (somente leitura).
    Nenhuma,
    /// Um item por vez; a seleção acompanha o cursor.
    #[default]
    Unica,
    /// Lote: caixas, Shift+clique (faixa), Ctrl+clique (alterna), Ctrl+A. As setas só movem o
    /// cursor e o Espaço alterna o item do cursor.
    Multipla,
}

/// A seleção de uma lista, grade ou tabela. Os índices são posições na ordem EXIBIDA: o app
/// limpa a seleção quando muda a ordenação ou o filtro, ou a converte para as suas chaves.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Selecao {
    /// Itens marcados (em ordem crescente).
    pub marcadas: BTreeSet<usize>,
    /// Âncora das faixas (Shift+clique, Shift+setas).
    pub ancora: Option<usize>,
    /// O cursor do teclado (a linha "ativa").
    pub ativa: Option<usize>,
}

impl Selecao {
    /// Seleção vazia.
    #[must_use]
    pub fn nova() -> Self {
        Self::default()
    }

    /// Tira todas as marcas (o cursor fica).
    pub fn limpar(&mut self) {
        self.marcadas.clear();
        self.ancora = None;
    }

    /// O item está marcado?
    #[must_use]
    pub fn contem(&self, i: usize) -> bool {
        self.marcadas.contains(&i)
    }

    /// Quantos itens estão marcados.
    #[must_use]
    pub fn quantidade(&self) -> usize {
        self.marcadas.len()
    }

    /// Marca só `i` (âncora e cursor em `i`).
    pub fn so(&mut self, i: usize) {
        self.marcadas.clear();
        self.marcadas.insert(i);
        self.ancora = Some(i);
        self.ativa = Some(i);
    }

    /// Alterna `i` (âncora e cursor em `i`).
    pub fn alternar(&mut self, i: usize) {
        if !self.marcadas.remove(&i) {
            self.marcadas.insert(i);
        }
        self.ancora = Some(i);
        self.ativa = Some(i);
    }

    /// Marca a faixa entre a âncora e `i` (inclusive), no lugar das marcas atuais.
    pub fn faixa_ate(&mut self, i: usize) {
        let a = self.ancora.unwrap_or(i);
        let (de, ate) = (a.min(i), a.max(i));
        self.marcadas = (de..=ate).collect();
        self.ancora = Some(a);
        self.ativa = Some(i);
    }

    /// Marca os `n` itens (Ctrl+A).
    pub fn selecionar_tudo(&mut self, n: usize) {
        self.marcadas = (0..n).collect();
    }

    /// Descarta marcas fora de `0..n` (depois de o app encolher a lista).
    pub fn ajustar(&mut self, n: usize) {
        self.marcadas.retain(|&i| i < n);
        self.ancora = self.ancora.filter(|&i| i < n);
        self.ativa = self.ativa.filter(|&i| i < n);
    }
}

/// Textos dos componentes de dados. O app entrega os seus (i18n); o padrão é pt-BR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextosDeDados {
    /// Estado vazio ("Nenhum resultado").
    pub vazio: String,
    /// Estado carregando.
    pub carregando: String,
    /// Rótulo do "selecionar tudo" do cabeçalho.
    pub selecionar_tudo: String,
    /// Rótulo da caixa de uma linha.
    pub selecionar_linha: String,
    /// Sufixo acessível do cabeçalho em ordem crescente.
    pub ordem_crescente: String,
    /// Sufixo acessível do cabeçalho em ordem decrescente.
    pub ordem_decrescente: String,
    /// Sufixo acessível do cabeçalho ordenável, sem ordem aplicada.
    pub sem_ordem: String,
    /// Prefixo do rótulo da alça de redimensionar.
    pub redimensionar: String,
    /// Dica do filtro de coluna.
    pub filtrar: String,
    /// "N selecionadas" (use `{n}`).
    pub n_selecionadas: String,
    /// Sem item para prévia.
    pub sem_previa: String,
}

impl Default for TextosDeDados {
    fn default() -> Self {
        Self {
            vazio: "Nenhum resultado".into(),
            carregando: "Carregando…".into(),
            selecionar_tudo: "Selecionar tudo".into(),
            selecionar_linha: "Selecionar linha".into(),
            ordem_crescente: "ordem crescente".into(),
            ordem_decrescente: "ordem decrescente".into(),
            sem_ordem: "sem ordenação".into(),
            redimensionar: "Redimensionar coluna".into(),
            filtrar: "Filtrar".into(),
            n_selecionadas: "{n} selecionadas".into(),
            sem_previa: "Selecione um item para ver a prévia".into(),
        }
    }
}

impl TextosDeDados {
    /// "3 selecionadas".
    #[must_use]
    pub fn selecionadas(&self, n: usize) -> String {
        self.n_selecionadas.replace("{n}", &n.to_string())
    }
}

/// Direção de uma ordenação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DirecaoDeOrdem {
    /// Crescente.
    Crescente,
    /// Decrescente.
    Decrescente,
}

/// A ordenação aplicada: coluna e direção.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ordenacao {
    /// Índice da coluna.
    pub coluna: usize,
    /// Direção.
    pub direcao: DirecaoDeOrdem,
}

impl Ordenacao {
    /// A ordenação que o clique em `coluna` produz: alterna a direção na mesma coluna e começa
    /// crescente numa coluna nova.
    #[must_use]
    pub fn alternada(atual: Option<Self>, coluna: usize) -> Self {
        let direcao = match atual {
            Some(o) if o.coluna == coluna && o.direcao == DirecaoDeOrdem::Crescente => {
                DirecaoDeOrdem::Decrescente
            }
            _ => DirecaoDeOrdem::Crescente,
        };
        Self { coluna, direcao }
    }
}

/// Um nó de árvore numa linha (treegrid) ou uma linha de detalhe (linha expansível).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct NoDaLinha {
    /// Profundidade (recuo na primeira coluna).
    pub nivel: usize,
    /// Tem filhos ou detalhe (mostra o disclosure).
    pub tem_filhos: bool,
    /// Está aberto.
    pub aberto: bool,
    /// É uma linha de detalhe: sem caixa nem seleção; a célula é chamada uma vez, com a coluna
    /// 0 e a largura da linha toda.
    pub detalhe: bool,
}
