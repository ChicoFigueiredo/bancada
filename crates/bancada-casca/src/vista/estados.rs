//! O desenho dos estados de uma Ação: a alternância legível (fundo e borda de destaque, ✓ e
//! ícone na cor de destaque), a Chave (interruptor) e o botão dividido (principal + seta).
//! O que é `botao_acao` só chama daqui; o layout dos botões comuns segue em `vista.rs`.
//!
//! Os botões Grande e Pequeno de Chave, dividida e alternância passam por [`botao`], com layout
//! próprio mas as mesmas medidas do botão comum. Marcas (✓, chevron, "!") são linhas no
//! `Painter`, nunca caracteres de fonte.

use super::sentido;
use crate::acoes::{Acao, EstadoChave, TipoAcao};
use crate::app::Tom;
use crate::pedidos::{self, Pedido};
use crate::tema::{Medidas, Paleta, TemaAtivo};
use egui::{
    Color32, CornerRadius, FontId, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2,
    vec2,
};

/// Tamanhos que o layout comum já calculou.
pub(crate) struct Ambiente<'a> {
    pub icone: Option<(&'a str, egui::FontFamily)>,
    pub paleta: &'a Paleta,
    pub medidas: &'a Medidas,
    pub corpo: f32,
    pub pequeno: f32,
    pub alt_linha: f32,
}

/// Esta Ação, neste tamanho, tem desenho próprio aqui?
pub(crate) fn tem_desenho_proprio(acao: &Acao, grande: bool, pequeno: bool) -> bool {
    let especial = acao.tipo == TipoAcao::Chave || acao.e_dividida();
    (grande && especial) || (pequeno && (especial || acao.tipo == TipoAcao::Alternancia))
}

/// Cor do ícone e do rótulo: destaque quando a alternância está ligada.
pub(crate) fn cor_do_conteudo(acao: &Acao, base: Color32, p: &Paleta) -> Color32 {
    if acao.tipo == TipoAcao::Alternancia && acao.marcada && acao.esta_habilitada() {
        p.destaque_tinta
    } else {
        base
    }
}

/// Fundo e borda da alternância ligada (visíveis nos quatro temas). Devolve `true` se pintou.
pub(crate) fn pintar_ligada(
    ui: &Ui,
    resp: &Response,
    rect: Rect,
    canto: CornerRadius,
    habilitada: bool,
    p: &Paleta,
) -> bool {
    let (fundo, borda) = if !habilitada {
        (p.superficie_3, p.borda_forte)
    } else {
        let t = if resp.is_pointer_button_down_on() {
            0.4
        } else if resp.hovered() {
            0.3
        } else {
            0.2
        };
        (p.destaque_sutil.lerp_to_gamma(p.destaque, t), p.destaque)
    };
    ui.painter().rect_filled(rect, canto, fundo);
    ui.painter()
        .rect_stroke(rect, canto, Stroke::new(1.5, borda), StrokeKind::Inside);
    foco(ui, resp, rect, canto, p);
    true
}

fn foco(ui: &Ui, resp: &Response, rect: Rect, canto: CornerRadius, p: &Paleta) {
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.0),
            canto,
            Stroke::new(2.0, p.anel_de_foco),
            StrokeKind::Outside,
        );
    }
}

fn fundo_neutro(ui: &Ui, resp: &Response, rect: Rect, canto: CornerRadius, p: &Paleta, hab: bool) {
    let fundo = if !hab {
        Color32::TRANSPARENT
    } else if resp.is_pointer_button_down_on() {
        p.superficie_4
    } else if resp.hovered() {
        p.superficie_3
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, canto, fundo);
    foco(ui, resp, rect, canto, p);
}

/// Marca ✓ por linhas, centrada em `c`.
pub(crate) fn marca_de_selecao(painter: &Painter, c: egui::Pos2, cor: Color32) {
    let tracos = Stroke::new(1.8, cor);
    painter.line_segment([c + vec2(-3.5, 0.5), c + vec2(-1.0, 3.0)], tracos);
    painter.line_segment([c + vec2(-1.0, 3.0), c + vec2(4.0, -3.0)], tracos);
}

/// Chevron para baixo por linhas, centrado em `c`.
pub(crate) fn chevron(painter: &Painter, c: egui::Pos2, cor: Color32) {
    let tracos = Stroke::new(1.6, cor);
    painter.line_segment([c + vec2(-3.5, -1.5), c + vec2(0.0, 2.0)], tracos);
    painter.line_segment([c + vec2(0.0, 2.0), c + vec2(3.5, -1.5)], tracos);
}

