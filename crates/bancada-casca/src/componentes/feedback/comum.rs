//! Peças comuns da família Feedback: ícone opcional, botão simples, movimento reduzido e a
//! região ao vivo (anúncio para leitor de tela sem mover o foco).

use crate::componentes::estilo::EstiloDs;
use crate::icones::FamiliaDeIcones;
use egui::{Context, Id, Response, RichText, Sense, Ui, WidgetInfo, WidgetType, vec2};

/// Quão urgente é um anúncio para o leitor de tela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Urgencia {
    /// Espera o leitor terminar a fala atual (`aria-live="polite"`, papel status).
    #[default]
    Gentil,
    /// Interrompe (`aria-live="assertive"`, papel alerta): só para erro que bloqueia.
    Assertiva,
}

/// Anuncia `texto` numa **região ao vivo** do AccessKit, sem mover o foco nem desenhar nada.
/// `id` identifica a região (o mesmo `id` mantém a mesma região; o leitor fala quando o texto
/// muda). Chame todo quadro enquanto a mensagem estiver na tela, ou só uma vez ao mudar: o nó
/// persiste enquanto for declarado.
///
/// Limite no egui 0.36: o nó só existe quando o AccessKit está ativo (no eframe, quando há
/// tecnologia assistiva conectada; num `Context` puro, depois de `enable_accesskit`). Sem ele
/// a chamada não faz nada. O egui não tem API de "fala imediata": o anúncio depende do leitor
/// observar a mudança do nó.
pub fn anunciar(
    ui: &Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    texto: &str,
    urgencia: Urgencia,
) {
    use egui::accesskit::{Live, Role};
    let id = ui.id().with(("anuncio-feedback", id));
    ui.ctx().accesskit_node_builder(id, |n| {
        match urgencia {
            Urgencia::Gentil => {
                n.set_role(Role::Status);
                n.set_live(Live::Polite);
            }
            Urgencia::Assertiva => {
                n.set_role(Role::Alert);
                n.set_live(Live::Assertive);
            }
        }
        n.set_value(texto);
    });
}

/// Movimento reduzido? É verdade quando o app pediu ([`definir_movimento_reduzido`]) ou quando
/// o `animation_time` do egui é zero (o egui 0.36 não lê a preferência do sistema; é o app que
/// decide e a casca transmite pelo `animation_time`). Com movimento reduzido, spinner, skeleton
/// e progresso indeterminado ficam **estáticos**.
#[must_use]
pub fn movimento_reduzido(ctx: &Context) -> bool {
    ctx.global_style().animation_time <= 0.0
        || ctx.data(|d| d.get_temp::<bool>(Id::new("bancada-movimento-reduzido"))) == Some(true)
}

/// O app liga ou desliga o movimento reduzido (preferência de acessibilidade).
pub fn definir_movimento_reduzido(ctx: &Context, reduzido: bool) {
    ctx.data_mut(|d| d.insert_temp(Id::new("bancada-movimento-reduzido"), reduzido));
}

/// Texto de ícone pronto, se a família estiver instalada e tiver o glifo.
pub(crate) fn icone(
    ctx: &Context,
    icones: &FamiliaDeIcones,
    nome: &str,
    tamanho: f32,
    cor: egui::Color32,
) -> Option<RichText> {
    if nome.is_empty() || !icones.pronta(ctx) {
        return None;
    }
    icones.texto(nome, tamanho).map(|t| t.color(cor))
}

/// Botão simples da família (primário ou secundário) com foco visível. `motivo` explica o
/// estado desabilitado (dica).
pub(crate) fn botao(
    ui: &mut Ui,
    rotulo: &str,
    primario: bool,
    habilitado: bool,
    motivo: &str,
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let fonte = e.fonte_corpo();
    let galley = ui
        .painter()
        .layout_no_wrap(rotulo.to_owned(), fonte, egui::Color32::PLACEHOLDER);
    let tam = vec2(
        galley.size().x + 2.0 * e.medidas.respiro_controle,
        e.medidas.altura_controle,
    );
    let sentido = if habilitado {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(tam, sentido);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, habilitado, rotulo));
    let raio = e.raio(2);
    let (fundo, fg, borda) = if !habilitado {
        (
            e.cor("color-control-bg"),
            e.cor("button-disabled-fg"),
            e.borda(),
        )
    } else if primario {
        let f = if resp.is_pointer_button_down_on() {
            e.cor("button-primary-bg-pressed")
        } else if resp.hovered() {
            e.cor("button-primary-bg-hover")
        } else {
            e.cor("button-primary-bg")
        };
        (f, e.cor("button-primary-fg"), egui::Stroke::NONE)
    } else {
        let f = if resp.is_pointer_button_down_on() {
            e.cor("button-quiet-pressed")
        } else if resp.hovered() {
            e.cor("button-quiet-hover")
        } else {
            e.cor("button-secondary-bg")
        };
        (
            f,
            e.cor("button-fg"),
            egui::Stroke::new(e.medidas.borda, e.cor("button-secondary-border")),
        )
    };
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect(rect, raio, fundo, borda, egui::StrokeKind::Inside);
        let g = ui
            .painter()
            .layout_no_wrap(rotulo.to_owned(), e.fonte_corpo(), fg);
        ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
        e.desenhar_foco(ui, &resp, raio);
    }
    if !habilitado && !motivo.is_empty() {
        return resp.on_hover_text(motivo);
    }
    resp
}
