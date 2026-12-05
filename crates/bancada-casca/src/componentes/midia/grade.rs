//! Grade editável: uma planilha simples. Uma única parada de Tab; `Enter`/`F2` edita a célula
//! ativa (digitar já começa a edição), `Tab`/`Shift+Tab`/setas movem, `Esc` cancela a edição,
//! `Delete` limpa. A **validação é do app**: a grade devolve [`EventoGrade::Confirmou`] com o
//! texto e o app aceita, ou chama [`EstadoGrade::rejeitar`] para reabrir a edição com a mensagem.

use super::comum::{RespostaMidia, TUDO, foco_em, reter_teclas};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align2, Event, Frame, Id, Key, LayerId, Margin, Modifiers, Order, Pos2, Rect, ScrollArea,
    Sense, Stroke, TextEdit, Ui, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// Alinhamento do conteúdo de uma coluna (números à direita, em fonte tabular).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AlinhamentoColuna {
    /// Texto: à esquerda.
    #[default]
    Esquerda,
    /// Centralizado.
    Centro,
    /// Números e valores: à direita, em fonte monoespaçada.
    Direita,
}

/// Uma coluna da grade.
#[derive(Debug, Clone, Copy)]
pub struct ColunaGrade<'a> {
    /// Título do cabeçalho.
    pub titulo: &'a str,
    /// Largura, em alturas de linha.
    pub largura: f32,
    /// Alinhamento do conteúdo.
    pub alinhamento: AlinhamentoColuna,
    /// A coluna não aceita edição (calculada).
    pub somente_leitura: bool,
}

impl<'a> ColunaGrade<'a> {
    /// Coluna de texto editável, de cinco alturas de linha.
    #[must_use]
    pub fn nova(titulo: &'a str) -> Self {
        Self {
            titulo,
            largura: 5.0,
            alinhamento: AlinhamentoColuna::Esquerda,
            somente_leitura: false,
        }
    }

    /// Define a largura (em alturas de linha).
    #[must_use]
    pub fn largura(mut self, l: f32) -> Self {
        self.largura = l;
        self
    }

    /// Coluna numérica: à direita, fonte tabular.
    #[must_use]
    pub fn numerica(mut self) -> Self {
        self.alinhamento = AlinhamentoColuna::Direita;
        self
    }

    /// Marca a coluna como calculada (não editável).
    #[must_use]
    pub fn somente_leitura(mut self) -> Self {
        self.somente_leitura = true;
        self
    }
}

/// Textos da grade (vêm do chamador, i18n).
#[derive(Debug, Clone, Copy)]
pub struct RotulosGrade<'a> {
    /// Nome da grade ("Lançamentos").
    pub grade: &'a str,
    /// "linha".
    pub linha: &'a str,
    /// "coluna".
    pub coluna: &'a str,
    /// Dito de uma célula que não aceita edição.
    pub somente_leitura: &'a str,
    /// Mostrado quando não há linhas.
    pub vazia: &'a str,
    /// "Editando" (nome acessível do campo de edição).
    pub editando: &'a str,
}

impl RotulosGrade<'static> {
    /// Textos em português do Brasil.
    pub const PT_BR: Self = Self {
        grade: "Grade",
        linha: "linha",
        coluna: "coluna",
        somente_leitura: "somente leitura",
        vazia: "Nenhuma linha. Adicione um lançamento para começar.",
        editando: "Editando célula",
    };
}

/// O que a grade devolve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoGrade {
    /// A célula ativa mudou (setas, Tab, clique).
    Selecionou {
        /// Linha ativa.
        linha: usize,
        /// Coluna ativa.
        coluna: usize,
    },
    /// Começou a edição de uma célula.
    IniciouEdicao {
        /// Linha editada.
        linha: usize,
        /// Coluna editada.
        coluna: usize,
    },
    /// A edição foi confirmada (`Enter`, `Tab` ou perda de foco). O app valida e aplica; para
    /// recusar, chama [`EstadoGrade::rejeitar`].
    Confirmou {
        /// Linha editada.
        linha: usize,
        /// Coluna editada.
        coluna: usize,
        /// O texto digitado.
        texto: String,
    },
    /// `Esc`: a edição foi descartada.
    Cancelou {
        /// Linha da edição.
        linha: usize,
        /// Coluna da edição.
        coluna: usize,
    },
    /// `Delete`/`Backspace` na célula ativa: o app limpa o valor.
    Limpou {
        /// Linha.
        linha: usize,
        /// Coluna.
        coluna: usize,
    },
}

