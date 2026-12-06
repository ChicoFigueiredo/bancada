//! Família de ícones plugável. O app registra a fonte (opcional) e o mapa nome → glifo; a
//! casca desenha os ícones por nome. O SBF usa Material Symbols Rounded, o Chess usa Phosphor;
//! a casca não embute nenhuma das duas. Sem glifo para um nome, o botão mostra só o rótulo.
//!
//! A casca também traz o catálogo de ícones do Design System (163 desenhos em grade 24×24, só
//! traço em `currentColor`; quatro fontes, uma por traço, geradas por `scripts/gerar-icones.py`
//! com os mesmos códigos), em [`FamiliaDeIcones::base`]. [`instalar_traco`] troca o desenho.
//! Ele entra só como reserva ([`FamiliaDeIcones::com_base`]): o glifo do app vence quando o
//! nome existe nos dois. As duas fontes usam a área de uso privado (U+E000…), então os códigos
//! colidem; por isso cada glifo é desenhado na família de fonte dele (use
//! [`FamiliaDeIcones::glifo_e_familia`], não `get` + `familia`).

use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{FontData, FontFamily, FontId, RichText};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

/// Nome da família do egui onde a fonte de ícones do app é registrada.
pub const FAMILIA_ICONES: &str = "bancada-icones";

/// Nome da família do egui onde a fonte do conjunto-base da casca é registrada.
pub const FAMILIA_ICONES_BASE: &str = "bancada-icones-base";

static FONTE_R15: &[u8] = include_bytes!("../assets/icones/bancada-icones-r15.ttf");
static FONTE_R175: &[u8] = include_bytes!("../assets/icones/bancada-icones-r175.ttf");
static FONTE_Q15: &[u8] = include_bytes!("../assets/icones/bancada-icones-q15.ttf");
static FONTE_Q2: &[u8] = include_bytes!("../assets/icones/bancada-icones-q2.ttf");
const CATALOGO_JSON: &str = include_str!("../assets/icones/catalogo.json");
const MAPA_BASE: &str = include_str!("../assets/icones/mapa.txt");

/// O traço do Design System: espessura e pontas do desenho dos ícones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TracoDeIcone {
    /// 1,5 redondo (famílias bancada e estudio).
    #[default]
    Redondo15,
    /// 1,75 redondo (bruma).
    Redondo175,
    /// 1,5 square/miter (oficina).
    Reto15,
    /// 2 square/miter (alto-contraste).
    Reto2,
}

impl TracoDeIcone {
    /// O traço de uma família do Design System ("bruma", "oficina", "alto-contraste"; o resto
    /// usa o redondo 1,5).
    pub fn da_familia(familia: &str) -> Self {
        match familia {
            "bruma" => Self::Redondo175,
            "oficina" => Self::Reto15,
            "alto-contraste" => Self::Reto2,
            _ => Self::Redondo15,
        }
    }

    fn fonte(self) -> &'static [u8] {
        match self {
            Self::Redondo15 => FONTE_R15,
            Self::Redondo175 => FONTE_R175,
            Self::Reto15 => FONTE_Q15,
            Self::Reto2 => FONTE_Q2,
        }
    }
}

fn insercao_base(traco: TracoDeIcone) -> FontInsert {
    // Só na família própria: na proporcional ela colidiria com a fonte do app.
    FontInsert::new(
        FAMILIA_ICONES_BASE,
        FontData::from_static(traco.fonte()),
        vec![InsertFontFamily {
            family: FontFamily::Name(FAMILIA_ICONES_BASE.into()),
            priority: FontPriority::Highest,
        }],
    )
}

