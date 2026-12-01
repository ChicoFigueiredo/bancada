//! Contraste mínimo (WCAG 2.x) dos papéis de cor de cada Tema do catálogo de exemplo.
//! Os apps têm os seus próprios `temas.json` e fazem o mesmo teste com a mesma função.

mod comum;

use bancada_casca::tema::{
    CatalogoDeTemas, NivelDeContraste, Paleta, verificar_catalogo, verificar_contraste,
    verificar_contraste_aaa, verificar_tons_do_catalogo,
};
use comum::app_exemplo::{TEMAS, TOKENS};

#[test]
fn todo_tema_cumpre_o_contraste_minimo() {
    let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
    let falhas: Vec<String> = verificar_catalogo(&catalogo)
        .iter()
        .map(|(tema, f)| format!("{tema}: {f}"))
        .collect();
    assert!(
        falhas.is_empty(),
        "contraste insuficiente:\n{}",
        falhas.join("\n")
    );
}

#[test]
fn catalogo_tem_20_temas_unicos_e_aprovados() {
    let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
    let ids: Vec<&str> = catalogo.temas().iter().map(|t| t.id.as_str()).collect();
    assert_eq!(ids.len(), 20, "{ids:?}");
    let unicos: std::collections::BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unicos.len(), 20, "ids repetidos: {ids:?}");
    let aaa: Vec<&str> = catalogo
        .descricoes()
        .iter()
        .filter(|d| d.nivel_de_contraste() == NivelDeContraste::Aaa)
        .map(|d| d.id.as_str())
        .collect();
    assert!(aaa.len() >= 3, "temas AAA: {aaa:?}");
    assert!(verificar_catalogo(&catalogo).is_empty());
    // Cada Tema também passa no nível AA, mesmo os AAA (o AAA é mais exigente).
    for t in catalogo.temas() {
        let paleta = Paleta::de(t).unwrap();
        assert!(verificar_contraste(&paleta).is_empty(), "{}", t.id);
    }
}

#[test]
fn aaa_exige_mais_que_aa() {
    let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
    let salvia = Paleta::de(catalogo.tema("salvia").unwrap()).unwrap();
    assert!(verificar_contraste(&salvia).is_empty());
    assert!(!verificar_contraste_aaa(&salvia).is_empty());
    for id in ["contraste-claro", "contraste-escuro", "contraste-ambar"] {
        let paleta = Paleta::de(catalogo.tema(id).unwrap()).unwrap();
        let falhas = verificar_contraste_aaa(&paleta);
        assert!(falhas.is_empty(), "{id}: {falhas:?}");
    }
}

#[test]
fn cores_de_tom_cumprem_o_contraste_do_nivel_de_cada_tema() {
    let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
    let falhas: Vec<String> = verificar_tons_do_catalogo(&catalogo)
        .iter()
        .map(|(tema, f)| format!("{tema}: {f}"))
        .collect();
    assert!(falhas.is_empty(), "tons:\n{}", falhas.join("\n"));
}
