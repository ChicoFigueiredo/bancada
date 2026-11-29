//! O desenho dos estados de uma Ação: a alternância legível (fundo e borda de destaque, ✓ e
//! ícone na cor de destaque), a Chave (interruptor) e o botão dividido (principal + seta).
//! O que é `botao_acao` só chama daqui; o layout dos botões comuns segue em `vista.rs`.
//!
//! Os botões Grande e Pequeno de Chave, dividida e alternância passam por [`botao`], com layout
//! próprio mas as mesmas medidas do botão comum. Marcas (✓, chevron, "!") são linhas no
//! `Painter`, nunca caracteres de fonte.

use super::{
    IconeMedido, RotuloGrande, Visual, altura_do_grande, glifos, lado_da_seta, medir_icone,
    pintar_grande, pintar_seta, posicoes_do_grande, sentido,
};
use crate::acoes::{Acao, EstadoChave, TipoAcao};
use crate::app::Tom;
use crate::icones::FamiliaDeIcones;
use crate::pedidos::{self, Pedido};
use crate::tema::{Medidas, Paleta, TemaAtivo};
use egui::{
    Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2,
};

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

/// Largura e altura do interruptor no botão Grande (dentro da célula do ícone) e no Médio.
const CHAVE_GRANDE: egui::Vec2 = vec2(30.0, 16.0);
const CHAVE_MEDIA: egui::Vec2 = vec2(24.0, 13.0);
/// Largura da seta do botão dividido no Médio.
const SETA_DIVIDIDA: f32 = 18.0;

/// O botão com desenho próprio, já medido. Usa as mesmas medidas do botão comum: o rótulo de 2
/// linhas, as alturas de ícone e a altura do Grande vêm de `vista`, para que Chaves, divididas e
/// Grandes comuns vizinhos fiquem alinhados.
pub(crate) enum Medido {
    Grande {
        icone: Option<IconeMedido>,
        rotulo: RotuloGrande,
        tam: egui::Vec2,
    },
    Medio {
        icone: Option<IconeMedido>,
        rotulo: std::sync::Arc<egui::Galley>,
        tam: egui::Vec2,
    },
}

impl Medido {
    pub(crate) fn tam(&self) -> egui::Vec2 {
        match self {
            Medido::Grande { tam, .. } | Medido::Medio { tam, .. } => *tam,
        }
    }
}

/// Mede o botão com desenho próprio (Chave, dividida, alternância Média).
pub(crate) fn medir(
    ui: &Ui,
    acao: &Acao,
    grande: bool,
    icones: &FamiliaDeIcones,
    medidas: &Medidas,
    cor: Color32,
) -> Medido {
    let corpo = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .map_or(14.0, |f| f.size);
    let pequeno = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Small)
        .map_or(12.0, |f| f.size);
    let painter = ui.painter();
    let chave = acao.tipo == TipoAcao::Chave;
    if grande {
        let rotulo = RotuloGrande::medir(painter, &acao.rotulo, pequeno, cor, acao.e_dividida());
        // A Chave põe o interruptor na célula do ícone.
        let icone = if chave {
            None
        } else {
            medir_icone(painter, icones, &acao.icone, medidas.icone_g, cor)
        };
        let largura = rotulo
            .largura()
            .max(icone.as_ref().map_or(0.0, |i| i.tam().x))
            .max(if chave { CHAVE_GRANDE.x } else { 0.0 })
            .max(super::GRANDE_LARGURA_MIN)
            + 12.0;
        let altura = altura_do_grande(medidas, rotulo.altura_linha);
        Medido::Grande {
            icone,
            rotulo,
            tam: vec2(largura, altura),
        }
    } else {
        let alt_linha = (medidas.altura_controle * 0.75).max(22.0);
        let rotulo =
            painter.layout_no_wrap(acao.rotulo.clone(), FontId::proportional(corpo - 1.0), cor);
        let icone = medir_icone(painter, icones, &acao.icone, medidas.icone_p, cor);
        let marca = if acao.tipo == TipoAcao::Alternancia {
            16.0
        } else {
            0.0
        };
        let sw = if chave { CHAVE_MEDIA.x + 6.0 } else { 0.0 };
        let ic = icone.as_ref().map_or(0.0, |g| g.tam().x + 6.0);
        let seta = if acao.e_dividida() {
            SETA_DIVIDIDA
        } else {
            0.0
        };
        Medido::Medio {
            icone,
            tam: vec2(rotulo.size().x + ic + marca + sw + seta + 12.0, alt_linha),
            rotulo,
        }
    }
}

