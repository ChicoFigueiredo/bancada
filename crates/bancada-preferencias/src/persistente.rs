//! `Persistente`: o store em memória ligado a um backend, com debounce, modo sessão e
//! reconciliação.

use crate::armazenamento::{Armazenamento, Desfecho, ErroDeArmazenamento, Gravacao};
use crate::declaracao::{Declaracao, OrigemDoValor, Resolvido};
use crate::escopo::{Chave, Escopo, EscopoBase};
use crate::legado::{ErroDeLegado, MapaDeLegado, ResultadoDeLegado};
use crate::registro::RegistroDePreferencias;
use crate::relogio::{Debounce, PoliticaDeDebounce, Relogio};
use crate::snapshot::{
    ErroDeSnapshot, EscolhaDeConflitos, OpcoesDeImportacao, PlanoDeImportacao,
    RelatorioDeImportacao, Snapshot,
};
use crate::store::{AlvoDeReset, ErroDeGravacao, Preferencias};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::sync::Arc;

/// Rodadas máximas de rebase por descarga (retry limitado de conflitos).
const RODADAS_MAXIMAS: u8 = 3;

/// Onde as alterações estão sendo guardadas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EstadoDePersistencia {
    /// O armazenamento responde.
    Normal,
    /// O armazenamento falhou: as alterações valem só na sessão (temporárias) até a próxima
    /// tentativa bem-sucedida.
    Sessao {
        /// A falha que levou ao modo sessão.
        erro: ErroDeArmazenamento,
        /// Desde quando (ms Unix).
        desde_ms: i64,
    },
}

/// O que fazer quando outra janela gravou a mesma chave antes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PoliticaDeConflito {
    /// A alteração local vale: refaz a escrita sobre a revisão nova e avisa.
    #[default]
    Rebase,
    /// O que está guardado vale: o valor local é descartado e a UI é avisada.
    ManterRemoto,
}

/// Algo que a UI deve contar ao usuário (uma vez).
#[derive(Debug, Clone, PartialEq)]
pub enum Aviso {
    /// Armazenamento indisponível: as alterações são temporárias. Ofereça tentar de novo,
    /// baixar e importar preferências.
    ArmazenamentoIndisponivel(ErroDeArmazenamento),
    /// O armazenamento voltou e a sessão foi reconciliada.
    PersistenciaRestaurada {
        /// Chaves gravadas na volta.
        gravadas: usize,
    },
    /// O navegador negou armazenamento persistente: o sistema pode apagar os dados.
    PersistenciaNegada,
    /// Outra janela mudou a chave; o valor local foi regravado por cima.
    ConflitoReescrito(Chave),
    /// Outra janela mudou a chave; vale o valor dela.
    ConflitoAdotadoDoRemoto(Chave),
    /// Linhas inválidas foram ignoradas na leitura (continuam intactas no armazenamento).
    ValoresInvalidosIgnorados(Vec<String>),
    /// GUIDs antigos migraram para os atuais.
    GuidsMigrados(usize),
    /// Na reconciliação, valores da sessão difeririam do armazenamento; vale o da sessão.
    SessaoSobrescreveuArmazenamento(Vec<Chave>),
}

/// Falha de uma operação do [`Persistente`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDoPersistente {
    /// O escopo é de outro app ou perfil que o ativo.
    #[error("escopo fora do app/perfil ativo ({esperado:?})")]
    ForaDoEscopoAtivo {
        /// App e perfil ativos.
        esperado: EscopoBase,
    },
    /// O valor foi recusado pelo store.
    #[error(transparent)]
    Gravacao(#[from] ErroDeGravacao),
}

/// O que uma descarga fez.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RelatorioDeDescarga {
    /// Chaves gravadas.
    pub gravadas: usize,
    /// Chaves apagadas.
    pub apagadas: usize,
    /// Chaves que tiveram conflito de revisão.
    pub conflitos: Vec<Chave>,
    /// Falha do armazenamento, se houve (as alterações seguem pendentes, na sessão).
    pub erro: Option<ErroDeArmazenamento>,
}

