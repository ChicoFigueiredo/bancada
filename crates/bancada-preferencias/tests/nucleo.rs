//! Núcleo puro: identidade, registro, leitura, reset, snapshot, debounce e legado.

mod comum;

use bancada_preferencias::{
    AlvoDeReset, Chave, Debounce, ErroDeGravacao, ErroDeSnapshot, EscolhaDeConflitos, Escopo,
    EscopoBase, Guid, MapaDeLegado, MotivoDeRecusa, NAMESPACE_BANCADA, OpcoesDeImportacao,
    OrigemDoValor, PoliticaDeDebounce, Preferencias, RegistroDePreferencias, RelogioManual,
    ResultadoDeLegado, Snapshot, casca,
};
use comum::*;
use serde_json::{Value, json};
use std::sync::Arc;

fn store() -> (Preferencias, RelogioManual) {
    let relogio = RelogioManual::novo(1_000);
    (Preferencias::novo(Arc::new(relogio.clone())), relogio)
}

#[test]
fn guid_v5_e_deterministico_e_o_namespace_do_app_separa_apps() {
    let ns = Guid::namespace_do_app("chess-studio");
    let a = Guid::v5(&ns, "painel/lances/layout");
    assert_eq!(a, Guid::v5(&ns, "painel/lances/layout"));
    assert_ne!(a, Guid::v5(&ns, "painel/lances/aba"));
    assert_ne!(
        a,
        Guid::v5(
            &Guid::namespace_do_app("math-derive"),
            "painel/lances/layout"
        )
    );
    assert_ne!(ns, NAMESPACE_BANCADA);
    // Texto canônico e ida e volta.
    assert_eq!(Guid::parse(&a.to_string()), Ok(a));
    assert!(Guid::parse("não é guid").is_err());
    // Serde como texto.
    assert_eq!(serde_json::to_value(a).expect("json"), json!(a.to_string()));
}

#[test]
fn constantes_da_casca_sao_unicas_e_o_registro_recusa_duplicidade() {
    let mut r = RegistroDePreferencias::novo();
    casca::registrar(&mut r).expect("primeira vez");
    let n = r.len();
    assert!(n >= 14);
    // Mesma declaração de novo: erro em duplicidade de GUID + propriedade.
    let erro = r.registrar(&casca::ESCALA_DA_UI).expect_err("duplicada");
    assert_eq!(erro.guid, casca::GUID_ESCALA_DA_UI);
    assert_eq!(erro.propriedade, "escala");
    assert_eq!(r.len(), n);
    // Mesmo GUID com outra propriedade é permitido.
    let outra = bancada_preferencias::Declaracao::<bool>::nova(
        casca::GUID_ESCALA_DA_UI,
        "outra",
        1,
        || false,
        |_| true,
    );
    r.registrar(&outra).expect("outra propriedade");
}

#[test]
fn ler_resolve_padrao_e_valida_na_gravacao() {
    let (mut s, _) = store();
    assert_eq!(s.ler(&casca::ESCALA_DA_UI, &app("p")), 1.0);
    assert_eq!(
        s.ler_detalhado(&casca::ESCALA_DA_UI, &app("p")).origem,
        OrigemDoValor::Padrao
    );
    assert_eq!(
        s.gravar(&casca::ESCALA_DA_UI, &app("p"), &9.0),
        Err(ErroDeGravacao::ValorInvalido)
    );
    assert_eq!(
        s.gravar(&casca::ESCALA_DA_UI, &app("p"), &f32::NAN),
        Err(ErroDeGravacao::ValorInvalido)
    );
    assert!(!s.tem_pendentes());
    s.gravar(&casca::ESCALA_DA_UI, &app("p"), &1.25)
        .expect("grava");
    assert_eq!(s.ler(&casca::ESCALA_DA_UI, &app("p")), 1.25);
    assert!(s.esta_pendente(&casca::ESCALA_DA_UI, &app("p")));
}

