//! Inventário §6 — família **Seleção e sequência**: escolher entre opções e andar numa sequência.
//!
//! O app é dono do estado (`&mut`); o componente desenha, trata o teclado e devolve eventos.
//! Todas as opções têm **identidade estável** ([`Opcao::id`], genérica sobre `Id: Clone +
//! PartialEq + Hash`, p. ex. um GUID): o valor guardado é o `id`, nunca a posição nem o rótulo.
//! Se o valor guardado deixa de existir nas opções, o componente **não some com ele**: mostra o
//! rótulo persistido (o que o app guardou) marcado como "removida" (`color-warning` + texto, não só
//! cor), devolve [`EventoSelecao::Removida`] uma vez e **não sobrescreve o valor** até uma escolha
//! explícita do usuário.
//!
//! | Componente | O que traz |
//! |---|---|
//! | [`Select`] | lista fechada em popup |
//! | [`Combobox`] | campo editável que filtra; Enter aceita; valor livre opcional |
//! | [`MultiSelect`] | chips removíveis e lista com caixas de seleção |
//! | [`Autocomplete`] | sugestões do app e estado `carregando`; consulta com debounce |
//! | [`Listbox`] | lista inline, simples ou múltipla, com seleção por teclado e busca por digitação |
//! | [`ChipDeFiltro`] | chip alternável e removível |
//! | [`ToggleDeGrupo`] | grupo de botões de alternância múltipla |
//! | [`EscolhaDeDispositivo`] | dispositivos com ícone, "indisponível" e "atual" |
//! | [`Stepper`] | assistente de etapas (concluída, atual, futura, erro) |
//! | [`Paginacao`] | anterior/próxima, números com reticências, tamanho de página |
//!
//! A busca por digitação (listbox, select, multi-select) e a consulta do autocomplete usam o
//! debounce do Design System (`interacao.busca_debounce_ms`).

/// Opções comuns dos campos da família (rótulo, ajuda, erro, desabilitado com motivo...).
#[derive(Debug, Clone)]
pub(crate) struct Comuns<'a> {
    pub rotulo: &'a str,
    pub rotulo_visivel: bool,
    pub placeholder: Option<&'a str>,
    pub ajuda: Option<&'a str>,
    pub erro: Option<&'a str>,
    pub desabilitado: Option<&'a str>,
    pub somente_leitura: bool,
    pub largura: Option<f32>,
    pub linhas: usize,
    pub limpavel: bool,
    pub textos: &'a TextosSelecao,
}

impl Default for Comuns<'_> {
    fn default() -> Self {
        Self {
            rotulo: "",
            rotulo_visivel: true,
            placeholder: None,
            ajuda: None,
            erro: None,
            desabilitado: None,
            somente_leitura: false,
            largura: None,
            linhas: 8,
            limpavel: false,
            textos: TextosSelecao::padrao(),
        }
    }
}

/// Gera os métodos de construção das opções comuns (campo `c: Comuns`).
macro_rules! metodos_comuns {
    () => {
        /// Rótulo persistente do campo (sempre visível acima dele; também o nome acessível).
        #[must_use]
        pub fn rotulo(mut self, rotulo: &'a str) -> Self {
            self.c.rotulo = rotulo;
            self
        }
        /// Esconde o rótulo na tela, mantendo-o como nome acessível (para linhas de ferramentas).
        #[must_use]
        pub fn rotulo_oculto(mut self) -> Self {
            self.c.rotulo_visivel = false;
            self
        }
        /// Texto do campo vazio.
        #[must_use]
        pub fn placeholder(mut self, texto: &'a str) -> Self {
            self.c.placeholder = Some(texto);
            self
        }
        /// Ajuda sob o campo.
        #[must_use]
        pub fn ajuda(mut self, texto: &'a str) -> Self {
            self.c.ajuda = Some(texto);
            self
        }
        /// Estado de erro, com a mensagem sob o campo.
        #[must_use]
        pub fn erro(mut self, mensagem: &'a str) -> Self {
            self.c.erro = Some(mensagem);
            self
        }
        /// Desabilita o campo, com o motivo (dica ao pairar).
        #[must_use]
        pub fn desabilitado(mut self, motivo: &'a str) -> Self {
            self.c.desabilitado = Some(motivo);
            self
        }
        /// Somente leitura: foca e copia, não altera.
        #[must_use]
        pub fn somente_leitura(mut self, sim: bool) -> Self {
            self.c.somente_leitura = sim;
            self
        }
        /// Largura do campo (padrão: proporcional à altura do controle).
        #[must_use]
        pub fn largura(mut self, largura: f32) -> Self {
            self.c.largura = Some(largura);
            self
        }
        /// Máximo de linhas visíveis no popup antes de rolar.
        #[must_use]
        pub fn linhas_visiveis(mut self, linhas: usize) -> Self {
            self.c.linhas = linhas.max(1);
            self
        }
        /// Textos fixos (tradução).
        #[must_use]
        pub fn textos(mut self, textos: &'a $crate::componentes::selecao::TextosSelecao) -> Self {
            self.c.textos = textos;
            self
        }
    };
}