impl RelatorioDeDescarga {
    /// Tudo chegou ao armazenamento?
    #[must_use]
    pub fn ok(&self) -> bool {
        self.erro.is_none()
    }
}

/// O que a UI oferece quando o armazenamento falha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfertaDeRecuperacao {
    /// A falha.
    pub erro: ErroDeArmazenamento,
    /// Alterações que só existem na sessão.
    pub alteracoes_temporarias: usize,
    /// Vale oferecer "Tentar de novo".
    pub tentar_de_novo: bool,
    /// Sempre: "Baixar preferências" ([`Persistente::exportar_json`]).
    pub baixar_preferencias: bool,
    /// Sempre: "Importar preferências" (aplica na sessão).
    pub importar_preferencias: bool,
}

/// Store em memória + backend.
///
/// Fluxo da casca: [`abrir`](Self::abrir) no bootstrap; `ler`/`gravar` a cada quadro e a cada
/// mudança; [`sincronizar`](Self::sincronizar) a cada quadro (ou timer) para o debounce;
/// [`encerrar`](Self::encerrar) no fechamento.
#[derive(Debug)]
pub struct Persistente<A: Armazenamento> {
    armazenamento: A,
    base: EscopoBase,
    store: Preferencias,
    registro: Arc<RegistroDePreferencias>,
    relogio: Arc<dyn Relogio>,
    debounce: Debounce,
    estado: EstadoDePersistencia,
    politica: PoliticaDeConflito,
    avisos: Vec<Aviso>,
}

impl<A: Armazenamento> Persistente<A> {
    /// Bootstrap: leitura antecipada de todo o app e perfil, validação dos pares, migração de
    /// GUIDs. **Nunca falha**: se o armazenamento não responde, começa em modo sessão com os
    /// padrões e a falha em [`estado`](Self::estado) (e um [`Aviso`]).
    pub async fn abrir(
        armazenamento: A,
        base: EscopoBase,
        registro: Arc<RegistroDePreferencias>,
        relogio: Arc<dyn Relogio>,
    ) -> Self {
        let mut p = Self {
            armazenamento,
            store: Preferencias::novo(relogio.clone()),
            debounce: Debounce::novo(PoliticaDeDebounce::default(), relogio.clone()),
            base,
            registro,
            relogio,
            estado: EstadoDePersistencia::Normal,
            politica: PoliticaDeConflito::default(),
            avisos: Vec::new(),
        };
        p.carregar().await;
        p
    }

    /// Troca a política de debounce (300–600 ms).
    pub fn definir_debounce(&mut self, politica: PoliticaDeDebounce) {
        self.debounce = Debounce::novo(politica, self.relogio.clone());
        if self.store.tem_pendentes() {
            self.debounce.tocar();
        }
    }

    /// Troca a política de conflito entre janelas.
    pub fn definir_politica_de_conflito(&mut self, politica: PoliticaDeConflito) {
        self.politica = politica;
    }

    async fn carregar(&mut self) {
        match self
            .armazenamento
            .ler_tudo(&self.base.app_id, &self.base.perfil_id)
            .await
        {
            Ok(leitura) => {
                if !leitura.invalidos.is_empty() {
                    self.avisos
                        .push(Aviso::ValoresInvalidosIgnorados(leitura.invalidos));
                }
                let divergentes = self.store.reconciliar(&self.base, &leitura.registros);
                if !divergentes.is_empty() {
                    self.avisos
                        .push(Aviso::SessaoSobrescreveuArmazenamento(divergentes));
                }
                let migrados = self.store.migrar_guids(&self.registro);
                if migrados > 0 {
                    self.avisos.push(Aviso::GuidsMigrados(migrados));
                }
                if self.store.tem_pendentes() {
                    self.debounce.tocar_agora();
                }
                if self.armazenamento.persistencia_concedida() == Some(false) {
                    self.avisos.push(Aviso::PersistenciaNegada);
                }
            }
            Err(e) => self.entrar_em_sessao(e),
        }
    }

