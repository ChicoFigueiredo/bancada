//! Campo de arquivo e de pasta: o texto do caminho e o botão "Procurar…". O componente NÃO abre
//! diálogo: devolve um [`PedidoDeCaminho`] e o app abre o seletor pela `crate::plataforma`,
//! gravando a escolha no mesmo `String`.

use super::{Campo, CfgTexto, ComRotulo, altura_interna, caixa_de_texto, margem_vertical, moldura};
use crate::componentes::estilo::EstiloDs;
use egui::{Align2, Id, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType, vec2};

/// O que o campo seleciona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoCaminho {
    /// Um arquivo.
    Arquivo,
    /// Uma pasta.
    Pasta,
}

/// Pedido de diálogo de seleção: o botão "Procurar…" foi acionado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedidoDeCaminho {
    /// Arquivo ou pasta.
    pub tipo: TipoCaminho,
    /// Identidade do campo (para o app saber de qual campo veio).
    pub campo: Id,
    /// O caminho atual (ponto de partida do diálogo).
    pub atual: String,
}

/// Campo de caminho sem rótulo (veja [`Campo::caminho`]).
pub fn campo_caminho(
    ui: &mut Ui,
    texto: &mut String,
    tipo: TipoCaminho,
) -> Option<PedidoDeCaminho> {
    Campo::novo("").caminho(ui, texto, tipo)
}

impl Campo<'_> {
    /// Campo de caminho: texto editável (ou só leitura) e o botão "Procurar…". Devolve o pedido
    /// quando o botão é acionado (clique, Enter ou Espaço com foco).
    pub fn caminho(
        &self,
        ui: &mut Ui,
        texto: &mut String,
        tipo: TipoCaminho,
    ) -> Option<PedidoDeCaminho> {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = self.id_base(ui);
        let largura = self.largura_efetiva(ui, &e);
        let leitura = self.somente_leitura;
        let h = altura_interna(&e);
        let mut pedido = None;
        let procurar = self.textos.procurar;
        let g =
            ui.painter()
                .layout_no_wrap(procurar.to_owned(), e.fonte_corpo(), e.cor("button-fg"));
        let larg_botao = g.size().x + 2.0 * e.medidas.respiro_controle;
        self.envolver(ui, self.textos.formato_invalido, |ui, rid| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = e.medidas.vao;
                let (r, _) = moldura(
                    ui,
                    &e,
                    (largura - larg_botao - e.medidas.vao).max(h),
                    leitura,
                    self.erro.is_some(),
                    |ui| {
                        let cfg = CfgTexto {
                            id: id.with("texto"),
                            multilinha: false,
                            linhas: 1,
                            placeholder: self.placeholder,
                            senha: false,
                            largura: ui.available_width(),
                            direita: false,
                            margem_v: margem_vertical(&e, h),
                        };
                        let mut origem: &str = texto.as_str();
                        let r = if leitura {
                            caixa_de_texto(ui, &e, &mut origem, &cfg)
                        } else {
                            caixa_de_texto(ui, &e, texto, &cfg)
                        };
                        (r.labelled_por(rid), false)
                    },
                );
                let (rect, _) = ui.allocate_exact_size(
                    vec2(larg_botao, e.medidas.altura_controle),
                    Sense::hover(),
                );
                let b = ui.interact(rect, id.with("procurar"), Sense::click());
                let ativo = ui.is_enabled();
                b.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ativo, procurar));
                let fundo = if b.is_pointer_button_down_on() {
                    e.cor("button-quiet-pressed")
                } else if b.hovered() {
                    e.cor("button-quiet-hover")
                } else {
                    e.cor("button-secondary-bg")
                };
                ui.painter().rect(
                    rect,
                    e.raio(2),
                    fundo,
                    Stroke::new(e.medidas.borda, e.cor("button-secondary-border")),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    procurar,
                    e.fonte_corpo(),
                    if ativo {
                        e.cor("button-fg")
                    } else {
                        e.cor("button-disabled-fg")
                    },
                );
                e.desenhar_foco(ui, &b, e.raio(2));
                if b.clicked() {
                    pedido = Some(PedidoDeCaminho {
                        tipo,
                        campo: id,
                        atual: texto.clone(),
                    });
                }
                (r, false)
            })
            .inner
        });
        pedido
    }
}
