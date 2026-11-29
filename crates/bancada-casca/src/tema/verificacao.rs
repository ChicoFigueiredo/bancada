//! Verificação de contraste (WCAG 2.x) dos papéis de cor de uma [`Paleta`]. Os apps têm os seus
//! próprios `temas.json`; o teste deles chama [`verificar_catalogo`] (ou [`verificar_contraste`]
//! para uma paleta só) e falha se a lista não vier vazia.

use super::tons::contraste;
use super::{CatalogoDeTemas, Paleta, TemaResolvido};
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

/// O nível de contraste WCAG 2 que um Tema promete (`contrast` no `temas.json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NivelDeContraste {
    /// AA: texto 4,5:1; contornos, anel de foco e marcas 3:1.
    #[default]
    Aa,
    /// AAA: texto 7:1; o resto dos pares 4,5:1.
    Aaa,
}

impl NivelDeContraste {
    /// `"aaa"` (sem diferenciar maiúsculas) é AAA; qualquer outro texto é AA.
    pub fn do_texto(texto: &str) -> Self {
        if texto.trim().eq_ignore_ascii_case("aaa") {
            Self::Aaa
        } else {
            Self::Aa
        }
    }

    /// A razão mínima do texto de Tom (e de `tinta` no AAA).
    pub fn minimo_do_texto(self) -> f32 {
        match self {
            Self::Aa => 4.5,
            Self::Aaa => 7.0,
        }
    }
}

/// Confere os pares de cor da `paleta` no nível AA: texto (`tinta`, `tinta_suave`) 4,5:1 nas três
/// superfícies; `tinta_desabilitada`, `anel_de_foco` e `destaque` 3:1; `borda` 1,5:1;
/// `sobre_destaque` 4,5:1 sobre `destaque`. Lista vazia: tudo certo.
pub fn verificar_contraste(paleta: &Paleta) -> Vec<FalhaDeContraste> {
    verificar_contraste_nivel(paleta, NivelDeContraste::Aa)
}

/// Confere a `paleta` no nível AAA: `tinta` e `tinta_suave` 7:1 nas três superfícies,
/// `sobre_destaque` 7:1 sobre `destaque`; `tinta_desabilitada`, `borda`, `borda_forte`,
/// `anel_de_foco` e `destaque` 4,5:1 nas superfícies 1 e 2.
pub fn verificar_contraste_aaa(paleta: &Paleta) -> Vec<FalhaDeContraste> {
    verificar_contraste_nivel(paleta, NivelDeContraste::Aaa)
}

/// Confere a `paleta` no `nivel` pedido (a assinatura de [`verificar_contraste`] não muda).
pub fn verificar_contraste_nivel(
    paleta: &Paleta,
    nivel: NivelDeContraste,
) -> Vec<FalhaDeContraste> {
    let aaa = nivel == NivelDeContraste::Aaa;
    let (texto, desabilitado, borda, anel, marca) = if aaa {
        (7.0, 4.5, 4.5, 4.5, 4.5)
    } else {
        (4.5, 3.0, 1.5, 3.0, 3.0)
    };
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
        exigir("tinta", p.tinta, n, s, texto);
        exigir("tinta_suave", p.tinta_suave, n, s, texto);
    }
    for (n, s) in &superficies[..2] {
        exigir(
            "tinta_desabilitada",
            p.tinta_desabilitada,
            n,
            *s,
            desabilitado,
        );
        exigir("borda", p.borda, n, *s, borda);
        exigir("anel_de_foco", p.anel_de_foco, n, *s, anel);
        if aaa {
            exigir("borda_forte", p.borda_forte, n, *s, 4.5);
        }
    }
    exigir(
        "destaque",
        p.destaque,
        "superficie_2",
        p.superficie_2,
        marca,
    );
    if aaa {
        exigir(
            "destaque",
            p.destaque,
            "superficie_1",
            p.superficie_1,
            marca,
        );
    }
    exigir(
        "sobre_destaque",
        p.sobre_destaque,
        "destaque",
        p.destaque,
        texto,
    );
    falhas
}

/// Confere as cores de Tom de um Tema como texto: `info`, `success`, `warning`, `danger` e o
/// texto do ouro (`gold-ink`; `gold` quando o Tema não o tem), cada uma sobre o seu `-subtle` e
/// sobre `surface-1`: 4,5:1 no AA, 7:1 no AAA. O `gold` em si é enfeite (hero, ícone do aviso),
/// nunca texto, por isso o par de texto do ouro é o `gold-ink`.
pub fn verificar_tons(tema: &TemaResolvido, nivel: NivelDeContraste) -> Vec<FalhaDeContraste> {
    let minimo = nivel.minimo_do_texto();
    let superficie = tema.cor("surface-1");
    let mut falhas = Vec::new();
    let pares: [(&'static str, &[&str], &'static str); 5] = [
        ("info", &["info"], "info-subtle"),
        ("success", &["success"], "success-subtle"),
        ("warning", &["warning"], "warning-subtle"),
        ("danger", &["danger"], "danger-subtle"),
        ("gold-ink", &["gold-ink", "gold"], "gold-subtle"),
    ];
    for (papel, candidatos, sutil) in pares {
        let Some(cor) = candidatos.iter().find_map(|n| tema.cor(n)) else {
            continue;
        };
        let alvos = [(sutil, tema.cor(sutil)), ("surface-1", superficie)];
        for (nome, fundo) in alvos {
            let Some(fundo) = fundo else { continue };
            let razao = contraste(cor, fundo);
            if razao < minimo {
                falhas.push(FalhaDeContraste {
                    papel,
                    fundo: if nome == "surface-1" {
                        "surface-1"
                    } else {
                        sutil
                    },
                    razao,
                    minimo,
                });
            }
        }
    }
    falhas
}

/// Confere todos os Temas do catálogo: os pares da [`Paleta`] no nível que cada Tema declara em
/// `contrast` (`"aaa"` é AAA, o resto AA). Devolve `(id do tema, falha)`; vazio: tudo certo.
pub fn verificar_catalogo(catalogo: &CatalogoDeTemas) -> Vec<(String, FalhaDeContraste)> {
    let mut todas = Vec::new();
    for (tema, descricao) in catalogo.temas().iter().zip(catalogo.descricoes()) {
        let Ok(paleta) = Paleta::de(tema) else {
            continue;
        };
        for f in verificar_contraste_nivel(&paleta, descricao.nivel_de_contraste()) {
            todas.push((tema.id.clone(), f));
        }
    }
    todas
}

/// Como [`verificar_catalogo`], para as cores de Tom ([`verificar_tons`]), no nível de cada Tema.
pub fn verificar_tons_do_catalogo(catalogo: &CatalogoDeTemas) -> Vec<(String, FalhaDeContraste)> {
    let mut todas = Vec::new();
    for (tema, descricao) in catalogo.temas().iter().zip(catalogo.descricoes()) {
        for f in verificar_tons(tema, descricao.nivel_de_contraste()) {
            todas.push((tema.id.clone(), f));
        }
    }
    todas
}