fn tom_do_estado(e: &EstadoChave) -> Option<Tom> {
    match e {
        EstadoChave::Ligada => Some(Tom::Sucesso),
        EstadoChave::Atencao(_) => Some(Tom::Aviso),
        EstadoChave::Erro(_) => Some(Tom::Perigo),
        _ => None,
    }
}

/// Desenha o interruptor (trilho arredondado e bolinha) dentro de `rect`.
pub(crate) fn interruptor(ui: &Ui, rect: Rect, estado: &EstadoChave, habilitada: bool, p: &Paleta) {
    let painter = ui.painter();
    let raio = rect.height() / 2.0;
    let canto = CornerRadius::same(raio as u8);
    let esmaece = |c: Color32| {
        if habilitada {
            c
        } else {
            c.gamma_multiply(0.45)
        }
    };
    let trilho = match tom_do_estado(estado) {
        Some(tom) => TemaAtivo::cor_do_tom(ui.ctx(), tom).texto,
        None => p.superficie_4,
    };
    let neutro = tom_do_estado(estado).is_none();
    painter.rect_filled(rect, canto, esmaece(trilho));
    if neutro {
        painter.rect_stroke(
            rect,
            canto,
            Stroke::new(1.0, esmaece(p.borda_forte)),
            StrokeKind::Inside,
        );
    }
    let r = raio - 2.0;
    let direita = matches!(estado, EstadoChave::Ligada | EstadoChave::Atencao(_));
    let x = match estado {
        EstadoChave::Mudando => rect.center().x,
        _ if direita => rect.right() - raio,
        _ => rect.left() + raio,
    };
    let c = pos2(x, rect.center().y);
    if *estado == EstadoChave::Mudando {
        // Anel girando: só aqui se pede repaint contínuo.
        let t = ui.input(|i| i.time) as f32;
        ui.ctx().request_repaint();
        let cor = esmaece(p.destaque);
        let a0 = t * 6.0;
        let pontos: Vec<_> = (0..=14)
            .map(|i| {
                let a = a0 + i as f32 * 0.32;
                c + vec2(a.cos(), a.sin()) * r
            })
            .collect();
        painter.add(egui::Shape::line(pontos, Stroke::new(1.8, cor)));
        return;
    }
    let bolinha = esmaece(if neutro {
        p.tinta_suave
    } else {
        Color32::WHITE
    });
    painter.circle_filled(c, r, bolinha);
    if matches!(estado, EstadoChave::Erro(_)) {
        // Marca de alerta (!) por linhas.
        let cor = esmaece(trilho);
        let s = Stroke::new(1.5, cor);
        painter.line_segment([c + vec2(0.0, -r * 0.55), c + vec2(0.0, r * 0.1)], s);
        painter.circle_filled(c + vec2(0.0, r * 0.52), 0.9, cor);
    }
}

fn texto_a11y(acao: &Acao) -> String {
    if acao.tipo == TipoAcao::Chave
        && !matches!(
            acao.estado_chave,
            EstadoChave::Ligada | EstadoChave::Desligada
        )
    {
        match acao.estado_chave.motivo() {
            Some(m) => format!("{} ({}: {m})", acao.rotulo, acao.estado_chave.texto()),
            None => format!("{} ({})", acao.rotulo, acao.estado_chave.texto()),
        }
    } else {
        acao.rotulo.clone()
    }
}

/// `WidgetInfo` da Ação: caixa de seleção para alternância e Chave, botão para o resto.
pub(crate) fn informar(resp: &Response, acao: &Acao, habilitada: bool) {
    match acao.tipo {
        TipoAcao::Chave => {
            let ligada = acao.estado_chave.esta_ativa();
            let nome = texto_a11y(acao);
            resp.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::Checkbox, habilitada, ligada, &nome)
            });
        }
        TipoAcao::Alternancia => {
            resp.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::WidgetType::Checkbox,
                    habilitada,
                    acao.marcada,
                    &acao.rotulo,
                )
            });
        }
        TipoAcao::Comando => {
            resp.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, habilitada, &acao.rotulo)
            });
        }
    }
}

