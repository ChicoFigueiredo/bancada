//! `Persistente` sobre o backend em memória (que também faz o papel do navegador): debounce,
//! modo sessão, falhas, conflito entre janelas, queda antes e depois do commit.

mod comum;

use bancada_preferencias::{
    Armazenamento, ArmazenamentoEmMemoria, Aviso, ErroDeArmazenamento, ErroDoPersistente,
    EscolhaDeConflitos, EscopoBase, EstadoDePersistencia, Falhas, MapaDeLegado, OpcoesDeImportacao,
    Persistente, PoliticaDeConflito, RelogioManual, ResultadoDeLegado, TipoDeFalha, bloquear,
    casca,
};
use comum::*;
use serde_json::json;
use std::sync::Arc;

fn abrir(
    arm: &ArmazenamentoEmMemoria,
    perfil: &str,
    relogio: &RelogioManual,
) -> Persistente<ArmazenamentoEmMemoria> {
    bloquear(Persistente::abrir(
        arm.clone(),
        EscopoBase::novo(APP, perfil),
        registro(),
        Arc::new(relogio.clone()),
    ))
}

fn cenario() -> (ArmazenamentoEmMemoria, RelogioManual) {
    (ArmazenamentoEmMemoria::novo(), RelogioManual::novo(1_000))
}

#[test]
fn reiniciar_restaura_combo_e_zoom() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("combo");
    p.gravar(&ZOOM_PARTITURA, &documento("ana", "d1"), &3.5)
        .expect("zoom");
    p.gravar(&casca::ESCALA_DA_UI, &app("ana"), &1.5)
        .expect("escala");
    assert_eq!(p.pendentes(), 3);
    let (rel, _) = bloquear(p.encerrar());
    assert!(rel.ok());
    assert_eq!(rel.gravadas, 3);

    // "Reinício": novo Persistente sobre o mesmo armazenamento.
    let p = abrir(&arm, "ana", &relogio);
    assert_eq!(p.pendentes(), 0);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    assert_eq!(p.ler(&ZOOM_PARTITURA, &documento("ana", "d1")), 3.5);
    assert_eq!(p.ler(&casca::ESCALA_DA_UI, &app("ana")), 1.5);
    // Outro perfil e outro documento não enxergam nada.
    let outro = abrir(&arm, "bia", &relogio);
    assert_eq!(outro.ler(&COMBO_MODO, &app("bia")), "classico");
    assert_eq!(p.ler(&ZOOM_PARTITURA, &documento("ana", "d2")), 1.0);
}

#[test]
fn debounce_so_grava_depois_do_atraso_e_slider_grava_no_fim_do_gesto() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("combo");
    assert!(
        bloquear(p.sincronizar()).is_none(),
        "ainda dentro do atraso"
    );
    assert!(arm.conteudo().is_empty());
    relogio.avancar(449);
    assert!(bloquear(p.sincronizar()).is_none());
    relogio.avancar(1);
    let rel = bloquear(p.sincronizar()).expect("devido");
    assert_eq!(rel.gravadas, 1);
    assert_eq!(arm.conteudo().len(), 1);
    assert_eq!(p.pendentes(), 0);

    // Slider: o fim do gesto grava no próximo ciclo, sem esperar o atraso.
    p.gravar_no_fim_do_gesto(&casca::ESCALA_DA_UI, &app("ana"), &1.75)
        .expect("slider");
    let rel = bloquear(p.sincronizar()).expect("na hora");
    assert_eq!(rel.gravadas, 1);
    assert_eq!(arm.conteudo().len(), 2);
    // Sem alteração, nada a fazer.
    assert!(bloquear(p.sincronizar()).is_none());
}

