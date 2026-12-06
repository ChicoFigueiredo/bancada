//! A ponte entre o Design System (`bancada-design`) e o catálogo de Temas da casca.
//!
//! No Bancada 2.0 o catálogo nasce do Design System: as cinco famílias × dois esquemas viram dez
//! [`TemaResolvido`] com `ds = Some(..)`. Cada um carrega, no mesmo mapa de cores:
//!
//! - os nomes do Design System (`color-text-primary`, `button-primary-bg`…), que são o contrato
//!   novo;
//! - os nomes legados do `tokens.json` (`surface-0`, `ink`, `accent`…), derivados dos semânticos,
//!   para o código dos apps 1.x continuar compilando e pintando certo.
//!
//! Um app que ainda traz `tokens.json`/`temas.json` próprios (modo de compatibilidade) recebe os
//! dez temas do Design System **e** os dele; os tokens que só o app conhece (`hero-bg`, `gold`…)
//! são preenchidos nos temas do Design System com o valor do app na mesma base (clara/escura).

use super::tokens::{Base, CatalogoDeTemas, EstiloTexto, TemaResolvido, Tokens};
use bancada_design::{Catalogo, Esquema, Rgba, TemaDs};
use egui::Color32;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// Id do Tema padrão do Bancada 2.0.
pub const TEMA_PADRAO: &str = "bancada-claro";

/// `Rgba` do Design System (alfa reto) para o `Color32` do egui (pré-multiplicado).
pub fn cor_egui(c: Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

/// Os nomes legados (`tokens.json` 1.x) e o semântico do Design System de onde cada um sai.
/// Translúcidos são compostos sobre `color-surface-1` (o legado era opaco).
pub const LEGADO: &[(&str, &str)] = &[
    ("surface-0", "color-canvas"),
    ("surface-1", "color-surface-1"),
    ("surface-2", "color-surface-2"),
    ("surface-3", "color-control-hover"),
    ("surface-4", "color-control-pressed"),
    ("border", "color-border-visual"),
    ("border-strong", "color-border-functional"),
    ("ink", "color-text-primary"),
    ("ink-muted", "color-text-secondary"),
    ("ink-disabled", "color-text-disabled"),
    ("accent", "color-action-primary-bg"),
    ("accent-hover", "color-action-primary-bg-hover"),
    ("accent-pressed", "color-action-primary-bg-pressed"),
    ("on-accent", "color-action-primary-fg"),
    ("accent-subtle", "color-selection-active"),
    ("accent-border", "color-action-primary-bg"),
    ("accent-ink", "color-link"),
    ("focus-ring", "color-focus"),
    ("info", "color-info"),
    ("info-subtle", "color-info-subtle"),
    ("info-border", "color-info"),
    ("success", "color-success"),
    ("success-subtle", "color-success-subtle"),
    ("success-border", "color-success"),
    ("warning", "color-warning"),
    ("warning-subtle", "color-warning-subtle"),
    ("warning-border", "color-warning"),
    ("danger", "color-danger"),
    ("danger-subtle", "color-danger-subtle"),
    ("danger-border", "color-danger"),
    ("neutral", "color-neutral"),
    ("neutral-subtle", "color-neutral-subtle"),
    ("neutral-border", "color-neutral"),
    ("gold", "color-warning"),
    ("gold-subtle", "color-warning-subtle"),
    ("gold-ink", "color-warning"),
    ("scrim", "color-scrim"),
];

fn base_do_esquema(e: Esquema) -> Base {
    match e {
        Esquema::Claro => Base::Clara,
        Esquema::Escuro => Base::Escura,
    }
}

/// As cores de um [`TemaDs`] com os nomes do Design System e os legados.
pub fn cores_do_tema(t: &TemaDs) -> BTreeMap<String, Color32> {
    let mut cores = BTreeMap::new();
    for (n, c) in t
        .primitivos
        .iter()
        .chain(&t.semanticos)
        .chain(&t.componentes)
    {
        cores.insert(n.clone(), cor_egui(*c));
    }
    let fundo = t.exigir("color-surface-1");
    for (legado, semantico) in LEGADO {
        let c = t.exigir(semantico);
        let opaca = if c.a == 255 || *legado == "scrim" {
            c
        } else {
            c.sobre(fundo)
        };
        cores.insert((*legado).to_owned(), cor_egui(opaca));
    }
    cores
}

/// Um [`TemaResolvido`] a partir de um tema do Design System.
pub fn tema_resolvido(t: &TemaDs) -> TemaResolvido {
    TemaResolvido {
        id: t.id(),
        nome: format!("{} · {}", t.nome, nome_do_esquema(t.esquema)),
        base: base_do_esquema(t.esquema),
        familia: t.familia.clone(),
        cores: cores_do_tema(t),
        ds: Some(Arc::new(t.clone())),
    }
}

fn nome_do_esquema(e: Esquema) -> &'static str {
    match e {
        Esquema::Claro => "Claro",
        Esquema::Escuro => "Escuro",
    }
}

