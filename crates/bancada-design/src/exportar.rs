//! Exportação da mesma fonte para outros renderizadores (spec §3 e §4): CSS com custom
//! properties por `[data-tema][data-esquema]` (o mesmo contrato do kit HTML do Design System) e
//! JSON no formato DTCG 2025.10 para os tipos cobertos (cor e dimensão). O egui lê a mesma
//! resolução direto, sem passar por texto.

use crate::catalogo::Catalogo;
use crate::tema::TemaDs;
use serde_json::{Map, Value, json};
use std::fmt::Write;

fn css_cor(c: crate::cor::Rgba) -> String {
    if c.opaca() {
        c.para_hex()
    } else {
        format!(
            "rgb({} {} {} / {:.3})",
            c.r,
            c.g,
            c.b,
            f32::from(c.a) / 255.0
        )
    }
}

fn bloco_css(t: &TemaDs, saida: &mut String) {
    let _ = writeln!(
        saida,
        "[data-tema=\"{}\"][data-esquema=\"{}\"] {{",
        t.familia,
        t.esquema.id()
    );
    for (n, c) in &t.semanticos {
        let _ = writeln!(saida, "  --{n}: {};", css_cor(*c));
    }
    for (n, c) in &t.componentes {
        let _ = writeln!(saida, "  --{n}: {};", css_cor(*c));
    }
    let m = &t.metricas;
    let _ = writeln!(saida, "  --font-ui: \"{}\";", m.fonte_ui);
    for (n, v) in [
        ("text-body", m.texto),
        ("leading-body", m.linha),
        ("control-h", m.controle),
        ("control-h-compact", m.controle_compacto),
        ("control-px", m.controle_px),
        ("control-gap", m.controle_vao),
        ("group-gap", m.grupo_vao),
        ("inset-content", m.inset_conteudo),
        ("titlebar-h", m.barra_titulo),
        ("toolbar-h", m.toolbar),
        ("radius-1", m.raios[0]),
        ("radius-2", m.raios[1]),
        ("radius-3", m.raios[2]),
        ("radius-4", m.raios[3]),
        ("border-w", m.borda),
        ("focus-width", m.foco_largura),
    ] {
        let _ = writeln!(saida, "  --{n}: {v}px;");
    }
    let _ = writeln!(saida, "  --icon-stroke: {};", m.traco_icone);
    let _ = writeln!(saida, "}}");
}

/// CSS de todas as versões selecionáveis do catálogo.
pub fn css(catalogo: &Catalogo) -> String {
    let mut s = String::from(
        "/* Gerado por bancada-design a partir de dados/design-system.json. Não edite à mão. */\n",
    );
    for i in catalogo.selecionaveis() {
        bloco_css(&i.claro, &mut s);
        bloco_css(&i.escuro, &mut s);
    }
    s
}

fn dtcg_tema(t: &TemaDs) -> Value {
    let mut cores = Map::new();
    for (n, c) in t.semanticos.iter().chain(&t.componentes) {
        cores.insert(
            n.clone(),
            json!({ "$type": "color", "$value": {
                "colorSpace": "srgb",
                "components": [f32::from(c.r) / 255.0, f32::from(c.g) / 255.0, f32::from(c.b) / 255.0],
                "alpha": f32::from(c.a) / 255.0,
                "hex": c.para_hex()
            }}),
        );
    }
    let m = &t.metricas;
    let dim = |v: f32| json!({ "$type": "dimension", "$value": { "value": v, "unit": "px" } });
    json!({
        "color": cores,
        "size": {
            "control-h": dim(m.controle), "control-h-compact": dim(m.controle_compacto),
            "control-px": dim(m.controle_px), "control-gap": dim(m.controle_vao),
            "group-gap": dim(m.grupo_vao), "inset-content": dim(m.inset_conteudo),
            "titlebar-h": dim(m.barra_titulo), "toolbar-h": dim(m.toolbar),
            "radius-1": dim(m.raios[0]), "radius-2": dim(m.raios[1]),
            "radius-3": dim(m.raios[2]), "radius-4": dim(m.raios[3]),
            "focus-width": dim(m.foco_largura), "border-w": dim(m.borda)
        },
        "font": { "ui": { "$type": "fontFamily", "$value": m.fonte_ui } }
    })
}

/// JSON DTCG 2025.10: um grupo por `familia-esquema`, com `$extensions` do manifesto.
pub fn dtcg(catalogo: &Catalogo) -> String {
    let mut raiz = Map::new();
    for i in catalogo.selecionaveis() {
        for t in [&i.claro, &i.escuro] {
            let mut v = dtcg_tema(t);
            if let Some(o) = v.as_object_mut() {
                o.insert(
                    "$extensions".into(),
                    json!({ "bancada.manifesto": serde_json::to_value(&i.manifesto).unwrap_or(Value::Null) }),
                );
            }
            raiz.insert(t.id(), v);
        }
    }
    serde_json::to_string_pretty(&Value::Object(raiz)).unwrap_or_default()
}
