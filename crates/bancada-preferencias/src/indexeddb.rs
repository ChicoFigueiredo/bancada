//! Backend do navegador: IndexedDB.
//!
//! - Um *object store* por app (`prefs:<app_id>`), criado sob demanda numa atualização de versão.
//! - Chave composta (array): `[perfil_id, escopo_tipo, escopo_id, componente_guid, propriedade]`.
//! - Valor: objeto com os mesmos campos da tabela `ui_preferencia` (`valor_json` em texto).
//! - Escrita: uma transação `readwrite` por lote. Como transações `readwrite` do mesmo store se
//!   serializam entre abas, o compare-and-swap de revisão dentro dela é atômico entre abas.
//! - `navigator.storage.persist()` é pedido na primeira leitura, quando disponível.
//!
//! Este módulo só compila em `wasm32` e é verificado com `cargo check --target
//! wasm32-unknown-unknown`; a execução precisa de um navegador.

use crate::armazenamento::{
    Armazenamento, Desfecho, ErroDeArmazenamento, Gravacao, Leitura, Registro, TipoDeFalha,
};
use crate::escopo::{Chave, Escopo, TipoEscopo};
use crate::guid::Guid;
use js_sys::{Array, Function, Object, Promise, Reflect};
use serde_json::Value;
use std::cell::Cell;
use std::collections::BTreeSet;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::JsFuture;
use web_sys::{
    DomException, Event, IdbDatabase, IdbKeyRange, IdbRequest, IdbTransaction, IdbTransactionMode,
    IdbVersionChangeEvent,
};

/// Nome do banco IndexedDB (por origem).
pub const NOME_DO_BANCO: &str = "bancada-preferencias";

/// Backend IndexedDB.
#[derive(Debug)]
pub struct ArmazenamentoIndexedDb {
    nome_do_banco: String,
    banco: Option<IdbDatabase>,
    /// `true` quando outra aba pediu atualização de versão e esta conexão se fechou.
    fechado_por_outra_aba: Rc<Cell<bool>>,
    persistencia: Option<bool>,
}

impl Default for ArmazenamentoIndexedDb {
    fn default() -> Self {
        Self::novo()
    }
}

fn nome_do_store(app_id: &str) -> String {
    format!("prefs:{app_id}")
}

fn erro_js(valor: &JsValue) -> ErroDeArmazenamento {
    let nome = valor
        .dyn_ref::<DomException>()
        .map(DomException::name)
        .or_else(|| {
            Reflect::get(valor, &JsValue::from_str("name"))
                .ok()
                .and_then(|n| n.as_string())
        })
        .unwrap_or_default();
    let detalhe = valor
        .dyn_ref::<DomException>()
        .map(|e| format!("{nome}: {}", e.message()))
        .unwrap_or_else(|| format!("{nome} {valor:?}"));
    let tipo = match nome.as_str() {
        "QuotaExceededError" => TipoDeFalha::Cheio,
        "VersionError" => TipoDeFalha::VersaoIncompativel,
        "SecurityError" | "InvalidStateError" | "NotFoundError" | "UnknownError" => {
            TipoDeFalha::Indisponivel
        }
        "ReadOnlyError" => TipoDeFalha::SomenteLeitura,
        _ => TipoDeFalha::Outro,
    };
    ErroDeArmazenamento::novo(tipo, detalhe)
}

fn indisponivel(detalhe: &str) -> ErroDeArmazenamento {
    ErroDeArmazenamento::novo(TipoDeFalha::Indisponivel, detalhe)
}

/// Promessa que resolve com o resultado da requisição ou rejeita com o erro dela.
fn promessa_da_requisicao(req: &IdbRequest) -> Promise {
    let req = req.clone();
    Promise::new(&mut move |resolver: Function, rejeitar: Function| {
        let ok_req = req.clone();
        let ao_dar_certo = Closure::once_into_js(move |_: Event| {
            let resultado = ok_req.result().unwrap_or(JsValue::UNDEFINED);
            let _ = resolver.call1(&JsValue::NULL, &resultado);
        });
        let erro_req = req.clone();
        let ao_falhar = Closure::once_into_js(move |_: Event| {
            let erro = erro_req
                .error()
                .ok()
                .flatten()
                .map_or_else(|| JsValue::from_str("erro desconhecido"), JsValue::from);
            let _ = rejeitar.call1(&JsValue::NULL, &erro);
        });
        req.set_onsuccess(Some(ao_dar_certo.unchecked_ref()));
        req.set_onerror(Some(ao_falhar.unchecked_ref()));
    })
}

async fn aguardar(req: &IdbRequest) -> Result<JsValue, ErroDeArmazenamento> {
    JsFuture::from(promessa_da_requisicao(req))
        .await
        .map_err(|e| erro_js(&e))
}

