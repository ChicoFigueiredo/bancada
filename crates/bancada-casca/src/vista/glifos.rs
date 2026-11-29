//! Glifos de interface desenhados em vetor. Não dependem de fonte: nunca viram o quadradinho
//! (tofu) que parece um checkbox quando a fonte não cobre o caractere. Cada função pinta num
//! [`Rect`] com uma cor, com traço proporcional ao tamanho e pontas e cantos arredondados.

use egui::{Color32, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, WidgetInfo, pos2};

/// Para onde um chevron ou uma seta aponta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direcao {
    Baixo,
    Cima,
    Esquerda,
    Direita,
}

/// Os glifos de interface da casca.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glifo {
    /// X de fechar.
    Fechar,
    /// Chevron (›, ‹, ⌄, ⌃).
    Chevron(Direcao),
    /// Seta com haste (voltar, avançar).
    Seta(Direcao),
    /// Marca de seleção (✓).
    Marca,
    /// Lançador de diálogo (↘), canto do grupo do Ribbon.
    Lancador,
    /// Mais (+).
    Mais,
    /// Três pontos (…).
    Reticencias,
}

impl Glifo {
    /// Pinta o glifo no `rect` (quadrado interno, centrado) com a `cor`.
    pub fn pintar(self, p: &Painter, rect: Rect, cor: Color32) {
        match self {
            Glifo::Fechar => fechar(p, rect, cor),
            Glifo::Chevron(d) => chevron(p, rect, d, cor),
            Glifo::Seta(d) => seta(p, rect, d, cor),
            Glifo::Marca => marca(p, rect, cor),
            Glifo::Lancador => lancador(p, rect, cor),
            Glifo::Mais => mais(p, rect, cor),
            Glifo::Reticencias => reticencias(p, rect, cor),
        }
    }

    /// O glifo vetorial que substitui o caractere de reserva de um ícone da própria casca
    /// (`voltar`, `avancar`, `recolher`, `expandir`, `fechar`); `None` para os demais nomes.
    pub fn da_casca(nome: &str) -> Option<Glifo> {
        Some(match nome {
            "voltar" => Glifo::Seta(Direcao::Esquerda),
            "avancar" => Glifo::Seta(Direcao::Direita),
            "recolher" => Glifo::Chevron(Direcao::Cima),
            "expandir" => Glifo::Chevron(Direcao::Baixo),
            "fechar" => Glifo::Fechar,
            _ => return None,
        })
    }

    /// O nome acessível do glifo (para leitores de tela quando não há outro rótulo).
    pub fn nome(self) -> &'static str {
        match self {
            Glifo::Fechar => "Fechar",
            Glifo::Chevron(Direcao::Baixo) => "Expandir",
            Glifo::Chevron(Direcao::Cima) => "Recolher",
            Glifo::Chevron(Direcao::Esquerda) | Glifo::Seta(Direcao::Esquerda) => "Voltar",
            Glifo::Chevron(Direcao::Direita) | Glifo::Seta(Direcao::Direita) => "Avançar",
            Glifo::Seta(Direcao::Baixo) => "Baixo",
            Glifo::Seta(Direcao::Cima) => "Cima",
            Glifo::Marca => "Marcado",
            Glifo::Lancador => "Abrir opções",
            Glifo::Mais => "Mais",
            Glifo::Reticencias => "Mais opções",
        }
    }
}

/// Espessura do traço para um lado de `lado` pontos: proporcional, com piso para não sumir.
pub fn espessura(lado: f32) -> f32 {
    (lado * 0.1).clamp(1.0, 2.5)
}

/// O quadrado centrado no `rect`, com a margem proporcional que dá respiro ao glifo.
fn quadro(rect: Rect) -> Rect {
    let lado = rect.width().min(rect.height());
    Rect::from_center_size(rect.center(), egui::vec2(lado, lado)).shrink(lado * 0.12)
}

/// Um caminho com pontas e juntas arredondadas.
fn tracado(p: &Painter, pontos: &[Pos2], largura: f32, cor: Color32) {
    p.add(Shape::line(pontos.to_vec(), Stroke::new(largura, cor)));
    // Pontas e juntas redondas: círculos nas extremidades e vértices.
    for ponto in pontos {
        p.circle_filled(*ponto, largura / 2.0, cor);
    }
}

