//! Overlays da família: dica rica, diálogo de progresso e folha lateral. Os três se apoiam no
//! gestor de camadas de `crate::overlays` (Escape pela camada superior, foco de volta ao
//! acionador, dica que não abre por baixo de modal).

use crate::componentes::estilo::EstiloDs;
use crate::overlays::{self, Camada, ConteudoDica, Overlay};
use egui::{
    Align2, Context, Frame, Id, Margin, Modal, Rect, Response, Sense, Stroke, Ui, WidgetInfo,
    WidgetType, pos2, vec2,
};

/// Dica rica ligada a `resp`: título, corpo (uma ou duas frases) e atalho opcional. Apoia-se em
/// [`overlays::dica`]: abre com hover estável (550 ms) ou foco por teclado (300 ms), Escape fecha
/// sem mover o foco e só reabre depois que foco e ponteiro saírem e voltarem. Conteúdo clicável
/// pertence a um popover, não a uma dica.
pub fn dica_rica(resp: Response, titulo: &str, corpo: &str, atalho: Option<&str>) -> Response {
    let mut c = ConteudoDica::novo(titulo);
    if !corpo.is_empty() {
        c = c.descricao(corpo);
    }
    if let Some(a) = atalho {
        c = c.atalho(a);
    }
    overlays::dica(resp, c)
}

/// Foco inicial robusto: o alvo pode ainda não existir no primeiro quadro (a camada mede antes de
/// desenhar), então o pedido se repete até o foco chegar.
fn foco_inicial(ctx: &Context, chave: Id, alvo: Id, nova: bool) {
    let pendente: bool = ctx.data(|d| d.get_temp(chave)).unwrap_or(false) || nova;
    if !pendente {
        return;
    }
    let tem = ctx.memory(|m| m.has_focus(alvo));
    if !tem {
        ctx.memory_mut(|m| m.request_focus(alvo));
    }
    ctx.data_mut(|d| d.insert_temp(chave, !tem));
}

/// Guarda o acionador enquanto o overlay está aberto (o gestor o esquece ao fechar).
fn lembrar_acionador(ctx: &Context, id: Id) {
    if let Some(a) = overlays::abertos(ctx)
        .iter()
        .find(|o| o.id == id)
        .and_then(|o| o.acionador)
    {
        ctx.data_mut(|d| d.insert_temp(id.with("acionador"), a));
    }
}

/// Marca que o overlay fechou num quadro em que a camada modal ainda estava desenhada (o egui
/// descarta o foco pedido a um widget abaixo dela): o foco volta no quadro seguinte.
fn marcar_devolucao(ctx: &Context, id: Id) {
    ctx.data_mut(|d| d.insert_temp(id.with("devolver"), true));
}

/// Quadro com o overlay fechado: tira-o da pilha e devolve o foco ao acionador, se pendente.
fn devolver_se_fechado(ctx: &Context, id: Id) {
    let estava = overlays::fechar(ctx, id);
    let pendente: bool = ctx
        .data(|d| d.get_temp(id.with("devolver")))
        .unwrap_or(false);
    if estava || pendente {
        ctx.data_mut(|d| d.insert_temp(id.with("devolver"), false));
        if let Some(a) = ctx.data(|d| d.get_temp::<Id>(id.with("acionador"))) {
            ctx.memory_mut(|m| m.request_focus(a));
        }
    }
}

/// Quanto do trabalho já foi feito.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Progresso {
    /// Sem previsão: barra em movimento (parada, se `reduzir_movimento`).
    Indeterminado,
    /// Fração de 0 a 1.
    Determinado(f32),
}

/// Conteúdo de um [`dialogo_de_progresso`].
#[derive(Debug, Clone, Copy)]
pub struct DialogoDeProgresso<'a> {
    /// Título.
    pub titulo: &'a str,
    /// O que está sendo feito agora.
    pub mensagem: &'a str,
    /// Andamento.
    pub progresso: Progresso,
    /// `Some(rótulo)` mostra o botão de cancelar (e Esc cancela); `None` não permite cancelar.
    pub cancelar: Option<&'a str>,
    /// Rótulo do percentual lido por leitor de tela, por exemplo "concluído".
    pub rotulo_percentual: &'a str,
    /// Desliga o movimento da barra indeterminada.
    pub reduzir_movimento: bool,
}

/// O que o diálogo de progresso pediu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDeProgresso {
    /// O usuário cancelou (botão ou Esc); o app deve parar o trabalho. O diálogo já fechou.
    Cancelado,
}