/// Promessa que resolve quando a transação confirma e rejeita se abortar ou falhar. Deve ser
/// criada logo depois de abrir a transação, antes de qualquer `await`.
fn promessa_da_transacao(tx: &IdbTransaction) -> Promise {
    let tx = tx.clone();
    Promise::new(&mut move |resolver: Function, rejeitar: Function| {
        let ao_completar = Closure::once_into_js(move |_: Event| {
            let _ = resolver.call0(&JsValue::NULL);
        });
        let rejeitar_2 = rejeitar.clone();
        let tx_erro = tx.clone();
        let ao_abortar = Closure::once_into_js(move |_: Event| {
            let erro = tx_erro
                .error()
                .map_or_else(|| JsValue::from_str("transação abortada"), JsValue::from);
            let _ = rejeitar.call1(&JsValue::NULL, &erro);
        });
        let ao_falhar = Closure::once_into_js(move |_: Event| {
            let _ = rejeitar_2.call1(&JsValue::NULL, &JsValue::from_str("erro na transação"));
        });
        tx.set_oncomplete(Some(ao_completar.unchecked_ref()));
        tx.set_onabort(Some(ao_abortar.unchecked_ref()));
        tx.set_onerror(Some(ao_falhar.unchecked_ref()));
    })
}

fn chave_composta(c: &Chave) -> JsValue {
    let e = &c.escopo;
    Array::of5(
        &JsValue::from_str(&e.perfil_id),
        &JsValue::from_str(e.tipo.como_texto()),
        &JsValue::from_str(&e.escopo_id),
        &JsValue::from_str(&c.guid.to_string()),
        &JsValue::from_str(&c.propriedade),
    )
    .into()
}

fn definir(objeto: &Object, campo: &str, valor: &JsValue) {
    let _ = Reflect::set(objeto, &JsValue::from_str(campo), valor);
}

#[allow(clippy::cast_precision_loss)]
fn registro_para_js(r: &Registro) -> JsValue {
    let e = &r.chave.escopo;
    let o = Object::new();
    definir(&o, "app_id", &JsValue::from_str(&e.app_id));
    definir(&o, "perfil_id", &JsValue::from_str(&e.perfil_id));
    definir(&o, "escopo_tipo", &JsValue::from_str(e.tipo.como_texto()));
    definir(&o, "escopo_id", &JsValue::from_str(&e.escopo_id));
    definir(
        &o,
        "componente_guid",
        &JsValue::from_str(&r.chave.guid.to_string()),
    );
    definir(&o, "propriedade", &JsValue::from_str(&r.chave.propriedade));
    definir(
        &o,
        "versao_valor",
        &JsValue::from_f64(f64::from(r.versao_valor)),
    );
    definir(
        &o,
        "valor_json",
        &JsValue::from_str(&serde_json::to_string(&r.valor).unwrap_or_default()),
    );
    definir(&o, "revisao", &JsValue::from_f64(r.revisao as f64));
    definir(
        &o,
        "atualizado_em",
        &JsValue::from_f64(r.atualizado_em as f64),
    );
    o.into()
}

fn campo_texto(o: &JsValue, campo: &str) -> Option<String> {
    Reflect::get(o, &JsValue::from_str(campo)).ok()?.as_string()
}

