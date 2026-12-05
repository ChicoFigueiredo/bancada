//! Família `entrada` (spec §6): campos, números, datas, escolhas e controles de faixa.
//!
//! O app é dono do estado (`&mut T`); o componente desenha e devolve a [`egui::Response`] (ou um
//! pedido, como o [`PedidoDeCaminho`]). Pinta só com [`EstiloDs`] (`field-*`, `check-*`,
//! `switch-*`, `slider-*`); rótulos e textos vêm do chamador ([`TextosDoCampo`] traz o padrão em
//! português, substituível).
//!
//! | Componente | API |
//! |---|---|
//! | Campo simples, multilinha, senha | [`Campo::simples`], [`Campo::multilinha`], [`Campo::senha`] |
//! | Busca | [`busca`] |
//! | Máscara | [`campo_mascarado`], [`aplicar_mascara`], [`desmascarar`] |
//! | Número com stepper (pt-BR) | [`campo_numero`], [`Limites`], [`formatar_numero`], [`ler_numero`] |
//! | Data e hora | [`campo_data`], [`campo_hora`], [`Data`], [`Hora`] |
//! | Arquivo e pasta | [`campo_caminho`], [`TipoCaminho`], [`PedidoDeCaminho`] |
//! | Triestado, radio, switch | [`caixa_triestado`], [`Triestado`], [`grupo_radio`], [`interruptor`] |
//! | Slider e range | [`deslizante`], [`intervalo`] |
//! | Color picker | [`seletor_de_cor`], [`formatar_hex`], [`ler_hex`] |
//!
//! Todo campo com rótulo usa o [`Campo`]: rótulo sempre visível acima, ajuda ou erro inline
//! abaixo, borda `field-border-error` no erro e `field-bg-readonly` na leitura.

mod caminho;
mod cor;
mod data;
mod escolha;
mod faixa;
mod mascara;
mod numero;

pub use caminho::{PedidoDeCaminho, TipoCaminho, campo_caminho};
pub use cor::{formatar_hex, ler_hex, seletor_de_cor};
pub use data::{Data, Hora, TextosDeCalendario, campo_data, campo_hora};
pub use escolha::{Triestado, caixa_triestado, grupo_radio, interruptor};
pub use faixa::{deslizante, deslizante_com_passo, intervalo, intervalo_com_passo};
pub use mascara::{aplicar_mascara, campo_mascarado, desmascarar, mascara_completa};
pub use numero::{Limites, campo_numero, formatar_numero, ler_numero};

use super::botao_simbolo;
use super::estilo::EstiloDs;
use super::seletor_unicode::ConfigSeletor;
use egui::text::{CCursor, CCursorRange};
use egui::text_edit::TextEditState;
use egui::{
    Align, Frame, Id, Key, Margin, Modifiers, Response, RichText, Sense, Stroke, StrokeKind,
    TextBuffer, TextEdit, Ui, WidgetInfo, WidgetType, vec2,
};
use std::hash::Hash;

/// Textos fixos dos campos (rótulos de botões internos e mensagens). O padrão é pt-BR; o app
/// passa os seus para outro idioma.
#[derive(Debug, Clone)]
pub struct TextosDoCampo<'a> {
    /// Botão de senha: revelar.
    pub mostrar: &'a str,
    /// Botão de senha: esconder.
    pub ocultar: &'a str,
    /// Botão de limpar (nome acessível).
    pub limpar: &'a str,
    /// Botão do campo de arquivo/pasta.
    pub procurar: &'a str,
    /// Stepper: diminuir (nome acessível).
    pub diminuir: &'a str,
    /// Stepper: aumentar (nome acessível).
    pub aumentar: &'a str,
    /// Mensagem de texto que não se lê como valor (número, data, hora, hex).
    pub formato_invalido: &'a str,
    /// Mensagem de máscara preenchida pela metade.
    pub mascara_incompleta: &'a str,
    /// Botão do calendário (nome acessível).
    pub abrir_calendario: &'a str,
    /// Rótulo do campo hex do seletor de cor.
    pub hex: &'a str,
    /// Nome acessível da amostra de cor.
    pub cor: &'a str,
    /// Meses, dias da semana e botões do calendário.
    pub calendario: TextosDeCalendario<'a>,
}

