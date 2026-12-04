//! Nomes das escritas (propriedade Script) em português, para rótulos e busca.

const PT: &[(&str, &str)] = &[
    ("Latin", "Latino"),
    ("Greek", "Grego"),
    ("Cyrillic", "Cirílico"),
    ("Armenian", "Armênio"),
    ("Hebrew", "Hebraico"),
    ("Arabic", "Árabe"),
    ("Syriac", "Siríaco"),
    ("Thaana", "Thaana"),
    ("Devanagari", "Devanágari"),
    ("Bengali", "Bengali"),
    ("Gurmukhi", "Gurmukhi"),
    ("Gujarati", "Guzerate"),
    ("Tamil", "Tâmil"),
    ("Telugu", "Telugo"),
    ("Kannada", "Canarim"),
    ("Malayalam", "Malaiala"),
    ("Sinhala", "Cingalês"),
    ("Thai", "Tailandês"),
    ("Lao", "Laosiano"),
    ("Tibetan", "Tibetano"),
    ("Myanmar", "Birmanês"),
    ("Georgian", "Georgiano"),
    ("Hangul", "Hangul"),
    ("Ethiopic", "Etíope"),
    ("Cherokee", "Cherokee"),
    ("Khmer", "Khmer"),
    ("Mongolian", "Mongol"),
    ("Hiragana", "Hiragana"),
    ("Katakana", "Katakana"),
    ("Bopomofo", "Bopomofo"),
    ("Han", "Han (ideogramas)"),
    ("Coptic", "Copta"),
    ("Runic", "Rúnico"),
    ("Ogham", "Ogâmico"),
    ("Braille", "Braille"),
    ("Egyptian_Hieroglyphs", "Hieróglifos egípcios"),
    ("Cuneiform", "Cuneiforme"),
    ("Phoenician", "Fenício"),
    ("Gothic", "Gótico"),
];

/// O nome da escrita no idioma: em português quando conhecido, senão o do Unicode (com espaços).
#[must_use]
pub fn nome_da_escrita(escrita: &str, locale: &str) -> String {
    if locale.to_ascii_lowercase().starts_with("pt")
        && let Some((_, pt)) = PT.iter().find(|(en, _)| *en == escrita)
    {
        return (*pt).to_owned();
    }
    escrita.replace('_', " ")
}

/// O nome em português, se houver (para a busca por `hebraico`, `grego`).
pub(crate) fn nome_pt_da_escrita(escrita: &str) -> Option<&'static str> {
    PT.iter().find(|(en, _)| *en == escrita).map(|(_, pt)| *pt)
}
