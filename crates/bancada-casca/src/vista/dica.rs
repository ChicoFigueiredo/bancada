//! A dica rica das Ações: título em negrito com o atalho num chip, a descrição, o motivo numa
//! faixa do Tom e o KeyTip no rodapé. Vale para o botão do Ribbon (de qualquer tamanho), a Barra
//! de Acesso Rápido, o botão do grupo recolhido e o lançador do grupo.
//!
//! O texto da dica continua indo para o `WidgetInfo` do botão (ver `estados::informar`), então
//! quem usa leitor de tela não depende do tooltip aparecer.

use crate::acoes::{Acao, EstadoChave, TipoAcao};
use crate::app::Tom;
use crate::i18n::TextosFixos;
use crate::overlays::{self, Camada, DISTANCIA, LARGURA_MAXIMA_EM, Overlay};
use crate::tema::{Paleta, faixa_de_tom};
use egui::{
    Align2, Context, CornerRadius, FontFamily, FontId, Frame, Id, Margin, Order, Rect, Response,
    RichText, TextStyle, Ui, pos2, text::LayoutJob,
};

/// Tolerância de ponto flutuante nas comparações de tempo.
const EPS: f64 = 1e-6;
/// Folga do retângulo útil, em pontos.
const MARGEM_UTIL: f32 = 8.0;
/// Espaço entre o título e o chip do atalho.
const FOLGA_TITULO: f32 = 12.0;

/// O que a dica mostra. Cada parte vazia some.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConteudoDica {
    pub titulo: String,
    /// O atalho de teclado, no chip à direita do título ("Ctrl+N").
    pub atalho: String,
    pub descricao: String,
    /// O motivo (Ação desabilitada ou Chave em Atencao/Erro) e o Tom da faixa.
    pub motivo: Option<(Tom, String)>,
    /// As letras do KeyTip; o rodapé diz "Alt, depois X".
    pub keytip: String,
}

impl ConteudoDica {
    /// Uma dica só com o título.
    pub fn novo(titulo: impl Into<String>) -> Self {
        Self {
            titulo: titulo.into(),
            ..Self::default()
        }
    }

    /// O atalho, no chip à direita do título.
    pub fn atalho(mut self, atalho: impl Into<String>) -> Self {
        self.atalho = atalho.into();
        self
    }

    /// Uma ou duas frases.
    pub fn descricao(mut self, descricao: impl Into<String>) -> Self {
        self.descricao = descricao.into();
        self
    }

    /// O motivo numa faixa do Tom.
    pub fn motivo(mut self, tom: Tom, texto: impl Into<String>) -> Self {
        self.motivo = Some((tom, texto.into()));
        self
    }

    /// As letras do KeyTip (o rodapé diz "Alt, depois X").
    pub fn keytip(mut self, letras: impl Into<String>) -> Self {
        self.keytip = letras.into();
        self
    }

    pub(crate) fn da_acao(acao: &Acao) -> Self {
        let motivo = if let Some(m) = acao.motivo() {
            Some((Tom::Aviso, m.to_owned()))
        } else if acao.tipo == TipoAcao::Chave {
            match &acao.estado_chave {
                EstadoChave::Atencao(m) => Some((Tom::Aviso, m.clone())),
                EstadoChave::Erro(m) => Some((Tom::Perigo, m.clone())),
                _ => None,
            }
        } else {
            None
        };
        Self {
            titulo: acao.rotulo.clone(),
            atalho: acao.atalho.map(|a| a.to_string()).unwrap_or_default(),
            descricao: acao.dica.clone(),
            motivo,
            keytip: acao.keytip.clone(),
        }
    }

    /// O botão de um grupo recolhido: o nome do grupo e "Abre o grupo".
    pub(crate) fn do_grupo(rotulo: &str, t: &TextosFixos) -> Self {
        Self {
            titulo: rotulo.to_owned(),
            descricao: t.abre_o_grupo.clone(),
            ..Self::default()
        }
    }
}

/// O rodapé do KeyTip ("Alt, depois X" em pt-BR; o texto vem do Fluent).
pub(crate) fn texto_do_keytip(letras: &str, t: &TextosFixos) -> String {
    t.rodape_do_keytip(letras)
}

/// A dica rica da Ação, no hover do botão. Já devolve a resposta.
pub(crate) fn dica_da_acao(resp: Response, acao: &Acao, p: &Paleta) -> Response {
    dica_rica(resp, ConteudoDica::da_acao(acao), *p)
}

