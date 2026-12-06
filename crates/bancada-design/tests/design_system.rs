#![allow(clippy::unwrap_used)]

use bancada_design::catalogo::{Instalada, Manifesto};
use bancada_design::{
    Atendimento, COMPONENTES, Catalogo, EscolhaDeTema, Esquema, FAMILIAS, SEMANTICOS_OBRIGATORIOS,
    Versao, contraste, exportar,
};

#[test]
fn as_cinco_familias_existem_nos_dois_esquemas() {
    let c = Catalogo::embutido();
    assert_eq!(c.instaladas().len(), 5);
    for f in FAMILIAS {
        let i = c.versao(f, 1).unwrap_or_else(|| panic!("{f}"));
        assert_eq!(i.claro.esquema, Esquema::Claro);
        assert_eq!(i.escuro.esquema, Esquema::Escuro);
    }
}

#[test]
fn todo_tema_resolve_todos_os_tokens_obrigatorios() {
    for i in Catalogo::embutido().instaladas() {
        for t in [&i.claro, &i.escuro] {
            for n in SEMANTICOS_OBRIGATORIOS {
                assert!(t.semanticos.contains_key(*n), "{} sem {n}", t.id());
            }
            for (n, de) in COMPONENTES {
                assert!(
                    SEMANTICOS_OBRIGATORIOS.contains(de),
                    "{n} aponta para {de}, que não é semântico"
                );
                assert!(t.componentes.contains_key(*n), "{} sem {n}", t.id());
            }
        }
    }
}

#[test]
fn paleta_da_spec_chega_intacta() {
    let c = Catalogo::embutido();
    let b = &c.versao("bancada", 1).unwrap().claro;
    assert_eq!(b.exigir("color-canvas").para_hex(), "#F5F6F8");
    assert_eq!(b.exigir("color-action-primary-bg").para_hex(), "#2858C5");
    let ac = &c.versao("alto-contraste", 1).unwrap().escuro;
    assert_eq!(ac.exigir("color-focus").para_hex(), "#FFDF55");
    assert_eq!(ac.metricas.foco_largura, 3.0);
}

#[test]
fn todo_tema_cumpre_o_contraste() {
    let mut falhas = Vec::new();
    for i in Catalogo::embutido().instaladas() {
        for t in [&i.claro, &i.escuro] {
            for p in contraste::falhas(t) {
                falhas.push(format!(
                    "{}: {} {} sobre {} = {:.2} (mín. {})",
                    t.id(),
                    p.papel,
                    p.frente,
                    p.fundo,
                    p.razao,
                    p.minimo
                ));
            }
        }
    }
    assert!(falhas.is_empty(), "{}", falhas.join("\n"));
}

fn versao_de(familia: &str, v: Versao) -> Instalada {
    let base = Catalogo::embutido().versao(familia, 1).unwrap().clone();
    Instalada {
        manifesto: Manifesto {
            versao: v,
            ..base.manifesto.clone()
        },
        ..base
    }
}

#[test]
fn v1_e_v2_coexistem_e_a_correcao_de_v1_nao_troca_a_principal() {
    let mut c = Catalogo::default();
    c.instalar(versao_de("bancada", Versao::nova(1, 0, 0)))
        .unwrap();
    c.instalar(versao_de("bancada", Versao::nova(2, 0, 0)))
        .unwrap();
    let escolha = EscolhaDeTema {
        familia: "bancada".into(),
        versao_principal: 1,
    };
    assert_eq!(c.selecionaveis().len(), 2);
    c.instalar(versao_de("bancada", Versao::nova(1, 0, 1)))
        .unwrap();
    match c.atender(&escolha).unwrap() {
        Atendimento::Escolhida(t) => assert_eq!(t.manifesto.versao, Versao::nova(1, 0, 1)),
        outro => panic!("{outro:?}"),
    }
    assert_eq!(c.selecionaveis().len(), 2);
    assert!(
        c.instalar(versao_de("bancada", Versao::nova(1, 0, 1)))
            .is_err()
    );
}

#[test]
fn versao_ausente_usa_fallback_e_preserva_a_escolha() {
    let c = Catalogo::embutido();
    let pedida = EscolhaDeTema {
        familia: "bruma".into(),
        versao_principal: 7,
    };
    match c.atender(&pedida).unwrap() {
        Atendimento::Fallback { usada, pedida: p } => {
            assert_eq!(usada.manifesto.id, "bancada");
            assert_eq!(p, pedida);
        }
        outro => panic!("{outro:?}"),
    }
}

#[test]
fn exporta_css_e_dtcg_da_mesma_fonte() {
    let c = Catalogo::embutido();
    let css = exportar::css(c);
    assert!(css.contains("[data-tema=\"estudio\"][data-esquema=\"escuro\"]"));
    assert!(css.contains("--color-action-primary-bg: #82D5C3;"));
    let dtcg: serde_json::Value = serde_json::from_str(&exportar::dtcg(c)).unwrap();
    assert_eq!(
        dtcg["bancada-claro"]["color"]["color-canvas"]["$value"]["hex"],
        "#F5F6F8"
    );
    assert!(dtcg["oficina-escuro"]["$extensions"]["bancada.manifesto"]["id"] == "oficina");
}

#[test]
fn arquivos_exportados_no_repositorio_estao_em_dia() {
    let c = Catalogo::embutido();
    let css = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/exportado/bancada.css"
    ));
    let dtcg = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/exportado/bancada.tokens.json"
    ));
    assert_eq!(
        css.ok().as_deref(),
        Some(exportar::css(c).as_str()),
        "rode `cargo run -p bancada-design --example exportar`"
    );
    assert_eq!(dtcg.ok().as_deref(), Some(exportar::dtcg(c).as_str()));
}
