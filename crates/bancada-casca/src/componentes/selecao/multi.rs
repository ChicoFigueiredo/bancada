//! [`MultiSelect`]: campo com os valores como chips removíveis e lista com caixas de seleção.

use super::chips::{
    AspectoDoChip, ChipMedido, ConteudoDoChip, altura_do_chip, medir_chip, pintar_chip, rect_do_x,
};
use super::popup::{
    AspectoDoCampo, EstadoPopup, ItemPopup, Teclas, clique_do_mouse, clique_fora, devolver_foco,
    navegar, perdeu_o_foco, pintar_campo, pintar_seta, pintar_truncado, popup_de_linhas,
    rodape_do_campo, rotulo_do_campo, travar_teclas,
};
use super::{
    Comuns, EventoSelecao, Linha, Opcao, RespostaSelecao, avisar_removidas, montar_linhas,
};
use crate::componentes::estilo::EstiloDs;
use egui::{Id as IdDoWidget, Rect, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};
use std::hash::Hash;

/// Máximo de linhas de chips no campo; o resto vira "+N".
const MAX_LINHAS_DE_CHIPS: usize = 3;

/// A disposição dos chips no campo.
struct Disposicao {
    /// Retângulo de cada chip (`None` = escondido atrás do "+N").
    chips: Vec<Option<Rect>>,
    altura: f32,
    escondidos: usize,
    mais: Option<Rect>,
}

#[allow(clippy::too_many_arguments)]
fn dispor(
    medidos: &[ChipMedido],
    origem: egui::Pos2,
    largura: f32,
    reservado_direita: f32,
    e: &EstiloDs,
    altura_chip: f32,
    largura_mais: f32,
) -> Disposicao {
    let vao = e.medidas.vao;
    let esquerda = origem.x + vao;
    let direita = origem.x + largura - reservado_direita;
    let tentar = |reserva_ultima: f32, corta: bool| {
        let (mut x, mut linha) = (esquerda, 0usize);
        let mut rects = Vec::with_capacity(medidos.len());
        for m in medidos {
            let limite = if linha + 1 == MAX_LINHAS_DE_CHIPS && corta {
                direita - reserva_ultima
            } else {
                direita
            };
            if x + m.largura > limite && x > esquerda {
                linha += 1;
                x = esquerda;
            }
            if corta && linha >= MAX_LINHAS_DE_CHIPS {
                rects.push(None);
                continue;
            }
            let topo = origem.y + vao + linha as f32 * (altura_chip + vao);
            let l = m.largura.min(direita - esquerda);
            rects.push(Some(Rect::from_min_size(
                pos2(x, topo),
                vec2(l, altura_chip),
            )));
            x += l + vao;
        }
        (rects, linha + 1)
    };
    let (rects, linhas) = tentar(0.0, false);
    let (rects, linhas, corta) = if linhas > MAX_LINHAS_DE_CHIPS {
        let (r, l) = tentar(largura_mais + vao, true);
        (r, l.min(MAX_LINHAS_DE_CHIPS), true)
    } else {
        (rects, linhas, false)
    };
    let escondidos = rects.iter().filter(|r| r.is_none()).count();
    let linhas = if medidos.is_empty() { 1 } else { linhas };
    let altura = (linhas as f32 * (altura_chip + vao) + vao).max(e.medidas.altura_controle);
    let mais = (corta && escondidos > 0).then(|| {
        let topo = origem.y + vao + (MAX_LINHAS_DE_CHIPS - 1) as f32 * (altura_chip + vao);
        Rect::from_min_size(
            pos2(direita - largura_mais, topo),
            vec2(largura_mais, altura_chip),
        )
    });
    Disposicao {
        chips: rects,
        altura,
        escondidos,
        mais,
    }
}

/// Multi-select: o campo mostra os valores como chips removíveis; o popup tem caixas de seleção e
/// fica aberto enquanto se marca. O app guarda os `id`s (`Vec<Id>`, na ordem escolhida).
///
/// Eventos: [`EventoSelecao::Marcada`], [`EventoSelecao::Desmarcada`] (também ao remover o
/// chip) e [`EventoSelecao::Removida`] (valor guardado que não existe mais: o chip continua, em
/// `color-warning` com o texto "removida", e some só quando o usuário o remove).
///
/// Teclado: Enter, Espaço, ↑ ou ↓ abrem; ↑/↓/Home/End/PgUp/PgDn movem a linha ativa; Espaço ou
/// Enter marcam/desmarcam; Backspace remove o último chip; Esc fecha; digitar busca pelo início.
#[derive(Debug)]
pub struct MultiSelect<'a, Id> {
    salt: IdDoWidget,
    opcoes: &'a [Opcao<Id>],
    valores: &'a mut Vec<Id>,
    persistidos: &'a [(Id, String)],
    c: Comuns<'a>,
}

