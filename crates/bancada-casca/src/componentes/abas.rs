//! [`abas_de_documento`]: a faixa de abas de documentos (várias Sessões abertas ao mesmo tempo),
//! ao lado de [`crate::vista::abas_de_pagina`], que continua para as abas fixas de uma página.
//!
//! O app é dono do estado (a lista e a aba ativa); o componente guarda só a **rolagem** da faixa
//! e a geometria do último quadro ([`geometria_das_abas`], para testes e capturas). Ele desenha e
//! devolve o [`EventoDeAbas`] pedido; quem decide o que fazer com ele (inclusive perguntar antes
//! de fechar uma aba alterada) é o app.
//!
//! Teclado, enquanto a faixa está na tela: `Ctrl+Tab` e `Ctrl+Shift+Tab` percorrem as abas em
//! ordem circular, `Ctrl+W` (`Cmd+W` no macOS) pede para fechar a ativa. O clique do meio fecha a
//! aba clicada; arrastar uma aba para outra posição pede [`EventoDeAbas::Mover`].

use super::{ALTURA_COMPACTA, ALTURA_PADRAO, GRADE, Tinta};
use crate::app::Tom;
use crate::icones::FamiliaDeIcones;
use crate::tema::TemaAtivo;
use crate::vista::glifos::Glifo;
use egui::{
    Align2, Color32, Context, CursorIcon, FontId, Id, Key, Modifiers, Pos2, Rect, Response,
    ScrollArea, Sense, Stroke, Ui, WidgetInfo, WidgetType, pos2, vec2,
};

/// Largura mínima de uma aba, em pontos.
pub const LARGURA_MINIMA: f32 = 96.0;
/// Largura máxima de uma aba, em pontos (nomes mais longos ficam com reticências).
pub const LARGURA_MAXIMA: f32 = 220.0;

/// Uma aba de documento.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbaDeDocumento {
    /// Identidade estável (não muda ao renomear nem ao mover a aba).
    pub id: String,
    /// Nome mostrado.
    pub rotulo: String,
    /// Nome de um ícone do conjunto-base da casca (vazio = sem ícone).
    pub icone: String,
    /// Há alterações não salvas: a aba mostra a bolinha no lugar do `×` (o `×` volta com o
    /// ponteiro ou o foco por cima).
    pub alterado: bool,
    /// O documento está calculando: a aba mostra o indicador de ocupado.
    pub ocupado: bool,
    /// Dica ao pairar (por exemplo o caminho do arquivo); vazia usa o rótulo.
    pub dica: String,
}

impl AbaDeDocumento {
    /// Aba com `id` e `rotulo`, sem ícone, dica nem marcas.
    pub fn nova(id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            icone: String::new(),
            alterado: false,
            ocupado: false,
            dica: String::new(),
        }
    }

    /// Define o ícone (nome do conjunto-base).
    #[must_use]
    pub fn icone(mut self, icone: impl Into<String>) -> Self {
        self.icone = icone.into();
        self
    }

    /// Marca (ou desmarca) as alterações não salvas.
    #[must_use]
    pub fn alterado(mut self, alterado: bool) -> Self {
        self.alterado = alterado;
        self
    }

    /// Marca (ou desmarca) o documento como ocupado.
    #[must_use]
    pub fn ocupado(mut self, ocupado: bool) -> Self {
        self.ocupado = ocupado;
        self
    }

    /// Define a dica.
    #[must_use]
    pub fn dica(mut self, dica: impl Into<String>) -> Self {
        self.dica = dica.into();
        self
    }
}

/// O que o usuário pediu na faixa de abas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDeAbas {
    /// Tornar a aba ativa (clique, `Ctrl+Tab` ou `Ctrl+Shift+Tab`).
    Ativar(String),
    /// Fechar a aba (`×`, clique do meio ou `Ctrl+W`, que fecha a ativa). O app decide se
    /// pergunta antes.
    Fechar(String),
    /// Abrir uma aba nova (`+`).
    Nova,
    /// Mover a aba `id` para a posição `para` (base 0, na lista **depois** de tirá-la de onde
    /// estava): `lista.remove(de)` e `lista.insert(para, aba)`.
    Mover {
        /// Aba arrastada.
        id: String,
        /// Posição de destino.
        para: usize,
    },
}