/// (Re)registra a fonte do traço sob a família `bancada-icones-base`: o desenho troca na hora,
/// o código do glifo é o mesmo. Chame de dentro de um quadro (`ui`/`update`); é barato repetir a
/// chamada a cada quadro (não faz nada se o traço já está instalado). Se a família ainda não
/// existe, instala-a com este traço.
pub fn instalar_traco(ctx: &egui::Context, traco: TracoDeIcone) {
    let alvo = traco.fonte();
    let defs = ctx.fonts(|f| f.definitions().clone());
    let familia = FontFamily::Name(FAMILIA_ICONES_BASE.into());
    match defs.font_data.get(FAMILIA_ICONES_BASE) {
        Some(d) if d.font.as_ptr() == alvo.as_ptr() && d.font.len() == alvo.len() => {}
        Some(_) => {
            let mut defs = defs;
            defs.font_data.insert(
                FAMILIA_ICONES_BASE.to_owned(),
                Arc::new(FontData::from_static(alvo)),
            );
            let lista = defs.families.entry(familia).or_default();
            if !lista.iter().any(|n| n == FAMILIA_ICONES_BASE) {
                lista.insert(0, FAMILIA_ICONES_BASE.to_owned());
            }
            ctx.set_fonts(defs);
        }
        None => ctx.add_font(insercao_base(traco)),
    }
}

/// Troca o traço dentro de `defs` (sem tocar o `Context`): para quem monta as definições de
/// fonte inteiras de uma vez, como a casca ao trocar de família. Sem a família base em `defs`,
/// devolve `defs` intacta.
pub fn definicoes_com_traco(
    mut defs: egui::FontDefinitions,
    traco: TracoDeIcone,
) -> egui::FontDefinitions {
    if defs.font_data.contains_key(FAMILIA_ICONES_BASE) {
        defs.font_data.insert(
            FAMILIA_ICONES_BASE.to_owned(),
            Arc::new(FontData::from_static(traco.fonte())),
        );
    }
    defs
}

/// O JSON do catálogo do Design System (ids, domínio, origem, variante, rtl, apelidos).
pub fn catalogo_json() -> &'static str {
    CATALOGO_JSON
}

/// Os ids dos desenhos do catálogo (sem apelidos), em ordem alfabética.
pub fn ids_do_catalogo() -> Vec<&'static str> {
    static IDS: OnceLock<Vec<&'static str>> = OnceLock::new();
    IDS.get_or_init(|| {
        let v: serde_json::Value = serde_json::from_str(CATALOGO_JSON).expect("catalogo.json");
        let mut ids: Vec<&'static str> = Vec::new();
        for ic in v["icones"].as_array().expect("icones") {
            let id = ic["id"].as_str().expect("id").to_owned();
            ids.push(Box::leak(id.into_boxed_str()));
        }
        ids.sort_unstable();
        ids
    })
    .clone()
}

/// Resolve um apelido para o id do desenho (um id com desenho próprio volta como veio, assim
/// como um nome desconhecido). A resolução usa os códigos do `mapa.txt`: apelidos e id
/// compartilham o mesmo glifo.
pub fn resolver_alias(nome: &str) -> &str {
    static ALVOS: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
    let alvos = ALVOS.get_or_init(|| {
        let mut por_codigo: HashMap<&str, Vec<&'static str>> = HashMap::new();
        for l in MAPA_BASE.lines() {
            if let Some((n, c)) = l.split_once('\t') {
                por_codigo.entry(c.trim()).or_default().push(n);
            }
        }
        let ids = ids_do_catalogo();
        let mut m = HashMap::new();
        for nomes in por_codigo.values() {
            if let Some(id) = nomes.iter().find(|n| ids.binary_search(n).is_ok()) {
                for n in nomes {
                    m.insert(*n, *id);
                }
            }
        }
        m
    });
    alvos.get(nome).copied().unwrap_or(nome)
}

/// nome → glifo do conjunto-base (lido do `mapa.txt` gerado junto com a fonte).
fn mapa_base() -> &'static HashMap<&'static str, String> {
    static MAPA: OnceLock<HashMap<&'static str, String>> = OnceLock::new();
    MAPA.get_or_init(|| {
        MAPA_BASE
            .lines()
            .filter_map(|l| {
                let (nome, cod) = l.split_once('\t')?;
                let c = char::from_u32(u32::from_str_radix(cod.trim(), 16).ok()?)?;
                Some((nome, c.to_string()))
            })
            .collect()
    })
}

/// Os nomes do conjunto-base, em ordem alfabética (para folhas de contato e testes).
pub fn nomes_base() -> Vec<&'static str> {
    let mut v: Vec<&'static str> = mapa_base().keys().copied().collect();
    v.sort_unstable();
    v
}

