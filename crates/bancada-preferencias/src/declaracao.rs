//! Declaração tipada de uma preferência (opt-in do componente) e como um valor guardado é
//! resolvido contra ela.

use crate::guid::Guid;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::fmt;
use std::marker::PhantomData;

/// Migrador sem degraus: toda versão antiga cai no padrão.
#[must_use]
pub fn sem_migracao(_versao_guardada: u32, _valor: &Value) -> Option<Value> {
    None
}

/// Declaração de uma preferência: GUID estável, propriedade, versão do valor, padrão,
/// validador e migrador. Só ponteiros de função: pode viver em uma `const`.
///
/// O `migrador` recebe a versão guardada (menor que `versao`) e o JSON guardado e devolve o JSON
/// na versão atual, ou `None` se não souber migrar (vale o padrão).
pub struct Declaracao<T> {
    /// GUID fixo (ou v5) do componente.
    pub guid: Guid,
    /// Nome da propriedade dentro do componente.
    pub propriedade: &'static str,
    /// Versão do formato do valor; sempre maior que zero.
    pub versao: u32,
    /// Valor padrão.
    pub padrao: fn() -> T,
    /// Aceita ou recusa um valor já tipado.
    pub validador: fn(&T) -> bool,
    /// Leva valores de versões anteriores à atual.
    pub migrador: fn(u32, &Value) -> Option<Value>,
    /// GUIDs que este componente já teve: valores guardados neles migram para `guid`.
    pub guids_anteriores: &'static [Guid],
    marca: PhantomData<fn() -> T>,
}

impl<T> Clone for Declaracao<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> Copy for Declaracao<T> {}

impl<T> fmt::Debug for Declaracao<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Declaracao")
            .field("guid", &self.guid)
            .field("propriedade", &self.propriedade)
            .field("versao", &self.versao)
            .finish_non_exhaustive()
    }
}

impl<T> Declaracao<T> {
    /// Nova declaração, sem migrador e sem GUIDs anteriores.
    ///
    /// # Panics
    /// Se `versao` for zero (em `const`, vira erro de compilação).
    #[must_use]
    pub const fn nova(
        guid: Guid,
        propriedade: &'static str,
        versao: u32,
        padrao: fn() -> T,
        validador: fn(&T) -> bool,
    ) -> Self {
        assert!(versao > 0, "a versão do valor deve ser maior que zero");
        Self {
            guid,
            propriedade,
            versao,
            padrao,
            validador,
            migrador: sem_migracao,
            guids_anteriores: &[],
            marca: PhantomData,
        }
    }

    /// Define o migrador de versão.
    #[must_use]
    pub const fn com_migrador(mut self, migrador: fn(u32, &Value) -> Option<Value>) -> Self {
        self.migrador = migrador;
        self
    }

    /// Declara GUIDs antigos do componente (GUID migrado).
    #[must_use]
    pub const fn com_guids_anteriores(mut self, anteriores: &'static [Guid]) -> Self {
        self.guids_anteriores = anteriores;
        self
    }
}

/// De onde veio o valor devolvido por uma leitura.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrigemDoValor {
    /// Valor guardado, válido, na versão atual.
    Guardado,
    /// Valor guardado numa versão anterior e migrado em memória (o guardado segue intacto).
    Migrado,
    /// Nada guardado: padrão.
    Padrao,
    /// Guardado, mas inválido (opção removida, tipo errado, fora da faixa): padrão, sem
    /// sobrescrever o guardado. A UI pode avisar quando isso afeta claramente o fluxo.
    Invalido,
    /// Guardado por versão mais nova do app (rollback): padrão, sem sobrescrever.
    DeVersaoMaisNova,
}

impl OrigemDoValor {
    /// Houve um valor guardado que não pôde ser usado.
    #[must_use]
    pub const fn guardado_ignorado(self) -> bool {
        matches!(self, Self::Invalido | Self::DeVersaoMaisNova)
    }
}

/// Valor resolvido e sua origem.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolvido<T> {
    /// O valor a usar.
    pub valor: T,
    /// De onde veio.
    pub origem: OrigemDoValor,
}

/// Por que um valor foi recusado (importação, migração de legado).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MotivoDeRecusa {
    /// Versão do valor maior que a que este app entende.
    VersaoMaisNova {
        /// Versão do valor.
        encontrada: u32,
        /// Versão declarada.
        suportada: u32,
    },
    /// Versão antiga e o migrador não soube migrar.
    MigracaoImpossivel,
    /// Não deserializa para o tipo declarado.
    TipoIncompativel,
    /// Deserializa, mas o validador recusa.
    ValorInvalido,
}

impl fmt::Display for MotivoDeRecusa {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::VersaoMaisNova {
                encontrada,
                suportada,
            } => write!(
                f,
                "valor na versão {encontrada}, mas este app só entende até {suportada}"
            ),
            Self::MigracaoImpossivel => f.write_str("não há migração para a versão do valor"),
            Self::TipoIncompativel => f.write_str("o valor não tem o tipo esperado"),
            Self::ValorInvalido => f.write_str("o valor não passou na validação"),
        }
    }
}

/// Serializa para JSON normalizando números (um `f32` vira `1.1`, não `1.100000023841858`).
pub(crate) fn para_json<T: Serialize + ?Sized>(valor: &T) -> Option<Value> {
    let texto = serde_json::to_string(valor).ok()?;
    serde_json::from_str(&texto).ok()
}

impl<T: Serialize + DeserializeOwned> Declaracao<T> {
    /// Leva o JSON guardado (na `versao_guardada`) à versão atual e confere tipo e validador.
    /// Devolve o valor tipado e se foi preciso migrar.
    ///
    /// # Errors
    /// [`MotivoDeRecusa`] se não for aproveitável.
    pub fn conferir(
        &self,
        versao_guardada: u32,
        valor: &Value,
    ) -> Result<(T, bool), MotivoDeRecusa> {
        let (json, migrado) = if versao_guardada == self.versao {
            (valor.clone(), false)
        } else if versao_guardada > self.versao {
            return Err(MotivoDeRecusa::VersaoMaisNova {
                encontrada: versao_guardada,
                suportada: self.versao,
            });
        } else {
            let migrado = (self.migrador)(versao_guardada, valor)
                .ok_or(MotivoDeRecusa::MigracaoImpossivel)?;
            (migrado, true)
        };
        let tipado: T =
            serde_json::from_value(json).map_err(|_| MotivoDeRecusa::TipoIncompativel)?;
        if (self.validador)(&tipado) {
            Ok((tipado, migrado))
        } else {
            Err(MotivoDeRecusa::ValorInvalido)
        }
    }

    /// Resolve o valor guardado (ou a falta dele) contra esta declaração.
    #[must_use]
    pub fn resolver(&self, guardado: Option<(u32, &Value)>) -> Resolvido<T> {
        let Some((versao, json)) = guardado else {
            return Resolvido {
                valor: (self.padrao)(),
                origem: OrigemDoValor::Padrao,
            };
        };
        match self.conferir(versao, json) {
            Ok((valor, migrado)) => Resolvido {
                valor,
                origem: if migrado {
                    OrigemDoValor::Migrado
                } else {
                    OrigemDoValor::Guardado
                },
            },
            Err(MotivoDeRecusa::VersaoMaisNova { .. }) => Resolvido {
                valor: (self.padrao)(),
                origem: OrigemDoValor::DeVersaoMaisNova,
            },
            Err(_) => Resolvido {
                valor: (self.padrao)(),
                origem: OrigemDoValor::Invalido,
            },
        }
    }
}