fn ponto(r: Rect, fx: f32, fy: f32) -> Pos2 {
    pos2(r.left() + r.width() * fx, r.top() + r.height() * fy)
}

/// X de fechar.
pub fn fechar(p: &Painter, rect: Rect, cor: Color32) {
    let r = quadro(rect).shrink(quadro(rect).width() * 0.16);
    let w = espessura(r.width() / 0.68);
    tracado(p, &[r.left_top(), r.right_bottom()], w, cor);
    tracado(p, &[r.right_top(), r.left_bottom()], w, cor);
}

/// Chevron apontando para `direcao`.
pub fn chevron(p: &Painter, rect: Rect, direcao: Direcao, cor: Color32) {
    let r = quadro(rect);
    let w = espessura(r.width());
    let pts = match direcao {
        Direcao::Baixo => [
            ponto(r, 0.18, 0.36),
            ponto(r, 0.5, 0.68),
            ponto(r, 0.82, 0.36),
        ],
        Direcao::Cima => [
            ponto(r, 0.18, 0.64),
            ponto(r, 0.5, 0.32),
            ponto(r, 0.82, 0.64),
        ],
        Direcao::Esquerda => [
            ponto(r, 0.64, 0.18),
            ponto(r, 0.32, 0.5),
            ponto(r, 0.64, 0.82),
        ],
        Direcao::Direita => [
            ponto(r, 0.36, 0.18),
            ponto(r, 0.68, 0.5),
            ponto(r, 0.36, 0.82),
        ],
    };
    tracado(p, &pts, w, cor);
}

/// Seta com haste apontando para `direcao` (voltar = esquerda, avançar = direita).
pub fn seta(p: &Painter, rect: Rect, direcao: Direcao, cor: Color32) {
    let r = quadro(rect);
    let w = espessura(r.width());
    // Desenhada apontando para a direita e girada para as demais.
    let base = [
        (0.12, 0.5),
        (0.88, 0.5),
        (0.58, 0.2),
        (0.88, 0.5),
        (0.58, 0.8),
    ];
    let girar = |(x, y): (f32, f32)| -> (f32, f32) {
        match direcao {
            Direcao::Direita => (x, y),
            Direcao::Esquerda => (1.0 - x, y),
            Direcao::Baixo => (y, x),
            Direcao::Cima => (y, 1.0 - x),
        }
    };
    let pts: Vec<Pos2> = base
        .iter()
        .map(|&q| {
            let (x, y) = girar(q);
            ponto(r, x, y)
        })
        .collect();
    tracado(p, &pts[0..2], w, cor);
    tracado(p, &pts[2..5], w, cor);
}

/// Marca de seleção (✓).
pub fn marca(p: &Painter, rect: Rect, cor: Color32) {
    let r = quadro(rect);
    let w = espessura(r.width());
    tracado(
        p,
        &[
            ponto(r, 0.14, 0.54),
            ponto(r, 0.4, 0.78),
            ponto(r, 0.86, 0.24),
        ],
        w,
        cor,
    );
}

/// Lançador de diálogo: seta diagonal para baixo e para a direita (↘) com a haste curta.
pub fn lancador(p: &Painter, rect: Rect, cor: Color32) {
    let r = quadro(rect);
    let w = espessura(r.width());
    tracado(p, &[ponto(r, 0.18, 0.18), ponto(r, 0.82, 0.82)], w, cor);
    tracado(
        p,
        &[
            ponto(r, 0.82, 0.36),
            ponto(r, 0.82, 0.82),
            ponto(r, 0.36, 0.82),
        ],
        w,
        cor,
    );
}

/// Mais (+).
pub fn mais(p: &Painter, rect: Rect, cor: Color32) {
    let r = quadro(rect);
    let w = espessura(r.width());
    tracado(p, &[ponto(r, 0.5, 0.14), ponto(r, 0.5, 0.86)], w, cor);
    tracado(p, &[ponto(r, 0.14, 0.5), ponto(r, 0.86, 0.5)], w, cor);
}

/// Três pontos (…).
pub fn reticencias(p: &Painter, rect: Rect, cor: Color32) {
    let r = quadro(rect);
    let raio = (espessura(r.width()) * 0.85).max(1.2);
    for fx in [0.2, 0.5, 0.8] {
        p.circle_filled(ponto(r, fx, 0.5), raio, cor);
    }
}

