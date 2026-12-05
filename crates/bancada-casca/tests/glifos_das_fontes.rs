//! Todo caractere de símbolo escrito num rótulo de componente precisa ter glifo nas fontes de
//! cada família do Design System (mais as padrão do egui). A conferência lê a tabela de caracteres
//! das fontes de `definicoes_com_familia`: `Fonts::has_glyph` do egui dá falso negativo para
//! o que só a última fonte da cadeia tem. Sem isso o texto vira o quadradinho
//! de tofu, como aconteceu com ✕, ✎, ● e ⇄.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use bancada_casca::egui::{FontDefinitions, FontFamily};
use bancada_casca::fontes::definicoes_com_familia;
use bancada_casca::icones::{ids_do_catalogo, resolver_alias};
use skrifa::{FontRef, MetadataProvider};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const FAMILIAS: [&str; 5] = ["bancada", "bruma", "oficina", "estudio", "alto-contraste"];

/// Arquivos de interface escaneados. O seletor de caracteres mostra Unicode arbitrário de
/// propósito (os glifos dele vêm do catálogo), então fica de fora.
fn arquivos() -> Vec<PathBuf> {
    fn visitar(d: &Path, saida: &mut Vec<PathBuf>) {
        for e in std::fs::read_dir(d).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                visitar(&p, saida);
            } else if p.extension().is_some_and(|x| x == "rs")
                && p.file_name().is_some_and(|n| n != "seletor_unicode.rs")
            {
                saida.push(p);
            }
        }
    }
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut v = Vec::new();
    visitar(&src.join("componentes"), &mut v);
    visitar(&src.join("vista"), &mut v);
    visitar(&src.join("notificacoes"), &mut v);
    v.extend(["vista.rs", "atalhos.rs"].map(|n| src.join(n)));
    v
}

/// Símbolos (fora do Latin e da pontuação comum) que aparecem em código, sem comentários nem
/// módulos de teste.
fn simbolos_literais() -> BTreeSet<char> {
    let mut achados = BTreeSet::new();
    for arq in arquivos() {
        let fonte = std::fs::read_to_string(&arq).unwrap();
        let codigo = fonte.split("#[cfg(test)]").next().unwrap();
        for linha in codigo.lines() {
            let t = linha.trim_start();
            if t.starts_with("//") {
                continue;
            }
            let sem_comentario = linha.split(" // ").next().unwrap();
            achados.extend(sem_comentario.chars().filter(|c| *c as u32 >= 0x2000));
        }
    }
    achados
}

#[test]
fn simbolos_dos_rotulos_tem_glifo_em_todas_as_familias() {
    let simbolos = simbolos_literais();
    assert!(!simbolos.is_empty(), "o escaneamento não achou nada");
    let texto: String = simbolos.iter().collect();
    for familia in FAMILIAS {
        let defs = definicoes_com_familia(familia, FontDefinitions::default());
        let fontes: Vec<&[u8]> = defs.families[&FontFamily::Proportional]
            .iter()
            .map(|k| &*defs.font_data[k].font)
            .collect();
        assert!(fontes.len() > 3, "família {familia}: fontes não instaladas");
        let faltam: Vec<String> = simbolos
            .iter()
            .filter(|c| {
                !fontes
                    .iter()
                    .any(|bytes| FontRef::new(bytes).is_ok_and(|f| f.charmap().map(**c).is_some()))
            })
            .map(|c| format!("{c} U+{:04X}", *c as u32))
            .collect();
        assert!(
            faltam.is_empty(),
            "família {familia}: sem glifo na proporcional para {faltam:?} (de {texto:?})"
        );
    }
}

#[test]
fn icones_da_barra_contextual_existem_no_catalogo() {
    // O botão de limpar usa o glifo vetorial "fechar", que também é um id do catálogo.
    assert!(ids_do_catalogo().contains(&"fechar"));
    assert_eq!(resolver_alias("fechar"), "fechar");
    assert!(bancada_casca::vista::glifos::Glifo::da_casca("fechar").is_some());
}