/// Onde cada aba ficou no último quadro.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GeometriaDasAbas {
    /// `(id, retângulo da aba, retângulo do botão de fechar)`, na ordem da lista.
    pub abas: Vec<(String, Rect, Rect)>,
    /// O botão `+`.
    pub mais: Option<Rect>,
}

fn id_da_geometria() -> Id {
    Id::new("bancada-abas-de-documento.geometria")
}

/// A geometria desenhada no último quadro por [`abas_de_documento`] (vazia se nunca desenhou).
pub fn geometria_das_abas(ctx: &Context) -> GeometriaDasAbas {
    ctx.data(|d| d.get_temp::<GeometriaDasAbas>(id_da_geometria()))
        .unwrap_or_default()
}

/// A aba vizinha de `ativa` (`passo` = +1 ou -1), em ordem circular. `None` com menos de duas
/// abas ou se `ativa` não está na lista.
pub fn vizinha(abas: &[AbaDeDocumento], ativa: &str, passo: isize) -> Option<String> {
    if abas.len() < 2 {
        return None;
    }
    let i = abas.iter().position(|a| a.id == ativa)? as isize;
    let n = abas.len() as isize;
    let j = (i + passo).rem_euclid(n) as usize;
    Some(abas[j].id.clone())
}

/// Lê os atalhos de teclado da faixa e consome as teclas usadas. `Ctrl+Shift+Tab` vem antes de
/// `Ctrl+Tab` (o egui ignora o `Shift` a mais ao casar).
fn evento_do_teclado(ui: &Ui, abas: &[AbaDeDocumento], ativa: &str) -> Option<EventoDeAbas> {
    if !ui.is_enabled() || abas.is_empty() {
        return None;
    }
    let (anterior, proxima, fechar) = ui.input_mut(|i| {
        (
            i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Tab),
            i.consume_key(Modifiers::CTRL, Key::Tab),
            i.consume_key(Modifiers::COMMAND, Key::W),
        )
    });
    if anterior {
        return vizinha(abas, ativa, -1).map(EventoDeAbas::Ativar);
    }
    if proxima {
        return vizinha(abas, ativa, 1).map(EventoDeAbas::Ativar);
    }
    if fechar && abas.iter().any(|a| a.id == ativa) {
        return Some(EventoDeAbas::Fechar(ativa.to_owned()));
    }
    None
}

/// Desenha a faixa de abas de documentos e devolve o evento pedido, se houve (no máximo um por
/// quadro). `ativa` é o `id` da aba ativa. Sem ícones (veja [`abas_de_documento_com_icones`]).
pub fn abas_de_documento(
    ui: &mut Ui,
    abas: &[AbaDeDocumento],
    ativa: &str,
) -> Option<EventoDeAbas> {
    abas_de_documento_com_icones(ui, abas, ativa, &FamiliaDeIcones::sem_fonte())
}

/// Como [`abas_de_documento`], com os ícones das abas resolvidos em `icones` (a família do app
/// ou o conjunto-base da casca, `FamiliaDeIcones::base()`). Um nome que a família não tem, ou
/// uma família cuja fonte ainda não foi instalada no `Context`, fica sem ícone.
pub fn abas_de_documento_com_icones(
    ui: &mut Ui,
    abas: &[AbaDeDocumento],
    ativa: &str,
    icones: &FamiliaDeIcones,
) -> Option<EventoDeAbas> {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let ctx = ui.ctx().clone();
        let t = Tinta::do_contexto(&ctx);
        let icones_prontos = icones.pronta(&ctx);
        let mut evento = evento_do_teclado(ui, abas, ativa);
        let mut geometria = GeometriaDasAbas::default();
        let ativa_anterior: Option<String> =
            ctx.data(|d| d.get_temp(id_da_geometria().with("ativa")));
        let mudou_a_ativa = ativa_anterior.as_deref() != Some(ativa);
        ctx.data_mut(|d| d.insert_temp(id_da_geometria().with("ativa"), ativa.to_owned()));
        if abas.iter().any(|a| a.ocupado) {
            ctx.request_repaint_after(std::time::Duration::from_millis(60));
        }
        let tempo = ctx.input(|i| i.time);

        let faixa = ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            // O `+` fica fora da rolagem, sempre visível, logo depois das abas.
            let reserva = ALTURA_PADRAO + GRADE;
            let rolagem = ScrollArea::horizontal()
                .id_salt("bancada-abas-de-documento")
                .auto_shrink([true, false])
                .max_width((ui.available_width() - reserva).max(LARGURA_MINIMA))
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
                    ui.horizontal(|ui| {
                        let mut arrastada: Option<(usize, Response)> = None;
                        for (i, aba) in abas.iter().enumerate() {
                            let e = desenhar_aba(
                                ui,
                                aba,
                                aba.id == ativa,
                                mudou_a_ativa,
                                &t,
                                (icones, icones_prontos),
                                tempo,
                                &mut geometria,
                            );
                            if let Some(e) = e.evento {
                                evento = evento.take().or(Some(e));
                            }
                            if let Some(r) = e.arrasto {
                                arrastada = Some((i, r));
                            }
                        }
                        arrastada
                    })
                    .inner
                });
            if let Some((i, resp)) = rolagem.inner {
                // Soltou uma aba: o destino é a aba sob o ponteiro.
                if resp.drag_stopped()
                    && let Some(p) = ui.input(|inp| inp.pointer.interact_pos())
                    && let Some(para) = destino_da_soltura(&geometria.abas, p.x)
                    && para != i
                    && evento.is_none()
                {
                    evento = Some(EventoDeAbas::Mover {
                        id: abas[i].id.clone(),
                        para,
                    });
                }
            }
            geometria.mais = Some(botao_mais(ui, &t, &mut evento));
        });
        // Linha de base da faixa, sob as abas.
        let r = faixa.response.rect;
        ui.painter()
            .hline(r.x_range(), r.bottom(), Stroke::new(1.0, t.borda));
        ctx.data_mut(|d| d.insert_temp(id_da_geometria(), geometria));
        evento
    })
}