fn campo_numero(o: &JsValue, campo: &str) -> Option<f64> {
    Reflect::get(o, &JsValue::from_str(campo)).ok()?.as_f64()
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn js_para_registro(o: &JsValue) -> Result<Registro, String> {
    let texto = |c: &str| campo_texto(o, c).ok_or_else(|| format!("campo `{c}` ausente"));
    let tipo = texto("escopo_tipo")?;
    let tipo =
        TipoEscopo::de_texto(&tipo).ok_or_else(|| format!("escopo_tipo `{tipo}` desconhecido"))?;
    let guid = Guid::parse(&texto("componente_guid")?).map_err(|e| e.to_string())?;
    let propriedade = texto("propriedade")?;
    let valor: Value = serde_json::from_str(&texto("valor_json")?)
        .map_err(|e| format!("{guid}.{propriedade}: {e}"))?;
    let versao = campo_numero(o, "versao_valor")
        .filter(|v| *v >= 1.0)
        .ok_or("versao_valor inválida")?;
    let revisao = campo_numero(o, "revisao")
        .filter(|v| *v >= 1.0)
        .ok_or("revisao inválida")?;
    Ok(Registro {
        chave: Chave::nova(
            Escopo {
                app_id: texto("app_id")?,
                perfil_id: texto("perfil_id")?,
                tipo,
                escopo_id: texto("escopo_id")?,
            },
            guid,
            propriedade,
        ),
        versao_valor: versao as u32,
        valor,
        revisao: revisao as u64,
        atualizado_em: campo_numero(o, "atualizado_em").unwrap_or(0.0) as i64,
    })
}

impl ArmazenamentoIndexedDb {
    /// Backend sobre o banco `bancada-preferencias` da origem. A abertura é preguiçosa.
    #[must_use]
    pub fn novo() -> Self {
        Self {
            nome_do_banco: NOME_DO_BANCO.to_owned(),
            banco: None,
            fechado_por_outra_aba: Rc::new(Cell::new(false)),
            persistencia: None,
        }
    }

    /// Mesmo backend com outro nome de banco (testes no navegador).
    #[must_use]
    pub fn com_nome(nome: impl Into<String>) -> Self {
        Self {
            nome_do_banco: nome.into(),
            ..Self::novo()
        }
    }

    async fn abrir_banco(
        &self,
        versao: Option<u32>,
        criar: Vec<String>,
    ) -> Result<IdbDatabase, ErroDeArmazenamento> {
        let fabrica = web_sys::window()
            .ok_or_else(|| indisponivel("sem janela"))?
            .indexed_db()
            .map_err(|e| erro_js(&e))?
            .ok_or_else(|| indisponivel("IndexedDB indisponível"))?;
        let pedido = match versao {
            Some(v) => fabrica.open_with_u32(&self.nome_do_banco, v),
            None => fabrica.open(&self.nome_do_banco),
        }
        .map_err(|e| erro_js(&e))?;
        if !criar.is_empty() {
            let ao_atualizar = Closure::once_into_js(move |e: IdbVersionChangeEvent| {
                let Some(alvo) = e.target() else { return };
                let Ok(req) = alvo.dyn_into::<IdbRequest>() else {
                    return;
                };
                let Ok(banco) = req.result().and_then(|r| r.dyn_into::<IdbDatabase>()) else {
                    return;
                };
                for nome in &criar {
                    if !banco.object_store_names().contains(nome) {
                        let _ = banco.create_object_store(nome);
                    }
                }
            });
            pedido.set_onupgradeneeded(Some(ao_atualizar.unchecked_ref()));
        }
        let resultado = aguardar(&pedido).await?;
        let banco: IdbDatabase = resultado
            .dyn_into()
            .map_err(|_| indisponivel("resposta inesperada ao abrir o banco"))?;
        // Outra aba quer atualizar a versão: solta esta conexão para não bloqueá-la.
        let sinal = self.fechado_por_outra_aba.clone();
        let banco_2 = banco.clone();
        let ao_mudar_versao = Closure::<dyn FnMut(Event)>::new(move |_| {
            banco_2.close();
            sinal.set(true);
        });
        banco.set_onversionchange(Some(ao_mudar_versao.as_ref().unchecked_ref()));
        ao_mudar_versao.forget();
        self.fechado_por_outra_aba.set(false);
        Ok(banco)
    }

    /// Garante banco aberto com os stores dos `apps`.
    async fn garantir(
        &mut self,
        apps: &BTreeSet<String>,
    ) -> Result<IdbDatabase, ErroDeArmazenamento> {
        let precisa_abrir = self.banco.is_none() || self.fechado_por_outra_aba.get();
        if precisa_abrir {
            self.banco = Some(self.abrir_banco(None, Vec::new()).await?);
        }
        let faltando: Vec<String> = {
            let banco = self
                .banco
                .as_ref()
                .ok_or_else(|| indisponivel("banco fechado"))?;
            apps.iter()
                .map(|a| nome_do_store(a))
                .filter(|n| !banco.object_store_names().contains(n))
                .collect()
        };
        if !faltando.is_empty() {
            let banco = self
                .banco
                .take()
                .ok_or_else(|| indisponivel("banco fechado"))?;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let proxima = banco.version() as u32 + 1;
            banco.close();
            self.banco = Some(self.abrir_banco(Some(proxima), faltando).await?);
        }
        self.banco
            .clone()
            .ok_or_else(|| indisponivel("banco fechado"))
    }

    async fn pedir_persistencia(&mut self) {
        if self.persistencia.is_some() {
            return;
        }
        let Some(gerente) = web_sys::window().map(|w| w.navigator().storage()) else {
            return;
        };
        let ja = match gerente.persisted() {
            Ok(p) => JsFuture::from(p).await.ok().and_then(|v| v.as_bool()),
            Err(_) => None,
        };
        if ja == Some(true) {
            self.persistencia = Some(true);
            return;
        }
        self.persistencia = match gerente.persist() {
            Ok(p) => JsFuture::from(p).await.ok().and_then(|v| v.as_bool()),
            Err(_) => None,
        };
    }
}

impl Armazenamento for ArmazenamentoIndexedDb {
    async fn ler_tudo(
        &mut self,
        app_id: &str,
        perfil_id: &str,
    ) -> Result<Leitura, ErroDeArmazenamento> {
        self.pedir_persistencia().await;
        let apps = BTreeSet::from([app_id.to_owned()]);
        let banco = self.garantir(&apps).await?;
        let nome = nome_do_store(app_id);
        let tx = banco
            .transaction_with_str_and_mode(&nome, IdbTransactionMode::Readonly)
            .map_err(|e| erro_js(&e))?;
        let loja = tx.object_store(&nome).map_err(|e| erro_js(&e))?;
        let perfil = JsValue::from_str(perfil_id);
        let faixa = IdbKeyRange::bound(
            &Array::of1(&perfil).into(),
            &Array::of2(&perfil, &Array::new().into()).into(),
        )
        .map_err(|e| erro_js(&e))?;
        let pedido = loja.get_all_with_key(&faixa).map_err(|e| erro_js(&e))?;
        let todos: Array = aguardar(&pedido)
            .await?
            .dyn_into()
            .map_err(|_| indisponivel("resposta inesperada do getAll"))?;
        let mut leitura = Leitura::default();
        for item in todos.iter() {
            match js_para_registro(&item) {
                Ok(r)
                    if r.chave.escopo.app_id == app_id && r.chave.escopo.perfil_id == perfil_id =>
                {
                    leitura.registros.push(r);
                }
                Ok(_) => {}
                Err(motivo) => leitura.invalidos.push(motivo),
            }
        }
        Ok(leitura)
    }

    async fn gravar_lote(
        &mut self,
        lote: &[Gravacao],
    ) -> Result<Vec<Desfecho>, ErroDeArmazenamento> {
        if lote.is_empty() {
            return Ok(Vec::new());
        }
        let apps: BTreeSet<String> = lote
            .iter()
            .map(|g| g.registro.chave.escopo.app_id.clone())
            .collect();
        let banco = self.garantir(&apps).await?;
        let nomes = Array::new();
        for a in &apps {
            nomes.push(&JsValue::from_str(&nome_do_store(a)));
        }
        let tx = banco
            .transaction_with_str_sequence_and_mode(&nomes, IdbTransactionMode::Readwrite)
            .map_err(|e| erro_js(&e))?;
        let completa = promessa_da_transacao(&tx);
        let mut desfechos = Vec::with_capacity(lote.len());
        for g in lote {
            let loja = tx
                .object_store(&nome_do_store(&g.registro.chave.escopo.app_id))
                .map_err(|e| erro_js(&e))?;
            let chave = chave_composta(&g.registro.chave);
            let existente = aguardar(&loja.get(&chave).map_err(|e| erro_js(&e))?).await?;
            let atual = if existente.is_undefined() || existente.is_null() {
                None
            } else {
                Some(existente)
            };
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let revisao_atual = atual
                .as_ref()
                .and_then(|o| campo_numero(o, "revisao"))
                .map_or(0, |r| r as u64);
            if revisao_atual == g.revisao_esperada {
                loja.put_with_key(&registro_para_js(&g.registro), &chave)
                    .map_err(|e| erro_js(&e))?;
                desfechos.push(Desfecho::Aplicada);
            } else {
                desfechos.push(Desfecho::Conflito(
                    atual.and_then(|o| js_para_registro(&o).ok()),
                ));
            }
        }
        JsFuture::from(completa).await.map_err(|e| erro_js(&e))?;
        Ok(desfechos)
    }

    async fn apagar(&mut self, chaves: &[Chave]) -> Result<usize, ErroDeArmazenamento> {
        if chaves.is_empty() {
            return Ok(0);
        }
        let apps: BTreeSet<String> = chaves.iter().map(|c| c.escopo.app_id.clone()).collect();
        let banco = self.garantir(&apps).await?;
        let nomes = Array::new();
        for a in &apps {
            nomes.push(&JsValue::from_str(&nome_do_store(a)));
        }
        let tx = banco
            .transaction_with_str_sequence_and_mode(&nomes, IdbTransactionMode::Readwrite)
            .map_err(|e| erro_js(&e))?;
        let completa = promessa_da_transacao(&tx);
        let mut existiam = 0;
        for c in chaves {
            let loja = tx
                .object_store(&nome_do_store(&c.escopo.app_id))
                .map_err(|e| erro_js(&e))?;
            let chave = chave_composta(c);
            let n = aguardar(&loja.count_with_key(&chave).map_err(|e| erro_js(&e))?).await?;
            if n.as_f64().is_some_and(|n| n > 0.0) {
                existiam += 1;
            }
            loja.delete(&chave).map_err(|e| erro_js(&e))?;
        }
        JsFuture::from(completa).await.map_err(|e| erro_js(&e))?;
        Ok(existiam)
    }

    fn persistencia_concedida(&self) -> Option<bool> {
        self.persistencia
    }

    fn nome(&self) -> &'static str {
        "indexeddb"
    }
}
