//! Fontes tipográficas embutidas (SIL OFL 1.1, ver `assets/fontes/LEIAME.md`).
//!
//! Com a feature `fontes-embutidas`, cada família do Design System tem uma fonte regular e uma
//! forte; [`definicoes_com_familia`] as instala na frente das fontes já presentes em `base`.

/// Família egui (`FontFamily::Name`) para títulos e rótulos fortes.
pub const FAMILIA_FORTE: &str = "bancada-forte";

/// Prefixo das chaves de `FontData` gerenciadas por este módulo (também sem a feature
/// `fontes-embutidas`: [`definicoes_sem_familia`] limpa o que outra build tenha instalado).
const PREFIXO: &str = "bancada-ui-";

/// Prefixo das fontes de reserva de símbolos (também `bancada-ui-*`, então saem junto com a
/// família): ficam no fim da proporcional, da monoespaçada e da forte.
const PREFIXO_RESERVA: &str = "bancada-ui-reserva-";

/// Fonte padrão do egui usada como última reserva de símbolos na família proporcional.
#[cfg(feature = "fontes-embutidas")]
const RESERVA_DE_SIMBOLOS: &str = "Hack";

/// Bytes `(regular, forte)` da família do Design System (`bancada`, `bruma`, `oficina`,
/// `estudio`, `alto-contraste`). `None` para id desconhecido ou sem a feature.
#[cfg(feature = "fontes-embutidas")]
pub fn bytes_da_familia(familia: &str) -> Option<(&'static [u8], &'static [u8])> {
    macro_rules! par {
        ($d:literal) => {
            (
                include_bytes!(concat!("../assets/fontes/", $d, "/regular.ttf")).as_slice(),
                include_bytes!(concat!("../assets/fontes/", $d, "/forte.ttf")).as_slice(),
            )
        };
    }
    match familia {
        "bancada" => Some(par!("bancada")),
        "bruma" => Some(par!("bruma")),
        "oficina" => Some(par!("oficina")),
        "estudio" => Some(par!("estudio")),
        "alto-contraste" => Some(par!("alto-contraste")),
        _ => None,
    }
}

/// Sem a feature `fontes-embutidas`: sempre `None`.
#[cfg(not(feature = "fontes-embutidas"))]
pub fn bytes_da_familia(_familia: &str) -> Option<(&'static [u8], &'static [u8])> {
    None
}

/// Fontes de reserva de símbolos e emojis (Noto, monocromáticas, a última, Noto Sans, só com o que as outras não têm; subset sem o que o egui já
/// cobre; ver `assets/fontes/LEIAME.md`): `(nome, bytes)`, na ordem em que entram como últimas
/// reservas das famílias proporcional e monoespaçada. Vazio sem a feature `fontes-de-simbolos`.
#[cfg(feature = "fontes-de-simbolos")]
pub fn fontes_de_reserva() -> [(&'static str, &'static [u8]); 5] {
    [
        (
            "emoji",
            include_bytes!("../assets/fontes/reserva/emoji.ttf").as_slice(),
        ),
        (
            "matematica",
            include_bytes!("../assets/fontes/reserva/matematica.ttf").as_slice(),
        ),
        (
            "simbolos",
            include_bytes!("../assets/fontes/reserva/simbolos.ttf").as_slice(),
        ),
        (
            "simbolos2",
            include_bytes!("../assets/fontes/reserva/simbolos2.ttf").as_slice(),
        ),
        (
            "noto-sans",
            include_bytes!("../assets/fontes/reserva/noto-sans.ttf").as_slice(),
        ),
    ]
}

/// Sem a feature `fontes-de-simbolos`: nenhuma fonte de reserva.
#[cfg(not(feature = "fontes-de-simbolos"))]
pub fn fontes_de_reserva() -> [(&'static str, &'static [u8]); 0] {
    []
}

/// Bytes da JetBrains Mono Regular (monoespaçada comum). Vazio sem a feature.
#[cfg(feature = "fontes-embutidas")]
pub fn bytes_mono() -> &'static [u8] {
    include_bytes!("../assets/fontes/mono/regular.ttf")
}

/// Sem a feature `fontes-embutidas`: fatia vazia.
#[cfg(not(feature = "fontes-embutidas"))]
pub fn bytes_mono() -> &'static [u8] {
    &[]
}

