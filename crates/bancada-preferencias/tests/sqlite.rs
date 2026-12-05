//! Backend SQLite (desktop) sobre o `bancada-armazem`.

#![cfg(not(target_arch = "wasm32"))]

mod comum;

use bancada_armazem::{Armazem, Escada, Migracao, Pragmas};
use bancada_preferencias::{
    Armazenamento, ArmazenamentoEmMemoria, ArmazenamentoSqlite, Aviso, Chave, ConfigSqlite,
    Desfecho, EscolhaDeConflitos, EscopoBase, EstadoDePersistencia, Gravacao,
    MIGRACAO_UI_PREFERENCIA, OpcoesDeImportacao, Persistente, PoliticaDeConflito, Registro,
    RelogioManual, TipoDeFalha, bloquear, casca,
};
use comum::*;
use rusqlite::Connection;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

fn config_rapida() -> ConfigSqlite {
    ConfigSqlite {
        pragmas: Pragmas {
            espera_ocupado: Duration::from_millis(50),
            ..Pragmas::default()
        },
        tentativas: 2,
        pausa: Duration::from_millis(10),
    }
}

fn caminho(dir: &TempDir) -> PathBuf {
    dir.path().join("dados").join("ui.sqlite")
}

fn abrir(
    caminho: &Path,
    perfil: &str,
    relogio: &RelogioManual,
) -> Persistente<ArmazenamentoSqlite> {
    bloquear(Persistente::abrir(
        ArmazenamentoSqlite::novo(caminho, config_rapida()),
        EscopoBase::novo(APP, perfil),
        registro(),
        Arc::new(relogio.clone()),
    ))
}

fn relogio() -> RelogioManual {
    RelogioManual::novo(1_000)
}

#[test]
fn tabela_tem_as_colunas_e_a_chave_primaria_da_especificacao() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let mut p = abrir(&c, "ana", &relogio());
    p.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    assert!(bloquear(p.descarregar()).ok());

    let conn = Connection::open(&c).expect("abre");
    let colunas: Vec<(String, String, i64, i64)> = conn
        .prepare("SELECT name, type, \"notnull\", pk FROM pragma_table_info('ui_preferencia') ORDER BY cid")
        .expect("prepara")
        .query_map([], |l| Ok((l.get(0)?, l.get(1)?, l.get(2)?, l.get(3)?)))
        .expect("consulta")
        .map(Result::unwrap)
        .collect();
    let nomes: Vec<&str> = colunas.iter().map(|c| c.0.as_str()).collect();
    assert_eq!(
        nomes,
        [
            "app_id",
            "perfil_id",
            "escopo_tipo",
            "escopo_id",
            "componente_guid",
            "propriedade",
            "versao_valor",
            "valor_json",
            "revisao",
            "atualizado_em"
        ]
    );
    assert!(colunas.iter().all(|c| c.2 == 1), "todas NOT NULL");
    let pk: Vec<&str> = {
        let mut v: Vec<_> = colunas.iter().filter(|c| c.3 > 0).collect();
        v.sort_by_key(|c| c.3);
        v.into_iter().map(|c| c.0.as_str()).collect()
    };
    assert_eq!(
        pk,
        [
            "app_id",
            "perfil_id",
            "escopo_tipo",
            "escopo_id",
            "componente_guid",
            "propriedade"
        ]
    );
    // CHECKs: versao_valor > 0 e revisao > 0.
    assert!(
        conn.execute("UPDATE ui_preferencia SET revisao = 0", [])
            .is_err()
    );
    assert!(
        conn.execute("UPDATE ui_preferencia SET versao_valor = 0", [])
            .is_err()
    );
    // Modo WAL e versão de esquema pela escada do armazém.
    let modo: String = conn
        .query_row("PRAGMA journal_mode", [], |l| l.get(0))
        .expect("modo");
    assert_eq!(modo, "wal");
    let versao: u32 = conn
        .query_row("PRAGMA user_version", [], |l| l.get(0))
        .expect("v");
    assert_eq!(versao, 1);
}

