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

// ---------------------------------------------------------------------------------------------
// Cobertura do seletor de caracteres com as fontes de reserva (`fontes-de-simbolos`).
// ---------------------------------------------------------------------------------------------
#[cfg(feature = "fontes-de-simbolos")]
mod reservas {
    use super::*;
    use bancada_unicode::{Categoria, Indice};

    /// Códigos que algum arquivo da família proporcional ou da monoespaçada mapeia.
    fn codigos_das_familias(defs: &FontDefinitions) -> BTreeSet<u32> {
        let mut todos = BTreeSet::new();
        for f in [FontFamily::Proportional, FontFamily::Monospace] {
            for k in &defs.families[&f] {
                let fonte = FontRef::new(&defs.font_data[k].font).unwrap();
                todos.extend(fonte.charmap().mappings().map(|(cp, _)| cp));
            }
        }
        todos
    }

    /// Como o seletor: seletores de variação, junções, moldura de teclado e etiquetas não pedem glifo.
    fn sem_glifo_proprio(c: char) -> bool {
        matches!(
            c,
            '\u{200C}' | '\u{200D}' | '\u{20E3}' | '\u{FE00}'..='\u{FE0F}'
        ) || ('\u{E0020}'..='\u{E007F}').contains(&c)
            || ('\u{E0100}'..='\u{E01EF}').contains(&c)
    }

    fn item_coberto(item: &bancada_unicode::Item, cobertos: &BTreeSet<u32>) -> bool {
        item.invisivel_ou_combinante
            || item
                .texto
                .chars()
                .filter(|c| !sem_glifo_proprio(*c))
                .all(|c| cobertos.contains(&(c as u32)))
    }

    /// Itens de uma categoria sem glifo nas fontes de `defs`, só entre os de um código visível (as
    /// sequências emoji que exigem *shaping* o seletor esconde em `so_com_glifo`).
    fn sem_glifo_por_categoria(defs: &FontDefinitions) -> Vec<(Categoria, usize, usize)> {
        let indice = Indice::embutido();
        let cobertos = codigos_das_familias(defs);
        Categoria::TODAS
            .into_iter()
            .filter(|c| !c.eh_virtual())
            .map(|c| {
                let itens: Vec<_> = indice
                    .da_categoria(c)
                    .into_iter()
                    .filter(|i| {
                        i.texto.chars().filter(|c| !sem_glifo_proprio(*c)).count() == 1
                            && !i.texto.contains(['\u{200D}', '\u{20E3}'])
                    })
                    .collect();
                let sem = itens.iter().filter(|i| !item_coberto(i, &cobertos)).count();
                (c, sem, itens.len())
            })
            .collect()
    }

    #[test]
    fn cobertura_do_seletor_antes_e_depois_das_fontes_de_reserva() {
        let antes = FontDefinitions::default();
        let sem_reserva = {
            // As cinco famílias e a mono, sem as reservas Noto.
            let mut d = definicoes_com_familia("bancada", FontDefinitions::default());
            for l in d.families.values_mut() {
                l.retain(|k| !k.starts_with("bancada-ui-reserva-"));
            }
            d
        };
        let depois = definicoes_com_familia("bancada", FontDefinitions::default());
        let a = sem_glifo_por_categoria(&antes);
        let m = sem_glifo_por_categoria(&sem_reserva);
        let d = sem_glifo_por_categoria(&depois);
        println!(
            "categoria: sem glifo (só egui) -> (família, sem reserva) -> (com reserva) / total"
        );
        for i in 0..a.len() {
            println!(
                "{:?}: {} -> {} -> {} / {}",
                a[i].0, a[i].1, m[i].1, d[i].1, a[i].2
            );
        }
        let soma = |v: &[(Categoria, usize, usize)]| v.iter().map(|x| x.1).sum::<usize>();
        println!("total: {} -> {} -> {}", soma(&a), soma(&m), soma(&d));
        // Onde ainda falta: os blocos com mais itens sem glifo (só com as reservas).
        let cobertos = codigos_das_familias(&depois);
        let mut por_bloco: std::collections::BTreeMap<(String, String), usize> = Default::default();
        for item in Indice::embutido().itens() {
            let um_codigo = item
                .texto
                .chars()
                .filter(|c| !sem_glifo_proprio(*c))
                .count()
                == 1
                && !item.texto.contains(['\u{200D}', '\u{20E3}']);
            if um_codigo && !item_coberto(item, &cobertos) {
                let chave = (item.categoria.id().to_owned(), item.bloco.clone());
                *por_bloco.entry(chave).or_default() += 1;
            }
        }
        let mut ordem: Vec<_> = por_bloco.into_iter().collect();
        ordem.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
        for ((cat, bloco), n) in ordem.iter().take(40) {
            println!("falta: {cat} / {bloco}: {n}");
        }
        assert!(soma(&d) < soma(&m) && soma(&m) <= soma(&a));
        // Emojis e matemática ficam (quase) completos com as reservas.
        for (c, sem, total) in &d {
            // Sobram os emojis do Unicode 16 (a Noto Emoji 3.002 vai até o 15.1) e os símbolos tipo
            // letra (U+2100-214F) que nenhuma das quatro fontes tem.
            let tolerado = match c {
                Categoria::Emojis | Categoria::Conjuntos => 1,
                Categoria::Matematica => 3,
                _ => continue,
            };
            assert!(
                *sem * 100 <= *total * tolerado,
                "{c:?}: {sem} de {total} sem glifo"
            );
        }
    }

    #[test]
    fn emojis_e_simbolos_comuns_tem_glifo_com_as_reservas() {
        let defs = definicoes_com_familia("bancada", FontDefinitions::default());
        let cobertos = codigos_das_familias(&defs);
        let faltam: Vec<char> = "😀🚈🌈☔❤✅∮⨁⟦ℵ∡"
            .chars()
            .filter(|c| !cobertos.contains(&(*c as u32)))
            .collect();
        assert!(faltam.is_empty(), "sem glifo: {faltam:?}");
    }
}