#[test]
fn dois_apps_perfis_documentos_e_instancias_nao_vazam() {
    let (mut s, _) = store();
    s.gravar(&ZOOM_PARTITURA, &documento("ana", "doc-1"), &2.0)
        .expect("a");
    s.gravar(&ZOOM_PARTITURA, &documento("ana", "doc-2"), &3.0)
        .expect("b");
    s.gravar(&ZOOM_PARTITURA, &documento("bia", "doc-1"), &4.0)
        .expect("c");
    s.gravar(
        &ZOOM_PARTITURA,
        &Escopo::documento(OUTRO_APP, "ana", "doc-1"),
        &5.0,
    )
    .expect("d");
    s.gravar(
        &ZOOM_PARTITURA,
        &Escopo::workspace(APP, "ana", "doc-1"),
        &6.0,
    )
    .expect("e");
    assert_eq!(s.ler(&ZOOM_PARTITURA, &documento("ana", "doc-1")), 2.0);
    assert_eq!(s.ler(&ZOOM_PARTITURA, &documento("ana", "doc-2")), 3.0);
    assert_eq!(s.ler(&ZOOM_PARTITURA, &documento("bia", "doc-1")), 4.0);
    assert_eq!(
        s.ler(
            &ZOOM_PARTITURA,
            &Escopo::documento(OUTRO_APP, "ana", "doc-1")
        ),
        5.0
    );
    assert_eq!(
        s.ler(&ZOOM_PARTITURA, &Escopo::workspace(APP, "ana", "doc-1")),
        6.0
    );
    // Escopo que ninguém gravou: padrão.
    assert_eq!(s.ler(&ZOOM_PARTITURA, &documento("ana", "doc-3")), 1.0);
    assert_eq!(s.ler(&ZOOM_PARTITURA, &app("ana")), 1.0);
}

#[test]
fn opcao_removida_resolve_padrao_sem_sobrescrever() {
    let (mut s, _) = store();
    s.gravar(&COMBO_MODO, &app("p"), &"blitz".to_owned())
        .expect("grava");
    // Outra versão do app, sem "blitz": lê o padrão e diz por quê.
    let lido = s.ler_detalhado(&COMBO_MODO_SEM_BLITZ, &app("p"));
    assert_eq!(lido.valor, "classico");
    assert_eq!(lido.origem, OrigemDoValor::Invalido);
    assert!(lido.origem.guardado_ignorado());
    // O guardado segue lá, intacto, e volta a valer se a opção voltar.
    let (versao, bruto) = s
        .exportar(&EscopoBase::novo(APP, "p"), "teste")
        .preferencias
        .iter()
        .find(|i| i.componente_guid == GUID_COMBO)
        .map(|i| (i.versao_valor, i.valor.clone()))
        .expect("item");
    assert_eq!((versao, bruto), (1, json!("blitz")));
    assert_eq!(s.ler(&COMBO_MODO, &app("p")), "blitz");
}

#[test]
fn versao_antiga_migra_em_memoria_e_versao_mais_nova_cai_no_padrao() {
    let (mut s, _) = store();
    s.gravar(&ZOOM_PARTITURA, &documento("p", "d"), &1.0)
        .expect("v1");
    s.gravar(&ZOOM_PARTITURA, &documento("p", "e"), &1.0)
        .expect("v1");
    // Valor v1 em porcentagem, lido por uma declaração v2.
    let (mut s2, _) = store();
    let mut base =
        Snapshot::de_json(&s.exportar(&EscopoBase::novo(APP, "p"), "t").para_json()).expect("json");
    base.preferencias[0].valor = json!(150.0);
    let mut r = RegistroDePreferencias::novo();
    r.registrar(&ZOOM_PARTITURA_V2).expect("v2");
    let plano = s2.planejar_importacao(&r, &base, &OpcoesDeImportacao::default());
    s2.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais());
    let lido = s2.ler_detalhado(&ZOOM_PARTITURA_V2, &documento("p", "d"));
    // A importação já normaliza para a versão atual ao gravar.
    assert_eq!(lido.origem, OrigemDoValor::Guardado);
    assert!((lido.valor - 1.5).abs() < f64::EPSILON);
    // Valor guardado em v2 lido por declaração v1 (rollback do app): padrão, intacto.
    let (mut s3, _) = store();
    s3.gravar(&ZOOM_PARTITURA_V2, &documento("p", "d"), &2.0)
        .expect("v2");
    let lido = s3.ler_detalhado(&ZOOM_PARTITURA, &documento("p", "d"));
    assert_eq!(lido.origem, OrigemDoValor::DeVersaoMaisNova);
    assert_eq!(lido.valor, 1.0);
    assert_eq!(s3.ler(&ZOOM_PARTITURA_V2, &documento("p", "d")), 2.0);
}

