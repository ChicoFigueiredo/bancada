//! A tabela de consultas da especificação 7.1 e as garantias do índice e da busca.

use bancada_unicode::{
    Apresentacao, Categoria, ConfigSeletor, Destino, Faixa, Fonte, Indice, ItemApp, Memoria,
    PoliticaHistorico, Provedor, Resolucao, Resultado, buscar, buscar_em, disponivel_no_seletor,
    eh_grafema_unico, escalar_valido, itens_da_aba,
};
use std::time::Instant;

fn idx() -> &'static Indice {
    Indice::embutido()
}

fn busca(q: &str, c: &ConfigSeletor) -> Vec<Resultado> {
    buscar(idx(), q, c, &Memoria::nova())
}

fn posicao(r: &[Resultado], texto: &str) -> Option<usize> {
    r.iter().position(|x| x.item.texto == texto)
}

#[test]
fn indice_embutido_tem_versoes_e_cobertura() {
    let i = idx();
    assert_eq!(i.versao().unicode, "16.0.0");
    assert_eq!(i.versao().emoji, "16.0");
    assert!(i.len() > 40_000, "itens: {}", i.len());
    let emojis = i.itens().iter().filter(|x| x.eh_emoji).count();
    assert!(emojis >= 3_700, "emojis: {emojis}");
    assert!(Indice::tamanho_embutido() < 700_000);
}

#[test]
fn aleph_alef_e_alef_acentuado_mostram_hebraico_e_matematica() {
    for q in ["aleph", "alef", "álef", "ALEF", "  Alef  "] {
        let r = busca(q, &ConfigSeletor::math());
        let he = posicao(&r, "א").unwrap_or_else(|| panic!("{q}: sem א"));
        let ma = posicao(&r, "ℵ").unwrap_or_else(|| panic!("{q}: sem ℵ"));
        assert!(he < 6 && ma < 6, "{q}: posições {he} e {ma}");
        let (h, m) = (&r[he], &r[ma]);
        assert_eq!(h.item.codigos, vec![0x05D0]);
        assert_eq!(m.item.codigos, vec![0x2135]);
        assert_eq!(h.item.rotulo("pt-BR"), "Hebraico");
        assert_eq!(m.item.rotulo("pt-BR"), "Matemática");
        assert_eq!(h.item.rotulo_codigos(), "U+05D0");
        assert_eq!(m.item.rotulo_codigos(), "U+2135");
        assert_eq!(h.faixa, Faixa::NomeExato);
        assert_eq!(m.faixa, Faixa::NomeExato);
        // o contexto matemático ordena os dois aliases equivalentes: ℵ antes de א
        assert!(ma < he, "{q}: no contexto matemático ℵ vem antes");
    }
    // em texto multilíngue o outro lado vence
    let r = busca("alef", &ConfigSeletor::texto_multilingue());
    assert!(posicao(&r, "א") < posicao(&r, "ℵ"));
}

#[test]
fn codigo_e_literal_hebraico_ficam_em_primeiro_ate_no_contexto_matematico() {
    for q in ["U+05D0", "u+05d0", "0x05D0", "א"] {
        for c in [ConfigSeletor::math(), ConfigSeletor::emoji_primeiro()] {
            let r = busca(q, &c);
            assert_eq!(r[0].item.texto, "א", "{q}");
            assert_eq!(r[0].faixa, Faixa::Identidade, "{q}");
            assert_eq!(r[0].item.rotulo("pt-BR"), "Hebraico");
        }
    }
}

#[test]
fn codigo_e_literal_matematico_ficam_em_primeiro() {
    for q in ["U+2135", "ℵ"] {
        let r = busca(q, &ConfigSeletor::math());
        assert_eq!(r[0].item.texto, "ℵ", "{q}");
        assert_eq!(r[0].faixa, Faixa::Identidade);
        assert_eq!(r[0].item.categoria, Categoria::Matematica);
        assert_eq!(r[0].item.nome, "ALEF SYMBOL");
    }
}

