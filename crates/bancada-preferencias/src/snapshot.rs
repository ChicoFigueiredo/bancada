//! Snapshot JSON portátil: exportar, planejar a importação (validar, migrar, achar conflitos) e
//! aplicar com a escolha do usuário. Idempotente.

use crate::declaracao::MotivoDeRecusa;
use crate::escopo::{Chave, Escopo, EscopoBase, TipoEscopo};
use crate::guid::Guid;
use crate::registro::RegistroDePreferencias;
use crate::store::Preferencias;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Versão do formato do arquivo que este crate escreve e entende.
pub const FORMATO_ATUAL: u32 = 1;
const TIPO_DO_ARQUIVO: &str = "bancada.preferencias";

/// Uma preferência tipada no arquivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemSnapshot {
    /// Tipo do escopo.
    pub escopo_tipo: TipoEscopo,
    /// Id do documento/workspace/dispositivo (vazio em `app`).
    #[serde(default)]
    pub escopo_id: String,
    /// GUID do componente.
    pub componente_guid: Guid,
    /// Propriedade.
    pub propriedade: String,
    /// Versão do formato do valor.
    pub versao_valor: u32,
    /// O valor.
    pub valor: Value,
}

/// O arquivo de preferências: versão de formato, escopo e preferências tipadas.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    /// Sempre `bancada.preferencias`.
    pub tipo: String,
    /// Versão do formato do arquivo.
    pub formato: u32,
    /// Quando foi gerado (ms Unix).
    pub gerado_em: i64,
    /// Quem gerou (`desktop`, `navegador`...), só informativo.
    #[serde(default)]
    pub ambiente: String,
    /// App e perfil de origem.
    pub escopo: EscopoBase,
    /// As preferências.
    pub preferencias: Vec<ItemSnapshot>,
}

/// Arquivo que não dá para usar.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDeSnapshot {
    /// Não é JSON.
    #[error("o arquivo não é um JSON válido: {0}")]
    JsonInvalido(String),
    /// É JSON, mas não um arquivo de preferências do Bancada.
    #[error("o arquivo não é um arquivo de preferências do Bancada")]
    NaoEhSnapshot,
    /// Formato de arquivo mais novo que este app entende; nada é importado.
    #[error(
        "formato {encontrado} não suportado (este app entende até {suportado}); atualize o app"
    )]
    FormatoIncompativel {
        /// Formato do arquivo.
        encontrado: u32,
        /// Maior formato conhecido.
        suportado: u32,
    },
    /// Formato conhecido, mas campos ausentes ou com tipo errado.
    #[error("arquivo de preferências malformado: {0}")]
    Malformado(String),
}

impl Snapshot {
    /// Lê e confere o arquivo (tipo e formato) antes de olhar as preferências.
    ///
    /// # Errors
    /// [`ErroDeSnapshot`].
    pub fn de_json(texto: &str) -> Result<Self, ErroDeSnapshot> {
        let valor: Value =
            serde_json::from_str(texto).map_err(|e| ErroDeSnapshot::JsonInvalido(e.to_string()))?;
        if valor.get("tipo").and_then(Value::as_str) != Some(TIPO_DO_ARQUIVO) {
            return Err(ErroDeSnapshot::NaoEhSnapshot);
        }
        let formato = valor
            .get("formato")
            .and_then(Value::as_u64)
            .ok_or(ErroDeSnapshot::NaoEhSnapshot)?;
        let formato = u32::try_from(formato).unwrap_or(u32::MAX);
        if formato > FORMATO_ATUAL {
            return Err(ErroDeSnapshot::FormatoIncompativel {
                encontrado: formato,
                suportado: FORMATO_ATUAL,
            });
        }
        if formato == 0 {
            return Err(ErroDeSnapshot::NaoEhSnapshot);
        }
        serde_json::from_value(valor).map_err(|e| ErroDeSnapshot::Malformado(e.to_string()))
    }

    /// JSON legível (indentado).
    #[must_use]
    pub fn para_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }
}