/// Estado da grade (do app): célula ativa, edição em curso e a recusa da última validação.
#[derive(Debug, Clone, Default)]
pub struct EstadoGrade {
    /// Célula ativa: (linha, coluna).
    pub ativa: (usize, usize),
    /// Texto em edição; `None` fora da edição.
    pub edicao: Option<String>,
    /// Mensagem de erro da validação do app: (linha, coluna, mensagem).
    pub erro: Option<(usize, usize, String)>,
    rolar: bool,
    /// O campo de edição já recebeu o foco (para distinguir "ainda não" de "perdeu").
    foi_focado: bool,
}

impl EstadoGrade {
    /// Está editando?
    #[must_use]
    pub fn editando(&self) -> bool {
        self.edicao.is_some()
    }

    /// Começa a editar a célula ativa com `texto`.
    pub fn iniciar_edicao(&mut self, texto: impl Into<String>) {
        self.edicao = Some(texto.into());
        self.foi_focado = false;
        self.erro = None;
    }

    /// O app recusou o valor de [`EventoGrade::Confirmou`]: reabre a edição na mesma célula com
    /// o texto digitado e a mensagem de erro junto da célula.
    pub fn rejeitar(&mut self, linha: usize, coluna: usize, texto: &str, mensagem: &str) {
        self.ativa = (linha, coluna);
        self.edicao = Some(texto.to_owned());
        self.foi_focado = false;
        self.erro = Some((linha, coluna, mensagem.to_owned()));
        self.rolar = true;
    }
}

/// A grade editável.
///
/// ```ignore
/// let r = GradeEditavel::new("lancamentos", &colunas, linhas.len(), RotulosGrade::PT_BR)
///     .altura_maxima(240.0)
///     .show(ui, &mut estado, &|l, c| linhas[l][c].clone(), &|_, _| None);
/// if let Some(EventoGrade::Confirmou { linha, coluna, texto }) = r.evento { /* valida */ }
/// ```
#[derive(Debug)]
pub struct GradeEditavel<'a> {
    salt: Id,
    colunas: &'a [ColunaGrade<'a>],
    linhas: usize,
    rotulos: RotulosGrade<'a>,
    altura_maxima: Option<f32>,
}

/// Como a grade lê o texto de uma célula.
pub type LeitorDeCelula<'f> = &'f dyn Fn(usize, usize) -> String;
/// Como a grade lê o erro persistente de uma célula (validação do app).
pub type LeitorDeErro<'f> = &'f dyn Fn(usize, usize) -> Option<String>;