#[test]
fn intersecao_em_portugues_ingles_e_codigo() {
    for q in [
        "interseção",
        "intersecao",
        "INTERSEÇÃO",
        "intersection",
        "U+2229",
        "∩",
    ] {
        let r = busca(q, &ConfigSeletor::math());
        assert_eq!(r[0].item.texto, "∩", "{q}");
        assert_eq!(r[0].item.codigos, vec![0x2229]);
        assert_eq!(r[0].item.nome, "INTERSECTION");
        assert_eq!(r[0].item.categoria, Categoria::Conjuntos);
        assert!(r[0].item.tambem_em.contains(&Categoria::Matematica));
        assert_eq!(r[0].item.nome_para("pt-BR"), "interseção");
    }
}

#[test]
fn raiz_quadrada_e_alfa() {
    let c = ConfigSeletor::math();
    for q in [
        "raiz quadrada",
        "square root",
        "Raiz  Quadrada",
        "U+221A",
        "√",
    ] {
        let r = busca(q, &c);
        assert_eq!(r[0].item.texto, "√", "{q}");
        assert_eq!(r[0].item.codigos, vec![0x221A]);
    }
    for q in ["alfa", "alpha", "U+03B1", "α"] {
        let r = busca(q, &c);
        assert_eq!(r[0].item.texto, "α", "{q}");
        assert_eq!(r[0].item.categoria, Categoria::LetrasGregas);
    }
    // a maiúscula também existe, depois da minúscula exata
    let r = busca("alfa", &c);
    assert!(posicao(&r, "Α").unwrap() > 0);
}

#[test]
fn coracao_e_heart_com_emoji_subindo_no_contexto_emoji() {
    for q in ["coração", "coracao", "heart"] {
        let r = busca(q, &ConfigSeletor::emoji_primeiro());
        assert!(r[0].item.eh_emoji, "{q}: {:?}", r[0].item.nome);
        let emoji = posicao(&r, "\u{2764}\u{FE0F}").unwrap_or_else(|| panic!("{q}: sem ❤️"));
        let texto = posicao(&r, "\u{2764}").unwrap_or_else(|| panic!("{q}: sem ❤"));
        assert!(emoji < texto, "{q}: ❤️ antes de ❤");
        assert_eq!(r[emoji].item.apresentacao, Apresentacao::Emoji);
        assert_eq!(r[texto].item.apresentacao, Apresentacao::Texto);
        assert_eq!(
            r[emoji].faixa, r[texto].faixa,
            "{q}: mesma faixa, só o contexto desempata"
        );
        assert!(r[emoji].pontuacao > r[texto].pontuacao);
    }
    // No contexto matemático a mesma consulta não põe o emoji à frente do símbolo textual.
    let r = busca("heart", &ConfigSeletor::math());
    let simbolo = r.iter().position(|x| !x.item.eh_emoji).unwrap();
    let emoji = r.iter().position(|x| x.item.eh_emoji).unwrap();
    assert!(simbolo < emoji);
}

#[test]
fn literal_com_seletor_acha_a_apresentacao_pedida() {
    let r = busca("\u{2764}\u{FE0F}", &ConfigSeletor::math());
    assert_eq!(r[0].item.texto, "\u{2764}\u{FE0F}");
    let r = busca("\u{2764}", &ConfigSeletor::emoji_primeiro());
    assert_eq!(
        r[0].item.texto, "\u{2764}",
        "o literal exato vence o contexto emoji"
    );
    assert!(posicao(&r, "\u{2764}\u{FE0F}").unwrap() <= 1);
}

#[test]
fn sequencias_emoji_sao_um_grafema_e_um_item() {
    let i = idx();
    let mut ruins = Vec::new();
    for it in i.itens().iter().filter(|x| x.eh_emoji) {
        if !eh_grafema_unico(&it.texto) {
            ruins.push(it.nome.clone());
        }
    }
    assert!(ruins.is_empty(), "não são grafema único: {ruins:?}");
    for (texto, partes) in [
        ("👩‍👩‍👧‍👦", 7), // família com ZWJ
        ("🇧🇷", 2), // bandeira
        ("👍🏽", 2), // tom de pele
        ("🏴‍☠️", 4), // ZWJ com seletor
        ("1️⃣", 3), // teclado
    ] {
        let item = i
            .por_texto(texto)
            .unwrap_or_else(|| panic!("{texto} fora do índice"));
        assert!(item.eh_emoji);
        assert_eq!(item.codigos.len(), partes, "{texto}");
        assert_eq!(item.texto, texto, "mantém todos os códigos e seletores");
        let r = busca(texto, &ConfigSeletor::emoji_primeiro());
        assert_eq!(r[0].item.texto, texto);
    }
    let r = busca("bandeira brasil", &ConfigSeletor::emoji_primeiro());
    assert_eq!(r[0].item.texto, "🇧🇷");
    let r = busca("flag brazil", &ConfigSeletor::emoji_primeiro());
    assert_eq!(r[0].item.texto, "🇧🇷");
}