mod busca;
mod chips;
mod escolha;
mod grupos;
mod listbox;
mod multi;
mod popup;
mod sequencia;

pub use chips::{ChipDeFiltro, EventoDoChip, RespostaDoChip};
pub use escolha::{Autocomplete, Combobox, Select};
pub use grupos::{Dispositivo, EscolhaDeDispositivo, EstadoDeDispositivo, ToggleDeGrupo};
pub use listbox::{Listbox, ModoDaLista};
pub use multi::MultiSelect;
pub use sequencia::{
    EstadoDaEtapa, Etapa, EventoDePaginacao, ItemDePaginacao, Orientacao, Paginacao, Stepper,
    janela_de_paginas,
};

use egui::{Id as IdDoWidget, Response};
use std::hash::{Hash, Hasher};

/// Uma opção de escolha, com identidade estável.
#[derive(Debug, Clone, PartialEq)]
pub struct Opcao<Id> {
    /// Identidade estável (GUID, chave): é o que o app guarda.
    pub id: Id,
    /// Texto mostrado (vem do chamador, já traduzido).
    pub rotulo: String,
    /// Motivo de a opção estar desabilitada (`None` = habilitada). Aparece como dica.
    pub desabilitada_com_motivo: Option<String>,
    /// Ícone como texto (glifo ou emoji) fornecido pelo chamador.
    pub icone: Option<String>,
}

impl<Id> Opcao<Id> {
    /// Opção habilitada, sem ícone.
    pub fn nova(id: Id, rotulo: impl Into<String>) -> Self {
        Self {
            id,
            rotulo: rotulo.into(),
            desabilitada_com_motivo: None,
            icone: None,
        }
    }

    /// Define o ícone.
    #[must_use]
    pub fn com_icone(mut self, icone: impl Into<String>) -> Self {
        self.icone = Some(icone.into());
        self
    }

    /// Desabilita a opção, com o motivo que aparece como dica.
    #[must_use]
    pub fn desabilitada(mut self, motivo: impl Into<String>) -> Self {
        self.desabilitada_com_motivo = Some(motivo.into());
        self
    }

    /// A opção pode ser escolhida?
    #[must_use]
    pub fn habilitada(&self) -> bool {
        self.desabilitada_com_motivo.is_none()
    }
}

/// Os textos fixos da família (o chamador traduz; o padrão é pt-BR).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextosSelecao {
    /// Marca de uma opção que deixou de existir ("removida").
    pub removida: String,
    /// Rótulo de uma opção removida de que o app não guardou o texto.
    pub sem_rotulo: String,
    /// Texto reserva de um campo vazio.
    pub selecionar: String,
    /// Linha de carregamento do autocomplete.
    pub carregando: String,
    /// Linha de lista sem opções.
    pub sem_resultados: String,
    /// Dica do botão de limpar.
    pub limpar: String,
    /// Prefixo da dica/rótulo de remover um chip ("Remover «x»").
    pub remover: String,
    /// Linha "usar este valor" do combobox com valor livre.
    pub usar_valor_livre: String,
    /// Marca do dispositivo em uso.
    pub atual: String,
    /// Marca do dispositivo que não pode ser escolhido.
    pub indisponivel: String,
    /// Botão da paginação.
    pub anterior: String,
    /// Botão da paginação.
    pub proxima: String,
    /// Rótulo da paginação.
    pub pagina: String,
    /// Rótulo do tamanho de página.
    pub por_pagina: String,
    /// A palavra "Etapa" (nome acessível das etapas).
    pub etapa: String,
    /// Estado de etapa.
    pub etapa_concluida: String,
    /// Estado de etapa.
    pub etapa_atual: String,
    /// Estado de etapa.
    pub etapa_futura: String,
    /// Estado de etapa.
    pub etapa_com_erro: String,
    /// Dica de uma etapa futura ("só dá para voltar").
    pub etapa_so_voltar: String,
}

