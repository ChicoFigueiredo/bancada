//! Backend desktop: SQLite pelo `bancada-armazem` (PRAGMAs, migração por `user_version`,
//! transação IMMEDIATE curta). Uma só versão de `libsqlite3-sys` no binário.
//!
//! Escritor serializado: toda escrita passa pela única conexão de escrita do [`Armazem`] deste
//! backend (`&mut self`), numa transação curta. Outras janelas e processos abrem o próprio
//! backend sobre o mesmo arquivo; o SQLite serializa entre eles (WAL, `busy_timeout`) e a
//! revisão por chave decide os conflitos.

use crate::armazenamento::{
    Armazenamento, Desfecho, ErroDeArmazenamento, Gravacao, Leitura, Registro, TipoDeFalha,
};
use crate::escopo::{Chave, Escopo, TipoEscopo};
use crate::guid::Guid;
use bancada_armazem::{Armazem, Erro, Escada, Migracao, Pragmas};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Transaction, params};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// A tabela, exatamente como na especificação (seção 8).
pub const SQL_UI_PREFERENCIA: &str = "
CREATE TABLE ui_preferencia (
    app_id TEXT NOT NULL,
    perfil_id TEXT NOT NULL,
    escopo_tipo TEXT NOT NULL,
    escopo_id TEXT NOT NULL,
    componente_guid TEXT NOT NULL,
    propriedade TEXT NOT NULL,
    versao_valor INTEGER NOT NULL CHECK (versao_valor > 0),
    valor_json TEXT NOT NULL,
    revisao INTEGER NOT NULL CHECK (revisao > 0),
    atualizado_em INTEGER NOT NULL,
    PRIMARY KEY (app_id, perfil_id, escopo_tipo, escopo_id, componente_guid, propriedade)
);
";

/// A tabela como degrau da escada. Um app que já tem banco acrescenta esta migração à **sua**
/// escada (nunca edita as publicadas) e usa [`ArmazenamentoSqlite::de_armazem`].
pub const MIGRACAO_UI_PREFERENCIA: Migracao =
    Migracao::sql("tabela ui_preferencia", SQL_UI_PREFERENCIA);

/// Escada de um banco dedicado às preferências de UI.
pub const ESCADA_UI_PREFERENCIA: &[Migracao] = &[MIGRACAO_UI_PREFERENCIA];

/// Configuração do backend.
#[derive(Debug, Clone)]
pub struct ConfigSqlite {
    /// PRAGMAs (o `espera_ocupado` é o timeout de bloqueio). Padrão: WAL, espera de 3 s.
    pub pragmas: Pragmas,
    /// Tentativas por operação quando o banco está bloqueado (>= 1).
    pub tentativas: u32,
    /// Pausa base entre tentativas (cresce linearmente).
    pub pausa: Duration,
}

impl Default for ConfigSqlite {
    fn default() -> Self {
        Self {
            pragmas: Pragmas {
                espera_ocupado: Duration::from_secs(3),
                ..Pragmas::default()
            },
            tentativas: 3,
            pausa: Duration::from_millis(50),
        }
    }
}

#[derive(Debug)]
enum Origem {
    Arquivo(PathBuf),
    Armazem,
}

/// Backend SQLite. A abertura é preguiçosa e repetida a cada operação enquanto falhar: banco
/// ausente, corrompido ou bloqueado não derruba o app, e `tentar_de_novo` basta quando ele
/// voltar. O arquivo nunca é apagado nem recriado por cima.
#[derive(Debug)]
pub struct ArmazenamentoSqlite {
    origem: Origem,
    armazem: Option<Armazem>,
    config: ConfigSqlite,
}

impl ArmazenamentoSqlite {
    /// Banco dedicado em `caminho` (o diretório é criado se faltar). Não abre agora.
    #[must_use]
    pub fn novo(caminho: impl Into<PathBuf>, config: ConfigSqlite) -> Self {
        Self {
            origem: Origem::Arquivo(caminho.into()),
            armazem: None,
            config,
        }
    }