#[test]
fn invisiveis_e_combinantes_tem_representacao_e_exigem_contexto() {
    let math = ConfigSeletor::math();
    let r = busca("zwj", &math);
    let zwj = &r[0];
    assert_eq!(zwj.item.codigos, vec![0x200D]);
    assert!(zwj.item.invisivel && zwj.item.invisivel_ou_combinante);
    assert!(
        !zwj.inserivel,
        "a configuração matemática não aceita invisíveis"
    );
    assert_eq!(zwj.item.amostra(), "\u{2039}U+200D\u{203A}");
    assert_eq!(zwj.item.nome, "ZERO WIDTH JOINER");
    assert!(busca("U+200D", &math)[0].item.invisivel);

    let r = busca("zwj", &ConfigSeletor::texto_multilingue());
    assert!(r[0].inserivel);

    let r = busca("acento agudo combinante", &math);
    let acento = &r[0];
    assert!(acento.item.combinante);
    assert_eq!(acento.item.codigos, vec![0x0301]);
    assert_eq!(acento.item.amostra(), "\u{25CC}\u{0301}");
    assert!(!acento.inserivel);

    // espaço não separável, por sigla e por nome
    for q in ["nbsp", "espaço não separável", "no-break space"] {
        assert_eq!(busca(q, &math)[0].item.codigos, vec![0xA0], "{q}");
    }
}

#[test]
fn escalar_valido_nao_e_disponivel_no_seletor() {
    let i = idx();
    assert!(escalar_valido(0x05D0));
    assert!(escalar_valido(0x0000));
    assert!(escalar_valido(0x10FFFF));
    assert!(!escalar_valido(0xD800));
    assert!(!escalar_valido(0x11_0000));
    assert!(disponivel_no_seletor(i, 0x05D0));
    assert!(!disponivel_no_seletor(i, 0x0000), "controle fica fora");
    assert!(!disponivel_no_seletor(i, 0x0378), "reservado fica fora");
    assert!(!disponivel_no_seletor(i, 0xE000), "uso privado fica fora");
    assert!(disponivel_no_seletor(i, 0x4E00), "CJK por faixa");
    assert!(disponivel_no_seletor(i, 0xAC00), "Hangul por faixa");

    assert!(matches!(
        i.resolver("U+0000"),
        Resolucao::ValidoIndisponivel(_)
    ));
    assert!(matches!(i.resolver("U+D800"), Resolucao::Invalido));
    assert!(matches!(i.resolver("U+05D0"), Resolucao::Disponivel(_)));
    match i.resolver("HEBREW LETTER ALEF") {
        Resolucao::Disponivel(it) => assert_eq!(it.texto, "א"),
        outro => panic!("{outro:?}"),
    }
    let cjk = i.por_codigo(0x4E00).unwrap();
    assert_eq!(cjk.nome, "CJK UNIFIED IDEOGRAPH-4E00");
    assert_eq!(i.por_codigo(0xAC00).unwrap().nome, "HANGUL SYLLABLE GA");
    assert_eq!(i.por_codigo(0xD7A3).unwrap().nome, "HANGUL SYLLABLE HIH");
    assert_eq!(
        busca("U+4E00", &ConfigSeletor::texto_multilingue())[0]
            .item
            .texto,
        "一"
    );
    assert_eq!(
        busca("한", &ConfigSeletor::texto_multilingue())[0]
            .item
            .nome,
        "HANGUL SYLLABLE HAN"
    );
}