/// A dica: numa Chave com motivo, uma faixa do Tom acima da dica normal.
pub(crate) fn dica(resp: Response, acao: &Acao) -> Response {
    let tom = match &acao.estado_chave {
        EstadoChave::Atencao(_) => Tom::Aviso,
        EstadoChave::Erro(_) => Tom::Perigo,
        _ => return resp.on_hover_text(acao.texto_da_dica()),
    };
    if acao.tipo != TipoAcao::Chave {
        return resp.on_hover_text(acao.texto_da_dica());
    }
    let motivo = acao.estado_chave.motivo().unwrap_or_default().to_owned();
    let texto = acao.texto_da_dica();
    resp.on_hover_ui(|ui| {
        crate::tema::faixa_de_tom(ui, tom, &motivo);
        ui.label(&texto);
    })
}

/// Botão Grande ou Pequeno com desenho próprio. Devolve o retângulo todo e a resposta da parte
/// principal (a que executa a Ação e leva o KeyTip).
pub(crate) fn botao(
    ui: &mut Ui,
    acao: &Acao,
    grande: bool,
    amb: &Ambiente<'_>,
) -> (Rect, Response) {
    let hab = acao.esta_habilitada();
    let p = amb.paleta;
    let canto = CornerRadius::same(amb.medidas.raio_m as u8);
    let base = if hab { p.tinta } else { p.tinta_desabilitada };
    let cor = cor_do_conteudo(acao, base, p);
    let painter = ui.painter().clone();
    let familia = amb
        .icone
        .as_ref()
        .map_or(egui::FontFamily::Proportional, |(_, f)| f.clone());
    let tam_icone = if grande {
        amb.medidas.icone_g
    } else {
        amb.medidas.icone_p
    };
    let gi = amb.icone.as_ref().map(|(g, _)| {
        painter.layout_no_wrap((*g).to_owned(), FontId::new(tam_icone, familia), cor)
    });
    let fonte = FontId::proportional(if grande { amb.pequeno } else { amb.corpo - 1.0 });
    let rotulo = painter.layout_no_wrap(acao.rotulo.clone(), fonte, cor);
    let chave = acao.tipo == TipoAcao::Chave;
    let dividida = acao.e_dividida();
    let id_base = ui.id().with(("estados", acao.id.as_str()));
    let (larg_chave, alt_chave) = if grande && gi.is_some() {
        (24.0, 13.0)
    } else if grande {
        (34.0, 18.0)
    } else {
        (24.0, 13.0)
    };
    // Medidas do botão.
    let (largura, altura) = if grande {
        let conteudo = rotulo.size().x + if dividida { 14.0 } else { 0.0 };
        let l = conteudo
            .max(gi.as_ref().map_or(0.0, |g| g.size().x))
            .max(if chave { larg_chave } else { 0.0 })
            .max(44.0)
            + 12.0;
        let base_h = (amb.alt_linha * 3.0).max(64.0);
        let mut h = base_h;
        if chave && gi.is_some() {
            h = h.max(
                3.0 + gi.as_ref().map_or(0.0, |g| g.size().y) + alt_chave + rotulo.size().y + 6.0,
            );
        }
        (l, h)
    } else {
        let marca = if acao.tipo == TipoAcao::Alternancia {
            16.0
        } else {
            0.0
        };
        let sw = if chave { larg_chave + 6.0 } else { 0.0 };
        let ic = gi.as_ref().map_or(0.0, |g| g.size().x + 6.0);
        let seta = if dividida { 18.0 } else { 0.0 };
        (
            rotulo.size().x + ic + marca + sw + seta + 12.0,
            amb.alt_linha,
        )
    };
    let (rect, _) = ui.allocate_exact_size(vec2(largura, altura), Sense::hover());
    // Divisão em parte principal e seta.
    let (principal, seta) = if dividida && grande {
        let fundo_h = 22.0_f32.min(altura * 0.4);
        (
            Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - fundo_h)),
            Some(Rect::from_min_max(
                pos2(rect.left(), rect.bottom() - fundo_h),
                rect.max,
            )),
        )
    } else if dividida {
        (
            Rect::from_min_max(rect.min, pos2(rect.right() - 18.0, rect.bottom())),
            Some(Rect::from_min_max(
                pos2(rect.right() - 18.0, rect.top()),
                rect.max,
            )),
        )
    } else {
        (rect, None)
    };
    let resp = ui.interact(principal, id_base.with("principal"), sentido(hab));
    let resp_seta = seta.map(|r| ui.interact(r, id_base.with("seta"), sentido(hab)));
    // Fundos.
    if acao.tipo == TipoAcao::Alternancia && acao.marcada {
        pintar_ligada(ui, &resp, rect, canto, hab, p);
    } else if dividida {
        let (cp, cs) = if grande {
            (
                CornerRadius {
                    nw: canto.nw,
                    ne: canto.ne,
                    sw: 0,
                    se: 0,
                },
                CornerRadius {
                    nw: 0,
                    ne: 0,
                    sw: canto.sw,
                    se: canto.se,
                },
            )
        } else {
            (
                CornerRadius {
                    nw: canto.nw,
                    sw: canto.sw,
                    ne: 0,
                    se: 0,
                },
                CornerRadius {
                    nw: 0,
                    sw: 0,
                    ne: canto.ne,
                    se: canto.se,
                },
            )
        };
        fundo_neutro(ui, &resp, principal, cp, p, hab);
        if let (Some(r), Some(rs)) = (seta, &resp_seta) {
            fundo_neutro(ui, rs, r, cs, p, hab);
            let linha = Stroke::new(1.0, p.borda);
            if grande {
                painter.line_segment(
                    [
                        r.left_top() + vec2(4.0, 0.0),
                        r.right_top() - vec2(4.0, 0.0),
                    ],
                    linha,
                );
            } else {
                painter.line_segment(
                    [
                        r.left_top() + vec2(0.0, 4.0),
                        r.left_bottom() - vec2(0.0, 4.0),
                    ],
                    linha,
                );
            }
        }
    } else {
        fundo_neutro(ui, &resp, rect, canto, p, hab);
    }
    let sw_rect = |centro: egui::Pos2, l: f32, a: f32| Rect::from_center_size(centro, vec2(l, a));
    if grande {
        let mut y = principal.top() + if chave { 3.0 } else { 5.0 };
        let cx = principal.center().x;
        if let Some(g) = gi {
            let alto = g.size().y;
            painter.galley(pos2(cx - g.size().x / 2.0, y), g, cor);
            y += alto + if chave { 1.0 } else { 2.0 };
        }
        if chave {
            let a = alt_chave;
            if amb.icone.is_none() {
                // No lugar do ícone: centrado na área acima do rótulo.
                y = principal.top() + (principal.height() - rotulo.size().y - a - 4.0) / 2.0;
            }
            interruptor(
                ui,
                sw_rect(pos2(cx, y + a / 2.0), larg_chave, a),
                &acao.estado_chave,
                hab,
                p,
            );
            y += a + 2.0;
        } else if amb.icone.is_none() && !dividida {
            y = rect.center().y - rotulo.size().y / 2.0;
        }
        if dividida {
            let r = seta.unwrap_or(rect);
            let larg = rotulo.size().x + 12.0;
            let x = r.center().x - larg / 2.0;
            let yy = r.center().y - rotulo.size().y / 2.0;
            let alt = rotulo.size().y;
            painter.galley(pos2(x, yy), rotulo, cor);
            chevron(&painter, pos2(x + larg - 3.0, yy + alt / 2.0), cor);
        } else {
            painter.galley(pos2(cx - rotulo.size().x / 2.0, y), rotulo, cor);
        }
    } else {
        let cy = rect.center().y;
        let mut x = rect.left() + 6.0;
        if acao.tipo == TipoAcao::Alternancia {
            if acao.marcada {
                marca_de_selecao(&painter, pos2(x + 5.0, cy), cor);
            }
            x += 16.0;
        }
        if chave {
            interruptor(
                ui,
                sw_rect(pos2(x + larg_chave / 2.0, cy), larg_chave, alt_chave),
                &acao.estado_chave,
                hab,
                p,
            );
            x += larg_chave + 6.0;
        }
        if let Some(g) = gi {
            let larg = g.size().x;
            painter.galley(pos2(x, cy - g.size().y / 2.0), g, cor);
            x += larg + 6.0;
        }
        painter.galley(pos2(x, cy - rotulo.size().y / 2.0), rotulo, cor);
        if let Some(r) = seta {
            chevron(&painter, r.center(), cor);
        }
    }
    // A seta: o próprio widget, com nome e dica.
    if let Some(rs) = resp_seta {
        let nome = format!("Mais opções de {}", acao.rotulo);
        rs.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, hab, &nome));
        let rs = rs.on_hover_text(nome.clone());
        if hab && rs.clicked() {
            pedidos::pedir(ui.ctx(), Pedido::AbrirMenu(acao.id.clone()));
        }
    }
    (rect, resp)
}
