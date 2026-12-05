//! O store em memória: cache de sessão, revisão por chave, compare-and-swap e marca de pendente.

use crate::armazenamento::{Gravacao, Registro};
use crate::casca;
use crate::declaracao::{Declaracao, Resolvido, para_json};
use crate::escopo::{Chave, Escopo, EscopoBase};
use crate::guid::Guid;
use crate::registro::RegistroDePreferencias;
use crate::relogio::Relogio;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Entrada {
    pub(crate) versao: u32,
    /// `None`: removida (lápide) e ainda por apagar no armazenamento.
    pub(crate) valor: Option<Value>,
    /// Revisão local. Invariante: maior que `base`.
    pub(crate) revisao: u64,
    /// Última revisão sabidamente no armazenamento (0 = não existe lá).
    pub(crate) base: u64,
    pub(crate) atualizado_em: i64,
    pub(crate) pendente: bool,
}

/// Falha ao gravar no store.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDeGravacao {
    /// O validador da declaração recusou o valor; nada foi alterado.
    #[error("o valor não passou na validação da declaração")]
    ValorInvalido,
    /// O valor não vira JSON.
    #[error("o valor não é serializável em JSON")]
    NaoSerializavel,
    /// Compare-and-swap: a revisão atual não é a esperada.
    #[error("conflito de revisão: esperada {esperada}, atual {atual}")]
    Conflito {
        /// Revisão que o chamador esperava.
        esperada: u64,
        /// Revisão atual da chave.
        atual: u64,
    },
}

/// O que um reset atinge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlvoDeReset {
    /// Uma propriedade num escopo.
    Propriedade {
        /// Escopo.
        escopo: Escopo,
        /// GUID do componente.
        guid: Guid,
        /// Propriedade.
        propriedade: String,
    },
    /// Todas as propriedades e escopos de um componente, num app e perfil.
    Componente {
        /// App e perfil.
        base: EscopoBase,
        /// GUID do componente.
        guid: Guid,
    },
    /// Tudo de um app (qualquer perfil presente no cache).
    App {
        /// App.
        app_id: String,
    },
    /// Tudo de um app num perfil.
    Perfil {
        /// App e perfil.
        base: EscopoBase,
    },
}

impl AlvoDeReset {
    fn atinge(&self, chave: &Chave) -> bool {
        match self {
            Self::Propriedade {
                escopo,
                guid,
                propriedade,
            } => {
                &chave.escopo == escopo && &chave.guid == guid && &chave.propriedade == propriedade
            }
            Self::Componente { base, guid } => {
                chave.escopo.app_id == base.app_id
                    && chave.escopo.perfil_id == base.perfil_id
                    && &chave.guid == guid
            }
            // Reset em massa preserva os metadados de migração: apagá-los reabriria a importação
            // do legado por cima das escolhas novas.
            Self::App { app_id } => {
                &chave.escopo.app_id == app_id && !casca::eh_metadado(&chave.guid)
            }
            Self::Perfil { base } => {
                chave.escopo.app_id == base.app_id
                    && chave.escopo.perfil_id == base.perfil_id
                    && !casca::eh_metadado(&chave.guid)
            }
        }
    }
}

/// Store de preferências em memória. Não faz E/S: [`Persistente`](crate::Persistente) o liga a
/// um backend.
#[derive(Debug)]
pub struct Preferencias {
    entradas: BTreeMap<Chave, Entrada>,
    relogio: Arc<dyn Relogio>,
}

impl Preferencias {
    /// Store vazio.
    #[must_use]
    pub fn novo(relogio: Arc<dyn Relogio>) -> Self {
        Self {
            entradas: BTreeMap::new(),
            relogio,
        }
    }

    /// O relógio do store.
    #[must_use]
    pub fn relogio(&self) -> &Arc<dyn Relogio> {
        &self.relogio
    }

    fn chave<T>(declaracao: &Declaracao<T>, escopo: &Escopo) -> Chave {
        Chave::nova(escopo.clone(), declaracao.guid, declaracao.propriedade)
    }

    // ---- leitura -------------------------------------------------------------------------

