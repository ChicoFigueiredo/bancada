//! Gabarito de célula de notebook: gutter com número e estado, entrada mono editável, saída
//! abaixo e ações da célula ao pairar ou focar.
//!
//! Dois modos, como nos notebooks conhecidos: **comando** (o foco está na margem da célula;
//! `Enter` entra na edição, `Shift+Enter` executa e avança, `Ctrl+Enter` executa sem avançar) e
//! **edição** (o foco está na entrada; `Esc` volta ao modo comando, `Shift+Enter`/`Ctrl+Enter`
//! executam). O app é dono do texto e do estado de execução; a célula só devolve eventos.

use super::comum::{
    BotaoCompacto, Conteudo, Glifo, RespostaMidia, SETAS_ESC, botao_compacto, foco_em,
};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align, Color32, Context, Frame, Id, Key, Layout, Margin, Modifiers, Pos2, Rect, RichText,
    Sense, Shape, Stroke, TextEdit, Ui, UiBuilder, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// Estado de execução de uma célula (o gutter mostra número e uma palavra, não só cor).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstadoCelula {
    /// Ainda não executada nesta sessão (ou editada depois da última execução).
    #[default]
    Ociosa,
    /// Em execução (o gutter anima um indicador; as ações oferecem Interromper).
    Executando,
    /// Terminou sem erro.
    Ok,
    /// Terminou com erro (a saída traz a mensagem).
    Erro,
}

/// O que a célula devolve (um por quadro, o de maior prioridade).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoCelula {
    /// Executar a célula. `avancar` é `true` com `Shift+Enter`: o app seleciona a próxima célula
    /// (use [`focar_celula`]); `false` com `Ctrl+Enter` e com o botão.
    Executar {
        /// Seguir para a próxima célula depois de executar.
        avancar: bool,
    },
    /// Interromper a execução em curso.
    Interromper,
    /// Duplicar a célula.
    Duplicar,
    /// Excluir a célula (o app confirma ou oferece desfazer).
    Excluir,
    /// Mover a célula uma posição para cima.
    MoverAcima,
    /// Mover a célula uma posição para baixo.
    MoverAbaixo,
    /// `Esc`: saiu da edição para o modo comando.
    SairDaEdicao,
    /// `Enter` ou clique: o foco entrou na entrada.
    EntrouNaEdicao,
    /// O texto da entrada mudou.
    Editada,
    /// Clique na margem: a célula foi selecionada.
    Selecionada,
}

/// Textos da célula (vêm do chamador, i18n).
#[derive(Debug, Clone, Copy)]
pub struct RotulosCelula<'a> {
    /// "Célula".
    pub celula: &'a str,
    /// Nome de cada estado, mostrado no gutter e lido pelo leitor de tela.
    pub ociosa: &'a str,
    /// "Executando".
    pub executando: &'a str,
    /// "Concluída".
    pub ok: &'a str,
    /// "Erro".
    pub erro: &'a str,
    /// Nome da entrada ("Entrada da célula").
    pub entrada: &'a str,
    /// Ações.
    pub executar: &'a str,
    /// "Interromper".
    pub interromper: &'a str,
    /// "Duplicar célula".
    pub duplicar: &'a str,
    /// "Excluir célula".
    pub excluir: &'a str,
    /// "Mover para cima".
    pub mover_acima: &'a str,
    /// "Mover para baixo".
    pub mover_abaixo: &'a str,
}

impl RotulosCelula<'static> {
    /// Textos em português do Brasil.
    pub const PT_BR: Self = Self {
        celula: "Célula",
        ociosa: "ociosa",
        executando: "executando",
        ok: "concluída",
        erro: "erro",
        entrada: "Entrada da célula",
        executar: "Executar célula",
        interromper: "Interromper execução",
        duplicar: "Duplicar célula",
        excluir: "Excluir célula",
        mover_acima: "Mover célula para cima",
        mover_abaixo: "Mover célula para baixo",
    };
}