/// Botão quadrado só com um glifo vetorial: hover, anel de foco e nome acessível (a `dica`,
/// por exemplo "Fechar"). `tamanho` é o lado da área clicável.
pub fn botao_glifo(ui: &mut Ui, glifo: Glifo, tamanho: f32, dica: &str) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(tamanho, tamanho), Sense::click());
    pintar_botao_glifo(ui, &resp, rect, glifo);
    resp.widget_info(|| WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), dica));
    resp.on_hover_text(dica)
}

/// O desenho do botão (hover, foco, glifo), para quem já tem o `rect` e a resposta.
pub fn pintar_botao_glifo(ui: &Ui, resp: &Response, rect: Rect, glifo: Glifo) {
    let v = ui.visuals();
    let estado = ui.style().interact(resp);
    let canto = egui::CornerRadius::same(4);
    if resp.is_pointer_button_down_on() {
        ui.painter()
            .rect_filled(rect, canto, v.widgets.active.bg_fill);
    } else if resp.hovered() || resp.has_focus() {
        ui.painter()
            .rect_filled(rect, canto, v.widgets.hovered.bg_fill);
    }
    if resp.has_focus() {
        ui.painter()
            .rect_stroke(rect, canto, v.selection.stroke, egui::StrokeKind::Inside);
    }
    let cor = if ui.is_enabled() {
        estado.fg_stroke.color
    } else {
        v.widgets.noninteractive.fg_stroke.color.gamma_multiply(0.5)
    };
    glifo.pintar(ui.painter(), rect.shrink(rect.width() * 0.22), cor);
}

#[cfg(test)]
mod testes {
    use super::*;

    fn formas(f: impl Fn(&Painter, Rect)) -> usize {
        let ctx = egui::Context::default();
        let mut n = 0;
        let mut saida = ctx.run_ui(Default::default(), |ui| {
            let p = ui.painter().clone();
            f(
                &p,
                Rect::from_min_size(pos2(10.0, 10.0), egui::vec2(16.0, 16.0)),
            );
            n = 1;
        });
        saida.textures_delta.clear();
        n
    }

    #[test]
    fn todos_os_glifos_desenham_sem_panico() {
        let todos = [
            Glifo::Fechar,
            Glifo::Chevron(Direcao::Baixo),
            Glifo::Chevron(Direcao::Cima),
            Glifo::Chevron(Direcao::Esquerda),
            Glifo::Chevron(Direcao::Direita),
            Glifo::Seta(Direcao::Esquerda),
            Glifo::Seta(Direcao::Direita),
            Glifo::Marca,
            Glifo::Lancador,
            Glifo::Mais,
            Glifo::Reticencias,
        ];
        for g in todos {
            assert_eq!(formas(|p, r| g.pintar(p, r, Color32::WHITE)), 1);
            assert!(!g.nome().is_empty());
        }
    }

    #[test]
    fn traco_proporcional_ao_tamanho_com_piso_e_teto() {
        assert_eq!(espessura(4.0), 1.0);
        assert!(espessura(16.0) > 1.0 && espessura(16.0) < 2.5);
        assert_eq!(espessura(200.0), 2.5);
    }

    #[test]
    fn nomes_da_casca_viram_vetor() {
        assert_eq!(
            Glifo::da_casca("voltar"),
            Some(Glifo::Seta(Direcao::Esquerda))
        );
        assert_eq!(Glifo::da_casca("fechar"), Some(Glifo::Fechar));
        assert_eq!(Glifo::da_casca("paleta"), None);
    }

    #[test]
    fn botao_glifo_tem_nome_acessivel() {
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        let mut achou = false;
        let mut saida = ctx.run_ui(Default::default(), |ui| {
            let r = botao_glifo(ui, Glifo::Fechar, 20.0, "Fechar");
            assert_eq!(r.rect.size(), egui::vec2(20.0, 20.0));
        });
        saida.textures_delta.clear();
        if let Some(update) = saida.platform_output.accesskit_update {
            achou = update
                .nodes
                .iter()
                .any(|(_, n)| n.label() == Some("Fechar"));
        }
        assert!(achou, "o botão deve expor o nome Fechar");
    }
}
