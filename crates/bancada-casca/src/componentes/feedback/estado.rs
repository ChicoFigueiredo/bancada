//! Indicador de estado, badge informativo e erro inline.

use super::comum::icone;
use crate::componentes::estilo::EstiloDs;
use crate::icones::FamiliaDeIcones;
use egui::{Response, RichText, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType, vec2};

/// Os seis estados semânticos do Design System.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstadoDeFeedback {
    /// Informação neutra de contexto (`color-info`).
    Info,
    /// Concluído, saudável (`color-success`).
    Sucesso,
    /// Atenção, nada quebrou (`color-warning`).
    Aviso,
    /// Falha ou risco (`color-danger`).
    Perigo,
    /// Em espera ou em andamento (`color-pending`).
    Pendente,
    /// Sem carga semântica (`color-neutral`).
    #[default]
    Neutro,
}

impl EstadoDeFeedback {
    /// Todos, na ordem de gravidade crescente.
    pub const TODOS: [Self; 6] = [
        Self::Neutro,
        Self::Info,
        Self::Sucesso,
        Self::Pendente,
        Self::Aviso,
        Self::Perigo,
    ];

    /// Nome do token de cor forte (texto de ícone, ponto, contorno).
    #[must_use]
    pub fn token(self) -> &'static str {
        match self {
            Self::Info => "color-info",
            Self::Sucesso => "color-success",
            Self::Aviso => "color-warning",
            Self::Perigo => "color-danger",
            Self::Pendente => "color-pending",
            Self::Neutro => "color-neutral",
        }
    }

    /// Nome do token de fundo suave.
    #[must_use]
    pub fn token_suave(self) -> &'static str {
        match self {
            Self::Info => "color-info-subtle",
            Self::Sucesso => "color-success-subtle",
            Self::Aviso => "color-warning-subtle",
            Self::Perigo => "color-danger-subtle",
            Self::Pendente => "color-pending-subtle",
            Self::Neutro => "color-neutral-subtle",
        }
    }

    /// Id do ícone no catálogo da casca.
    #[must_use]
    pub fn icone(self) -> &'static str {
        match self {
            Self::Info | Self::Neutro => "info",
            Self::Sucesso => "sucesso",
            Self::Aviso => "alerta",
            Self::Perigo => "erro",
            Self::Pendente => "aguardando",
        }
    }
}

/// Indicador de estado: ponto + texto. O texto diz o estado ("Sincronizado", "Falhou"); o
/// ponto muda também de forma (anel para pendente e neutro), então a cor não é o único sinal.
pub fn indicador_de_estado(ui: &mut Ui, estado: EstadoDeFeedback, texto: &str) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let cor = e.cor(estado.token());
    let diametro = e.fonte_corpo().size * 0.6;
    let r = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = e.medidas.vao;
            let (rect, _) = ui.allocate_exact_size(vec2(diametro, diametro), Sense::hover());
            let centro = rect.center();
            let raio = diametro / 2.0;
            if matches!(
                estado,
                EstadoDeFeedback::Pendente | EstadoDeFeedback::Neutro
            ) {
                let traco = (e.medidas.borda * 1.5).max(1.5);
                ui.painter()
                    .circle_stroke(centro, raio - traco / 2.0, Stroke::new(traco, cor));
            } else {
                ui.painter().circle_filled(centro, raio, cor);
            }
            ui.label(RichText::new(texto).color(e.cor("color-text-primary")));
        })
        .response;
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, texto));
    r
}

/// A cor e o papel de um [`badge`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TomDoBadge {
    /// Cor de ação (`badge-bg`/`badge-fg`): a contagem que pede atenção.
    #[default]
    Destaque,
    /// Um estado semântico: fundo suave, contorno e texto primário.
    Estado(EstadoDeFeedback),
}

/// O texto de uma contagem: `42` → "42"; acima de `maximo`, "99+" (com `maximo` 99).
#[must_use]
pub fn texto_da_contagem(contagem: u32, maximo: u32) -> String {
    if contagem > maximo {
        format!("{maximo}+")
    } else {
        contagem.to_string()
    }
}

/// Badge informativo: pílula com contagem ou palavra curta ("3", "99+", "Novo"). `rotulo`
/// é o nome acessível completo ("3 mensagens não lidas"); vazio usa o próprio texto. O badge
/// não é interativo: o app o desenha ao lado do item que ele qualifica.
pub fn badge(ui: &mut Ui, tom: TomDoBadge, texto: &str, rotulo: &str) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let (fundo, fg, borda) = match tom {
        TomDoBadge::Destaque => (e.cor("badge-bg"), e.cor("badge-fg"), Stroke::NONE),
        TomDoBadge::Estado(s) => (
            e.cor(s.token_suave()),
            e.cor("color-text-primary"),
            Stroke::new(e.medidas.borda, e.cor(s.token())),
        ),
    };
    let fonte = e.fonte_auxiliar();
    let g = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), fonte.clone(), fg);
    let altura = fonte.size + 2.0 * e.medidas.vao / 2.0 + 2.0;
    let largura = (g.size().x + e.medidas.vao * 1.5).max(altura);
    let (rect, resp) = ui.allocate_exact_size(vec2(largura, altura), Sense::hover());
    if ui.is_rect_visible(rect) {
        ui.painter()
            .rect(rect, altura / 2.0, fundo, borda, StrokeKind::Inside);
        ui.painter().galley(rect.center() - g.size() / 2.0, g, fg);
    }
    let nome = if rotulo.is_empty() { texto } else { rotulo };
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, nome));
    resp
}

/// Erro inline: ícone + texto em `color-danger`, para ficar logo abaixo do campo com erro.
/// Quebra linha em largura estreita. Sem a fonte de ícones pronta, o texto sozinho carrega o
/// sentido (escreva-o completo: "Informe um e-mail válido").
pub fn erro_inline(ui: &mut Ui, icones: &FamiliaDeIcones, texto: &str) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let cor = e.cor("color-danger");
    let r = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = e.medidas.vao;
            if let Some(i) = icone(ui.ctx(), icones, "erro", e.fonte_auxiliar().size + 2.0, cor) {
                ui.label(i);
            }
            ui.label(RichText::new(texto).font(e.fonte_auxiliar()).color(cor));
        })
        .response;
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, texto));
    r
}