#[test]
fn banco_vazio_abre_com_padroes_e_reiniciar_restaura_combo_e_zoom() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    assert_eq!(*p.estado(), EstadoDePersistencia::Normal);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "classico");
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("combo");
    p.gravar_no_fim_do_gesto(&ZOOM_PARTITURA, &documento("ana", "d1"), &3.0)
        .expect("zoom");
    r.avancar(500);
    let rel = bloquear(p.sincronizar()).expect("devido");
    assert_eq!(rel.gravadas, 2);
    drop(p);

    let p = abrir(&c, "ana", &r);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    assert_eq!(p.ler(&ZOOM_PARTITURA, &documento("ana", "d1")), 3.0);
    // Perfil, documento e app diferentes não vazam.
    let bia = abrir(&c, "bia", &r);
    assert_eq!(bia.ler(&COMBO_MODO, &app("bia")), "classico");
    assert_eq!(p.ler(&ZOOM_PARTITURA, &documento("ana", "d2")), 1.0);
    let outro_app = bloquear(Persistente::abrir(
        ArmazenamentoSqlite::novo(&c, config_rapida()),
        EscopoBase::novo(OUTRO_APP, "ana"),
        registro(),
        Arc::new(r.clone()),
    ));
    assert_eq!(
        outro_app.ler(
            &COMBO_MODO,
            &bancada_preferencias::Escopo::app(OUTRO_APP, "ana")
        ),
        "classico"
    );
}

#[test]
fn opcao_removida_resolve_padrao_sem_sobrescrever_no_banco() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    p.gravar(&COMBO_MODO, &app("ana"), &"blitz".to_owned())
        .expect("a");
    bloquear(p.descarregar());
    drop(p);
    let p = abrir(&c, "ana", &r);
    assert_eq!(p.ler(&COMBO_MODO_SEM_BLITZ, &app("ana")), "classico");
    drop(bloquear(p.encerrar()));
    let conn = Connection::open(&c).expect("abre");
    let json: String = conn
        .query_row(
            "SELECT valor_json FROM ui_preferencia WHERE propriedade = 'selecionado'",
            [],
            |l| l.get(0),
        )
        .expect("linha");
    assert_eq!(json, "\"blitz\"");
}

#[test]
fn banco_corrompido_continua_em_sessao_sem_apagar_o_arquivo() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    std::fs::create_dir_all(c.parent().expect("pai")).expect("dir");
    let lixo: Vec<u8> = (0..8192u32)
        .map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8)
        .collect();
    std::fs::write(&c, &lixo).expect("escreve");

    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    match p.estado() {
        EstadoDePersistencia::Sessao { erro, .. } => {
            assert_eq!(erro.tipo, TipoDeFalha::Corrompido, "{erro}");
            assert!(erro.recuperavel());
        }
        EstadoDePersistencia::Normal => panic!("deveria estar em sessão"),
    }
    assert!(
        p.drenar_avisos()
            .iter()
            .any(|a| matches!(a, Aviso::ArmazenamentoIndisponivel(_)))
    );
    // Opera normalmente na sessão, com tentativa explícita e exportação.
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("sessão");
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    assert!(p.oferta_de_recuperacao().is_some());
    assert!(!bloquear(p.tentar_de_novo()).ok());
    assert!(p.exportar_json("desktop").contains("rapido"));
    // O arquivo ruim nunca foi tocado.
    assert_eq!(std::fs::read(&c).expect("lê"), lixo);

    // A pessoa move o arquivo ruim; "tentar de novo" cria o banco e grava a sessão.
    std::fs::rename(&c, dir.path().join("ui.sqlite.ruim")).expect("move");
    let rel = bloquear(p.tentar_de_novo());
    assert!(rel.ok(), "{:?}", rel.erro);
    assert_eq!(*p.estado(), EstadoDePersistencia::Normal);
    let p2 = abrir(&c, "ana", &r);
    assert_eq!(p2.ler(&COMBO_MODO, &app("ana")), "rapido");
}

#[test]
fn banco_bloqueado_por_outra_conexao_vira_sessao_e_recupera() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    p.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    assert!(bloquear(p.descarregar()).ok());

    // Outro processo segura o lock de escrita.
    let trava = Connection::open(&c).expect("abre");
    trava.execute_batch("BEGIN EXCLUSIVE").expect("trava");

    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("b");
    let rel = bloquear(p.descarregar());
    let erro = rel.erro.expect("falhou");
    assert_eq!(erro.tipo, TipoDeFalha::Bloqueado, "{erro}");
    assert!(matches!(p.estado(), EstadoDePersistencia::Sessao { .. }));
    assert_eq!(
        p.ler(&COMBO_MODO, &app("ana")),
        "rapido",
        "a sessão segue funcionando"
    );
    assert_eq!(p.pendentes(), 1);

    trava.execute_batch("ROLLBACK").expect("solta");
    let rel = bloquear(p.tentar_de_novo());
    assert!(rel.ok(), "{:?}", rel.erro);
    assert_eq!(*p.estado(), EstadoDePersistencia::Normal);
    drop(trava);
    let p2 = abrir(&c, "ana", &r);
    assert_eq!(p2.ler(&COMBO_MODO, &app("ana")), "rapido");
    assert_eq!(p2.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
}