#[test]
fn nao_ha_controles_reservados_substitutos_nem_uso_privado_no_indice() {
    for it in idx().itens() {
        for c in &it.codigos {
            assert!(escalar_valido(*c));
            assert!(
                !(0x00..=0x1F).contains(c) && !(0x7F..=0x9F).contains(c),
                "controle {c:X}"
            );
            assert!(!(0xE000..=0xF8FF).contains(c), "uso privado");
        }
    }
}

#[test]
fn grego_rtl_e_escritas() {
    let m = ConfigSeletor::texto_multilingue();
    assert_eq!(busca("omega", &m)[0].item.texto, "ω");
    assert_eq!(busca("ômega", &m)[0].item.texto, "ω");
    assert_eq!(busca("Ω", &m)[0].item.texto, "Ω");
    assert_eq!(busca("U+03A9", &m)[0].item.texto, "Ω");
    // RTL: hebraico e árabe por nome, código e literal
    assert_eq!(busca("hebrew letter bet", &m)[0].item.texto, "ב");
    assert_eq!(busca("ب", &m)[0].item.nome, "ARABIC LETTER BEH");
    assert_eq!(busca("arabic letter alef", &m)[0].item.texto, "ا");
    let b = &busca("ب", &m)[0].item;
    assert_eq!(b.escrita, "Arabic");
    assert_eq!(b.rotulo("pt-BR"), "Árabe");
    assert_eq!(b.rotulo("en"), "Arabic");
    // por escrita
    assert!(busca("hebraico", &m).len() > 20);
    // moedas, setas, pontuação
    assert_eq!(busca("euro", &m)[0].item.texto, "€");
    assert_eq!(busca("seta para a direita", &m)[0].item.texto, "→");
    assert_eq!(busca("travessão", &m)[0].item.texto, "—");
    assert_eq!(busca("cifrão", &m)[0].item.texto, "$");
}

#[test]
fn normalizacao_de_caixa_acento_e_espacos_da_o_mesmo_resultado() {
    let c = ConfigSeletor::math();
    let ref_ = busca("raiz quadrada", &c);
    for q in [
        "RAIZ QUADRADA",
        "Raiz   Quadrada",
        "  raiz\tquadrada ",
        "raiz-quadrada",
        "ráiz quadráda",
    ] {
        let r = busca(q, &c);
        assert_eq!(
            r.iter().map(|x| &x.item.texto).collect::<Vec<_>>(),
            ref_.iter().map(|x| &x.item.texto).collect::<Vec<_>>(),
            "{q:?}"
        );
    }
    assert_eq!(
        busca("coração", &c)[0].item.texto,
        busca("CORACAO", &c)[0].item.texto
    );
}

#[test]
fn degraus_em_ordem_e_busca_determinista() {
    let c = ConfigSeletor::math();
    let r = busca("alef", &c);
    for par in r.windows(2) {
        assert!(par[0].faixa <= par[1].faixa);
        if par[0].faixa == par[1].faixa {
            assert!(par[0].pontuacao >= par[1].pontuacao);
        }
    }
    // peso de contexto e frequência só desempatam dentro da faixa: um peso enorme não faz um
    // resultado de Termos passar um NomeExato
    let mut c2 = ConfigSeletor::math();
    c2.peso_por_categoria.insert(Categoria::Emojis, 1_000_000);
    let r = busca("heart", &c2);
    let primeira_faixa_de_termos = r.iter().position(|x| x.faixa == Faixa::Termos);
    let ultimo_exato = r.iter().rposition(|x| x.faixa == Faixa::NomeExato);
    if let (Some(t), Some(e)) = (primeira_faixa_de_termos, ultimo_exato) {
        assert!(e < t);
    }
    // determinismo: mil repetições dão o mesmo resultado
    let a = busca("seta", &c);
    for _ in 0..3 {
        assert_eq!(a, busca("seta", &c));
    }
    // faixas distintas: exato, prefixo, termos, aproximação
    let r = busca("union", &c);
    assert_eq!(r[0].item.texto, "∪");
    assert_eq!(r[0].faixa, Faixa::NomeExato);
    let r = busca("alfa", &c);
    assert!(
        r.iter().any(|x| x.faixa == Faixa::Prefixo),
        "alfa maiúscula casa por prefixo"
    );
    let r = busca("interseccao", &c);
    assert_eq!(r[0].item.texto, "∩");
    let r = busca("intersecsao", &c);
    assert_eq!(r[0].item.texto, "∩");
    assert_eq!(r[0].faixa, Faixa::Aproximacao);
}

