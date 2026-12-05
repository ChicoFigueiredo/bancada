//! Banner: faixa no topo do conteúdo com tom, ícone, mensagem, ação e fechar.

use super::comum::{Urgencia, anunciar, botao, icone};
use super::estado::EstadoDeFeedback;
use crate::componentes::estilo::EstiloDs;
use crate::icones::FamiliaDeIcones;
use egui::{Key, RichText, Sense, Ui, WidgetInfo, WidgetType, vec2};

/// O que aconteceu com o banner neste quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDeBanner {
    /// Nada.
    Nenhum,
    /// O botão de ação foi acionado.
    Acao,
    /// O usuário dispensou o banner (botão fechar ou Escape com o foco nele). O app para de
    /// desenhá-lo e guarda a dispensa, se quiser que não volte.
    Fechar,
}

/// Banner. **Persistente** (sem [`Banner::dispensavel`]): some só quando a causa some, como
/// "sem conexão". **Dispensável**: ganha o botão fechar.
#[derive(Debug, Clone)]
pub struct Banner<'a> {
    estado: EstadoDeFeedback,
    mensagem: &'a str,
    titulo: &'a str,
    acao: &'a str,
    rotulo_fechar: &'a str,
    icones: Option<&'a FamiliaDeIcones>,
    anunciar: bool,
}

impl<'a> Banner<'a> {
    /// Banner com o estado e a mensagem (o texto diz o que houve; a cor só reforça).
    #[must_use]
    pub fn novo(estado: EstadoDeFeedback, mensagem: &'a str) -> Self {
        Self {
            estado,
            mensagem,
            titulo: "",
            acao: "",
            rotulo_fechar: "",
            icones: None,
            anunciar: true,
        }
    }

    /// Título em negrito acima da mensagem.
    #[must_use]
    pub fn titulo(mut self, titulo: &'a str) -> Self {
        self.titulo = titulo;
        self
    }

    /// Botão de ação com verbo e objeto ("Tentar de novo", "Ver detalhes").
    #[must_use]
    pub fn acao(mut self, rotulo: &'a str) -> Self {
        self.acao = rotulo;
        self
    }

    /// Torna o banner dispensável; `rotulo_fechar` é o nome acessível do botão ("Dispensar aviso").
    #[must_use]
    pub fn dispensavel(mut self, rotulo_fechar: &'a str) -> Self {
        self.rotulo_fechar = rotulo_fechar;
        self
    }

    /// Ícones do estado e do botão fechar (família do app ou `FamiliaDeIcones::base()`).
    #[must_use]
    pub fn icones(mut self, icones: &'a FamiliaDeIcones) -> Self {
        self.icones = Some(icones);
        self
    }

    /// Não declara a região ao vivo (para banners já presentes ao abrir a tela).
    #[must_use]
    pub fn sem_anuncio(mut self) -> Self {
        self.anunciar = false;
        self
    }

    /// Desenha o banner na largura disponível.
    pub fn mostrar(self, ui: &mut Ui) -> EventoDeBanner {
        let e = EstiloDs::do_contexto(ui.ctx());
        let forte = e.cor(self.estado.token());
        let mut evento = EventoDeBanner::Nenhum;
        let id = ui.id().with(("banner", self.mensagem));
        let margem = e.medidas.inset.round().clamp(0.0, 127.0) as i8;
        let r = egui::Frame::new()
            .fill(e.cor(self.estado.token_suave()))
            .stroke(egui::Stroke::new(e.medidas.borda, forte))
            .corner_radius(e.raio(2))
            .inner_margin(egui::Margin::symmetric(margem, (margem / 2).max(4)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = e.medidas.vao_grupo;
                    if let Some(icones) = self.icones
                        && let Some(i) = icone(ui.ctx(), icones, self.estado.icone(), 18.0, forte)
                    {
                        ui.label(i);
                    }
                    let reserva = self.largura_dos_botoes(ui, &e);
                    ui.vertical(|ui| {
                        ui.set_max_width((ui.available_width() - reserva).max(120.0));
                        if !self.titulo.is_empty() {
                            ui.label(
                                RichText::new(self.titulo)
                                    .strong()
                                    .color(e.cor("color-text-primary")),
                            );
                        }
                        ui.label(RichText::new(self.mensagem).color(e.cor("color-text-primary")));
                    });
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        if !self.rotulo_fechar.is_empty() && self.botao_fechar(ui, &e) {
                            evento = EventoDeBanner::Fechar;
                        }
                        if !self.acao.is_empty() && botao(ui, self.acao, false, true, "").clicked()
                        {
                            evento = EventoDeBanner::Acao;
                        }
                    });
                });
            })
            .response;
        let nome = format!("{} {}", self.titulo, self.mensagem);
        r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, nome.trim()));
        if self.anunciar {
            let urgencia = if self.estado == EstadoDeFeedback::Perigo {
                Urgencia::Assertiva
            } else {
                Urgencia::Gentil
            };
            anunciar(ui, id, nome.trim(), urgencia);
        }
        evento
    }

    fn largura_dos_botoes(&self, ui: &Ui, e: &EstiloDs) -> f32 {
        let mut w = 0.0;
        if !self.acao.is_empty() {
            let g = ui.painter().layout_no_wrap(
                self.acao.to_owned(),
                e.fonte_corpo(),
                egui::Color32::PLACEHOLDER,
            );
            w += g.size().x + 2.0 * e.medidas.respiro_controle + e.medidas.vao_grupo;
        }
        if !self.rotulo_fechar.is_empty() {
            w += e.medidas.altura_controle + e.medidas.vao_grupo;
        }
        w
    }

    /// O botão fechar (ícone, ou "×" sem a fonte de ícones). `true` ao acionar.
    fn botao_fechar(&self, ui: &mut Ui, e: &EstiloDs) -> bool {
        let lado = e.medidas.altura_controle;
        let (rect, resp) = ui.allocate_exact_size(vec2(lado, lado), Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, self.rotulo_fechar));
        let raio = e.raio(2);
        if ui.is_rect_visible(rect) {
            if resp.is_pointer_button_down_on() {
                ui.painter()
                    .rect_filled(rect, raio, e.cor("button-quiet-pressed"));
            } else if resp.hovered() {
                ui.painter()
                    .rect_filled(rect, raio, e.cor("button-quiet-hover"));
            }
            let cor = e.cor("button-fg");
            let glifo = self
                .icones
                .and_then(|i| icone(ui.ctx(), i, "fechar", 16.0, cor))
                .unwrap_or_else(|| RichText::new("\u{d7}").size(18.0).color(cor));
            ui.put(rect, egui::Label::new(glifo).selectable(false));
            e.desenhar_foco(ui, &resp, raio);
        }
        resp.clicked() || (resp.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)))
    }
}