    fn entrar_em_sessao(&mut self, erro: ErroDeArmazenamento) {
        let mudou =
            !matches!(&self.estado, EstadoDePersistencia::Sessao { erro: e, .. } if *e == erro);
        let desde_ms = match &self.estado {
            EstadoDePersistencia::Sessao { desde_ms, .. } => *desde_ms,
            EstadoDePersistencia::Normal => self.relogio.agora_ms(),
        };
        if mudou {
            self.avisos
                .push(Aviso::ArmazenamentoIndisponivel(erro.clone()));
        }
        self.estado = EstadoDePersistencia::Sessao { erro, desde_ms };
        // Sem martelar o armazenamento a cada quadro: só descarregar/tentar_de_novo explícitos.
        self.debounce.limpar();
    }

    // ---- consulta -------------------------------------------------------------------------

    /// App e perfil ativos.
    #[must_use]
    pub fn base(&self) -> &EscopoBase {
        &self.base
    }

    /// O store em memória, só para leitura.
    #[must_use]
    pub fn preferencias(&self) -> &Preferencias {
        &self.store
    }

    /// O backend (diagnóstico e testes).
    #[must_use]
    pub fn armazenamento(&self) -> &A {
        &self.armazenamento
    }

    /// O backend, mutável (testes).
    pub fn armazenamento_mut(&mut self) -> &mut A {
        &mut self.armazenamento
    }

    /// Estado da persistência.
    #[must_use]
    pub fn estado(&self) -> &EstadoDePersistencia {
        &self.estado
    }

    /// Alterações ainda não persistidas.
    #[must_use]
    pub fn pendentes(&self) -> usize {
        self.store.pendentes()
    }

    /// Lê (padrão se ausente ou inválido; nunca sobrescreve o guardado).
    #[must_use]
    pub fn ler<T: Serialize + DeserializeOwned>(
        &self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
    ) -> T {
        self.store.ler(declaracao, escopo)
    }

    /// Lê com a origem (para avisar quando um valor guardado foi ignorado).
    #[must_use]
    pub fn ler_detalhado<T: Serialize + DeserializeOwned>(
        &self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
    ) -> Resolvido<T> {
        self.store.ler_detalhado(declaracao, escopo)
    }

    /// Há um valor guardado que foi ignorado nesta leitura?
    #[must_use]
    pub fn valor_guardado_ignorado<T: Serialize + DeserializeOwned>(
        &self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
    ) -> bool {
        self.store
            .ler_detalhado(declaracao, escopo)
            .origem
            .guardado_ignorado()
    }

    /// Avisos acumulados, entregues uma vez.
    pub fn drenar_avisos(&mut self) -> Vec<Aviso> {
        std::mem::take(&mut self.avisos)
    }

    /// O que a UI deve oferecer se o armazenamento está falhando.
    #[must_use]
    pub fn oferta_de_recuperacao(&self) -> Option<OfertaDeRecuperacao> {
        match &self.estado {
            EstadoDePersistencia::Normal => None,
            EstadoDePersistencia::Sessao { erro, .. } => Some(OfertaDeRecuperacao {
                erro: erro.clone(),
                alteracoes_temporarias: self.store.pendentes(),
                tentar_de_novo: erro.recuperavel(),
                baixar_preferencias: true,
                importar_preferencias: true,
            }),
        }
    }

    // ---- escrita (síncrona: memória + agenda) ---------------------------------------------

    fn conferir_escopo(&self, escopo: &Escopo) -> Result<(), ErroDoPersistente> {
        if escopo.base() == self.base {
            Ok(())
        } else {
            Err(ErroDoPersistente::ForaDoEscopoAtivo {
                esperado: self.base.clone(),
            })
        }
    }

