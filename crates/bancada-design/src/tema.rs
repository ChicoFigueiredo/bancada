//! Resolução dos três níveis de token (primitivo → semântico → componente) de uma família num
//! esquema. As regras de derivação são as mesmas de `tokens/semantico.css` e
//! `tokens/componentes.css` do Design System aprovado: o CSS exportado e o egui leem os mesmos
//! valores.

use crate::cor::Rgba;
use crate::fonte::{EstadosDoEsquema, FonteDesignSystem, FonteFamilia, PapeisBase};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

/// Claro ou escuro: variantes da mesma família.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Esquema {
    Claro,
    Escuro,
}

impl Esquema {
    pub const TODOS: [Esquema; 2] = [Esquema::Claro, Esquema::Escuro];

    pub fn id(self) -> &'static str {
        match self {
            Esquema::Claro => "claro",
            Esquema::Escuro => "escuro",
        }
    }

    pub fn do_id(id: &str) -> Option<Self> {
        match id {
            "claro" => Some(Esquema::Claro),
            "escuro" => Some(Esquema::Escuro),
            _ => None,
        }
    }
}

/// Nível de contraste prometido pela família.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Contraste {
    Aa,
    Aaa,
}

/// Terminação do traço dos ícones e das formas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Terminacao {
    Redonda,
    Reta,
}

/// Onde ficam os controles de janela na barra de título.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LadoDosControles {
    Inicio,
    Fim,
}

/// A direção de arte de uma família, independente do esquema (spec §4, ficha da família).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Metricas {
    pub fonte_ui: String,
    pub texto: f32,
    pub linha: f32,
    pub peso_rotulo: u16,
    pub peso_titulo: u16,
    pub auxiliar: f32,
    pub subtitulo: f32,
    pub titulo: f32,
    pub destaque: f32,
    pub controle: f32,
    pub controle_compacto: f32,
    pub controle_px: f32,
    pub controle_vao: f32,
    pub grupo_vao: f32,
    pub inset_conteudo: f32,
    pub barra_titulo: f32,
    pub toolbar: f32,
    /// Raios 1 a 4 (pequeno, médio, grande, extra).
    pub raios: [f32; 4],
    pub traco_icone: f32,
    pub terminacao: Terminacao,
    pub borda: f32,
    pub foco_largura: f32,
    pub foco_afastamento: f32,
    pub controles_janela: LadoDosControles,
    pub elevacao_cromo: bool,
    pub linhas: [f32; 3],
}

/// Uma família resolvida num esquema: todos os tokens com valor final.
#[derive(Debug, Clone, PartialEq)]
pub struct TemaDs {
    pub familia: String,
    pub nome: String,
    pub versao: String,
    pub esquema: Esquema,
    pub contraste: Contraste,
    pub metricas: Metricas,
    /// Papéis-base (nível primitivo), `canvas`, `surface`, `text`…
    pub primitivos: BTreeMap<String, Rgba>,
    /// Papéis semânticos (`color-surface-1`, `color-action-primary-bg`…).
    pub semanticos: BTreeMap<String, Rgba>,
    /// Tokens por componente (`button-primary-bg`, `table-row-selected`…). Cada um aponta para um
    /// semântico; o valor já vem resolvido.
    pub componentes: BTreeMap<String, Rgba>,
    /// De qual semântico cada token de componente vem (para a galeria e a CI).
    pub origem_dos_componentes: BTreeMap<String, String>,
}

impl TemaDs {
    /// Id composto `familia-esquema`, o que a casca usa no catálogo de Temas.
    pub fn id(&self) -> String {
        id_do_tema(&self.familia, self.esquema)
    }

    /// Cor semântica (`color-text-primary`) ou de componente (`button-primary-bg`).
    pub fn cor(&self, nome: &str) -> Option<Rgba> {
        self.semanticos
            .get(nome)
            .or_else(|| self.componentes.get(nome))
            .or_else(|| self.primitivos.get(nome))
            .copied()
    }

    /// Como [`TemaDs::cor`], mas acusa a falta (o nome é contrato).
    pub fn exigir(&self, nome: &str) -> Rgba {
        self.cor(nome).unwrap_or(Rgba::rgb(255, 0, 255))
    }
}