#[test]
fn banco_somente_leitura_le_mas_a_escrita_vira_sessao() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    p.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    assert!(bloquear(p.descarregar()).ok());

    p.armazenamento_mut()
        .armazem_mut()
        .expect("aberto")
        .conexao()
        .execute_batch("PRAGMA query_only = 1")
        .expect("pragma");
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("b");
    let rel = bloquear(p.descarregar());
    assert_eq!(rel.erro.expect("falhou").tipo, TipoDeFalha::SomenteLeitura);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    // O que estava gravado continua lá.
    let leitura = abrir(&c, "ana", &r);
    assert_eq!(leitura.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");

    p.armazenamento_mut()
        .armazem_mut()
        .expect("aberto")
        .conexao()
        .execute_batch("PRAGMA query_only = 0")
        .expect("pragma");
    assert!(bloquear(p.tentar_de_novo()).ok());
    assert_eq!(abrir(&c, "ana", &r).ler(&COMBO_MODO, &app("ana")), "rapido");
}

#[test]
fn banco_de_versao_mais_nova_e_recusado_sem_tocar() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    std::fs::create_dir_all(c.parent().expect("pai")).expect("dir");
    {
        let conn = Connection::open(&c).expect("abre");
        conn.execute_batch("CREATE TABLE futuro (x); PRAGMA user_version = 9;")
            .expect("prepara");
    }
    let p = abrir(&c, "ana", &relogio());
    match p.estado() {
        EstadoDePersistencia::Sessao { erro, .. } => {
            assert_eq!(erro.tipo, TipoDeFalha::VersaoIncompativel);
            assert!(!erro.recuperavel());
        }
        EstadoDePersistencia::Normal => panic!("deveria recusar"),
    }
    let conn = Connection::open(&c).expect("abre");
    let v: u32 = conn
        .query_row("PRAGMA user_version", [], |l| l.get(0))
        .expect("v");
    assert_eq!(v, 9);
}

#[test]
fn linhas_invalidas_sao_ignoradas_e_preservadas() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    bloquear(p.descarregar());
    drop(p);
    {
        let conn = Connection::open(&c).expect("abre");
        conn.execute(
            "INSERT INTO ui_preferencia VALUES (?1, 'ana', 'tipo_novo', '', ?2, 'x', 1, '{', 1, 0)",
            rusqlite::params![APP, GUID_ZOOM.to_string()],
        )
        .expect("insere ruim");
        conn.execute(
            "INSERT INTO ui_preferencia VALUES (?1, 'ana', 'app', '', 'nao-e-guid', 'x', 1, '1', 1, 0)",
            rusqlite::params![APP],
        )
        .expect("insere ruim 2");
    }
    let mut p = abrir(&c, "ana", &r);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    let avisos = p.drenar_avisos();
    assert!(
        avisos
            .iter()
            .any(|a| matches!(a, Aviso::ValoresInvalidosIgnorados(v) if v.len() == 2))
    );
    assert_eq!(*p.estado(), EstadoDePersistencia::Normal);
    let conn = Connection::open(&c).expect("abre");
    let n: i64 = conn
        .query_row("SELECT count(*) FROM ui_preferencia", [], |l| l.get(0))
        .expect("n");
    assert_eq!(n, 3, "as linhas ruins continuam no banco");
}