    fn gravar_e_agendar<T: Serialize>(
        &mut self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
        valor: &T,
        agora: bool,
    ) -> Result<(), ErroDoPersistente> {
        self.conferir_escopo(escopo)?;
        let antes = self.store.revisao(declaracao, escopo);
        let depois = self.store.gravar(declaracao, escopo, valor)?;
        if depois != antes || self.store.esta_pendente(declaracao, escopo) {
            if agora {
                self.debounce.tocar_agora();
            } else {
                self.debounce.tocar();
            }
        }
        Ok(())
    }

    /// Grava na memória na hora e agenda a persistência com debounce (combos, toggles,
    /// sliders operados pelo teclado).
    ///
    /// # Errors
    /// [`ErroDoPersistente`].
    pub fn gravar<T: Serialize>(
        &mut self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
        valor: &T,
    ) -> Result<(), ErroDoPersistente> {
        self.gravar_e_agendar(declaracao, escopo, valor, false)
    }

    /// Para sliders: chame ao soltar o controle (fim do gesto). Grava na memória e antecipa a
    /// persistência para o próximo [`sincronizar`](Self::sincronizar). Durante o arraste, use
    /// só o valor local da UI.
    ///
    /// # Errors
    /// [`ErroDoPersistente`].
    pub fn gravar_no_fim_do_gesto<T: Serialize>(
        &mut self,
        declaracao: &Declaracao<T>,
        escopo: &Escopo,
        valor: &T,
    ) -> Result<(), ErroDoPersistente> {
        self.gravar_e_agendar(declaracao, escopo, valor, true)
    }

    /// Prévia de um reset: as chaves que seriam apagadas.
    #[must_use]
    pub fn previsao_de_reset(&self, alvo: &AlvoDeReset) -> Vec<Chave> {
        self.store.previsao_de_reset(alvo)
    }

    /// Reseta (volta ao padrão) e agenda o apagamento.
    pub fn resetar(&mut self, alvo: &AlvoDeReset) -> Vec<Chave> {
        let chaves = self.store.resetar(alvo);
        if !chaves.is_empty() {
            self.debounce.tocar();
        }
        chaves
    }

    // ---- persistência ---------------------------------------------------------------------

    /// Há descarga devida (debounce vencido)? Barato: a UI pode chamar a cada quadro.
    #[must_use]
    pub fn descarga_devida(&self) -> bool {
        self.debounce.devido() && self.estado == EstadoDePersistencia::Normal
    }

    /// Instante (ms) da próxima descarga agendada, para pedir redesenho.
    #[must_use]
    pub fn proxima_descarga_ms(&self) -> Option<i64> {
        self.debounce.prazo_ms()
    }

    /// Descarrega se o debounce venceu. Chame a cada quadro (ou num timer).
    ///
    /// Em modo sessão não faz nada: só [`tentar_de_novo`](Self::tentar_de_novo) e
    /// [`descarregar`](Self::descarregar) (fechamento) falam com o armazenamento que falhou.
    pub async fn sincronizar(&mut self) -> Option<RelatorioDeDescarga> {
        if self.descarga_devida() {
            Some(self.descarregar().await)
        } else {
            None
        }
    }

    /// Descarrega agora (fechamento, troca de perfil, importação): uma transação curta com
    /// tudo o que está pendente. Conflitos seguem a [`PoliticaDeConflito`] (retry limitado).
    /// Falha do armazenamento vira modo sessão, sem perder as alterações.
    pub async fn descarregar(&mut self) -> RelatorioDeDescarga {
        let mut relatorio = RelatorioDeDescarga::default();
        for _ in 0..RODADAS_MAXIMAS {
            let (gravacoes, apagar) = self.store.lote_pendente();
            if gravacoes.is_empty() && apagar.is_empty() {
                break;
            }
            if !gravacoes.is_empty() {
                match self.armazenamento.gravar_lote(&gravacoes).await {
                    Ok(desfechos) => self.aplicar_desfechos(&gravacoes, desfechos, &mut relatorio),
                    Err(e) => return self.falhar(e, relatorio),
                }
            }
            if !apagar.is_empty() {
                match self.armazenamento.apagar(&apagar).await {
                    Ok(_) => {
                        for c in &apagar {
                            self.store.confirmar_remocao(c);
                        }
                        relatorio.apagadas += apagar.len();
                    }
                    Err(e) => return self.falhar(e, relatorio),
                }
            }
        }
        if self.store.tem_pendentes() {
            // Conflitos que não assentaram nas rodadas: tenta de novo no próximo prazo.
            self.debounce.tocar();
        } else {
            self.debounce.limpar();
        }
        if matches!(self.estado, EstadoDePersistencia::Sessao { .. }) && relatorio.ok() {
            self.estado = EstadoDePersistencia::Normal;
            self.avisos.push(Aviso::PersistenciaRestaurada {
                gravadas: relatorio.gravadas + relatorio.apagadas,
            });
        }
        relatorio
    }