/// Posição que a aba solta em `x` deve ocupar: o índice da aba cujo retângulo contém `x` (antes
/// da primeira ou depois da última, a ponta mais próxima).
fn destino_da_soltura(abas: &[(String, Rect, Rect)], x: f32) -> Option<usize> {
    let primeira = abas.first()?;
    let ultima = abas.last()?;
    if x <= primeira.1.left() {
        return Some(0);
    }
    if x >= ultima.1.right() {
        return Some(abas.len() - 1);
    }
    abas.iter()
        .position(|(_, r, _)| r.x_range().contains(x))
        .or(Some(abas.len() - 1))
}

struct SaidaDaAba {
    evento: Option<EventoDeAbas>,
    arrasto: Option<Response>,
}

#[allow(clippy::too_many_arguments)]
fn desenhar_aba(
    ui: &mut Ui,
    aba: &AbaDeDocumento,
    ativa: bool,
    rolar_para_ela: bool,
    t: &Tinta,
    (icones, icones_prontos): (&FamiliaDeIcones, bool),
    tempo: f64,
    geometria: &mut GeometriaDasAbas,
) -> SaidaDaAba {
    const LADO_FECHAR: f32 = 18.0;
    let cor_texto = if ativa { t.destaque } else { t.normal };
    let fonte = FontId::proportional(13.5);
    let icone = (icones_prontos && !aba.icone.is_empty())
        .then(|| icones.glifo_e_familia(&aba.icone))
        .flatten();
    let largura_icone = if icone.is_some() || aba.ocupado {
        16.0 + GRADE
    } else {
        0.0
    };
    // O texto cabe entre o ícone e o botão de fechar; acima do máximo, reticências.
    let maximo_texto = LARGURA_MAXIMA - 2.0 * GRADE * 2.0 - largura_icone - LADO_FECHAR - GRADE;
    let mut job =
        egui::text::LayoutJob::simple(aba.rotulo.clone(), fonte, cor_texto, maximo_texto.max(24.0));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let galley = ui.painter().layout_job(job);
    let largura = (2.0 * GRADE * 2.0 + largura_icone + galley.size().x + GRADE + LADO_FECHAR)
        .clamp(LARGURA_MINIMA, LARGURA_MAXIMA);
    let (rect, resp) =
        ui.allocate_exact_size(vec2(largura, ALTURA_PADRAO), Sense::click_and_drag());
    resp.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, ativa, &aba.rotulo));
    let dica = if aba.dica.is_empty() {
        aba.rotulo.clone()
    } else {
        aba.dica.clone()
    };
    let resp = resp.on_hover_text(dica);
    if ativa && rolar_para_ela {
        ui.scroll_to_rect(rect, None);
    }
    let fechar_rect = Rect::from_center_size(
        pos2(
            rect.right() - 2.0 * GRADE - LADO_FECHAR / 2.0,
            rect.center().y,
        ),
        vec2(LADO_FECHAR, LADO_FECHAR),
    );
    let ponteiro = ui.input(|i| i.pointer.hover_pos());
    let sobre_fechar = ponteiro.is_some_and(|p| fechar_rect.contains(p)) && resp.hovered();
    let mostra_fechar = ativa || resp.hovered() || resp.has_focus();
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        if ativa {
            p.rect_filled(
                rect,
                egui::CornerRadius {
                    nw: t.raio_m,
                    ne: t.raio_m,
                    sw: 0,
                    se: 0,
                },
                t.destaque_sutil,
            );
            p.rect_filled(
                Rect::from_min_max(
                    pos2(rect.left() + GRADE, rect.bottom() - 2.0),
                    pos2(rect.right() - GRADE, rect.bottom()),
                ),
                egui::CornerRadius::same(1),
                t.acento,
            );
        } else if resp.hovered() {
            p.rect_filled(rect, t.raio_m, t.superficie_3);
        }
        let mut x = rect.left() + 2.0 * GRADE;
        if aba.ocupado {
            indicador_de_ocupado(p, pos2(x + 8.0, rect.center().y), cor_texto, tempo);
            x += largura_icone;
        } else if let Some((g, fam)) = icone {
            p.text(
                pos2(x + 8.0, rect.center().y),
                Align2::CENTER_CENTER,
                g,
                FontId::new(16.0, fam),
                cor_texto,
            );
            x += largura_icone;
        }
        p.galley(
            pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            cor_texto,
        );
        // Bolinha de alterado no lugar do `×`; o `×` volta com o ponteiro ou o foco.
        if aba.alterado && !(resp.hovered() || resp.has_focus()) {
            p.circle_filled(fechar_rect.center(), 4.0, t.acento);
        } else if mostra_fechar {
            if sobre_fechar {
                p.rect_filled(fechar_rect, t.raio_m, t.superficie_4);
            }
            Glifo::Fechar.pintar(
                p,
                Rect::from_center_size(fechar_rect.center(), vec2(8.0, 8.0)),
                if sobre_fechar { t.normal } else { t.suave },
            );
        }
        if resp.has_focus() {
            p.rect_stroke(
                rect,
                t.raio_m,
                Stroke::new(2.0, t.foco),
                egui::StrokeKind::Inside,
            );
        }
    }
    geometria.abas.push((aba.id.clone(), rect, fechar_rect));
    let mut evento = None;
    if resp.clicked() {
        let no_fechar = resp
            .interact_pointer_pos()
            .is_some_and(|p| fechar_rect.contains(p));
        evento = Some(if no_fechar {
            EventoDeAbas::Fechar(aba.id.clone())
        } else if ativa {
            return SaidaDaAba {
                evento: None,
                arrasto: None,
            };
        } else {
            EventoDeAbas::Ativar(aba.id.clone())
        });
    } else if resp.middle_clicked() {
        evento = Some(EventoDeAbas::Fechar(aba.id.clone()));
    }
    if resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    }
    let arrasto = (resp.dragged() || resp.drag_stopped()).then_some(resp);
    SaidaDaAba { evento, arrasto }
}