/// Diálogo modal de progresso. `aberto` é do app: ponha `false` ao concluir (o foco volta ao
/// acionador). Cancelável, Esc e o botão devolvem [`EventoDeProgresso::Cancelado`] e fecham.
/// Chame todo quadro.
pub fn dialogo_de_progresso(
    ctx: &Context,
    id: Id,
    aberto: &mut bool,
    d: &DialogoDeProgresso<'_>,
) -> Option<EventoDeProgresso> {
    if !*aberto {
        devolver_se_fechado(ctx, id);
        return None;
    }
    let e = EstiloDs::do_contexto(ctx);
    let mut overlay = Overlay::novo(Camada::Modal, id);
    let nova = !overlays::esta_aberto(ctx, id);
    if nova {
        overlay.acionador = ctx.memory(|m| m.focused());
    }
    if d.cancelar.is_some() {
        overlays::abrir(ctx, overlay);
        overlays::tratar_escape(ctx);
    } else {
        overlays::refletir(ctx, overlay, true);
    }
    lembrar_acionador(ctx, id);
    let mut cancelou = d.cancelar.is_some() && overlays::consumir_fechamento(ctx, id);
    let moldura = Frame::new()
        .fill(e.cor("dialog-bg"))
        .stroke(e.borda())
        .corner_radius(e.raio(4))
        .shadow(e.sombra_popup())
        .inner_margin(Margin::same(e.medidas.inset.round() as i8));
    let largura = e.medidas.altura_controle * 11.0;
    Modal::new(id.with("modal"))
        .backdrop_color(e.cor("color-scrim"))
        .frame(moldura)
        .show(ctx, |ui| {
            ui.set_width(largura);
            ui.label(
                egui::RichText::new(d.titulo)
                    .font(e.fonte_titulo())
                    .color(e.cor("color-text-primary")),
            );
            ui.add_space(e.medidas.vao);
            ui.label(
                egui::RichText::new(d.mensagem)
                    .font(e.fonte_corpo())
                    .color(e.cor("color-text-secondary")),
            );
            ui.add_space(e.medidas.vao_grupo);
            barra_de_progresso(ui, &e, id, d);
            if let Some(rot) = d.cancelar {
                ui.add_space(e.medidas.vao_grupo);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let r = botao_simples(ui, &e, id.with("cancelar"), rot);
                    foco_inicial(ctx, id.with("foco-pendente"), r.id, nova);
                    cancelou |= r.clicked();
                });
            }
        });
    if cancelou {
        *aberto = false;
        overlays::fechar(ctx, id);
        marcar_devolucao(ctx, id);
        return Some(EventoDeProgresso::Cancelado);
    }
    None
}

fn barra_de_progresso(ui: &mut Ui, e: &EstiloDs, id: Id, d: &DialogoDeProgresso<'_>) {
    let h = e.medidas.vao * 2.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    let valor = match d.progresso {
        Progresso::Determinado(f) => f64::from(f.clamp(0.0, 1.0) * 100.0),
        Progresso::Indeterminado => 0.0,
    };
    resp.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::ProgressIndicator,
            true,
            format!("{}: {valor:.0}% {}", d.titulo, d.rotulo_percentual),
        )
    });
    let p = ui.painter();
    let raio = e.raio(4);
    p.rect_filled(rect, raio, e.cor("progress-track"));
    let enchimento = match d.progresso {
        Progresso::Determinado(f) => {
            Rect::from_min_size(rect.min, vec2(rect.width() * f.clamp(0.0, 1.0), h))
        }
        Progresso::Indeterminado => {
            let w = rect.width() * 0.3;
            let t = if d.reduzir_movimento {
                0.35
            } else {
                ui.ctx().request_repaint();
                ((ui.input(|i| i.time) * 0.8).fract() as f32) * 1.3 - 0.3
            };
            let x0 = (rect.left() + t * rect.width()).max(rect.left());
            let x1 = (rect.left() + t * rect.width() + w).min(rect.right());
            Rect::from_min_max(pos2(x0, rect.top()), pos2(x1.max(x0), rect.bottom()))
        }
    };
    if enchimento.width() > 0.0 {
        p.rect_filled(enchimento, raio, e.cor("progress-fill"));
    }
    if let Progresso::Determinado(f) = d.progresso {
        p.text(
            pos2(rect.right(), rect.bottom() + e.medidas.vao),
            Align2::RIGHT_TOP,
            format!("{:.0}%", f.clamp(0.0, 1.0) * 100.0),
            e.fonte_auxiliar(),
            e.cor("color-text-secondary"),
        );
        ui.add_space(e.fonte_auxiliar().size);
    }
    let _ = id;
}