/// Destino e opções da importação.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpcoesDeImportacao {
    /// App e perfil de destino; `None` usa os do arquivo.
    pub destino: Option<EscopoBase>,
}

/// Uma preferência pronta para gravar (já migrada e validada).
#[derive(Debug, Clone, PartialEq)]
pub struct ItemPlanejado {
    /// Chave no destino.
    pub chave: Chave,
    /// Versão do valor.
    pub versao_valor: u32,
    /// Valor.
    pub valor: Value,
}

/// Valor diferente do que já está guardado.
#[derive(Debug, Clone, PartialEq)]
pub struct ConflitoDeImportacao {
    /// O que o arquivo traz.
    pub do_arquivo: ItemPlanejado,
    /// O que está guardado hoje.
    pub atual: Value,
}

/// Item do arquivo que não foi aproveitado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recusa {
    /// `guid.propriedade` do item.
    pub item: String,
    /// Por quê.
    pub motivo: MotivoDeRecusa,
}

/// O que a importação faria, sem fazer: a UI mostra as chaves afetadas.
#[derive(Debug, Clone, PartialEq)]
pub struct PlanoDeImportacao {
    /// App e perfil de destino.
    pub destino: EscopoBase,
    /// Chaves que ainda não existem no destino.
    pub novas: Vec<ItemPlanejado>,
    /// Chaves com valor diferente do guardado.
    pub conflitos: Vec<ConflitoDeImportacao>,
    /// Chaves cujo valor já é igual (importar de novo é idempotente).
    pub identicas: usize,
    /// Itens recusados (versão incompatível, valor inválido...).
    pub recusadas: Vec<Recusa>,
    /// Quantos itens não constam no registro deste app: são preservados como vieram.
    pub desconhecidas: usize,
}

/// Escolha para um conflito.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscolhaDeConflito {
    /// Manter o valor atual.
    ManterAtuais,
    /// Importar o valor do arquivo.
    ImportarDoArquivo,
}

/// Escolha geral e exceções por chave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EscolhaDeConflitos {
    /// Vale para as chaves sem exceção.
    pub padrao: EscolhaDeConflito,
    /// Exceções por chave.
    pub por_chave: BTreeMap<Chave, EscolhaDeConflito>,
}

impl EscolhaDeConflitos {
    /// Mantém todos os valores atuais.
    #[must_use]
    pub fn manter_atuais() -> Self {
        Self {
            padrao: EscolhaDeConflito::ManterAtuais,
            por_chave: BTreeMap::new(),
        }
    }

    /// Importa todos os valores do arquivo.
    #[must_use]
    pub fn importar_do_arquivo() -> Self {
        Self {
            padrao: EscolhaDeConflito::ImportarDoArquivo,
            por_chave: BTreeMap::new(),
        }
    }

    fn para(&self, chave: &Chave) -> EscolhaDeConflito {
        self.por_chave.get(chave).copied().unwrap_or(self.padrao)
    }
}

/// O que a importação fez.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RelatorioDeImportacao {
    /// Chaves gravadas (novas mais conflitos resolvidos pelo arquivo).
    pub gravadas: usize,
    /// Conflitos resolvidos a favor do valor atual.
    pub mantidas: usize,
    /// Chaves que já eram iguais.
    pub identicas: usize,
    /// Itens recusados.
    pub recusadas: Vec<Recusa>,
    /// Chaves que estavam em conflito.
    pub chaves_em_conflito: Vec<Chave>,
}

impl Preferencias {
    /// Exporta o app e perfil (todos os escopos, inclusive valores de GUIDs que este build não
    /// conhece: nada é perdido na ida e volta).
    #[must_use]
    pub fn exportar(&self, base: &EscopoBase, ambiente: &str) -> Snapshot {
        let preferencias = self
            .registros_de(base)
            .into_iter()
            .map(|r| ItemSnapshot {
                escopo_tipo: r.chave.escopo.tipo,
                escopo_id: r.chave.escopo.escopo_id,
                componente_guid: r.chave.guid,
                propriedade: r.chave.propriedade,
                versao_valor: r.versao_valor,
                valor: r.valor,
            })
            .collect();
        Snapshot {
            tipo: TIPO_DO_ARQUIVO.to_owned(),
            formato: FORMATO_ATUAL,
            gerado_em: self.relogio().agora_ms(),
            ambiente: ambiente.to_owned(),
            escopo: base.clone(),
            preferencias,
        }
    }

