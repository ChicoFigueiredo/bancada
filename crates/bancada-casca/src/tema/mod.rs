//! Temas por tokens JSON, Densidade e Escala. O Tema troca o `Visuals` inteiro; a Densidade
//! muda o `Spacing`; a Escala é o `zoom_factor` do egui. O app consulta os tokens semânticos a
//! partir do `egui::Context` com [`TemaAtivo::do_contexto`].

pub mod ds;
pub mod tokens;
pub mod tons;
pub mod verificacao;

use egui::{Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, Style, TextStyle, vec2};
use std::sync::Arc;
pub use tokens::{
    Base, CatalogoDeTemas, DescricaoTema, ErroTokens, EstiloTexto, TemaResolvido, Tokens,
};
pub use tons::{CoresDoTom, faixa_de_tom, faixa_de_tom_com_acoes, selo_de_estado, selo_de_tom};
pub use verificacao::{
    FalhaDeContraste, NivelDeContraste, verificar_catalogo, verificar_contraste,
    verificar_contraste_aaa, verificar_contraste_nivel, verificar_tons, verificar_tons_do_catalogo,
};

/// Densidade da interface (spec §4, "Densidade"): três níveis. O `confortavel` do Bancada 1.x
/// (controles de 32 px) é o [`Densidade::Padrao`] do 2.0; as [`crate::Preferencias`] antigas são
/// migradas ao ler.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum Densidade {
    /// Controles na altura compacta da família, respiros um passo abaixo.
    Compacta,
    /// A altura de controle da família (32 px na Bancada).
    #[default]
    Padrao,
    /// Um passo acima: mais respiro e alvos maiores (toque, apresentação).
    Confortavel,
}

impl Densidade {
    pub const TODAS: [Densidade; 3] = [
        Densidade::Compacta,
        Densidade::Padrao,
        Densidade::Confortavel,
    ];

    /// A próxima no ciclo Compacta → Padrão → Confortável → Compacta.
    pub fn proxima(self) -> Self {
        match self {
            Densidade::Compacta => Densidade::Padrao,
            Densidade::Padrao => Densidade::Confortavel,
            Densidade::Confortavel => Densidade::Compacta,
        }
    }

    /// Altura de linha de lista/tabela (28/34/40, spec §4).
    pub fn altura_de_linha(self) -> f32 {
        let l = &bancada_design::fonte_embutida().linhas;
        match self {
            Densidade::Compacta => l.compacta,
            Densidade::Padrao => l.padrao,
            Densidade::Confortavel => l.confortavel,
        }
    }
}

/// Como as barras de rolagem (`egui::ScrollArea`) aparecem. O egui só pinta a alça com a cor da
/// tinta (`ink`) em opacidades por estado e o trilho com `color-control-bg`, então o estilo
/// escolhe geometria e opacidades, não cores de widget (que o deslizante e outros dividem).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum EstiloDeRolagem {
    /// Barra sempre visível, de largura fixa, que reserva espaço ao lado do conteúdo (não o
    /// cobre). Padrão: nunca some, então o usuário sempre vê que há mais conteúdo.
    #[default]
    Solida,
    /// Barra fina sobre o conteúdo, sem reservar espaço, que engrossa ao passar o mouse. Fica
    /// visível mesmo parada (alça com opacidade mínima alta), ao contrário do padrão do egui.
    Flutuante,
}

impl EstiloDeRolagem {
    pub const TODOS: [EstiloDeRolagem; 2] = [EstiloDeRolagem::Solida, EstiloDeRolagem::Flutuante];