#[test]
fn escrita_concorrente_na_mesma_chave_com_duas_conexoes() {
    for politica in [PoliticaDeConflito::Rebase, PoliticaDeConflito::ManterRemoto] {
        let dir = TempDir::new().expect("tmp");
        let c = caminho(&dir);
        let r = relogio();
        let mut a = abrir(&c, "ana", &r);
        let mut b = abrir(&c, "ana", &r);
        b.definir_politica_de_conflito(politica);
        a.gravar(&ZOOM_PARTITURA, &documento("ana", "d"), &2.0)
            .expect("a");
        b.gravar(&ZOOM_PARTITURA, &documento("ana", "d"), &3.0)
            .expect("b");
        assert!(bloquear(a.descarregar()).ok());
        let rel = bloquear(b.descarregar());
        assert!(rel.ok(), "{:?}", rel.erro);
        assert_eq!(rel.conflitos.len(), 1);
        let c3 = abrir(&c, "ana", &r);
        let esperado = if politica == PoliticaDeConflito::Rebase {
            3.0
        } else {
            2.0
        };
        assert_eq!(c3.ler(&ZOOM_PARTITURA, &documento("ana", "d")), esperado);
        // Só uma linha para a chave.
        let conn = Connection::open(&c).expect("abre");
        let (n, rev): (i64, i64) = conn
            .query_row(
                "SELECT count(*), max(revisao) FROM ui_preferencia",
                [],
                |l| Ok((l.get(0)?, l.get(1)?)),
            )
            .expect("conta");
        assert_eq!(n, 1);
        assert!(rev >= 1);
    }
}

#[test]
fn escrita_em_chaves_distintas_com_duas_conexoes_preserva_as_duas() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut a = abrir(&c, "ana", &r);
    let mut b = abrir(&c, "ana", &r);
    a.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    b.gravar(&casca::ESCALA_DA_UI, &app("ana"), &1.5)
        .expect("b");
    let ra = bloquear(a.descarregar());
    let rb = bloquear(b.descarregar());
    assert!(ra.ok() && rb.ok());
    assert!(ra.conflitos.is_empty() && rb.conflitos.is_empty());
    let c3 = abrir(&c, "ana", &r);
    assert_eq!(c3.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
    assert_eq!(c3.ler(&casca::ESCALA_DA_UI, &app("ana")), 1.5);
}

#[test]
fn escritas_de_duas_threads_em_chaves_distintas_nao_se_perdem() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    // Cria o banco antes, para as threads só abrirem.
    drop(abrir(&c, "ana", &relogio()));
    let tarefas: Vec<_> = (0..4)
        .map(|i| {
            let c = c.clone();
            std::thread::spawn(move || {
                let r = RelogioManual::novo(1_000);
                let mut p = bloquear(Persistente::abrir(
                    ArmazenamentoSqlite::novo(
                        &c,
                        ConfigSqlite {
                            pragmas: Pragmas {
                                espera_ocupado: Duration::from_secs(5),
                                ..Pragmas::default()
                            },
                            tentativas: 5,
                            pausa: Duration::from_millis(20),
                        },
                    ),
                    EscopoBase::novo(APP, "ana"),
                    registro(),
                    Arc::new(r),
                ));
                let doc = documento("ana", &format!("doc-{i}"));
                p.gravar(&ZOOM_PARTITURA, &doc, &(1.0 + f64::from(i)))
                    .expect("grava");
                assert!(bloquear(p.descarregar()).ok());
            })
        })
        .collect();
    for t in tarefas {
        t.join().expect("thread");
    }
    let p = abrir(&c, "ana", &relogio());
    for i in 0..4 {
        assert_eq!(
            p.ler(&ZOOM_PARTITURA, &documento("ana", &format!("doc-{i}"))),
            1.0 + f64::from(i)
        );
    }
}

fn registro_de(chave: Chave, versao: u32, valor: serde_json::Value, revisao: u64) -> Registro {
    Registro {
        chave,
        versao_valor: versao,
        valor,
        revisao,
        atualizado_em: 0,
    }
}

#[test]
fn queda_antes_do_commit_desfaz_o_lote_inteiro() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let mut arm = ArmazenamentoSqlite::novo(&c, config_rapida());
    let boa = Gravacao {
        registro: registro_de(
            Chave::nova(app("ana"), casca::GUID_TEMA_DA_UI, "tema"),
            1,
            json!("escuro"),
            1,
        ),
        revisao_esperada: 0,
    };
    // O segundo item viola o CHECK (versao_valor > 0) no meio da transação: como uma queda.
    let ruim = Gravacao {
        registro: registro_de(
            Chave::nova(app("ana"), casca::GUID_ESCALA_DA_UI, "escala"),
            0,
            json!(1.5),
            1,
        ),
        revisao_esperada: 0,
    };
    let erro = bloquear(arm.gravar_lote(&[boa.clone(), ruim])).expect_err("deve falhar");
    assert_ne!(erro.tipo, TipoDeFalha::Bloqueado);
    let leitura = bloquear(arm.ler_tudo(APP, "ana")).expect("lê");
    assert!(
        leitura.registros.is_empty(),
        "nada do lote ficou: {:?}",
        leitura.registros
    );
    // O backend segue utilizável.
    let desfechos = bloquear(arm.gravar_lote(&[boa])).expect("grava");
    assert_eq!(desfechos, vec![Desfecho::Aplicada]);
}