    /// Adaptador a um [`Armazem`] já aberto e migrado pelo app, cuja escada inclui
    /// [`MIGRACAO_UI_PREFERENCIA`].
    #[must_use]
    pub fn de_armazem(armazem: Armazem, config: ConfigSqlite) -> Self {
        Self {
            origem: Origem::Armazem,
            armazem: Some(armazem),
            config,
        }
    }

    /// O armazém aberto, se já abriu (diagnóstico e testes).
    pub fn armazem_mut(&mut self) -> Option<&mut Armazem> {
        self.armazem.as_mut()
    }

    fn garantir(&mut self) -> Result<&mut Armazem, ErroDeArmazenamento> {
        if self.armazem.is_none() {
            let Origem::Arquivo(caminho) = &self.origem else {
                return Err(ErroDeArmazenamento::novo(
                    TipoDeFalha::Indisponivel,
                    "armazém não disponível",
                ));
            };
            if let Some(pai) = caminho.parent().filter(|p| !p.as_os_str().is_empty()) {
                std::fs::create_dir_all(pai).map_err(|e| {
                    ErroDeArmazenamento::novo(TipoDeFalha::Indisponivel, e.to_string())
                })?;
            }
            let mut armazem =
                Armazem::abrir(caminho, &self.config.pragmas).map_err(|e| classificar(&e))?;
            armazem
                .migrar(&Escada::nova(ESCADA_UI_PREFERENCIA))
                .map_err(|e| classificar(&e))?;
            self.armazem = Some(armazem);
        }
        self.armazem.as_mut().ok_or_else(|| {
            ErroDeArmazenamento::novo(TipoDeFalha::Indisponivel, "armazém não disponível")
        })
    }

    /// Roda `corpo` com retry limitado enquanto o banco estiver bloqueado.
    fn com_tentativas<T>(
        &mut self,
        mut corpo: impl FnMut(&mut Armazem) -> Result<T, rusqlite::Error>,
    ) -> Result<T, ErroDeArmazenamento> {
        let tentativas = self.config.tentativas.max(1);
        let pausa = self.config.pausa;
        let mut ultimo = None;
        for i in 0..tentativas {
            let armazem = self.garantir()?;
            match corpo(armazem) {
                Ok(v) => return Ok(v),
                Err(e) => {
                    let erro = classificar_sqlite(&e);
                    if erro.tipo != TipoDeFalha::Bloqueado {
                        return Err(erro);
                    }
                    ultimo = Some(erro);
                    if i + 1 < tentativas {
                        std::thread::sleep(pausa * (i + 1));
                    }
                }
            }
        }
        Err(ultimo.unwrap_or_else(|| {
            ErroDeArmazenamento::novo(TipoDeFalha::Bloqueado, "banco bloqueado")
        }))
    }
}

fn classificar_sqlite(e: &rusqlite::Error) -> ErroDeArmazenamento {
    use rusqlite::ErrorCode::{
        CannotOpen, DatabaseBusy, DatabaseCorrupt, DatabaseLocked, DiskFull, NotADatabase,
        PermissionDenied, ReadOnly,
    };
    let tipo = match e {
        rusqlite::Error::SqliteFailure(f, _) => match f.code {
            DatabaseBusy | DatabaseLocked => TipoDeFalha::Bloqueado,
            ReadOnly => TipoDeFalha::SomenteLeitura,
            DatabaseCorrupt | NotADatabase => TipoDeFalha::Corrompido,
            DiskFull => TipoDeFalha::Cheio,
            CannotOpen | PermissionDenied => TipoDeFalha::Indisponivel,
            _ => TipoDeFalha::Outro,
        },
        _ => TipoDeFalha::Outro,
    };
    ErroDeArmazenamento::novo(tipo, e.to_string())
}