fn botao_simples(ui: &mut Ui, e: &EstiloDs, id: Id, rotulo: &str) -> Response {
    let w = super::comum::largura_do_texto(ui, rotulo, e.fonte_corpo())
        + 2.0 * e.medidas.respiro_controle;
    let (rect, _) = ui.allocate_exact_size(vec2(w, e.medidas.altura_controle), Sense::hover());
    let r = ui.interact(rect, id, Sense::click());
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, rotulo));
    let fundo = if r.is_pointer_button_down_on() {
        e.cor("button-quiet-pressed")
    } else if r.hovered() {
        e.cor("button-quiet-hover")
    } else {
        e.cor("button-secondary-bg")
    };
    let p = ui.painter();
    p.rect_filled(rect, e.raio(2), fundo);
    p.rect_stroke(
        rect,
        e.raio(2),
        Stroke::new(e.medidas.borda, e.cor("button-secondary-border")),
        egui::StrokeKind::Inside,
    );
    p.text(
        rect.center(),
        Align2::CENTER_CENTER,
        rotulo,
        e.fonte_corpo(),
        e.cor("button-fg"),
    );
    e.desenhar_foco(ui, &r, e.raio(2));
    r
}

/// De que borda a folha lateral desliza.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LadoDaFolha {
    /// Borda esquerda.
    Esquerda,
    /// Borda direita.
    #[default]
    Direita,
}

/// Configuração de uma [`folha_lateral`].
#[derive(Debug, Clone, Copy)]
pub struct FolhaLateral<'a> {
    /// Identidade.
    pub id: Id,
    /// Título.
    pub titulo: &'a str,
    /// Nome acessível do botão de fechar.
    pub rotulo_fechar: &'a str,
    /// Borda de origem.
    pub lado: LadoDaFolha,
    /// Largura.
    pub largura: f32,
    /// O controle a que o foco volta ao fechar (padrão: o que tinha o foco ao abrir).
    pub acionador: Option<Id>,
}

/// Folha lateral modal: desliza da borda sobre um véu (`color-scrim`). Esc, o clique no véu e o
/// botão de fechar a fecham (`aberta = false`) e o foco volta ao acionador. Ao abrir, o foco vai
/// ao botão de fechar e o Tab não sai da folha. Chame todo quadro; devolve o que o conteúdo
/// devolveu enquanto aberta.
pub fn folha_lateral<R>(
    ctx: &Context,
    f: &FolhaLateral<'_>,
    aberta: &mut bool,
    conteudo: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let tempo = ctx.global_style().animation_time;
    let t = ctx.animate_bool_with_time(f.id.with("anim"), *aberta, tempo);
    if !*aberta {
        devolver_se_fechado(ctx, f.id);
        return None;
    }
    let e = EstiloDs::do_contexto(ctx);
    let id_fechar = f.id.with("fechar");
    let nova = !overlays::esta_aberto(ctx, f.id);
    if nova {
        let mut o = Overlay::novo(Camada::Modal, f.id);
        o.acionador = f.acionador.or_else(|| ctx.memory(|m| m.focused()));
        overlays::abrir(ctx, o);
    }
    lembrar_acionador(ctx, f.id);
    overlays::tratar_escape(ctx);
    let mut fechar = overlays::consumir_fechamento(ctx, f.id);
    let (ancora, sinal) = match f.lado {
        LadoDaFolha::Direita => (Align2::RIGHT_TOP, 1.0),
        LadoDaFolha::Esquerda => (Align2::LEFT_TOP, -1.0),
    };
    let desloc = sinal * (1.0 - t) * f.largura;
    let altura = ctx.content_rect().height();
    let moldura = Frame::new()
        .fill(e.cor("sheet-bg"))
        .stroke(e.borda())
        .shadow(e.sombra_popup())
        .inner_margin(Margin::same(e.medidas.inset.round() as i8));
    let area = Modal::default_area(f.id.with("area")).anchor(ancora, vec2(desloc, 0.0));
    let m = Modal::new(f.id.with("modal"))
        .area(area)
        .backdrop_color(e.cor("color-scrim").gamma_multiply(t))
        .frame(moldura)
        .show(ctx, |ui| {
            ui.set_width(f.largura - 2.0 * e.medidas.inset);
            ui.set_min_height(altura - 2.0 * e.medidas.inset);
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(f.titulo)
                        .font(e.fonte_titulo())
                        .color(e.cor("color-text-primary")),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let x = botao_simples(ui, &e, id_fechar, f.rotulo_fechar);
                    foco_inicial(ctx, f.id.with("foco-pendente"), id_fechar, nova);
                    fechar |= x.clicked();
                });
            });
            ui.add_space(e.medidas.vao_grupo);
            conteudo(ui)
        });
    if m.backdrop_response.clicked() {
        fechar = true;
    }
    if fechar {
        *aberta = false;
        overlays::fechar(ctx, f.id);
        marcar_devolucao(ctx, f.id);
    }
    Some(m.inner)
}