/// O `+` que abre uma aba nova.
fn botao_mais(ui: &mut Ui, t: &Tinta, evento: &mut Option<EventoDeAbas>) -> Rect {
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ALTURA_COMPACTA, ALTURA_COMPACTA), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, "+"));
    if ui.is_rect_visible(rect) {
        if resp.hovered() {
            ui.painter().rect_filled(rect, t.raio_m, t.superficie_3);
        }
        Glifo::Mais.pintar(
            ui.painter(),
            Rect::from_center_size(rect.center(), vec2(12.0, 12.0)),
            if resp.hovered() { t.normal } else { t.suave },
        );
        if resp.has_focus() {
            ui.painter().rect_stroke(
                rect,
                t.raio_m,
                Stroke::new(2.0, t.foco),
                egui::StrokeKind::Inside,
            );
        }
    }
    if resp.clicked() && evento.is_none() {
        *evento = Some(EventoDeAbas::Nova);
    }
    rect
}

/// Arco que gira: o indicador de ocupado.
fn indicador_de_ocupado(p: &egui::Painter, centro: Pos2, cor: Color32, tempo: f64) {
    let inicio = (tempo * 4.0) as f32 % std::f32::consts::TAU;
    let pontos: Vec<Pos2> = (0..=10)
        .map(|k| {
            let a = inicio + std::f32::consts::PI * 1.5 * (k as f32 / 10.0);
            centro + vec2(a.cos(), a.sin()) * 6.0
        })
        .collect();
    p.add(egui::Shape::line(pontos, Stroke::new(1.6, cor)));
}

