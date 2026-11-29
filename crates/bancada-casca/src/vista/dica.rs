//! A dica rica das Ações: título em negrito com o atalho num chip, a descrição, o motivo numa
//! faixa do Tom e o KeyTip no rodapé. Vale para o botão do Ribbon (de qualquer tamanho), a Barra
//! de Acesso Rápido, o botão do grupo recolhido e o lançador do grupo.
//!
//! O texto da dica continua indo para o `WidgetInfo` do botão (ver `estados::informar`), então
//! quem usa leitor de tela não depende do tooltip aparecer.

use crate::acoes::{Acao, EstadoChave, TipoAcao};
use crate::app::Tom;
use crate::i18n::TextosFixos;
use crate::tema::{Paleta, faixa_de_tom};
use egui::{
    CornerRadius, FontFamily, FontId, Frame, Margin, Response, RichText, TextStyle, Ui,
    text::LayoutJob,
};

/// Largura máxima do texto da descrição, em pontos.
const LARGURA_MAXIMA: f32 = 280.0;
/// Espaço entre o título e o chip do atalho.
const FOLGA_TITULO: f32 = 12.0;

/// O que a dica mostra. Cada parte vazia some.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ConteudoDica {
    pub titulo: String,
    /// O atalho de teclado, no chip à direita do título ("Ctrl+N").
    pub atalho: String,
    pub descricao: String,
    /// O motivo (Ação desabilitada ou Chave em Atencao/Erro) e o Tom da faixa.
    pub motivo: Option<(Tom, String)>,
    /// As letras do KeyTip; o rodapé diz "Alt, depois X".
    pub keytip: String,
}

impl ConteudoDica {
    pub(crate) fn da_acao(acao: &Acao) -> Self {
        let motivo = if let Some(m) = acao.motivo() {
            Some((Tom::Aviso, m.to_owned()))
        } else if acao.tipo == TipoAcao::Chave {
            match &acao.estado_chave {
                EstadoChave::Atencao(m) => Some((Tom::Aviso, m.clone())),
                EstadoChave::Erro(m) => Some((Tom::Perigo, m.clone())),
                _ => None,
            }
        } else {
            None
        };
        Self {
            titulo: acao.rotulo.clone(),
            atalho: acao.atalho.map(|a| a.to_string()).unwrap_or_default(),
            descricao: acao.dica.clone(),
            motivo,
            keytip: acao.keytip.clone(),
        }
    }

    /// O botão de um grupo recolhido: o nome do grupo e "Abre o grupo".
    pub(crate) fn do_grupo(rotulo: &str, t: &TextosFixos) -> Self {
        Self {
            titulo: rotulo.to_owned(),
            descricao: t.abre_o_grupo.clone(),
            ..Self::default()
        }
    }
}

/// O rodapé do KeyTip ("Alt, depois X" em pt-BR; o texto vem do Fluent).
pub(crate) fn texto_do_keytip(letras: &str, t: &TextosFixos) -> String {
    t.rodape_do_keytip(letras)
}

/// A dica rica da Ação, no hover do botão. Já devolve a resposta.
pub(crate) fn dica_da_acao(resp: Response, acao: &Acao, p: &Paleta) -> Response {
    dica_rica(resp, ConteudoDica::da_acao(acao), *p)
}

/// Mostra a dica rica com o `conteudo` quando o ponteiro repousa sobre `resp`. O atraso e a
/// janela de graça entre botões vizinhos são do estilo do tema (`interaction.tooltip_*`).
pub(crate) fn dica_rica(resp: Response, conteudo: ConteudoDica, p: Paleta) -> Response {
    resp.on_hover_ui(|ui| desenhar(ui, &conteudo, &p))
}

