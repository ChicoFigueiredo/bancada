//! Contraste mínimo (WCAG 2.x) dos papéis de cor de cada Tema do catálogo de exemplo.
//! Os apps têm os seus próprios `temas.json` e fazem o mesmo teste com a mesma função.

mod comum;

use bancada_casca::tema::{CatalogoDeTemas, verificar_catalogo};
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