    fn falhar(
        &mut self,
        erro: ErroDeArmazenamento,
        mut relatorio: RelatorioDeDescarga,
    ) -> RelatorioDeDescarga {
        self.entrar_em_sessao(erro.clone());
        relatorio.erro = Some(erro);
        relatorio
    }

    fn aplicar_desfechos(
        &mut self,
        gravacoes: &[Gravacao],
        desfechos: Vec<Desfecho>,
        relatorio: &mut RelatorioDeDescarga,
    ) {
        for (g, desfecho) in gravacoes.iter().zip(desfechos) {
            let chave = &g.registro.chave;
            match desfecho {
                Desfecho::Aplicada => {
                    self.store.confirmar_gravacao(chave, g.registro.revisao);
                    relatorio.gravadas += 1;
                }
                Desfecho::Conflito(Some(remoto))
                    if remoto.valor == g.registro.valor
                        && remoto.versao_valor == g.registro.versao_valor =>
                {
                    // Já estava lá igual (por exemplo, o commit anterior cuja confirmação se
                    // perdeu): nada a reescrever.
                    self.store.adotar(&remoto);
                    relatorio.gravadas += 1;
                }
                Desfecho::Conflito(remoto) => {
                    relatorio.conflitos.push(chave.clone());
                    match (self.politica, remoto) {
                        (PoliticaDeConflito::Rebase, remoto) => {
                            self.store.rebase(chave, remoto.as_ref());
                            self.avisos.push(Aviso::ConflitoReescrito(chave.clone()));
                        }
                        (PoliticaDeConflito::ManterRemoto, Some(remoto)) => {
                            self.store.adotar(&remoto);
                            self.avisos
                                .push(Aviso::ConflitoAdotadoDoRemoto(chave.clone()));
                        }
                        (PoliticaDeConflito::ManterRemoto, None) => {
                            self.store.esquecer(chave);
                            self.avisos
                                .push(Aviso::ConflitoAdotadoDoRemoto(chave.clone()));
                        }
                    }
                }
            }
        }
    }

    /// "Tentar de novo" depois de uma falha: relê o armazenamento, reconcilia as alterações da
    /// sessão (validadas na gravação) com a fonte autoritativa e descarrega.
    pub async fn tentar_de_novo(&mut self) -> RelatorioDeDescarga {
        match self
            .armazenamento
            .ler_tudo(&self.base.app_id, &self.base.perfil_id)
            .await
        {
            Err(e) => self.falhar(e, RelatorioDeDescarga::default()),
            Ok(leitura) => {
                if !leitura.invalidos.is_empty() {
                    self.avisos
                        .push(Aviso::ValoresInvalidosIgnorados(leitura.invalidos));
                }
                let divergentes = self.store.reconciliar(&self.base, &leitura.registros);
                if !divergentes.is_empty() {
                    self.avisos
                        .push(Aviso::SessaoSobrescreveuArmazenamento(divergentes));
                }
                let migrados = self.store.migrar_guids(&self.registro);
                if migrados > 0 {
                    self.avisos.push(Aviso::GuidsMigrados(migrados));
                }
                let estava_em_sessao = matches!(self.estado, EstadoDePersistencia::Sessao { .. });
                if estava_em_sessao && !self.store.tem_pendentes() {
                    self.estado = EstadoDePersistencia::Normal;
                    self.avisos
                        .push(Aviso::PersistenciaRestaurada { gravadas: 0 });
                }
                self.descarregar().await
            }
        }
    }