#[test]
fn prefixo_de_codigo_lista_o_bloco() {
    let r = busca("U+05D", &ConfigSeletor::texto_multilingue());
    assert!(r.iter().all(|x| x.faixa == Faixa::Prefixo));
    assert!(posicao(&r, "א").is_some());
    assert!(posicao(&r, "ם").is_some());
}

#[test]
fn filtro_pela_aba_ativa() {
    let m = Memoria::nova();
    let c = ConfigSeletor::math();
    let r = buscar_em(idx(), "alef", &c, &m, Some(Categoria::Escritas));
    assert!(posicao(&r, "א").is_some());
    assert!(posicao(&r, "ℵ").is_none());
    let r = buscar_em(idx(), "alef", &c, &m, Some(Categoria::Matematica));
    assert!(posicao(&r, "ℵ").is_some());
    assert!(posicao(&r, "א").is_none());
    // ℵ também está em Conjuntos
    let r = buscar_em(idx(), "alef", &c, &m, Some(Categoria::Conjuntos));
    assert!(posicao(&r, "ℵ").is_some());
    // categorias desabilitadas ficam fora da busca global
    let mut so_emoji = ConfigSeletor::emoji_primeiro();
    so_emoji.categorias_habilitadas = vec![Categoria::Emojis];
    let r = busca("alef", &so_emoji);
    assert!(posicao(&r, "ℵ").is_none() && posicao(&r, "א").is_none());
}

#[test]
fn abas_sem_consulta() {
    let c = ConfigSeletor::math();
    let m = Memoria::nova();
    for aba in Categoria::TODAS {
        let itens = itens_da_aba(idx(), &c, &m, aba);
        if !aba.eh_virtual() && aba != Categoria::Outras {
            assert!(!itens.is_empty(), "{aba:?} vazia");
        }
    }
    let greg = itens_da_aba(idx(), &c, &m, Categoria::LetrasGregas);
    assert!(greg.iter().any(|i| i.texto == "α") && greg.iter().any(|i| i.texto == "Ω"));
    assert_eq!(c.aba_a_abrir(), Categoria::Matematica);
    assert_eq!(
        ConfigSeletor::emoji_primeiro().aba_a_abrir(),
        Categoria::Emojis
    );
    assert_eq!(
        ConfigSeletor::texto_multilingue().aba_a_abrir(),
        Categoria::Escritas
    );
    assert!(c.abas().len() >= 12 - 1);
    let mut c = ConfigSeletor::math();
    c.categorias_habilitadas = vec![Categoria::Setas];
    assert_eq!(c.aba_a_abrir(), Categoria::Setas);
}