/// A célula de notebook.
///
/// ```ignore
/// let r = CelulaNotebook::new(("celula", c.id), &mut c.codigo, RotulosCelula::PT_BR)
///     .numero(c.execucao).estado(c.estado).saida(c.saida.as_deref()).show(ui);
/// if let Some(EventoCelula::Executar { avancar }) = r.evento { /* … */ }
/// ```
#[derive(Debug)]
pub struct CelulaNotebook<'a> {
    salt: Id,
    numero: Option<u32>,
    estado: EstadoCelula,
    entrada: &'a mut String,
    saida: Option<&'a str>,
    somente_leitura: bool,
    selecionada: bool,
    com_acoes: bool,
    dica: &'a str,
    rotulos: RotulosCelula<'a>,
}

/// O id da margem (modo comando) de uma célula, igual em qualquer `Ui`.
fn id_da_margem(salt: Id) -> Id {
    salt.with("margem")
}

/// O id da entrada (modo edição) de uma célula.
fn id_da_entrada(salt: Id) -> Id {
    salt.with("entrada")
}

fn salt_de(id_salt: impl Hash + std::fmt::Debug) -> Id {
    Id::new(("bancada-midia-celula", id_salt))
}

/// Leva o foco à margem da célula (modo comando); o app chama depois de `Executar { avancar }`.
pub fn focar_celula(ctx: &Context, id_salt: impl Hash + std::fmt::Debug) {
    ctx.memory_mut(|m| m.request_focus(id_da_margem(salt_de(id_salt))));
}

/// Leva o foco à entrada da célula (modo edição), por exemplo depois de inserir uma célula.
pub fn editar_celula(ctx: &Context, id_salt: impl Hash + std::fmt::Debug) {
    ctx.memory_mut(|m| m.request_focus(id_da_entrada(salt_de(id_salt))));
}

impl<'a> CelulaNotebook<'a> {
    /// Uma célula com a entrada do app. `id_salt` identifica a célula entre quadros.
    pub fn new(
        id_salt: impl Hash + std::fmt::Debug,
        entrada: &'a mut String,
        rotulos: RotulosCelula<'a>,
    ) -> Self {
        Self {
            salt: salt_de(id_salt),
            numero: None,
            estado: EstadoCelula::Ociosa,
            entrada,
            saida: None,
            somente_leitura: false,
            selecionada: false,
            com_acoes: true,
            dica: "",
            rotulos,
        }
    }

    /// O número de execução (`[3]`).
    #[must_use]
    pub fn numero(mut self, numero: Option<u32>) -> Self {
        self.numero = numero;
        self
    }

    /// O estado de execução.
    #[must_use]
    pub fn estado(mut self, estado: EstadoCelula) -> Self {
        self.estado = estado;
        self
    }

    /// A saída, abaixo da entrada (vazia ou `None`: sem área de saída).
    #[must_use]
    pub fn saida(mut self, saida: Option<&'a str>) -> Self {
        self.saida = saida.filter(|s| !s.is_empty());
        self
    }

    /// Entrada só para leitura (a execução continua disponível).
    #[must_use]
    pub fn somente_leitura(mut self, v: bool) -> Self {
        self.somente_leitura = v;
        self
    }

    /// Marca a célula como selecionada mesmo sem foco (seleção em lote do app).
    #[must_use]
    pub fn selecionada(mut self, v: bool) -> Self {
        self.selecionada = v;
        self
    }

    /// Mostra (padrão) ou esconde as ações ao pairar/focar.
    #[must_use]
    pub fn com_acoes(mut self, v: bool) -> Self {
        self.com_acoes = v;
        self
    }

    /// Texto de dica da entrada vazia.
    #[must_use]
    pub fn dica(mut self, dica: &'a str) -> Self {
        self.dica = dica;
        self
    }