/// Instala a família em `base`: regular como primeira da `Proportional`, forte como primeira de
/// `Name(FAMILIA_FORTE)` e JetBrains Mono como primeira da `Monospace`. As demais fontes de
/// `base` (egui e do app) ficam depois, como fallback. Entradas `bancada-ui-*` anteriores são
/// substituídas, então a função é idempotente. Id desconhecido devolve `base` intacta.
#[cfg(feature = "fontes-embutidas")]
pub fn definicoes_com_familia(
    familia: &str,
    mut base: egui::FontDefinitions,
) -> egui::FontDefinitions {
    use egui::{FontData, FontFamily};
    use std::sync::Arc;

    let Some((regular, forte)) = bytes_da_familia(familia) else {
        return base;
    };
    let chave_regular = format!("{PREFIXO}{familia}-regular");
    let chave_forte = format!("{PREFIXO}{familia}-forte");
    let chave_mono = format!("{PREFIXO}mono");

    base.font_data.retain(|k, _| !k.starts_with(PREFIXO));
    base.font_data.insert(
        chave_regular.clone(),
        Arc::new(FontData::from_static(regular)),
    );
    base.font_data
        .insert(chave_forte.clone(), Arc::new(FontData::from_static(forte)));
    base.font_data.insert(
        chave_mono.clone(),
        Arc::new(FontData::from_static(bytes_mono())),
    );

    let mut instalar = |familia_egui: FontFamily, chave: String| {
        let lista = base.families.entry(familia_egui).or_default();
        lista.retain(|k| !k.starts_with(PREFIXO));
        lista.insert(0, chave);
    };
    instalar(FontFamily::Proportional, chave_regular);
    instalar(FontFamily::Monospace, chave_mono);

    // Última reserva da proporcional: a Hack do egui (hoje só na monoespaçada) cobre setas,
    // ● e ▲/▼ que nem as famílias nem Ubuntu/emoji têm; sem ela, o texto mostraria tofu.
    if base.font_data.contains_key(RESERVA_DE_SIMBOLOS) {
        let lista = base.families.entry(FontFamily::Proportional).or_default();
        if !lista.iter().any(|k| k == RESERVA_DE_SIMBOLOS) {
            lista.push(RESERVA_DE_SIMBOLOS.to_owned());
        }
    }

    // Reservas de símbolos e emojis (Noto): por último nas duas famílias, depois de Hack e das
    // fontes do app, então o texto latino e o que o egui já desenha não mudam.
    let reservas: Vec<String> = fontes_de_reserva()
        .into_iter()
        .map(|(nome, bytes)| {
            let chave = format!("{PREFIXO_RESERVA}{nome}");
            base.font_data
                .insert(chave.clone(), Arc::new(FontData::from_static(bytes)));
            chave
        })
        .collect();
    for familia_egui in [FontFamily::Proportional, FontFamily::Monospace] {
        base.families
            .entry(familia_egui)
            .or_default()
            .extend(reservas.iter().cloned());
    }

    // A forte usa o mesmo fallback da proporcional (sem as chaves "bancada-ui-", menos as de
    // reserva).
    let fallback: Vec<String> = base
        .families
        .get(&FontFamily::Proportional)
        .map(|l| {
            l.iter()
                .filter(|k| !k.starts_with(PREFIXO) || k.starts_with(PREFIXO_RESERVA))
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let mut lista_forte = vec![chave_forte];
    lista_forte.extend(fallback);
    base.families
        .insert(FontFamily::Name(FAMILIA_FORTE.into()), lista_forte);
    base
}

/// Tira de `base` as fontes do Design System (`bancada-ui-*`), para um tema de compatibilidade
/// voltar às fontes do app. As reservas de símbolos e emojis (`fontes-de-simbolos`) continuam, no
/// fim da proporcional e da monoespaçada, para o seletor de símbolos não perder cobertura.
/// Idempotente.
pub fn definicoes_sem_familia(mut base: egui::FontDefinitions) -> egui::FontDefinitions {
    let eh_do_ds = |k: &String| k.starts_with(PREFIXO) && !k.starts_with(PREFIXO_RESERVA);
    base.font_data.retain(|k, _| !eh_do_ds(k));
    for lista in base.families.values_mut() {
        lista.retain(|k| !k.starts_with(PREFIXO));
    }
    let reservas: Vec<String> = fontes_de_reserva()
        .into_iter()
        .map(|(nome, bytes)| {
            let chave = format!("{PREFIXO_RESERVA}{nome}");
            base.font_data
                .entry(chave.clone())
                .or_insert_with(|| std::sync::Arc::new(egui::FontData::from_static(bytes)));
            chave
        })
        .collect();
    for familia_egui in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
        base.families
            .entry(familia_egui)
            .or_default()
            .extend(reservas.iter().cloned());
    }
    // A família forte continua existindo (quem a usa não pode entrar em pânico): cai na
    // proporcional do app.
    let proporcional = base
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    base.families
        .insert(egui::FontFamily::Name(FAMILIA_FORTE.into()), proporcional);
    base
}

// ---------------------------------------------------------------------------------------------
// Cobertura de glifos
// ---------------------------------------------------------------------------------------------

/// Que caracteres cada família de fontes do `Context` desenha, lido das tabelas `cmap` das fontes
/// instaladas (veja [`cobertura`]).
///
/// Existe porque `egui::Fonts::has_glyph` (0.36) responde `false` para todo caractere da fonte
/// que também tem o glifo de substituição `◻` (U+25FB): com as fontes padrão (e com as do Design
/// System, que não têm `◻`) essa fonte é a NotoEmoji, e quase nenhum emoji "teria glifo".
#[derive(Debug, Default)]
pub struct Cobertura {
    familias: std::collections::BTreeMap<egui::FontFamily, Vec<std::sync::Arc<CmapDaFonte>>>,
}

#[derive(Debug, Default)]
struct CmapDaFonte {
    codigos: std::collections::HashSet<u32>,
}

impl CmapDaFonte {
    fn de(dados: &egui::FontData) -> Self {
        use skrifa::MetadataProvider;
        let Ok(fonte) = skrifa::FontRef::from_index(dados.font.as_ref(), dados.index) else {
            return Self::default();
        };
        let codigos = fonte
            .charmap()
            .mappings()
            .filter(|(_, g)| *g != skrifa::GlyphId::NOTDEF)
            .map(|(c, _)| c)
            .collect();
        Self { codigos }
    }
}

impl Cobertura {
    /// Lê as tabelas das fontes de `defs` (cada `FontData` uma vez só).
    #[must_use]
    pub fn de_definicoes(defs: &egui::FontDefinitions) -> Self {
        use std::collections::BTreeMap;
        use std::sync::Arc;
        let mut lidas: BTreeMap<&str, Arc<CmapDaFonte>> = BTreeMap::new();
        let mut familias = BTreeMap::new();
        for (familia, nomes) in &defs.families {
            let fontes = nomes
                .iter()
                .filter_map(|n| {
                    let dados = defs.font_data.get(n)?;
                    Some(
                        lidas
                            .entry(n.as_str())
                            .or_insert_with(|| Arc::new(CmapDaFonte::de(dados)))
                            .clone(),
                    )
                })
                .collect();
            familias.insert(familia.clone(), fontes);
        }
        Self { familias }
    }

    /// Se alguma fonte da `familia` tem glifo para `c`.
    #[must_use]
    pub fn desenha(&self, familia: &egui::FontFamily, c: char) -> bool {
        self.familias
            .get(familia)
            .is_some_and(|fs| fs.iter().any(|f| f.codigos.contains(&(c as u32))))
    }

    /// As famílias conhecidas, na ordem de `FontDefinitions::families`.
    pub fn familias(&self) -> impl Iterator<Item = &egui::FontFamily> {
        self.familias.keys()
    }
}

/// A [`Cobertura`] das fontes instaladas no `Context`, guardada nele e refeita quando as
/// definições de fontes mudam (troca de família do tema, `set_fonts` do app). Antes do primeiro
/// quadro o egui ainda não tem fontes: a cobertura sai vazia e não fica guardada.
#[must_use]
pub fn cobertura(ctx: &egui::Context) -> std::sync::Arc<Cobertura> {
    use std::hash::{Hash, Hasher};
    use std::sync::Arc;

    let id = egui::Id::new("bancada-fontes-cobertura");
    let guardada = ctx.data(|d| d.get_temp::<(u64, Arc<Cobertura>)>(id));
    let (chave, nova) = ctx.fonts(|f| {
        let defs = f.definitions();
        let mut h = std::collections::hash_map::DefaultHasher::new();
        for (familia, nomes) in &defs.families {
            familia.hash(&mut h);
            nomes.hash(&mut h);
        }
        for (nome, dados) in &defs.font_data {
            nome.hash(&mut h);
            dados.font.len().hash(&mut h);
            (dados.font.as_ptr() as usize).hash(&mut h);
            dados.index.hash(&mut h);
        }
        let chave = h.finish();
        let em_dia = guardada.as_ref().is_some_and(|(k, _)| *k == chave);
        let nova = (!em_dia && !defs.families.is_empty())
            .then(|| Arc::new(Cobertura::de_definicoes(defs)));
        (chave, nova)
    });
    match (nova, guardada) {
        (Some(c), _) => {
            ctx.data_mut(|d| d.insert_temp(id, (chave, c.clone())));
            c
        }
        (None, Some((k, c))) if k == chave => c,
        _ => Arc::new(Cobertura::default()),
    }
}

/// Sem a feature `fontes-embutidas`: devolve `base` intacta.
#[cfg(not(feature = "fontes-embutidas"))]
pub fn definicoes_com_familia(
    _familia: &str,
    base: egui::FontDefinitions,
) -> egui::FontDefinitions {
    base
}

#[cfg(test)]
mod testes_cobertura {
    use super::*;

    #[test]
    fn cobertura_ve_o_que_a_fonte_do_glifo_de_substituicao_desenha() {
        let ctx = egui::Context::default();
        let mut saida = ctx.run_ui(egui::RawInput::default(), |_| {});
        saida.textures_delta.clear();
        let p = egui::FontFamily::Proportional;
        // A NotoEmoji do egui tem o ◻ e o 😀: `has_glyph` erra, a cobertura não.
        let has = ctx.fonts_mut(|f| f.has_glyph(&egui::FontId::new(14.0, p.clone()), '😀'));
        let cob = cobertura(&ctx);
        assert!(!has, "o egui corrigiu has_glyph? então dá para simplificar");
        assert!(cob.desenha(&p, '😀'));
        assert!(cob.desenha(&p, 'a'));
        assert!(!cob.desenha(&p, '\u{0606}'));
        // Guardada no Context e refeita quando as fontes mudam.
        assert!(std::sync::Arc::ptr_eq(&cob, &cobertura(&ctx)));
        let mut defs = egui::FontDefinitions::default();
        defs.families
            .get_mut(&p)
            .unwrap_or_else(|| unreachable!())
            .retain(|k| k == "Ubuntu-Light");
        ctx.set_fonts(defs);
        let mut saida = ctx.run_ui(egui::RawInput::default(), |_| {});
        saida.textures_delta.clear();
        let outra = cobertura(&ctx);
        assert!(!outra.desenha(&p, '😀'));
        assert!(outra.desenha(&p, 'a'));
    }
}

#[cfg(all(test, feature = "fontes-embutidas"))]
#[allow(clippy::unwrap_used)]
mod testes {
    use super::*;
    use egui::{FontData, FontDefinitions, FontFamily};
    use std::sync::Arc;

    const IDS: [&str; 5] = ["bancada", "bruma", "oficina", "estudio", "alto-contraste"];

    fn base_com_app() -> FontDefinitions {
        let mut d = FontDefinitions::default();
        d.font_data.insert(
            "app-icones".into(),
            Arc::new(FontData::from_static(&[0, 1, 2])),
        );
        d.families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .push("app-icones".into());
        d
    }

    fn n_ui(d: &FontDefinitions, f: &FontFamily) -> usize {
        d.families[f]
            .iter()
            .filter(|k| k.starts_with("bancada-ui-") && !k.starts_with("bancada-ui-reserva-"))
            .count()
    }

    #[test]
    fn cinco_familias_tem_bytes() {
        for id in IDS {
            let (r, f) = bytes_da_familia(id).unwrap_or_else(|| panic!("sem bytes: {id}"));
            assert!(r.len() > 10_000 && f.len() > 10_000, "{id}");
            assert_eq!(&r[..4], &[0, 1, 0, 0], "{id}: regular não é TTF");
            assert_eq!(&f[..4], &[0, 1, 0, 0], "{id}: forte não é TTF");
        }
        assert!(bytes_da_familia("inexistente").is_none());
        assert!(bytes_mono().len() > 10_000);
    }

    #[test]
    fn idempotente_e_sem_acumular() {
        let mut d = base_com_app();
        for id in ["bancada", "estudio", "bruma", "bruma"] {
            d = definicoes_com_familia(id, d);
        }
        let forte = FontFamily::Name(FAMILIA_FORTE.into());
        assert_eq!(n_ui(&d, &FontFamily::Proportional), 1);
        assert_eq!(n_ui(&d, &FontFamily::Monospace), 1);
        assert_eq!(n_ui(&d, &forte), 1);
        assert_eq!(
            d.families[&FontFamily::Proportional][0],
            "bancada-ui-bruma-regular"
        );
        assert_eq!(d.families[&forte][0], "bancada-ui-bruma-forte");
        assert_eq!(d.families[&FontFamily::Monospace][0], "bancada-ui-mono");
        // 3 entradas bancada-ui-* (regular, forte, mono) mais as reservas, nada de famílias
        // anteriores.
        assert_eq!(
            d.font_data
                .keys()
                .filter(|k| k.starts_with("bancada-ui-"))
                .count(),
            3 + fontes_de_reserva().len()
        );
    }

    #[test]
    fn fontes_do_app_e_do_egui_permanecem() {
        let d = definicoes_com_familia("oficina", base_com_app());
        assert!(d.font_data.contains_key("app-icones"));
        assert!(d.font_data.contains_key("Ubuntu-Light"));
        let forte = FontFamily::Name(FAMILIA_FORTE.into());
        for f in [&FontFamily::Proportional, &forte] {
            assert!(d.families[f].contains(&"app-icones".to_string()));
            assert!(d.families[f].contains(&"Ubuntu-Light".to_string()));
        }
        assert!(d.families[&FontFamily::Monospace].contains(&"Hack".to_string()));
    }

    #[cfg(feature = "fontes-de-simbolos")]
    #[test]
    fn sem_familia_mantem_as_reservas_no_fim() {
        let defs = definicoes_sem_familia(definicoes_com_familia(
            "bancada",
            egui::FontDefinitions::default(),
        ));
        let n = fontes_de_reserva().len();
        for fam in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
            let lista = &defs.families[&fam];
            assert!(
                lista
                    .iter()
                    .all(|k| !k.starts_with(PREFIXO) || k.starts_with(PREFIXO_RESERVA))
            );
            let fim = &lista[lista.len() - n..];
            assert!(fim.iter().all(|k| k.starts_with(PREFIXO_RESERVA)));
            assert_eq!(
                lista
                    .iter()
                    .filter(|k| k.starts_with(PREFIXO_RESERVA))
                    .count(),
                n
            );
            for k in fim {
                assert!(defs.font_data.contains_key(k));
            }
        }
        // Idempotente.
        let de_novo = definicoes_sem_familia(defs.clone());
        assert_eq!(de_novo.families, defs.families);
    }

    #[test]
    fn reservas_ficam_no_fim_das_tres_familias() {
        let d = definicoes_com_familia("bruma", base_com_app());
        let forte = FontFamily::Name(FAMILIA_FORTE.into());
        for f in [&FontFamily::Proportional, &FontFamily::Monospace, &forte] {
            let lista = &d.families[f];
            let n = fontes_de_reserva().len();
            let fim = &lista[lista.len() - n..];
            assert!(
                fim.iter().all(|k| k.starts_with("bancada-ui-reserva-")),
                "{f:?}: {lista:?}"
            );
            assert_eq!(lista.iter().filter(|k| k.contains("reserva")).count(), n);
        }
        // A primeira da proporcional continua sendo a da família (texto latino intacto).
        assert_eq!(
            d.families[&FontFamily::Proportional][0],
            "bancada-ui-bruma-regular"
        );
        // Instalar de novo não duplica.
        let d2 = definicoes_com_familia("oficina", d);
        assert_eq!(
            d2.families[&FontFamily::Proportional]
                .iter()
                .filter(|k| k.contains("reserva"))
                .count(),
            fontes_de_reserva().len()
        );
    }

    #[test]
    fn familia_desconhecida_devolve_base() {
        let antes = base_com_app();
        let depois = definicoes_com_familia("nada", antes.clone());
        assert_eq!(antes.families, depois.families);
    }
}
