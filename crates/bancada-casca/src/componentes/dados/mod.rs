//! Dados e conteúdo (spec §6): listas, grades, tabelas, métricas, legenda, linha do tempo e
//! painel de arquivos. O app é dono de todo o estado; os componentes desenham e devolvem
//! eventos. Pintam só com [`EstiloDs`](super::EstiloDs) (`table-*`, `tile-*`, `metric-*`,
//! `timeline-line`, `preview-bg`, `skeleton-bg`, `chart-*`).
//!
//! | Módulo | O que traz |
//! |---|---|
//! | `estado` | [`Selecao`], [`ModoDeSelecao`], [`Ordenacao`], [`NoDaLinha`], [`TextosDeDados`] |
//! | `lista` | [`lista_virtual`], [`grade_de_itens`], [`painel_de_arquivos`], [`area_de_previa`] |
//! | `tabela` | [`tabela`]: ordenável, filtrável, redimensionável, em lote, treegrid |
//! | `paineis` | [`cartao_de_metrica`], [`legenda`], [`legenda_continua`], [`legenda_continua_com`], [`linha_do_tempo`] |

mod corpo;
pub mod estado;
pub mod lista;
pub mod paineis;
pub mod tabela;

pub use corpo::EstadoDoItem;
pub use estado::{DirecaoDeOrdem, ModoDeSelecao, NoDaLinha, Ordenacao, Selecao, TextosDeDados};
pub use lista::{
    ArquivoInfo, ConfigGrade, ConfigLista, RespostaDaLista, area_de_previa, colunas_da_grade,
    grade_de_itens, lista_virtual, painel_de_arquivos,
};
pub use paineis::{
    CartaoDeMetrica, ConfigLegendaContinua, EscalaDaLegenda, EstadoDoEvento, EventoDeTempo,
    FonteDeCor, FormaDeAmostra, ItemDeLegenda, OrientacaoDaLegenda, Sentido, Variacao,
    cartao_de_metrica, legenda, legenda_continua, legenda_continua_com, linha_do_tempo,
};
pub use tabela::{Coluna, ConfigTabela, EstadoDaTabela, RespostaDaTabela, tabela};