#[test]
fn valor_invalido_e_escopo_de_outro_perfil_sao_recusados() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    assert!(matches!(
        p.gravar(&casca::ESCALA_DA_UI, &app("ana"), &100.0),
        Err(ErroDoPersistente::Gravacao(_))
    ));
    assert!(matches!(
        p.gravar(&casca::ESCALA_DA_UI, &app("bia"), &1.5),
        Err(ErroDoPersistente::ForaDoEscopoAtivo { .. })
    ));
    assert_eq!(p.pendentes(), 0);
}

#[test]
fn opcao_removida_nao_sobrescreve_nem_no_armazenamento() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"blitz".to_owned())
        .expect("grava");
    bloquear(p.descarregar());

    let p2 = abrir(&arm, "ana", &relogio);
    assert!(p2.valor_guardado_ignorado(&COMBO_MODO_SEM_BLITZ, &app("ana")));
    assert_eq!(p2.ler(&COMBO_MODO_SEM_BLITZ, &app("ana")), "classico");
    let (rel, arm_de_volta) = bloquear(p2.encerrar());
    assert_eq!(rel.gravadas, 0, "ler o padrão não grava nada");
    let guardado = arm_de_volta.conteudo();
    assert_eq!(guardado.len(), 1);
    assert_eq!(guardado[0].valor, json!("blitz"));
}

#[test]
fn guid_migrado_persiste_no_guid_novo_e_remove_o_antigo() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("no guid antigo");
    bloquear(p.descarregar());

    // O app novo declara o GUID novo (COMBO_MODO_GUID_NOVO) com o antigo como anterior.
    let nova = bancada_preferencias::Declaracao::<String>::nova(
        GUID_COMBO_ANTIGO,
        "selecionado",
        1,
        || "classico".to_owned(),
        |_| true,
    )
    .com_guids_anteriores(&[GUID_COMBO]);
    let mut registro = bancada_preferencias::RegistroDePreferencias::novo();
    registro.registrar(&nova).expect("registra");
    let mut p2 = bloquear(Persistente::abrir(
        arm.clone(),
        EscopoBase::novo(APP, "ana"),
        Arc::new(registro),
        Arc::new(relogio.clone()),
    ));
    assert!(p2.drenar_avisos().contains(&Aviso::GuidsMigrados(1)));
    assert_eq!(p2.ler(&nova, &app("ana")), "rapido");
    let rel = bloquear(p2.descarregar());
    assert!(rel.ok());
    let guids: Vec<_> = arm.conteudo().iter().map(|r| r.chave.guid).collect();
    assert_eq!(guids, vec![GUID_COMBO_ANTIGO]);
    let _ = COMBO_MODO_GUID_NOVO;
}

#[test]
fn armazenamento_fora_do_ar_continua_em_sessao_e_recupera() {
    let (arm, relogio) = cenario();
    let erro = ErroDeArmazenamento::novo(TipoDeFalha::Indisponivel, "IndexedDB bloqueado");
    arm.definir_falhas(Falhas {
        indisponivel: Some(erro.clone()),
        ..Falhas::default()
    });

    let mut p = abrir(&arm, "ana", &relogio);
    assert!(matches!(p.estado(), EstadoDePersistencia::Sessao { .. }));
    assert!(matches!(
        p.drenar_avisos().as_slice(),
        [Aviso::ArmazenamentoIndisponivel(_)]
    ));
    // As escolhas continuam funcionando durante a falha.
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("sessão");
    p.gravar(&ZOOM_PARTITURA, &documento("ana", "d"), &2.0)
        .expect("sessão");
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    relogio.avancar(10_000);
    // Em sessão, o debounce não martela o armazenamento.
    assert!(bloquear(p.sincronizar()).is_none());
    let oferta = p.oferta_de_recuperacao().expect("oferta");
    assert_eq!(oferta.alteracoes_temporarias, 2);
    assert!(oferta.tentar_de_novo && oferta.baixar_preferencias && oferta.importar_preferencias);
    // Exportar funciona sem o armazenamento.
    let json = p.exportar_json("navegador");
    assert!(json.contains("rapido"));

    // Ainda fora do ar: continua em sessão, nada perdido.
    let rel = bloquear(p.tentar_de_novo());
    assert_eq!(rel.erro, Some(erro));
    assert_eq!(p.pendentes(), 2);

    // Voltou: a sessão é reconciliada e gravada.
    arm.definir_falhas(Falhas::default());
    let rel = bloquear(p.tentar_de_novo());
    assert!(rel.ok());
    assert_eq!(rel.gravadas, 2);
    assert_eq!(*p.estado(), EstadoDePersistencia::Normal);
    assert!(
        p.drenar_avisos()
            .iter()
            .any(|a| matches!(a, Aviso::PersistenciaRestaurada { .. }))
    );
    assert_eq!(arm.conteudo().len(), 2);
}

