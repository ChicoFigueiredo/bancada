//! Migração de formatos antigos por mapa explícito. Hoje: o JSON de `bancada_casca::Preferencias`
//! (lido só como `serde_json::Value`, sem depender da casca).

use crate::casca::{self, BACKUP_DO_LEGADO_CASCA, ID_LEGADO_CASCA, MARCA_DE_MIGRACAO_CASCA};
use crate::declaracao::Declaracao;
use crate::escopo::{Chave, Escopo, EscopoBase, TipoEscopo};
use crate::guid::Guid;
use crate::registro::RegistroDePreferencias;
use crate::snapshot::{
    EscolhaDeConflitos, FORMATO_ATUAL, ItemSnapshot, OpcoesDeImportacao, Recusa, Snapshot,
};
use crate::store::Preferencias;
use serde_json::{Map, Value, json};

/// Uma regra: de qual campo do JSON antigo para qual preferência nova.
#[derive(Debug, Clone, Copy)]
pub struct RegraDeLegado {
    /// Nome do campo no JSON antigo.
    pub campo: &'static str,
    /// GUID de destino.
    pub guid: Guid,
    /// Propriedade de destino.
    pub propriedade: &'static str,
    /// Versão do valor produzido.
    pub versao: u32,
    /// Converte o valor antigo no novo; `None` ignora o campo (vale o padrão).
    pub converter: fn(&Value) -> Option<Value>,
}

/// Mapa explícito de um formato antigo.
#[derive(Debug, Clone)]
pub struct MapaDeLegado {
    /// Id estável do mapa (nome da marca de migração).
    pub id: &'static str,
    /// Regras campo a campo.
    pub regras: Vec<RegraDeLegado>,
    /// Campos conhecidos que de propósito não migram (estado efêmero).
    pub ignorados_de_proposito: &'static [&'static str],
    marca: Declaracao<Value>,
    backup: Declaracao<Value>,
}

fn copiar_nao_nulo(v: &Value) -> Option<Value> {
    (!v.is_null()).then(|| v.clone())
}

fn copiar_numero(v: &Value) -> Option<Value> {
    v.is_number().then(|| v.clone())
}

fn copiar_texto(v: &Value) -> Option<Value> {
    v.is_string().then(|| v.clone())
}

fn copiar_objeto(v: &Value) -> Option<Value> {
    v.is_object().then(|| v.clone())
}

/// O antigo `confortavel` (32 px) é o novo `padrao`; `compacta` segue igual.
fn densidade(v: &Value) -> Option<Value> {
    match v.as_str()? {
        "confortavel" => Some(json!("padrao")),
        "compacta" => Some(json!("compacta")),
        _ => None,
    }
}

impl MapaDeLegado {
    /// O mapa do JSON de `bancada_casca::Preferencias`.
    #[must_use]
    pub fn casca() -> Self {
        let r = |campo, guid, propriedade, converter| RegraDeLegado {
            campo,
            guid,
            propriedade,
            versao: 1,
            converter,
        };
        Self {
            id: ID_LEGADO_CASCA,
            regras: vec![
                r("tema", casca::GUID_TEMA_DA_UI, "tema", copiar_texto),
                r(
                    "densidade",
                    casca::GUID_DENSIDADE_DA_UI,
                    "densidade",
                    densidade,
                ),
                r("escala", casca::GUID_ESCALA_DA_UI, "escala", copiar_numero),
                r(
                    "modo_ribbon",
                    casca::GUID_MODO_DO_RIBBON,
                    "modo",
                    copiar_texto,
                ),
                r(
                    "ancora_notificacoes",
                    casca::GUID_ANCORA_DE_NOTIFICACOES,
                    "ancora",
                    copiar_texto,
                ),
                r(
                    "expiracao_notificacoes_s",
                    casca::GUID_EXPIRACAO_DE_NOTIFICACOES,
                    "expiracao_s",
                    copiar_numero,
                ),
                r(
                    "estilo_menu",
                    casca::GUID_ESTILO_DO_MENU,
                    "estilo",
                    copiar_texto,
                ),
                r(
                    "menu_aberto",
                    casca::GUID_MENU_ABERTO,
                    "aberto",
                    copiar_objeto,
                ),
                r(
                    "paineis_visiveis",
                    casca::GUID_PAINEIS_VISIVEIS,
                    "visiveis",
                    copiar_objeto,
                ),
                r("dock", casca::GUID_LAYOUT_DO_DOCK, "layout", copiar_objeto),
                r("janela", casca::GUID_JANELA, "janela", copiar_objeto),
                r(
                    "ultima_rota",
                    casca::GUID_ULTIMA_ROTA,
                    "rota",
                    copiar_nao_nulo,
                ),
            ],
            ignorados_de_proposito: &["tela_cheia", "modo_foco"],
            marca: MARCA_DE_MIGRACAO_CASCA,
            backup: BACKUP_DO_LEGADO_CASCA,
        }
    }
}

/// O que a migração fez.
#[derive(Debug, Clone, PartialEq)]
pub enum ResultadoDeLegado {
    /// A marca de migração já existe: nada foi feito.
    JaMigrado,
    /// Migrou.
    Migrado(RelatorioDeLegado),
}

