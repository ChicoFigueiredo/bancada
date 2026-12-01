//! Verificação de contraste (WCAG 2.x) dos papéis de cor de uma [`Paleta`]. Os apps têm os seus
//! próprios `temas.json`; o teste deles chama [`verificar_catalogo`] (ou [`verificar_contraste`]
//! para uma paleta só) e falha se a lista não vier vazia.

use super::tons::contraste;
use super::{CatalogoDeTemas, Paleta};
use egui::Color32;
use std::fmt;

/// Um par de cores abaixo do mínimo.
#[derive(Debug, Clone, PartialEq)]
pub struct FalhaDeContraste {
    /// O papel do texto ou do traço (`tinta`, `borda`, `anel_de_foco`...).
    pub papel: &'static str,
    /// O papel do fundo (`superficie_1`, `destaque`...).
    pub fundo: &'static str,
    /// A razão medida (1 a 21).
    pub razao: f32,
    /// A razão mínima exigida para esse par.
    pub minimo: f32,
}

impl fmt::Display for FalhaDeContraste {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} sobre {}: {:.2}:1 (mínimo {}:1)",
            self.papel, self.fundo, self.razao, self.minimo
        )
    }
}

/// Confere os pares de cor da `paleta`: texto (`tinta`, `tinta_suave`) 4,5:1 nas três
/// superfícies; `tinta_desabilitada`, `anel_de_foco` e `destaque` 3:1; `borda` 1,5:1;
/// `sobre_destaque` 4,5:1 sobre `destaque`. Lista vazia: tudo certo.
pub fn verificar_contraste(paleta: &Paleta) -> Vec<FalhaDeContraste> {
    let p = paleta;
    let mut falhas = Vec::new();
    let mut exigir =
        |papel: &'static str, a: Color32, fundo: &'static str, b: Color32, minimo: f32| {
            let razao = contraste(a, b);
            if razao < minimo {
                falhas.push(FalhaDeContraste {
                    papel,
                    fundo,
                    razao,
                    minimo,
                });
            }
        };
    let superficies = [
        ("superficie_1", p.superficie_1),
        ("superficie_2", p.superficie_2),
        ("superficie_3", p.superficie_3),
    ];
    for (n, s) in superficies {
        exigir("tinta", p.tinta, n, s, 4.5);
        exigir("tinta_suave", p.tinta_suave, n, s, 4.5);
    }
    for (n, s) in &superficies[..2] {
        exigir("tinta_desabilitada", p.tinta_desabilitada, n, *s, 3.0);
        exigir("borda", p.borda, n, *s, 1.5);
        exigir("anel_de_foco", p.anel_de_foco, n, *s, 3.0);
    }
    exigir("destaque", p.destaque, "superficie_2", p.superficie_2, 3.0);
    exigir(
        "sobre_destaque",
        p.sobre_destaque,
        "destaque",
        p.destaque,
        4.5,
    );
    falhas
}

/// Confere todos os Temas do catálogo. Devolve `(id do tema, falha)`; vazio: tudo certo.
pub fn verificar_catalogo(catalogo: &CatalogoDeTemas) -> Vec<(String, FalhaDeContraste)> {
    let mut todas = Vec::new();
    for tema in catalogo.temas() {
        let Ok(paleta) = Paleta::de(tema) else {
            continue;
        };
        for f in verificar_contraste(&paleta) {
            todas.push((tema.id.clone(), f));
        }
    }
    todas
}