impl Default for TextosDoCampo<'_> {
    fn default() -> Self {
        Self {
            mostrar: "Mostrar",
            ocultar: "Ocultar",
            limpar: "Limpar",
            procurar: "Procurar…",
            diminuir: "Diminuir",
            aumentar: "Aumentar",
            formato_invalido: "Formato inválido",
            mascara_incompleta: "Preencha todos os dígitos",
            abrir_calendario: "Abrir calendário",
            hex: "Hex",
            cor: "Cor",
            calendario: TextosDeCalendario::default(),
        }
    }
}

/// Configuração de um campo com rótulo (`field-label`), ajuda e erro inline (`field-help`,
/// `field-border-error`). Monte com o construtor encadeado e termine no tipo de campo:
///
/// ```ignore
/// Campo::novo("E-mail").ajuda("Usado só para o aviso de conta").erro(erro.as_deref())
///     .simples(ui, &mut email);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Campo<'a> {
    pub(crate) rotulo: &'a str,
    pub(crate) ajuda: Option<&'a str>,
    pub(crate) erro: Option<&'a str>,
    pub(crate) somente_leitura: bool,
    pub(crate) placeholder: &'a str,
    pub(crate) id: Option<Id>,
    pub(crate) largura: Option<f32>,
    pub(crate) linhas: usize,
    pub(crate) limpavel: bool,
    pub(crate) simbolos: bool,
    pub(crate) config_simbolos: Option<ConfigSeletor>,
    pub(crate) hoje: Option<Data>,
    pub(crate) textos: TextosDoCampo<'a>,
}

impl<'a> Campo<'a> {
    /// Campo com `rotulo` (vazio = sem rótulo; use só em contextos onde outro texto o nomeia).
    #[must_use]
    pub fn novo(rotulo: &'a str) -> Self {
        Self {
            rotulo,
            linhas: 4,
            ..Self::default()
        }
    }

    /// Liga (padrão: desligado) o botão Ω fixo na borda direita do campo (só em [`Campo::simples`]
    /// e [`Campo::multilinha`], editáveis). Clique abre o seletor de símbolos ancorado no campo,
    /// com `origem` = [`Campo::id_do_texto`]; o foco e o cursor ficam no campo e a largura do
    /// botão é reservada (o texto não passa por baixo). Quem consome a escolha é o app:
    ///
    /// ```ignore
    /// let origem = Campo::id_do_texto("expr");
    /// Campo::novo("Expressão").id("expr").com_simbolos().simples(ui, &mut expr);
    /// if let Some(e) = seletor_unicode(ui.ctx()) && e.origem == origem {
    ///     inserir_no_campo_por_id(ui.ctx(), origem, &mut expr, &e.texto);
    /// }
    /// ```
    ///
    /// Nome e dica: "Inserir símbolo (Ctrl+Shift+Espaço)" (`Cmd` no macOS), do Fluent da casca.
    #[must_use]
    pub fn com_simbolos(mut self) -> Self {
        self.simbolos = true;
        self
    }

    /// Liga ou desliga o botão Ω conforme `v` ([`Campo::com_simbolos`] é o `true`). Serve para
    /// desligar depois de [`Campo::config_de_simbolos`], que também o liga.
    #[must_use]
    pub fn com_simbolos_se(mut self, v: bool) -> Self {
        self.simbolos = v;
        self
    }

    /// A configuração do seletor aberto pelo botão Ω de [`Campo::com_simbolos`] (itens do app,
    /// abas, histórico, `locale`). Sem ela vale [`ConfigSeletor::math`]. **Também liga o botão**
    /// (implica [`Campo::com_simbolos`]); [`Campo::com_simbolos_se`]`(false)` depois o desliga.
    #[must_use]
    pub fn config_de_simbolos(mut self, config: ConfigSeletor) -> Self {
        self.simbolos = true;
        self.config_simbolos = Some(config);
        self
    }

