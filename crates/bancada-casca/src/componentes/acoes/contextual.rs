//! Barra contextual: ações em lote sobre uma seleção, flutuando sobre o conteúdo.

use crate::componentes::estilo::EstiloDs;
use crate::vista::glifos::{Glifo, botao_glifo};
use egui::{Align2, Area, Context, Frame, Id, Key, Margin, Order, Popup, Rect, RichText, Ui, pos2};

/// Textos da barra (vêm do chamador, por causa da tradução).
#[derive(Debug, Clone, Copy)]
pub struct TextosDaBarra<'a> {
    /// A contagem já formatada ("3 selecionados").
    pub contagem: &'a str,
    /// Nome acessível do botão que limpa a seleção ("Limpar seleção").
    pub limpar: &'a str,
}

/// O que a [`barra_contextual`] devolve quando está visível.
#[derive(Debug)]
pub struct RespostaDaBarra<R> {
    /// O usuário pediu para limpar a seleção (botão de limpar ou Esc sem menu aberto).
    pub limpar: bool,
    /// O que o desenho das ações devolveu.
    pub acoes: R,
}

/// Barra flutuante de ações em lote, centrada na base de `ancora` (a área da lista ou tabela).
/// Só aparece com `n_selecionados > 0` e com `ancora` alta o bastante para conter a barra
/// (senão devolve `None`: a barra nunca sai da âncora para cobrir o conteúdo vizinho). Passe a
/// parte **visível** da área (`area.intersect(ui.clip_rect())`): uma âncora fora da tela seria
/// puxada para a borda da janela e cobriria o que está ali. `acoes` desenha os botões (use
/// [`Botao`](super::Botao), [`botao_de_menu`](super::botao_de_menu)…). Fundo `contextbar-bg`.
pub fn barra_contextual<R>(
    ctx: &Context,
    ancora: Rect,
    n_selecionados: usize,
    textos: TextosDaBarra<'_>,
    acoes: impl FnOnce(&mut Ui) -> R,
) -> Option<RespostaDaBarra<R>> {
    if n_selecionados == 0 {
        return None;
    }
    let e = EstiloDs::do_contexto(ctx);
    let m = e.medidas;
    // Sem espaço para a barra dentro da âncora ela cobriria o conteúdo ao redor.
    let altura_da_barra = m.altura_controle + 2.0 * m.vao + 2.0 * m.borda;
    if !(ancora.width() > 0.0 && ancora.height() >= altura_da_barra + m.inset) {
        return None;
    }
    let moldura = Frame::new()
        .fill(e.cor("contextbar-bg"))
        .stroke(e.borda())
        .corner_radius(e.raio(3))
        .inner_margin(Margin::same(m.vao.round().clamp(0.0, 127.0) as i8))
        .shadow(e.sombra_popup());
    let mut limpar = false;
    let saida = Area::new(Id::new("bancada-barra-contextual"))
        .order(Order::Foreground)
        .pivot(Align2::CENTER_BOTTOM)
        .fixed_pos(pos2(ancora.center().x, ancora.bottom() - m.inset))
        .show(ctx, |ui| {
            moldura
                .show(ui, |ui| {
                    ui.set_max_width((ancora.width() - 2.0 * m.inset).max(m.altura_controle * 4.0));
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = m.vao;
                        ui.label(
                            RichText::new(textos.contagem)
                                .font(e.fonte_corpo())
                                .color(e.cor("color-text-primary")),
                        );
                        let r = acoes(ui);
                        if botao_glifo(ui, Glifo::Fechar, m.altura_controle, textos.limpar)
                            .clicked()
                        {
                            limpar = true;
                        }
                        r
                    })
                    .inner
                })
                .inner
        });
    if ctx.input(|i| i.key_pressed(Key::Escape)) && !Popup::is_any_open(ctx) {
        limpar = true;
    }
    Some(RespostaDaBarra {
        limpar,
        acoes: saida.inner,
    })
}