pub fn id_do_tema(familia: &str, esquema: Esquema) -> String {
    format!("{familia}-{}", esquema.id())
}

/// Erro ao ler ou resolver o Design System.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroDesign {
    Json(String),
    Cor { token: String, valor: String },
    Valor { campo: String, valor: String },
    FamiliaRepetida(String),
}

impl fmt::Display for ErroDesign {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroDesign::Json(e) => write!(f, "Design System ilegível: {e}"),
            ErroDesign::Cor { token, valor } => write!(f, "cor inválida em {token}: {valor}"),
            ErroDesign::Valor { campo, valor } => write!(f, "valor inválido em {campo}: {valor}"),
            ErroDesign::FamiliaRepetida(id) => write!(f, "família repetida: {id}"),
        }
    }
}

impl std::error::Error for ErroDesign {}

fn hex(token: &str, valor: &str) -> Result<Rgba, ErroDesign> {
    Rgba::hex(valor).ok_or_else(|| ErroDesign::Cor {
        token: token.to_owned(),
        valor: valor.to_owned(),
    })
}

/// Os nomes semânticos que todo tema resolve (spec §4, "Tokens que cada tema deve resolver").
pub const SEMANTICOS_OBRIGATORIOS: &[&str] = &[
    "color-canvas",
    "color-surface-0",
    "color-surface-1",
    "color-surface-2",
    "color-surface-3",
    "color-surface-4",
    "color-popup",
    "color-panel",
    "color-chrome",
    "color-scrim",
    "color-text-primary",
    "color-text-secondary",
    "color-text-disabled",
    "color-text-inverse",
    "color-link",
    "color-border-visual",
    "color-border-functional",
    "color-action-primary-bg",
    "color-action-primary-bg-hover",
    "color-action-primary-bg-pressed",
    "color-action-primary-fg",
    "color-action-destructive-bg",
    "color-action-destructive-fg",
    "color-control-bg",
    "color-control-hover",
    "color-control-pressed",
    "color-control-readonly",
    "color-selection-active",
    "color-selection-inactive",
    "color-focus",
    "color-focus-on-busy",
    "color-info",
    "color-info-subtle",
    "color-success",
    "color-success-subtle",
    "color-warning",
    "color-warning-subtle",
    "color-danger",
    "color-danger-subtle",
    "color-pending",
    "color-pending-subtle",
    "color-neutral",
    "color-neutral-subtle",
    "color-shadow",
];