    /// O id do `TextEdit` interno de um campo montado com `.id(id_salt)`: o
    /// `InsercaoUnicode::origem` do seletor aberto pelo botão Ω e o id para
    /// `inserir_no_campo_por_id`.
    #[must_use]
    pub fn id_do_texto(id_salt: impl Hash + std::fmt::Debug) -> Id {
        Id::new(id_salt).with("texto")
    }

    /// Texto de ajuda sob o campo (substituído pelo erro quando há erro).
    #[must_use]
    pub fn ajuda(mut self, ajuda: &'a str) -> Self {
        self.ajuda = Some(ajuda);
        self
    }

    /// Mensagem de erro inline: borda `field-border-error` e o texto sob o campo.
    #[must_use]
    pub fn erro(mut self, erro: Option<&'a str>) -> Self {
        self.erro = erro;
        self
    }

    /// Somente leitura: `field-bg-readonly`, seleciona e copia, não edita.
    #[must_use]
    pub fn somente_leitura(mut self, sim: bool) -> Self {
        self.somente_leitura = sim;
        self
    }

    /// Texto-guia quando vazio (`field-placeholder`). Não substitui o rótulo.
    #[must_use]
    pub fn placeholder(mut self, texto: &'a str) -> Self {
        self.placeholder = texto;
        self
    }

    /// Identidade estável (necessária se dois campos têm o mesmo rótulo na mesma posição).
    #[must_use]
    pub fn id(mut self, id: impl Hash + std::fmt::Debug) -> Self {
        self.id = Some(Id::new(id));
        self
    }

    /// Largura do campo (padrão: o espaço disponível, até dez alturas de controle).
    #[must_use]
    pub fn largura(mut self, largura: f32) -> Self {
        self.largura = Some(largura);
        self
    }

    /// Linhas visíveis do campo multilinha.
    #[must_use]
    pub fn linhas(mut self, linhas: usize) -> Self {
        self.linhas = linhas.max(1);
        self
    }

    /// Mostra o botão "×" que zera o campo quando há texto.
    #[must_use]
    pub fn limpavel(mut self, sim: bool) -> Self {
        self.limpavel = sim;
        self
    }

    /// O dia de hoje, destacado no calendário (a casca não lê o relógio no web).
    #[must_use]
    pub fn hoje(mut self, hoje: Data) -> Self {
        self.hoje = Some(hoje);
        self
    }

    /// Textos fixos (idioma do app).
    #[must_use]
    pub fn textos(mut self, textos: TextosDoCampo<'a>) -> Self {
        self.textos = textos;
        self
    }

    /// Campo de uma linha.
    pub fn simples(&self, ui: &mut Ui, texto: &mut String) -> Response {
        self.campo_de_texto(ui, texto, None, false)
    }

    /// Campo de várias linhas (`linhas` visíveis; Enter quebra a linha).
    pub fn multilinha(&self, ui: &mut Ui, texto: &mut String) -> Response {
        self.campo_de_texto(ui, texto, None, true)
    }

    /// Campo de senha. `visivel` é o estado do botão Mostrar/Ocultar (do app).
    pub fn senha(&self, ui: &mut Ui, texto: &mut String, visivel: &mut bool) -> Response {
        self.campo_de_texto(ui, texto, Some(visivel), false)
    }

    pub(crate) fn id_base(&self, ui: &Ui) -> Id {
        self.id
            .unwrap_or_else(|| ui.auto_id_with("bancada-entrada"))
    }

    pub(crate) fn largura_efetiva(&self, ui: &Ui, e: &EstiloDs) -> f32 {
        self.largura
            .unwrap_or_else(|| ui.available_width().min(e.medidas.altura_controle * 10.0))
    }

