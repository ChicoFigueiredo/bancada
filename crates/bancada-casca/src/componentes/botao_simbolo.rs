//! O botão Ω dentro de um campo de texto: abre o seletor de símbolos ancorado no campo.
//!
//! Compartilhado por [`Campo`](super::entrada::Campo) e pela célula de notebook
//! ([`CelulaNotebook`](super::midia::CelulaNotebook)). Fica sempre visível na borda direita do
//! campo, que reserva a largura dele (o texto nunca passa por baixo). O botão **não rouba o
//! foco**: o egui tira o foco do `TextEdit` no clique em outro widget, então o botão o devolve
//! (já no aperto do ponteiro, para o campo não piscar) e deixa o cursor como estava; o seletor
//! captura essa seleção ao abrir e a restaura ao fechar.

use super::estilo::EstiloDs;
use super::seletor_unicode::{ConfigSeletor, abrir_seletor_unicode};
use crate::i18n::TextosFixos;
use crate::icones::FamiliaDeIcones;
use egui::{Align2, Id, Rect, Sense, Ui, WidgetInfo, WidgetType};

/// Nome do ícone do Design System (o mesmo da Ação `inserir.simbolo`).
const ICONE: &str = "simbolo-unicode";

/// Lado do botão num quadro de entrada de célula (margem `vao` em volta), nunca menor que o
/// ícone com respiro.
pub(crate) fn lado_na_celula(e: &EstiloDs) -> f32 {
    (e.medidas.altura_controle - 2.0 * e.medidas.vao).max(e.medidas.icone_p + 4.0)
}

/// Id do botão de um campo de origem `origem`.
fn id_do_botao(origem: Id) -> Id {
    origem.with("botao-simbolo")
}

/// O nome acessível e a dica: "Inserir símbolo (Ctrl+Shift+Espaço)" (`Cmd` no macOS), do Fluent.
fn rotulo(ui: &Ui) -> String {
    TextosFixos::do_contexto(ui.ctx())
        .inserir_simbolo(ui.ctx().os().is_mac())
        .to_owned()
}

/// Abre o seletor ancorado em `campo` para inserir em `origem` (o id do `TextEdit`), com o foco
/// de volta no campo. O cursor do `TextEdit` não é tocado: o seletor captura a seleção dele.
pub(crate) fn abrir(ctx: &egui::Context, campo: Rect, origem: Id) {
    ctx.memory_mut(|m| m.request_focus(origem));
    abrir_seletor_unicode(ctx, campo, origem, ConfigSeletor::math());
}

/// Desenha o botão em `rect`. Devolve `true` no clique (o foco já volta ao campo; o chamador
/// chama [`abrir`] com o retângulo do campo, que só se conhece depois de desenhá-lo).
///
/// `tinha_foco`: o `TextEdit` tinha o foco antes de ser desenhado neste quadro (o egui o tira no
/// aperto do ponteiro em outro widget; o botão o devolve).
pub(crate) fn botao_simbolo(
    ui: &mut Ui,
    e: &EstiloDs,
    rect: Rect,
    origem: Id,
    tinha_foco: bool,
) -> bool {
    // `Sense::click()` não é focável: Tab não para aqui (o atalho cobre o teclado) e o clique
    // não leva o foco para o botão.
    let r = ui.interact(rect, id_do_botao(origem), Sense::click());
    let nome = rotulo(ui);
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &nome));
    if tinha_foco && r.is_pointer_button_down_on() {
        ui.memory_mut(|m| m.request_focus(origem));
    }
    if ui.is_rect_visible(rect) {
        let fundo = if r.is_pointer_button_down_on() {
            Some(e.cor("button-quiet-pressed"))
        } else if r.hovered() {
            Some(e.cor("button-quiet-hover"))
        } else {
            None
        };
        if let Some(f) = fundo {
            ui.painter().rect_filled(rect, e.raio(1), f);
        }
        pintar_icone(ui, e, rect);
    }
    let r = r.on_hover_text(nome);
    if r.clicked() {
        ui.memory_mut(|m| m.request_focus(origem));
        return true;
    }
    false
}

/// O ícone `simbolo-unicode` do conjunto-base; se a fonte ainda não está instalada no `Context`
/// (primeiro quadro, ou fora da casca), cai no Ω em texto.
fn pintar_icone(ui: &Ui, e: &EstiloDs, rect: Rect) {
    let cor = e.cor("button-fg");
    let base = FamiliaDeIcones::base();
    let glifo = base
        .pronta(ui.ctx())
        .then(|| base.glifo_e_familia(ICONE))
        .flatten();
    match glifo {
        Some((g, familia)) => {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                g,
                egui::FontId::new(e.medidas.icone_p, familia),
                cor,
            );
        }
        None => {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Ω",
                e.fonte_corpo(),
                cor,
            );
        }
    }
}
