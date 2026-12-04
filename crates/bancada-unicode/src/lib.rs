//! Índice offline de caracteres Unicode e emojis, com busca normalizada e memória de uso.
//!
//! Sem interface: o componente egui fica em `bancada-casca` (`seletor_unicode`). Aqui moram o
//! catálogo, a busca por degraus, a configuração por app/campo e a memória de recentes e
//! favoritos, conforme a seção 7.1 da especificação.
//!
//! ```
//! use bancada_unicode::{buscar, ConfigSeletor, Indice, Memoria};
//!
//! let resultados = buscar(Indice::embutido(), "alef", &ConfigSeletor::math(), &Memoria::nova());
//! assert!(resultados.iter().any(|r| r.item.texto == "ℵ"));
//! assert!(resultados.iter().any(|r| r.item.texto == "א"));
//! ```
//!
//! # Fontes e versões
//! UCD 16.0.0 (`UnicodeData`, `NameAliases`, `Blocks`, `Scripts`), emoji-test 16.0 e anotações
//! CLDR em pt e en, mais `dados/aliases-curados.tsv`. O índice é gerado por
//! `scripts/gerar-indice.py` em `dados/indice.tsv.z` (deflate cru), embutido com `include_bytes!`.
//!
//! # Ordenação
//! Faixa ([`Faixa`]): identidade (código ou literal), nome ou alias exato, prefixo, termos,
//! aproximação. Dentro da faixa: [`Resultado::pontuacao`] (peso de contexto, frequência,
//! favoritos, recentes) e, por fim, a ordem estável do índice.

mod busca;
mod categoria;
mod config;
mod escritas;
mod indice;
mod item;
mod memoria;
mod normalizar;

pub use busca::{
    BONUS_APP, Faixa, MAX_RESULTADOS, Resultado, buscar, buscar_em, itens_da_aba, mesmo_texto_base,
};
pub use categoria::{Apresentacao, Categoria};
pub use config::{ConfigSeletor, Destino, ItemApp, PoliticaHistorico, Provedor};
pub use escritas::nome_da_escrita;
pub use indice::{ErroIndice, Indice, Resolucao, Versao, disponivel_no_seletor, escalar_valido};
pub use item::{Fonte, Item};
pub use memoria::{LIMITE_RECENTES, Memoria};
pub use normalizar::{eh_grafema_unico, normalizar};
