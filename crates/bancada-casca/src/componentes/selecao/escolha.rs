//! [`Select`] (lista fechada), [`Combobox`] (campo editável que filtra) e [`Autocomplete`]
//! (sugestões que o app entrega).

use super::busca::{self, achar};
use super::popup::{
    AspectoDoCampo, EstadoPopup, ItemPopup, Teclas, clique_do_mouse, clique_fora, devolver_foco,
    navegar, perdeu_o_foco, pintar_campo, pintar_seta, pintar_truncado, popup_de_linhas,
    rodape_do_campo, rotulo_do_campo, travar_teclas,
};
use super::{
    Comuns, EventoSelecao, Linha, Opcao, RespostaSelecao, avisar_removidas, filtrar, montar_linhas,
    normalizar,
};
use crate::componentes::estilo::EstiloDs;
use crate::vista::glifos;
use egui::{
    Align, Align2, Id as IdDoWidget, Margin, Rect, Response, RichText, Sense, TextEdit, Ui,
    WidgetInfo, WidgetType, pos2, text::CCursor, text::CCursorRange, vec2,
};
use std::hash::Hash;

/// O hash do valor, para detectar mudança externa.
fn marca_do_valor<Id: Hash>(v: &Option<Id>) -> Option<u64> {
    use std::hash::Hasher;
    v.as_ref().map(|id| {
        let mut h = std::hash::DefaultHasher::new();
        id.hash(&mut h);
        h.finish()
    })
}

fn largura_do_campo(ui: &Ui, e: &EstiloDs, c: &Comuns<'_>) -> f32 {
    c.largura
        .unwrap_or(e.medidas.altura_controle * 8.0)
        .min(crate::componentes::estilo::largura_visivel(ui).max(e.medidas.altura_controle * 3.0))
}

fn ativo_inicial<Id: PartialEq>(linhas: &[Linha<Id>], valor: &Option<Id>) -> Option<usize> {
    valor
        .as_ref()
        .and_then(|v| {
            linhas
                .iter()
                .position(|l| !l.removida && &l.id == v && l.habilitada())
        })
        .or_else(|| linhas.iter().position(Linha::habilitada))
}

/// Select: lista fechada em popup. O app guarda o `id` da opção (`Option<Id>`).
///
/// Eventos: [`EventoSelecao::Escolhida`], [`EventoSelecao::Limpa`] (com `.limpavel(true)`),
/// [`EventoSelecao::Removida`]. Teclado: Enter, Espaço, ↑ ou ↓ abrem; ↑/↓/Home/End/PgUp/PgDn
/// movem a linha ativa; Enter ou Espaço aceitam; Esc fecha e o foco fica no campo; digitar busca
/// pelo início do rótulo (com o debounce do Design System); Backspace limpa (se limpável).
#[derive(Debug)]
pub struct Select<'a, Id> {
    salt: IdDoWidget,
    opcoes: &'a [Opcao<Id>],
    valor: &'a mut Option<Id>,
    persistido: Option<&'a str>,
    c: Comuns<'a>,
}