#[test]
fn queda_depois_do_commit_a_confirmacao_perdida_nao_gera_conflito() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    // O commit acontece, mas o app "cai" antes de saber (simulado: grava direto pelo backend).
    let chave = Chave::nova(app("ana"), GUID_COMBO, "selecionado");
    let lote = [Gravacao {
        registro: registro_de(chave, 1, json!("rapido"), 1),
        revisao_esperada: 0,
    }];
    bloquear(p.armazenamento_mut().gravar_lote(&lote)).expect("commit");
    assert_eq!(p.pendentes(), 1, "o app não sabe que gravou");

    let rel = bloquear(p.descarregar());
    assert!(rel.ok());
    assert!(rel.conflitos.is_empty());
    assert_eq!(p.pendentes(), 0);
    let conn = Connection::open(&c).expect("abre");
    let rev: i64 = conn
        .query_row("SELECT revisao FROM ui_preferencia", [], |l| l.get(0))
        .expect("rev");
    assert_eq!(rev, 1, "não regravou");

    // Reinício depois do commit: restaura.
    drop(p);
    assert_eq!(abrir(&c, "ana", &r).ler(&COMBO_MODO, &app("ana")), "rapido");
}

#[test]
fn reset_e_remocao_chegam_ao_banco() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut p = abrir(&c, "ana", &r);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    p.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("b");
    bloquear(p.descarregar());
    p.resetar(&bancada_preferencias::AlvoDeReset::Perfil {
        base: EscopoBase::novo(APP, "ana"),
    });
    let rel = bloquear(p.descarregar());
    assert_eq!(rel.apagadas, 2);
    let conn = Connection::open(&c).expect("abre");
    let n: i64 = conn
        .query_row("SELECT count(*) FROM ui_preferencia", [], |l| l.get(0))
        .expect("n");
    assert_eq!(n, 0);
}

#[test]
fn desktop_json_navegador_simulado_e_o_inverso() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let mut desktop = abrir(&c, "ana", &r);
    desktop
        .gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    desktop
        .gravar(
            &casca::DENSIDADE_DA_UI,
            &app("ana"),
            &casca::Densidade::Compacta,
        )
        .expect("b");
    desktop
        .gravar(&ZOOM_PARTITURA, &documento("ana", "d1"), &2.5)
        .expect("c");
    bloquear(desktop.descarregar());
    let arquivo = desktop.exportar_json("desktop");

    // Navegador (IndexedDB simulado em memória), perfil que já tem uma escolha própria.
    let web = ArmazenamentoEmMemoria::novo();
    let mut navegador = bloquear(Persistente::abrir(
        web.clone(),
        EscopoBase::novo(APP, "web"),
        registro(),
        Arc::new(r.clone()),
    ));
    navegador
        .gravar(&casca::TEMA_DA_UI, &app("web"), &"claro".to_owned())
        .expect("tema web");
    let plano = navegador
        .planejar_importacao_json(&arquivo, &OpcoesDeImportacao::default())
        .expect("ok");
    assert_eq!((plano.novas.len(), plano.conflitos.len()), (2, 1));
    let (rel, descarga) =
        bloquear(navegador.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais()));
    assert!(descarga.ok());
    assert_eq!((rel.gravadas, rel.mantidas), (2, 1));
    assert_eq!(navegador.ler(&casca::TEMA_DA_UI, &app("web")), "claro");
    assert_eq!(navegador.ler(&ZOOM_PARTITURA, &documento("web", "d1")), 2.5);

    // Navegador -> JSON -> desktop, para outro perfil local ("bia"), do zero.
    let arquivo_web = navegador.exportar_json("navegador");
    let mut bia = abrir(&c, "bia", &r);
    let plano = bia
        .planejar_importacao_json(&arquivo_web, &OpcoesDeImportacao::default())
        .expect("ok");
    assert_eq!((plano.novas.len(), plano.conflitos.len()), (3, 0));
    let (_, descarga) =
        bloquear(bia.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais()));
    assert!(descarga.ok());
    drop(bia);
    let bia = abrir(&c, "bia", &r);
    assert_eq!(bia.ler(&casca::TEMA_DA_UI, &app("bia")), "claro");
    assert_eq!(
        bia.ler(&casca::DENSIDADE_DA_UI, &app("bia")),
        casca::Densidade::Compacta
    );
    assert_eq!(bia.ler(&ZOOM_PARTITURA, &documento("bia", "d1")), 2.5);
    // O perfil de origem (ana) não foi alterado.
    assert_eq!(
        abrir(&c, "ana", &r).ler(&casca::TEMA_DA_UI, &app("ana")),
        "escuro"
    );

    // Versão de formato incompatível: recusada.
    let futuro = json!({"tipo": "bancada.preferencias", "formato": 7, "escopo": {"app_id": APP, "perfil_id": "x"}, "preferencias": []});
    assert!(
        bia.planejar_importacao_json(&futuro.to_string(), &OpcoesDeImportacao::default())
            .is_err()
    );
}

