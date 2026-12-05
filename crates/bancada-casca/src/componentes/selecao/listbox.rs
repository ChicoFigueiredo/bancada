//! [`Listbox`]: lista inline de seleção simples ou múltipla, toda pelo teclado.

use super::busca::achar;
use super::popup::{
    AspectoDoCampo, EstadoPopup, ItemPopup, Teclas, linha_do_popup, navegar, pintar_campo,
    rodape_do_campo, rotulo_do_campo, travar_teclas,
};
use super::{
    Comuns, EventoSelecao, Linha, Opcao, RespostaSelecao, avisar_removidas, montar_linhas,
};
use crate::componentes::estilo::EstiloDs;
use egui::{Id as IdDoWidget, Key, Modifiers, ScrollArea, Sense, Ui, WidgetInfo, WidgetType, vec2};
use std::hash::Hash;

/// Seleção da [`Listbox`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModoDaLista {
    /// Uma opção por vez; a seleção acompanha a linha ativa.
    #[default]
    Simples,
    /// Várias opções.
    Multipla,
}

/// Listbox: lista inline (sem popup). O app guarda os `id`s selecionados.
///
/// Teclado (a lista inteira é um único foco): ↑/↓/Home/End/PgUp/PgDn movem e selecionam; no modo
/// múltiplo, Shift+movimento estende o intervalo desde a âncora, Ctrl+↑/↓ movem sem selecionar,
/// Espaço alterna a linha ativa e Ctrl+A seleciona tudo; Enter ativa a linha
/// ([`EventoSelecao::Ativada`]); digitar busca pelo início do rótulo, com o debounce do Design
/// System. Mouse: clique seleciona, Ctrl+clique alterna, Shift+clique estende, duplo clique ativa.
///
/// Eventos: [`EventoSelecao::Escolhida`] (simples), [`EventoSelecao::Marcada`] e
/// [`EventoSelecao::Desmarcada`] (múltipla), [`EventoSelecao::Ativada`],
/// [`EventoSelecao::Removida`]. Selecionados que não existem mais nas opções continuam na lista,
/// no topo, marcados "removida", até o usuário os desmarcar.
#[derive(Debug)]
pub struct Listbox<'a, Id> {
    salt: IdDoWidget,
    opcoes: &'a [Opcao<Id>],
    selecionados: &'a mut Vec<Id>,
    modo: ModoDaLista,
    persistidos: &'a [(Id, String)],
    vazio: Option<&'a str>,
    c: Comuns<'a>,
}

/// O que o teclado ou o mouse fez à seleção neste quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Acao {
    /// Seleciona só esta linha.
    Unica(usize),
    /// Seleciona o intervalo desde a âncora.
    Intervalo(usize),
    /// Alterna a linha, sem tocar nas outras.
    Alternar(usize),
    /// Só move a linha ativa.
    Mover(usize),
    /// Todas as habilitadas.
    Todas,
}