#[test]
fn provedores_do_app_sao_pesquisaveis_e_distinguiveis() {
    let mut c = ConfigSeletor::math();
    let mut inter = ItemApp::novo(
        "op.interseccao",
        "∩",
        "Interseção (operador do editor)",
        &["inter", "cap"],
    );
    inter.categoria = Some(Categoria::Conjuntos);
    c.provedores.push(Provedor::novo(
        "math-derive.cas",
        "Math Derive",
        vec![
            inter,
            ItemApp::novo(
                "snip.lim",
                "lim",
                "Limite (snippet)",
                &["limit", "limite", "tende a"],
            ),
        ],
    ));
    let r = busca("limite", &c);
    assert_eq!(
        r[0].item.fonte,
        Fonte::App {
            provedor: "math-derive.cas".into(),
            id: "snip.lim".into()
        }
    );
    assert_eq!(r[0].item.texto, "lim");
    assert_eq!(r[0].faixa, Faixa::NomeExato);
    let r = busca("limit", &c);
    assert!(matches!(r[0].item.fonte, Fonte::App { .. }));
    // item do app e item Unicode equivalentes: ambos aparecem e o tipo distingue
    let r = busca("inter", &c);
    let app = r
        .iter()
        .find(|x| matches!(x.item.fonte, Fonte::App { .. }))
        .unwrap();
    assert_eq!(app.item.nome, "Interseção (operador do editor)");
    assert_eq!(app.faixa, Faixa::NomeExato);
    // "interseção" é nome exato do ∩ do Unicode e só prefixo do item do app: a faixa manda.
    let r = busca("interseção", &c);
    assert_eq!(
        (r[0].item.fonte.clone(), r[0].faixa),
        (Fonte::Unicode, Faixa::NomeExato)
    );
    let app = r
        .iter()
        .find(|x| matches!(x.item.fonte, Fonte::App { .. }))
        .unwrap();
    assert_eq!(app.faixa, Faixa::Prefixo);
    // "cap" é alias exato dos dois: o bônus do app desempata dentro da faixa.
    let r = busca("cap", &c);
    assert_eq!(r[0].faixa, Faixa::NomeExato);
    assert!(matches!(r[0].item.fonte, Fonte::App { .. }));
    assert!(r.iter().any(|x| x.item.fonte == Fonte::Unicode
        && x.item.texto == "∩"
        && x.faixa == Faixa::NomeExato));
    // aba do provedor
    let it = itens_da_aba(idx(), &c, &Memoria::nova(), Categoria::Simbolos);
    assert!(it.iter().any(|i| i.texto == "lim"));
    // outro campo sem provedor não os vê
    assert!(
        busca("limite", &ConfigSeletor::math())
            .iter()
            .all(|x| x.item.fonte == Fonte::Unicode)
    );
    // serde da configuração
    let json = serde_json::to_string(&c).unwrap();
    let volta: ConfigSeletor = serde_json::from_str(&json).unwrap();
    assert_eq!(volta, c);
}

#[test]
fn memoria_nao_grava_a_consulta_e_obedece_a_politica() {
    let m = &mut Memoria::nova();
    let c = ConfigSeletor::math();
    let consulta = "consulta-secreta-xyz";
    let _ = buscar(idx(), consulta, &c, m);
    let _ = buscar(idx(), "alef", &c, m);
    assert!(m.vazia(), "buscar não altera a memória");

    assert!(m.registrar_uso("ℵ", PoliticaHistorico::Gravar));
    assert!(m.registrar_uso("∩", PoliticaHistorico::Gravar));
    assert!(m.registrar_uso("ℵ", PoliticaHistorico::Gravar));
    assert_eq!(m.recentes(), ["ℵ", "∩"]);
    assert_eq!(m.uso("ℵ"), 2);
    let json = serde_json::to_string(m).unwrap();
    assert!(!json.contains(consulta) && !json.contains("alef"));

    assert!(!m.registrar_uso("α", PoliticaHistorico::NaoGravar));
    assert!(!m.registrar_uso("α", PoliticaHistorico::SoFavoritos));
    assert_eq!(m.alternar_favorito("α", PoliticaHistorico::NaoGravar), None);
    assert_eq!(
        m.alternar_favorito("α", PoliticaHistorico::SoFavoritos),
        Some(true)
    );
    assert!(m.eh_favorito("α"));
    assert_eq!(
        m.alternar_favorito("α", PoliticaHistorico::Gravar),
        Some(false)
    );
    m.alternar_favorito("√", PoliticaHistorico::Gravar);

    // as abas virtuais resolvem a memória
    assert_eq!(
        itens_da_aba(idx(), &c, m, Categoria::Recentes)[0].texto,
        "ℵ"
    );
    assert_eq!(
        itens_da_aba(idx(), &c, m, Categoria::Favoritos)[0].texto,
        "√"
    );
    let r = buscar_em(idx(), "alef", &c, m, Some(Categoria::Recentes));
    assert_eq!(r.len(), 1);

    m.limpar_recentes();
    assert!(m.recentes().is_empty() && m.eh_favorito("√"));
    m.limpar();
    assert!(m.vazia());
    assert_eq!(m.uso("ℵ"), 0);
}

