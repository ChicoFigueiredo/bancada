//! O lançador do grupo: o botãozinho ↘ ao lado do rótulo do grupo que abre as opções completas
//! dele (uma Ação da lista, ver [`crate::Grupo::lancador`]).

use super::dica;
use crate::acoes::Acao;
use crate::pedidos;
use crate::tema::Paleta;
use crate::vista::glifos::Glifo;
use egui::{CornerRadius, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, vec2};

/// Lado da área clicável.
pub(crate) const LADO: f32 = 16.0;

/// Largura extra que o rótulo do grupo reserva para o lançador (dos dois lados, para o rótulo
/// continuar centrado sob as Ações).
pub(crate) const RESERVA: f32 = 2.0 * (LADO + 2.0);

/// Desenha o lançador à direita de `linha` (a faixa do rótulo do grupo), na mesma linha de
/// base, e enfileira o pedido no clique. Devolve a resposta e o retângulo (para o KeyTip).
pub(crate) fn desenhar(ui: &mut Ui, linha: Rect, id: Id, acao: &Acao, p: &Paleta) -> Response {
    let rect = Rect::from_min_size(
        egui::pos2(linha.right() - LADO, linha.center().y - LADO / 2.0),
        vec2(LADO, LADO),
    );
    let habilitada = acao.esta_habilitada();
    let sentido = if habilitada {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sentido);
    let canto = CornerRadius::same(3);
    if resp.is_pointer_button_down_on() {
        ui.painter().rect_filled(rect, canto, p.superficie_4);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, canto, p.superficie_3);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.0),
            canto,
            Stroke::new(2.0, p.anel_de_foco),
            StrokeKind::Outside,
        );
    }
    let cor = if !habilitada {
        p.tinta_desabilitada
    } else if resp.hovered() || resp.has_focus() {
        p.tinta
    } else {
        p.tinta_suave
    };
    Glifo::Lancador.pintar(ui.painter(), rect.shrink(3.0), cor);
    resp.widget_info(|| {
        WidgetInfo::labeled(egui::WidgetType::Button, habilitada, acao.texto_da_dica())
    });
    let resp = dica::dica_da_acao(resp, acao, p);
    if habilitada && resp.clicked() {
        pedidos::executar(ui.ctx(), acao.id.clone());
    }
    resp
}
