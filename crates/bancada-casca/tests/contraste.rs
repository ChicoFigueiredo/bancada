//! Contraste mínimo (WCAG 2.x) dos papéis de cor de cada Tema do catálogo de exemplo.
//! Os apps têm os seus próprios `temas.json`; a mesma verificação vale para eles.

mod comum;

use bancada_casca::egui::Color32;
use bancada_casca::tema::tons::contraste;
use bancada_casca::tema::{CatalogoDeTemas, Paleta};
use comum::app_exemplo::{TEMAS, TOKENS};

fn falhas_do_tema(p: &Paleta) -> Vec<String> {
    let mut falhas = Vec::new();
    let mut exigir = |nome: &str, a: Color32, b: Color32, sobre: &str, minimo: f32| {
        let razao = contraste(a, b);
        if razao < minimo {
            falhas.push(format!(
                "{nome} sobre {sobre}: {razao:.2}:1 (mínimo {minimo}:1)"
            ));
        }
    };
    let superficies = [
        ("superficie_1", p.superficie_1),
        ("superficie_2", p.superficie_2),
        ("superficie_3", p.superficie_3),
    ];
    for (n, s) in superficies {
        exigir("tinta", p.tinta, s, n, 4.5);
        exigir("tinta_suave", p.tinta_suave, s, n, 4.5);
    }
    for (n, s) in &superficies[..2] {
        exigir("tinta_desabilitada", p.tinta_desabilitada, *s, n, 3.0);
        exigir("borda", p.borda, *s, n, 1.5);
        exigir("anel_de_foco", p.anel_de_foco, *s, n, 3.0);
    }
    exigir("destaque", p.destaque, p.superficie_2, "superficie_2", 3.0);
    exigir(
        "sobre_destaque",
        p.sobre_destaque,
        p.destaque,
        "destaque",
        4.5,
    );
    falhas
}

#[test]
fn todo_tema_cumpre_o_contraste_minimo() {
    let catalogo = CatalogoDeTemas::ler(TOKENS, TEMAS).unwrap();
    let mut todas = Vec::new();
    for tema in catalogo.temas() {
        let paleta = Paleta::de(tema).unwrap();
        for f in falhas_do_tema(&paleta) {
            todas.push(format!("{}: {f}", tema.id));
        }
    }
    assert!(
        todas.is_empty(),
        "contraste insuficiente:\n{}",
        todas.join("\n")
    );
}
