//! Normalização de consulta e de texto indexado: caixa, acento e espaços.

use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

/// Normaliza para comparação: minúsculas, sem marcas de acento (NFD sem categoria M), com
/// hífen, sublinhado e espaços de qualquer largura reduzidos a um espaço, sem espaços nas pontas.
///
/// Pontuação e símbolos ficam: `+` continua `+`. O resultado pode ser vazio (por exemplo, para
/// uma consulta feita só de marcas combinantes).
#[must_use]
pub fn normalizar(s: &str) -> String {
    let mut saida = String::with_capacity(s.len());
    let mut pendente = false;
    let emitir = |c: char, saida: &mut String, pendente: &mut bool| {
        if c.is_whitespace() || c == '-' || c == '_' {
            *pendente = true;
            return;
        }
        if *pendente && !saida.is_empty() {
            saida.push(' ');
        }
        *pendente = false;
        saida.push(c);
    };
    if s.is_ascii() {
        for c in s.chars() {
            emitir(c.to_ascii_lowercase(), &mut saida, &mut pendente);
        }
    } else {
        for c in s.nfd() {
            if is_combining_mark(c) {
                continue;
            }
            for m in c.to_lowercase() {
                emitir(m, &mut saida, &mut pendente);
            }
        }
    }
    saida
}

/// Se `s` é exatamente um grafema (UAX #29): uma sequência com ZWJ, bandeira, tom de pele ou
/// teclado é um só item do seletor.
#[must_use]
pub fn eh_grafema_unico(s: &str) -> bool {
    use unicode_segmentation::UnicodeSegmentation;
    let mut g = s.graphemes(true);
    g.next().is_some() && g.next().is_none()
}

/// Separa um texto normalizado em palavras.
pub(crate) fn palavras(normalizado: &str) -> impl Iterator<Item = &str> {
    normalizado.split(' ').filter(|p| !p.is_empty())
}

/// Distância de edição limitada: devolve `true` se `a` e `b` diferem em no máximo `max` edições.
pub(crate) fn proximas(a: &str, b: &str, max: usize) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a.len().abs_diff(b.len()) > max {
        return false;
    }
    let mut anterior: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut atual = vec![i + 1];
        let mut menor = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let custo = usize::from(ca != cb);
            let v = (anterior[j] + custo)
                .min(anterior[j + 1] + 1)
                .min(atual[j] + 1);
            menor = menor.min(v);
            atual.push(v);
        }
        if menor > max {
            return false;
        }
        anterior = atual;
    }
    anterior[b.len()] <= max
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn caixa_acento_e_espacos() {
        assert_eq!(normalizar("  ÁLEF   Hebraico "), "alef hebraico");
        assert_eq!(normalizar("Interseção"), "intersecao");
        assert_eq!(normalizar("meia-risca"), "meia risca");
        assert_eq!(normalizar("RAIZ\tQUADRADA"), "raiz quadrada");
        assert_eq!(normalizar("Ω"), "ω");
        assert_eq!(normalizar("+"), "+");
        assert_eq!(normalizar("\u{0301}"), "");
    }

    #[test]
    fn distancia_limitada() {
        assert!(proximas("alfa", "alfaa", 1));
        assert!(proximas("interseccao", "intersecao", 1));
        assert!(!proximas("alfa", "beta", 1));
        assert!(proximas("heart", "heart", 0));
    }
}