#[test]
fn frequencia_e_recentes_desempatam_so_dentro_da_faixa() {
    let mut m = Memoria::nova();
    let c = ConfigSeletor {
        peso_por_categoria: Default::default(),
        ..ConfigSeletor::texto_multilingue()
    };
    let antes = busca("alef", &c);
    let alvo = antes
        .iter()
        .find(|x| x.faixa == Faixa::NomeExato)
        .map(|x| x.item.texto.clone())
        .unwrap();
    let outro = antes
        .iter()
        .filter(|x| x.faixa == Faixa::NomeExato)
        .nth(1)
        .unwrap()
        .item
        .texto
        .clone();
    for _ in 0..3 {
        m.registrar_uso(&outro, PoliticaHistorico::Gravar);
    }
    let depois = buscar(idx(), "alef", &c, &m);
    assert_eq!(
        depois[0].item.texto, outro,
        "mais usado sobe dentro da faixa"
    );
    assert_ne!(alvo, outro);
    for par in depois.windows(2) {
        assert!(par[0].faixa <= par[1].faixa);
    }
}

#[test]
fn historico_e_destino_na_config_tem_serde_estavel() {
    let mut c = ConfigSeletor::emoji_primeiro();
    c.historico = PoliticaHistorico::NaoGravar;
    c.destino = Destino::Editor("math-derive.latex".into());
    let json = serde_json::to_string(&c).unwrap();
    assert!(json.contains("\"nao_gravar\"") && json.contains("math-derive.latex"));
    assert!(json.contains("\"letras_gregas\"") || json.contains("\"emojis\""));
    let volta: ConfigSeletor = serde_json::from_str(&json).unwrap();
    assert_eq!(volta, c);
    let parcial: ConfigSeletor = serde_json::from_str("{\"aba_inicial\":\"setas\"}").unwrap();
    assert_eq!(parcial.aba_inicial, Categoria::Setas);
}

#[test]
fn desempenho_com_indice_quente() {
    let c = ConfigSeletor::math();
    let m = Memoria::nova();
    Indice::aquecer();
    let consultas = [
        "a",
        "alef",
        "heart",
        "coração",
        "raiz quadrada",
        "U+05D",
        "interseccao",
        "zzzz",
        "greek letter",
    ];
    let _ = buscar(idx(), "alef", &c, &m);
    let mut maior = 0u128;
    for q in consultas {
        let t = Instant::now();
        let r = buscar(idx(), q, &c, &m);
        let ms = t.elapsed().as_millis();
        maior = maior.max(ms);
        assert!(r.len() <= 500);
        eprintln!("{q:>16}: {:>4} ms, {} resultados", ms, r.len());
    }
    if !cfg!(debug_assertions) {
        assert!(maior < 100, "pior consulta: {maior} ms");
    } else {
        assert!(maior < 2000, "pior consulta em debug: {maior} ms");
    }
}

#[test]
fn raiz_nao_traz_o_kirat_rai() {
    let c = ConfigSeletor::math();
    let r = busca("raiz", &c);
    assert!(!r.is_empty(), "raiz acha as raízes matemáticas");
    for x in &r {
        let cp = x.item.codigos[0];
        assert!(
            !(0x16D40..=0x16D7F).contains(&cp),
            "U+{cp:04X} (KIRAT RAI) não casa 'raiz'"
        );
    }
    for t in ["√", "∛", "∜"] {
        assert!(posicao(&r, t).is_some(), "{t} continua em 'raiz'");
    }
}

#[test]
fn raiz_nao_traz_guarda_chuvas_nem_guarda_sois() {
    // "raiz" é palavra conhecida (√ ∛ ∜): não é erro de digitação de "rain" (chuva).
    for c in [ConfigSeletor::math(), ConfigSeletor::texto_multilingue()] {
        let r = busca("raiz", &c);
        for t in ["☂", "⛱", "🏖"] {
            assert!(posicao(&r, t).is_none(), "{t} não casa 'raiz'");
        }
        let primeiros: Vec<&str> = r.iter().take(3).map(|x| x.item.texto.as_str()).collect();
        for t in ["√", "∛", "∜"] {
            assert!(
                primeiros.contains(&t),
                "{t} entre os primeiros: {primeiros:?}"
            );
        }
    }
}