    /// Rótulo acima, o `corpo` no meio, ajuda ou erro abaixo. O `corpo` devolve a resposta
    /// principal e se o texto está inválido (mensagem `msg_invalido`).
    pub(crate) fn envolver(
        &self,
        ui: &mut Ui,
        msg_invalido: &str,
        corpo: impl FnOnce(&mut Ui, Option<Id>) -> (Response, bool),
    ) -> Response {
        crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
            let e = EstiloDs::do_contexto(ui.ctx());
            super::estilo::caber_na_linha(ui, self.largura_efetiva(ui, &e));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = e.medidas.vao / 2.0;
                let cor_rotulo = if ui.is_enabled() {
                    e.cor("field-label")
                } else {
                    e.cor("color-text-disabled")
                };
                let rid = (!self.rotulo.is_empty()).then(|| {
                    let texto = RichText::new(self.rotulo)
                        .font(e.fonte_corpo())
                        .color(cor_rotulo);
                    ui.add(
                        egui::Label::new(texto)
                            .selectable(false)
                            .wrap_mode(egui::TextWrapMode::Extend),
                    )
                    .id
                });
                let (resposta, invalido) = corpo(ui, rid);
                let mensagem = self
                    .erro
                    .map(|m| (m, true))
                    .or(invalido.then_some((msg_invalido, true)))
                    .or(self.ajuda.map(|a| (a, false)));
                if let Some((texto, erro)) = mensagem {
                    let cor = if erro {
                        e.cor("field-border-error")
                    } else {
                        e.cor("field-help")
                    };
                    ui.label(RichText::new(texto).font(e.fonte_auxiliar()).color(cor));
                }
                resposta
            })
            .inner
        })
    }

    fn campo_de_texto(
        &self,
        ui: &mut Ui,
        texto: &mut String,
        senha: Option<&mut bool>,
        multi: bool,
    ) -> Response {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = self.id_base(ui);
        let largura = self.largura_efetiva(ui, &e);
        let leitura = self.somente_leitura;
        let pode_limpar = self.limpavel && !leitura && !texto.is_empty() && !multi;
        let com_simbolos = self.simbolos && !leitura && senha.is_none();
        self.envolver(ui, self.textos.formato_invalido, |ui, rid| {
            moldura(ui, &e, largura, leitura, self.erro.is_some(), |ui| {
                let h = altura_interna(&e);
                let mut cfg = CfgTexto {
                    id: id.with("texto"),
                    multilinha: multi,
                    linhas: self.linhas,
                    placeholder: self.placeholder,
                    senha: senha.as_deref().is_some_and(|v| !*v),
                    largura: ui.available_width(),
                    direita: false,
                    margem_v: if multi {
                        e.medidas.vao
                    } else {
                        margem_vertical(&e, h)
                    },
                };
                let tinha_foco = ui.memory(|m| m.has_focus(cfg.id));
                let corpo = |ui: &mut Ui| {
                    ui.spacing_mut().item_spacing.x = e.medidas.vao / 2.0;
                    let alternar = senha.as_deref().map(|v| {
                        if *v {
                            self.textos.ocultar
                        } else {
                            self.textos.mostrar
                        }
                    });
                    let reserva = alternar.map_or(0.0, |t| largura_do_botao(ui, &e, t))
                        + if pode_limpar { h } else { 0.0 }
                        + if com_simbolos { h } else { 0.0 };
                    cfg.largura = (ui.available_width() - reserva).max(h);
                    let mut origem: &str = texto.as_str();
                    let mut r = if leitura {
                        caixa_de_texto(ui, &e, &mut origem, &cfg)
                    } else {
                        caixa_de_texto(ui, &e, texto, &cfg)
                    };
                    if let (Some(t), Some(v)) = (alternar, senha)
                        && botao_interno(ui, &e, id.with("alt"), t, t, true).clicked()
                    {
                        *v = !*v;
                    }
                    if pode_limpar
                        && botao_interno(ui, &e, id.with("limpar"), "×", self.textos.limpar, true)
                            .clicked()
                    {
                        texto.clear();
                        r.mark_changed();
                        r.request_focus();
                    }
                    if com_simbolos {
                        let (rect, _) = ui.allocate_exact_size(vec2(h, h), Sense::hover());
                        if botao_simbolo::botao_simbolo(ui, &e, rect, cfg.id, tinha_foco) {
                            // Ancora no campo todo (moldura), não só no botão.
                            let campo = r.rect.union(rect).expand2(vec2(
                                e.medidas.respiro_controle,
                                (e.medidas.altura_controle - h) / 2.0,
                            ));
                            botao_simbolo::abrir(
                                ui.ctx(),
                                campo,
                                cfg.id,
                                self.config_simbolos.as_ref(),
                            );
                        }
                    }
                    r
                };
                let r = if multi {
                    ui.horizontal_top(corpo)
                } else {
                    ui.horizontal(corpo)
                };
                (r.inner.labelled_por(rid), false)
            })
        })
    }
}