/// Tokens por componente: nome → semântico de onde vem (`tokens/componentes.css`).
pub const COMPONENTES: &[(&str, &str)] = &[
    ("button-primary-bg", "color-action-primary-bg"),
    ("button-primary-bg-hover", "color-action-primary-bg-hover"),
    (
        "button-primary-bg-pressed",
        "color-action-primary-bg-pressed",
    ),
    ("button-primary-fg", "color-action-primary-fg"),
    ("button-secondary-bg", "color-control-bg"),
    ("button-secondary-border", "color-border-functional"),
    ("button-quiet-hover", "color-control-hover"),
    ("button-quiet-pressed", "color-control-pressed"),
    ("button-destructive-bg", "color-action-destructive-bg"),
    ("button-destructive-fg", "color-action-destructive-fg"),
    ("button-fg", "color-text-primary"),
    ("button-disabled-fg", "color-text-disabled"),
    ("button-selected-bg", "color-selection-active"),
    ("button-selected-border", "color-action-primary-bg"),
    ("segmented-bg", "color-surface-2"),
    ("segmented-selected-bg", "color-surface-1"),
    ("contextbar-bg", "color-popup"),
    ("field-bg", "color-control-bg"),
    ("field-bg-readonly", "color-control-readonly"),
    ("field-border", "color-border-functional"),
    ("field-border-error", "color-danger"),
    ("field-border-focus", "color-focus"),
    ("field-fg", "color-text-primary"),
    ("field-placeholder", "color-text-secondary"),
    ("field-label", "color-text-primary"),
    ("field-help", "color-text-secondary"),
    ("check-bg", "color-control-bg"),
    ("check-border", "color-border-functional"),
    ("check-on-bg", "color-action-primary-bg"),
    ("check-on-fg", "color-action-primary-fg"),
    ("switch-track", "color-surface-3"),
    ("switch-track-on", "color-action-primary-bg"),
    ("switch-thumb", "color-text-primary"),
    ("slider-track", "color-surface-4"),
    ("slider-fill", "color-action-primary-bg"),
    ("slider-thumb", "color-surface-1"),
    ("slider-thumb-border", "color-border-functional"),
    ("option-hover", "color-control-hover"),
    ("option-selected", "color-selection-active"),
    ("option-active-outline", "color-focus"),
    ("chip-bg", "color-surface-2"),
    ("chip-selected-bg", "color-selection-active"),
    ("chip-border", "color-border-visual"),
    ("steps-done", "color-success"),
    ("steps-current", "color-action-primary-bg"),
    ("steps-todo", "color-border-functional"),
    ("tab-fg", "color-text-secondary"),
    ("tab-active-fg", "color-link"),
    ("tab-indicator", "color-link"),
    ("nav-current-bg", "color-selection-active"),
    ("nav-current-mark", "color-action-primary-bg"),
    ("menu-bg", "color-popup"),
    ("menu-item-hover", "color-control-hover"),
    ("menu-shortcut", "color-text-secondary"),
    ("palette-bg", "color-popup"),
    ("splitter-bg", "color-border-visual"),
    ("splitter-active", "color-focus"),
    ("dock-bg", "color-panel"),
    ("dock-header-bg", "color-surface-2"),
    ("float-bg", "color-popup"),
    ("titlebar-bg", "color-chrome"),
    ("titlebar-fg", "color-text-primary"),
    ("titlebar-inactive-fg", "color-text-disabled"),
    ("winbtn-close-hover-bg", "color-action-destructive-bg"),
    ("winbtn-close-hover-fg", "color-action-destructive-fg"),
    ("menubar-bg", "color-chrome"),
    ("toolbar-bg", "color-surface-1"),
    ("ribbon-bg", "color-surface-1"),
    ("ribbon-tab-fg", "color-text-primary"),
    ("ribbon-tab-active-fg", "color-link"),
    ("ribbon-tab-contextual-fg", "color-pending"),
    ("ribbon-contextual-bg", "color-pending-subtle"),
    ("ribbon-group-label", "color-text-secondary"),
    ("backstage-bg", "color-surface-1"),
    ("backstage-nav-bg", "color-panel"),
    ("keytip-bg", "color-text-primary"),
    ("keytip-fg", "color-text-inverse"),
    ("doctab-bg", "color-chrome"),
    ("doctab-active-bg", "color-surface-1"),
    ("sidebar-bg", "color-panel"),
    ("breadcrumb-sep", "color-text-secondary"),
    ("statusbar-bg", "color-chrome"),
    ("statusbar-fg", "color-text-secondary"),
    ("table-header-bg", "color-surface-2"),
    ("table-row-hover", "color-control-hover"),
    ("table-row-selected", "color-selection-active"),
    ("table-grid", "color-border-visual"),
    ("panel-bg", "color-panel"),
    ("panel-border", "color-border-visual"),
    ("popover-bg", "color-popup"),
    ("tooltip-bg", "color-text-primary"),
    ("tooltip-fg", "color-text-inverse"),
    ("tooltip-rich-bg", "color-popup"),
    ("tooltip-rich-fg", "color-text-primary"),
    ("dialog-bg", "color-popup"),
    ("sheet-bg", "color-popup"),
    ("unicode-cell-active", "color-selection-active"),
    ("tile-bg", "color-surface-1"),
    ("tile-selected", "color-selection-active"),
    ("metric-bg", "color-surface-1"),
    ("metric-up", "color-success"),
    ("metric-down", "color-danger"),
    ("timeline-line", "color-border-functional"),
    ("preview-bg", "color-surface-2"),
    ("chart-1", "color-action-primary-bg"),
    ("chart-2", "color-warning"),
    ("chart-3", "color-success"),
    ("chart-4", "color-pending"),
    ("chart-5", "color-danger"),
    ("chart-6", "color-neutral"),
    ("badge-bg", "color-action-primary-bg"),
    ("badge-fg", "color-action-primary-fg"),
    ("toast-bg", "color-text-primary"),
    ("toast-fg", "color-text-inverse"),
    ("skeleton-bg", "color-surface-3"),
    ("progress-track", "color-surface-4"),
    ("progress-fill", "color-action-primary-bg"),
    ("cell-bg", "color-surface-1"),
    ("cell-active-mark", "color-action-primary-bg"),
    ("cell-output-bg", "color-surface-2"),
    ("ruler-bg", "color-chrome"),
    ("ruler-tick", "color-text-secondary"),
    ("canvas-bg", "color-surface-3"),
    ("transport-bg", "color-surface-1"),
    ("scrubber-buffer", "color-text-disabled"),
];

