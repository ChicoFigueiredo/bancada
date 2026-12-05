//! O contrato comum dos backends (SQLite no desktop, IndexedDB no navegador) e um backend em
//! memória (testes, simulação do navegador e modo sessão).

use crate::escopo::Chave;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

/// Uma preferência como o armazenamento a guarda (uma linha de `ui_preferencia`).
#[derive(Debug, Clone, PartialEq)]
pub struct Registro {
    /// Identidade completa.
    pub chave: Chave,
    /// Versão do formato do valor (> 0).
    pub versao_valor: u32,
    /// O valor.
    pub valor: Value,
    /// Revisão monotônica da chave (> 0).
    pub revisao: u64,
    /// Instante da última alteração, ms Unix.
    pub atualizado_em: i64,
}

/// Uma escrita condicional: só vale se a revisão guardada for `revisao_esperada`
/// (0 = a chave não existe). É o compare-and-swap por chave.
#[derive(Debug, Clone, PartialEq)]
pub struct Gravacao {
    /// O que gravar; `registro.revisao` é a nova revisão.
    pub registro: Registro,
    /// Revisão que se espera encontrar.
    pub revisao_esperada: u64,
}

/// Resultado de uma [`Gravacao`] dentro de um lote.
#[derive(Debug, Clone, PartialEq)]
pub enum Desfecho {
    /// Gravada (com a revisão do registro).
    Aplicada,
    /// A revisão guardada não era a esperada; traz o que há lá (`None` = a chave não existe).
    Conflito(Option<Registro>),
}

/// O que leu o `ler_tudo`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Leitura {
    /// Registros válidos de um app e perfil.
    pub registros: Vec<Registro>,
    /// Linhas que não passaram na validação dos pares (escopo desconhecido, JSON ilegível, GUID
    /// inválido...). Ficam intactas no armazenamento; só não entram no cache.
    pub invalidos: Vec<String>,
}

/// Natureza da falha de armazenamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDeFalha {
    /// Não abriu ou não respondeu (permissão, IndexedDB bloqueado/privado).
    Indisponivel,
    /// Outro processo ou aba segura o banco além do timeout.
    Bloqueado,
    /// Banco somente leitura.
    SomenteLeitura,
    /// Arquivo ilegível ou corrompido (nunca é apagado por este crate).
    Corrompido,
    /// Disco ou cota cheios.
    Cheio,
    /// Banco criado por versão mais nova do app (rollback): só atualizar o app resolve.
    VersaoIncompativel,
    /// Qualquer outra.
    Outro,
}

/// Falha do armazenamento. Sempre vira modo sessão, nunca perda de dados.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("armazenamento de preferências ({tipo:?}): {detalhe}")]
pub struct ErroDeArmazenamento {
    /// Natureza.
    pub tipo: TipoDeFalha,
    /// Texto técnico, para diagnóstico.
    pub detalhe: String,
}

impl ErroDeArmazenamento {
    /// Novo erro.
    #[must_use]
    pub fn novo(tipo: TipoDeFalha, detalhe: impl Into<String>) -> Self {
        Self {
            tipo,
            detalhe: detalhe.into(),
        }
    }

    /// Tentar de novo pode funcionar sem atualizar o app.
    #[must_use]
    pub fn recuperavel(&self) -> bool {
        self.tipo != TipoDeFalha::VersaoIncompativel
    }
}

/// Backend de preferências. Assíncrono para caber no IndexedDB; o SQLite responde na hora (use
/// [`bloquear`](crate::bloquear) para dirigi-lo sem executor).
///
/// Contrato: `gravar_lote` é atômico quanto a falhas (tudo ou nada) e não falha por conflito:
/// cada chave em conflito vira [`Desfecho::Conflito`] e as demais são gravadas.
#[allow(async_fn_in_trait)]
pub trait Armazenamento {
    /// Lê todos os registros do app e perfil (leitura antecipada do bootstrap).
    async fn ler_tudo(
        &mut self,
        app_id: &str,
        perfil_id: &str,
    ) -> Result<Leitura, ErroDeArmazenamento>;

    /// Grava o lote numa transação curta; devolve um desfecho por gravação, na mesma ordem.
    async fn gravar_lote(
        &mut self,
        lote: &[Gravacao],
    ) -> Result<Vec<Desfecho>, ErroDeArmazenamento>;

    /// Apaga as chaves (que não existam são ignoradas); devolve quantas existiam.
    async fn apagar(&mut self, chaves: &[Chave]) -> Result<usize, ErroDeArmazenamento>;

    /// O navegador concedeu armazenamento persistente? `None` se não se aplica ou não se sabe.
    fn persistencia_concedida(&self) -> Option<bool> {
        None
    }

    /// Nome curto do backend, para mensagens e diagnóstico.
    fn nome(&self) -> &'static str;
}