/// Atalho para `Response::labelled_by` quando há rótulo.
pub(crate) trait ComRotulo {
    fn labelled_por(self, id: Option<Id>) -> Self;
}

impl ComRotulo for Response {
    fn labelled_por(self, id: Option<Id>) -> Self {
        match id {
            Some(id) => self.labelled_by(id),
            None => self,
        }
    }
}

/// Resultado de ler um texto como valor.
pub(crate) enum Leitura<T> {
    /// Texto lido.
    Valido(T),
    /// Texto incompleto (ainda se digita).
    Pendente,
    /// Texto que não é valor.
    Invalido,
}

/// Reação a teclas com o foco no texto: devolve o novo valor se agiu.
pub(crate) type TeclasDoCampo<'f, T> = dyn Fn(&mut Ui, &T) -> Option<T> + 'f;

/// Botões à direita do texto: devolve o novo valor se agiu.
pub(crate) type ExtrasDoCampo<'f, T> = dyn FnMut(&mut Ui, &EstiloDs, &T) -> Option<T> + 'f;

/// Opções de [`Campo::editar_validado`].
pub(crate) struct Opcoes<'a, T> {
    pub mascara: Option<&'a str>,
    pub direita: bool,
    /// Largura reservada à direita do texto para os `extras`.
    pub reservado: f32,
    /// Teclas com o foco no texto; devolve o novo valor se agiu.
    pub teclas: Option<&'a TeclasDoCampo<'a, T>>,
    /// Botões à direita do texto; devolve o novo valor se agiu.
    pub extras: Option<&'a mut ExtrasDoCampo<'a, T>>,
}