    /// O `ScrollStyle` do egui para este estilo, com a largura da barra vinda das [`Medidas`].
    pub fn estilo_egui(self, m: &Medidas) -> egui::style::ScrollStyle {
        let largura = m.largura_rolagem;
        match self {
            // O `solid()` do egui pinta a alça com `widgets.*.bg_fill` (o mesmo do deslizante,
            // com `slider-thumb` escuro no hover: a alça sumiria). Aqui a barra é "flutuante"
            // do ponto de vista do egui, com largura fixa e espaço reservado, e a cor vem da
            // tinta por opacidade de estado.
            EstiloDeRolagem::Solida => egui::style::ScrollStyle {
                floating: true,
                bar_width: largura,
                floating_width: largura,
                floating_allocated_width: largura + 4.0,
                bar_inner_margin: 2.0,
                bar_outer_margin: 2.0,
                handle_min_length: (largura * 2.5).round(),
                foreground_color: true,
                dormant_background_opacity: 1.0,
                active_background_opacity: 1.0,
                interact_background_opacity: 1.0,
                dormant_handle_opacity: 0.7,
                active_handle_opacity: 0.8,
                interact_handle_opacity: 0.9,
                ..egui::style::ScrollStyle::solid()
            },
            EstiloDeRolagem::Flutuante => egui::style::ScrollStyle {
                bar_width: largura,
                floating_width: (largura * 0.4).round().max(3.0),
                floating_allocated_width: 0.0,
                bar_inner_margin: 2.0,
                bar_outer_margin: 1.0,
                handle_min_length: (largura * 2.5).round(),
                dormant_background_opacity: 0.0,
                active_background_opacity: 0.6,
                interact_background_opacity: 0.9,
                dormant_handle_opacity: 0.45,
                active_handle_opacity: 0.6,
                interact_handle_opacity: 0.9,
                ..egui::style::ScrollStyle::floating()
            },
        }
    }
}

/// Escalas oferecidas nas Opções (multiplicam todas as medidas).
pub const ESCALAS: [f32; 6] = [0.9, 1.0, 1.1, 1.25, 1.5, 1.75];

/// Os papéis de cor semânticos, com nomes em português. Os tokens que um app não tem (o Chess
/// não tem `gold`, nem `hero-*`) caem num papel próximo, documentado em cada campo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paleta {
    /// `surface-0`: fundo da janela.
    pub superficie_0: Color32,
    /// `surface-1`: painéis, dock, diálogos.
    pub superficie_1: Color32,
    /// `surface-2`: Ribbon, cabeçalhos, campos, barra de status.
    pub superficie_2: Color32,
    /// `surface-3`: hover.
    pub superficie_3: Color32,
    /// `surface-4`: pressionado.
    pub superficie_4: Color32,
    /// `border`: divisórias (decorativo).
    pub borda: Color32,
    /// `border-strong`: contorno de controles.
    pub borda_forte: Color32,
    /// `ink`: texto principal.
    pub tinta: Color32,
    /// `ink-muted`: texto secundário (o `--text-3` do SBF).
    pub tinta_suave: Color32,
    /// `ink-disabled`.
    pub tinta_desabilitada: Color32,
    /// `accent`: cor de ação.
    pub destaque: Color32,
    pub destaque_hover: Color32,
    pub destaque_pressionado: Color32,
    /// `on-accent`: texto sobre `accent`.
    pub sobre_destaque: Color32,
    /// `accent-subtle`: seleção, estado ligado.
    pub destaque_sutil: Color32,
    /// `accent-border` (cai em `accent-ink`).
    pub destaque_borda: Color32,
    /// `accent-ink`: texto verde, links.
    pub destaque_tinta: Color32,
    pub anel_de_foco: Color32,
    pub info: Color32,
    /// `info-subtle` (cai em `surface-3`).
    pub info_sutil: Color32,
    pub sucesso: Color32,
    /// `success-subtle` (cai em `accent-subtle`).
    pub sucesso_sutil: Color32,
    pub aviso: Color32,
    /// `warning-subtle` (cai em `surface-3`).
    pub aviso_sutil: Color32,
    pub perigo: Color32,
    /// `danger-subtle` (cai em `surface-3`).
    pub perigo_sutil: Color32,
    /// `gold` (cai em `warning`).
    pub ouro: Color32,
    /// `gold-subtle` (cai em `surface-3`).
    pub ouro_sutil: Color32,
    /// `scrim`: véu de modal.
    pub veu: Color32,
}

/// Tokens de cor que todo app precisa ter (o mínimo comum entre o Chess e o SBF).
pub const TOKENS_OBRIGATORIOS: [&str; 22] = [
    "surface-0",
    "surface-1",
    "surface-2",
    "surface-3",
    "surface-4",
    "border",
    "border-strong",
    "ink",
    "ink-muted",
    "ink-disabled",
    "accent",
    "accent-hover",
    "accent-pressed",
    "on-accent",
    "accent-subtle",
    "accent-ink",
    "focus-ring",
    "info",
    "success",
    "warning",
    "danger",
    "scrim",
];