/// Medidas, tipografia e sombras do `Tokens` legado, tiradas da família padrão (o app que lê
/// `tokens()` direto continua achando `space-2`, `radius-m`, `body`…).
pub fn tokens_do_design_system(t: &TemaDs) -> Tokens {
    let m = &t.metricas;
    let mut medidas = HashMap::new();
    for (n, v) in [
        ("space-05", 2.0),
        ("space-1", 4.0),
        ("space-2", 8.0),
        ("space-3", 12.0),
        ("space-4", 16.0),
        ("space-6", 24.0),
        ("space-8", 32.0),
        ("radius-s", m.raios[0]),
        ("radius-m", m.raios[1]),
        ("radius-l", m.raios[2]),
        ("radius-xl", m.raios[3]),
        ("radius-pill", 999.0),
        ("control-h", m.controle),
        ("control-h-compact", m.controle_compacto),
        ("ribbon-tabs-h", m.controle),
        ("ribbon-classic-h", 96.0),
        ("ribbon-simple-h", m.toolbar),
        ("panel-header-h", m.controle),
        ("statusbar-h", 24.0),
        ("icon-s", 16.0),
        ("icon-l", 32.0),
    ] {
        medidas.insert(n.to_owned(), v);
    }
    let mut textos = HashMap::new();
    let e = |tamanho: f32, peso: u16| EstiloTexto {
        tamanho,
        altura_linha: (tamanho * m.linha / m.texto).round(),
        peso,
    };
    for (n, est) in [
        ("caption", e(m.auxiliar, 400)),
        ("ribbon-label", e(m.auxiliar, m.peso_rotulo)),
        ("body", e(m.texto, 400)),
        ("body-strong", e(m.texto, m.peso_rotulo)),
        ("body-large", e(m.subtitulo, 400)),
        ("subtitle", e(m.subtitulo, m.peso_titulo)),
        ("title", e(m.titulo, m.peso_titulo)),
        ("display", e(m.destaque, m.peso_titulo)),
        ("amount", e(m.texto, m.peso_rotulo)),
        ("amount-large", e(m.titulo, m.peso_titulo)),
        ("hero-number", e(m.destaque, m.peso_titulo)),
        ("log", e(m.auxiliar, 400)),
    ] {
        textos.insert(n.to_owned(), est);
    }
    let mut cores = BTreeMap::new();
    let catalogo = Catalogo::embutido();
    if let Some(inst) = catalogo
        .versao(&t.familia, 1)
        .or_else(|| catalogo.mais_recente(&t.familia))
    {
        let claras = cores_do_tema(&inst.claro);
        let escuras = cores_do_tema(&inst.escuro);
        for (n, c) in &claras {
            if let Some(esc) = escuras.get(n) {
                cores.insert(n.clone(), (*esc, *c));
            }
        }
    }
    let mut sombras = HashMap::new();
    for (n, (y, blur)) in [
        ("shadow-flyout", (4i8, 12u8)),
        ("shadow-floating", (8, 24)),
        ("shadow-dialog", (16, 40)),
    ] {
        let s = |a: u8| egui::Shadow {
            offset: [0, y],
            blur,
            spread: 0,
            color: Color32::from_black_alpha(a),
        };
        sombras.insert(n.to_owned(), (s(110), s(40)));
    }
    Tokens {
        cores,
        medidas,
        sombras,
        textos,
    }
}

