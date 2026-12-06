//! Componentes genéricos de interface, sem domínio (proposta da rodada 4 do math-derive, §3.2 e
//! §3.3): o app é dono do estado, o componente desenha e devolve o evento.
//!
//! Todas as cores e medidas saem dos tokens do Tema em uso ([`TemaAtivo`]); fora da casca, os
//! `Visuals` do egui fazem as vezes. Nenhum token novo: raios 2/4/6/8, alturas 24/32, grade de
//! 4 px.
//!
//! | Módulo | O que traz |
//! |---|---|
//! | [`valor`] | [`EstiloBotao`], [`botao_de_texto`], [`Origem`] e [`botao_de_valor`] |
//! | [`popover`] | [`popover`], [`secao`] |
//! | [`numerico`] | [`passo_numerico`], [`segmentado`], [`CampoComSlider`] |
//! | [`ordem`] | [`lista_ordenavel`], [`linha_de_arvore`] |
//! | [`janelas`] | [`DialogoDeConfirmacao`], [`janela_de_ferramentas`] |
//! | [`estilo`] | [`EstiloDs`]: tokens do Design System (semânticos e por componente) para pintar |
//! | [`abas`] | [`AbaDeDocumento`], [`EventoDeAbas`], [`abas_de_documento`] |
//! | [`botao_de_simbolos`] | o botão Ω avulso: [`botao_de_simbolos`], [`botao_de_simbolos_em`], [`botao_de_simbolos_com`], [`botao_de_simbolos_em_com`], [`largura_do_botao_de_simbolos`] |
//! | [`seletor_unicode`] | [`abrir_seletor_unicode`], [`seletor_unicode`](seletor_unicode::seletor_unicode), [`inserir_no_campo`] |

pub mod abas;
pub mod acoes;
pub(crate) mod botao_simbolo;
pub mod dados;
pub mod entrada;
pub mod estilo;
pub mod feedback;
pub mod janelas;
pub mod midia;
pub mod navegacao;
pub mod numerico;
pub mod ordem;
pub mod popover;
pub mod selecao;
pub mod seletor_unicode;
pub mod valor;

use crate::tema::TemaAtivo;
use egui::{Color32, Context};

pub use abas::{
    AbaDeDocumento, EventoDeAbas, GeometriaDasAbas, abas_de_documento,
    abas_de_documento_com_icones, geometria_das_abas,
};
pub use botao_simbolo::{
    botao_de_simbolos, botao_de_simbolos_com, botao_de_simbolos_em, botao_de_simbolos_em_com,
    largura_do_botao_de_simbolos,
};
pub use estilo::EstiloDs;
pub use janelas::{
    BotaoDoDialogo, DialogoDeConfirmacao, JanelaDeFerramentas, ancora_da_janela,
    janela_de_ferramentas,
};
pub use numerico::{CampoComSlider, RespostaDoCampo, passo_numerico, segmentado};
pub use ordem::{Mover, NoDeArvore, RespostaDoNo, linha_de_arvore, lista_ordenavel};
pub use popover::{
    abrir_popover, algum_popover_aberto, fechar_popover, popover, popover_aberto, secao,
};
pub use seletor_unicode::{
    ATALHO_PADRAO, ConfigSeletor, Destino, ID_COMANDO_INSERIR_SIMBOLO, InsercaoUnicode, Item,
    ItemApp, Memoria, PoliticaHistorico, Provedor, abrir_seletor_unicode,
    abrir_seletor_unicode_com_busca, aplicar_insercao_como_digitada, busca_do_seletor,
    consumir_atalho_padrao, definir_busca_do_seletor, definir_memoria_do_seletor,
    fechar_seletor_unicode, foco_do_teclado, inserir_como_digitado, inserir_em_intervalo,
    inserir_na_selecao, inserir_no_campo, inserir_no_campo_por_id, inserir_no_texto,
    limpar_memoria_do_seletor, memoria_do_seletor, seletor_unicode, seletor_unicode_aberto,
    texto_do_atalho_padrao,
};
pub use valor::{EstiloBotao, Origem, botao_de_texto, botao_de_valor};

/// Altura dos controles compactos (`control-h-compact`).
pub const ALTURA_COMPACTA: f32 = 24.0;
/// Altura dos controles padrão (`control-h`).
pub const ALTURA_PADRAO: f32 = 32.0;
/// Passo da grade de espaçamento, em pontos.
pub const GRADE: f32 = 4.0;

/// As cores e medidas que os componentes usam, lidas do Tema do `Context`.
#[derive(Debug, Clone, Copy)]
pub struct Tinta {
    /// `ink`.
    pub normal: Color32,
    /// `ink-muted`: valor herdado, rótulos secundários.
    pub suave: Color32,
    /// `ink-disabled`.
    pub desabilitada: Color32,
    /// `accent-ink`: valor próprio, ponto de destaque.
    pub destaque: Color32,
    /// `accent`.
    pub acento: Color32,
    /// `on-accent`.
    pub sobre_acento: Color32,
    /// `accent-subtle`: selecionado, aberto.
    pub destaque_sutil: Color32,
    /// `surface-1`: painéis e diálogos.
    pub superficie_1: Color32,
    /// `surface-2`: campos e trilhos.
    pub superficie_2: Color32,
    /// `surface-3`: hover.
    pub superficie_3: Color32,
    /// `surface-4`: pressionado.
    pub superficie_4: Color32,
    /// `border`.
    pub borda: Color32,
    /// `border-strong`.
    pub borda_forte: Color32,
    /// `focus-ring`.
    pub foco: Color32,
    /// Raio pequeno (`radius-s`, 2).
    pub raio_s: u8,
    /// Raio médio (`radius-m`, 4).
    pub raio_m: u8,
    /// Raio grande (`radius-l`, 6).
    pub raio_l: u8,
}