#[test]
fn sessao_reconcilia_com_o_que_outra_janela_gravou_enquanto_estava_fora() {
    let (arm, relogio) = cenario();
    let mut outra = abrir(&arm, "ana", &relogio);
    outra
        .gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    outra
        .gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("b");
    bloquear(outra.descarregar());

    arm.definir_falhas(Falhas {
        indisponivel: Some(ErroDeArmazenamento::novo(TipoDeFalha::Outro, "x")),
        ..Falhas::default()
    });
    // Abre com o armazenamento fora do ar e escolhe só o combo (diferente do que está lá).
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"classico".to_owned())
        .expect("sessão");
    arm.definir_falhas(Falhas::default());
    let rel = bloquear(p.tentar_de_novo());
    assert!(rel.ok());
    // A escolha da sessão vale; o que ela não tocou vem do armazenamento.
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "classico");
    assert_eq!(p.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
    let avisos = p.drenar_avisos();
    assert!(
        avisos
            .iter()
            .any(|a| matches!(a, Aviso::SessaoSobrescreveuArmazenamento(c) if c.len() == 1))
    );
    let combo = arm
        .conteudo()
        .into_iter()
        .find(|r| r.chave.guid == GUID_COMBO)
        .expect("combo");
    assert_eq!(combo.valor, json!("classico"));
}

#[test]
fn escrita_concorrente_na_mesma_chave_rebase_e_manter_remoto() {
    for politica in [PoliticaDeConflito::Rebase, PoliticaDeConflito::ManterRemoto] {
        let (arm, relogio) = cenario();
        let mut a = abrir(&arm, "ana", &relogio);
        let mut b = abrir(&arm, "ana", &relogio);
        b.definir_politica_de_conflito(politica);
        a.gravar(&ZOOM_PARTITURA, &documento("ana", "d"), &2.0)
            .expect("a");
        b.gravar(&ZOOM_PARTITURA, &documento("ana", "d"), &3.0)
            .expect("b");
        assert!(bloquear(a.descarregar()).ok());
        let rel = bloquear(b.descarregar());
        assert!(rel.ok());
        assert_eq!(rel.conflitos.len(), 1);
        let guardado = arm
            .conteudo()
            .into_iter()
            .find(|r| r.chave.guid == GUID_ZOOM)
            .expect("zoom");
        match politica {
            PoliticaDeConflito::Rebase => {
                assert_eq!(
                    guardado.valor,
                    json!(3.0),
                    "a alteração local vale, sobre a revisão nova"
                );
                assert!(guardado.revisao > 1);
                assert!(
                    b.drenar_avisos()
                        .iter()
                        .any(|x| matches!(x, Aviso::ConflitoReescrito(_)))
                );
                assert_eq!(b.pendentes(), 0);
            }
            PoliticaDeConflito::ManterRemoto => {
                assert_eq!(guardado.valor, json!(2.0));
                assert_eq!(b.ler(&ZOOM_PARTITURA, &documento("ana", "d")), 2.0);
                assert!(
                    b.drenar_avisos()
                        .iter()
                        .any(|x| matches!(x, Aviso::ConflitoAdotadoDoRemoto(_)))
                );
            }
        }
        // Revisão monotônica: nunca recua.
        let rev = guardado.revisao;
        a.gravar(&ZOOM_PARTITURA, &documento("ana", "d"), &4.0)
            .expect("a2");
        bloquear(a.descarregar());
        let depois = arm
            .conteudo()
            .into_iter()
            .find(|r| r.chave.guid == GUID_ZOOM)
            .expect("zoom");
        assert!(depois.revisao >= rev);
    }
}

