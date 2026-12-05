//! O botão Ω dentro de um campo de texto: abre o seletor de símbolos ancorado no campo.
//!
//! Compartilhado por [`Campo`](super::entrada::Campo) e pela célula de notebook
//! ([`CelulaNotebook`](super::midia::CelulaNotebook)). Fica sempre visível na borda direita do
//! campo, que reserva a largura dele (o texto nunca passa por baixo). O botão **não rouba o
//! foco**: o egui tira o foco do `TextEdit` no clique em outro widget, então o botão o devolve
//! (já no aperto do ponteiro, para o campo não piscar) e deixa o cursor como estava; o seletor
//! captura essa seleção ao abrir e a restaura ao fechar.

use super::estilo::EstiloDs;
use super::seletor_unicode::{
    ConfigSeletor, abrir_seletor_unicode, definir_foco_de_retorno, seletor_unicode_aberto,
};
use crate::i18n::TextosFixos;
use crate::icones::FamiliaDeIcones;
use egui::{Align2, Id, Rect, Response, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};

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

/// Id do dado temporário com quem tinha o foco antes do aperto no botão de `origem`.
fn id_foco_previo(origem: Id) -> Id {
    id_do_botao(origem).with("foco-previo")
}

/// Guarda quem tem o foco neste quadro, para o aperto seguinte saber quem o tinha **antes** de o
/// egui tirá-lo (um editor do app com id próprio, que não o `origem`). Não guarda com o ponteiro
/// apertando, apertado ou soltando (é aí que o egui tira o foco) nem com o seletor aberto (o
/// foco é dele): vale o último quadro de ponteiro quieto.
fn guardar_foco_previo(ui: &Ui, origem: Id, r: &Response) {
    let ponteiro_ativo = ui.input(|i| {
        let p = &i.pointer;
        p.any_down() || p.any_pressed() || p.any_released()
    });
    if ponteiro_ativo || r.is_pointer_button_down_on() || seletor_unicode_aberto(ui.ctx()) {
        return;
    }
    let f = ui.memory(|m| m.focused());
    ui.data_mut(|d| d.insert_temp(id_foco_previo(origem), f));
}

fn foco_previo(ctx: &egui::Context, origem: Id) -> Option<Id> {
    ctx.data(|d| d.get_temp::<Option<Id>>(id_foco_previo(origem)))
        .flatten()
}

/// Abre o seletor ancorado em `campo` para inserir em `origem` (o id do `TextEdit`), com o foco
/// de volta no campo. O cursor do `TextEdit` não é tocado: o seletor captura a seleção dele.
/// `config` `None` usa [`ConfigSeletor::math`]. Ao fechar (escolha ou `Esc`) o foco volta a
/// quem o tinha antes do clique (por exemplo um editor do app com id próprio), senão a `origem`.
pub(crate) fn abrir(ctx: &egui::Context, campo: Rect, origem: Id, config: Option<&ConfigSeletor>) {
    let previo = foco_previo(ctx, origem);
    abrir_seletor_unicode(
        ctx,
        campo,
        origem,
        config.cloned().unwrap_or_else(ConfigSeletor::math),
    );
    definir_foco_de_retorno(ctx, previo);
    ctx.memory_mut(|m| m.request_focus(origem));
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
    desenhar(ui, e, rect, origem, tinha_foco).clicked()
}

/// O desenho e a interação do botão; devolve a resposta (já com dica e nome acessível).
fn desenhar(ui: &mut Ui, e: &EstiloDs, rect: Rect, origem: Id, tinha_foco: bool) -> Response {
    // `Sense::CLICK` (a constante) não é focável, ao contrário de `Sense::click()`: Tab não para
    // aqui (o atalho cobre o teclado) e o clique não leva o foco para o botão.
    let r = ui.interact(rect, id_do_botao(origem), Sense::CLICK);
    let nome = rotulo(ui);
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &nome));
    if r.is_pointer_button_down_on() {
        // O egui tira o foco do editor no aperto: devolve-o a quem o tinha (o `TextEdit` de
        // `origem` ou um editor do app com id próprio).
        let alvo = foco_previo(ui.ctx(), origem).or(tinha_foco.then_some(origem));
        if let Some(a) = alvo {
            ui.memory_mut(|m| m.request_focus(a));
        }
    }
    guardar_foco_previo(ui, origem, &r);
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
    }
    r
}

/// O campo de `origem` tinha o foco neste quadro ou no anterior. Para o botão avulso, que é
/// desenhado **depois** do `TextEdit` (que já devolveu o foco no aperto): o quadro anterior é o
/// que diz se o campo estava focado antes do aperto.
fn campo_tinha_foco(ui: &Ui, origem: Id) -> bool {
    ui.memory(|m| m.has_focus(origem) || m.had_focus_last_frame(origem))
}

/// Largura que o app deve **reservar** para o botão Ω avulso ao lado (ou sobre a borda direita)
/// de um campo seu: o botão mais o respiro até a borda. Use para encolher o `TextEdit` antes de
/// chamar [`botao_de_simbolos_em`] (o texto nunca passa por baixo do botão); com
/// [`botao_de_simbolos`] numa linha `ui.horizontal`, o próprio layout já soma o espaçamento.
#[must_use]
pub fn largura_do_botao_de_simbolos(ui: &Ui) -> f32 {
    let e = EstiloDs::do_contexto(ui.ctx());
    lado_na_celula(&e) + e.medidas.vao
}