/// O desenho da dica; separado para a cena de captura poder abri-lo sem ponteiro de verdade.
pub(crate) fn desenhar(ui: &mut Ui, c: &ConteudoDica, p: &Paleta) {
    let fonte = ui
        .style()
        .text_styles
        .get(&TextStyle::Body)
        .cloned()
        .unwrap_or_else(|| FontId::proportional(14.0));
    // A largura é a do conteúdo, até o máximo: dica curta não vira uma faixa de 280.
    let descricao_w = if c.descricao.is_empty() {
        0.0
    } else {
        ui.painter()
            .layout(c.descricao.clone(), fonte.clone(), p.tinta, LARGURA_MAXIMA)
            .size()
            .x
    };
    let titulo_w = {
        let mut f = fonte.clone();
        f.size += 1.0;
        let t = ui
            .painter()
            .layout_job(LayoutJob::simple_singleline(c.titulo.clone(), f, p.tinta));
        // A tinta forte é um pouco mais larga que o corpo.
        let chip_w = if c.atalho.is_empty() {
            0.0
        } else {
            let m = ui.painter().layout_no_wrap(
                c.atalho.clone(),
                FontId::new(11.5, FontFamily::Monospace),
                p.tinta,
            );
            FOLGA_TITULO + m.size().x + 12.0
        };
        t.size().x * 1.1 + chip_w
    };
    let largura = descricao_w.max(titulo_w).clamp(120.0, LARGURA_MAXIMA);
    ui.set_max_width(LARGURA_MAXIMA);
    ui.set_min_width(largura);
    ui.spacing_mut().item_spacing.y = 6.0;

    let corpo = fonte.size;
    ui.horizontal(|ui| {
        // A família não tem peso negrito: o título se destaca pela tinta forte e por um ponto a mais.
        ui.label(
            RichText::new(&c.titulo)
                .strong()
                .size(corpo + 1.0)
                .color(p.tinta),
        );
        if !c.atalho.is_empty() {
            ui.add_space(FOLGA_TITULO);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                chip(ui, &c.atalho, p);
            });
        }
    });
    if !c.descricao.is_empty() {
        ui.add(egui::Label::new(RichText::new(&c.descricao).color(p.tinta)).wrap());
    }
    if let Some((tom, motivo)) = &c.motivo {
        faixa_de_tom(ui, *tom, motivo);
    }
    if !c.keytip.is_empty() {
        let textos = TextosFixos::do_contexto(ui.ctx());
        ui.label(
            RichText::new(texto_do_keytip(&c.keytip, &textos))
                .small()
                .color(p.tinta_suave),
        );
    }
}

/// O chip do atalho: fonte monoespaçada pequena, fundo `superficie_3`, cantos arredondados.
fn chip(ui: &mut Ui, texto: &str, p: &Paleta) {
    Frame::new()
        .fill(p.superficie_3)
        .corner_radius(CornerRadius::same(4))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(
                RichText::new(texto)
                    .font(FontId::new(11.5, FontFamily::Monospace))
                    .color(p.tinta),
            );
        });
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::acoes::Acao;

    #[test]
    fn conteudo_da_acao_comum() {
        let a = Acao::nova("a", "Novo item")
            .atalho(crate::atalhos::Atalho::ctrl(egui::Key::N))
            .keytip("N");
        let c = ConteudoDica::da_acao(&a);
        assert_eq!(c.titulo, "Novo item");
        assert_eq!(c.atalho, "Ctrl+N");
        assert_eq!(c.keytip, "N");
        assert!(c.motivo.is_none());
    }

    #[test]
    fn motivo_da_desabilitada_e_aviso() {
        let a = Acao::nova("a", "Copiar").desabilitada("Selecione um item");
        let c = ConteudoDica::da_acao(&a);
        assert_eq!(c.motivo, Some((Tom::Aviso, "Selecione um item".into())));
    }

    #[test]
    fn motivo_da_chave_segue_o_estado() {
        let e = Acao::nova("a", "Origem").chave(EstadoChave::Erro("sem rede".into()));
        assert_eq!(
            ConteudoDica::da_acao(&e).motivo,
            Some((Tom::Perigo, "sem rede".into()))
        );
        let w = Acao::nova("a", "Vigia").chave(EstadoChave::Atencao("pausada".into()));
        assert_eq!(
            ConteudoDica::da_acao(&w).motivo,
            Some((Tom::Aviso, "pausada".into()))
        );
        let l = Acao::nova("a", "Vigia").chave(EstadoChave::Ligada);
        assert!(ConteudoDica::da_acao(&l).motivo.is_none());
    }

    #[test]
    fn dica_do_grupo_recolhido_e_o_keytip() {
        let c = ConteudoDica::do_grupo("Exibição", &TextosFixos::default());
        assert_eq!(
            (c.titulo.as_str(), c.descricao.as_str()),
            ("Exibição", "Abre o grupo")
        );
        assert_eq!(
            texto_do_keytip("DS", &TextosFixos::default()),
            "Alt, depois DS"
        );
    }
}
