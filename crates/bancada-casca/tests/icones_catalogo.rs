//! O catálogo de ícones do Design System: ids, apelidos, SVGs e as quatro fontes de traço.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use bancada_casca::FamiliaDeIcones;
use bancada_casca::icones::{TracoDeIcone, catalogo_json, ids_do_catalogo, resolver_alias};
use std::collections::BTreeSet;
use std::path::PathBuf;

fn pasta() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/icones")
}

fn catalogo() -> serde_json::Value {
    serde_json::from_str(catalogo_json()).unwrap()
}

#[test]
fn todos_os_ids_e_apelidos_resolvem_para_glifo() {
    let base = FamiliaDeIcones::base();
    let cat = catalogo();
    let ids = ids_do_catalogo();
    assert_eq!(ids.len(), 163);
    for id in &ids {
        assert!(base.glifo_e_familia(id).is_some(), "sem glifo: {id}");
        assert_eq!(resolver_alias(id), *id);
    }
    let mut apelidos = 0;
    for (a, alvo) in cat["aliases"].as_object().unwrap() {
        let alvo = alvo.as_str().unwrap();
        assert!(base.glifo_e_familia(a).is_some(), "apelido sem glifo: {a}");
        if ids.contains(&a.as_str()) {
            continue; // desenho próprio nunca vira apelido
        }
        assert_eq!(resolver_alias(a), alvo);
        assert_eq!(base.glifo_e_familia(a), base.glifo_e_familia(alvo));
        apelidos += 1;
    }
    for ic in cat["icones"].as_array().unwrap() {
        for a in ic["aliases"].as_array().unwrap() {
            let a = a.as_str().unwrap();
            assert!(base.glifo_e_familia(a).is_some(), "apelido sem glifo: {a}");
            if !ids.contains(&a) {
                assert_eq!(resolver_alias(a), ic["id"].as_str().unwrap());
            }
        }
    }
    assert!(apelidos >= 11);
    for propria in ["fechar-janela", "restaurar-janela", "config"] {
        assert_eq!(resolver_alias(propria), propria);
        assert!(ids.contains(&propria));
    }
}

#[test]
fn os_156_ids_minimos_da_spec_estao_cobertos() {
    let base = FamiliaDeIcones::base();
    let cat = catalogo();
    let minimos: Vec<&str> = cat["icones"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|i| i["dominio"] != "Legado da família-base")
        .map(|i| i["id"].as_str().unwrap())
        .collect();
    assert_eq!(minimos.len(), 151, "ids fora do legado");
    // Os 156 da spec = estes + os que os apelidos cobrem (o resumo do catálogo diz 156).
    assert_eq!(cat["resumo"]["ids_minimos"], 156);
    let mut cobertos: BTreeSet<&str> = minimos.iter().copied().collect();
    for (a, _) in cat["aliases"].as_object().unwrap() {
        cobertos.insert(a);
    }
    assert!(cobertos.len() >= 156, "só {} cobertos", cobertos.len());
    for id in cobertos {
        assert!(base.glifo_e_familia(id).is_some(), "sem glifo: {id}");
    }
}

#[test]
fn svgs_sao_seguros_e_em_currentcolor() {
    let mut n = 0;
    for e in std::fs::read_dir(pasta().join("svg")).unwrap() {
        let p = e.unwrap().path();
        let t = std::fs::read_to_string(&p).unwrap().to_lowercase();
        for proibido in ["<script", "href", "<image", "<text"] {
            assert!(!t.contains(proibido), "{p:?} tem {proibido}");
        }
        assert!(!t.contains("#000"), "{p:?} ainda usa #000");
        assert!(
            t.contains("stroke=\"currentcolor\""),
            "{p:?} sem currentColor"
        );
        n += 1;
    }
    assert_eq!(n, 163);
}

/// Os bytes da tabela `cmap` de um TTF.
fn tabela_cmap(ttf: &[u8]) -> &[u8] {
    let u16 = |o: usize| u16::from_be_bytes([ttf[o], ttf[o + 1]]) as usize;
    let u32 = |o: usize| u32::from_be_bytes(ttf[o..o + 4].try_into().unwrap()) as usize;
    for i in 0..u16(4) {
        let r = 12 + 16 * i;
        if &ttf[r..r + 4] == b"cmap" {
            return &ttf[u32(r + 8)..u32(r + 8) + u32(r + 12)];
        }
    }
    panic!("sem cmap");
}

#[test]
fn as_quatro_fontes_tem_o_mesmo_cmap() {
    let nomes = ["r15", "r175", "q15", "q2"];
    let fontes: Vec<Vec<u8>> = nomes
        .iter()
        .map(|n| std::fs::read(pasta().join(format!("bancada-icones-{n}.ttf"))).unwrap())
        .collect();
    let base = tabela_cmap(&fontes[0]);
    assert!(base.len() > 20);
    for (n, f) in nomes.iter().zip(&fontes) {
        assert_eq!(tabela_cmap(f), base, "cmap diferente em {n}");
    }
    let tamanhos: BTreeSet<usize> = fontes.iter().map(Vec::len).collect();
    assert!(tamanhos.len() > 1, "os traços deveriam diferir");
}

#[test]
fn traco_da_familia() {
    assert_eq!(TracoDeIcone::da_familia("bruma"), TracoDeIcone::Redondo175);
    assert_eq!(TracoDeIcone::da_familia("oficina"), TracoDeIcone::Reto15);
    assert_eq!(
        TracoDeIcone::da_familia("alto-contraste"),
        TracoDeIcone::Reto2
    );
    assert_eq!(TracoDeIcone::da_familia("bancada"), TracoDeIcone::Redondo15);
    assert_eq!(TracoDeIcone::default(), TracoDeIcone::Redondo15);
}