impl Tinta {
    /// A tinta do Tema em uso, ou a derivada dos `Visuals` fora da casca.
    #[must_use]
    pub fn do_contexto(ctx: &Context) -> Self {
        let raio = |px: f32| px.round().clamp(0.0, 255.0) as u8;
        if let Some(tema) = TemaAtivo::do_contexto(ctx) {
            let p = tema.paleta;
            let m = tema.medidas;
            return Self {
                normal: p.tinta,
                suave: p.tinta_suave,
                desabilitada: p.tinta_desabilitada,
                destaque: p.destaque_tinta,
                acento: p.destaque,
                sobre_acento: p.sobre_destaque,
                destaque_sutil: p.destaque_sutil,
                superficie_1: p.superficie_1,
                superficie_2: p.superficie_2,
                superficie_3: p.superficie_3,
                superficie_4: p.superficie_4,
                borda: p.borda,
                borda_forte: p.borda_forte,
                foco: p.anel_de_foco,
                raio_s: raio(m.raio_s),
                raio_m: raio(m.raio_m),
                raio_l: raio(m.raio_l),
            };
        }
        let v = ctx.global_style().visuals.clone();
        Self {
            normal: v.text_color(),
            suave: v.weak_text_color(),
            desabilitada: v.widgets.noninteractive.fg_stroke.color.gamma_multiply(0.5),
            destaque: v.hyperlink_color,
            acento: v.selection.bg_fill,
            sobre_acento: v.selection.stroke.color,
            destaque_sutil: v.selection.bg_fill.gamma_multiply(0.3),
            superficie_1: v.panel_fill,
            superficie_2: v.extreme_bg_color,
            superficie_3: v.widgets.hovered.weak_bg_fill,
            superficie_4: v.widgets.active.weak_bg_fill,
            borda: v.widgets.noninteractive.bg_stroke.color,
            borda_forte: v.widgets.inactive.bg_stroke.color,
            foco: v.selection.stroke.color,
            raio_s: 2,
            raio_m: 4,
            raio_l: 6,
        }
    }
}

/// Ajudas dos testes: um quadro do egui sem janela, com cliques, teclas e arrasto simulados.
#[cfg(test)]
pub(crate) mod testes {
    use egui::{
        Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, pos2, vec2,
    };

    fn entrada(eventos: Vec<Event>, tempo: f64) -> RawInput {
        RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(tempo),
            events: eventos,
            ..RawInput::default()
        }
    }

    pub(crate) fn quadro(ctx: &Context, eventos: Vec<Event>, f: &mut dyn FnMut(&mut Ui)) {
        let tempo = ctx.input(|i| i.time) + 0.1;
        let mut saida = ctx.run_ui(entrada(eventos, tempo), |ui| {
            f(ui);
        });
        saida.textures_delta.clear();
    }

    /// Um quadro sem eventos, numa área de 800x600.
    pub(crate) fn executar(ctx: &Context, mut f: impl FnMut(&mut Ui)) {
        quadro(ctx, Vec::new(), &mut f);
        quadro(ctx, Vec::new(), &mut f);
    }

    fn botao(pos: Pos2, apertado: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed: apertado,
            modifiers: Modifiers::NONE,
        }
    }

    /// Passa o ponteiro por `pos`, aperta e solta, rodando `f` em cada quadro.
    pub(crate) fn clicar(ctx: &Context, pos: Pos2, mut f: impl FnMut(&mut Ui)) {
        quadro(ctx, vec![Event::PointerMoved(pos)], &mut f);
        quadro(ctx, vec![botao(pos, true)], &mut f);
        quadro(ctx, vec![botao(pos, false)], &mut f);
    }

    /// Aperta em `de`, arrasta até `para` e solta.
    pub(crate) fn arrastar(ctx: &Context, de: Pos2, para: Pos2, mut f: impl FnMut(&mut Ui)) {
        quadro(ctx, vec![Event::PointerMoved(de)], &mut f);
        quadro(ctx, vec![botao(de, true)], &mut f);
        let meio = de + (para - de) * 0.5;
        quadro(ctx, vec![Event::PointerMoved(meio)], &mut f);
        quadro(ctx, vec![Event::PointerMoved(para)], &mut f);
        quadro(ctx, vec![botao(para, false)], &mut f);
        quadro(ctx, Vec::new(), &mut f);
    }

    /// Aperta e solta uma tecla.
    pub(crate) fn tecla(ctx: &Context, key: Key, mut f: impl FnMut(&mut Ui)) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        quadro(ctx, vec![ev(true)], &mut f);
        quadro(ctx, vec![ev(false)], &mut f);
    }
}