fn primitivos(p: &PapeisBase, e: &EstadosDoEsquema) -> Result<BTreeMap<String, Rgba>, ErroDesign> {
    let mut m = BTreeMap::new();
    for (nome, valor) in [
        ("canvas", &p.canvas),
        ("surface", &p.superficie),
        ("text", &p.texto),
        ("text-2", &p.texto_2),
        ("action", &p.acao),
        ("on-action", &p.sobre_acao),
        ("focus", &p.foco),
        ("outline", &p.contorno),
        ("info", &e.info),
        ("success", &e.sucesso),
        ("warning", &e.aviso),
        ("danger", &e.perigo),
        ("pending", &e.pendente),
        ("neutral", &e.neutro),
        ("danger-bg", &e.perigo_fundo),
        ("on-danger", &e.sobre_perigo),
        ("mix-up", &e.mistura_popup),
        ("shadow", &e.sombra),
    ] {
        m.insert(nome.to_owned(), hex(nome, valor)?);
    }
    Ok(m)
}

fn semanticos(pr: &BTreeMap<String, Rgba>, alto_contraste: bool) -> BTreeMap<String, Rgba> {
    let g = |n: &str| pr.get(n).copied().unwrap_or(Rgba::rgb(255, 0, 255));
    let (canvas, surface, text, text2) = (g("canvas"), g("surface"), g("text"), g("text-2"));
    let (action, on_action, focus, outline) =
        (g("action"), g("on-action"), g("focus"), g("outline"));
    let t = Rgba::TRANSPARENTE;
    let mut s = BTreeMap::new();
    let mut p = |n: &str, c: Rgba| {
        s.insert(n.to_owned(), c);
    };
    p("color-canvas", canvas);
    p("color-surface-0", canvas);
    p("color-surface-1", surface);
    p("color-surface-2", surface.misturar(0.95, text));
    p("color-surface-3", surface.misturar(0.90, text));
    p("color-surface-4", surface.misturar(0.84, text));
    p("color-popup", surface.misturar(0.96, g("mix-up")));
    p("color-panel", canvas.misturar(0.55, surface));
    p("color-chrome", canvas.misturar(0.94, text));
    p("color-scrim", Rgba::rgb(0x0B, 0x0E, 0x14).misturar(0.45, t));
    p("color-text-primary", text);
    p("color-text-secondary", text2);
    p("color-text-disabled", text2.misturar(0.60, surface));
    p("color-text-inverse", surface);
    p("color-link", action);
    p(
        "color-border-visual",
        if alto_contraste {
            outline
        } else {
            outline.misturar(0.38, surface)
        },
    );
    p("color-border-functional", outline);
    p("color-action-primary-bg", action);
    p("color-action-primary-bg-hover", action.misturar(0.88, text));
    p(
        "color-action-primary-bg-pressed",
        action.misturar(0.78, text),
    );
    p("color-action-primary-fg", on_action);
    p("color-action-destructive-bg", g("danger-bg"));
    p("color-action-destructive-fg", g("on-danger"));
    p("color-control-bg", surface);
    p("color-control-hover", text.misturar(0.07, t));
    p("color-control-pressed", text.misturar(0.13, t));
    p("color-control-readonly", surface.misturar(0.93, text));
    p("color-selection-active", action.misturar(0.18, surface));
    p("color-selection-inactive", text.misturar(0.10, surface));
    p("color-focus", focus);
    p("color-focus-on-busy", text);
    for (nome, base, pct) in [
        ("info", "info", 0.12),
        ("success", "success", 0.12),
        ("warning", "warning", 0.14),
        ("danger", "danger", 0.12),
        ("pending", "pending", 0.12),
        ("neutral", "neutral", 0.12),
    ] {
        let c = g(base);
        p(&format!("color-{nome}"), c);
        // Alto Contraste: planos opacos, o estado se diferencia por texto, forma e contorno,
        // não por um fundo tingido (que derrubaria o par a menos de 7:1).
        let sutil = if alto_contraste {
            surface
        } else {
            c.misturar(pct, surface)
        };
        p(&format!("color-{nome}-subtle"), sutil);
    }
    p("color-shadow", g("shadow"));
    s
}