impl<'a> GradeEditavel<'a> {
    /// Uma grade com `linhas` linhas.
    pub fn new(
        id_salt: impl Hash + std::fmt::Debug,
        colunas: &'a [ColunaGrade<'a>],
        linhas: usize,
        rotulos: RotulosGrade<'a>,
    ) -> Self {
        Self {
            salt: Id::new(("bancada-midia-grade", id_salt)),
            colunas,
            linhas,
            rotulos,
            altura_maxima: None,
        }
    }

    /// Limita a altura (a grade rola por dentro e as linhas fora de vista não são desenhadas).
    #[must_use]
    pub fn altura_maxima(mut self, h: f32) -> Self {
        self.altura_maxima = Some(h);
        self
    }

    /// Desenha a grade; `valor` dá o texto de cada célula e `erro` o erro persistente.
    pub fn show(
        self,
        ui: &mut Ui,
        estado: &mut EstadoGrade,
        valor: LeitorDeCelula<'_>,
        erro: LeitorDeErro<'_>,
    ) -> RespostaMidia<EventoGrade> {
        let e = EstiloDs::do_contexto(ui.ctx());
        let geo = Geometria::nova(&e, self.colunas, self.linhas);
        estado.ativa = (
            estado.ativa.0.min(self.linhas.saturating_sub(1)),
            estado.ativa.1.min(self.colunas.len().saturating_sub(1)),
        );
        let mut evento = None;
        let altura = self.altura_maxima.unwrap_or(f32::INFINITY);
        let area = ScrollArea::both()
            .id_salt(self.salt.with("rolagem"))
            .max_height(altura)
            .auto_shrink([true, true]);
        let saida = area.show_viewport(ui, |ui, viewport| {
            self.desenhar(ui, &e, &geo, viewport, estado, valor, erro, &mut evento)
        });
        let resp = saida.inner;
        RespostaMidia::nova(resp, evento)
    }

    #[allow(clippy::too_many_arguments)]
    fn desenhar(
        &self,
        ui: &mut Ui,
        e: &EstiloDs,
        geo: &Geometria,
        viewport: Rect,
        estado: &mut EstadoGrade,
        valor: LeitorDeCelula<'_>,
        erro: LeitorDeErro<'_>,
        evento: &mut Option<EventoGrade>,
    ) -> egui::Response {
        let id = self.salt;
        let (_, rect) = ui.allocate_space(geo.total);
        let mut resp = ui.interact(rect, id, Sense::click());
        reter_teclas(ui, id, TUDO);
        let tem_foco = resp.has_focus();
        let id_editor = id.with("editor");
        let n_col = self.colunas.len();

        if self.linhas == 0 || n_col == 0 {
            ui.painter().text(
                rect.left_top() + vec2(geo.cab_linha, geo.altura_cab + geo.altura_linha),
                Align2::LEFT_CENTER,
                self.rotulos.vazia,
                e.fonte_corpo(),
                e.cor("color-text-secondary"),
            );
        }

        // Ponteiro.
        if (resp.clicked() || resp.double_clicked())
            && let Some(p) = resp.interact_pointer_pos()
            && let Some(alvo) = geo.celula_em(rect, p, self.linhas)
        {
            if estado.editando() && alvo != estado.ativa {
                confirmar(estado, evento);
            }
            if alvo != estado.ativa {
                estado.ativa = alvo;
                *evento = evento.take().or(Some(EventoGrade::Selecionou {
                    linha: alvo.0,
                    coluna: alvo.1,
                }));
            }
            resp.request_focus();
            if resp.double_clicked() && !self.colunas[alvo.1].somente_leitura {
                comecar(estado, valor(alvo.0, alvo.1), evento);
            }
        }

        // Teclado fora da edição.
        if tem_foco && !estado.editando() && self.linhas > 0 && n_col > 0 {
            self.teclado(ui, estado, valor, evento);
        }

        self.pintar(ui, e, geo, rect, viewport, estado, valor, erro, tem_foco);

        // Editor sobre a célula ativa.
        if estado.editando() {
            self.editor(ui, e, geo, rect, id, id_editor, estado, evento);
        }
        if estado.rolar {
            estado.rolar = false;
            let c = geo.rect_da_celula(rect, estado.ativa);
            ui.scroll_to_rect(
                c.with_min_y(c.min.y - geo.altura_cab)
                    .with_min_x(c.min.x - geo.cab_linha),
                None,
            );
        }
        let (l, c) = estado.ativa;
        let texto = if self.linhas > 0 && n_col > 0 {
            valor(l, c)
        } else {
            String::new()
        };
        let leitura = if self.colunas.get(c).is_some_and(|k| k.somente_leitura) {
            format!(", {}", self.rotulos.somente_leitura)
        } else {
            String::new()
        };
        let desc = format!(
            "{}: {} {}, {} {}, {texto}{leitura}",
            self.rotulos.grade,
            self.rotulos.linha,
            l + 1,
            self.rotulos.coluna,
            self.colunas.get(c).map_or("", |k| k.titulo),
        );
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, &desc));
        if evento.is_some() {
            resp.mark_changed();
        }
        resp
    }

    fn teclado(
        &self,
        ui: &Ui,
        estado: &mut EstadoGrade,
        valor: LeitorDeCelula<'_>,
        evento: &mut Option<EventoGrade>,
    ) {
        let (n_lin, n_col) = (self.linhas, self.colunas.len());
        let antes = estado.ativa;
        let (mut l, mut c) = antes;
        let (mut editar, mut limpar, mut digitado) = (false, false, String::new());
        ui.input_mut(|i| {
            let tecla = |i: &mut egui::InputState, m: Modifiers, k: Key| i.consume_key(m, k);
            if tecla(i, Modifiers::COMMAND, Key::Home) {
                (l, c) = (0, 0);
            } else if tecla(i, Modifiers::COMMAND, Key::End) {
                (l, c) = (n_lin - 1, n_col - 1);
            }
            if tecla(i, Modifiers::NONE, Key::ArrowDown) {
                l = (l + 1).min(n_lin - 1);
            }
            if tecla(i, Modifiers::NONE, Key::ArrowUp) {
                l = l.saturating_sub(1);
            }
            if tecla(i, Modifiers::NONE, Key::ArrowRight) {
                c = (c + 1).min(n_col - 1);
            }
            if tecla(i, Modifiers::NONE, Key::ArrowLeft) {
                c = c.saturating_sub(1);
            }
            if tecla(i, Modifiers::NONE, Key::PageDown) {
                l = (l + 10).min(n_lin - 1);
            }
            if tecla(i, Modifiers::NONE, Key::PageUp) {
                l = l.saturating_sub(10);
            }
            if tecla(i, Modifiers::NONE, Key::Home) {
                c = 0;
            }
            if tecla(i, Modifiers::NONE, Key::End) {
                c = n_col - 1;
            }
            // Tab percorre as células e só entrega o foco nas pontas.
            // Shift+Tab antes de Tab: o egui ignora o Shift extra ao casar o atalho.
            if (c > 0 || l > 0) && tecla(i, Modifiers::SHIFT, Key::Tab) {
                if c > 0 {
                    c -= 1;
                } else {
                    (l, c) = (l - 1, n_col - 1);
                }
            } else if (c + 1 < n_col || l + 1 < n_lin) && tecla(i, Modifiers::NONE, Key::Tab) {
                if c + 1 < n_col {
                    c += 1;
                } else {
                    (l, c) = (l + 1, 0);
                }
            }
            editar = tecla(i, Modifiers::NONE, Key::F2) || tecla(i, Modifiers::NONE, Key::Enter);
            limpar =
                tecla(i, Modifiers::NONE, Key::Delete) || tecla(i, Modifiers::NONE, Key::Backspace);
            i.events.retain(|ev| match ev {
                Event::Text(t) if !t.chars().any(char::is_control) => {
                    digitado.push_str(t);
                    false
                }
                _ => true,
            });
        });
        if (l, c) != antes {
            estado.ativa = (l, c);
            estado.rolar = true;
            *evento = Some(EventoGrade::Selecionou {
                linha: l,
                coluna: c,
            });
        }
        let (l, c) = estado.ativa;
        let editavel = !self.colunas[c].somente_leitura;
        if editavel && editar {
            comecar(estado, valor(l, c), evento);
        } else if editavel && !digitado.is_empty() {
            comecar(estado, digitado, evento);
        } else if editavel && limpar {
            *evento = Some(EventoGrade::Limpou {
                linha: l,
                coluna: c,
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn pintar(
        &self,
        ui: &Ui,
        e: &EstiloDs,
        g: &Geometria,
        rect: Rect,
        viewport: Rect,
        estado: &EstadoGrade,
        valor: LeitorDeCelula<'_>,
        erro: LeitorDeErro<'_>,
        tem_foco: bool,
    ) {
        let p = ui.painter_at(ui.clip_rect());
        let grade = Stroke::new(e.medidas.borda, e.cor("table-grid"));
        let (l0, l1) = g.linhas_visiveis(viewport, self.linhas);
        let topo_cab = rect.top() + viewport.min.y.max(0.0);
        let esq_cab = rect.left() + viewport.min.x.max(0.0);
        // Células.
        for l in l0..l1 {
            for (c, col) in self.colunas.iter().enumerate() {
                let r = g.rect_da_celula(rect, (l, c));
                if !r.intersects(ui.clip_rect()) {
                    continue;
                }
                let ativa = estado.ativa == (l, c);
                let fundo = if ativa {
                    e.cor("table-row-selected")
                } else if col.somente_leitura {
                    e.cor("field-bg-readonly")
                } else {
                    e.cor("field-bg")
                };
                p.rect_filled(r, 0.0, fundo);
                p.rect_stroke(r, 0.0, grade, egui::StrokeKind::Inside);
                if !(ativa && estado.editando()) {
                    texto_da_celula(&p, e, r, &valor(l, c), col);
                }
                let tem_erro = erro(l, c).is_some()
                    || estado.erro.as_ref().is_some_and(|x| (x.0, x.1) == (l, c));
                if tem_erro {
                    marca_de_erro(&p, e, r);
                }
                if col.somente_leitura && !ativa {
                    // Sem sinal de cor: o fundo de leitura já distingue; o texto fica suave.
                }
            }
        }
        // Cabeçalho de coluna e de linha, fixos ao rolar.
        let faixa = Rect::from_min_size(pos2(rect.left(), topo_cab), vec2(g.total.x, g.altura_cab));
        p.rect_filled(faixa, 0.0, e.cor("table-header-bg"));
        for (c, col) in self.colunas.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(rect.left() + g.x_da_coluna(c), topo_cab),
                vec2(g.largura_da_coluna(c), g.altura_cab),
            );
            p.rect_stroke(r, 0.0, grade, egui::StrokeKind::Inside);
            let cor = if estado.ativa.1 == c {
                e.cor("color-text-primary")
            } else {
                e.cor("color-text-secondary")
            };
            texto_cortado(
                &p,
                r.shrink2(vec2(e.medidas.respiro_controle, 0.0)),
                col.titulo,
                e.fonte_auxiliar(),
                cor,
                Align2::CENTER_CENTER,
            );
        }
        let lateral = Rect::from_min_size(pos2(esq_cab, rect.top()), vec2(g.cab_linha, g.total.y));
        p.rect_filled(lateral, 0.0, e.cor("table-header-bg"));
        for l in l0..l1 {
            let r = Rect::from_min_size(
                pos2(
                    esq_cab,
                    rect.top() + g.altura_cab + l as f32 * g.altura_linha,
                ),
                vec2(g.cab_linha, g.altura_linha),
            );
            p.rect_stroke(r, 0.0, grade, egui::StrokeKind::Inside);
            let cor = if estado.ativa.0 == l {
                e.cor("color-text-primary")
            } else {
                e.cor("color-text-secondary")
            };
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                (l + 1).to_string(),
                e.fonte_mono(),
                cor,
            );
        }
        let canto = Rect::from_min_size(pos2(esq_cab, topo_cab), vec2(g.cab_linha, g.altura_cab));
        p.rect_filled(canto, 0.0, e.cor("table-header-bg"));
        p.rect_stroke(canto, 0.0, grade, egui::StrokeKind::Inside);
        // Célula ativa por cima (contorno com o foco).
        if self.linhas > 0 && !self.colunas.is_empty() {
            let r = g.rect_da_celula(rect, estado.ativa);
            let traco = if tem_foco {
                e.anel_de_foco()
            } else {
                Stroke::new(e.medidas.largura_foco, e.cor("color-border-functional"))
            };
            p.rect_stroke(r, 0.0, traco, egui::StrokeKind::Inside);
            if tem_foco && !estado.editando() {
                let _ = foco_em;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn editor(
        &self,
        ui: &mut Ui,
        e: &EstiloDs,
        g: &Geometria,
        rect: Rect,
        id_grade: Id,
        id_editor: Id,
        estado: &mut EstadoGrade,
        evento: &mut Option<EventoGrade>,
    ) {
        let (l, c) = estado.ativa;
        let r = g.rect_da_celula(rect, (l, c));
        // Teclas de fim de edição, antes de o campo vê-las.
        let (enter, tab, shift_tab, esc) = ui.input_mut(|i| {
            let shift_tab = i.consume_key(Modifiers::SHIFT, Key::Tab);
            (
                i.consume_key(Modifiers::NONE, Key::Enter),
                !shift_tab && i.consume_key(Modifiers::NONE, Key::Tab),
                shift_tab,
                i.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let n_col = self.colunas.len();
        let mut texto = estado.edicao.take().unwrap_or_default();
        let campo = TextEdit::singleline(&mut texto)
            .id(id_editor)
            .font(
                if self.colunas[c].alinhamento == AlinhamentoColuna::Direita {
                    e.fonte_mono()
                } else {
                    e.fonte_corpo()
                },
            )
            .text_color(e.cor("field-fg"))
            .horizontal_align(match self.colunas[c].alinhamento {
                AlinhamentoColuna::Esquerda => egui::Align::LEFT,
                AlinhamentoColuna::Centro => egui::Align::Center,
                AlinhamentoColuna::Direita => egui::Align::RIGHT,
            })
            .frame(Frame::NONE)
            .margin(Margin::symmetric(
                e.medidas.respiro_controle.round() as i8,
                0,
            ))
            .event_filter(TUDO)
            .desired_width(r.width());
        ui.painter().rect(
            r,
            0.0,
            e.cor("field-bg"),
            Stroke::new(e.medidas.largura_foco, e.cor("field-border-focus")),
            egui::StrokeKind::Inside,
        );
        let resp = ui.put(r, campo);
        resp.widget_info(|| WidgetInfo::text_edit(true, "", texto.as_str(), self.rotulos.editando));
        if !estado.foi_focado {
            resp.request_focus();
            if resp.has_focus() {
                estado.foi_focado = true;
            }
        }
        let perdeu = estado.foi_focado && !resp.has_focus();
        if estado.foi_focado || resp.has_focus() {
            estado.foi_focado = true;
        }
        if let Some((el, ec, msg)) = &estado.erro
            && (*el, *ec) == (l, c)
        {
            mensagem_de_erro(ui, e, id_editor, r, msg);
        }
        estado.edicao = Some(texto);
        if esc {
            estado.edicao = None;
            estado.erro = None;
            *evento = Some(EventoGrade::Cancelou {
                linha: l,
                coluna: c,
            });
            ui.memory_mut(|m| m.request_focus(id_grade));
        } else if enter || tab || shift_tab || perdeu {
            confirmar(estado, evento);
            if enter && l + 1 < self.linhas {
                estado.ativa = (l + 1, c);
            } else if tab && c + 1 < n_col {
                estado.ativa = (l, c + 1);
            } else if tab && l + 1 < self.linhas {
                estado.ativa = (l + 1, 0);
            } else if shift_tab && c > 0 {
                estado.ativa = (l, c - 1);
            }
            estado.rolar = true;
            if !perdeu {
                ui.memory_mut(|m| m.request_focus(id_grade));
            }
        }
    }
}

/// Começa a edição e devolve o evento.
fn comecar(estado: &mut EstadoGrade, texto: String, evento: &mut Option<EventoGrade>) {
    estado.iniciar_edicao(texto);
    *evento = Some(EventoGrade::IniciouEdicao {
        linha: estado.ativa.0,
        coluna: estado.ativa.1,
    });
}

/// Fecha a edição e devolve o texto ao app.
fn confirmar(estado: &mut EstadoGrade, evento: &mut Option<EventoGrade>) {
    if let Some(texto) = estado.edicao.take() {
        estado.erro = None;
        *evento = Some(EventoGrade::Confirmou {
            linha: estado.ativa.0,
            coluna: estado.ativa.1,
            texto,
        });
    }
}

/// As medidas derivadas da Densidade e das colunas.
struct Geometria {
    altura_linha: f32,
    altura_cab: f32,
    cab_linha: f32,
    larguras: Vec<f32>,
    total: egui::Vec2,
}

impl Geometria {
    fn nova(e: &EstiloDs, colunas: &[ColunaGrade<'_>], linhas: usize) -> Self {
        let altura_linha = e.medidas.altura_linha;
        let larguras: Vec<f32> = colunas.iter().map(|c| c.largura * altura_linha).collect();
        let cab_linha = altura_linha * 1.5;
        let altura_cab = altura_linha;
        let largura = cab_linha + larguras.iter().sum::<f32>();
        let corpo = (linhas.max(2)) as f32 * altura_linha;
        Self {
            altura_linha,
            altura_cab,
            cab_linha,
            larguras,
            total: vec2(largura, altura_cab + corpo),
        }
    }

    fn x_da_coluna(&self, c: usize) -> f32 {
        self.cab_linha + self.larguras[..c].iter().sum::<f32>()
    }

    fn largura_da_coluna(&self, c: usize) -> f32 {
        self.larguras[c]
    }

    fn rect_da_celula(&self, rect: Rect, (l, c): (usize, usize)) -> Rect {
        Rect::from_min_size(
            pos2(
                rect.left() + self.x_da_coluna(c),
                rect.top() + self.altura_cab + l as f32 * self.altura_linha,
            ),
            vec2(self.larguras[c], self.altura_linha),
        )
    }

    fn celula_em(&self, rect: Rect, p: Pos2, linhas: usize) -> Option<(usize, usize)> {
        let (x, y) = (
            p.x - rect.left() - self.cab_linha,
            p.y - rect.top() - self.altura_cab,
        );
        if x < 0.0 || y < 0.0 {
            return None;
        }
        let l = (y / self.altura_linha) as usize;
        let mut acc = 0.0;
        let c = self.larguras.iter().position(|w| {
            acc += w;
            x < acc
        })?;
        (l < linhas).then_some((l, c))
    }

    fn linhas_visiveis(&self, viewport: Rect, linhas: usize) -> (usize, usize) {
        let a = ((viewport.min.y - self.altura_cab) / self.altura_linha)
            .floor()
            .max(0.0) as usize;
        let b = ((viewport.max.y - self.altura_cab) / self.altura_linha)
            .ceil()
            .max(0.0) as usize;
        (a.min(linhas), (b + 1).min(linhas))
    }
}

fn texto_da_celula(p: &egui::Painter, e: &EstiloDs, r: Rect, texto: &str, col: &ColunaGrade<'_>) {
    let (fonte, ancora) = match col.alinhamento {
        AlinhamentoColuna::Esquerda => (e.fonte_corpo(), Align2::LEFT_CENTER),
        AlinhamentoColuna::Centro => (e.fonte_corpo(), Align2::CENTER_CENTER),
        AlinhamentoColuna::Direita => (e.fonte_mono(), Align2::RIGHT_CENTER),
    };
    let cor = if col.somente_leitura {
        e.cor("color-text-secondary")
    } else {
        e.cor("field-fg")
    };
    texto_cortado(
        p,
        r.shrink2(vec2(e.medidas.respiro_controle, 0.0)),
        texto,
        fonte,
        cor,
        ancora,
    );
}

/// Texto numa área, cortado pelo retângulo (sem reticências: o conteúdo completo está na dica
/// e na descrição acessível).
fn texto_cortado(
    p: &egui::Painter,
    area: Rect,
    texto: &str,
    fonte: egui::FontId,
    cor: egui::Color32,
    ancora: Align2,
) {
    let pos = match ancora {
        Align2::LEFT_CENTER => area.left_center(),
        Align2::RIGHT_CENTER => area.right_center(),
        _ => area.center(),
    };
    p.with_clip_rect(area.intersect(p.clip_rect()))
        .text(pos, ancora, texto, fonte, cor);
}

/// Triângulo no canto superior direito da célula com erro.
fn marca_de_erro(p: &egui::Painter, e: &EstiloDs, r: Rect) {
    let lado = e.medidas.altura_linha * 0.35;
    p.add(egui::Shape::convex_polygon(
        vec![
            pos2(r.right() - lado, r.top()),
            pos2(r.right(), r.top()),
            pos2(r.right(), r.top() + lado),
        ],
        e.cor("color-danger"),
        Stroke::NONE,
    ));
}

/// A mensagem de erro embaixo da célula em edição, por cima do resto.
fn mensagem_de_erro(ui: &Ui, e: &EstiloDs, id: Id, r: Rect, msg: &str) {
    let p = ui
        .ctx()
        .layer_painter(LayerId::new(Order::Tooltip, id.with("erro")));
    let galley = p.layout_no_wrap(msg.to_owned(), e.fonte_auxiliar(), e.cor("color-danger"));
    let caixa = Rect::from_min_size(
        pos2(r.left(), r.bottom() + e.medidas.borda),
        galley.size() + vec2(e.medidas.respiro_controle * 2.0, e.medidas.vao),
    );
    p.rect(
        caixa,
        e.raio(2),
        e.cor("color-popup"),
        Stroke::new(e.medidas.borda, e.cor("color-danger")),
        egui::StrokeKind::Inside,
    );
    p.galley(
        caixa.min + vec2(e.medidas.respiro_controle, e.medidas.vao / 2.0),
        galley,
        e.cor("color-danger"),
    );
}