/// O botão Ω avulso, no ponto do layout: aloca um quadrado e o desenha ali. Para ficar ao lado de
/// um `TextEdit` numa linha. Devolve a [`Response`] do botão (`clicked()` no clique).
///
/// Mesma aparência e comportamento do botão de [`Campo::com_simbolos`](super::entrada::Campo): ícone
/// `simbolo-unicode` (cai no "Ω" se a fonte de ícones ainda não está pronta), dica e nome
/// acessível "Inserir símbolo (Ctrl+Shift+Espaço)" (`Cmd` no macOS) do Fluent da casca; não é
/// focável por Tab (o atalho cobre o teclado) e **não tira o foco** do campo de `origem` no aperto
/// do mouse. No clique devolve o foco ao campo e abre o seletor
/// ([`ConfigSeletor::math`](super::seletor_unicode::ConfigSeletor::math)) ancorado no próprio
/// botão, com `origem`. Para ancorar no campo todo, use [`botao_de_simbolos_em`].
///
/// `origem` é o id do `TextEdit` (`TextEdit::id`). Para inserir a escolha, consuma
/// [`seletor_unicode`](super::seletor_unicode::seletor_unicode) e chame
/// [`inserir_no_campo_por_id`](super::seletor_unicode::inserir_no_campo_por_id):
///
/// ```ignore
/// let id = egui::Id::new("expressao");
/// ui.horizontal(|ui| {
///     ui.add(egui::TextEdit::singleline(&mut texto).id(id));
///     botao_de_simbolos(ui, id);
/// });
/// if let Some(e) = seletor_unicode(ui.ctx()) {
///     inserir_no_campo_por_id(ui.ctx(), e.origem, &mut texto, &e.texto);
/// }
/// ```
pub fn botao_de_simbolos(ui: &mut Ui, origem: Id) -> Response {
    botao_de_simbolos_com(ui, origem, ConfigSeletor::math())
}

/// Como [`botao_de_simbolos`], mas abre o seletor com a `config` do app (itens próprios, abas,
/// histórico, `locale`) em vez de [`ConfigSeletor::math`]. Ao fechar o seletor (escolha ou
/// `Esc`) o foco volta a quem o tinha antes do clique, mesmo um editor com id diferente de
/// `origem`.
pub fn botao_de_simbolos_com(ui: &mut Ui, origem: Id, config: ConfigSeletor) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let lado = lado_na_celula(&e);
    let (rect, _) = ui.allocate_exact_size(vec2(lado, lado), Sense::hover());
    let tinha_foco = campo_tinha_foco(ui, origem);
    let r = desenhar(ui, &e, rect, origem, tinha_foco);
    if r.clicked() {
        abrir(ui.ctx(), rect, origem, Some(&config));
    }
    r
}

/// O botão Ω avulso **sobre a borda direita** de um campo já desenhado (`campo` = o
/// `Response::rect` do `TextEdit`, com a moldura). Não aloca espaço: o app reserva
/// [`largura_do_botao_de_simbolos`] à direita do texto (por exemplo `desired_width` menor) e
/// chama esta função depois de desenhar o campo. O botão fica dentro da borda, centrado na
/// vertical (no topo, com o respiro do tema, se o campo é multilinha). O seletor abre ancorado em
/// `campo`. O resto é como em [`botao_de_simbolos`].
///
/// O botão **não pode cobrir o texto**: o egui entrega o aperto também ao `TextEdit` por baixo
/// (e o cursor pularia). Por isso o campo é a moldura do app (aqui um `Frame` com borda) e o
/// `TextEdit` dentro dela, sem moldura própria, perde a largura reservada:
///
/// ```ignore
/// let id = egui::Id::new("expressao");
/// let reserva = largura_do_botao_de_simbolos(ui);
/// let moldura = egui::Frame::new()
///     .stroke(ui.visuals().widgets.inactive.bg_stroke)
///     .inner_margin(4.0)
///     .show(ui, |ui| {
///         ui.set_width(ui.available_width());
///         ui.add(
///             egui::TextEdit::singleline(&mut texto)
///                 .id(id)
///                 .frame(egui::Frame::NONE)
///                 .desired_width(ui.available_width() - reserva),
///         )
///     });
/// botao_de_simbolos_em(ui, moldura.response.rect, id);
/// ```
pub fn botao_de_simbolos_em(ui: &mut Ui, campo: Rect, origem: Id) -> Response {
    botao_de_simbolos_em_com(ui, campo, origem, ConfigSeletor::math())
}

/// Como [`botao_de_simbolos_em`], mas abre o seletor com a `config` do app em vez de
/// [`ConfigSeletor::math`].
pub fn botao_de_simbolos_em_com(
    ui: &mut Ui,
    campo: Rect,
    origem: Id,
    config: ConfigSeletor,
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let vao = e.medidas.vao;
    // Num campo baixo (um `TextEdit` simples do egui) o botão encolhe para caber na borda.
    let lado =
        lado_na_celula(&e).min((campo.height() - 2.0 * e.medidas.borda).max(e.medidas.icone_p));
    let topo = if campo.height() <= lado + 2.0 * vao + 8.0 {
        campo.center().y - lado / 2.0
    } else {
        campo.top() + vao
    };
    let rect = Rect::from_min_size(pos2(campo.right() - vao - lado, topo), vec2(lado, lado));
    let tinha_foco = campo_tinha_foco(ui, origem);
    let r = desenhar(ui, &e, rect, origem, tinha_foco);
    if r.clicked() {
        abrir(ui.ctx(), campo, origem, Some(&config));
    }
    r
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