    /// Valor guardado (versão e JSON), com fallback para os GUIDs anteriores da declaração.
    fn guardado<T>(&self, declaracao: &Declaracao<T>, escopo: &Escopo) -> Option<(u32, &Value)> {
        let chave = Self::chave(declaracao, escopo);
        if let Some(entrada) = self.entradas.get(&chave) {
            return entrada.valor.as_ref().map(|v| (entrada.versao, v));
        }
        declaracao.guids_anteriores.iter().find_map(|antigo| {
            let chave = Chave::nova(escopo.clone(), *antigo, declaracao.propriedade);
            let entrada = self.entradas.get(&chave)?;
            entrada.valor.as_ref().map(|v| (entrada.versao, v))
        })
    }

    /// Lê a preferência. Ausente, inválida ou de versão mais nova: devolve o padrão **sem
    /// alterar** o valor guardado.
    #[must_use]
    pub fn ler<T: Serialize + DeserializeOwned>(
        &self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
    ) -> T {
        self.ler_detalhado(declaracao, escopo).valor
    }

    /// Como [`ler`](Self::ler), mas diz de onde veio o valor (a UI avisa quando um valor
    /// guardado foi ignorado e isso afeta claramente o fluxo).
    #[must_use]
    pub fn ler_detalhado<T: Serialize + DeserializeOwned>(
        &self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
    ) -> Resolvido<T> {
        declaracao.resolver(self.guardado(declaracao, escopo))
    }

    /// Revisão atual da chave (0 se não existe). Base do compare-and-swap em memória.
    #[must_use]
    pub fn revisao<T>(&self, declaracao: &Declaracao<T>, escopo: &Escopo) -> u64 {
        self.entradas
            .get(&Self::chave(declaracao, escopo))
            .filter(|e| e.valor.is_some())
            .map_or(0, |e| e.revisao)
    }

    // ---- escrita -------------------------------------------------------------------------

    /// Grava o valor (validado). Valor igual ao guardado não muda nada. Devolve a revisão.
    ///
    /// # Errors
    /// [`ErroDeGravacao::ValorInvalido`] ou [`ErroDeGravacao::NaoSerializavel`].
    pub fn gravar<T: Serialize>(
        &mut self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
        valor: &T,
    ) -> Result<u64, ErroDeGravacao> {
        if !(declaracao.validador)(valor) {
            return Err(ErroDeGravacao::ValorInvalido);
        }
        let json = para_json(valor).ok_or(ErroDeGravacao::NaoSerializavel)?;
        let chave = Self::chave(declaracao, escopo);
        Ok(self.definir(chave, declaracao.versao, json))
    }

    /// Compare-and-swap em memória: só grava se a revisão atual for `revisao_esperada`.
    ///
    /// # Errors
    /// [`ErroDeGravacao::Conflito`] além dos de [`gravar`](Self::gravar).
    pub fn gravar_se<T: Serialize>(
        &mut self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
        valor: &T,
        revisao_esperada: u64,
    ) -> Result<u64, ErroDeGravacao> {
        let atual = self.revisao(declaracao, escopo);
        if atual != revisao_esperada {
            return Err(ErroDeGravacao::Conflito {
                esperada: revisao_esperada,
                atual,
            });
        }
        self.gravar(declaracao, escopo, valor)
    }

    /// Grava JSON já validado por quem chama (importação, legado). Devolve a revisão.
    pub(crate) fn definir(&mut self, chave: Chave, versao: u32, valor: Value) -> u64 {
        let agora = self.relogio.agora_ms();
        match self.entradas.get_mut(&chave) {
            Some(e) if e.valor.as_ref() == Some(&valor) && e.versao == versao => e.revisao,
            Some(e) => {
                e.revisao += 1;
                e.versao = versao;
                e.valor = Some(valor);
                e.atualizado_em = agora;
                e.pendente = true;
                e.revisao
            }
            None => {
                self.entradas.insert(
                    chave,
                    Entrada {
                        versao,
                        valor: Some(valor),
                        revisao: 1,
                        base: 0,
                        atualizado_em: agora,
                        pendente: true,
                    },
                );
                1
            }
        }
    }