impl<'a, Id: Clone + PartialEq + Hash> Listbox<'a, Id> {
    /// Listbox com `salt`, `opcoes` e os selecionados do app.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        opcoes: &'a [Opcao<Id>],
        selecionados: &'a mut Vec<Id>,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-listbox", salt)),
            opcoes,
            selecionados,
            modo: ModoDaLista::Simples,
            persistidos: &[],
            vazio: None,
            c: Comuns {
                linhas: 6,
                ..Comuns::default()
            },
        }
    }

    metodos_comuns!();

    /// Seleção simples ou múltipla.
    #[must_use]
    pub fn modo(mut self, modo: ModoDaLista) -> Self {
        self.modo = modo;
        self
    }

    /// Os rótulos que o app guardou junto dos valores (para as opções que sumirem).
    #[must_use]
    pub fn rotulos_persistidos(mut self, persistidos: &'a [(Id, String)]) -> Self {
        self.persistidos = persistidos;
        self
    }

    /// Texto da lista sem opções (padrão: "Nenhum resultado").
    #[must_use]
    pub fn vazio(mut self, texto: &'a str) -> Self {
        self.vazio = Some(texto);
        self
    }

    /// Desenha a lista.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            opcoes,
            selecionados,
            modo,
            persistidos,
            vazio,
            c,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let habilitado = c.desabilitado.is_none();
        let editavel = habilitado && !c.somente_leitura;
        let multipla = modo == ModoDaLista::Multipla;
        let linhas = montar_linhas(opcoes, selecionados, persistidos, c.textos);
        let mut eventos: Vec<EventoSelecao<Id>> = avisar_removidas(&ctx, id, &linhas)
            .into_iter()
            .map(EventoSelecao::Removida)
            .collect();
        let mut st = EstadoPopup::ler(&ctx, id);
        let habil: Vec<bool> = linhas.iter().map(Linha::habilitada).collect();
        let mut sel: Vec<bool> = linhas
            .iter()
            .map(|l| selecionados.contains(&l.id))
            .collect();
        if st.ativo.is_none_or(|a| a >= linhas.len()) {
            st.ativo = sel
                .iter()
                .zip(&habil)
                .position(|(s, h)| *s && *h)
                .or_else(|| habil.iter().position(|h| *h));
        }

        let linha_h = e.medidas.altura_linha.max(e.medidas.altura_controle * 0.85);
        let largura = c.largura.unwrap_or(e.medidas.altura_controle * 10.0).min(
            crate::componentes::estilo::largura_visivel(ui).max(e.medidas.altura_controle * 3.0),
        );
        let altura = linha_h * c.linhas as f32 + 2.0 * e.medidas.borda;

        crate::componentes::estilo::caber_na_linha(
            ui,
            c.largura.unwrap_or(e.medidas.altura_controle * 8.0),
        );

        let (rect, mut resp) = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
                if c.rotulo_visivel {
                    rotulo_do_campo(ui, &e, c.rotulo, !habilitado);
                }
                let (rect, _) = ui.allocate_exact_size(vec2(largura, altura), Sense::hover());
                let mut r = ui.interact(
                    rect,
                    id,
                    if editavel {
                        Sense::FOCUSABLE | Sense::HOVER
                    } else {
                        Sense::HOVER
                    },
                );
                if let Some(m) = c.desabilitado {
                    r = r.on_hover_text(m);
                }
                rodape_do_campo(ui, &e, c.ajuda, c.erro);
                (rect, r)
            })
            .inner;
        let tem_foco = resp.has_focus();

        // Teclado.
        let mut acao: Option<Acao> = None;
        let mut ativar = false;
        if tem_foco && editavel {
            let agora = ctx.input(|i| i.time);
            let digitando = st.busca.digitando(agora);
            let (estende, ctrl_a, ctrl_mov) = ui.input_mut(|i| {
                let (s, k) = (Modifiers::SHIFT, Modifiers::COMMAND);
                (
                    Teclas {
                        cima: i.consume_key(s, Key::ArrowUp),
                        baixo: i.consume_key(s, Key::ArrowDown),
                        inicio: i.consume_key(s, Key::Home),
                        fim: i.consume_key(s, Key::End),
                        pagina_cima: i.consume_key(s, Key::PageUp),
                        pagina_baixo: i.consume_key(s, Key::PageDown),
                        ..Teclas::default()
                    },
                    i.consume_key(k, Key::A),
                    Teclas {
                        cima: i.consume_key(k, Key::ArrowUp),
                        baixo: i.consume_key(k, Key::ArrowDown),
                        ..Teclas::default()
                    },
                )
            });
            let t = Teclas::consumir(ui, false, false);
            st.busca.alimentar(ui);
            let antes = st.ativo;
            let mut tmp = st.clone();
            if estende.navegou() && multipla {
                navegar(&mut tmp, &estende, &habil, c.linhas);
                if let Some(d) = tmp.ativo {
                    acao = Some(Acao::Intervalo(d));
                }
            } else if ctrl_mov.navegou() && multipla {
                navegar(&mut tmp, &ctrl_mov, &habil, c.linhas);
                if let Some(d) = tmp.ativo {
                    acao = Some(Acao::Mover(d));
                }
            } else {
                let tt = Teclas {
                    cima: t.cima || estende.cima,
                    baixo: t.baixo || estende.baixo,
                    inicio: t.inicio || estende.inicio,
                    fim: t.fim || estende.fim,
                    pagina_cima: t.pagina_cima || estende.pagina_cima,
                    pagina_baixo: t.pagina_baixo || estende.pagina_baixo,
                    ..Teclas::default()
                };
                if tt.navegou() {
                    navegar(&mut tmp, &tt, &habil, c.linhas);
                    if let Some(d) = tmp.ativo {
                        acao = Some(Acao::Unica(d));
                    }
                }
            }
            if ctrl_a && multipla {
                acao = Some(Acao::Todas);
            }
            if t.espaco
                && !digitando
                && let Some(a) = st.ativo
            {
                acao = Some(if multipla {
                    Acao::Alternar(a)
                } else {
                    Acao::Unica(a)
                });
            }
            if t.enter {
                ativar = true;
            }
            if let Some(q) = st.busca.pronta(&ctx)
                && let Some(i) = achar(&linhas, &q, antes)
            {
                acao = Some(Acao::Unica(i));
            }
        }

        // Pintura e mouse: a moldura, depois as linhas rolando.
        let aspecto = AspectoDoCampo {
            foco: tem_foco,
            aberto: false,
            desabilitado: !habilitado,
            somente_leitura: c.somente_leitura,
            erro: c.erro.is_some(),
        };
        pintar_campo(ui, &e, rect, aspecto, false);
        let itens: Vec<ItemPopup<'_>> = linhas
            .iter()
            .enumerate()
            .map(|(i, l)| ItemPopup {
                rotulo: &l.rotulo,
                icone: l.icone.as_deref(),
                marcada: sel[i],
                caixa: multipla,
                motivo: l.motivo.as_deref(),
                etiqueta: l.removida.then_some(c.textos.removida.as_str()),
            })
            .collect();
        let modificadores = ctx.input(|i| i.modifiers);
        let mut clicada: Option<usize> = None;
        let mut duplo: Option<usize> = None;
        let rolar = st.rolar || acao.is_some();
        let mut interno = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink(e.medidas.borda))
                .layout(*ui.layout()),
        );
        ScrollArea::vertical()
            .id_salt(id.with("rolagem"))
            .max_height(altura)
            .auto_shrink([false, false])
            .show(&mut interno, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                if itens.is_empty() {
                    ui.add_space(e.medidas.vao);
                    ui.horizontal(|ui| {
                        ui.add_space(e.medidas.respiro_controle);
                        ui.label(
                            egui::RichText::new(vazio.unwrap_or(&c.textos.sem_resultados))
                                .font(e.fonte_corpo())
                                .color(e.cor("field-placeholder")),
                        );
                    });
                }
                for (i, item) in itens.iter().enumerate() {
                    let ativa_visivel = tem_foco && st.ativo == Some(i);
                    let alvo_rolar = rolar && st.ativo == Some(i) && acao.is_none();
                    let r = linha_do_popup(ui, &e, item, linha_h, ativa_visivel, alvo_rolar);
                    if r.clicked() {
                        clicada = Some(i);
                    }
                    if r.double_clicked() {
                        duplo = Some(i);
                    }
                }
            });
        let _ = &interno;

        if editavel && let Some(i) = clicada {
            resp.request_focus();
            st.ativo = Some(i);
            acao = Some(if !multipla {
                Acao::Unica(i)
            } else if modificadores.command {
                Acao::Alternar(i)
            } else if modificadores.shift {
                Acao::Intervalo(i)
            } else {
                Acao::Unica(i)
            });
        }
        if let Some(i) = duplo
            && editavel
            && habil.get(i) == Some(&true)
        {
            eventos.push(EventoSelecao::Ativada(linhas[i].id.clone()));
        }
        if ativar
            && let Some(a) = st.ativo
            && habil.get(a) == Some(&true)
        {
            eventos.push(EventoSelecao::Ativada(linhas[a].id.clone()));
        }

        // Aplica a ação à seleção.
        if let Some(a) = acao {
            let antes = sel.clone();
            let ancora = st
                .ancora
                .filter(|&x| x < linhas.len())
                .or(st.ativo)
                .unwrap_or(0);
            match a {
                Acao::Unica(i) => {
                    sel.iter_mut().for_each(|s| *s = false);
                    sel[i] = habil[i];
                    st.ancora = Some(i);
                    st.ativo = Some(i);
                }
                Acao::Intervalo(i) => {
                    let (de, ate) = (ancora.min(i), ancora.max(i));
                    sel.iter_mut().for_each(|s| *s = false);
                    sel[de..=ate].copy_from_slice(&habil[de..=ate]);
                    st.ancora = Some(ancora);
                    st.ativo = Some(i);
                }
                Acao::Alternar(i) => {
                    if habil[i] || sel[i] {
                        sel[i] = !sel[i];
                    }
                    st.ancora = Some(i);
                    st.ativo = Some(i);
                }
                Acao::Mover(i) => st.ativo = Some(i),
                Acao::Todas => {
                    for (s, h) in sel.iter_mut().zip(&habil) {
                        *s = *s || *h;
                    }
                }
            }
            st.rolar = true;
            if sel != antes {
                for (i, l) in linhas.iter().enumerate() {
                    match (antes[i], sel[i]) {
                        (false, true) if multipla => {
                            eventos.push(EventoSelecao::Marcada(l.id.clone()))
                        }
                        (true, false) if multipla => {
                            eventos.push(EventoSelecao::Desmarcada(l.id.clone()))
                        }
                        (false, true) => eventos.push(EventoSelecao::Escolhida(l.id.clone())),
                        _ => {}
                    }
                }
                *selecionados = linhas
                    .iter()
                    .zip(&sel)
                    .filter(|(_, s)| **s)
                    .map(|(l, _)| l.id.clone())
                    .collect();
                resp.mark_changed();
            }
        } else {
            st.rolar = false;
        }

        e.desenhar_foco(ui, &resp, e.raio(2));
        let rotulos: Vec<String> = linhas
            .iter()
            .zip(&sel)
            .filter(|(_, s)| **s)
            .map(|(l, _)| l.rotulo.clone())
            .collect();
        resp.widget_info(|| {
            let mut w = WidgetInfo::labeled(WidgetType::RadioGroup, habilitado, c.rotulo);
            w.current_text_value = Some(rotulos.join(", "));
            w
        });
        travar_teclas(&ctx, id, false, true, false);
        st.tinha_foco = tem_foco;
        st.gravar(&ctx, id);
        RespostaSelecao {
            resposta: resp,
            eventos,
        }
    }
}