    /// Fechamento normal: descarrega e devolve o backend. Se falhar, as alterações da sessão
    /// ficam em [`RelatorioDeDescarga::erro`]; a casca deve oferecer exportar antes de sair.
    pub async fn encerrar(mut self) -> (RelatorioDeDescarga, A) {
        let relatorio = self.descarregar().await;
        (relatorio, self.armazenamento)
    }

    /// Troca de perfil: descarrega o perfil atual e carrega o novo.
    ///
    /// # Errors
    /// Devolve o relatório da descarga se algo ficou pendente (a troca não acontece; ofereça
    /// tentar de novo ou exportar).
    pub async fn trocar_perfil(
        &mut self,
        perfil_id: impl Into<String>,
    ) -> Result<(), RelatorioDeDescarga> {
        let relatorio = self.descarregar().await;
        if self.store.tem_pendentes() {
            return Err(relatorio);
        }
        self.base.perfil_id = perfil_id.into();
        self.store = Preferencias::novo(self.relogio.clone());
        self.debounce.limpar();
        self.carregar().await;
        Ok(())
    }

    // ---- exportar, importar, legado -------------------------------------------------------

    /// O snapshot do app e perfil ativos.
    #[must_use]
    pub fn exportar(&self, ambiente: &str) -> Snapshot {
        self.store.exportar(&self.base, ambiente)
    }

    /// O JSON para "Baixar preferências". Funciona mesmo com o armazenamento fora do ar.
    #[must_use]
    pub fn exportar_json(&self, ambiente: &str) -> String {
        self.exportar(ambiente).para_json()
    }

    /// Valida e migra o arquivo e mostra o que mudaria (chaves afetadas e conflitos), sem
    /// gravar. Sem `opcoes.destino`, o destino é o app e perfil ativos.
    ///
    /// # Errors
    /// [`ErroDeSnapshot`] (JSON inválido, não é preferência do Bancada, formato incompatível).
    pub fn planejar_importacao_json(
        &self,
        json: &str,
        opcoes: &OpcoesDeImportacao,
    ) -> Result<PlanoDeImportacao, ErroDeSnapshot> {
        let snapshot = Snapshot::de_json(json)?;
        let opcoes = OpcoesDeImportacao {
            destino: Some(opcoes.destino.clone().unwrap_or_else(|| self.base.clone())),
        };
        Ok(self
            .store
            .planejar_importacao(&self.registro, &snapshot, &opcoes))
    }

    /// Aplica o plano e persiste numa transação. Com o armazenamento fora do ar, vale na
    /// sessão, com o mesmo aviso de temporariedade.
    pub async fn aplicar_importacao(
        &mut self,
        plano: PlanoDeImportacao,
        escolha: &EscolhaDeConflitos,
    ) -> (RelatorioDeImportacao, RelatorioDeDescarga) {
        let relatorio = self.store.aplicar_importacao(plano, escolha);
        let descarga = self.descarregar().await;
        (relatorio, descarga)
    }

    /// Migra o JSON antigo da casca (ou outro `mapa`) para o escopo `App` ativo e persiste.
    ///
    /// # Errors
    /// [`ErroDeLegado`].
    pub async fn migrar_legado(
        &mut self,
        mapa: &MapaDeLegado,
        legado: &Value,
    ) -> Result<(ResultadoDeLegado, RelatorioDeDescarga), ErroDeLegado> {
        let resultado = self
            .store
            .migrar_legado(&self.registro, mapa, legado, &self.base)?;
        let descarga = self.descarregar().await;
        Ok((resultado, descarga))
    }
}

impl OrigemDoValor {
    /// A origem é de um valor guardado e usado.
    #[must_use]
    pub const fn usou_guardado(self) -> bool {
        matches!(self, Self::Guardado | Self::Migrado)
    }
}