#[test]
fn adaptador_a_um_armazem_existente_com_a_migracao_na_escada_do_app() {
    // O app já tem tabelas próprias; acrescenta a migração de UI à sua escada.
    const ESCADA_DO_APP: &[Migracao] = &[
        Migracao::sql(
            "tabela do app",
            "CREATE TABLE partida (id INTEGER PRIMARY KEY);",
        ),
        MIGRACAO_UI_PREFERENCIA,
    ];
    let dir = TempDir::new().expect("tmp");
    let c = dir.path().join("app.sqlite");
    let mut armazem = Armazem::abrir(&c, &Pragmas::default()).expect("abre");
    armazem.migrar(&Escada::nova(ESCADA_DO_APP)).expect("migra");
    let r = relogio();
    let mut p = bloquear(Persistente::abrir(
        ArmazenamentoSqlite::de_armazem(armazem, config_rapida()),
        EscopoBase::novo(APP, "ana"),
        registro(),
        Arc::new(r.clone()),
    ));
    assert_eq!(*p.estado(), EstadoDePersistencia::Normal);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    assert!(bloquear(p.descarregar()).ok());
    let conn = Connection::open(&c).expect("abre");
    let v: u32 = conn
        .query_row("PRAGMA user_version", [], |l| l.get(0))
        .expect("v");
    assert_eq!(v, 2);
}

#[test]
fn legado_da_casca_no_sqlite_confortavel_vira_padrao_e_so_migra_uma_vez() {
    let dir = TempDir::new().expect("tmp");
    let c = caminho(&dir);
    let r = relogio();
    let legado = json!({"tema": "escuro", "densidade": "confortavel", "escala": 1.25, "modo_ribbon": "recolhido", "novo_campo": [1, 2]});
    let mut p = abrir(&c, "ana", &r);
    let (_, descarga) =
        bloquear(p.migrar_legado(&bancada_preferencias::MapaDeLegado::casca(), &legado))
            .expect("ok");
    assert!(descarga.ok());
    drop(p);
    let mut p = abrir(&c, "ana", &r);
    assert_eq!(
        p.ler(&casca::DENSIDADE_DA_UI, &app("ana")),
        casca::Densidade::Padrao
    );
    assert_eq!(p.ler(&casca::ESCALA_DA_UI, &app("ana")), 1.25);
    assert_eq!(
        p.ler(&casca::MODO_DO_RIBBON, &app("ana")),
        casca::ModoDoRibbon::Recolhido
    );
    // Escolha nova depois da migração; reabrir e migrar de novo não a desfaz.
    p.gravar(&casca::ESCALA_DA_UI, &app("ana"), &1.5)
        .expect("nova");
    bloquear(p.descarregar());
    let (res, _) = bloquear(p.migrar_legado(&bancada_preferencias::MapaDeLegado::casca(), &legado))
        .expect("ok");
    assert_eq!(res, bancada_preferencias::ResultadoDeLegado::JaMigrado);
    drop(p);
    assert_eq!(
        abrir(&c, "ana", &r).ler(&casca::ESCALA_DA_UI, &app("ana")),
        1.5
    );
    // Backup intacto no banco.
    let conn = Connection::open(&c).expect("abre");
    let backup: String = conn
        .query_row(
            "SELECT valor_json FROM ui_preferencia WHERE componente_guid = ?1",
            [casca::GUID_BACKUP_DO_LEGADO.to_string()],
            |l| l.get(0),
        )
        .expect("backup");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&backup).expect("json"),
        legado
    );
}