/// Cor do ponto de alterado (o Tom de aviso do Tema), para quem desenha a marca fora da faixa.
pub fn cor_do_alterado(ctx: &Context) -> Color32 {
    TemaAtivo::cor_do_tom(ctx, Tom::Aviso).texto
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::componentes::testes::{arrastar, clicar, executar, quadro};
    use egui::{Event, PointerButton};

    fn lista() -> Vec<AbaDeDocumento> {
        vec![
            AbaDeDocumento::nova("a", "Sem título 1"),
            AbaDeDocumento::nova("b", "Aula 3.ipynb").alterado(true),
            AbaDeDocumento::nova("c", "Integrais").ocupado(true),
        ]
    }

    fn desenha(ctx: &Context, abas: &[AbaDeDocumento], ativa: &str) -> Vec<EventoDeAbas> {
        let mut eventos = Vec::new();
        executar(ctx, |ui| {
            eventos.extend(abas_de_documento(ui, abas, ativa));
        });
        eventos
    }

    fn tecla_com(
        ctx: &Context,
        key: Key,
        modifiers: Modifiers,
        abas: &[AbaDeDocumento],
        ativa: &str,
    ) -> Vec<EventoDeAbas> {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers,
        };
        let mut saida = Vec::new();
        for pressed in [true, false] {
            quadro(ctx, vec![ev(pressed)], &mut |ui| {
                saida.extend(abas_de_documento(ui, abas, ativa));
            });
        }
        saida
    }

    fn rects(ctx: &Context) -> GeometriaDasAbas {
        geometria_das_abas(ctx)
    }

    #[test]
    fn desenha_as_abas_e_o_mais_sem_eventos() {
        let ctx = Context::default();
        let abas = lista();
        assert!(desenha(&ctx, &abas, "a").is_empty());
        let g = rects(&ctx);
        assert_eq!(g.abas.len(), 3);
        assert!(g.mais.is_some());
        for (_, r, _) in &g.abas {
            assert!(r.width() >= LARGURA_MINIMA && r.width() <= LARGURA_MAXIMA);
            assert!((r.height() - ALTURA_PADRAO).abs() < 0.5);
        }
        // Em ordem, da esquerda para a direita, sem sobrepor.
        assert!(g.abas[0].1.right() <= g.abas[1].1.left());
        assert!(g.abas[1].1.right() <= g.abas[2].1.left());
    }

    #[test]
    fn clicar_numa_aba_inativa_ativa_e_na_ativa_nao_faz_nada() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "a");
        let g = rects(&ctx);
        let centro_b = g.abas[1].1.left_center() + vec2(24.0, 0.0);
        let mut eventos = Vec::new();
        clicar(&ctx, centro_b, |ui| {
            eventos.extend(abas_de_documento(ui, &abas, "a"));
        });
        assert_eq!(eventos, vec![EventoDeAbas::Ativar("b".into())]);
        let centro_a = g.abas[0].1.left_center() + vec2(24.0, 0.0);
        let mut eventos = Vec::new();
        clicar(&ctx, centro_a, |ui| {
            eventos.extend(abas_de_documento(ui, &abas, "a"));
        });
        assert!(eventos.is_empty());
    }

    #[test]
    fn o_x_fecha_e_o_mais_cria() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "a");
        let g = rects(&ctx);
        let mut eventos = Vec::new();
        clicar(&ctx, g.abas[2].2.center(), |ui| {
            eventos.extend(abas_de_documento(ui, &abas, "a"));
        });
        assert_eq!(eventos, vec![EventoDeAbas::Fechar("c".into())]);
        let mut eventos = Vec::new();
        clicar(&ctx, g.mais.unwrap().center(), |ui| {
            eventos.extend(abas_de_documento(ui, &abas, "a"));
        });
        assert_eq!(eventos, vec![EventoDeAbas::Nova]);
    }

    #[test]
    fn clique_do_meio_fecha_a_aba_clicada() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "a");
        let g = rects(&ctx);
        let pos = g.abas[1].1.left_center() + vec2(24.0, 0.0);
        let botao = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Middle,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut eventos = Vec::new();
        for ev in [Event::PointerMoved(pos), botao(true), botao(false)] {
            quadro(&ctx, vec![ev], &mut |ui| {
                eventos.extend(abas_de_documento(ui, &abas, "a"));
            });
        }
        assert_eq!(eventos, vec![EventoDeAbas::Fechar("b".into())]);
    }

    #[test]
    fn ctrl_tab_percorre_em_ordem_circular() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "a");
        let ev = tecla_com(&ctx, Key::Tab, Modifiers::CTRL, &abas, "a");
        assert_eq!(ev, vec![EventoDeAbas::Ativar("b".into())]);
        let ev = tecla_com(&ctx, Key::Tab, Modifiers::CTRL, &abas, "c");
        assert_eq!(
            ev,
            vec![EventoDeAbas::Ativar("a".into())],
            "volta ao início"
        );
    }

    #[test]
    fn ctrl_shift_tab_volta_e_circula() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "a");
        let m = Modifiers::CTRL | Modifiers::SHIFT;
        assert_eq!(
            tecla_com(&ctx, Key::Tab, m, &abas, "a"),
            vec![EventoDeAbas::Ativar("c".into())]
        );
        assert_eq!(
            tecla_com(&ctx, Key::Tab, m, &abas, "c"),
            vec![EventoDeAbas::Ativar("b".into())]
        );
    }

    #[test]
    fn ctrl_w_pede_para_fechar_a_ativa() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "b");
        let ev = tecla_com(&ctx, Key::W, Modifiers::COMMAND, &abas, "b");
        assert_eq!(ev, vec![EventoDeAbas::Fechar("b".into())]);
    }

    #[test]
    fn com_uma_so_aba_ctrl_tab_nao_faz_nada() {
        let ctx = Context::default();
        let abas = vec![AbaDeDocumento::nova("a", "Único")];
        desenha(&ctx, &abas, "a");
        assert!(tecla_com(&ctx, Key::Tab, Modifiers::CTRL, &abas, "a").is_empty());
        assert_eq!(vizinha(&abas, "a", 1), None);
    }

    #[test]
    fn arrastar_uma_aba_para_outra_posicao_pede_mover() {
        let ctx = Context::default();
        let abas = lista();
        desenha(&ctx, &abas, "a");
        let g = rects(&ctx);
        let de = g.abas[0].1.left_center() + vec2(30.0, 0.0);
        let para = g.abas[2].1.center();
        let mut eventos = Vec::new();
        arrastar(&ctx, de, para, |ui| {
            eventos.extend(abas_de_documento(ui, &abas, "a"));
        });
        assert_eq!(
            eventos,
            vec![EventoDeAbas::Mover {
                id: "a".into(),
                para: 2
            }]
        );
    }

    #[test]
    fn destino_da_soltura_nas_pontas() {
        let r = |a: f32, b: f32| Rect::from_min_max(pos2(a, 0.0), pos2(b, 30.0));
        let abas = vec![
            ("a".to_owned(), r(10.0, 100.0), r(0.0, 0.0)),
            ("b".to_owned(), r(102.0, 200.0), r(0.0, 0.0)),
        ];
        assert_eq!(destino_da_soltura(&abas, -5.0), Some(0));
        assert_eq!(destino_da_soltura(&abas, 150.0), Some(1));
        assert_eq!(destino_da_soltura(&abas, 900.0), Some(1));
        assert_eq!(destino_da_soltura(&[], 1.0), None);
    }

    #[test]
    fn nome_longo_fica_dentro_da_largura_maxima() {
        let ctx = Context::default();
        let abas = vec![AbaDeDocumento::nova(
            "a",
            "Um nome de documento absurdamente comprido que não cabe numa aba só",
        )];
        desenha(&ctx, &abas, "a");
        let g = rects(&ctx);
        assert!(g.abas[0].1.width() <= LARGURA_MAXIMA + 0.5);
    }

    #[test]
    fn muitas_abas_rolam_sem_empurrar_o_mais_para_fora() {
        let ctx = Context::default();
        let abas: Vec<_> = (0..30)
            .map(|i| AbaDeDocumento::nova(format!("d{i}"), format!("Documento {i}")))
            .collect();
        desenha(&ctx, &abas, "d0");
        let g = rects(&ctx);
        let mais = g.mais.unwrap();
        assert!(mais.right() <= 800.5, "o + fica na janela: {mais:?}");
    }
}