impl CatalogoDeTemas {
    /// O catálogo do Bancada 2.0: as cinco famílias do Design System, claro e escuro, na versão
    /// principal mais recente de cada uma.
    pub fn design_system() -> Self {
        Self::do_catalogo(Catalogo::embutido())
    }

    /// Como [`CatalogoDeTemas::design_system`], a partir de um catálogo com temas instalados.
    pub fn do_catalogo(catalogo: &Catalogo) -> Self {
        let mut temas = Vec::new();
        for inst in catalogo.selecionaveis() {
            temas.push(tema_resolvido(&inst.claro));
            temas.push(tema_resolvido(&inst.escuro));
        }
        let padrao = catalogo
            .mais_recente(bancada_design::FAMILIA_PADRAO)
            .map(|i| &i.claro);
        let tokens = padrao.map(tokens_do_design_system).unwrap_or(Tokens {
            cores: BTreeMap::new(),
            medidas: HashMap::new(),
            sombras: HashMap::new(),
            textos: HashMap::new(),
        });
        Self {
            tokens,
            temas,
            descricoes: Vec::new(),
        }
    }

    /// Modo de compatibilidade: os temas do Design System primeiro, depois os do app
    /// (`tokens.json`/`temas.json` 1.x). Os tokens próprios do app (`hero-bg`…) entram nos
    /// temas do Design System com o valor do app na mesma base; os nomes legados já vêm do
    /// Design System. Os temas do app guardam seus ids; um id repetido fica com o do app.
    pub fn com_design_system(mut app: Self) -> Self {
        let ds = Self::design_system();
        let mut temas: Vec<TemaResolvido> = Vec::new();
        for mut t in ds.temas {
            if app.temas.iter().any(|a| a.id == t.id) {
                continue;
            }
            for n in app.tokens.nomes_de_cor() {
                if !t.cores.contains_key(n)
                    && let Some(c) = app.tokens.cor(n, t.base)
                {
                    t.cores.insert(n.to_owned(), c);
                }
            }
            temas.push(t);
        }
        temas.append(&mut app.temas);
        for (n, v) in ds.tokens.medidas {
            app.tokens.medidas.entry(n).or_insert(v);
        }
        for (n, v) in ds.tokens.textos {
            app.tokens.textos.entry(n).or_insert(v);
        }
        for (n, v) in ds.tokens.sombras {
            app.tokens.sombras.entry(n).or_insert(v);
        }
        app.temas = temas;
        app
    }

    /// Só os temas do Design System (sem os do app).
    pub fn temas_do_design_system(&self) -> impl Iterator<Item = &TemaResolvido> {
        self.temas.iter().filter(|t| t.ds.is_some())
    }

    /// O tema de `familia` no `esquema` pedido, se o catálogo tiver.
    pub fn tema_da_familia(&self, familia: &str, esquema: Esquema) -> Option<&TemaResolvido> {
        self.tema(&bancada_design::id_do_tema(familia, esquema))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn catalogo_tem_dez_temas_com_nomes_legados() {
        let cat = CatalogoDeTemas::design_system();
        assert_eq!(cat.temas().len(), 10);
        for t in cat.temas() {
            for (legado, _) in LEGADO {
                assert!(t.cor(legado).is_some(), "{} sem {legado}", t.id);
            }
            for n in super::super::TOKENS_OBRIGATORIOS {
                assert!(t.cor(n).is_some(), "{} sem {n}", t.id);
            }
            assert!(t.cor("button-primary-bg").is_some());
            assert!(t.ds.is_some());
        }
        assert!(cat.tema(TEMA_PADRAO).is_some());
    }

    #[test]
    fn compatibilidade_soma_temas_do_app() {
        let tokens = include_str!("../../dados-de-exemplo/tokens.json");
        let temas = include_str!("../../dados-de-exemplo/temas.json");
        let app = CatalogoDeTemas::ler(tokens, temas).unwrap();
        let n_app = app.temas().len();
        let cat = CatalogoDeTemas::com_design_system(app);
        assert_eq!(cat.temas().len(), n_app + 10);
        let ds = cat.tema(TEMA_PADRAO).unwrap();
        assert!(ds.cor("hero-bg").is_some(), "token do app herdado");
    }
}
