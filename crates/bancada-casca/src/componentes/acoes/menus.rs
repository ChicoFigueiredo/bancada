//! Botão dividido (ação + seta que abre menu) e botão de menu.

use super::botao::{Botao, Forma, Variante};
use crate::componentes::estilo::EstiloDs;
use egui::{CornerRadius, Frame, Id, Margin, Popup, Response, Ui};

/// O que o [`botao_dividido`] devolve.
#[derive(Debug)]
pub struct EventoDividido {
    /// A ação principal foi acionada neste quadro (clique, Enter ou Espaço na metade do rótulo).
    pub principal: bool,
    /// A resposta da metade do rótulo.
    pub resposta: Response,
    /// A resposta da seta (que abre o menu).
    pub resposta_seta: Response,
}

/// Mostra o menu de `ancora` (abre no clique, fecha com Esc ou clique fora), com a moldura do
/// Design System. Aberto pelo teclado, o foco vai ao primeiro item; ao fechar, volta à âncora.
pub(crate) fn menu_de(ancora: &Response, conteudo: impl FnOnce(&mut Ui)) {
    let ctx = &ancora.ctx;
    let e = EstiloDs::do_contexto(ctx);
    let por_teclado =
        ancora.clicked() && !ctx.input(|i| i.pointer.any_click() || i.pointer.any_released());
    if por_teclado {
        ctx.data_mut(|d| d.insert_temp(Id::new("bancada-acoes-foco-no-primeiro-item"), true));
    }
    let moldura = Frame::new()
        .fill(e.cor("color-popup"))
        .stroke(e.borda())
        .corner_radius(e.raio(3))
        .inner_margin(Margin::same(
            e.medidas.vao.round().clamp(0.0, 127.0) as i8 / 2,
        ))
        .shadow(e.sombra_popup());
    let largura = ancora.rect.width().max(e.medidas.altura_controle * 5.0);
    let resultado = Popup::menu(ancora)
        .frame(moldura)
        .gap(e.medidas.afastamento_foco + e.medidas.largura_foco)
        .show(|ui| {
            ui.set_min_width(largura);
            conteudo(ui);
        });
    let chave = ancora.id.with("menu-aberto");
    let antes = ctx.data(|d| d.get_temp::<bool>(chave)).unwrap_or(false);
    let agora = resultado.is_some();
    if antes && !agora && ctx.memory(|m| m.focused().is_none()) {
        ancora.request_focus();
    }
    ctx.data_mut(|d| d.insert_temp(chave, agora));
    if !agora {
        ctx.data_mut(|d| d.remove_temp::<bool>(Id::new("bancada-acoes-foco-no-primeiro-item")));
    }
}

/// Botão dividido primário: a ação (rótulo) e uma seta que abre `menu` com as alternativas.
/// Veja [`botao_dividido_com`] para outra variante ou ícone.
pub fn botao_dividido(ui: &mut Ui, rotulo: &str, menu: impl FnOnce(&mut Ui)) -> EventoDividido {
    botao_dividido_com(ui, Botao::novo(rotulo), rotulo, menu)
}

/// Como [`botao_dividido`], com o `Botao` da ação já configurado (variante, ícone, ocupado,
/// motivo…). `nome_da_seta` é o nome acessível/dica da seta ("Mais opções de salvar").
pub fn botao_dividido_com(
    ui: &mut Ui,
    acao: Botao<'_>,
    nome_da_seta: &str,
    menu: impl FnOnce(&mut Ui),
) -> EventoDividido {
    let e = EstiloDs::do_contexto(ui.ctx());
    let r = e.raio(2);
    let esquerda = CornerRadius {
        nw: r.nw,
        sw: r.sw,
        ne: 0,
        se: 0,
    };
    let direita = CornerRadius {
        nw: 0,
        sw: 0,
        ne: r.ne,
        se: r.se,
    };
    let variante = acao.variante_atual();
    let motivo = acao.motivo_atual();
    let (resposta, resposta_seta) = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let principal = ui.add(acao.forma(Forma {
                cantos: Some(esquerda),
                ..Forma::default()
            }));
            let seta = Botao::novo(nome_da_seta)
                .variante(variante)
                .desabilitado_se(motivo)
                .forma(Forma {
                    cantos: Some(direita),
                    seta_unica: true,
                    divisor: variante == Variante::Primario || variante == Variante::Destrutivo,
                    ..Forma::default()
                });
            let seta = ui.add(seta);
            (principal, seta)
        })
        .inner;
    menu_de(&resposta_seta, menu);
    EventoDividido {
        principal: resposta.clicked(),
        resposta,
        resposta_seta,
    }
}

/// Botão de menu: rótulo e seta; o clique abre `menu` (use [`item_de_menu`](super::item_de_menu)
/// dentro). Devolve a resposta do botão.
pub fn botao_de_menu(ui: &mut Ui, rotulo: &str, menu: impl FnOnce(&mut Ui)) -> Response {
    let r = ui.add(
        Botao::novo(rotulo)
            .variante(Variante::Secundario)
            .forma(Forma {
                seta_final: true,
                ..Forma::default()
            }),
    );
    menu_de(&r, menu);
    r
}