    /// Desenha a célula e devolve o evento do quadro.
    pub fn show(self, ui: &mut Ui) -> RespostaMidia<EventoCelula> {
        let e = EstiloDs::do_contexto(ui.ctx());
        let Self {
            salt,
            numero,
            estado,
            entrada,
            saida,
            somente_leitura,
            selecionada,
            com_acoes,
            dica,
            rotulos,
        } = self;
        let (id_margem, id_entrada) = (id_da_margem(salt), id_da_entrada(salt));
        let ctx = ui.ctx().clone();
        let editando = ctx.memory(|m| m.has_focus(id_entrada));
        let comando = ctx.memory(|m| m.has_focus(id_margem));
        let mut evento = teclas(&ctx, id_margem, id_entrada, editando, comando);

        let inicio_do_fundo = ui.painter().add(Shape::Noop);
        let gutter_l = e.medidas.altura_controle * 2.0;
        let vao = e.medidas.vao;
        let mut r_margem = None;
        let mut r_entrada = None;
        let mut interior = None;
        let quadro = ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            let (_, g) = ui.allocate_space(vec2(gutter_l, e.medidas.altura_controle * 2.0));
            let margem = ui.interact(g, id_margem, Sense::click());
            let nome = format!(
                "{} {}: {}",
                rotulos.celula,
                numero.map_or_else(String::new, |n| n.to_string()),
                nome_do_estado(&rotulos, estado)
            );
            margem.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, &nome));
            r_margem = Some((margem, g));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = vao;
                ui.set_width(ui.available_width());
                let (resp, rect) =
                    campo_de_entrada(ui, &e, id_entrada, entrada, somente_leitura, dica, &rotulos);
                r_entrada = Some(resp);
                interior = Some(rect);
                if let Some(s) = saida {
                    saida_da_celula(ui, &e, s, estado == EstadoCelula::Erro);
                }
            });
        });
        let rect = quadro.response.rect;
        let (margem, g_rect) = r_margem.expect("margem sempre existe");
        let entrada_resp = r_entrada.expect("entrada sempre existe");

        let foco_nas_acoes = ids_de_acoes(&ctx, salt)
            .iter()
            .any(|i| ctx.memory(|m| m.has_focus(*i)));
        let dentro = editando || comando || foco_nas_acoes;
        let ativa = dentro || selecionada;
        let hover = ctx.pointer_hover_pos().is_some_and(|p| rect.contains(p));
        if com_acoes && (dentro || hover) {
            if let Some(ev) = acoes(ui, &e, salt, rect, estado, &rotulos) {
                evento = Some(ev);
            }
        } else {
            ctx.data_mut(|d| d.insert_temp(salt.with("acoes"), Vec::<Id>::new()));
        }
        pintar_fundo(ui, &e, inicio_do_fundo, rect, g_rect, ativa);
        pintar_gutter(ui, &e, g_rect, numero, estado, &rotulos, ativa);
        if comando {
            foco_em(ui, &e, g_rect, e.raio(2));
        }
        if let Some(i) = interior
            && entrada_resp.has_focus()
        {
            foco_em(ui, &e, i, e.raio(2));
        }

        if evento.is_none() {
            if entrada_resp.gained_focus() && !editando {
                evento = Some(EventoCelula::EntrouNaEdicao);
            } else if entrada_resp.changed() {
                evento = Some(EventoCelula::Editada);
            } else if margem.clicked() {
                evento = Some(EventoCelula::Selecionada);
            }
        }
        let mut resposta = quadro.response;
        if matches!(evento, Some(EventoCelula::Editada)) {
            resposta.mark_changed();
        }
        RespostaMidia::nova(resposta, evento)
    }
}

fn nome_do_estado<'a>(r: &RotulosCelula<'a>, e: EstadoCelula) -> &'a str {
    match e {
        EstadoCelula::Ociosa => r.ociosa,
        EstadoCelula::Executando => r.executando,
        EstadoCelula::Ok => r.ok,
        EstadoCelula::Erro => r.erro,
    }
}

/// Teclado dos dois modos; consome as teclas antes de os widgets as verem.
fn teclas(
    ctx: &Context,
    id_margem: Id,
    id_entrada: Id,
    editando: bool,
    comando: bool,
) -> Option<EventoCelula> {
    if !editando && !comando {
        return None;
    }
    let (ctrl, shift, enter, esc) = ctx.input_mut(|i| {
        (
            i.consume_key(Modifiers::COMMAND, Key::Enter),
            i.consume_key(Modifiers::SHIFT, Key::Enter),
            !editando && i.consume_key(Modifiers::NONE, Key::Enter),
            editando && i.consume_key(Modifiers::NONE, Key::Escape),
        )
    });
    if ctrl {
        Some(EventoCelula::Executar { avancar: false })
    } else if shift {
        Some(EventoCelula::Executar { avancar: true })
    } else if enter {
        ctx.memory_mut(|m| m.request_focus(id_entrada));
        Some(EventoCelula::EntrouNaEdicao)
    } else if esc {
        ctx.memory_mut(|m| m.request_focus(id_margem));
        Some(EventoCelula::SairDaEdicao)
    } else {
        None
    }
}

