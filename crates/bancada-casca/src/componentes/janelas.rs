//! Diálogo de confirmação (modal) e janela de ferramentas (não modal).

use super::{ALTURA_COMPACTA, EstiloBotao, GRADE, Tinta, botao_de_texto};
use crate::tema::TemaAtivo;
use egui::{Align, Align2, Context, Frame, Id, Key, Layout, Margin, RichText, Ui, vec2};

/// Um botão do [`DialogoDeConfirmacao`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BotaoDoDialogo {
    /// Id devolvido quando o botão é acionado.
    pub id: String,
    /// Rótulo.
    pub rotulo: String,
    /// Aparência.
    pub estilo: EstiloBotao,
    /// O Esc aciona este botão (um só: o Cancelar).
    pub cancela: bool,
}

impl BotaoDoDialogo {
    /// Botão com `id` e `rotulo` no estilo padrão.
    pub fn novo(id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            estilo: EstiloBotao::Padrao,
            cancela: false,
        }
    }

    /// Botão primário (ação principal).
    #[must_use]
    pub fn primario(mut self) -> Self {
        self.estilo = EstiloBotao::Primario;
        self
    }

    /// Botão quieto.
    #[must_use]
    pub fn quieto(mut self) -> Self {
        self.estilo = EstiloBotao::Quieto;
        self
    }

    /// O Esc aciona este botão.
    #[must_use]
    pub fn cancela(mut self) -> Self {
        self.cancela = true;
        self
    }
}

/// Diálogo de confirmação modal (véu `scrim`): título, texto e botões. `mostrar` devolve o id do
/// botão acionado, ou o do botão marcado `cancela` quando o usuário aperta Esc. O estado
/// (aberto ou não) é do app: chame `mostrar` enquanto o diálogo deve estar na tela e pare quando
/// ele devolver `Some`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DialogoDeConfirmacao {
    /// Título.
    pub titulo: String,
    /// Texto.
    pub texto: String,
    /// Botões, da esquerda para a direita (o primário costuma ser o último).
    pub botoes: Vec<BotaoDoDialogo>,
}

impl DialogoDeConfirmacao {
    /// Desenha o diálogo.
    pub fn mostrar(&self, ctx: &Context) -> Option<String> {
        let t = Tinta::do_contexto(ctx);
        let veu = TemaAtivo::paleta_do_contexto(ctx)
            .map_or(egui::Color32::from_black_alpha(110), |p| p.veu);
        let mut escolhido: Option<String> = None;
        let modal = egui::Modal::new(Id::new(("bancada-dialogo", &self.titulo)))
            .backdrop_color(veu)
            .frame(
                Frame::new()
                    .fill(t.superficie_1)
                    .stroke(egui::Stroke::new(1.0, t.borda_forte))
                    .corner_radius(t.raio_l + 2)
                    .inner_margin(Margin::same(20)),
            )
            .show(ctx, |ui| {
                ui.set_width(360.0);
                ui.label(
                    RichText::new(&self.titulo)
                        .size(16.0)
                        .strong()
                        .color(t.normal),
                );
                ui.add_space(2.0 * GRADE);
                ui.label(RichText::new(&self.texto).color(t.suave));
                ui.add_space(4.0 * GRADE);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for b in self.botoes.iter().rev() {
                        if botao_de_texto(ui, &b.rotulo, b.estilo).clicked() {
                            escolhido = Some(b.id.clone());
                        }
                    }
                });
            });
        if escolhido.is_none()
            && (modal.should_close() || ctx.input(|i| i.key_pressed(Key::Escape)))
        {
            escolhido = self.botoes.iter().find(|b| b.cancela).map(|b| b.id.clone());
        }
        escolhido
    }
}

/// Onde uma [`JanelaDeFerramentas`] aparece pela primeira vez.
pub fn ancora_da_janela(ancora: Align2) -> Align2 {
    ancora
}

/// Descrição de uma janela de ferramentas (diálogo **não modal**: sem véu e sem prender o
/// teclado; o usuário continua usando o resto do app).
#[derive(Debug, Clone, PartialEq)]
pub struct JanelaDeFerramentas<'a> {
    /// Identidade; a posição fica na memória do egui, por id.
    pub id: &'a str,
    /// Título.
    pub titulo: &'a str,
    /// Linha pequena sob o título (o alvo, por exemplo).
    pub subtitulo: Option<&'a str>,
    /// Largura, em pontos.
    pub largura: f32,
    /// Canto da primeira abertura.
    pub ancora: Align2,
}