#[test]
fn migrador_de_versao_converte_o_valor_guardado() {
    let (mut s, _) = store();
    let escopo = documento("p", "d");
    // Guarda como v1 (declaração antiga) um zoom de 150 (%), fora da faixa v1... use 2.0
    s.gravar(&ZOOM_PARTITURA, &escopo, &2.0).expect("v1");
    // Declaração v2 lê o v1 guardado: 2.0 -> 0.02 (migrador divide por 100), fora da faixa: padrão.
    let lido = s.ler_detalhado(&ZOOM_PARTITURA_V2, &escopo);
    assert_eq!(lido.origem, OrigemDoValor::Invalido);
    // Com um valor que migra para dentro da faixa:
    let (mut s, _) = store();
    let mut r = RegistroDePreferencias::novo();
    r.registrar(&ZOOM_PARTITURA_V2).expect("v2");
    let snap = Snapshot {
        tipo: "bancada.preferencias".into(),
        formato: 1,
        gerado_em: 0,
        ambiente: String::new(),
        escopo: EscopoBase::novo(APP, "p"),
        preferencias: vec![bancada_preferencias::ItemSnapshot {
            escopo_tipo: bancada_preferencias::TipoEscopo::Documento,
            escopo_id: "d".into(),
            componente_guid: GUID_ZOOM,
            propriedade: "zoom".into(),
            versao_valor: 1,
            valor: json!(150.0),
        }],
    };
    let plano = s.planejar_importacao(&r, &snap, &OpcoesDeImportacao::default());
    assert_eq!(plano.novas.len(), 1);
    assert_eq!(plano.novas[0].versao_valor, 2);
    assert_eq!(plano.novas[0].valor, json!(1.5));
    s.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais());
    assert_eq!(s.ler(&ZOOM_PARTITURA_V2, &documento("p", "d")), 1.5);
}

#[test]
fn guid_migrado_le_pelo_antigo_e_migrar_guids_move_o_valor() {
    let (mut s, _) = store();
    s.gravar(&COMBO_MODO, &app("p"), &"rapido".to_owned())
        .expect("grava no guid antigo");
    // O componente trocou de GUID: o GUID "novo" declara o "antigo" como anterior.
    let nova = bancada_preferencias::Declaracao::<String>::nova(
        GUID_COMBO_ANTIGO,
        "selecionado",
        1,
        || "classico".to_owned(),
        |_| true,
    )
    .com_guids_anteriores(&[GUID_COMBO]);
    assert_eq!(
        s.ler(&nova, &app("p")),
        "rapido",
        "leitura cai no GUID anterior"
    );
    let mut r = RegistroDePreferencias::novo();
    r.registrar(&nova).expect("registra");
    assert_eq!(s.migrar_guids(&r), 1);
    assert_eq!(s.ler(&nova, &app("p")), "rapido");
    let exportado = s.exportar(&EscopoBase::novo(APP, "p"), "t");
    assert_eq!(exportado.preferencias.len(), 1);
    assert_eq!(exportado.preferencias[0].componente_guid, GUID_COMBO_ANTIGO);
    // Idempotente, e o valor já guardado no GUID novo tem prioridade.
    assert_eq!(s.migrar_guids(&r), 0);
}

#[test]
fn cas_em_memoria_revisao_monotonica() {
    let (mut s, _) = store();
    let e = app("p");
    assert_eq!(s.revisao(&casca::TEMA_DA_UI, &e), 0);
    let r1 = s
        .gravar_se(&casca::TEMA_DA_UI, &e, &"a".to_owned(), 0)
        .expect("1");
    let r2 = s
        .gravar_se(&casca::TEMA_DA_UI, &e, &"b".to_owned(), r1)
        .expect("2");
    assert!(r2 > r1);
    assert_eq!(
        s.gravar_se(&casca::TEMA_DA_UI, &e, &"c".to_owned(), r1),
        Err(ErroDeGravacao::Conflito {
            esperada: r1,
            atual: r2
        })
    );
    // Valor igual não consome revisão.
    assert_eq!(s.gravar(&casca::TEMA_DA_UI, &e, &"b".to_owned()), Ok(r2));
    assert_eq!(s.ler(&casca::TEMA_DA_UI, &e), "b");
}