/// A família de ícones de um app.
#[derive(Clone, Default)]
pub struct FamiliaDeIcones {
    /// Bytes da fonte (TTF/OTF). `None` = os glifos vêm das fontes padrão do egui.
    pub fonte: Option<Arc<Vec<u8>>>,
    glifos: HashMap<String, String>,
    /// Acrescenta o conjunto-base da casca como reserva (o glifo do app vence).
    base: bool,
}

impl std::fmt::Debug for FamiliaDeIcones {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FamiliaDeIcones")
            .field("com_fonte", &self.fonte.is_some())
            .field("glifos", &self.glifos.len())
            .field("base", &self.base)
            .finish()
    }
}

impl FamiliaDeIcones {
    /// Família sem fonte própria: os glifos precisam existir nas fontes padrão do egui.
    pub fn sem_fonte() -> Self {
        Self::default()
    }

    /// Família com a fonte do app (por exemplo `MaterialSymbolsRounded.ttf`).
    pub fn com_fonte(bytes: Vec<u8>) -> Self {
        Self {
            fonte: Some(Arc::new(bytes)),
            glifos: HashMap::new(),
            base: false,
        }
    }

    /// Só o conjunto-base da casca (sem fonte do app).
    pub fn base() -> Self {
        Self {
            base: true,
            ..Self::default()
        }
    }

    /// Acrescenta o conjunto-base embaixo desta família: o glifo do app vence quando o nome
    /// existe nos dois; o que o app não tem cai no conjunto-base.
    pub fn com_base(mut self) -> Self {
        self.base = true;
        self
    }

    /// O conjunto-base está ligado?
    pub fn tem_base(&self) -> bool {
        self.base
    }

    /// Registra um glifo: `"delete"` → `"\u{e872}"`.
    pub fn glifo(mut self, nome: impl Into<String>, glifo: impl Into<String>) -> Self {
        self.glifos.insert(nome.into(), glifo.into());
        self
    }