/// Mostra a janela de ferramentas enquanto `aberta`. O botão de fechar põe `aberta = false`; o
/// Esc fecha **só** quando o foco está na janela (nenhum campo de fora com o foco e a janela
/// por cima). Devolve o que o conteúdo devolveu.
pub fn janela_de_ferramentas<R>(
    ctx: &Context,
    janela: &JanelaDeFerramentas<'_>,
    aberta: &mut bool,
    conteudo: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    if !*aberta {
        return None;
    }
    let t = Tinta::do_contexto(ctx);
    let id = Id::new(("bancada-janela", janela.id));
    let mut fechar = false;
    let moldura = Frame::new()
        .fill(t.superficie_1)
        .stroke(egui::Stroke::new(1.0, t.borda_forte))
        .corner_radius(t.raio_l)
        .inner_margin(Margin::same(12))
        .shadow(egui::epaint::Shadow {
            offset: [0, 6],
            blur: 16,
            spread: 0,
            color: egui::Color32::from_black_alpha(56),
        });
    let r = egui::Window::new(janela.titulo)
        .id(id)
        .title_bar(false)
        .collapsible(false)
        .resizable(false)
        .anchor(janela.ancora, vec2(-16.0, 16.0) * sinal(janela.ancora))
        .fixed_size(vec2(janela.largura, 0.0))
        .frame(moldura)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        RichText::new(janela.titulo)
                            .size(14.0)
                            .strong()
                            .color(t.normal),
                    );
                    if let Some(s) = janela.subtitulo {
                        ui.label(RichText::new(s).size(11.0).color(t.suave));
                    }
                });
                ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
                    let x = ui.allocate_response(
                        vec2(ALTURA_COMPACTA, ALTURA_COMPACTA),
                        egui::Sense::click(),
                    );
                    x.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, "×")
                    });
                    if x.hovered() {
                        ui.painter().rect_filled(x.rect, t.raio_m, t.superficie_3);
                    }
                    ui.painter().text(
                        x.rect.center(),
                        Align2::CENTER_CENTER,
                        "×",
                        egui::FontId::proportional(16.0),
                        t.suave,
                    );
                    if x.clicked() {
                        fechar = true;
                    }
                });
            });
            ui.add_space(2.0 * GRADE);
            conteudo(ui)
        });
    let r = r?;
    // Esc fecha só com o foco na janela: a janela é a camada de cima e o foco do teclado, se
    // houver, está num widget dentro dela.
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        let rect = r.response.rect;
        let foco_dentro = ctx.memory(|m| m.focused()).is_none_or(|f| {
            ctx.read_response(f)
                .is_some_and(|resp| rect.contains(resp.rect.center()))
        });
        let por_cima = ctx.top_layer_id() == Some(r.response.layer_id);
        if foco_dentro && por_cima && !crate::componentes::popover::algum_popover_aberto(ctx) {
            fechar = true;
        }
    }
    if fechar {
        *aberta = false;
    }
    r.inner
}

fn sinal(a: Align2) -> egui::Vec2 {
    vec2(
        if a.x() == Align::Max { 1.0 } else { -1.0 },
        if a.y() == Align::Max { -1.0 } else { 1.0 },
    )
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::componentes::testes::{executar, tecla};

    fn dialogo() -> DialogoDeConfirmacao {
        DialogoDeConfirmacao {
            titulo: "Fechar o documento?".to_owned(),
            texto: "Há alterações não salvas.".to_owned(),
            botoes: vec![
                BotaoDoDialogo::novo("cancelar", "Cancelar")
                    .quieto()
                    .cancela(),
                BotaoDoDialogo::novo("descartar", "Descartar"),
                BotaoDoDialogo::novo("salvar", "Salvar").primario(),
            ],
        }
    }

    #[test]
    fn esc_aciona_o_cancelar() {
        let ctx = egui::Context::default();
        let d = dialogo();
        let mut resultado = None;
        executar(&ctx, |_| {
            resultado = resultado.take().or(d.mostrar(&ctx));
        });
        assert_eq!(resultado, None);
        tecla(&ctx, Key::Escape, |_| {
            resultado = resultado.take().or(d.mostrar(&ctx));
        });
        assert_eq!(resultado.as_deref(), Some("cancelar"));
    }

    #[test]
    fn esc_sem_botao_de_cancelar_nao_devolve_nada() {
        let ctx = egui::Context::default();
        let mut d = dialogo();
        d.botoes.iter_mut().for_each(|b| b.cancela = false);
        let mut resultado = None;
        tecla(&ctx, Key::Escape, |_| {
            resultado = resultado.take().or(d.mostrar(&ctx));
        });
        assert_eq!(resultado, None);
    }

    #[test]
    fn janela_de_ferramentas_fecha_pelo_esc_e_nao_prende_o_resto() {
        let ctx = egui::Context::default();
        let mut aberta = true;
        let j = JanelaDeFerramentas {
            id: "param",
            titulo: "Parâmetros",
            subtitulo: Some("z = f(x; y)"),
            largura: 280.0,
            ancora: Align2::RIGHT_TOP,
        };
        let mut chamadas = 0;
        executar(&ctx, |_| {
            janela_de_ferramentas(&ctx, &j, &mut aberta, |ui| {
                chamadas += 1;
                ui.label("conteúdo");
            });
        });
        assert!(aberta && chamadas > 0);
        tecla(&ctx, Key::Escape, |_| {
            janela_de_ferramentas(&ctx, &j, &mut aberta, |ui| {
                ui.label("conteúdo");
            });
        });
        assert!(!aberta);
        // Fechada: o conteúdo não é desenhado.
        let n = chamadas;
        executar(&ctx, |_| {
            janela_de_ferramentas(&ctx, &j, &mut aberta, |_| {
                chamadas += 1;
            });
        });
        assert_eq!(chamadas, n);
    }
}