/// O estado compartilhado das dicas de um `Context`: no máximo uma dica aberta por vez.
#[derive(Clone, Default)]
struct EstadoDica {
    /// O controle cuja dica está aberta.
    aberta: Option<Id>,
    /// O controle que espera abrir, e desde quando.
    candidato: Option<(Id, f64)>,
    /// Desde quando ponteiro e foco estão fora do controle e da dica abertos.
    fora_desde: Option<f64>,
    /// Quando a última dica fechou (a janela de troca entre vizinhos).
    fechada_em: Option<f64>,
    /// Controle em que o Escape (ou o clique) fechou a dica: só reabre depois de sair e voltar.
    bloqueada: Option<Id>,
    /// A última passada em que o controle da dica aberta foi desenhado.
    visto_na_passada: u64,
    /// Onde a dica foi desenhada no último quadro.
    rect_dica: Option<Rect>,
    /// Quem tem o foco e desde quando, e o último clique do ponteiro: o foco que veio sem
    /// clique é de teclado.
    foco: Option<Id>,
    foco_desde: f64,
    clique_em: f64,
    /// Há uma composição de IME em andamento.
    ime: bool,
}

fn id_do_estado() -> Id {
    Id::new("bancada-casca.dicas")
}

fn carregar(ctx: &Context) -> EstadoDica {
    ctx.data(|d| d.get_temp::<EstadoDica>(id_do_estado()))
        .unwrap_or_default()
}

fn id_do_overlay(alvo: Id) -> Id {
    overlays::id_da_dica(alvo)
}

/// Atualiza o que se sabe do foco, do ponteiro e do IME (barato; roda a cada chamada).
fn observar(ctx: &Context, st: &mut EstadoDica, agora: f64) {
    let foco = ctx.memory(|m| m.focused());
    if st.foco != foco {
        st.foco = foco;
        st.foco_desde = agora;
    }
    ctx.input(|i| {
        if i.pointer.any_pressed() || i.pointer.any_released() {
            st.clique_em = agora;
        }
        for e in &i.events {
            if let egui::Event::Ime(ime) = e {
                match ime {
                    egui::ImeEvent::Preedit { text, .. } => st.ime = !text.is_empty(),
                    egui::ImeEvent::Commit(_) => st.ime = false,
                    _ => {}
                }
            }
        }
    });
}

fn encerrar(ctx: &Context, st: &mut EstadoDica, agora: f64) {
    if let Some(alvo) = st.aberta.take() {
        overlays::fechar(ctx, id_do_overlay(alvo));
        st.fechada_em = Some(agora);
    }
    st.rect_dica = None;
    st.fora_desde = None;
}

/// O lado em que a dica abre: embaixo se cabe; senão em cima se cabe; senão onde há mais espaço.
fn abre_embaixo(util: Rect, alvo: Rect, altura: f32) -> bool {
    let embaixo = util.bottom() - alvo.bottom() - DISTANCIA;
    let em_cima = alvo.top() - util.top() - DISTANCIA;
    if altura <= embaixo {
        true
    } else if altura <= em_cima {
        false
    } else {
        embaixo >= em_cima
    }
}

/// A largura máxima da dica: 32 em, ou o retângulo útil se for menor.
fn largura_maxima(ctx: &Context) -> f32 {
    let em = ctx
        .global_style()
        .text_styles
        .get(&TextStyle::Body)
        .map_or(14.0, |f| f.size);
    let util = ctx.content_rect().width() - 2.0 * MARGEM_UTIL;
    (LARGURA_MAXIMA_EM * em).min(util.max(120.0))
}

fn mostrar(
    ctx: &Context,
    alvo_id: Id,
    alvo: Rect,
    c: &ConteudoDica,
    p: &Paleta,
    st: &mut EstadoDica,
) {
    let util = ctx.content_rect().shrink(MARGEM_UTIL.min(2.0));
    let altura = st.rect_dica.map_or(0.0, |r| r.height());
    let (pos, pivo) = if abre_embaixo(util, alvo, altura) {
        (
            pos2(alvo.left(), alvo.bottom() + DISTANCIA),
            Align2::LEFT_TOP,
        )
    } else {
        (
            pos2(alvo.left(), alvo.top() - DISTANCIA),
            Align2::LEFT_BOTTOM,
        )
    };
    let largura = largura_maxima(ctx);
    let area = egui::Area::new(Id::new(("casca.dica.area", alvo_id)))
        .order(Order::Tooltip)
        .pivot(pivo)
        .fixed_pos(pos)
        .constrain_to(util)
        .interactable(false)
        // Movimento reduzido: sem animação de entrada quando o estilo zera o tempo.
        .fade_in(ctx.global_style().animation_time > 0.0)
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(p.superficie_1)
                .show(ui, |ui| {
                    ui.set_max_width(largura);
                    desenhar(ui, c, p);
                });
        });
    st.rect_dica = Some(area.response.rect);
}