impl<'a> Campo<'a> {
    /// Campo de texto que edita um valor tipado, com rascunho: o texto digitado fica na memória
    /// até virar valor válido; texto inválido fica com erro até o app ou a pessoa corrigir.
    pub(crate) fn editar_validado<T: Clone + PartialEq>(
        &self,
        ui: &mut Ui,
        valor: &mut T,
        fmt: &dyn Fn(&T) -> String,
        ler: &dyn Fn(&str) -> Leitura<T>,
        mut op: Opcoes<'_, T>,
    ) -> Response {
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = self.id_base(ui);
        let (id_texto, id_rasc) = (id.with("texto"), id.with("rascunho"));
        let largura = self.largura_efetiva(ui, &e);
        let leitura = self.somente_leitura;
        let antes = valor.clone();
        let focado = ctx.memory(|m| m.has_focus(id_texto));
        let mut rasc: Option<String> = ctx.data(|d| d.get_temp(id_rasc));
        if !focado
            && rasc
                .as_deref()
                .is_some_and(|r| matches!(ler(r), Leitura::Valido(_)))
        {
            rasc = None;
        }
        if focado && !leitura {
            if rasc.is_some() && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
                rasc = None;
            }
            if let Some(f) = op.teclas
                && let Some(novo) = f(ui, valor)
            {
                *valor = novo;
                rasc = None;
            }
        }
        let mut texto = rasc.clone().unwrap_or_else(|| fmt(valor));
        let mut resposta = self.envolver(ui, self.textos.formato_invalido, |ui, rid| {
            moldura(ui, &e, largura, leitura, self.erro.is_some(), |ui| {
                let h = altura_interna(&e);
                let r = ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = e.medidas.vao / 2.0;
                    let cfg = CfgTexto {
                        id: id_texto,
                        multilinha: false,
                        linhas: 1,
                        placeholder: self.placeholder,
                        senha: false,
                        largura: (ui.available_width() - op.reservado).max(h),
                        direita: op.direita,
                        margem_v: margem_vertical(&e, h),
                    };
                    let mut origem: &str = texto.as_str();
                    let mut r = if leitura {
                        caixa_de_texto(ui, &e, &mut origem, &cfg)
                    } else {
                        let saida = caixa_de_texto(ui, &e, &mut texto, &cfg);
                        if saida.changed() {
                            if let Some(m) = op.mascara {
                                let novo = aplicar_mascara(&texto, m);
                                if novo != texto {
                                    texto = novo;
                                    cursor_no_fim(&ctx, id_texto, &texto);
                                }
                            }
                            rasc = Some(texto.clone());
                            if let Leitura::Valido(v) = ler(&texto) {
                                *valor = v;
                            }
                        }
                        saida
                    };
                    if !leitura
                        && let Some(extras) = op.extras.as_mut()
                        && let Some(novo) = extras(ui, &e, valor)
                    {
                        *valor = novo;
                        rasc = None;
                        r.mark_changed();
                    }
                    if r.lost_focus()
                        && let Leitura::Valido(v) = ler(&texto)
                    {
                        *valor = v;
                        rasc = None;
                    }
                    r
                });
                let r = r.inner.labelled_por(rid);
                let invalido = rasc.as_deref().is_some_and(|t| match ler(t) {
                    Leitura::Valido(_) => false,
                    Leitura::Invalido => true,
                    Leitura::Pendente => !r.has_focus(),
                });
                (r, invalido)
            })
        });
        if resposta.has_focus() && rasc.is_some() {
            reter_escape(ui, id_texto);
        }
        ctx.data_mut(|d| match &rasc {
            Some(s) => {
                d.insert_temp(id_rasc, s.clone());
            }
            None => {
                d.remove::<String>(id_rasc);
            }
        });
        if *valor != antes {
            resposta.mark_changed();
        }
        resposta
    }
}

/// Pede ao egui que entregue o `Escape` ao campo em vez de tirar-lhe o foco (para desfazer o
/// rascunho ou limpar o texto). Vale a partir do quadro seguinte.
pub(crate) fn reter_escape(ui: &Ui, id: Id) {
    ui.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            egui::EventFilter {
                horizontal_arrows: true,
                vertical_arrows: true,
                tab: false,
                escape: true,
            },
        );
    });
}

/// Altura do conteúdo de um campo (altura do controle menos as duas bordas).
pub(crate) fn altura_interna(e: &EstiloDs) -> f32 {
    (e.medidas.altura_controle - 2.0 * e.medidas.borda).max(0.0)
}

/// Margem vertical para a linha de texto ficar centrada na altura interna.
fn margem_vertical(e: &EstiloDs, h: f32) -> f32 {
    ((h - e.fonte_corpo().size * 1.3) / 2.0).max(0.0)
}

fn margem(px: f32) -> i8 {
    px.round().clamp(0.0, 127.0) as i8
}

/// Configuração de [`caixa_de_texto`].
pub(crate) struct CfgTexto<'a> {
    pub id: Id,
    pub multilinha: bool,
    pub linhas: usize,
    pub placeholder: &'a str,
    pub senha: bool,
    pub largura: f32,
    pub direita: bool,
    pub margem_v: f32,
}