#[test]
fn escrita_em_chaves_distintas_preserva_as_duas() {
    let (arm, relogio) = cenario();
    let mut a = abrir(&arm, "ana", &relogio);
    let mut b = abrir(&arm, "ana", &relogio);
    a.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    b.gravar(&casca::ESCALA_DA_UI, &app("ana"), &1.5)
        .expect("b");
    let ra = bloquear(a.descarregar());
    let rb = bloquear(b.descarregar());
    assert!(ra.conflitos.is_empty() && rb.conflitos.is_empty());
    let c = abrir(&arm, "ana", &relogio);
    assert_eq!(c.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
    assert_eq!(c.ler(&casca::ESCALA_DA_UI, &app("ana")), 1.5);
}

#[test]
fn queda_antes_do_commit_nao_grava_e_nada_se_perde_na_sessao() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    arm.definir_falhas(Falhas {
        queda_antes_do_commit: true,
        ..Falhas::default()
    });
    let rel = bloquear(p.descarregar());
    assert!(!rel.ok());
    assert!(arm.conteudo().is_empty(), "nada foi gravado");
    assert_eq!(p.pendentes(), 1);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "rapido");
    // A próxima tentativa passa.
    let rel = bloquear(p.tentar_de_novo());
    assert!(rel.ok());
    assert_eq!(arm.conteudo().len(), 1);
}

#[test]
fn queda_depois_do_commit_nao_duplica_nem_gera_conflito_falso() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    arm.definir_falhas(Falhas {
        queda_apos_o_commit: true,
        ..Falhas::default()
    });
    let rel = bloquear(p.descarregar());
    assert!(!rel.ok(), "o app não soube do commit");
    assert_eq!(arm.conteudo().len(), 1, "mas o commit aconteceu");
    assert_eq!(p.pendentes(), 1);
    let revisao = arm.conteudo()[0].revisao;

    let rel = bloquear(p.tentar_de_novo());
    assert!(rel.ok());
    assert!(rel.conflitos.is_empty());
    assert_eq!(p.pendentes(), 0);
    assert_eq!(arm.conteudo()[0].revisao, revisao, "não regravou por cima");
    assert!(
        !p.drenar_avisos()
            .iter()
            .any(|a| matches!(a, Aviso::ConflitoReescrito(_)))
    );
}

#[test]
fn reset_apaga_no_armazenamento_na_proxima_descarga() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("a");
    p.gravar(&casca::ESCALA_DA_UI, &app("ana"), &1.5)
        .expect("b");
    bloquear(p.descarregar());
    let alvo = bancada_preferencias::AlvoDeReset::Componente {
        base: EscopoBase::novo(APP, "ana"),
        guid: GUID_COMBO,
    };
    assert_eq!(p.previsao_de_reset(&alvo).len(), 1);
    assert_eq!(arm.conteudo().len(), 2, "a prévia não apaga");
    p.resetar(&alvo);
    assert_eq!(p.ler(&COMBO_MODO, &app("ana")), "classico");
    let rel = bloquear(p.descarregar());
    assert_eq!(rel.apagadas, 1);
    assert_eq!(arm.conteudo().len(), 1);
    assert_eq!(p.pendentes(), 0);
}