impl Paleta {
    pub fn de(tema: &TemaResolvido) -> Result<Self, ErroTokens> {
        let c = |n: &str| tema.cor(n).ok_or_else(|| ErroTokens::Ausente(n.to_owned()));
        for n in TOKENS_OBRIGATORIOS {
            c(n)?;
        }
        let ou = |n: &str, reserva: &str| tema.cor(n).or_else(|| tema.cor(reserva));
        let o = |n: &str, reserva: &str| ou(n, reserva).unwrap_or(Color32::MAGENTA);
        Ok(Self {
            superficie_0: c("surface-0")?,
            superficie_1: c("surface-1")?,
            superficie_2: c("surface-2")?,
            superficie_3: c("surface-3")?,
            superficie_4: c("surface-4")?,
            borda: c("border")?,
            borda_forte: c("border-strong")?,
            tinta: c("ink")?,
            tinta_suave: c("ink-muted")?,
            tinta_desabilitada: c("ink-disabled")?,
            destaque: c("accent")?,
            destaque_hover: c("accent-hover")?,
            destaque_pressionado: c("accent-pressed")?,
            sobre_destaque: c("on-accent")?,
            destaque_sutil: c("accent-subtle")?,
            destaque_borda: o("accent-border", "accent-ink"),
            destaque_tinta: c("accent-ink")?,
            anel_de_foco: c("focus-ring")?,
            info: c("info")?,
            info_sutil: o("info-subtle", "surface-3"),
            sucesso: c("success")?,
            sucesso_sutil: o("success-subtle", "accent-subtle"),
            aviso: c("warning")?,
            aviso_sutil: o("warning-subtle", "surface-3"),
            perigo: c("danger")?,
            perigo_sutil: o("danger-subtle", "surface-3"),
            ouro: o("gold", "warning"),
            ouro_sutil: o("gold-subtle", "surface-3"),
            veu: c("scrim")?,
        })
    }
}

/// O Tema em uso, com a Densidade e a Escala, guardado no `egui::Context` para o app consultar.
#[derive(Debug, Clone, PartialEq)]
pub struct TemaAtivo {
    pub tema: TemaResolvido,
    pub paleta: Paleta,
    pub densidade: Densidade,
    pub escala: f32,
    pub medidas: Medidas,
    /// Estilo das barras de rolagem (padrão: [`EstiloDeRolagem::Solida`]).
    pub rolagem: EstiloDeRolagem,
    tokens: Arc<Tokens>,
}

/// Medidas que dependem da Densidade (pixels lógicos na Escala 100%).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medidas {
    pub altura_controle: f32,
    pub respiro_painel: f32,
    pub raio_s: f32,
    pub raio_m: f32,
    pub raio_l: f32,
    pub raio_xl: f32,
    pub icone_p: f32,
    pub icone_g: f32,
    pub altura_abas_ribbon: f32,
    pub altura_ribbon_classico: f32,
    pub altura_ribbon_simples: f32,
    pub altura_status: f32,
    pub altura_cabecalho_painel: f32,
    /// Respiro horizontal interno de botões e campos.
    pub respiro_controle: f32,
    /// Vão entre controles vizinhos e entre grupos.
    pub vao: f32,
    pub vao_grupo: f32,
    /// Inset de conteúdo (bordas de painéis e diálogos).
    pub inset: f32,
    /// Altura de linha de lista e tabela.
    pub altura_linha: f32,
    /// Anel de foco: largura e afastamento.
    pub largura_foco: f32,
    pub afastamento_foco: f32,
    /// Espessura de borda de controles.
    pub borda: f32,
    /// Barra de título própria e barra de ferramentas.
    pub altura_titulo: f32,
    pub altura_toolbar: f32,
    /// Largura da barra de rolagem (10 px na Densidade padrão; 8 na compacta, 12 na confortável).
    pub largura_rolagem: f32,
}