/// Falhas injetáveis no [`ArmazenamentoEmMemoria`].
#[derive(Debug, Clone, Default)]
pub struct Falhas {
    /// Toda operação falha com este erro enquanto estiver preenchido.
    pub indisponivel: Option<ErroDeArmazenamento>,
    /// O próximo `gravar_lote` falha **antes** do commit (nada é gravado).
    pub queda_antes_do_commit: bool,
    /// O próximo `gravar_lote` grava (commit) e **depois** falha, como se a confirmação se
    /// perdesse.
    pub queda_apos_o_commit: bool,
}

#[derive(Debug, Default)]
struct EstadoEmMemoria {
    linhas: BTreeMap<Chave, Registro>,
    falhas: Falhas,
}

/// Backend em memória. Clones compartilham o mesmo conteúdo (simulam duas janelas ou abas sobre
/// o mesmo banco). Serve de "navegador simulado" nos testes e de apoio ao modo sessão.
#[derive(Debug, Clone, Default)]
pub struct ArmazenamentoEmMemoria {
    estado: Arc<Mutex<EstadoEmMemoria>>,
}

impl ArmazenamentoEmMemoria {
    /// Vazio.
    #[must_use]
    pub fn novo() -> Self {
        Self::default()
    }

    fn estado(&self) -> MutexGuard<'_, EstadoEmMemoria> {
        self.estado
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Define as falhas injetadas.
    pub fn definir_falhas(&self, falhas: Falhas) {
        self.estado().falhas = falhas;
    }

    /// Copia o conteúdo (para conferir nos testes).
    #[must_use]
    pub fn conteudo(&self) -> Vec<Registro> {
        self.estado().linhas.values().cloned().collect()
    }

    /// Insere um registro direto, sem passar pelo contrato (outra janela gravando).
    pub fn inserir_direto(&self, registro: Registro) {
        self.estado()
            .linhas
            .insert(registro.chave.clone(), registro);
    }
}

fn falha_injetada(estado: &EstadoEmMemoria) -> Result<(), ErroDeArmazenamento> {
    estado.falhas.indisponivel.clone().map_or(Ok(()), Err)
}

impl Armazenamento for ArmazenamentoEmMemoria {
    async fn ler_tudo(
        &mut self,
        app_id: &str,
        perfil_id: &str,
    ) -> Result<Leitura, ErroDeArmazenamento> {
        let estado = self.estado();
        falha_injetada(&estado)?;
        let registros = estado
            .linhas
            .values()
            .filter(|r| r.chave.escopo.app_id == app_id && r.chave.escopo.perfil_id == perfil_id)
            .cloned()
            .collect();
        Ok(Leitura {
            registros,
            invalidos: Vec::new(),
        })
    }

    async fn gravar_lote(
        &mut self,
        lote: &[Gravacao],
    ) -> Result<Vec<Desfecho>, ErroDeArmazenamento> {
        let mut estado = self.estado();
        falha_injetada(&estado)?;
        if std::mem::take(&mut estado.falhas.queda_antes_do_commit) {
            return Err(ErroDeArmazenamento::novo(
                TipoDeFalha::Outro,
                "queda simulada antes do commit",
            ));
        }
        let mut desfechos = Vec::with_capacity(lote.len());
        for g in lote {
            let atual = estado.linhas.get(&g.registro.chave);
            let revisao_atual = atual.map_or(0, |r| r.revisao);
            if revisao_atual == g.revisao_esperada {
                estado
                    .linhas
                    .insert(g.registro.chave.clone(), g.registro.clone());
                desfechos.push(Desfecho::Aplicada);
            } else {
                desfechos.push(Desfecho::Conflito(atual.cloned()));
            }
        }
        if std::mem::take(&mut estado.falhas.queda_apos_o_commit) {
            return Err(ErroDeArmazenamento::novo(
                TipoDeFalha::Outro,
                "queda simulada depois do commit",
            ));
        }
        Ok(desfechos)
    }

    async fn apagar(&mut self, chaves: &[Chave]) -> Result<usize, ErroDeArmazenamento> {
        let mut estado = self.estado();
        falha_injetada(&estado)?;
        Ok(chaves
            .iter()
            .filter(|c| estado.linhas.remove(*c).is_some())
            .count())
    }

    fn nome(&self) -> &'static str {
        "memória"
    }
}

/// Dirige um futuro que não espera nada (como os do backend SQLite) até o fim, sem executor.
///
/// Um futuro que fica pendente é re-sondado cedendo a vez da thread; não use com futuros que
/// dependem de outro executor.
#[cfg(not(target_arch = "wasm32"))]
pub fn bloquear<F: std::future::Future>(futuro: F) -> F::Output {
    use std::task::{Context, Poll, Waker};
    let mut futuro = std::pin::pin!(futuro);
    let mut contexto = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(saida) = futuro.as_mut().poll(&mut contexto) {
            return saida;
        }
        std::thread::yield_now();
    }
}

impl fmt::Display for TipoDeFalha {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Indisponivel => "indisponível",
            Self::Bloqueado => "bloqueado",
            Self::SomenteLeitura => "somente leitura",
            Self::Corrompido => "corrompido",
            Self::Cheio => "cheio",
            Self::VersaoIncompativel => "versão incompatível",
            Self::Outro => "outra falha",
        })
    }
}