/// A entrada mono, com o quadro do campo; devolve a resposta do editor e o retângulo do quadro.
fn campo_de_entrada(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    texto: &mut String,
    somente_leitura: bool,
    dica: &str,
    rotulos: &RotulosCelula<'_>,
) -> (egui::Response, Rect) {
    let fundo = if somente_leitura {
        e.cor("field-bg-readonly")
    } else {
        e.cor("field-bg")
    };
    let mut quadro = Frame::new()
        .fill(fundo)
        .corner_radius(e.raio(2))
        .inner_margin(Margin::same(e.medidas.vao.round() as i8))
        .begin(ui);
    let edit = TextEdit::multiline(texto)
        .id(id)
        .font(e.fonte_mono())
        .text_color(e.cor("field-fg"))
        .hint_text(RichText::new(dica).color(e.cor("field-placeholder")))
        .desired_width(f32::INFINITY)
        .desired_rows(1)
        .frame(Frame::NONE)
        .event_filter(SETAS_ESC)
        .interactive(!somente_leitura);
    let resp = quadro.content_ui.add(edit);
    resp.widget_info(|| WidgetInfo::text_edit(true, "", texto.as_str(), rotulos.entrada));
    let foco = resp.has_focus();
    quadro.frame.stroke = Stroke::new(
        e.medidas.borda,
        if foco {
            e.cor("field-border-focus")
        } else {
            e.cor("field-border")
        },
    );
    let r = quadro.end(ui);
    (resp, r.rect)
}

/// A saída: texto mono sobre `cell-output-bg`; em erro, na cor de perigo e com a borda marcada.
fn saida_da_celula(ui: &mut Ui, e: &EstiloDs, texto: &str, erro: bool) {
    let cor = if erro {
        e.cor("color-danger")
    } else {
        e.cor("field-fg")
    };
    let mut quadro = Frame::new()
        .fill(e.cor("cell-output-bg"))
        .corner_radius(e.raio(2))
        .inner_margin(Margin::same(e.medidas.vao.round() as i8))
        .begin(ui);
    quadro
        .content_ui
        .set_width(quadro.content_ui.available_width());
    quadro.content_ui.add(
        egui::Label::new(RichText::new(texto).font(e.fonte_mono()).color(cor)).selectable(true),
    );
    if erro {
        quadro.frame.stroke = Stroke::new(e.medidas.borda, e.cor("color-danger"));
    }
    quadro.end(ui);
}

fn ids_de_acoes(ctx: &Context, salt: Id) -> Vec<Id> {
    ctx.data(|d| d.get_temp::<Vec<Id>>(salt.with("acoes")))
        .unwrap_or_default()
}

/// A barra de ações, no canto superior direito; devolve o evento do clique.
fn acoes(
    ui: &mut Ui,
    e: &EstiloDs,
    salt: Id,
    rect: Rect,
    estado: EstadoCelula,
    r: &RotulosCelula<'_>,
) -> Option<EventoCelula> {
    let lado = e.medidas.altura_controle;
    let largura = lado * 5.0;
    let area = Rect::from_min_size(
        pos2(
            rect.right() - largura - e.medidas.vao,
            rect.top() - lado * 0.5,
        ),
        vec2(largura, lado),
    );
    let mut ev = None;
    let mut ids = Vec::new();
    let mut barra = ui.new_child(
        UiBuilder::new()
            .id_salt(salt.with("barra"))
            .max_rect(area)
            .layout(Layout::left_to_right(Align::Center)),
    );
    barra.spacing_mut().item_spacing.x = 0.0;
    // A barra flutua sobre a borda superior: fundo próprio para ler sobre a célula.
    barra.painter().rect(
        area,
        e.raio(2),
        e.cor("cell-bg"),
        e.borda(),
        egui::StrokeKind::Inside,
    );
    let executando = estado == EstadoCelula::Executando;
    let lista = [
        (
            if executando {
                Glifo::Parar
            } else {
                Glifo::Tocar
            },
            if executando {
                r.interromper
            } else {
                r.executar
            },
            if executando {
                EventoCelula::Interromper
            } else {
                EventoCelula::Executar { avancar: false }
            },
            false,
        ),
        (Glifo::Cima, r.mover_acima, EventoCelula::MoverAcima, false),
        (
            Glifo::Baixo,
            r.mover_abaixo,
            EventoCelula::MoverAbaixo,
            false,
        ),
        (Glifo::Duplicar, r.duplicar, EventoCelula::Duplicar, false),
        (Glifo::Fechar, r.excluir, EventoCelula::Excluir, true),
    ];
    for (i, (g, rotulo, evento, perigo)) in lista.into_iter().enumerate() {
        let resp = botao_compacto(
            &mut barra,
            e,
            i,
            BotaoCompacto::novo(Conteudo::Glifo(g), rotulo).perigo(perigo),
        );
        ids.push(resp.id);
        if resp.clicked() {
            ev = Some(evento);
        }
    }
    ui.ctx()
        .data_mut(|d| d.insert_temp(salt.with("acoes"), ids));
    ev
}