impl Medidas {
    /// Medidas de um tema do Design System: as métricas da família na Densidade pedida.
    pub fn do_design_system(t: &bancada_design::TemaDs, densidade: Densidade) -> Self {
        let m = &t.metricas;
        let (controle, passo) = match densidade {
            Densidade::Compacta => (m.controle_compacto, -1.0),
            Densidade::Padrao => (m.controle, 0.0),
            Densidade::Confortavel => (m.controle + 8.0, 1.0),
        };
        let fonte = bancada_design::fonte_embutida();
        let linha = match densidade {
            Densidade::Compacta => fonte.linhas.compacta,
            Densidade::Padrao => fonte.linhas.padrao,
            Densidade::Confortavel => fonte.linhas.confortavel,
        };
        Self {
            altura_controle: controle,
            respiro_painel: (m.inset_conteudo + 4.0 * passo).max(4.0),
            raio_s: m.raios[0],
            raio_m: m.raios[1],
            raio_l: m.raios[2],
            raio_xl: m.raios[3],
            icone_p: 16.0,
            icone_g: 32.0,
            altura_abas_ribbon: controle,
            altura_ribbon_classico: 96.0 + 12.0 * passo,
            altura_ribbon_simples: m.toolbar + 8.0 * passo,
            altura_status: 24.0 + 4.0 * passo.max(0.0),
            altura_cabecalho_painel: controle,
            respiro_controle: (m.controle_px + 2.0 * passo).max(4.0),
            vao: (m.controle_vao + 2.0 * passo).max(2.0),
            vao_grupo: (m.grupo_vao + 4.0 * passo).max(4.0),
            inset: (m.inset_conteudo + 4.0 * passo).max(4.0),
            altura_linha: linha,
            largura_foco: m.foco_largura,
            afastamento_foco: m.foco_afastamento,
            borda: m.borda,
            altura_titulo: m.barra_titulo,
            altura_toolbar: m.toolbar,
            largura_rolagem: (10.0 + 2.0 * passo).max(6.0),
        }
    }

    /// Medidas de um tema de compatibilidade (tokens 1.x do app).
    pub fn de(tokens: &Tokens, densidade: Densidade) -> Self {
        let m = |n: &str, reserva: f32| tokens.medida(n).unwrap_or(reserva);
        let compacta = densidade == Densidade::Compacta;
        let confortavel = densidade == Densidade::Confortavel;
        let base = if confortavel { 8.0 } else { 0.0 };
        Self {
            altura_controle: if compacta {
                m("control-h-compact", 24.0)
            } else {
                m("control-h", 32.0)
            },
            respiro_painel: if compacta {
                m("space-3", 12.0)
            } else {
                m("space-4", 16.0)
            },
            raio_s: m("radius-s", 2.0),
            raio_m: m("radius-m", 4.0),
            raio_l: m("radius-l", 6.0),
            raio_xl: m("radius-xl", 8.0),
            icone_p: m("icon-s", 16.0),
            icone_g: m("icon-l", 32.0),
            altura_abas_ribbon: if compacta {
                m("control-h-compact", 24.0) + 4.0
            } else {
                m("ribbon-tabs-h", 32.0)
            },
            altura_ribbon_classico: if compacta {
                m("ribbon-classic-h", 96.0) - 12.0
            } else {
                m("ribbon-classic-h", 96.0)
            },
            altura_ribbon_simples: if compacta {
                m("ribbon-simple-h", 40.0) - 8.0
            } else {
                m("ribbon-simple-h", 40.0)
            },
            altura_status: m("statusbar-h", 24.0),
            altura_cabecalho_painel: if compacta {
                m("control-h-compact", 24.0) + 4.0
            } else {
                m("panel-header-h", 32.0)
            },
            respiro_controle: m("space-2", 8.0) + base / 4.0,
            vao: if compacta {
                m("space-1", 4.0)
            } else {
                m("space-2", 8.0)
            },
            vao_grupo: m("space-4", 16.0),
            inset: m("space-4", 16.0) + base / 2.0,
            altura_linha: densidade.altura_de_linha(),
            largura_foco: 2.0,
            afastamento_foco: 2.0,
            borda: 1.0,
            altura_titulo: 32.0,
            altura_toolbar: m("ribbon-simple-h", 40.0),
            largura_rolagem: if compacta {
                8.0
            } else if confortavel {
                12.0
            } else {
                10.0
            },
        }
        .confortavel_se(confortavel)
    }

    fn confortavel_se(mut self, sim: bool) -> Self {
        if sim {
            self.altura_controle += 8.0;
            self.respiro_painel += 4.0;
            self.altura_abas_ribbon += 4.0;
            self.altura_ribbon_classico += 12.0;
            self.altura_ribbon_simples += 8.0;
            self.altura_cabecalho_painel += 4.0;
        }
        self
    }
}

fn id_no_contexto() -> egui::Id {
    egui::Id::new("bancada-casca.tema-ativo")
}