impl Default for TextosSelecao {
    fn default() -> Self {
        let s = String::from;
        Self {
            removida: s("removida"),
            sem_rotulo: s("(sem rótulo)"),
            selecionar: s("Selecionar…"),
            carregando: s("Carregando…"),
            sem_resultados: s("Nenhum resultado"),
            limpar: s("Limpar"),
            remover: s("Remover"),
            usar_valor_livre: s("Usar"),
            atual: s("atual"),
            indisponivel: s("indisponível"),
            anterior: s("Anterior"),
            proxima: s("Próxima"),
            pagina: s("Página"),
            por_pagina: s("Itens por página"),
            etapa: s("Etapa"),
            etapa_concluida: s("concluída"),
            etapa_atual: s("etapa atual"),
            etapa_futura: s("pendente"),
            etapa_com_erro: s("com erro"),
            etapa_so_voltar: s("Só é possível voltar para etapas anteriores"),
        }
    }
}

impl TextosSelecao {
    /// Os textos padrão (pt-BR), compartilhados.
    #[must_use]
    pub fn padrao() -> &'static Self {
        static PADRAO: std::sync::OnceLock<TextosSelecao> = std::sync::OnceLock::new();
        PADRAO.get_or_init(Self::default)
    }
}

/// O que um componente da família avisa ao app. Cada componente documenta quais eventos emite.
#[derive(Debug, Clone, PartialEq)]
pub enum EventoSelecao<Id> {
    /// O usuário escolheu esta opção (seleção simples).
    Escolhida(Id),
    /// O usuário limpou a escolha.
    Limpa,
    /// O usuário marcou esta opção (seleção múltipla).
    Marcada(Id),
    /// O usuário desmarcou esta opção (seleção múltipla, chip removido).
    Desmarcada(Id),
    /// O valor guardado não existe mais nas opções (avisado uma vez por valor). O componente
    /// continua mostrando o rótulo persistido, marcado "removida", e não altera o valor.
    Removida(Id),
    /// Combobox: o usuário aceitou um texto que não é opção (valor livre).
    ValorLivre(String),
    /// Autocomplete: o texto parou de mudar por `busca_debounce_ms`; o app busca as sugestões.
    Consultar(String),
    /// Listbox: Enter ou duplo clique na opção.
    Ativada(Id),
}

/// A resposta de um componente de escolha: a `Response` do conjunto e os eventos do quadro.
#[derive(Debug, Clone)]
pub struct RespostaSelecao<Id> {
    /// A resposta do controle (`changed()` quando a escolha mudou).
    pub resposta: Response,
    /// Eventos deste quadro, na ordem em que ocorreram.
    pub eventos: Vec<EventoSelecao<Id>>,
}

impl<Id> RespostaSelecao<Id> {
    /// A escolha mudou neste quadro?
    #[must_use]
    pub fn mudou(&self) -> bool {
        self.resposta.changed()
    }

    /// A opção escolhida neste quadro, se houve.
    #[must_use]
    pub fn escolhida(&self) -> Option<&Id> {
        self.eventos.iter().find_map(|e| match e {
            EventoSelecao::Escolhida(id) => Some(id),
            _ => None,
        })
    }

    /// Os valores que o app guardava e que não existem mais.
    pub fn removidas(&self) -> impl Iterator<Item = &Id> {
        self.eventos.iter().filter_map(|e| match e {
            EventoSelecao::Removida(id) => Some(id),
            _ => None,
        })
    }
}

/// Uma linha de lista já resolvida: opção real ou valor guardado que sumiu das opções.
#[derive(Debug, Clone)]
pub(crate) struct Linha<Id> {
    pub id: Id,
    pub rotulo: String,
    pub icone: Option<String>,
    pub motivo: Option<String>,
    pub removida: bool,
}

impl<Id> Linha<Id> {
    pub fn habilitada(&self) -> bool {
        self.motivo.is_none()
    }
}