/// Resolve uma família num esquema.
pub fn resolver(
    fonte: &FonteDesignSystem,
    familia: &FonteFamilia,
    esquema: Esquema,
) -> Result<TemaDs, ErroDesign> {
    let (papeis, estados) = match esquema {
        Esquema::Claro => (&familia.esquemas.claro, &fonte.estados.claro),
        Esquema::Escuro => (&familia.esquemas.escuro, &fonte.estados.escuro),
    };
    let alto = familia.id == "alto-contraste";
    let primitivos = primitivos(papeis, estados)?;
    let semanticos = semanticos(&primitivos, alto);
    let mut componentes = BTreeMap::new();
    let mut origem = BTreeMap::new();
    for (nome, de) in COMPONENTES {
        if let Some(c) = semanticos.get(*de) {
            componentes.insert((*nome).to_owned(), *c);
            origem.insert((*nome).to_owned(), (*de).to_owned());
        }
    }
    let contraste = match familia.contraste.as_str() {
        "aa" => Contraste::Aa,
        "aaa" => Contraste::Aaa,
        v => {
            return Err(ErroDesign::Valor {
                campo: format!("{}.contraste", familia.id),
                valor: v.to_owned(),
            });
        }
    };
    let terminacao = match familia.terminacao.as_str() {
        "redonda" => Terminacao::Redonda,
        "reta" => Terminacao::Reta,
        v => {
            return Err(ErroDesign::Valor {
                campo: format!("{}.terminacao", familia.id),
                valor: v.to_owned(),
            });
        }
    };
    let controles_janela = match familia.controles_janela.as_str() {
        "inicio" => LadoDosControles::Inicio,
        "fim" => LadoDosControles::Fim,
        v => {
            return Err(ErroDesign::Valor {
                campo: format!("{}.controles_janela", familia.id),
                valor: v.to_owned(),
            });
        }
    };
    let tc = &fonte.tipografia_comum;
    Ok(TemaDs {
        familia: familia.id.clone(),
        nome: familia.nome.clone(),
        versao: familia.versao.clone(),
        esquema,
        contraste,
        metricas: Metricas {
            fonte_ui: familia.fonte_ui.clone(),
            texto: familia.texto,
            linha: familia.linha,
            peso_rotulo: familia.peso_rotulo,
            peso_titulo: familia.peso_titulo,
            auxiliar: tc.auxiliar,
            subtitulo: tc.subtitulo,
            titulo: tc.titulo,
            destaque: tc.destaque,
            controle: familia.controle,
            controle_compacto: familia.controle_compacto,
            controle_px: familia.controle_px,
            controle_vao: familia.controle_vao,
            grupo_vao: familia.grupo_vao,
            inset_conteudo: familia.inset_conteudo,
            barra_titulo: familia.barra_titulo,
            toolbar: familia.toolbar,
            raios: familia.raios,
            traco_icone: familia.traco,
            terminacao,
            borda: familia.borda,
            foco_largura: familia.foco_largura.unwrap_or(fonte.foco.largura),
            foco_afastamento: fonte.foco.afastamento,
            controles_janela,
            elevacao_cromo: familia.elevacao_cromo,
            linhas: [
                fonte.linhas.compacta,
                fonte.linhas.padrao,
                fonte.linhas.confortavel,
            ],
        },
        primitivos,
        semanticos,
        componentes,
        origem_dos_componentes: origem,
    })
}
