//! Relatório de contraste por tema (spec §4 e §9): cada par declarado com papel, mínimo e
//! razão. Texto 4,5:1 (7:1 em AAA), componentes e estados funcionais 3:1 (4,5:1 em AAA),
//! foco 3:1 contra o que fica ao lado. Estados de hover e seleção entram compostos sobre a
//! superfície, como aparecem na tela.

use crate::cor::{Rgba, contraste};
use crate::tema::{Contraste, TemaDs};
use serde::Serialize;

/// Um par verificado.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Par {
    pub papel: String,
    pub frente: String,
    pub fundo: String,
    pub razao: f32,
    pub minimo: f32,
}

impl Par {
    pub fn passa(&self) -> bool {
        self.razao + 1e-3 >= self.minimo
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tipo {
    Texto,
    Funcional,
}

/// Todos os pares verificados de um tema, passem ou não.
pub fn relatorio(t: &TemaDs) -> Vec<Par> {
    let aaa = t.contraste == Contraste::Aaa;
    let minimo = |tipo| match (tipo, aaa) {
        (Tipo::Texto, false) => 4.5,
        (Tipo::Texto, true) => 7.0,
        (Tipo::Funcional, false) => 3.0,
        (Tipo::Funcional, true) => 4.5,
    };
    let c = |n: &str| t.exigir(n);
    let superficie = c("color-surface-1");
    // Fundos onde texto aparece. Os translúcidos entram compostos sobre a superfície.
    let fundos_de_texto: Vec<(&str, Rgba)> = vec![
        ("color-surface-0", c("color-surface-0")),
        ("color-surface-1", superficie),
        ("color-surface-2", c("color-surface-2")),
        ("color-popup", c("color-popup")),
        ("color-panel", c("color-panel")),
        ("color-chrome", c("color-chrome")),
        ("color-selection-active", c("color-selection-active")),
        (
            "color-control-hover",
            c("color-control-hover").sobre(superficie),
        ),
    ];
    let mut pares = Vec::new();
    let mut par = |papel: &str, frente: &str, fc: Rgba, fundo: &str, fb: Rgba, tipo| {
        pares.push(Par {
            papel: papel.to_owned(),
            frente: frente.to_owned(),
            fundo: fundo.to_owned(),
            razao: contraste(fc, fb),
            minimo: minimo(tipo),
        });
    };
    for texto in ["color-text-primary", "color-text-secondary"] {
        for (nf, f) in &fundos_de_texto {
            par("texto", texto, c(texto), nf, *f, Tipo::Texto);
        }
    }
    for (nf, f) in &fundos_de_texto[..3] {
        par("link", "color-link", c("color-link"), nf, *f, Tipo::Texto);
    }
    par(
        "texto da ação",
        "color-action-primary-fg",
        c("color-action-primary-fg"),
        "color-action-primary-bg",
        c("color-action-primary-bg"),
        Tipo::Texto,
    );
    par(
        "texto da ação (hover)",
        "color-action-primary-fg",
        c("color-action-primary-fg"),
        "color-action-primary-bg-hover",
        c("color-action-primary-bg-hover"),
        Tipo::Texto,
    );
    par(
        "texto da ação destrutiva",
        "color-action-destructive-fg",
        c("color-action-destructive-fg"),
        "color-action-destructive-bg",
        c("color-action-destructive-bg"),
        Tipo::Texto,
    );
    par(
        "texto invertido (dica, toast)",
        "color-text-inverse",
        c("color-text-inverse"),
        "color-text-primary",
        c("color-text-primary"),
        Tipo::Texto,
    );
    for estado in ["info", "success", "warning", "danger", "pending", "neutral"] {
        let n = format!("color-{estado}");
        let s = format!("color-{estado}-subtle");
        par(
            "estado",
            &n,
            c(&n),
            "color-surface-1",
            superficie,
            Tipo::Texto,
        );
        par("estado", &n, c(&n), &s, c(&s), Tipo::Texto);
    }
    for (nf, f) in [
        ("color-canvas", c("color-canvas")),
        ("color-surface-1", superficie),
        ("color-surface-2", c("color-surface-2")),
    ] {
        par(
            "contorno funcional",
            "color-border-functional",
            c("color-border-functional"),
            nf,
            f,
            Tipo::Funcional,
        );
        par(
            "foco",
            "color-focus",
            c("color-focus"),
            nf,
            f,
            Tipo::Funcional,
        );
        par(
            "ação",
            "color-action-primary-bg",
            c("color-action-primary-bg"),
            nf,
            f,
            Tipo::Funcional,
        );
    }
    pares
}

/// Só os pares que não passam.
pub fn falhas(t: &TemaDs) -> Vec<Par> {
    relatorio(t).into_iter().filter(|p| !p.passa()).collect()
}