impl TemaAtivo {
    pub fn novo(
        catalogo: &CatalogoDeTemas,
        tema_id: &str,
        densidade: Densidade,
        escala: f32,
    ) -> Result<Self, ErroTokens> {
        let tema = catalogo
            .tema(tema_id)
            .or_else(|| catalogo.temas().first())
            .ok_or_else(|| ErroTokens::Ausente(format!("tema {tema_id}")))?
            .clone();
        let paleta = Paleta::de(&tema)?;
        Ok(Self {
            paleta,
            densidade,
            escala,
            medidas: match &tema.ds {
                Some(ds) => Medidas::do_design_system(ds, densidade),
                None => Medidas::de(catalogo.tokens(), densidade),
            },
            tokens: Arc::new(catalogo.tokens().clone()),
            rolagem: EstiloDeRolagem::default(),
            tema,
        })
    }

    /// O mesmo Tema com outro estilo de barra de rolagem.
    pub fn com_rolagem(mut self, rolagem: EstiloDeRolagem) -> Self {
        self.rolagem = rolagem;
        self
    }

    pub fn tokens(&self) -> &Tokens {
        &self.tokens
    }

    /// Cor de qualquer token pelo nome, já com o Tema aplicado.
    pub fn cor(&self, nome: &str) -> Option<Color32> {
        self.tema.cor(nome)
    }

    /// O Tema em uso neste `Context` (a casca grava a cada troca). `None` antes da casca rodar.
    pub fn do_contexto(ctx: &egui::Context) -> Option<Arc<TemaAtivo>> {
        ctx.data(|d| d.get_temp::<Arc<TemaAtivo>>(id_no_contexto()))
    }

    /// Paleta do `Context`, ou a de reserva do egui (para widgets desenhados fora da casca).
    pub fn paleta_do_contexto(ctx: &egui::Context) -> Option<Paleta> {
        Self::do_contexto(ctx).map(|t| t.paleta)
    }

    /// Aplica Visuals, Spacing e Escala ao `Context` e grava o Tema para consulta.
    pub fn aplicar(self: &Arc<Self>, ctx: &egui::Context) {
        ctx.set_style_of(egui::Theme::Dark, montar_estilo(self));
        ctx.set_style_of(egui::Theme::Light, montar_estilo(self));
        ctx.set_theme(match self.tema.base {
            Base::Escura => egui::Theme::Dark,
            Base::Clara => egui::Theme::Light,
        });
        if (ctx.zoom_factor() - self.escala).abs() > f32::EPSILON {
            ctx.set_zoom_factor(self.escala);
        }
        ctx.data_mut(|d| d.insert_temp(id_no_contexto(), Arc::clone(self)));
    }
}

/// Sombras do Design System: cor `color-shadow`, deslocamento e desfoque por camada.
fn sombra_do_design_system(ds: &bancada_design::TemaDs, nome: &str) -> egui::Shadow {
    let (y, blur) = match nome {
        "shadow-flyout" => (4, 12),
        "shadow-floating" => (8, 24),
        _ => (16, 40),
    };
    egui::Shadow {
        offset: [0, y],
        blur,
        spread: 0,
        color: ds::cor_egui(ds.exigir("color-shadow")),
    }
}

fn raio(px: f32) -> CornerRadius {
    CornerRadius::same(px.round().clamp(0.0, 255.0) as u8)
}