/// O `TextEdit` sem moldura, pintado com os tokens `field-*`.
pub(crate) fn caixa_de_texto(
    ui: &mut Ui,
    e: &EstiloDs,
    buf: &mut dyn TextBuffer,
    cfg: &CfgTexto<'_>,
) -> Response {
    let cor = if ui.is_enabled() {
        e.cor("field-fg")
    } else {
        e.cor("color-text-disabled")
    };
    let dica = RichText::new(cfg.placeholder)
        .font(e.fonte_corpo())
        .color(e.cor("field-placeholder"));
    let mut te = if cfg.multilinha {
        TextEdit::multiline(buf).desired_rows(cfg.linhas)
    } else {
        TextEdit::singleline(buf)
    };
    te = te
        .id(cfg.id)
        .frame(Frame::NONE)
        .margin(Margin::symmetric(0, margem(cfg.margem_v)))
        .desired_width(cfg.largura)
        .font(e.fonte_corpo())
        .text_color(cor)
        .hint_text(dica)
        .password(cfg.senha);
    if cfg.direita {
        te = te.horizontal_align(Align::Max);
    }
    te.show(ui).response.response
}

/// Põe o cursor no fim do texto reformatado (máscara).
pub(crate) fn cursor_no_fim(ctx: &egui::Context, id: Id, texto: &str) {
    let mut estado = TextEditState::load(ctx, id).unwrap_or_default();
    estado
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(texto.chars().count()))));
    estado.store(ctx, id);
}

/// A moldura de um campo: fundo `field-bg` (ou `field-bg-readonly`), borda `field-border`,
/// `field-border-focus` com foco, `field-border-error` no erro, e o anel de foco. O `conteudo`
/// devolve a resposta principal e se o texto está inválido.
pub(crate) fn moldura(
    ui: &mut Ui,
    e: &EstiloDs,
    largura: f32,
    leitura: bool,
    erro_externo: bool,
    conteudo: impl FnOnce(&mut Ui) -> (Response, bool),
) -> (Response, bool) {
    let m = &e.medidas;
    let fundo = if leitura {
        e.cor("field-bg-readonly")
    } else {
        e.cor("field-bg")
    };
    let pad = margem(m.respiro_controle);
    let mut quadro = Frame::new()
        .fill(fundo)
        .stroke(e.borda())
        .corner_radius(e.raio(2))
        .inner_margin(Margin::symmetric(pad, 0))
        .begin(ui);
    quadro
        .content_ui
        .set_width((largura - 2.0 * f32::from(pad) - 2.0 * m.borda).max(0.0));
    let (r, invalido) = conteudo(&mut quadro.content_ui);
    let cor = if erro_externo || invalido {
        e.cor("field-border-error")
    } else if r.has_focus() {
        e.cor("field-border-focus")
    } else {
        e.cor("field-border")
    };
    quadro.frame.stroke = Stroke::new(m.borda, cor);
    let moldura = quadro.end(ui);
    if r.has_focus() {
        ui.painter().rect_stroke(
            moldura
                .rect
                .expand(m.afastamento_foco + m.largura_foco / 2.0),
            e.raio(2),
            e.anel_de_foco(),
            StrokeKind::Middle,
        );
    }
    (r, invalido)
}

/// Largura de um botão interno de campo com `texto`.
pub(crate) fn largura_do_botao(ui: &Ui, e: &EstiloDs, texto: &str) -> f32 {
    let largura_do_conteudo = if texto == CHEVRON_PARA_BAIXO {
        e.medidas.icone_p * 0.6
    } else {
        ui.painter()
            .layout_no_wrap(texto.to_owned(), e.fonte_corpo(), e.cor("field-fg"))
            .size()
            .x
    };
    (largura_do_conteudo + 2.0 * e.medidas.vao).max(altura_interna(e))
}

/// Texto-marcador de [`botao_interno`] que pede o chevron para baixo desenhado em vetor (as
/// fontes das famílias não têm ▾, e um caractere ausente viraria o quadradinho de tofu).
pub(crate) const CHEVRON_PARA_BAIXO: &str = "▾";