#[test]
fn trocar_de_perfil_faz_flush_e_carrega_o_novo() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    let mut b = abrir(&arm, "bia", &relogio);
    b.gravar(&casca::TEMA_DA_UI, &app("bia"), &"claro".to_owned())
        .expect("b");
    bloquear(b.descarregar());

    bloquear(p.trocar_perfil("bia")).expect("troca");
    assert_eq!(p.base().perfil_id, "bia");
    assert_eq!(p.ler(&casca::TEMA_DA_UI, &app("bia")), "claro");
    assert_eq!(
        p.ler(&casca::TEMA_DA_UI, &app("ana")),
        "",
        "o perfil anterior não vaza"
    );
    let ana = abrir(&arm, "ana", &relogio);
    assert_eq!(
        ana.ler(&casca::TEMA_DA_UI, &app("ana")),
        "escuro",
        "foi gravado antes de trocar"
    );

    // Com o armazenamento fora do ar, a troca é recusada e nada se perde.
    p.gravar(&casca::TEMA_DA_UI, &app("bia"), &"escuro".to_owned())
        .expect("c");
    arm.definir_falhas(Falhas {
        indisponivel: Some(ErroDeArmazenamento::novo(TipoDeFalha::Outro, "x")),
        ..Falhas::default()
    });
    assert!(bloquear(p.trocar_perfil("ana")).is_err());
    assert_eq!(p.base().perfil_id, "bia");
}

#[test]
fn desktop_json_navegador_e_o_inverso_preservando_o_destino() {
    let relogio = RelogioManual::novo(1_000);
    // "Desktop" (outro backend em memória) com as escolhas da Ana.
    let desktop = ArmazenamentoEmMemoria::novo();
    let mut d = abrir(&desktop, "ana", &relogio);
    d.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("tema");
    d.gravar(
        &casca::DENSIDADE_DA_UI,
        &app("ana"),
        &casca::Densidade::Compacta,
    )
    .expect("dens");
    d.gravar(&ZOOM_PARTITURA, &documento("ana", "d1"), &2.5)
        .expect("zoom");
    d.gravar(&COMBO_MODO, &app("ana"), &"rapido".to_owned())
        .expect("combo");
    bloquear(d.descarregar());
    let arquivo = d.exportar_json("desktop");

    // "Navegador": perfil de destino com uma escolha própria (tema) que deve ser preservada.
    let navegador = ArmazenamentoEmMemoria::novo();
    let mut n = abrir(&navegador, "web", &relogio);
    n.gravar(&casca::TEMA_DA_UI, &app("web"), &"claro".to_owned())
        .expect("tema web");
    bloquear(n.descarregar());

    let plano = n
        .planejar_importacao_json(&arquivo, &OpcoesDeImportacao::default())
        .expect("válido");
    assert_eq!(plano.destino, EscopoBase::novo(APP, "web"));
    assert_eq!(plano.conflitos.len(), 1, "só o tema difere");
    assert_eq!(plano.novas.len(), 3);
    let (rel, descarga) =
        bloquear(n.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais()));
    assert_eq!((rel.gravadas, rel.mantidas), (3, 1));
    assert!(descarga.ok());
    assert_eq!(
        n.ler(&casca::TEMA_DA_UI, &app("web")),
        "claro",
        "escolha do destino preservada"
    );
    assert_eq!(n.ler(&ZOOM_PARTITURA, &documento("web", "d1")), 2.5);
    assert_eq!(
        n.ler(&casca::DENSIDADE_DA_UI, &app("web")),
        casca::Densidade::Compacta
    );
    // Recarregar o navegador mantém.
    let n2 = abrir(&navegador, "web", &relogio);
    assert_eq!(n2.ler(&COMBO_MODO, &app("web")), "rapido");

    // Inverso: navegador -> JSON -> desktop (outro perfil), importando tudo do arquivo.
    let arquivo_web = n2.exportar_json("navegador");
    let plano = d
        .planejar_importacao_json(
            &arquivo_web,
            &OpcoesDeImportacao {
                destino: Some(EscopoBase::novo(APP, "ana")),
            },
        )
        .expect("válido");
    assert_eq!(plano.conflitos.len(), 1);
    let (rel, _) =
        bloquear(d.aplicar_importacao(plano, &EscolhaDeConflitos::importar_do_arquivo()));
    assert_eq!(rel.gravadas, 1);
    assert_eq!(d.ler(&casca::TEMA_DA_UI, &app("ana")), "claro");
    assert_eq!(d.ler(&ZOOM_PARTITURA, &documento("ana", "d1")), 2.5);

    // Importar o mesmo arquivo de novo não muda nada (idempotente).
    let plano = d
        .planejar_importacao_json(&arquivo_web, &OpcoesDeImportacao::default())
        .expect("válido");
    assert!(plano.novas.is_empty() && plano.conflitos.is_empty());
}