fn pintar_fundo(
    ui: &Ui,
    e: &EstiloDs,
    onde: egui::layers::ShapeIdx,
    rect: Rect,
    gutter: Rect,
    ativa: bool,
) {
    let raio = e.raio(3);
    let mut formas = vec![Shape::rect_filled(rect, raio, e.cor("cell-bg"))];
    formas.push(Shape::rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
        egui::StrokeKind::Inside,
    ));
    // Marca da célula ativa: faixa na borda esquerda (forma, não só cor).
    let largura = e.medidas.largura_foco * 2.0;
    let faixa = Rect::from_min_max(
        rect.left_top(),
        pos2(rect.left() + largura, rect.top() + rect.height()),
    );
    if ativa {
        formas.push(Shape::rect_filled(faixa, raio, e.cor("cell-active-mark")));
    }
    let _ = gutter;
    ui.painter().set(onde, Shape::Vec(formas));
}

fn pintar_gutter(
    ui: &Ui,
    e: &EstiloDs,
    g: Rect,
    numero: Option<u32>,
    estado: EstadoCelula,
    r: &RotulosCelula<'_>,
    ativa: bool,
) {
    let cor_estado = match estado {
        EstadoCelula::Ociosa => e.cor("color-text-secondary"),
        EstadoCelula::Executando => e.cor("color-pending"),
        EstadoCelula::Ok => e.cor("color-success"),
        EstadoCelula::Erro => e.cor("color-danger"),
    };
    let p = ui.painter();
    let marca = match (estado, numero) {
        (EstadoCelula::Executando, _) => "[*]".to_owned(),
        (_, Some(n)) => format!("[{n}]"),
        (_, None) => "[ ]".to_owned(),
    };
    let topo = pos2(
        g.center().x + e.medidas.largura_foco,
        g.top() + e.medidas.altura_controle * 0.6,
    );
    p.text(
        topo,
        egui::Align2::CENTER_CENTER,
        marca,
        e.fonte_mono(),
        if ativa {
            e.cor("color-text-primary")
        } else {
            e.cor("color-text-secondary")
        },
    );
    let linha2 = pos2(topo.x, topo.y + e.medidas.altura_controle * 0.6);
    let texto = p.text(
        linha2,
        egui::Align2::CENTER_CENTER,
        nome_do_estado(r, estado),
        e.fonte_auxiliar(),
        cor_estado,
    );
    if estado == EstadoCelula::Executando && ui.style().animation_time > 0.0 {
        // À esquerda do texto medido, com um vão: nunca por cima da palavra.
        let raio = e.fonte_auxiliar().size * 0.4;
        let centro = pos2(
            texto.left() - raio - e.medidas.vao / 2.0 - e.medidas.largura_foco,
            texto.center().y,
        );
        gira(ui, e, centro, cor_estado);
    }
}

/// Indicador giratório do estado "executando".
fn gira(ui: &Ui, e: &EstiloDs, c: Pos2, cor: Color32) {
    use std::f32::consts::TAU;
    let t = ui.input(|i| i.time) as f32;
    let r = e.fonte_auxiliar().size * 0.4;
    let a0 = t * TAU;
    let pts: Vec<Pos2> = (0..=10)
        .map(|k| {
            let a = a0 + 0.75 * TAU * k as f32 / 10.0;
            pos2(c.x + r * a.cos(), c.y + r * a.sin())
        })
        .collect();
    ui.painter()
        .add(Shape::line(pts, Stroke::new(e.medidas.largura_foco, cor)));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(50));
}