/// Botão quieto dentro de um campo (limpar, mostrar/ocultar, stepper, calendário). `dica` é o
/// nome acessível e a dica de ponteiro.
pub(crate) fn botao_interno(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    texto: &str,
    dica: &str,
    ativo: bool,
) -> Response {
    let tam = vec2(largura_do_botao(ui, e, texto), altura_interna(e));
    let (rect, _) = ui.allocate_exact_size(tam, Sense::hover());
    let sentido = if ativo {
        Sense::click()
    } else {
        Sense::hover()
    };
    let r = ui.interact(rect, id, sentido);
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ativo, dica));
    if ui.is_rect_visible(rect) {
        if ativo && r.is_pointer_button_down_on() {
            ui.painter()
                .rect_filled(rect, e.raio(1), e.cor("button-quiet-pressed"));
        } else if ativo && r.hovered() {
            ui.painter()
                .rect_filled(rect, e.raio(1), e.cor("button-quiet-hover"));
        }
        let cor = if ativo {
            e.cor("button-fg")
        } else {
            e.cor("button-disabled-fg")
        };
        if texto == CHEVRON_PARA_BAIXO {
            let lado = e.medidas.icone_p;
            crate::vista::glifos::Glifo::Chevron(crate::vista::glifos::Direcao::Baixo).pintar(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), vec2(lado, lado)),
                cor,
            );
        } else {
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                texto,
                e.fonte_corpo(),
                cor,
            );
        }
        e.desenhar_foco(ui, &r, e.raio(1));
    }
    if ativo { r.on_hover_text(dica) } else { r }
}

/// Busca: campo com lupa, botão limpar e Escape que zera o texto (Escape com o campo vazio segue
/// o foco normal). `changed()` diz que o texto mudou.
pub fn busca(ui: &mut Ui, texto: &mut String, placeholder: &str) -> Response {
    Campo::novo("").placeholder(placeholder).busca(ui, texto)
}

impl Campo<'_> {
    /// Como [`busca`], com ajuda e demais opções do [`Campo`].
    pub fn busca(&self, ui: &mut Ui, texto: &mut String) -> Response {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = self.id_base(ui);
        let id_texto = id.with("texto");
        let largura = self.largura_efetiva(ui, &e);
        let leitura = self.somente_leitura;
        let h = altura_interna(&e);
        let mut limpou = false;
        if !leitura
            && !texto.is_empty()
            && ui.memory(|m| m.has_focus(id_texto))
            && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape))
        {
            texto.clear();
            limpou = true;
        }
        let mut r = self.envolver(ui, self.textos.formato_invalido, |ui, rid| {
            moldura(ui, &e, largura, leitura, self.erro.is_some(), |ui| {
                let r = ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = e.medidas.vao / 2.0;
                    lupa(ui, &e, h);
                    let pode_limpar = !leitura && !texto.is_empty();
                    let cfg = CfgTexto {
                        id: id_texto,
                        multilinha: false,
                        linhas: 1,
                        placeholder: self.placeholder,
                        senha: false,
                        largura: (ui.available_width() - if pode_limpar { h } else { 0.0 }).max(h),
                        direita: false,
                        margem_v: margem_vertical(&e, h),
                    };
                    let mut origem: &str = texto.as_str();
                    let mut r = if leitura {
                        caixa_de_texto(ui, &e, &mut origem, &cfg)
                    } else {
                        caixa_de_texto(ui, &e, texto, &cfg)
                    };
                    if pode_limpar
                        && botao_interno(ui, &e, id.with("limpar"), "×", self.textos.limpar, true)
                            .clicked()
                    {
                        texto.clear();
                        r.mark_changed();
                        r.request_focus();
                    }
                    r
                });
                (r.inner.labelled_por(rid), false)
            })
        });
        if limpou {
            r.mark_changed();
        }
        if r.has_focus() && !texto.is_empty() {
            reter_escape(ui, id_texto);
        }
        r
    }
}

/// A lupa da busca, desenhada com o traço da família (sem ícone externo).
fn lupa(ui: &mut Ui, e: &EstiloDs, h: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(h * 0.7, h), Sense::hover());
    let traco = Stroke::new(e.medidas.borda * 1.5, e.cor("field-placeholder"));
    let raio = h * 0.2;
    let c = rect.center() - vec2(raio * 0.4, raio * 0.4);
    ui.painter().circle_stroke(c, raio, traco);
    let d = vec2(raio, raio).normalized();
    ui.painter()
        .line_segment([c + d * raio, c + d * (raio * 1.9)], traco);
}