/// Liga a dica rica ao controle `resp` (ver [`crate::overlays`] para os tempos e as regras). O
/// texto também vai ao `WidgetInfo` do controle (ver `estados::informar`), então o leitor de
/// tela não depende da dica aparecer. Devolve a própria `resp`.
pub(crate) fn dica_rica(resp: Response, conteudo: ConteudoDica, p: Paleta) -> Response {
    let ctx = resp.ctx.clone();
    let id = resp.id;
    let agora = ctx.input(|i| i.time);
    let passada = ctx.cumulative_pass_nr();
    let t = overlays::tempos(&ctx);
    let mut st = carregar(&ctx);
    let foco_antes = st.foco;
    observar(&ctx, &mut st, agora);

    // Escape: a dica é a camada que fecha primeiro e sem mover o foco.
    if overlays::superior(&ctx).is_some_and(|o| o.camada == Camada::Tooltip) {
        overlays::tratar_escape(&ctx);
    }
    if let Some(alvo) = st.aberta
        && overlays::consumir_fechamento(&ctx, id_do_overlay(alvo))
    {
        st.bloqueada = Some(alvo);
        encerrar(&ctx, &mut st, agora);
        // O egui tira o foco do controle no Escape; a dica fecha sem mover o foco.
        if foco_antes == Some(alvo) {
            ctx.memory_mut(|m| m.request_focus(alvo));
        }
    }
    // O controle da dica aberta sumiu (rolou para fora, foi invalidado): fecha.
    if st.aberta.is_some() && passada > st.visto_na_passada + 1 {
        encerrar(&ctx, &mut st, agora);
    }

    let arrastando = ctx.input(|i| i.pointer.is_decidedly_dragging()) || ctx.dragged_id().is_some();
    let janela_sem_foco = !ctx.input(|i| i.focused);
    let suprimida =
        arrastando || st.ime || janela_sem_foco || overlays::bloqueia_dica(&ctx, resp.layer_id);

    let hover = resp.hovered();
    let foco_de_teclado = resp.has_focus() && st.clique_em < st.foco_desde - EPS;
    let ativo = (hover || foco_de_teclado) && !suprimida;
    // Clicar no controle dispensa a dica até o ponteiro sair e voltar.
    if hover && ctx.input(|i| i.pointer.any_pressed()) {
        st.bloqueada = Some(id);
        if st.aberta == Some(id) {
            encerrar(&ctx, &mut st, agora);
        }
    }
    if st.bloqueada == Some(id) && !(hover || foco_de_teclado) {
        st.bloqueada = None;
    }
    let liberada = st.bloqueada != Some(id);

    if ativo && liberada {
        if st.aberta == Some(id) {
            st.fora_desde = None;
        } else {
            let desde = match st.candidato {
                Some((c, d)) if c == id => d,
                _ => {
                    st.candidato = Some((id, agora));
                    agora
                }
            };
            let em_troca =
                st.aberta.is_some() || st.fechada_em.is_some_and(|f| agora - f < t.troca_s + EPS);
            let atraso = if em_troca {
                t.troca_s
            } else if hover {
                t.hover_s
            } else {
                t.foco_s
            };
            let faltam = desde + atraso - agora;
            if faltam <= EPS {
                if let Some(antiga) = st.aberta.take() {
                    overlays::fechar(&ctx, id_do_overlay(antiga));
                }
                st.aberta = Some(id);
                st.candidato = None;
                st.fora_desde = None;
                st.rect_dica = None;
                overlays::abrir(&ctx, Overlay::novo(Camada::Tooltip, id_do_overlay(id)));
            } else {
                ctx.request_repaint_after_secs(faltam as f32);
            }
        }
    } else if st.candidato.is_some_and(|(c, _)| c == id) {
        st.candidato = None;
    }

    if st.aberta == Some(id) {
        let sobre_a_dica = st.rect_dica.is_some_and(|r| {
            ctx.input(|i| i.pointer.hover_pos())
                .is_some_and(|pos| r.expand(1.0).contains(pos))
        });
        let mantem = (ativo && liberada) || (sobre_a_dica && !suprimida);
        if mantem {
            st.fora_desde = None;
        } else {
            let desde = *st.fora_desde.get_or_insert(agora);
            let faltam = desde + t.fechar_s - agora;
            if faltam <= EPS || suprimida {
                encerrar(&ctx, &mut st, agora);
            } else {
                ctx.request_repaint_after_secs(faltam as f32);
            }
        }
    }
    if st.aberta == Some(id) {
        st.visto_na_passada = passada;
        mostrar(&ctx, id, resp.rect, &conteudo, &p, &mut st);
    }
    ctx.data_mut(|d| d.insert_temp(id_do_estado(), st));
    resp
}