/// Desenha o botão com desenho próprio. Devolve o retângulo todo e a resposta da parte
/// principal (a que executa a Ação e leva o KeyTip).
pub(crate) fn desenhar(
    ui: &mut Ui,
    acao: &Acao,
    medido: Medido,
    v: &Visual<'_>,
) -> (Rect, Response) {
    let hab = v.habilitada;
    let p = v.paleta;
    let cor = v.cor;
    let canto = CornerRadius::same(v.medidas.raio_m as u8);
    let painter = ui.painter().clone();
    let chave = acao.tipo == TipoAcao::Chave;
    let dividida = acao.e_dividida();
    let grande = matches!(medido, Medido::Grande { .. });
    let id_base = ui.id().with(("estados", acao.id.as_str()));
    let (rect, _) = ui.allocate_exact_size(medido.tam(), Sense::hover());
    // Divisão em parte principal e seta: no Grande, o ícone em cima e o rótulo com o chevron
    // embaixo (a mesma posição do rótulo do Grande comum).
    let (_, y1) = posicoes_do_grande(rect, v.medidas);
    let (principal, seta) = if dividida && grande {
        (
            Rect::from_min_max(rect.min, pos2(rect.right(), y1 - 1.0)),
            Some(Rect::from_min_max(pos2(rect.left(), y1 - 1.0), rect.max)),
        )
    } else if dividida {
        (
            Rect::from_min_max(rect.min, pos2(rect.right() - SETA_DIVIDIDA, rect.bottom())),
            Some(Rect::from_min_max(
                pos2(rect.right() - SETA_DIVIDIDA, rect.top()),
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
            let pontos = if grande {
                [
                    r.left_top() + vec2(4.0, 0.0),
                    r.right_top() - vec2(4.0, 0.0),
                ]
            } else {
                [
                    r.left_top() + vec2(0.0, 4.0),
                    r.left_bottom() - vec2(0.0, 4.0),
                ]
            };
            painter.line_segment(pontos, linha);
        }
    } else {
        fundo_neutro(ui, &resp, rect, canto, p, hab);
    }
    match medido {
        Medido::Grande { icone, rotulo, .. } => {
            if chave {
                let (cy, y1) = posicoes_do_grande(rect, v.medidas);
                let sw = Rect::from_center_size(pos2(rect.center().x, cy), CHAVE_GRANDE);
                interruptor(ui, sw, &acao.estado_chave, hab, p);
                rotulo.pintar(&painter, rect.center().x, y1, cor);
            } else {
                pintar_grande(&painter, rect, v, icone.as_ref(), &rotulo);
            }
        }
        Medido::Medio { icone, rotulo, .. } => {
            let cy = rect.center().y;
            let mut x = rect.left() + 6.0;
            if acao.tipo == TipoAcao::Alternancia {
                if acao.marcada {
                    glifos::marca(
                        &painter,
                        Rect::from_center_size(pos2(x + 5.0, cy), vec2(12.0, 12.0)),
                        cor,
                    );
                }
                x += 16.0;
            }
            if chave {
                let sw = Rect::from_center_size(pos2(x + CHAVE_MEDIA.x / 2.0, cy), CHAVE_MEDIA);
                interruptor(ui, sw, &acao.estado_chave, hab, p);
                x += CHAVE_MEDIA.x + 6.0;
            }
            if let Some(i) = icone {
                i.pintar(&painter, pos2(x + i.tam().x / 2.0, cy), cor);
                x += i.tam().x + 6.0;
            }
            painter.galley(pos2(x, cy - rotulo.size().y / 2.0), rotulo, cor);
            if let Some(r) = seta {
                pintar_seta(&painter, r.center(), lado_da_seta(v.corpo - 1.0), cor);
            }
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