    /// Registra vários de uma vez.
    pub fn glifos<'a>(mut self, pares: impl IntoIterator<Item = (&'a str, &'a str)>) -> Self {
        for (nome, glifo) in pares {
            self.glifos.insert(nome.to_owned(), glifo.to_owned());
        }
        self
    }

    /// O glifo do **app** para o nome (não olha o conjunto-base: os códigos das duas fontes
    /// colidem, então o glifo só serve junto com a família certa; veja [`Self::glifo_e_familia`]).
    pub fn get(&self, nome: &str) -> Option<&str> {
        if nome.is_empty() {
            return None;
        }
        self.glifos.get(nome).map(String::as_str)
    }

    /// O glifo e a família de fonte em que ele deve ser desenhado: o do app primeiro, senão o do
    /// conjunto-base (se ligado). `None` = sem ícone para o nome.
    pub fn glifo_e_familia(&self, nome: &str) -> Option<(&str, FontFamily)> {
        if nome.is_empty() {
            return None;
        }
        if let Some(g) = self.glifos.get(nome) {
            return Some((g.as_str(), self.familia()));
        }
        if self.base {
            return mapa_base()
                .get(nome)
                .map(|g| (g.as_str(), FontFamily::Name(FAMILIA_ICONES_BASE.into())));
        }
        None
    }

    /// A família do egui a usar para desenhar os glifos **do app**.
    pub fn familia(&self) -> FontFamily {
        if self.fonte.is_some() {
            FontFamily::Name(FAMILIA_ICONES.into())
        } else {
            FontFamily::Proportional
        }
    }

    /// O ícone pronto para um `Label`/`Button`, no tamanho dado; `None` se não há glifo.
    pub fn texto(&self, nome: &str, tamanho: f32) -> Option<RichText> {
        self.glifo_e_familia(nome)
            .map(|(g, f)| RichText::new(g).font(FontId::new(tamanho, f)))
    }

    /// A família já está instalada no `Context`? (`add_font` só vale a partir da passada
    /// seguinte; desenhar com uma família nomeada que ainda não existe faz o egui entrar em
    /// pânico.) Sem fonte própria, sempre pronta.
    pub fn pronta(&self, ctx: &egui::Context) -> bool {
        let existe = |nome: &str| {
            ctx.fonts(|f| {
                f.definitions()
                    .families
                    .contains_key(&FontFamily::Name(nome.into()))
            })
        };
        (self.fonte.is_none() || existe(FAMILIA_ICONES))
            && (!self.base || existe(FAMILIA_ICONES_BASE))
    }

    /// Todas as fontes a instalar: a do app (se houver) e a do conjunto-base (se ligado).
    pub fn insercoes(&self) -> Vec<FontInsert> {
        let mut v: Vec<FontInsert> = self.insercao().into_iter().collect();
        if self.base {
            v.push(insercao_base(TracoDeIcone::default()));
        }
        v
    }

    /// A fonte **do app** pronta para `egui::Context::add_font`: família própria e reserva (no fim) da
    /// proporcional, para um glifo no meio de um texto também aparecer. `add_font` soma às
    /// fontes que já existem, então não apaga as do app.
    pub fn insercao(&self) -> Option<FontInsert> {
        let bytes = self.fonte.as_ref()?;
        Some(FontInsert::new(
            FAMILIA_ICONES,
            FontData::from_owned(bytes.as_ref().clone()),
            vec![
                InsertFontFamily {
                    family: FontFamily::Name(FAMILIA_ICONES.into()),
                    priority: FontPriority::Highest,
                },
                InsertFontFamily {
                    family: FontFamily::Proportional,
                    priority: FontPriority::Lowest,
                },
            ],
        ))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn mapa_nome_glifo_e_familia() {
        let f = FamiliaDeIcones::sem_fonte().glifo("voltar", "⏴");
        assert_eq!(f.get("voltar"), Some("⏴"));
        assert_eq!(f.get("nada"), None);
        assert_eq!(f.get(""), None);
        assert_eq!(f.familia(), FontFamily::Proportional);
        assert!(f.insercao().is_none(), "sem fonte, nada a instalar");
        let com = FamiliaDeIcones::com_fonte(vec![0, 1, 2]);
        assert_eq!(com.familia(), FontFamily::Name(FAMILIA_ICONES.into()));
        assert_eq!(com.insercao().map(|i| i.families.len()), Some(2));
    }

    #[test]
    fn base_e_reserva_e_o_app_vence() {
        let base = FamiliaDeIcones::base();
        let (g, f) = base.glifo_e_familia("salvar").expect("salvar está na base");
        assert_eq!(f, FontFamily::Name(FAMILIA_ICONES_BASE.into()));
        assert_eq!(g.chars().count(), 1);
        assert!(base.glifo_e_familia("").is_none());
        assert!(base.glifo_e_familia("inexistente").is_none());
        assert_eq!(base.get("salvar"), None, "get só olha o app");
        assert_eq!(base.insercoes().len(), 1);

        let app = FamiliaDeIcones::com_fonte(vec![1, 2, 3])
            .glifo("salvar", "\u{e123}")
            .com_base();
        let (g, f) = app.glifo_e_familia("salvar").unwrap();
        assert_eq!(
            (g, f),
            ("\u{e123}", FontFamily::Name(FAMILIA_ICONES.into()))
        );
        let (_, f) = app.glifo_e_familia("abrir").unwrap();
        assert_eq!(f, FontFamily::Name(FAMILIA_ICONES_BASE.into()));
        assert_eq!(app.insercoes().len(), 2);
        assert!(
            FamiliaDeIcones::sem_fonte()
                .glifo_e_familia("abrir")
                .is_none()
        );
    }

    #[test]
    fn mapa_do_conjunto_base_e_consistente() {
        let nomes = nomes_base();
        assert!(nomes.len() >= 170, "só {} nomes", nomes.len());
        for n in &nomes {
            assert!(
                n.chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
                "nome fora do padrão: {n}"
            );
        }
        for obrigatorio in [
            "atualizar",
            "novo",
            "abrir",
            "salvar",
            "excluir",
            "fechar",
            "ia",
        ] {
            assert!(nomes.contains(&obrigatorio), "falta {obrigatorio}");
        }
    }
}