/// `Visuals` de um Tema, preenchido só com tokens (porte do `style.rs` do Chess Studio).
pub fn montar_visuals(tema: &TemaAtivo) -> egui::Visuals {
    let p = &tema.paleta;
    let base = tema.tema.base;
    let mut v = match base {
        Base::Escura => egui::Visuals::dark(),
        Base::Clara => egui::Visuals::light(),
    };
    let tokens = tema.tokens();
    let sombra = |n: &str| match &tema.tema.ds {
        Some(ds) => sombra_do_design_system(ds, n),
        None => tokens.sombra(n, base).unwrap_or_default(),
    };
    let m = &tema.medidas;
    let fio = |c: Color32| Stroke::new(m.borda, c);

    v.override_text_color = None;
    v.weak_text_color = Some(p.tinta_suave);
    v.hyperlink_color = p.destaque_tinta;
    v.faint_bg_color = p.superficie_2;
    v.extreme_bg_color = p.superficie_2;
    v.text_edit_bg_color = None;
    v.code_bg_color = p.superficie_2;
    v.warn_fg_color = p.aviso;
    v.error_fg_color = p.perigo;
    v.panel_fill = p.superficie_1;
    v.window_fill = p.superficie_1;
    v.window_stroke = fio(p.borda);
    v.window_corner_radius = raio(m.raio_xl);
    v.window_shadow = sombra("shadow-floating");
    v.menu_corner_radius = raio(m.raio_l);
    v.popup_shadow = sombra("shadow-flyout");
    if let Some(ds) = &tema.tema.ds {
        let c = |n: &str| ds::cor_egui(ds.exigir(n));
        v.panel_fill = c("color-panel");
        v.window_fill = c("color-popup");
        v.extreme_bg_color = c("color-control-bg");
        v.faint_bg_color = c("color-surface-2");
        v.code_bg_color = c("color-surface-2");
    }
    v.selection.bg_fill = p.destaque_sutil;
    v.selection.stroke = fio(p.destaque_tinta);
    v.text_cursor.stroke = Stroke::new(2.0, p.tinta);
    v.striped = false;

    let canto = raio(m.raio_m);
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = p.superficie_1;
    w.noninteractive.weak_bg_fill = p.superficie_1;
    w.noninteractive.bg_stroke = fio(p.borda);
    w.noninteractive.fg_stroke = fio(p.tinta);
    w.noninteractive.corner_radius = canto;
    for (estado, fundo) in [
        (&mut w.inactive, p.superficie_2),
        (&mut w.hovered, p.superficie_3),
        (&mut w.active, p.superficie_4),
        (&mut w.open, p.superficie_3),
    ] {
        estado.bg_fill = fundo;
        estado.weak_bg_fill = fundo;
        estado.bg_stroke = fio(p.borda_forte);
        estado.fg_stroke = fio(p.tinta);
        estado.corner_radius = canto;
        estado.expansion = 0.0;
    }
    v.disabled_alpha = 0.5;
    if let Some(ds) = &tema.tema.ds {
        let c = |n: &str| ds::cor_egui(ds.exigir(n));
        // `disabled_alpha` (0,5) esmaece os widgets nativos do egui (rótulo, slider) num `Ui`
        // desabilitado. Os componentes do Design System pintam o desabilitado com os próprios
        // tokens (`color-text-disabled`, `button-disabled-fg`) e restauram a opacidade do `Ui`
        // com `sem_esmaecer_de_novo`, para não aplicar o alfa duas vezes.
        // Deslizante nativo: o egui pinta o trilho e a alça em repouso com `inactive.bg_fill` e
        // o contorno da alça com `fg_stroke`. O trilho precisa se destacar do painel
        // (`slider-track`, a superfície mais forte) e a alça ganha contorno funcional.
        w.inactive.bg_fill = c("slider-track");
        w.inactive.fg_stroke = Stroke::new(m.borda * 1.5, p.tinta);
        w.hovered.bg_fill = c("slider-thumb");
        // O `fg_stroke` de `hovered`/`active` também é a cor do texto forte
        // (`RichText::strong`) e do texto de widgets em hover: fica na tinta, não no foco.
        w.hovered.fg_stroke = Stroke::new(m.borda * 1.5, p.tinta);
        w.active.bg_fill = c("slider-thumb");
        w.active.fg_stroke = Stroke::new(m.borda * 1.5, p.tinta);
    }
    v
}

/// Nome do estilo de texto `ribbon-label` (12/14).
pub const ROTULO_RIBBON: &str = "ribbon-label";
/// Nome do estilo de texto `body-large` (16/22, busca da Paleta).
pub const CORPO_GRANDE: &str = "body-large";