    pub(crate) fn valor_bruto(&self, chave: &Chave) -> Option<(u32, &Value)> {
        let e = self.entradas.get(chave)?;
        e.valor.as_ref().map(|v| (e.versao, v))
    }

    fn remover(&mut self, chave: &Chave) -> bool {
        let Some(e) = self.entradas.get_mut(chave) else {
            return false;
        };
        let tinha_valor = e.valor.is_some();
        if e.base == 0 {
            // Nunca chegou ao armazenamento: some sem deixar lápide.
            self.entradas.remove(chave);
        } else if tinha_valor {
            e.valor = None;
            e.pendente = true;
            e.revisao += 1;
        }
        tinha_valor
    }

    // ---- reset ---------------------------------------------------------------------------

    /// Prévia do reset: as chaves que seriam apagadas (a "visualização de consequência").
    #[must_use]
    pub fn previsao_de_reset(&self, alvo: &AlvoDeReset) -> Vec<Chave> {
        self.entradas
            .iter()
            .filter(|(c, e)| e.valor.is_some() && alvo.atinge(c))
            .map(|(c, _)| c.clone())
            .collect()
    }

    /// Reseta: remove os valores guardados (voltam ao padrão) e marca o apagamento como
    /// pendente. Devolve as chaves atingidas.
    pub fn resetar(&mut self, alvo: &AlvoDeReset) -> Vec<Chave> {
        let chaves = self.previsao_de_reset(alvo);
        for c in &chaves {
            self.remover(c);
        }
        chaves
    }

    // ---- pendências e sincronização com o backend -----------------------------------------

    /// Quantas chaves têm alteração ainda não persistida.
    #[must_use]
    pub fn pendentes(&self) -> usize {
        self.entradas.values().filter(|e| e.pendente).count()
    }

    /// Há alteração não persistida?
    #[must_use]
    pub fn tem_pendentes(&self) -> bool {
        self.entradas.values().any(|e| e.pendente)
    }

    /// Esta chave tem alteração não persistida?
    #[must_use]
    pub fn esta_pendente<T>(&self, declaracao: &Declaracao<T>, escopo: &Escopo) -> bool {
        self.entradas
            .get(&Self::chave(declaracao, escopo))
            .is_some_and(|e| e.pendente)
    }

    /// As gravações pendentes e as chaves a apagar.
    pub(crate) fn lote_pendente(&self) -> (Vec<Gravacao>, Vec<Chave>) {
        let mut gravacoes = Vec::new();
        let mut apagar = Vec::new();
        for (chave, e) in self.entradas.iter().filter(|(_, e)| e.pendente) {
            match &e.valor {
                Some(valor) => gravacoes.push(Gravacao {
                    registro: Registro {
                        chave: chave.clone(),
                        versao_valor: e.versao,
                        valor: valor.clone(),
                        revisao: e.revisao,
                        atualizado_em: e.atualizado_em,
                    },
                    revisao_esperada: e.base,
                }),
                None => apagar.push(chave.clone()),
            }
        }
        (gravacoes, apagar)
    }

    /// A gravação de `revisao` chegou ao armazenamento.
    pub(crate) fn confirmar_gravacao(&mut self, chave: &Chave, revisao: u64) {
        if let Some(e) = self.entradas.get_mut(chave) {
            e.base = revisao;
            if e.revisao == revisao {
                e.pendente = false;
            } else if e.revisao <= revisao {
                e.revisao = revisao + 1;
            }
        }
    }

    pub(crate) fn confirmar_remocao(&mut self, chave: &Chave) {
        if self.entradas.get(chave).is_some_and(|e| e.valor.is_none()) {
            self.entradas.remove(chave);
        }
    }

    /// Reajusta a base da chave ao que o armazenamento tem (rebase): o valor local fica.
    pub(crate) fn rebase(&mut self, chave: &Chave, remoto: Option<&Registro>) {
        if let Some(e) = self.entradas.get_mut(chave) {
            e.base = remoto.map_or(0, |r| r.revisao);
            e.revisao = e.revisao.max(e.base + 1);
            e.pendente = true;
        }
    }

