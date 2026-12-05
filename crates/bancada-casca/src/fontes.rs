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
#[cfg(feature = "fontes-embutidas")]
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

/// Fontes de reserva de símbolos e emojis (Noto, monocromáticas, subset sem o que o egui já
/// cobre; ver `assets/fontes/LEIAME.md`): `(nome, bytes)`, na ordem em que entram como últimas
/// reservas das famílias proporcional e monoespaçada. Vazio sem a feature `fontes-de-simbolos`.
#[cfg(feature = "fontes-de-simbolos")]
pub fn fontes_de_reserva() -> [(&'static str, &'static [u8]); 4] {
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
/// voltar às fontes do app. Idempotente.
pub fn definicoes_sem_familia(mut base: egui::FontDefinitions) -> egui::FontDefinitions {
    base.font_data.retain(|k, _| !k.starts_with(PREFIXO));
    for lista in base.families.values_mut() {
        lista.retain(|k| !k.starts_with(PREFIXO));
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

/// Sem a feature `fontes-embutidas`: devolve `base` intacta.
#[cfg(not(feature = "fontes-embutidas"))]
pub fn definicoes_com_familia(
    _familia: &str,
    base: egui::FontDefinitions,
) -> egui::FontDefinitions {
    base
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
