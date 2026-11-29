//! Família de ícones plugável. O app registra a fonte (opcional) e o mapa nome → glifo; a
//! casca desenha os ícones por nome. O SBF usa Material Symbols Rounded, o Chess usa Phosphor;
//! a casca não embute nenhuma das duas. Sem glifo para um nome, o botão mostra só o rótulo.
//!
//! A casca também traz um conjunto-base de ícones genéricos (traço de 1,5 em grade 24×24,
//! desenhos próprios; fonte gerada por `scripts/gerar-icones.py`), em [`FamiliaDeIcones::base`].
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

static FONTE_BASE: &[u8] = include_bytes!("../assets/icones/bancada-icones-base.ttf");
const MAPA_BASE: &str = include_str!("../assets/icones/mapa.txt");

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
            // Só na família própria: na proporcional ela colidiria com a fonte do app.
            v.push(FontInsert::new(
                FAMILIA_ICONES_BASE,
                FontData::from_static(FONTE_BASE),
                vec![InsertFontFamily {
                    family: FontFamily::Name(FAMILIA_ICONES_BASE.into()),
                    priority: FontPriority::Highest,
                }],
            ));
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

/// Texto com o ícone à frente: duas seções, cada uma na sua família (o ícone e o texto têm
/// métricas diferentes e, em famílias diferentes, não cabem num `RichText` só).
pub(crate) fn texto_com_icone(
    glifo: &str,
    familia: FontFamily,
    texto: &str,
    cor: egui::Color32,
    tamanho_icone: f32,
    tamanho_texto: f32,
) -> egui::text::LayoutJob {
    use egui::text::{LayoutJob, TextFormat};
    let mut job = LayoutJob::default();
    job.append(
        glifo,
        0.0,
        TextFormat::simple(FontId::new(tamanho_icone, familia), cor),
    );
    job.append(
        &format!("  {texto}"),
        0.0,
        TextFormat::simple(FontId::proportional(tamanho_texto), cor),
    );
    job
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
        assert!(nomes.len() >= 70, "só {} nomes", nomes.len());
        for n in &nomes {
            assert!(
                n.chars().all(|c| c.is_ascii_lowercase() || c == '-'),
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