/// Detalhe de uma migração feita.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RelatorioDeLegado {
    /// Campos antigos que viraram preferência nova.
    pub importadas: Vec<String>,
    /// Campos que já tinham escolha no formato novo e por isso ficaram como estavam.
    pub mantidas_do_novo_formato: Vec<String>,
    /// Campos do arquivo antigo que o mapa não conhece (preservados no backup e na marca).
    pub desconhecidas: Vec<String>,
    /// Campos conhecidos cujo valor não serviu (tipo errado, valor inválido).
    pub recusadas: Vec<Recusa>,
}

/// Erro de migração de legado.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroDeLegado {
    /// A fonte antiga não é um objeto JSON.
    #[error("a fonte antiga não é um objeto JSON")]
    NaoEhObjeto,
}

impl Preferencias {
    /// Migra o JSON antigo para o escopo `App` de `base`. Idempotente (marca de migração),
    /// com prioridade para a escolha já salva no formato novo. Guarda a fonte intacta como
    /// backup, preserva chaves desconhecidas e escreve a marca junto dos dados: tudo fica
    /// pendente e vai na mesma transação.
    ///
    /// # Errors
    /// [`ErroDeLegado::NaoEhObjeto`].
    pub fn migrar_legado(
        &mut self,
        registro: &RegistroDePreferencias,
        mapa: &MapaDeLegado,
        legado: &Value,
        base: &EscopoBase,
    ) -> Result<ResultadoDeLegado, ErroDeLegado> {
        let objeto = legado.as_object().ok_or(ErroDeLegado::NaoEhObjeto)?;
        let escopo = Escopo::app(&base.app_id, &base.perfil_id);
        if self
            .valor_bruto(&Chave::nova(escopo.clone(), mapa.marca.guid, mapa.id))
            .is_some()
        {
            return Ok(ResultadoDeLegado::JaMigrado);
        }

        let mut itens = Vec::new();
        let mut campos_por_item = Vec::new();
        let mut desconhecidas = Map::new();
        for (campo, valor) in objeto {
            // Campo ausente (`null`) e estado efêmero não migram; seguem no backup.
            if valor.is_null() || mapa.ignorados_de_proposito.contains(&campo.as_str()) {
                continue;
            }
            let Some(regra) = mapa.regras.iter().find(|r| r.campo == campo) else {
                desconhecidas.insert(campo.clone(), valor.clone());
                continue;
            };
            if let Some(novo) = (regra.converter)(valor) {
                itens.push(ItemSnapshot {
                    escopo_tipo: TipoEscopo::App,
                    escopo_id: String::new(),
                    componente_guid: regra.guid,
                    propriedade: regra.propriedade.to_owned(),
                    versao_valor: regra.versao,
                    valor: novo,
                });
                campos_por_item.push(campo.clone());
            } else {
                desconhecidas.insert(campo.clone(), valor.clone());
            }
        }
        let snapshot = Snapshot {
            tipo: "bancada.preferencias".to_owned(),
            formato: FORMATO_ATUAL,
            gerado_em: self.relogio().agora_ms(),
            ambiente: "legado".to_owned(),
            escopo: base.clone(),
            preferencias: itens,
        };
        let opcoes = OpcoesDeImportacao {
            destino: Some(base.clone()),
        };
        let plano = self.planejar_importacao(registro, &snapshot, &opcoes);

        let mut relatorio = RelatorioDeLegado::default();
        let campo_de = |chave: &Chave| {
            snapshot
                .preferencias
                .iter()
                .position(|i| i.componente_guid == chave.guid && i.propriedade == chave.propriedade)
                .and_then(|p| campos_por_item.get(p).cloned())
                .unwrap_or_default()
        };
        for n in &plano.novas {
            relatorio.importadas.push(campo_de(&n.chave));
        }
        for c in &plano.conflitos {
            relatorio
                .mantidas_do_novo_formato
                .push(campo_de(&c.do_arquivo.chave));
        }
        for r in &plano.recusadas {
            let campo = snapshot
                .preferencias
                .iter()
                .position(|i| format!("{}.{}", i.componente_guid, i.propriedade) == r.item)
                .and_then(|p| campos_por_item.get(p).cloned())
                .unwrap_or_else(|| r.item.clone());
            relatorio.recusadas.push(Recusa {
                item: campo,
                motivo: r.motivo.clone(),
            });
        }
        // A escolha já salva no formato novo tem prioridade.
        self.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais());

        relatorio.desconhecidas = desconhecidas.keys().cloned().collect();
        let agora = self.relogio().agora_ms();
        self.definir(
            Chave::nova(escopo.clone(), mapa.backup.guid, mapa.id),
            mapa.backup.versao,
            legado.clone(),
        );
        // A marca é a última a entrar: só existe se o resto entrou.
        self.definir(
            Chave::nova(escopo, mapa.marca.guid, mapa.id),
            mapa.marca.versao,
            json!({
                "mapa": mapa.id,
                "migrado_em": agora,
                "importadas": relatorio.importadas,
                "mantidas_do_novo_formato": relatorio.mantidas_do_novo_formato,
                "desconhecidas": Value::Object(desconhecidas),
            }),
        );
        Ok(ResultadoDeLegado::Migrado(relatorio))
    }
}