#[test]
fn reset_por_propriedade_componente_app_e_perfil_com_previa() {
    let (mut s, _) = store();
    let e = app("p");
    s.gravar(&casca::ESCALA_DA_UI, &e, &1.5).expect("a");
    s.gravar(&casca::TEMA_DA_UI, &e, &"escuro".to_owned())
        .expect("b");
    s.gravar(&ZOOM_PARTITURA, &documento("p", "d1"), &2.0)
        .expect("c");
    s.gravar(&ZOOM_PARTITURA, &documento("p", "d2"), &3.0)
        .expect("d");
    s.gravar(&ZOOM_PARTITURA, &documento("q", "d1"), &4.0)
        .expect("e");
    s.gravar(
        &ZOOM_PARTITURA,
        &Escopo::documento(OUTRO_APP, "p", "d1"),
        &5.0,
    )
    .expect("f");

    let alvo = AlvoDeReset::Propriedade {
        escopo: e.clone(),
        guid: casca::GUID_ESCALA_DA_UI,
        propriedade: "escala".into(),
    };
    assert_eq!(s.previsao_de_reset(&alvo).len(), 1);
    assert_eq!(
        s.ler(&casca::ESCALA_DA_UI, &e),
        1.5,
        "a prévia não altera nada"
    );
    s.resetar(&alvo);
    assert_eq!(s.ler(&casca::ESCALA_DA_UI, &e), 1.0);

    let componente = AlvoDeReset::Componente {
        base: EscopoBase::novo(APP, "p"),
        guid: GUID_ZOOM,
    };
    assert_eq!(s.resetar(&componente).len(), 2);
    assert_eq!(s.ler(&ZOOM_PARTITURA, &documento("p", "d1")), 1.0);
    assert_eq!(
        s.ler(&ZOOM_PARTITURA, &documento("q", "d1")),
        4.0,
        "outro perfil intacto"
    );

    let perfil = AlvoDeReset::Perfil {
        base: EscopoBase::novo(APP, "q"),
    };
    assert_eq!(s.resetar(&perfil).len(), 1);
    assert_eq!(s.ler(&casca::TEMA_DA_UI, &e), "escuro");

    let app_todo = AlvoDeReset::App { app_id: APP.into() };
    assert_eq!(s.resetar(&app_todo).len(), 1);
    assert_eq!(s.ler(&casca::TEMA_DA_UI, &e), "");
    assert_eq!(
        s.ler(&ZOOM_PARTITURA, &Escopo::documento(OUTRO_APP, "p", "d1")),
        5.0,
        "outro app intacto"
    );
}