/// O desenho da dica; separado para a cena de captura poder abri-lo sem ponteiro de verdade.
pub(crate) fn desenhar(ui: &mut Ui, c: &ConteudoDica, p: &Paleta) {
    let fonte = ui
        .style()
        .text_styles
        .get(&TextStyle::Body)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(14.0));
    // A largura é a do conteúdo, até o máximo: dica curta não vira uma faixa inteira.
    let maxima = largura_maxima(ui.ctx()).min(ui.available_width().max(120.0));
    let descricao_w = if c.descricao.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout(c.descricao.clone(), fonte.clone(), p.tinta, maxima)
            .size()
            .x
    };
    let titulo_w = {
        let mut f = fonte.clone();
        f.size += 1.0;
        let t = ui
            .painter()
            .layout_job(LayoutJob::simple_singleline(c.titulo.clone(), f, p.tinta));
        // A tinta forte é um pouco mais larga que o corpo.
        let chip_w = if c.atalho.is_empty() {
            0.0
        } else {
            let m = ui.painter().layout_no_wrap(
                c.atalho.clone(),
                FontId::new(11.5, FontFamily::Monospace),
                p.tinta,
            );
            FOLGA_TITULO + m.size().x + 12.0
        };
        t.size().x * 1.1 + chip_w
    };
    let largura = descricao_w.max(titulo_w).clamp(120.0, maxima);
    ui.set_max_width(maxima);
    ui.set_min_width(largura);
    ui.spacing_mut().item_spacing.y = 6.0;

    let corpo = fonte.size;
    ui.horizontal(|ui| {
        // A família não tem peso negrito: o título se destaca pela tinta forte e por um ponto a mais.
        ui.label(
            RichText::new(&c.titulo)
                .strong()
                .size(corpo + 1.0)
                .color(p.tinta),
        );
        if !c.atalho.is_empty() {
            ui.add_space(FOLGA_TITULO);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                chip(ui, &c.atalho, p);
            });
        }
    });
    if !c.descricao.is_empty() {
        ui.add(egui::Label::new(RichText::new(&c.descricao).color(p.tinta)).wrap());
    }
    if let Some((tom, motivo)) = &c.motivo {
        faixa_de_tom(ui, *tom, motivo);
    }
    if !c.keytip.is_empty() {
        let textos = TextosFixos::do_contexto(ui.ctx());
        ui.label(
            RichText::new(texto_do_keytip(&c.keytip, &textos))
                .small()
                .color(p.tinta_suave),
        );
    }
}

/// O chip do atalho: fonte monoespaçada pequena, fundo `superficie_3`, cantos arredondados.
fn chip(ui: &mut Ui, texto: &str, p: &Paleta) {
    Frame::new()
        .fill(p.superficie_3)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(
                RichText::new(texto)
                    .font(FontId::new(11.5, FontFamily::Monospace))
                    .color(p.tinta),
            );
        });
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::acoes::Acao;

    #[test]
    fn conteudo_da_acao_comum() {
        let a = Acao::nova("a", "Novo item")
            .atalho(crate::atalhos::Atalho::ctrl(egui::Key::N))
            .keytip("N");
        let c = ConteudoDica::da_acao(&a);
        assert_eq!(c.titulo, "Novo item");
        assert_eq!(c.atalho, "Ctrl+N");
        assert_eq!(c.keytip, "N");
        assert!(c.motivo.is_none());
    }

    #[test]
    fn motivo_da_desabilitada_e_aviso() {
        let a = Acao::nova("a", "Copiar").desabilitada("Selecione um item");
        let c = ConteudoDica::da_acao(&a);
        assert_eq!(c.motivo, Some((Tom::Aviso, "Selecione um item".into())));
    }

    #[test]
    fn motivo_da_chave_segue_o_estado() {
        let e = Acao::nova("a", "Origem").chave(EstadoChave::Erro("sem rede".into()));
        assert_eq!(
            ConteudoDica::da_acao(&e).motivo,
            Some((Tom::Perigo, "sem rede".into()))
        );
        let w = Acao::nova("a", "Vigia").chave(EstadoChave::Atencao("pausada".into()));
        assert_eq!(
            ConteudoDica::da_acao(&w).motivo,
            Some((Tom::Aviso, "pausada".into()))
        );
        let l = Acao::nova("a", "Vigia").chave(EstadoChave::Ligada);
        assert!(ConteudoDica::da_acao(&l).motivo.is_none());
    }

    #[test]
    fn dica_do_grupo_recolhido_e_o_keytip() {
        let c = ConteudoDica::do_grupo("Exibição", &TextosFixos::default());
        assert_eq!(
            (c.titulo.as_str(), c.descricao.as_str()),
            ("Exibição", "Abre o grupo")
        );
        assert_eq!(
            texto_do_keytip("DS", &TextosFixos::default()),
            "Alt, depois DS"
        );
    }
}