/// `Style` completo: Visuals do Tema, escala tipográfica e Spacing da Densidade.
pub fn montar_estilo(tema: &TemaAtivo) -> Style {
    let tokens = tema.tokens();
    let metricas = tema.tema.ds.as_ref().map(|d| d.metricas.clone());
    let tam = |n: &str, reserva: f32| {
        if let Some(m) = &metricas {
            return match n {
                "caption" | ROTULO_RIBBON | "log" => m.auxiliar,
                "body" => m.texto,
                "title" => m.titulo,
                CORPO_GRANDE => m.subtitulo,
                _ => reserva,
            };
        }
        tokens.texto(n).map_or(reserva, |t| t.tamanho)
    };
    let sans = |s| FontId::new(s, FontFamily::Proportional);
    let mut estilo = Style {
        visuals: montar_visuals(tema),
        ..Style::default()
    };
    estilo.text_styles = [
        (TextStyle::Small, sans(tam("caption", 12.0))),
        (TextStyle::Body, sans(tam("body", 14.0))),
        (TextStyle::Button, sans(tam("body", 14.0))),
        (TextStyle::Heading, sans(tam("title", 20.0))),
        (
            TextStyle::Name(ROTULO_RIBBON.into()),
            sans(tam(ROTULO_RIBBON, 12.0)),
        ),
        (
            TextStyle::Name(CORPO_GRANDE.into()),
            sans(tam(CORPO_GRANDE, 16.0)),
        ),
        (
            TextStyle::Monospace,
            FontId::new(tam("log", 12.0), FontFamily::Monospace),
        ),
    ]
    .into_iter()
    .collect();
    let m = &tema.medidas;
    let sp = &mut estilo.spacing;
    let vertical = match tema.densidade {
        Densidade::Compacta => 2.0,
        Densidade::Padrao => 6.0,
        Densidade::Confortavel => 8.0,
    };
    sp.item_spacing = vec2(m.vao, (m.vao - 2.0).max(2.0));
    sp.button_padding = vec2(m.respiro_controle, vertical);
    sp.interact_size = vec2(m.altura_controle + 8.0, m.altura_controle);
    sp.window_margin = Margin::same(m.respiro_painel.round() as i8);
    sp.menu_margin = Margin::same((m.respiro_painel / 4.0).round() as i8);
    sp.icon_width = m.icone_p;
    sp.icon_width_inner = m.icone_p - 6.0;
    sp.scroll = tema.rolagem.estilo_egui(m);
    // Deslizantes: alça redonda e trilho preenchido até a alça na cor de destaque (o trilho
    // vazio sozinho some em fundos escuros).
    estilo.visuals.handle_shape = egui::style::HandleShape::Circle;
    estilo.visuals.slider_trailing_fill = true;
    // Tempos de interação e movimento do Design System (spec §5): dica após 550 ms de hover,
    // troca imediata entre vizinhos dentro da janela de 300 ms, transições de 180 ms.
    let fonte = bancada_design::fonte_embutida();
    estilo.interaction.tooltip_delay = fonte.interacao.dica_hover_ms as f32 / 1000.0;
    estilo.interaction.tooltip_grace_time = fonte.interacao.dica_troca_ms as f32 / 1000.0;
    estilo.animation_time = fonte.movimento.entrada_ms as f32 / 1000.0;
    estilo.spacing.tooltip_width = fonte.interacao.dica_largura_em * tam("body", 14.0);
    estilo
}

#[cfg(test)]
mod testes {
    use super::*;

    const TOKENS_MINIMOS: &str = r##"{
      "color": {"tokens": [
        {"name":"surface-0","value":{"dark":"#000000","light":"#ffffff"}},
        {"name":"ink","value":{"dark":"#ffffff","light":"#000000"}}
      ]},
      "type": {"groups": []},
      "spacing": {"tokens": []}, "radius": {"tokens": []},
      "shadow": {"tokens": []}, "size": {"tokens": []}
    }"##;

    #[test]
    fn tema_sem_token_obrigatorio_e_recusado() {
        let temas = r#"{"themes":[{"id":"x","name":"X","base":"dark","colors":{}}]}"#;
        let cat = CatalogoDeTemas::ler(TOKENS_MINIMOS, temas).unwrap();
        assert!(matches!(
            TemaAtivo::novo(&cat, "x", Densidade::Confortavel, 1.0),
            Err(ErroTokens::Ausente(_))
        ));
    }

    #[test]
    fn tema_que_troca_token_inexistente_e_recusado() {
        let temas =
            r##"{"themes":[{"id":"x","name":"X","base":"dark","colors":{"nada":"#000000"}}]}"##;
        assert!(matches!(
            CatalogoDeTemas::ler(TOKENS_MINIMOS, temas),
            Err(ErroTokens::TemaComTokenDesconhecido { .. })
        ));
    }

    #[test]
    fn tema_troca_so_as_cores_listadas() {
        let temas =
            r##"{"themes":[{"id":"x","name":"X","base":"light","colors":{"ink":"#123456"}}]}"##;
        let cat = CatalogoDeTemas::ler(TOKENS_MINIMOS, temas).unwrap();
        let t = cat.tema("x").unwrap();
        assert_eq!(t.cor("ink"), Some(Color32::from_rgb(0x12, 0x34, 0x56)));
        assert_eq!(t.cor("surface-0"), Some(Color32::WHITE));
    }
}