    /// Valida e migra cada item do snapshot contra o `registro` e compara com o guardado.
    /// Não altera o store.
    #[must_use]
    pub fn planejar_importacao(
        &self,
        registro: &RegistroDePreferencias,
        snapshot: &Snapshot,
        opcoes: &OpcoesDeImportacao,
    ) -> PlanoDeImportacao {
        let destino = opcoes
            .destino
            .clone()
            .unwrap_or_else(|| snapshot.escopo.clone());
        let mut plano = PlanoDeImportacao {
            destino: destino.clone(),
            novas: Vec::new(),
            conflitos: Vec::new(),
            identicas: 0,
            recusadas: Vec::new(),
            desconhecidas: 0,
        };
        for item in &snapshot.preferencias {
            let nome = format!("{}.{}", item.componente_guid, item.propriedade);
            if item.versao_valor == 0 {
                plano.recusadas.push(Recusa {
                    item: nome,
                    motivo: MotivoDeRecusa::MigracaoImpossivel,
                });
                continue;
            }
            let (versao, valor) = match registro.descritor(&item.componente_guid, &item.propriedade)
            {
                Some(d) => match d.normalizar(item.versao_valor, &item.valor) {
                    Ok(v) => (d.versao, v),
                    Err(motivo) => {
                        plano.recusadas.push(Recusa { item: nome, motivo });
                        continue;
                    }
                },
                None => {
                    plano.desconhecidas += 1;
                    (item.versao_valor, item.valor.clone())
                }
            };
            let escopo_id = if item.escopo_tipo == TipoEscopo::Perfil {
                destino.perfil_id.clone()
            } else {
                item.escopo_id.clone()
            };
            let chave = Chave::nova(
                Escopo {
                    app_id: destino.app_id.clone(),
                    perfil_id: destino.perfil_id.clone(),
                    tipo: item.escopo_tipo,
                    escopo_id,
                },
                item.componente_guid,
                item.propriedade.clone(),
            );
            let planejado = ItemPlanejado {
                chave,
                versao_valor: versao,
                valor,
            };
            match self.valor_bruto(&planejado.chave) {
                None => plano.novas.push(planejado),
                Some((v, atual)) if v == planejado.versao_valor && *atual == planejado.valor => {
                    plano.identicas += 1;
                }
                Some((_, atual)) => plano.conflitos.push(ConflitoDeImportacao {
                    atual: atual.clone(),
                    do_arquivo: planejado,
                }),
            }
        }
        plano
    }

    /// Aplica o plano em memória (todo ou nada: tudo já foi validado). As chaves ficam
    /// pendentes; quem persiste grava tudo numa só transação.
    pub fn aplicar_importacao(
        &mut self,
        plano: PlanoDeImportacao,
        escolha: &EscolhaDeConflitos,
    ) -> RelatorioDeImportacao {
        let mut relatorio = RelatorioDeImportacao {
            identicas: plano.identicas,
            recusadas: plano.recusadas,
            ..RelatorioDeImportacao::default()
        };
        for item in plano.novas {
            self.definir(item.chave, item.versao_valor, item.valor);
            relatorio.gravadas += 1;
        }
        for c in plano.conflitos {
            relatorio
                .chaves_em_conflito
                .push(c.do_arquivo.chave.clone());
            match escolha.para(&c.do_arquivo.chave) {
                EscolhaDeConflito::ManterAtuais => relatorio.mantidas += 1,
                EscolhaDeConflito::ImportarDoArquivo => {
                    let i = c.do_arquivo;
                    self.definir(i.chave, i.versao_valor, i.valor);
                    relatorio.gravadas += 1;
                }
            }
        }
        relatorio
    }
}