#[test]
fn versao_de_formato_incompativel_e_recusada_sem_tocar_em_nada() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    p.gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    let futuro = json!({"tipo": "bancada.preferencias", "formato": 2, "escopo": {"app_id": APP, "perfil_id": "x"}, "preferencias": []});
    let erro = p
        .planejar_importacao_json(&futuro.to_string(), &OpcoesDeImportacao::default())
        .expect_err("formato novo demais");
    assert!(erro.to_string().contains("atualize o app"));
    assert_eq!(p.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
}

#[test]
fn importacao_com_armazenamento_fora_do_ar_vale_na_sessao() {
    let (arm, relogio) = cenario();
    let mut origem = abrir(&ArmazenamentoEmMemoria::novo(), "ana", &relogio);
    origem
        .gravar(&casca::TEMA_DA_UI, &app("ana"), &"escuro".to_owned())
        .expect("a");
    let arquivo = origem.exportar_json("desktop");

    arm.definir_falhas(Falhas {
        indisponivel: Some(ErroDeArmazenamento::novo(TipoDeFalha::Bloqueado, "x")),
        ..Falhas::default()
    });
    let mut p = abrir(&arm, "ana", &relogio);
    let plano = p
        .planejar_importacao_json(&arquivo, &OpcoesDeImportacao::default())
        .expect("ok");
    let (_, descarga) = bloquear(p.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais()));
    assert!(!descarga.ok());
    assert_eq!(
        p.ler(&casca::TEMA_DA_UI, &app("ana")),
        "escuro",
        "vale na sessão"
    );
    assert!(p.oferta_de_recuperacao().is_some());
}

#[test]
fn migracao_do_legado_persiste_dados_marca_e_backup_na_mesma_descarga() {
    let (arm, relogio) = cenario();
    let mut p = abrir(&arm, "ana", &relogio);
    let legado = json!({"tema": "escuro", "densidade": "confortavel", "escala": 1.1, "x": 1});
    let (resultado, descarga) =
        bloquear(p.migrar_legado(&MapaDeLegado::casca(), &legado)).expect("ok");
    assert!(matches!(resultado, ResultadoDeLegado::Migrado(_)));
    assert!(descarga.ok());
    // dados + backup + marca
    assert_eq!(arm.conteudo().len(), 3 + 2);
    let reaberto = abrir(&arm, "ana", &relogio);
    assert_eq!(
        reaberto.ler(&casca::DENSIDADE_DA_UI, &app("ana")),
        casca::Densidade::Padrao
    );
    let (mut reaberto, _) = (reaberto, ());
    let (de_novo, descarga) =
        bloquear(reaberto.migrar_legado(&MapaDeLegado::casca(), &legado)).expect("ok");
    assert_eq!(de_novo, ResultadoDeLegado::JaMigrado);
    assert_eq!(descarga.gravadas, 0);
}

#[test]
fn trait_armazenamento_basico_na_memoria() {
    let mut arm = ArmazenamentoEmMemoria::novo();
    let leitura = bloquear(arm.ler_tudo(APP, "x")).expect("vazio");
    assert!(leitura.registros.is_empty() && leitura.invalidos.is_empty());
    assert_eq!(bloquear(arm.apagar(&[])), Ok(0));
    assert_eq!(arm.nome(), "memória");
}