    /// Adota o valor do armazenamento, descartando a alteração local.
    pub(crate) fn adotar(&mut self, remoto: &Registro) {
        self.entradas.insert(
            remoto.chave.clone(),
            Entrada {
                versao: remoto.versao_valor,
                valor: Some(remoto.valor.clone()),
                revisao: remoto.revisao,
                base: remoto.revisao,
                atualizado_em: remoto.atualizado_em,
                pendente: false,
            },
        );
    }

    /// Esquece a chave (apagada em outro lugar).
    pub(crate) fn esquecer(&mut self, chave: &Chave) {
        self.entradas.remove(chave);
    }

    /// Reconcilia o cache de um app e perfil com o que o armazenamento tem. Chaves limpas
    /// seguem o armazenamento; chaves pendentes mantêm o valor local, com a base reajustada
    /// (as alterações da sessão valem, como a política padrão de rebase). Devolve as chaves
    /// pendentes cujo valor difere do armazenamento (candidatas a aviso).
    pub(crate) fn reconciliar(&mut self, base: &EscopoBase, registros: &[Registro]) -> Vec<Chave> {
        let mut divergentes = Vec::new();
        let do_escopo =
            |c: &Chave| c.escopo.app_id == base.app_id && c.escopo.perfil_id == base.perfil_id;
        let remotas: BTreeMap<&Chave, &Registro> =
            registros.iter().map(|r| (&r.chave, r)).collect();
        for r in registros {
            match self.entradas.get(&r.chave) {
                Some(e) if e.pendente => {
                    let igual = e.valor.as_ref() == Some(&r.valor) && e.versao == r.versao_valor;
                    if igual {
                        self.adotar(r);
                    } else {
                        divergentes.push(r.chave.clone());
                        self.rebase(&r.chave, Some(r));
                    }
                }
                _ => self.adotar(r),
            }
        }
        let sumidas: Vec<Chave> = self
            .entradas
            .iter()
            .filter(|(c, e)| do_escopo(c) && !remotas.contains_key(c) && e.base > 0)
            .map(|(c, _)| c.clone())
            .collect();
        for c in sumidas {
            if self
                .entradas
                .get(&c)
                .is_some_and(|e| e.pendente && e.valor.is_some())
            {
                self.rebase(&c, None);
            } else {
                self.esquecer(&c);
            }
        }
        divergentes
    }

    /// Todos os registros (sem lápides) de um app e perfil, para exportar.
    pub(crate) fn registros_de(&self, base: &EscopoBase) -> Vec<Registro> {
        self.entradas
            .iter()
            .filter(|(c, e)| {
                e.valor.is_some()
                    && c.escopo.app_id == base.app_id
                    && c.escopo.perfil_id == base.perfil_id
            })
            .filter_map(|(c, e)| {
                Some(Registro {
                    chave: c.clone(),
                    versao_valor: e.versao,
                    valor: e.valor.clone()?,
                    revisao: e.revisao,
                    atualizado_em: e.atualizado_em,
                })
            })
            .collect()
    }

    /// Migra valores guardados em GUIDs anteriores para o GUID atual das declarações (GUID
    /// migrado). Não sobrescreve valor já guardado no GUID novo. Devolve quantos migraram.
    pub fn migrar_guids(&mut self, registro: &RegistroDePreferencias) -> usize {
        let mut movidos = 0;
        for d in registro
            .descritores()
            .filter(|d| !d.guids_anteriores.is_empty())
        {
            let antigas: Vec<Chave> = self
                .entradas
                .iter()
                .filter(|(c, e)| {
                    e.valor.is_some()
                        && c.propriedade == d.propriedade
                        && d.guids_anteriores.contains(&c.guid)
                })
                .map(|(c, _)| c.clone())
                .collect();
            for antiga in antigas {
                let nova = Chave::nova(antiga.escopo.clone(), d.guid, d.propriedade);
                let livre = self.entradas.get(&nova).is_none_or(|e| e.valor.is_none());
                if livre
                    && let Some((versao, valor)) =
                        self.valor_bruto(&antiga).map(|(v, j)| (v, j.clone()))
                {
                    self.definir(nova, versao, valor);
                    movidos += 1;
                }
                self.remover(&antiga);
            }
        }
        movidos
    }
}