impl<'a, Id: Clone + PartialEq + Hash> Select<'a, Id> {
    /// Select com `salt` (identifica o campo), as `opcoes` e o valor guardado pelo app.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        opcoes: &'a [Opcao<Id>],
        valor: &'a mut Option<Id>,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-select", salt)),
            opcoes,
            valor,
            persistido: None,
            c: Comuns::default(),
        }
    }

    metodos_comuns!();

    /// O rótulo que o app guardou junto do valor: é o que aparece, marcado "removida", se a opção
    /// deixar de existir.
    #[must_use]
    pub fn rotulo_persistido(mut self, rotulo: &'a str) -> Self {
        self.persistido = Some(rotulo);
        self
    }

    /// Mostra o botão de limpar quando há valor.
    #[must_use]
    pub fn limpavel(mut self, sim: bool) -> Self {
        self.c.limpavel = sim;
        self
    }

    /// Desenha o campo e (aberto) o popup.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            opcoes,
            valor,
            persistido,
            c,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let habilitado = c.desabilitado.is_none();
        let editavel = habilitado && !c.somente_leitura;
        let persist: Vec<(Id, String)> = match (&*valor, persistido) {
            (Some(v), Some(r)) => vec![(v.clone(), r.to_owned())],
            _ => Vec::new(),
        };
        let atuais: Vec<Id> = valor.iter().cloned().collect();
        let linhas = montar_linhas(opcoes, &atuais, &persist, c.textos);
        let mut eventos: Vec<EventoSelecao<Id>> = avisar_removidas(&ctx, id, &linhas)
            .into_iter()
            .map(EventoSelecao::Removida)
            .collect();
        let mut st = EstadoPopup::ler(&ctx, id);
        let habil: Vec<bool> = linhas.iter().map(Linha::habilitada).collect();

        crate::componentes::estilo::caber_na_linha(
            ui,
            c.largura.unwrap_or(e.medidas.altura_controle * 8.0),
        );

        let mut resp = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
                if c.rotulo_visivel {
                    rotulo_do_campo(ui, &e, c.rotulo, !habilitado);
                }
                let (rect, _) = ui.allocate_exact_size(
                    vec2(largura_do_campo(ui, &e, &c), e.medidas.altura_controle),
                    Sense::hover(),
                );
                let mut resp = ui.interact(
                    rect,
                    id,
                    if editavel {
                        Sense::click()
                    } else {
                        Sense::hover()
                    },
                );
                if let Some(m) = c.desabilitado {
                    resp = resp.on_hover_text(m);
                }
                rodape_do_campo(ui, &e, c.ajuda, c.erro);
                resp
            })
            .inner;
        let rect = resp.rect;
        let atual = valor
            .as_ref()
            .and_then(|v| linhas.iter().find(|l| &l.id == v))
            .cloned();
        let x_limpar = Rect::from_center_size(
            pos2(
                rect.right() - e.medidas.respiro_controle - e.medidas.icone_p * 1.75,
                rect.center().y,
            ),
            vec2(e.medidas.icone_p, e.medidas.icone_p),
        );
        let limpavel = c.limpavel && editavel && atual.is_some();

        // Clique: no X limpa; no resto alterna o popup.
        if clique_do_mouse(&resp) {
            let no_x = limpavel
                && resp
                    .interact_pointer_pos()
                    .is_some_and(|p| x_limpar.expand(2.0).contains(p));
            if no_x {
                *valor = None;
                eventos.push(EventoSelecao::Limpa);
                resp.mark_changed();
            } else if st.aberto {
                st.fechar();
            } else {
                st.abrir(ativo_inicial(&linhas, valor));
            }
            resp.request_focus();
        }

        let tem_foco = resp.has_focus();
        let mut aceitar: Option<usize> = None;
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
                    aceitar = st.ativo;
                }
            } else if t.baixo || t.cima || t.enter || (t.espaco && !digitando) {
                st.abrir(ativo_inicial(&linhas, valor));
            } else if t.apagar && limpavel {
                *valor = None;
                eventos.push(EventoSelecao::Limpa);
                resp.mark_changed();
            }
            if let Some(q) = st.busca.pronta(&ctx) {
                let de = if st.aberto {
                    st.ativo
                } else {
                    atual
                        .as_ref()
                        .and_then(|a| linhas.iter().position(|l| l.id == a.id))
                };
                if let Some(i) = achar(&linhas, &q, de) {
                    if st.aberto {
                        st.ativo = Some(i);
                        st.rolar = true;
                    } else {
                        aceitar = Some(i);
                    }
                }
            }
        }
        if st.aberto && (clique_fora(&ctx, rect, st.rect) || perdeu_o_foco(&ctx, &st, tem_foco)) {
            st.fechar();
        }

        // Popup (as linhas viram o que o popup mostra).
        if st.aberto {
            let itens: Vec<ItemPopup<'_>> = linhas
                .iter()
                .map(|l| ItemPopup {
                    rotulo: &l.rotulo,
                    icone: l.icone.as_deref(),
                    marcada: valor.as_ref() == Some(&l.id),
                    caixa: false,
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
                aceitar = Some(i);
                devolver_foco(&resp);
            }
        } else {
            st.rect = None;
        }

        if let Some(i) = aceitar
            && let Some(l) = linhas.get(i)
        {
            if l.habilitada() && !l.removida && valor.as_ref() != Some(&l.id) {
                *valor = Some(l.id.clone());
                eventos.push(EventoSelecao::Escolhida(l.id.clone()));
                resp.mark_changed();
            }
            if l.habilitada() {
                st.fechar();
            }
        }

        // Pintura do campo.
        let atual = valor
            .as_ref()
            .and_then(|v| linhas.iter().find(|l| &l.id == v))
            .cloned();
        let aspecto = AspectoDoCampo {
            foco: tem_foco,
            aberto: st.aberto,
            desabilitado: !habilitado,
            somente_leitura: c.somente_leitura,
            erro: c.erro.is_some(),
        };
        if ui.is_rect_visible(rect) {
            let cor = pintar_campo(ui, &e, rect, aspecto, resp.hovered() && editavel);
            let p = ui.painter();
            let mut x = rect.left() + e.medidas.respiro_controle;
            let mut direita = rect.right() - e.medidas.respiro_controle * 2.0 - e.medidas.icone_p;
            if limpavel {
                glifos::fechar(p, x_limpar, e.cor("field-placeholder"));
                direita = x_limpar.left() - e.medidas.vao;
            }
            match &atual {
                Some(l) => {
                    if let Some(ic) = &l.icone {
                        let g = p.text(
                            pos2(x, rect.center().y),
                            Align2::LEFT_CENTER,
                            ic,
                            e.fonte_corpo(),
                            cor,
                        );
                        x = g.right() + e.medidas.vao;
                    }
                    if l.removida {
                        let g = p.text(
                            pos2(direita, rect.center().y),
                            Align2::RIGHT_CENTER,
                            &c.textos.removida,
                            e.fonte_auxiliar(),
                            e.cor("color-warning"),
                        );
                        direita = g.left() - e.medidas.vao;
                    }
                    pintar_truncado(
                        p,
                        &l.rotulo,
                        e.fonte_corpo(),
                        cor,
                        pos2(x, rect.center().y),
                        (direita - x).max(1.0),
                    );
                }
                None => pintar_truncado(
                    p,
                    c.placeholder.unwrap_or(&c.textos.selecionar),
                    e.fonte_corpo(),
                    e.cor("field-placeholder"),
                    pos2(x, rect.center().y),
                    (direita - x).max(1.0),
                ),
            }
            pintar_seta(ui, &e, rect, st.aberto, cor);
            e.desenhar_foco(ui, &resp, e.raio(2));
        }
        let texto_atual = atual.as_ref().map(|l| {
            if l.removida {
                format!("{} ({})", l.rotulo, c.textos.removida)
            } else {
                l.rotulo.clone()
            }
        });
        resp.widget_info(|| {
            let mut w = WidgetInfo::labeled(WidgetType::ComboBox, habilitado, c.rotulo);
            w.current_text_value = texto_atual.clone();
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

/// Estado extra do combobox e do autocomplete (além do popup).
#[derive(Debug, Clone, Default)]
struct EstadoTexto {
    /// O texto foi editado desde que o popup abriu: a lista filtra por ele.
    filtrando: bool,
    /// O texto quando o campo ganhou o foco (para decidir o que confirmar ao sair).
    texto_ao_focar: String,
    /// Último valor visto (para sincronizar o texto quando o app muda o valor).
    ultimo_valor: Option<Option<u64>>,
    /// Autocomplete: quando o texto mudou pela última vez, e o último texto consultado.
    ultima_edicao: f64,
    /// O usuário já editou o texto (o texto inicial do app não dispara consulta).
    editou: bool,
    consultado: Option<String>,
}

fn id_do_texto(id: IdDoWidget) -> IdDoWidget {
    id.with("texto")
}

/// Põe o cursor no fim do texto do campo.
fn cursor_no_fim(ctx: &egui::Context, id: IdDoWidget, texto: &str) {
    if let Some(mut s) = TextEdit::load_state(ctx, id) {
        s.cursor
            .set_char_range(Some(CCursorRange::one(CCursor::new(texto.chars().count()))));
        s.store(ctx, id);
    }
}

/// O campo de texto dentro da moldura (sem moldura própria), com margens para a seta e a marca.
#[allow(clippy::too_many_arguments)]
fn editar_texto(
    ui: &mut Ui,
    e: &EstiloDs,
    id: IdDoWidget,
    rect: Rect,
    texto: &mut String,
    margem_direita: f32,
    placeholder: &str,
    editavel: bool,
    cor: egui::Color32,
) -> Response {
    let margem = Margin {
        left: e.medidas.respiro_controle.round() as i8,
        right: margem_direita.round().clamp(0.0, 120.0) as i8,
        top: 0,
        bottom: 0,
    };
    ui.put(
        rect,
        TextEdit::singleline(texto)
            .id(id)
            .frame(egui::Frame::NONE)
            .margin(margem)
            .vertical_align(Align::Center)
            .desired_width(rect.width())
            .font(e.fonte_corpo())
            .text_color(cor)
            .hint_text(RichText::new(placeholder).color(e.cor("field-placeholder")))
            .interactive(editavel),
    )
}

/// Combobox editável: digitar filtra as opções, Enter aceita, valor livre opcional.
///
/// O app guarda o `texto` (o que está no campo) e o `valor` (o `id` confirmado). Eventos:
/// [`EventoSelecao::Escolhida`], [`EventoSelecao::ValorLivre`] (com `.valor_livre(true)`; o
/// `valor` fica `None`), [`EventoSelecao::Limpa`], [`EventoSelecao::Removida`].
///
/// Teclado: digitar abre e filtra (sem acento nem caixa; os que começam pelo texto vêm antes);
/// ↑/↓ movem a linha ativa; Enter aceita a ativa (ou, sem ativa e com valor livre, o texto);
/// Esc fecha e, de novo, desfaz a edição; sair do campo confirma o que for exato ou, com valor
/// livre, o texto, e senão restaura o rótulo do valor.
#[derive(Debug)]
pub struct Combobox<'a, Id> {
    salt: IdDoWidget,
    opcoes: &'a [Opcao<Id>],
    texto: &'a mut String,
    valor: &'a mut Option<Id>,
    persistido: Option<&'a str>,
    valor_livre: bool,
    c: Comuns<'a>,
}

impl<'a, Id: Clone + PartialEq + Hash> Combobox<'a, Id> {
    /// Combobox com `salt`, `opcoes`, o `texto` do campo e o `valor` confirmado.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        opcoes: &'a [Opcao<Id>],
        texto: &'a mut String,
        valor: &'a mut Option<Id>,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-combobox", salt)),
            opcoes,
            texto,
            valor,
            persistido: None,
            valor_livre: false,
            c: Comuns::default(),
        }
    }

    metodos_comuns!();

    /// O rótulo que o app guardou junto do valor (mostrado, marcado "removida", se a opção sumir).
    #[must_use]
    pub fn rotulo_persistido(mut self, rotulo: &'a str) -> Self {
        self.persistido = Some(rotulo);
        self
    }

    /// Aceita um texto que não é opção ([`EventoSelecao::ValorLivre`]).
    #[must_use]
    pub fn valor_livre(mut self, sim: bool) -> Self {
        self.valor_livre = sim;
        self
    }

    /// Permite esvaziar o campo para limpar o valor ([`EventoSelecao::Limpa`]).
    #[must_use]
    pub fn limpavel(mut self, sim: bool) -> Self {
        self.c.limpavel = sim;
        self
    }

    /// Desenha o campo e (aberto) o popup.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            opcoes,
            texto,
            valor,
            persistido,
            valor_livre,
            c,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let tid = id_do_texto(id);
        let habilitado = c.desabilitado.is_none();
        let editavel = habilitado && !c.somente_leitura;
        let persist: Vec<(Id, String)> = match (&*valor, persistido) {
            (Some(v), Some(r)) => vec![(v.clone(), r.to_owned())],
            _ => Vec::new(),
        };
        let atuais: Vec<Id> = valor.iter().cloned().collect();
        let linhas = montar_linhas(opcoes, &atuais, &persist, c.textos);
        let mut eventos: Vec<EventoSelecao<Id>> = avisar_removidas(&ctx, id, &linhas)
            .into_iter()
            .map(EventoSelecao::Removida)
            .collect();
        let mut st = EstadoPopup::ler(&ctx, id);
        let mut tx: EstadoTexto = ctx.data(|d| d.get_temp(id.with("tx"))).unwrap_or_default();
        let atual = valor
            .as_ref()
            .and_then(|v| linhas.iter().find(|l| &l.id == v))
            .cloned();
        let rotulo_do_valor = atual.as_ref().map(|l| l.rotulo.clone()).unwrap_or_default();

        let tem_foco = ctx.memory(|m| m.has_focus(tid));
        // O app mudou o valor por fora: o texto acompanha (fora da edição).
        let marca = marca_do_valor(valor);
        if tx.ultimo_valor != Some(marca) && !tem_foco {
            if tx.ultimo_valor.is_some() || marca.is_some() {
                texto.clone_from(&rotulo_do_valor);
            }
            tx.ultimo_valor = Some(marca);
        }
        let visiveis: Vec<usize> = if tx.filtrando {
            filtrar(&linhas, texto)
        } else {
            (0..linhas.len()).collect()
        };
        let habil: Vec<bool> = visiveis.iter().map(|&i| linhas[i].habilitada()).collect();
        let exato = |t: &str| {
            let n = normalizar(t.trim());
            linhas
                .iter()
                .position(|l| l.habilitada() && !l.removida && normalizar(&l.rotulo) == n)
        };

        let mut aceitar: Option<usize> = None;
        let mut livre = false;
        let mut desfazer = false;
        if tem_foco && editavel {
            let t = Teclas::consumir(ui, true, st.aberto || *texto != rotulo_do_valor);
            if st.aberto {
                navegar(&mut st, &t, &habil, c.linhas);
                if t.escape {
                    st.fechar();
                    tx.filtrando = false;
                }
                if t.enter {
                    match st.ativo {
                        Some(i) => aceitar = visiveis.get(i).copied(),
                        None if valor_livre && !texto.trim().is_empty() => livre = true,
                        None => {}
                    }
                }
            } else if t.baixo || t.cima {
                tx.filtrando = false;
                st.abrir(ativo_inicial(&linhas, valor));
            } else if t.enter {
                if let Some(i) = exato(texto) {
                    aceitar = Some(i);
                } else if valor_livre && !texto.trim().is_empty() {
                    livre = true;
                }
            } else if t.escape {
                desfazer = true;
            }
        }

        // O campo.
        let mut resp_campo: Option<Response> = None;
        let mut resp_texto: Option<Response> = None;
        let mut clicou_seta = false;
        let largura_tag = if atual.as_ref().is_some_and(|l| l.removida) {
            ui.painter()
                .layout_no_wrap(
                    c.textos.removida.clone(),
                    e.fonte_auxiliar(),
                    e.cor("color-warning"),
                )
                .size()
                .x
                + e.medidas.vao
        } else {
            0.0
        };
        crate::componentes::estilo::caber_na_linha(
            ui,
            c.largura.unwrap_or(e.medidas.altura_controle * 8.0),
        );
        let rect = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
                if c.rotulo_visivel {
                    rotulo_do_campo(ui, &e, c.rotulo, !habilitado);
                }
                let (rect, _) = ui.allocate_exact_size(
                    vec2(largura_do_campo(ui, &e, &c), e.medidas.altura_controle),
                    Sense::hover(),
                );
                let aspecto = AspectoDoCampo {
                    foco: tem_foco,
                    aberto: st.aberto,
                    desabilitado: !habilitado,
                    somente_leitura: c.somente_leitura,
                    erro: c.erro.is_some(),
                };
                let sobre = ui.rect_contains_pointer(rect);
                let cor = pintar_campo(ui, &e, rect, aspecto, sobre && editavel);
                let seta = Rect::from_min_max(
                    pos2(
                        rect.right() - e.medidas.respiro_controle * 2.0 - e.medidas.icone_p,
                        rect.top(),
                    ),
                    rect.right_bottom(),
                );
                let margem_dir = rect.right() - seta.left() + largura_tag;
                let rt = editar_texto(
                    ui,
                    &e,
                    tid,
                    rect,
                    texto,
                    margem_dir,
                    c.placeholder.unwrap_or(""),
                    editavel,
                    cor,
                );
                let rs = ui.interact(
                    seta,
                    id.with("seta"),
                    if editavel { Sense::CLICK } else { Sense::HOVER },
                );
                pintar_seta(ui, &e, rect, st.aberto, cor);
                if largura_tag > 0.0 {
                    ui.painter().text(
                        pos2(seta.left() - e.medidas.vao / 2.0, rect.center().y),
                        Align2::RIGHT_CENTER,
                        &c.textos.removida,
                        e.fonte_auxiliar(),
                        e.cor("color-warning"),
                    );
                }
                clicou_seta = rs.clicked();
                e.desenhar_foco(ui, &rt, e.raio(2));
                if let Some(m) = c.desabilitado {
                    resp_campo = Some(rt.clone().on_hover_text(m));
                } else {
                    resp_campo = Some(rt.clone());
                }
                resp_texto = Some(rt);
                rodape_do_campo(ui, &e, c.ajuda, c.erro);
                rect
            })
            .inner;
        let (Some(mut resp), Some(rt)) = (resp_campo, resp_texto) else {
            unreachable!("o campo foi desenhado");
        };
        let tem_foco_agora = rt.has_focus();

        if desfazer {
            texto.clone_from(&rotulo_do_valor);
            cursor_no_fim(&ctx, tid, texto);
        }
        // Digitou: abre e filtra; a ativa é a exata (ou, sem valor livre, a primeira).
        if rt.changed() && editavel {
            tx.filtrando = true;
            tx.ultima_edicao = ctx.input(|i| i.time);
            let nova = filtrar(&linhas, texto);
            let habil_nova: Vec<bool> = nova.iter().map(|&i| linhas[i].habilitada()).collect();
            let ativa = exato(texto)
                .and_then(|i| nova.iter().position(|&j| j == i))
                .or_else(|| {
                    if valor_livre {
                        None
                    } else {
                        habil_nova.iter().position(|h| *h)
                    }
                });
            st.abrir(ativa);
            resp.mark_changed();
        }
        if (rt.clicked() || clicou_seta) && editavel {
            if clicou_seta && st.aberto {
                st.fechar();
            } else if !st.aberto {
                tx.filtrando = false;
                st.abrir(ativo_inicial(&linhas, valor));
            }
            rt.request_focus();
        }
        if tem_foco_agora && !tem_foco {
            tx.texto_ao_focar.clone_from(texto);
        }
        let saiu = tem_foco
            && !tem_foco_agora
            && !st.rect.is_some_and(|r| {
                ctx.input(|i| i.pointer.interact_pos().is_some_and(|p| r.contains(p)))
            });
        if st.aberto
            && (clique_fora(&ctx, rect, st.rect) || perdeu_o_foco(&ctx, &st, tem_foco_agora))
        {
            st.fechar();
        }

        // Popup sobre a lista filtrada (recalculada, o texto pode ter mudado neste quadro).
        let visiveis: Vec<usize> = if tx.filtrando {
            filtrar(&linhas, texto)
        } else {
            (0..linhas.len()).collect()
        };
        if st.aberto {
            let itens: Vec<ItemPopup<'_>> = visiveis
                .iter()
                .map(|&i| {
                    let l = &linhas[i];
                    ItemPopup {
                        rotulo: &l.rotulo,
                        icone: l.icone.as_deref(),
                        marcada: valor.as_ref() == Some(&l.id),
                        caixa: false,
                        motivo: l.motivo.as_deref(),
                        etiqueta: l.removida.then_some(c.textos.removida.as_str()),
                    }
                })
                .collect();
            let linha_livre = format!("{} «{}»", c.textos.usar_valor_livre, texto.trim());
            let vazio = if valor_livre && !texto.trim().is_empty() {
                linha_livre.as_str()
            } else {
                c.textos.sem_resultados.as_str()
            };
            let (clicada, area) = popup_de_linhas(
                &ctx,
                id,
                rect,
                &itens,
                st.ativo,
                st.rolar,
                Some(vazio),
                c.linhas,
                &e,
            );
            st.rect = Some(area);
            st.rolar = false;
            if let Some(i) = clicada {
                aceitar = visiveis.get(i).copied();
                rt.request_focus();
            }
        } else {
            st.rect = None;
        }

        // Aplicar a escolha.
        if let Some(i) = aceitar
            && let Some(l) = linhas.get(i)
            && l.habilitada()
        {
            if !l.removida {
                texto.clone_from(&l.rotulo);
                cursor_no_fim(&ctx, tid, texto);
                if valor.as_ref() != Some(&l.id) {
                    *valor = Some(l.id.clone());
                    eventos.push(EventoSelecao::Escolhida(l.id.clone()));
                    resp.mark_changed();
                }
                tx.ultimo_valor = Some(marca_do_valor(valor));
            }
            st.fechar();
            tx.filtrando = false;
        } else if livre {
            *valor = None;
            tx.ultimo_valor = Some(None);
            eventos.push(EventoSelecao::ValorLivre(texto.trim().to_owned()));
            resp.mark_changed();
            st.fechar();
            tx.filtrando = false;
        } else if saiu && *texto != tx.texto_ao_focar {
            // Saiu do campo com texto editado: confirma o exato, o livre ou restaura.
            let t = texto.trim().to_owned();
            if t.is_empty() && c.limpavel {
                if valor.take().is_some() {
                    eventos.push(EventoSelecao::Limpa);
                    resp.mark_changed();
                }
                tx.ultimo_valor = Some(None);
            } else if let Some(i) = exato(&t) {
                texto.clone_from(&linhas[i].rotulo);
                if valor.as_ref() != Some(&linhas[i].id) {
                    *valor = Some(linhas[i].id.clone());
                    eventos.push(EventoSelecao::Escolhida(linhas[i].id.clone()));
                    resp.mark_changed();
                }
                tx.ultimo_valor = Some(marca_do_valor(valor));
            } else if valor_livre && !t.is_empty() {
                *valor = None;
                tx.ultimo_valor = Some(None);
                eventos.push(EventoSelecao::ValorLivre(t));
                resp.mark_changed();
            } else {
                texto.clone_from(&rotulo_do_valor);
            }
            tx.filtrando = false;
        }

        let atual_txt = texto.clone();
        resp.widget_info(|| {
            let mut w = WidgetInfo::labeled(WidgetType::ComboBox, habilitado, c.rotulo);
            w.current_text_value = Some(atual_txt.clone());
            w
        });
        travar_teclas(
            &ctx,
            tid,
            true,
            true,
            st.aberto || *texto != rotulo_do_valor,
        );
        st.tinha_foco = tem_foco_agora;
        st.gravar(&ctx, id);
        ctx.data_mut(|d| d.insert_temp(id.with("tx"), tx));
        RespostaSelecao {
            resposta: resp,
            eventos,
        }
    }
}