/// Monta as linhas: primeiro os valores `atuais` que não existem em `opcoes` (rótulo persistido,
/// marcados removidos), depois as opções na ordem do app.
pub(crate) fn montar_linhas<Id: Clone + PartialEq>(
    opcoes: &[Opcao<Id>],
    atuais: &[Id],
    persistidos: &[(Id, String)],
    textos: &TextosSelecao,
) -> Vec<Linha<Id>> {
    let mut linhas: Vec<Linha<Id>> = Vec::with_capacity(opcoes.len() + atuais.len());
    for id in atuais {
        if opcoes.iter().any(|o| &o.id == id) || linhas.iter().any(|l| &l.id == id) {
            continue;
        }
        let rotulo = persistidos
            .iter()
            .find(|(p, _)| p == id)
            .map_or_else(|| textos.sem_rotulo.clone(), |(_, r)| r.clone());
        linhas.push(Linha {
            id: id.clone(),
            rotulo,
            icone: None,
            motivo: None,
            removida: true,
        });
    }
    linhas.extend(opcoes.iter().map(|o| Linha {
        id: o.id.clone(),
        rotulo: o.rotulo.clone(),
        icone: o.icone.clone(),
        motivo: o.desabilitada_com_motivo.clone(),
        removida: false,
    }));
    linhas
}

fn hash_de<Id: Hash>(id: &Id) -> u64 {
    let mut h = std::hash::DefaultHasher::new();
    id.hash(&mut h);
    h.finish()
}

/// Devolve os ids removidos que ainda não foram avisados para o widget `widget` (o aviso é dado
/// uma vez por valor; voltar a existir e sumir de novo avisa outra vez).
pub(crate) fn avisar_removidas<Id: Clone + Hash>(
    ctx: &egui::Context,
    widget: IdDoWidget,
    linhas: &[Linha<Id>],
) -> Vec<Id> {
    let chave = widget.with("removidas-avisadas");
    let atuais: Vec<u64> = linhas
        .iter()
        .filter(|l| l.removida)
        .map(|l| hash_de(&l.id))
        .collect();
    let anteriores: Vec<u64> = ctx.data(|d| d.get_temp(chave)).unwrap_or_default();
    let novas = linhas
        .iter()
        .filter(|l| l.removida && !anteriores.contains(&hash_de(&l.id)))
        .map(|l| l.id.clone())
        .collect();
    if atuais != anteriores {
        ctx.data_mut(|d| d.insert_temp(chave, atuais));
    }
    novas
}

/// Minúsculas e sem acento: a forma em que rótulos e consultas são comparados.
#[must_use]
pub(crate) fn normalizar(texto: &str) -> String {
    texto
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

/// Índices das linhas que combinam com `consulta` (contém, sem acento nem caixa); as que
/// começam pela consulta vêm primeiro. Consulta vazia devolve todas.
pub(crate) fn filtrar<Id>(linhas: &[Linha<Id>], consulta: &str) -> Vec<usize> {
    let q = normalizar(consulta.trim());
    if q.is_empty() {
        return (0..linhas.len()).collect();
    }
    let (mut inicio, mut meio) = (Vec::new(), Vec::new());
    for (i, l) in linhas.iter().enumerate() {
        let r = normalizar(&l.rotulo);
        if r.starts_with(&q) {
            inicio.push(i);
        } else if r.contains(&q) {
            meio.push(i);
        }
    }
    inicio.extend(meio);
    inicio
}

/// Vizinho habilitado de `de` no sentido `passo` (sem dar a volta). Sem `de`, o primeiro (passo
/// positivo) ou o último habilitado.
pub(crate) fn vizinho_habilitado(
    habilitadas: &[bool],
    de: Option<usize>,
    passo: isize,
) -> Option<usize> {
    let n = habilitadas.len() as isize;
    let mut i = match de {
        Some(d) => d as isize + passo,
        None if passo > 0 => 0,
        None => n - 1,
    };
    while (0..n).contains(&i) {
        if habilitadas[i as usize] {
            return Some(i as usize);
        }
        i += passo.signum();
    }
    de
}

/// Primeiro ou último índice habilitado.
pub(crate) fn extremo_habilitado(habilitadas: &[bool], primeiro: bool) -> Option<usize> {
    if primeiro {
        habilitadas.iter().position(|h| *h)
    } else {
        habilitadas.iter().rposition(|h| *h)
    }
}