fn classificar(e: &Erro) -> ErroDeArmazenamento {
    match e {
        Erro::Sqlite(r) => classificar_sqlite(r),
        Erro::MigracaoFalhou { origem, versao, .. } => {
            let mut erro = classificar_sqlite(origem);
            erro.detalhe = format!("migração {versao}: {}", erro.detalhe);
            erro
        }
        Erro::BancoMaisNovo { .. } => {
            ErroDeArmazenamento::novo(TipoDeFalha::VersaoIncompativel, e.to_string())
        }
        Erro::Io(_) => ErroDeArmazenamento::novo(TipoDeFalha::Indisponivel, e.to_string()),
        _ => ErroDeArmazenamento::novo(TipoDeFalha::Outro, e.to_string()),
    }
}

const COLUNAS: &str = "escopo_tipo, escopo_id, componente_guid, propriedade, versao_valor, valor_json, revisao, atualizado_em";

type Linha = (String, String, String, String, i64, String, i64, i64);

fn ler_linha(l: &rusqlite::Row<'_>) -> rusqlite::Result<Linha> {
    Ok((
        l.get(0)?,
        l.get(1)?,
        l.get(2)?,
        l.get(3)?,
        l.get(4)?,
        l.get(5)?,
        l.get(6)?,
        l.get(7)?,
    ))
}

fn para_registro(app_id: &str, perfil_id: &str, l: Linha) -> Result<Registro, String> {
    let (tipo, escopo_id, guid, propriedade, versao, json, revisao, em) = l;
    let tipo =
        TipoEscopo::de_texto(&tipo).ok_or_else(|| format!("escopo_tipo `{tipo}` desconhecido"))?;
    let guid = Guid::parse(&guid).map_err(|e| e.to_string())?;
    let valor: Value =
        serde_json::from_str(&json).map_err(|e| format!("{guid}.{propriedade}: {e}"))?;
    let versao_valor = u32::try_from(versao)
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| format!("{guid}.{propriedade}: versao_valor {versao}"))?;
    let revisao = u64::try_from(revisao)
        .ok()
        .filter(|v| *v > 0)
        .ok_or_else(|| format!("{guid}.{propriedade}: revisao {revisao}"))?;
    Ok(Registro {
        chave: Chave::nova(
            Escopo {
                app_id: app_id.to_owned(),
                perfil_id: perfil_id.to_owned(),
                tipo,
                escopo_id,
            },
            guid,
            propriedade,
        ),
        versao_valor,
        valor,
        revisao,
        atualizado_em: em,
    })
}

fn selecionar(
    conexao: &Connection,
    app_id: &str,
    perfil_id: &str,
) -> Result<Leitura, rusqlite::Error> {
    let mut consulta = conexao.prepare(&format!(
        "SELECT {COLUNAS} FROM ui_preferencia WHERE app_id = ?1 AND perfil_id = ?2"
    ))?;
    let linhas = consulta.query_map(params![app_id, perfil_id], ler_linha)?;
    let mut leitura = Leitura::default();
    for linha in linhas {
        match para_registro(app_id, perfil_id, linha?) {
            Ok(r) => leitura.registros.push(r),
            Err(motivo) => leitura.invalidos.push(motivo),
        }
    }
    Ok(leitura)
}

fn ler_um(tx: &Transaction<'_>, chave: &Chave) -> Result<Option<Registro>, rusqlite::Error> {
    let e = &chave.escopo;
    let linha = tx
        .query_row(
            &format!(
                "SELECT {COLUNAS} FROM ui_preferencia
                 WHERE app_id = ?1 AND perfil_id = ?2 AND escopo_tipo = ?3 AND escopo_id = ?4
                   AND componente_guid = ?5 AND propriedade = ?6"
            ),
            params![
                e.app_id,
                e.perfil_id,
                e.tipo.como_texto(),
                e.escopo_id,
                chave.guid.to_string(),
                chave.propriedade
            ],
            ler_linha,
        )
        .optional()?;
    // Linha ilegível no conflito: trata como "há algo lá" sem valor aproveitável.
    Ok(linha.and_then(|l| para_registro(&e.app_id, &e.perfil_id, l).ok()))
}

const UPSERT: &str = "
INSERT INTO ui_preferencia
    (app_id, perfil_id, escopo_tipo, escopo_id, componente_guid, propriedade,
     versao_valor, valor_json, revisao, atualizado_em)
VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
ON CONFLICT (app_id, perfil_id, escopo_tipo, escopo_id, componente_guid, propriedade)
DO UPDATE SET versao_valor = excluded.versao_valor, valor_json = excluded.valor_json,
              revisao = excluded.revisao, atualizado_em = excluded.atualizado_em
WHERE ui_preferencia.revisao = ?11";

fn gravar_um(tx: &Transaction<'_>, g: &Gravacao) -> Result<Desfecho, rusqlite::Error> {
    let r = &g.registro;
    let e = &r.chave.escopo;
    let json = serde_json::to_string(&r.valor)
        .map_err(|err| rusqlite::Error::ToSqlConversionFailure(Box::new(err)))?;
    let alteradas = tx.execute(
        UPSERT,
        params![
            e.app_id,
            e.perfil_id,
            e.tipo.como_texto(),
            e.escopo_id,
            r.chave.guid.to_string(),
            r.chave.propriedade,
            i64::from(r.versao_valor),
            json,
            i64::try_from(r.revisao).unwrap_or(i64::MAX),
            r.atualizado_em,
            i64::try_from(g.revisao_esperada).unwrap_or(i64::MAX),
        ],
    )?;
    if alteradas == 1 {
        Ok(Desfecho::Aplicada)
    } else {
        Ok(Desfecho::Conflito(ler_um(tx, &r.chave)?))
    }
}

impl Armazenamento for ArmazenamentoSqlite {
    async fn ler_tudo(
        &mut self,
        app_id: &str,
        perfil_id: &str,
    ) -> Result<Leitura, ErroDeArmazenamento> {
        let resultado = self.com_tentativas(|armazem| match armazem.leitura() {
            Ok(conexao) => selecionar(conexao, app_id, perfil_id),
            // Armazém sem conexão de leitura separada (em memória): lê pela de escrita.
            Err(_) => selecionar(armazem.conexao(), app_id, perfil_id),
        });
        match resultado {
            Err(erro) => {
                // Banco que não abre para escrita (somente leitura, por exemplo) ainda pode
                // ser lido: o usuário mantém suas escolhas.
                if let Origem::Arquivo(caminho) = &self.origem
                    && let Some(leitura) = ler_somente_leitura(caminho, app_id, perfil_id)
                {
                    return Ok(leitura);
                }
                Err(erro)
            }
            ok => ok,
        }
    }

    async fn gravar_lote(
        &mut self,
        lote: &[Gravacao],
    ) -> Result<Vec<Desfecho>, ErroDeArmazenamento> {
        self.com_tentativas(|armazem| {
            armazem.transacao_imediata(|tx| -> Result<Vec<Desfecho>, rusqlite::Error> {
                lote.iter().map(|g| gravar_um(tx, g)).collect()
            })
        })
    }

    async fn apagar(&mut self, chaves: &[Chave]) -> Result<usize, ErroDeArmazenamento> {
        self.com_tentativas(|armazem| {
            armazem.transacao_imediata(|tx| -> Result<usize, rusqlite::Error> {
                let mut apagadas = 0;
                for c in chaves {
                    let e = &c.escopo;
                    apagadas += tx.execute(
                        "DELETE FROM ui_preferencia
                         WHERE app_id = ?1 AND perfil_id = ?2 AND escopo_tipo = ?3
                           AND escopo_id = ?4 AND componente_guid = ?5 AND propriedade = ?6",
                        params![
                            e.app_id,
                            e.perfil_id,
                            e.tipo.como_texto(),
                            e.escopo_id,
                            c.guid.to_string(),
                            c.propriedade
                        ],
                    )?;
                }
                Ok(apagadas)
            })
        })
    }

    fn nome(&self) -> &'static str {
        "sqlite"
    }
}

fn ler_somente_leitura(caminho: &Path, app_id: &str, perfil_id: &str) -> Option<Leitura> {
    let conexao = Connection::open_with_flags(
        caminho,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )
    .ok()?;
    selecionar(&conexao, app_id, perfil_id).ok()
}