#[test]
fn snapshot_ida_e_volta_e_importacao_idempotente_com_conflitos() {
    let (mut origem, _) = store();
    let e = app("ana");
    origem
        .gravar(&casca::TEMA_DA_UI, &e, &"escuro".to_owned())
        .expect("a");
    origem.gravar(&casca::ESCALA_DA_UI, &e, &1.25).expect("b");
    origem
        .gravar(&ZOOM_PARTITURA, &documento("ana", "d1"), &2.5)
        .expect("c");
    origem
        .gravar(
            &casca::DENSIDADE_DA_UI,
            &Escopo::perfil(APP, "ana"),
            &casca::Densidade::Compacta,
        )
        .expect("d");
    let json = origem
        .exportar(&EscopoBase::novo(APP, "ana"), "desktop")
        .para_json();

    let registro = registro();
    let snap = Snapshot::de_json(&json).expect("snapshot");
    assert_eq!(snap.formato, 1);
    assert_eq!(snap.ambiente, "desktop");
    assert_eq!(snap.preferencias.len(), 4);

    // Destino: outro perfil, que já tem uma escolha diferente de escala.
    let (mut destino, _) = store();
    let alvo = EscopoBase::novo(APP, "bia");
    destino
        .gravar(&casca::ESCALA_DA_UI, &app("bia"), &1.75)
        .expect("escolha de bia");
    let opcoes = OpcoesDeImportacao {
        destino: Some(alvo.clone()),
    };
    let plano = destino.planejar_importacao(&registro, &snap, &opcoes);
    assert_eq!(plano.novas.len(), 3);
    assert_eq!(plano.conflitos.len(), 1);
    assert_eq!(
        plano.conflitos[0].do_arquivo.chave.guid,
        casca::GUID_ESCALA_DA_UI
    );
    assert_eq!(plano.conflitos[0].atual, json!(1.75));
    assert!(plano.recusadas.is_empty());
    // Planejar não altera nada.
    assert_eq!(destino.ler(&casca::TEMA_DA_UI, &app("bia")), "");

    // Manter as atuais: escala de bia fica, o resto entra.
    let relatorio = destino.aplicar_importacao(plano.clone(), &EscolhaDeConflitos::manter_atuais());
    assert_eq!((relatorio.gravadas, relatorio.mantidas), (3, 1));
    assert_eq!(destino.ler(&casca::ESCALA_DA_UI, &app("bia")), 1.75);
    assert_eq!(destino.ler(&casca::TEMA_DA_UI, &app("bia")), "escuro");
    assert_eq!(destino.ler(&ZOOM_PARTITURA, &documento("bia", "d1")), 2.5);
    // O escopo "perfil" acompanha o perfil de destino.
    assert_eq!(
        destino.ler(&casca::DENSIDADE_DA_UI, &Escopo::perfil(APP, "bia")),
        casca::Densidade::Compacta
    );

    // Importar de novo é idempotente: tudo igual, exceto o conflito que segue pendente de escolha.
    let de_novo = destino.planejar_importacao(&registro, &snap, &opcoes);
    assert!(de_novo.novas.is_empty());
    assert_eq!(de_novo.identicas, 3);
    assert_eq!(de_novo.conflitos.len(), 1);
    // Importar do arquivo resolve o conflito; depois disso o plano é vazio.
    let relatorio = destino.aplicar_importacao(de_novo, &EscolhaDeConflitos::importar_do_arquivo());
    assert_eq!(relatorio.gravadas, 1);
    assert_eq!(destino.ler(&casca::ESCALA_DA_UI, &app("bia")), 1.25);
    let final_ = destino.planejar_importacao(&registro, &snap, &opcoes);
    assert!(final_.novas.is_empty() && final_.conflitos.is_empty());
    assert_eq!(final_.identicas, 4);

    // Escolha por chave.
    let (mut outro, _) = store();
    outro
        .gravar(&casca::ESCALA_DA_UI, &app("ana"), &0.9)
        .expect("x");
    outro
        .gravar(&casca::TEMA_DA_UI, &app("ana"), &"claro".to_owned())
        .expect("y");
    let plano = outro.planejar_importacao(&registro, &snap, &OpcoesDeImportacao::default());
    assert_eq!(plano.conflitos.len(), 2);
    let mut escolha = EscolhaDeConflitos::manter_atuais();
    escolha.por_chave.insert(
        Chave::nova(app("ana"), casca::GUID_TEMA_DA_UI, "tema"),
        bancada_preferencias::EscolhaDeConflito::ImportarDoArquivo,
    );
    outro.aplicar_importacao(plano, &escolha);
    assert_eq!(outro.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
    assert_eq!(outro.ler(&casca::ESCALA_DA_UI, &app("ana")), 0.9);
}

#[test]
fn snapshot_incompativel_e_itens_invalidos() {
    assert!(matches!(
        Snapshot::de_json("nada"),
        Err(ErroDeSnapshot::JsonInvalido(_))
    ));
    assert_eq!(
        Snapshot::de_json("{\"a\":1}"),
        Err(ErroDeSnapshot::NaoEhSnapshot)
    );
    assert_eq!(
        Snapshot::de_json(r#"{"tipo":"bancada.preferencias","formato":99,"preferencias":[]}"#),
        Err(ErroDeSnapshot::FormatoIncompativel {
            encontrado: 99,
            suportado: 1
        })
    );

    let registro = registro();
    let (mut s, _) = store();
    let json = json!({
        "tipo": "bancada.preferencias", "formato": 1, "gerado_em": 1,
        "escopo": {"app_id": APP, "perfil_id": "p"},
        "preferencias": [
            {"escopo_tipo": "app", "componente_guid": casca::GUID_ESCALA_DA_UI, "propriedade": "escala", "versao_valor": 1, "valor": 1.5},
            {"escopo_tipo": "app", "componente_guid": casca::GUID_ESCALA_DA_UI, "propriedade": "escala", "versao_valor": 1, "valor": "texto"},
            {"escopo_tipo": "app", "componente_guid": casca::GUID_TEMA_DA_UI, "propriedade": "tema", "versao_valor": 7, "valor": "x"},
            {"escopo_tipo": "app", "componente_guid": GUID_COMBO, "propriedade": "selecionado", "versao_valor": 1, "valor": "inexistente"},
            {"escopo_tipo": "app", "componente_guid": "00000000-0000-4000-8000-0000000000aa", "propriedade": "futuro", "versao_valor": 3, "valor": {"x": 1}}
        ]
    })
    .to_string();
    let snap = Snapshot::de_json(&json).expect("formato 1");
    let plano = s.planejar_importacao(&registro, &snap, &OpcoesDeImportacao::default());
    let motivos: Vec<_> = plano.recusadas.iter().map(|r| r.motivo.clone()).collect();
    assert_eq!(
        motivos,
        vec![
            MotivoDeRecusa::TipoIncompativel,
            MotivoDeRecusa::VersaoMaisNova {
                encontrada: 7,
                suportada: 1
            },
            MotivoDeRecusa::ValorInvalido,
        ]
    );
    assert_eq!(
        plano.novas.len(),
        2,
        "escala válida e o item desconhecido preservado"
    );
    assert_eq!(plano.desconhecidas, 1);
    s.aplicar_importacao(plano, &EscolhaDeConflitos::manter_atuais());
    // O desconhecido sobrevive à próxima exportação.
    let reexportado = s.exportar(&EscopoBase::novo(APP, "p"), "t");
    assert!(
        reexportado
            .preferencias
            .iter()
            .any(|i| i.propriedade == "futuro" && i.versao_valor == 3)
    );
}

#[test]
fn debounce_respeita_300_a_600_ms_e_o_fim_do_gesto_antecipa() {
    assert_eq!(PoliticaDeDebounce::default().atraso_ms(), 450);
    assert_eq!(PoliticaDeDebounce::nova(10).atraso_ms(), 300);
    assert_eq!(PoliticaDeDebounce::nova(5_000).atraso_ms(), 600);

    let relogio = RelogioManual::novo(0);
    let mut d = Debounce::novo(PoliticaDeDebounce::default(), Arc::new(relogio.clone()));
    assert!(!d.devido() && !d.agendado());
    d.tocar();
    relogio.avancar(400);
    assert!(!d.devido());
    d.tocar(); // empurra o prazo
    relogio.avancar(400);
    assert!(!d.devido());
    relogio.avancar(50);
    assert!(d.devido());
    d.limpar();
    assert!(!d.agendado());
    // Fim do gesto: devido na hora.
    d.tocar_agora();
    assert!(d.devido());
    // Alterações contínuas não adiam além da espera máxima.
    d.limpar();
    relogio.definir(10_000);
    for _ in 0..30 {
        d.tocar();
        relogio.avancar(100);
    }
    assert!(d.devido());
}

fn legado_da_casca() -> Value {
    json!({
        "tema": "escuro",
        "densidade": "confortavel",
        "escala": 1.25,
        "modo_ribbon": "simples",
        "paineis_visiveis": {"lances": true, "analise": false},
        "tela_cheia": true,
        "modo_foco": false,
        "ancora_notificacoes": "monitor",
        "expiracao_notificacoes_s": 8.0,
        "dock": null,
        "ultima_rota": null,
        "janela": {"largura": 1280, "altura": 800},
        "estilo_menu": "acordeao",
        "menu_aberto": {"grupo": true},
        "campo_de_versao_futura": {"x": 1}
    })
}

#[test]
fn legado_da_casca_confortavel_vira_padrao_e_o_resto_e_preservado() {
    let registro = registro();
    let (mut s, relogio) = store();
    relogio.definir(5_000);
    let base = EscopoBase::novo(APP, "ana");
    let legado = legado_da_casca();
    // A escolha já salva no formato novo tem prioridade.
    s.gravar(&casca::ESCALA_DA_UI, &app("ana"), &2.0)
        .expect("nova");

    let resultado = s
        .migrar_legado(&registro, &MapaDeLegado::casca(), &legado, &base)
        .expect("migra");
    let ResultadoDeLegado::Migrado(rel) = resultado else {
        panic!("deveria migrar")
    };

    assert_eq!(
        s.ler(&casca::DENSIDADE_DA_UI, &app("ana")),
        casca::Densidade::Padrao
    );
    assert_eq!(s.ler(&casca::TEMA_DA_UI, &app("ana")), "escuro");
    assert_eq!(
        s.ler(&casca::MODO_DO_RIBBON, &app("ana")),
        casca::ModoDoRibbon::Simples
    );
    assert_eq!(
        s.ler(&casca::ANCORA_DE_NOTIFICACOES, &app("ana")),
        casca::AncoraDeNotificacoes::Monitor
    );
    assert_eq!(s.ler(&casca::EXPIRACAO_DE_NOTIFICACOES, &app("ana")), 8.0);
    assert_eq!(
        s.ler(&casca::ESTILO_DO_MENU, &app("ana")),
        casca::EstiloDoMenu::Acordeao
    );
    assert!(s.ler(&casca::PAINEIS_VISIVEIS, &app("ana"))["lances"]);
    assert_eq!(s.ler(&casca::JANELA, &app("ana"))["largura"], 1280);
    assert_eq!(
        s.ler(&casca::ESCALA_DA_UI, &app("ana")),
        2.0,
        "novo formato tem prioridade"
    );
    assert!(rel.mantidas_do_novo_formato.contains(&"escala".to_owned()));
    assert!(rel.importadas.contains(&"densidade".to_owned()));
    assert_eq!(rel.desconhecidas, vec!["campo_de_versao_futura".to_owned()]);

    // Backup intacto, marca escrita com as chaves desconhecidas.
    let (_, backup) = s
        .exportar(&base, "t")
        .preferencias
        .iter()
        .find(|i| i.componente_guid == casca::GUID_BACKUP_DO_LEGADO)
        .map(|i| ((), i.valor.clone()))
        .expect("backup");
    assert_eq!(backup, legado);
    let marca = s.ler(&casca::MARCA_DE_MIGRACAO_CASCA, &app("ana"));
    assert_eq!(
        marca["desconhecidas"]["campo_de_versao_futura"],
        json!({"x": 1})
    );
    assert_eq!(marca["migrado_em"], 5_000);

    // Idempotente.
    assert_eq!(
        s.migrar_legado(&registro, &MapaDeLegado::casca(), &legado, &base),
        Ok(ResultadoDeLegado::JaMigrado)
    );
    // Reset em massa preserva a marca (senão o legado voltaria por cima).
    s.resetar(&AlvoDeReset::Perfil { base: base.clone() });
    assert_eq!(
        s.migrar_legado(&registro, &MapaDeLegado::casca(), &legado, &base),
        Ok(ResultadoDeLegado::JaMigrado)
    );
    assert_eq!(s.ler(&casca::TEMA_DA_UI, &app("ana")), "");

    // Fonte inválida.
    assert!(
        s.migrar_legado(&registro, &MapaDeLegado::casca(), &json!([1]), &base)
            .is_err()
    );
}

#[test]
fn legado_densidade_compacta_e_valores_invalidos() {
    let registro = registro();
    let (mut s, _) = store();
    let base = EscopoBase::novo(APP, "p");
    let legado = json!({"densidade": "compacta", "escala": 99.0, "modo_ribbon": "inexistente"});
    let ResultadoDeLegado::Migrado(rel) = s
        .migrar_legado(&registro, &MapaDeLegado::casca(), &legado, &base)
        .expect("migra")
    else {
        panic!()
    };
    assert_eq!(
        s.ler(&casca::DENSIDADE_DA_UI, &app("p")),
        casca::Densidade::Compacta
    );
    // Escala fora da faixa e modo inexistente: recusados, valem os padrões.
    assert_eq!(s.ler(&casca::ESCALA_DA_UI, &app("p")), 1.0);
    assert_eq!(
        s.ler(&casca::MODO_DO_RIBBON, &app("p")),
        casca::ModoDoRibbon::Classico
    );
    assert_eq!(rel.recusadas.len(), 2);
    assert!(rel.recusadas.iter().any(|r| r.item == "escala"));
}