/// Autocomplete: o app entrega as sugestões atuais e o estado `carregando`; o componente avisa
/// quando o texto parou de mudar ([`EventoSelecao::Consultar`], com o debounce de busca do
/// Design System) e quando o usuário escolhe uma sugestão ([`EventoSelecao::Escolhida`]).
///
/// O texto do campo é do app (`&mut String`); escolher uma sugestão o substitui pelo rótulo.
/// Teclado: ↓ abre; ↑/↓ movem a linha ativa; Enter aceita a ativa; Esc fecha. As sugestões não
/// são filtradas aqui: o app já filtrou (por isso `Consultar`).
#[derive(Debug)]
pub struct Autocomplete<'a, Id> {
    salt: IdDoWidget,
    sugestoes: &'a [Opcao<Id>],
    texto: &'a mut String,
    carregando: bool,
    minimo: usize,
    c: Comuns<'a>,
}

impl<'a, Id: Clone + PartialEq + Hash> Autocomplete<'a, Id> {
    /// Autocomplete com `salt`, o `texto` do campo e as `sugestoes` atuais.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        sugestoes: &'a [Opcao<Id>],
        texto: &'a mut String,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-autocomplete", salt)),
            sugestoes,
            texto,
            carregando: false,
            minimo: 1,
            c: Comuns::default(),
        }
    }

    metodos_comuns!();

    /// O app está buscando as sugestões: o campo mostra o indicador e o popup, a linha de
    /// carregamento.
    #[must_use]
    pub fn carregando(mut self, sim: bool) -> Self {
        self.carregando = sim;
        self
    }

    /// Mínimo de caracteres para consultar (padrão 1).
    #[must_use]
    pub fn minimo_de_caracteres(mut self, n: usize) -> Self {
        self.minimo = n;
        self
    }

    /// Desenha o campo e o popup de sugestões.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            sugestoes,
            texto,
            carregando,
            minimo,
            c,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let tid = id_do_texto(id);
        let habilitado = c.desabilitado.is_none();
        let editavel = habilitado && !c.somente_leitura;
        let linhas = montar_linhas(sugestoes, &[], &[], c.textos);
        let habil: Vec<bool> = linhas.iter().map(Linha::habilitada).collect();
        let mut eventos = Vec::new();
        let mut st = EstadoPopup::ler(&ctx, id);
        let mut tx: EstadoTexto = ctx.data(|d| d.get_temp(id.with("tx"))).unwrap_or_default();
        let tem_foco = ctx.memory(|m| m.has_focus(tid));
        let longo_o_bastante = texto.trim().chars().count() >= minimo;

        let mut aceitar = None;
        if tem_foco && editavel {
            let t = Teclas::consumir(ui, true, st.aberto);
            if st.aberto {
                navegar(&mut st, &t, &habil, c.linhas);
                if t.escape {
                    st.fechar();
                }
                if t.enter && st.ativo.is_some() {
                    aceitar = st.ativo;
                }
            } else if t.baixo && longo_o_bastante {
                st.abrir(None);
            }
        }

        let largura_giro = if carregando {
            e.medidas.icone_p + e.medidas.vao
        } else {
            0.0
        };
        crate::componentes::estilo::caber_na_linha(
            ui,
            c.largura.unwrap_or(e.medidas.altura_controle * 8.0),
        );
        let (rect, rt, mut resp) = ui
            .vertical(|ui| {
                ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
                if c.rotulo_visivel {
                    rotulo_do_campo(ui, &e, c.rotulo, !habilitado);
                }
                let (rect, _) = ui.allocate_exact_size(
                    vec2(largura_do_campo(ui, &e, &c), e.medidas.altura_controle),
                    Sense::hover(),
                );
                let aspecto = AspectoDoCampo {
                    foco: tem_foco,
                    aberto: st.aberto,
                    desabilitado: !habilitado,
                    somente_leitura: c.somente_leitura,
                    erro: c.erro.is_some(),
                };
                let sobre = ui.rect_contains_pointer(rect);
                let cor = pintar_campo(ui, &e, rect, aspecto, sobre && editavel);
                let margem_dir = e.medidas.respiro_controle + largura_giro;
                let rt = editar_texto(
                    ui,
                    &e,
                    tid,
                    rect,
                    texto,
                    margem_dir,
                    c.placeholder.unwrap_or(""),
                    editavel,
                    cor,
                );
                if carregando {
                    let r = Rect::from_center_size(
                        pos2(
                            rect.right() - e.medidas.respiro_controle - e.medidas.icone_p / 2.0,
                            rect.center().y,
                        ),
                        vec2(e.medidas.icone_p, e.medidas.icone_p),
                    );
                    egui::Spinner::new()
                        .color(e.cor("color-text-secondary"))
                        .paint_at(ui, r);
                }
                e.desenhar_foco(ui, &rt, e.raio(2));
                let resp = match c.desabilitado {
                    Some(m) => rt.clone().on_hover_text(m),
                    None => rt.clone(),
                };
                rodape_do_campo(ui, &e, c.ajuda, c.erro);
                (rect, rt, resp)
            })
            .inner;
        let tem_foco_agora = rt.has_focus();
        let longo_o_bastante = texto.trim().chars().count() >= minimo;

        // Mudou o texto: reinicia o debounce; curto demais fecha.
        let agora = ctx.input(|i| i.time);
        if rt.changed() && editavel {
            tx.ultima_edicao = agora;
            tx.editou = true;
            tx.consultado = None;
            st.ativo = None;
            resp.mark_changed();
            if longo_o_bastante {
                st.aberto = true;
            } else {
                st.fechar();
            }
        }
        if longo_o_bastante && tx.consultado.as_deref() != Some(texto.as_str()) && tx.editou {
            let espera = f64::from(busca::debounce_ms()) / 1000.0;
            if agora - tx.ultima_edicao >= espera {
                tx.consultado = Some(texto.clone());
                eventos.push(EventoSelecao::Consultar(texto.clone()));
            } else {
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(
                    (espera - (agora - tx.ultima_edicao)).max(0.0),
                ));
            }
        }
        if rt.clicked() && editavel && longo_o_bastante && !st.aberto {
            st.abrir(None);
        }
        if st.aberto
            && (clique_fora(&ctx, rect, st.rect)
                || perdeu_o_foco(&ctx, &st, tem_foco_agora)
                || !longo_o_bastante)
        {
            st.fechar();
        }

        if st.aberto {
            let itens: Vec<ItemPopup<'_>> = linhas
                .iter()
                .map(|l| ItemPopup {
                    rotulo: &l.rotulo,
                    icone: l.icone.as_deref(),
                    marcada: false,
                    caixa: false,
                    motivo: l.motivo.as_deref(),
                    etiqueta: None,
                })
                .collect();
            let aviso = if carregando {
                Some(c.textos.carregando.as_str())
            } else if tx.consultado.as_deref() == Some(texto.as_str()) {
                Some(c.textos.sem_resultados.as_str())
            } else {
                Some("")
            };
            // Com sugestões antigas na tela e carregando, a linha de carregamento vai junto.
            let (clicada, area) = if itens.is_empty() && aviso == Some("") {
                (None, Rect::NOTHING)
            } else {
                popup_de_linhas(
                    &ctx, id, rect, &itens, st.ativo, st.rolar, aviso, c.linhas, &e,
                )
            };
            st.rect = Some(area);
            st.rolar = false;
            if let Some(i) = clicada {
                aceitar = Some(i);
                rt.request_focus();
            }
        } else {
            st.rect = None;
        }

        if let Some(i) = aceitar
            && let Some(l) = linhas.get(i)
            && l.habilitada()
        {
            texto.clone_from(&l.rotulo);
            cursor_no_fim(&ctx, tid, texto);
            tx.consultado = Some(texto.clone());
            eventos.push(EventoSelecao::Escolhida(l.id.clone()));
            resp.mark_changed();
            st.fechar();
        }

        let atual = texto.clone();
        resp.widget_info(|| {
            let mut w = WidgetInfo::labeled(WidgetType::ComboBox, habilitado, c.rotulo);
            w.current_text_value = Some(atual.clone());
            w
        });
        travar_teclas(&ctx, tid, true, true, st.aberto);
        st.tinha_foco = tem_foco_agora;
        st.gravar(&ctx, id);
        ctx.data_mut(|d| d.insert_temp(id.with("tx"), tx));
        RespostaSelecao {
            resposta: resp,
            eventos,
        }
    }
}