impl<'a, Id: Clone + PartialEq + Hash> MultiSelect<'a, Id> {
    /// Multi-select com `salt`, `opcoes` e os valores guardados pelo app.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        opcoes: &'a [Opcao<Id>],
        valores: &'a mut Vec<Id>,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-multiselect", salt)),
            opcoes,
            valores,
            persistidos: &[],
            c: Comuns::default(),
        }
    }

    metodos_comuns!();

    /// Os rótulos que o app guardou junto dos valores (para as opções que sumirem).
    #[must_use]
    pub fn rotulos_persistidos(mut self, persistidos: &'a [(Id, String)]) -> Self {
        self.persistidos = persistidos;
        self
    }

    /// Desenha o campo e (aberto) o popup.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            opcoes,
            valores,
            persistidos,
            c,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let habilitado = c.desabilitado.is_none();
        let editavel = habilitado && !c.somente_leitura;
        let linhas = montar_linhas(opcoes, valores, persistidos, c.textos);
        let mut eventos: Vec<EventoSelecao<Id>> = avisar_removidas(&ctx, id, &linhas)
            .into_iter()
            .map(EventoSelecao::Removida)
            .collect();
        let mut st = EstadoPopup::ler(&ctx, id);
        let habil: Vec<bool> = linhas.iter().map(Linha::habilitada).collect();
        let marcada = |valores: &[Id], l: &Linha<Id>| valores.contains(&l.id);

        // Medida e disposição dos chips (na ordem em que o usuário escolheu).
        let selecionadas: Vec<usize> = valores
            .iter()
            .filter_map(|v| linhas.iter().position(|l| &l.id == v))
            .collect();
        let largura = c.largura.unwrap_or(e.medidas.altura_controle * 12.0).min(
            crate::componentes::estilo::largura_visivel(ui).max(e.medidas.altura_controle * 3.0),
        );
        let reservado = e.medidas.respiro_controle * 2.0 + e.medidas.icone_p;
        let altura_chip = altura_do_chip(&e);
        let conteudos: Vec<ConteudoDoChip<'_>> = selecionadas
            .iter()
            .map(|&i| ConteudoDoChip {
                rotulo: &linhas[i].rotulo,
                icone: linhas[i].icone.as_deref(),
                removida: linhas[i].removida.then_some(c.textos.removida.as_str()),
                removivel: editavel,
                marca: false,
            })
            .collect();
        let medidos: Vec<ChipMedido> = conteudos
            .iter()
            .map(|k| {
                medir_chip(
                    ui,
                    &e,
                    k,
                    largura - reservado - e.medidas.vao * 2.0,
                    e.cor("field-fg"),
                )
            })
            .collect();
        let texto_mais = |n: usize| format!("+{n}");
        let largura_mais = ui
            .painter()
            .layout_no_wrap(
                texto_mais(valores.len()),
                e.fonte_auxiliar(),
                e.cor("field-fg"),
            )
            .size()
            .x
            + e.medidas.vao * 2.0;

        crate::componentes::estilo::caber_na_linha(
            ui,
            c.largura.unwrap_or(e.medidas.altura_controle * 8.0),
        );

        let (rect, mut resp, disp) = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
                if c.rotulo_visivel {
                    rotulo_do_campo(ui, &e, c.rotulo, !habilitado);
                }
                let origem = ui.cursor().min;
                let disp = dispor(
                    &medidos,
                    origem,
                    largura,
                    reservado,
                    &e,
                    altura_chip,
                    largura_mais,
                );
                let (rect, _) = ui.allocate_exact_size(vec2(largura, disp.altura), Sense::hover());
                let mut r = ui.interact(
                    rect,
                    id,
                    if editavel {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                if let Some(m) = c.desabilitado {
                    r = r.on_hover_text(m);
                }
                rodape_do_campo(ui, &e, c.ajuda, c.erro);
                (rect, r, disp)
            })
            .inner;

        let x_de = |i: usize| disp.chips[i].map(|r| rect_do_x(&e, r));
        let mut remover: Option<usize> = None; // posição em `selecionadas`
        if clique_do_mouse(&resp) && editavel {
            let pos = resp.interact_pointer_pos();
            let no_x = pos.and_then(|p| {
                (0..selecionadas.len())
                    .find(|&i| x_de(i).is_some_and(|x| x.expand(2.0).contains(p)))
            });
            match no_x {
                Some(i) => remover = Some(i),
                None if st.aberto => st.fechar(),
                None => st.abrir(habil.iter().position(|h| *h)),
            }
            resp.request_focus();
        }

        let tem_foco = resp.has_focus();
        let mut alternar: Option<usize> = None;
        if tem_foco && editavel {
            let agora = ctx.input(|i| i.time);
            let digitando = st.busca.digitando(agora);
            let t = Teclas::consumir(ui, false, st.aberto);
            st.busca.alimentar(ui);
            if st.aberto {
                navegar(&mut st, &t, &habil, c.linhas);
                if t.escape {
                    st.fechar();
                }
                if t.enter || (t.espaco && !digitando) {
                    alternar = st.ativo;
                }
            } else if t.baixo || t.cima || t.enter || (t.espaco && !digitando) {
                st.abrir(habil.iter().position(|h| *h));
            }
            if t.apagar && !selecionadas.is_empty() {
                remover = Some(selecionadas.len() - 1);
            }
            if let Some(q) = st.busca.pronta(&ctx)
                && let Some(i) = super::busca::achar(&linhas, &q, st.ativo)
            {
                if !st.aberto {
                    st.abrir(Some(i));
                }
                st.ativo = Some(i);
                st.rolar = true;
            }
        }
        if st.aberto && (clique_fora(&ctx, rect, st.rect) || perdeu_o_foco(&ctx, &st, tem_foco)) {
            st.fechar();
        }

        if st.aberto {
            let itens: Vec<ItemPopup<'_>> = linhas
                .iter()
                .map(|l| ItemPopup {
                    rotulo: &l.rotulo,
                    icone: l.icone.as_deref(),
                    marcada: marcada(valores, l),
                    caixa: true,
                    motivo: l.motivo.as_deref(),
                    etiqueta: l.removida.then_some(c.textos.removida.as_str()),
                })
                .collect();
            let (clicada, area) = popup_de_linhas(
                &ctx,
                id,
                rect,
                &itens,
                st.ativo,
                st.rolar,
                Some(&c.textos.sem_resultados),
                c.linhas,
                &e,
            );
            st.rect = Some(area);
            st.rolar = false;
            if let Some(i) = clicada {
                alternar = Some(i);
                st.ativo = Some(i);
                devolver_foco(&resp);
            }
        } else {
            st.rect = None;
        }

        // Aplica: remover um chip ou alternar uma linha.
        if let Some(pos) = remover
            && let Some(&li) = selecionadas.get(pos)
        {
            let alvo = linhas[li].id.clone();
            valores.retain(|v| v != &alvo);
            eventos.push(EventoSelecao::Desmarcada(alvo));
            resp.mark_changed();
        } else if let Some(i) = alternar
            && let Some(l) = linhas.get(i)
        {
            if marcada(valores, l) {
                valores.retain(|v| v != &l.id);
                eventos.push(EventoSelecao::Desmarcada(l.id.clone()));
                resp.mark_changed();
            } else if l.habilitada() {
                valores.push(l.id.clone());
                eventos.push(EventoSelecao::Marcada(l.id.clone()));
                resp.mark_changed();
            }
        }

        // Pintura.
        if ui.is_rect_visible(rect) {
            let aspecto = AspectoDoCampo {
                foco: tem_foco,
                aberto: st.aberto,
                desabilitado: !habilitado,
                somente_leitura: c.somente_leitura,
                erro: c.erro.is_some(),
            };
            let cor = pintar_campo(ui, &e, rect, aspecto, resp.hovered() && editavel);
            let ponteiro = resp.hover_pos();
            if selecionadas.is_empty() {
                pintar_truncado(
                    ui.painter(),
                    c.placeholder.unwrap_or(&c.textos.selecionar),
                    e.fonte_corpo(),
                    e.cor("field-placeholder"),
                    pos2(
                        rect.left() + e.medidas.respiro_controle,
                        rect.top() + e.medidas.altura_controle / 2.0,
                    ),
                    rect.width() - reservado - e.medidas.respiro_controle,
                );
            }
            for (k, medido) in medidos.iter().enumerate() {
                if let Some(r) = disp.chips[k] {
                    let hx = editavel
                        && ponteiro.is_some_and(|p| rect_do_x(&e, r).expand(2.0).contains(p));
                    let a = AspectoDoChip {
                        selecionado: false,
                        hover: false,
                        hover_x: hx,
                        desabilitado: !habilitado,
                        removida: linhas[selecionadas[k]].removida,
                    };
                    pintar_chip(ui, &e, r, medido, &conteudos[k], a);
                }
            }
            if let Some(m) = disp.mais {
                ui.painter().text(
                    m.center(),
                    egui::Align2::CENTER_CENTER,
                    texto_mais(disp.escondidos),
                    e.fonte_auxiliar(),
                    cor,
                );
            }
            let primeira_linha =
                Rect::from_min_size(rect.min, vec2(rect.width(), e.medidas.altura_controle));
            pintar_seta(ui, &e, primeira_linha, st.aberto, cor);
            e.desenhar_foco(ui, &resp, e.raio(2));
        }
        let resumo: Vec<String> = selecionadas
            .iter()
            .map(|&i| {
                if linhas[i].removida {
                    format!("{} ({})", linhas[i].rotulo, c.textos.removida)
                } else {
                    linhas[i].rotulo.clone()
                }
            })
            .collect();
        resp.widget_info(|| {
            let mut w = WidgetInfo::labeled(WidgetType::ComboBox, habilitado, c.rotulo);
            w.current_text_value = Some(resumo.join(", "));
            w
        });
        travar_teclas(&ctx, id, false, true, st.aberto);
        st.tinha_foco = tem_foco;
        st.gravar(&ctx, id);
        RespostaSelecao {
            resposta: resp,
            eventos,
        }
    }
}
