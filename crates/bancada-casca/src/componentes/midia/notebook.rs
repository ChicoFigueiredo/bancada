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
use crate::componentes::botao_simbolo;
use crate::componentes::estilo::EstiloDs;
use crate::componentes::seletor_unicode::ConfigSeletor;
use egui::{
    Align, Color32, Context, Frame, Id, Key, Layout, Margin, Modifiers, Pos2, Rect, RichText,
    Sense, Shape, Stroke, TextEdit, Ui, UiBuilder, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// Estado de execução de uma célula (o gutter mostra número e uma palavra, não só cor).
///
/// `#[non_exhaustive]`: novos estados podem surgir sem quebra; um `match` do app precisa de um
/// braço `_`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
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
    /// Há um resultado antigo: uma dependência (outra célula, uma variável) mudou depois da
    /// última execução. Marca, margem e borda em tom de aviso e a saída esmaecida; a palavra
    /// do estado vem de [`RotulosCelula::desatualizada`].
    Desatualizada,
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
    /// Clique no botão Ω da entrada ([`CelulaNotebook::com_simbolos`]): a casca já abriu o
    /// seletor de símbolos ancorado na entrada, com `origem` = [`id_entrada_celula`]; o app só
    /// precisa consumir [`seletor_unicode`](crate::componentes::seletor_unicode::seletor_unicode)
    /// (veja [`inserir_na_celula`]). O evento serve para o app saber qual célula pediu.
    ///
    /// Variante nova num enum que não é `#[non_exhaustive]`: um `match` do app sem braço `_`
    /// deixa de compilar na atualização. Avaliado e mantido assim de propósito (o enum é a API
    /// 2.0 estável e esta variante só aparece com `com_simbolos(true)`); está na migração.
    InserirSimbolo,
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
    /// "Desatualizada" (resultado antigo; uma dependência mudou).
    pub desatualizada: &'a str,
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
        desatualizada: "desatualizada",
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
    com_simbolos: bool,
    config_simbolos: Option<ConfigSeletor>,
    sem_teclado: bool,
    saida_em_largura_total: bool,
    recuo: Option<f32>,
    largura_minima: Option<f32>,
    margem: Option<f32>,
    margem_compacta: bool,
    sem_caixa_de_saida: bool,
    esmaecer_desatualizada: bool,
    vao_da_margem: f32,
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
            com_simbolos: false,
            config_simbolos: None,
            sem_teclado: false,
            saida_em_largura_total: false,
            recuo: None,
            largura_minima: None,
            margem: None,
            margem_compacta: false,
            sem_caixa_de_saida: false,
            esmaecer_desatualizada: true,
            vao_da_margem: 0.0,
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

    /// Liga (padrão: desligado) o botão Ω fixo na borda direita da entrada: abre o seletor de
    /// símbolos ancorado na entrada (origem = [`id_entrada_celula`]) e emite
    /// [`EventoCelula::InserirSimbolo`]. A entrada perde a largura do botão; o foco e o cursor
    /// ficam no campo. Some com `somente_leitura`. Nome e dica: "Inserir símbolo
    /// (Ctrl+Shift+Espaço)" (`Cmd` no macOS), do Fluent da casca.
    #[must_use]
    pub fn com_simbolos(mut self, v: bool) -> Self {
        self.com_simbolos = v;
        self
    }

    /// A configuração do seletor aberto pelo botão Ω de [`CelulaNotebook::com_simbolos`] (itens
    /// do app, abas, histórico, `locale`). Sem ela vale [`ConfigSeletor::math`]. **Também liga o
    /// botão** (implica `com_simbolos(true)`); um `com_simbolos(false)` chamado depois o desliga.
    #[must_use]
    pub fn config_de_simbolos(mut self, config: ConfigSeletor) -> Self {
        self.com_simbolos = true;
        self.config_simbolos = Some(config);
        self
    }

    /// Esmaece a saída em `Desatualizada` (opacidade 0,6; padrão: `true`). Com `false` o conteúdo
    /// fica com a opacidade plena (útil sem caixa de saída, onde o aviso do app perderia
    /// contraste); a borda, a margem e a palavra do estado seguem. Veja
    /// [`ConfigMoldura::esmaecer_desatualizada`].
    #[must_use]
    pub fn esmaecer_desatualizada(mut self, v: bool) -> Self {
        self.esmaecer_desatualizada = v;
        self
    }

    /// Espaço, em pontos, entre a margem e a entrada (padrão `0.0`, como antes). Negativo vale
    /// `0.0`. Veja [`ConfigMoldura::vao_da_margem`].
    #[must_use]
    pub fn vao_da_margem(mut self, pontos: f32) -> Self {
        self.vao_da_margem = pontos.max(0.0);
        self
    }

    /// Desliga os atalhos de teclado próprios da célula (`Enter` entra na edição, `Shift+Enter`
    /// e `Ctrl+Enter` executam, `Esc` sai da edição): a célula não consome essas teclas nem
    /// emite os eventos delas. Sobra só o foco (margem e entrada continuam focáveis). Para o app
    /// que tem os próprios atalhos (por exemplo `F4`/`F5`/`F6`). A entrada deixa de travar `Esc`
    /// e as setas no editor.
    #[must_use]
    pub fn sem_modos_de_teclado(mut self) -> Self {
        self.sem_teclado = true;
        self
    }

    /// A saída ocupa a largura toda da célula (a margem fica só ao lado da entrada). Veja
    /// [`ConfigMoldura::saida_em_largura_total`].
    #[must_use]
    pub fn saida_em_largura_total(mut self, v: bool) -> Self {
        self.saida_em_largura_total = v;
        self
    }

    /// Recuo interno da célula, em pontos (padrão: `inset` do Tema). Veja
    /// [`ConfigMoldura::recuo`].
    #[must_use]
    pub fn recuo(mut self, pontos: f32) -> Self {
        self.recuo = Some(pontos.max(0.0));
        self
    }

    /// Largura mínima da célula. Veja [`ConfigMoldura::largura_minima`].
    #[must_use]
    pub fn largura_minima(mut self, pontos: f32) -> Self {
        self.largura_minima = Some(pontos.max(0.0));
        self
    }

    /// Largura fixa da margem. Veja [`ConfigMoldura::margem`].
    #[must_use]
    pub fn margem(mut self, pontos: f32) -> Self {
        self.margem = Some(pontos.max(0.0));
        self
    }

    /// Margem compacta (só a marca e um selo do estado). Veja [`ConfigMoldura::margem_compacta`].
    #[must_use]
    pub fn margem_compacta(mut self, v: bool) -> Self {
        self.margem_compacta = v;
        self
    }

    /// Saída sem a caixa da casca. Veja [`ConfigMoldura::sem_caixa_de_saida`].
    #[must_use]
    pub fn sem_caixa_de_saida(mut self, v: bool) -> Self {
        self.sem_caixa_de_saida = v;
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
            com_simbolos,
            config_simbolos,
            sem_teclado,
            saida_em_largura_total,
            recuo,
            largura_minima,
            margem,
            margem_compacta,
            sem_caixa_de_saida,
            esmaecer_desatualizada,
            vao_da_margem,
            dica,
            rotulos,
        } = self;
        let cfg = ConfigMoldura {
            numero,
            estado,
            somente_leitura,
            selecionada,
            com_acoes,
            com_simbolos,
            config_simbolos: config_simbolos.as_ref(),
            simbolos_no_campo: false,
            sem_modos_de_teclado: sem_teclado,
            sem_caixa_de_entrada: false,
            saida_em_largura_total,
            recuo,
            largura_minima,
            margem,
            margem_compacta,
            sem_caixa_de_saida,
            esmaecer_desatualizada,
            vao_da_margem,
            rotulos,
        };
        let id_entrada = id_da_entrada(salt);
        desenhar_celula(
            ui,
            &e,
            salt,
            &cfg,
            None::<fn(&mut Ui)>,
            |ui| {
                let edit = TextEdit::multiline(entrada)
                    .id(id_entrada)
                    .font(e.fonte_mono())
                    .text_color(e.cor("field-fg"))
                    .hint_text(RichText::new(dica).color(e.cor("field-placeholder")))
                    .desired_width(f32::INFINITY)
                    .desired_rows(1)
                    .frame(Frame::NONE)
                    .event_filter(if sem_teclado {
                        egui::EventFilter::default()
                    } else {
                        SETAS_ESC
                    })
                    .interactive(!somente_leitura);
                let resp = ui.add(edit);
                resp.widget_info(|| {
                    WidgetInfo::text_edit(true, "", entrada.as_str(), rotulos.entrada)
                });
                Some(resp)
            },
            saida.map(|s| {
                move |ui: &mut Ui| {
                    let e = EstiloDs::do_contexto(ui.ctx());
                    ui.add(
                        egui::Label::new(
                            RichText::new(s)
                                .font(e.fonte_mono())
                                .color(cor_da_saida(&e, estado)),
                        )
                        .selectable(true),
                    );
                }
            }),
        )
    }

    /// Modo **moldura**: a mesma célula (fundo, faixa de célula ativa, marca `[n]`/`[*]`/`[ ]`,
    /// estado, ações, foco e teclado dos dois modos), mas as áreas de entrada e de saída são do
    /// app, que põe nelas o seu editor (autocomplete, editor visual) e a saída rica (passos,
    /// gráfico).
    ///
    /// - `corpo_entrada` desenha dentro do quadro do campo (`field-bg`, borda de foco) e devolve a
    ///   [`egui::Response`] do editor, ou `None` se não houver um. Para o modo edição funcionar,
    ///   o editor principal usa o id de [`id_entrada_celula`] (`TextEdit::id`); sem ele, a célula
    ///   nunca está "em edição" e o teclado do modo comando continua valendo. A resposta alimenta
    ///   `Editada` (`changed`), `EntrouNaEdicao` (`gained_focus`) e o anel de foco.
    /// - `corpo_saida` (`None`: sem área de saída) desenha dentro do quadro `cell-output-bg`; em
    ///   `Erro` o quadro leva a borda de perigo e, em `Desatualizada`, o conteúdo sai esmaecido.
    ///   Cores de texto: use [`cor_da_saida`].
    /// - Sem saída, passe `None::<fn(&mut Ui)>` ou use [`CelulaNotebook::moldura_sem_saida`].
    ///
    /// ```ignore
    /// let cfg = ConfigMoldura::new(RotulosCelula::PT_BR).numero(c.n).estado(c.estado);
    /// let r = CelulaNotebook::moldura(ui, ("celula", c.id), &cfg,
    ///     |ui| Some(meu_editor(ui, &mut c.codigo, id_entrada_celula(("celula", c.id)))),
    ///     Some(|ui: &mut Ui| passos(ui, &c.resultado)));
    /// ```
    pub fn moldura<S>(
        ui: &mut Ui,
        id_salt: impl Hash + std::fmt::Debug,
        cfg: &ConfigMoldura<'_>,
        corpo_entrada: impl FnOnce(&mut Ui) -> Option<egui::Response>,
        corpo_saida: Option<S>,
    ) -> RespostaMidia<EventoCelula>
    where
        S: FnOnce(&mut Ui),
    {
        let e = EstiloDs::do_contexto(ui.ctx());
        desenhar_celula(
            ui,
            &e,
            salt_de(id_salt),
            cfg,
            None::<fn(&mut Ui)>,
            corpo_entrada,
            corpo_saida,
        )
    }

    /// [`CelulaNotebook::moldura`] com uma área de **cabeçalho fora da caixa da entrada**: o
    /// `cabecalho` desenha acima do quadro do campo (`field-bg`, borda), na coluna da entrada,
    /// à direita da margem. É o lugar de Modo de Entrada, Formato e Executar do app, que não
    /// ficam dentro do campo. Não leva fundo nem borda da casca; o espaçamento é o do `ui` do
    /// app e há um `vao` entre o cabeçalho e a caixa. A faixa de célula ativa, as ações, o
    /// foco e o teclado continuam cobrindo a célula inteira. Para o app desenhar também a
    /// própria caixa da entrada, use [`ConfigMoldura::sem_caixa_de_entrada`].
    ///
    /// ```ignore
    /// CelulaNotebook::moldura_com_cabecalho(ui, ("celula", c.id), &cfg,
    ///     |ui| { ui.horizontal(|ui| { modo(ui); formato(ui); executar(ui); }); },
    ///     |ui| Some(meu_editor(ui, &mut c.codigo, id_entrada_celula(("celula", c.id)))),
    ///     Some(|ui: &mut Ui| passos(ui, &c.resultado)));
    /// ```
    pub fn moldura_com_cabecalho<S>(
        ui: &mut Ui,
        id_salt: impl Hash + std::fmt::Debug,
        cfg: &ConfigMoldura<'_>,
        cabecalho: impl FnOnce(&mut Ui),
        corpo_entrada: impl FnOnce(&mut Ui) -> Option<egui::Response>,
        corpo_saida: Option<S>,
    ) -> RespostaMidia<EventoCelula>
    where
        S: FnOnce(&mut Ui),
    {
        let e = EstiloDs::do_contexto(ui.ctx());
        desenhar_celula(
            ui,
            &e,
            salt_de(id_salt),
            cfg,
            Some(cabecalho),
            corpo_entrada,
            corpo_saida,
        )
    }

    /// [`CelulaNotebook::moldura`] sem a área de saída.
    pub fn moldura_sem_saida(
        ui: &mut Ui,
        id_salt: impl Hash + std::fmt::Debug,
        cfg: &ConfigMoldura<'_>,
        corpo_entrada: impl FnOnce(&mut Ui) -> Option<egui::Response>,
    ) -> RespostaMidia<EventoCelula> {
        Self::moldura(ui, id_salt, cfg, corpo_entrada, None::<fn(&mut Ui)>)
    }
}

/// Configuração do modo [`CelulaNotebook::moldura`] (o que o app diz sobre a célula; o texto e o
/// editor são dele).
#[derive(Debug, Clone, Copy)]
pub struct ConfigMoldura<'a> {
    /// Número de execução (`[3]`); `None` mostra `[ ]`.
    pub numero: Option<u32>,
    /// Estado de execução.
    pub estado: EstadoCelula,
    /// Editor só para leitura (muda o fundo do campo; o app desliga a edição do seu editor).
    pub somente_leitura: bool,
    /// Selecionada mesmo sem foco (seleção em lote do app).
    pub selecionada: bool,
    /// Ações ao pairar/focar.
    pub com_acoes: bool,
    /// Botão Ω fixo na borda direita da entrada (veja [`ConfigMoldura::com_simbolos`]).
    pub com_simbolos: bool,
    /// Configuração do seletor aberto pelo botão Ω; `None`: [`ConfigSeletor::math`] (veja
    /// [`ConfigMoldura::config_de_simbolos`]).
    pub config_simbolos: Option<&'a ConfigSeletor>,
    /// O botão Ω fica dentro do campo do app, sobre a borda direita do rect devolvido pelo
    /// `corpo_entrada` (veja [`ConfigMoldura::simbolos_no_campo`]).
    pub simbolos_no_campo: bool,
    /// Sem os atalhos de teclado da célula (veja [`ConfigMoldura::sem_modos_de_teclado`]).
    pub sem_modos_de_teclado: bool,
    /// A casca não desenha a caixa da entrada (veja [`ConfigMoldura::sem_caixa_de_entrada`]).
    pub sem_caixa_de_entrada: bool,
    /// A margem (número e estado) fica só ao lado da entrada e a saída usa a largura toda da
    /// célula (veja [`ConfigMoldura::saida_em_largura_total`]).
    pub saida_em_largura_total: bool,
    /// Recuo interno da célula em pontos; `None` usa `inset` do Tema (veja
    /// [`ConfigMoldura::recuo`]).
    pub recuo: Option<f32>,
    /// Largura mínima da célula inteira; `None`: sem mínimo (veja
    /// [`ConfigMoldura::largura_minima`]).
    pub largura_minima: Option<f32>,
    /// Largura fixa da margem; `None`: medida (veja [`ConfigMoldura::margem`]).
    pub margem: Option<f32>,
    /// Margem só com a marca e um selo do estado (veja [`ConfigMoldura::margem_compacta`]).
    pub margem_compacta: bool,
    /// A casca não desenha a caixa da saída (veja [`ConfigMoldura::sem_caixa_de_saida`]).
    pub sem_caixa_de_saida: bool,
    /// Saída esmaecida em `Desatualizada` (padrão: `true`; veja
    /// [`ConfigMoldura::esmaecer_desatualizada`]).
    pub esmaecer_desatualizada: bool,
    /// Espaço entre a margem e a entrada, em pontos (padrão `0.0`; veja
    /// [`ConfigMoldura::vao_da_margem`]).
    pub vao_da_margem: f32,
    /// Textos.
    pub rotulos: RotulosCelula<'a>,
}

impl<'a> ConfigMoldura<'a> {
    /// Configuração padrão: sem número, `Ociosa`, editável, não selecionada, com ações.
    pub fn new(rotulos: RotulosCelula<'a>) -> Self {
        Self {
            numero: None,
            estado: EstadoCelula::Ociosa,
            somente_leitura: false,
            selecionada: false,
            com_acoes: true,
            com_simbolos: false,
            config_simbolos: None,
            simbolos_no_campo: false,
            sem_modos_de_teclado: false,
            sem_caixa_de_entrada: false,
            saida_em_largura_total: false,
            recuo: None,
            largura_minima: None,
            margem: None,
            margem_compacta: false,
            sem_caixa_de_saida: false,
            esmaecer_desatualizada: true,
            vao_da_margem: 0.0,
            rotulos,
        }
    }

    /// O número de execução.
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

    /// Editor só para leitura.
    #[must_use]
    pub fn somente_leitura(mut self, v: bool) -> Self {
        self.somente_leitura = v;
        self
    }

    /// Seleção em lote do app.
    #[must_use]
    pub fn selecionada(mut self, v: bool) -> Self {
        self.selecionada = v;
        self
    }

    /// Mostra ou esconde as ações.
    #[must_use]
    pub fn com_acoes(mut self, v: bool) -> Self {
        self.com_acoes = v;
        self
    }

    /// Liga (padrão: desligado) o botão Ω fixo na borda direita da área de entrada. Na moldura o
    /// editor é do app: a **casca desenha o botão** sobre a borda direita do quadro da entrada e
    /// **reserva a largura dele** (o `corpo_entrada` recebe um `ui` já sem essa largura; use a
    /// largura disponível, não um valor fixo). O clique abre o seletor ancorado no quadro com
    /// `origem` = [`id_entrada_celula`] (o editor principal precisa usar esse id), mantém o foco
    /// e o cursor do editor e emite [`EventoCelula::InserirSimbolo`]. Some com `somente_leitura`.
    /// Para inserir a escolha use [`inserir_na_celula`] ou o caminho do próprio editor.
    #[must_use]
    pub fn com_simbolos(mut self, v: bool) -> Self {
        self.com_simbolos = v;
        self
    }

    /// A configuração do seletor aberto pelo botão Ω de [`ConfigMoldura::com_simbolos`] (itens
    /// do app, abas, histórico, `locale`). Sem ela vale [`ConfigSeletor::math`]. Guarda só uma
    /// referência, então a `ConfigMoldura` continua `Copy`. **Também liga o botão** (implica
    /// `com_simbolos(true)`); um `com_simbolos(false)` chamado depois o desliga.
    #[must_use]
    pub fn config_de_simbolos(mut self, config: &'a ConfigSeletor) -> Self {
        self.com_simbolos = true;
        self.config_simbolos = Some(config);
        self
    }

    /// Com [`ConfigMoldura::com_simbolos`], põe o botão Ω **dentro do campo do app** (padrão:
    /// desligado, o botão fica no canto do bloco de entrada). A moldura **não reserva largura**
    /// nem desenha o Ω no canto: o `corpo_entrada` ocupa toda a coluna da entrada e o botão é
    /// desenhado depois dele, sobre a borda direita do campo: o `Response::rect` da resposta que o
    /// corpo devolve, estendido até a borda direita da coluna da entrada (como [`botao_de_simbolos_em_com`](crate::componentes::botao_de_simbolos_em_com)),
    /// com `origem` = [`id_entrada_celula`] e a config de [`ConfigMoldura::config_de_simbolos`]
    /// (ou [`ConfigSeletor::math`]). Sem resposta (`None`) não há botão. O app **reserva a
    /// largura no próprio editor** (por exemplo `desired_width` menos
    /// [`largura_do_botao_de_simbolos`](crate::componentes::largura_do_botao_de_simbolos)) para
    /// o texto não passar por baixo dele, e o editor usa o id de [`id_entrada_celula`]. Há um
    /// único Ω por célula. O clique mantém o foco e o cursor, abre o seletor e emite
    /// [`EventoCelula::InserirSimbolo`]; numa célula **inativa** (sem foco na entrada) emite
    /// [`EventoCelula::EntrouNaEdicao`] no lugar (a ativação), e o seletor abre igual (o app o
    /// consome com [`seletor_unicode`](crate::componentes::seletor_unicode::seletor_unicode)).
    /// Sem efeito sem `com_simbolos` ou com `somente_leitura`.
    #[must_use]
    pub fn simbolos_no_campo(mut self, v: bool) -> Self {
        self.simbolos_no_campo = v;
        self
    }

    /// Esmaece a saída em `Desatualizada` (opacidade 0,6; padrão: `true`). Com `false` o conteúdo
    /// fica com a opacidade plena (útil sem caixa de saída, onde o aviso do app perderia
    /// contraste); a borda, a margem e a palavra do estado seguem.
    #[must_use]
    pub fn esmaecer_desatualizada(mut self, v: bool) -> Self {
        self.esmaecer_desatualizada = v;
        self
    }

    /// Espaço, em pontos, entre a margem e a entrada (padrão `0.0`, como antes). Negativo vale
    /// `0.0`.
    #[must_use]
    pub fn vao_da_margem(mut self, pontos: f32) -> Self {
        self.vao_da_margem = pontos.max(0.0);
        self
    }

    /// Desliga os atalhos de teclado próprios da célula (`Enter` entra na edição, `Shift+Enter`
    /// e `Ctrl+Enter` executam, `Esc` sai da edição): a célula não consome essas teclas nem
    /// emite os eventos delas, para o app usar as suas (por exemplo `F4`/`F5`/`F6`). Sobra só o
    /// foco: margem e entrada continuam focáveis e `EntrouNaEdicao`/`Editada`/`Selecionada`
    /// seguem valendo. Lembre de não travar `Esc` no editor do app, se quiser que ele solte o
    /// foco.
    #[must_use]
    pub fn sem_modos_de_teclado(mut self) -> Self {
        self.sem_modos_de_teclado = true;
        self
    }

    /// A casca **não desenha a caixa** da entrada (sem `field-bg`, borda nem margem interna, nem
    /// o anel de foco): o `corpo_entrada` ocupa direto a coluna da entrada e o app desenha a
    /// própria caixa (por exemplo com um cabeçalho dentro dela). O resto da célula (margem,
    /// fundo, faixa ativa, ações, saída) segue igual. Com [`ConfigMoldura::com_simbolos`] o botão
    /// Ω continua no canto superior direito da área da entrada e a largura dele é reservada.
    /// Para só pôr algo acima da caixa, prefira [`CelulaNotebook::moldura_com_cabecalho`].
    #[must_use]
    pub fn sem_caixa_de_entrada(mut self, v: bool) -> Self {
        self.sem_caixa_de_entrada = v;
        self
    }

    /// Largura **fixa** da margem, em pontos (padrão: medida pela maior palavra de estado, veja
    /// [`largura_da_margem_celula`]). Ignora a medição e a opção
    /// [`ConfigMoldura::margem_compacta`]. Se for menor que o conteúdo, a marca e a palavra
    /// transbordam; o app escolhe um valor que caiba. `0.0` some com a margem (ainda focável
    /// sem `sem_modos_de_teclado`, mas sem área para clicar).
    #[must_use]
    pub fn margem(mut self, pontos: f32) -> Self {
        self.margem = Some(pontos.max(0.0));
        self
    }

    /// Margem compacta (padrão: desligada): mostra só a marca (`[n]`, `[*]` ou `[ ]`) e, abaixo,
    /// um selo pequeno na cor do estado (círculo cheio; vazado em `Ociosa`; giratório em
    /// `Executando`), sem a palavra. O nome do estado fica na dica ao pairar e no nome acessível
    /// da margem. A largura é a da marca (a mais larga entre `[*]` e `[n]` do número atual) mais o
    /// respiro, igual em todos os estados. Veja [`largura_da_margem_com`].
    #[must_use]
    pub fn margem_compacta(mut self, v: bool) -> Self {
        self.margem_compacta = v;
        self
    }

    /// A casca **não desenha a caixa da saída** (sem `cell-output-bg`, borda nem margem
    /// interna): o `corpo_saida` ocupa direto a largura da coluna (exata, igual à com caixa) e a
    /// saída fica ~`2 × (vão + borda)` mais baixa. Sem a borda colorida, `Erro` e `Desatualizada`
    /// ficam sinalizadas só pela margem (palavra ou selo na cor do estado; em `Desatualizada` o
    /// conteúdo continua esmaecido). O app que quiser outra sinalização usa o próprio
    /// [`EstadoCelula`].
    #[must_use]
    pub fn sem_caixa_de_saida(mut self, v: bool) -> Self {
        self.sem_caixa_de_saida = v;
        self
    }

    /// A margem (`[n]` e a palavra do estado) fica só ao lado da entrada, e a saída ocupa a
    /// largura toda da célula, por baixo da margem também (padrão: desligado, a saída fica
    /// alinhada à entrada). Útil para saídas largas (tabelas, passos, gráficos).
    #[must_use]
    pub fn saida_em_largura_total(mut self, v: bool) -> Self {
        self.saida_em_largura_total = v;
        self
    }

    /// Recuo interno da célula (entre a borda do cartão e o conteúdo), em pontos. Padrão: o
    /// `inset` das medidas do Tema ([`Medidas::inset`](crate::tema::Medidas)); `0.0` cola o
    /// conteúdo na borda, como antes da 2.0.x.
    #[must_use]
    pub fn recuo(mut self, pontos: f32) -> Self {
        self.recuo = Some(pontos.max(0.0));
        self
    }

    /// Largura mínima da célula inteira (margem e recuo incluídos). A célula ocupa a largura
    /// disponível; o mínimo só vale quando o espaço é menor (o chamador deve então rolar).
    #[must_use]
    pub fn largura_minima(mut self, pontos: f32) -> Self {
        self.largura_minima = Some(pontos.max(0.0));
        self
    }
}

/// Insere `texto` (a escolha do seletor, [`InsercaoUnicode::texto`]) no cursor da entrada da
/// célula `id_salt`, como [`inserir_no_campo`]: uma edição só, cursor depois do texto e foco de
/// volta na entrada. Chame quando
/// [`seletor_unicode`](crate::componentes::seletor_unicode::seletor_unicode) devolver uma
/// escolha cuja `origem` é [`id_entrada_celula`]`(id_salt)`. Devolve `false` se `texto` é vazio.
///
/// [`InsercaoUnicode::texto`]: crate::componentes::seletor_unicode::InsercaoUnicode::texto
/// [`inserir_no_campo`]: crate::componentes::seletor_unicode::inserir_no_campo
pub fn inserir_na_celula(
    ctx: &Context,
    id_salt: impl Hash + std::fmt::Debug,
    entrada: &mut String,
    texto: &str,
) -> bool {
    crate::componentes::seletor_unicode::inserir_no_campo_por_id(
        ctx,
        id_entrada_celula(id_salt),
        entrada,
        texto,
    )
}

/// O id que o editor do app usa (`TextEdit::id`) para a célula `id_salt` entrar no modo edição;
/// o mesmo de [`editar_celula`].
pub fn id_entrada_celula(id_salt: impl Hash + std::fmt::Debug) -> Id {
    id_da_entrada(salt_de(id_salt))
}

/// Cor do texto da saída no estado dado (perigo em `Erro`, `field-fg` nos demais). Para o app
/// pintar a saída da moldura de acordo com a célula.
pub fn cor_da_saida(e: &EstiloDs, estado: EstadoCelula) -> Color32 {
    if estado == EstadoCelula::Erro {
        e.cor("color-danger")
    } else {
        e.cor("field-fg")
    }
}

/// O desenho e a interação únicos da célula, usados por `show` e por `moldura`.
fn desenhar_celula<S, C>(
    ui: &mut Ui,
    e: &EstiloDs,
    salt: Id,
    cfg: &ConfigMoldura<'_>,
    cabecalho: Option<C>,
    corpo_entrada: impl FnOnce(&mut Ui) -> Option<egui::Response>,
    corpo_saida: Option<S>,
) -> RespostaMidia<EventoCelula>
where
    S: FnOnce(&mut Ui),
    C: FnOnce(&mut Ui),
{
    let ConfigMoldura {
        numero,
        estado,
        somente_leitura,
        selecionada,
        com_acoes,
        com_simbolos,
        config_simbolos,
        simbolos_no_campo,
        sem_modos_de_teclado,
        sem_caixa_de_entrada,
        saida_em_largura_total,
        recuo,
        largura_minima,
        margem: _,
        margem_compacta,
        sem_caixa_de_saida,
        esmaecer_desatualizada,
        vao_da_margem,
        ref rotulos,
    } = *cfg;
    let (id_margem, id_entrada) = (id_da_margem(salt), id_da_entrada(salt));
    let ctx = ui.ctx().clone();
    let editando = ctx.memory(|m| m.has_focus(id_entrada));
    let comando = ctx.memory(|m| m.has_focus(id_margem));
    let mut evento = if sem_modos_de_teclado {
        None
    } else {
        teclas(&ctx, id_margem, id_entrada, editando, comando)
    };

    let inicio_do_fundo = reservar_fundo_celula(ui);
    let recuo = recuo.unwrap_or(e.medidas.inset);
    // O espaçamento do ui do app: a moldura zera o dela por dentro, mas o conteúdo do app
    // (`corpo_entrada`/`corpo_saida`) volta a ver este.
    let espaco = ui.spacing().item_spacing;
    let gutter_l = largura_da_margem_com(ui, e, cfg);
    let com_simbolos = com_simbolos && !somente_leitura;
    let ctx_faixa = Faixa {
        e,
        id_margem,
        gutter_l,
        numero,
        estado,
        rotulos,
        somente_leitura,
        simbolos: com_simbolos.then_some(id_entrada),
        config_simbolos,
        simbolos_no_campo,
        sem_caixa: sem_caixa_de_entrada,
        sem_caixa_saida: sem_caixa_de_saida,
        esmaecer: esmaecer_desatualizada,
        vao_da_margem: vao_da_margem.max(0.0),
        compacta: margem_compacta,
        sem_modos_de_teclado,
        espaco,
    };
    let mut cabecalho = cabecalho;
    let mut faixa = None;
    let quadro = Frame::new()
        .inner_margin(Margin::same(recuo.round().clamp(0.0, 127.0) as i8))
        .show(ui, |ui| {
            let minimo = largura_minima.map_or(0.0, |m| m - 2.0 * recuo);
            ui.set_width(ui.available_width().max(minimo));
            if saida_em_largura_total {
                ui.spacing_mut().item_spacing = vec2(0.0, e.medidas.vao);
                faixa = Some(desenhar_faixa(
                    ui,
                    &ctx_faixa,
                    cabecalho.take(),
                    corpo_entrada,
                    None::<(EstadoCelula, S)>,
                ));
                if let Some(corpo) = corpo_saida {
                    quadro_da_saida(
                        ui,
                        e,
                        estado,
                        espaco,
                        sem_caixa_de_saida,
                        esmaecer_desatualizada,
                        corpo,
                    );
                }
            } else {
                faixa = Some(desenhar_faixa(
                    ui,
                    &ctx_faixa,
                    cabecalho.take(),
                    corpo_entrada,
                    corpo_saida.map(|c| (estado, c)),
                ));
            }
        });
    let Faixa2 {
        margem,
        g_rect,
        r_entrada,
        interior,
        pediu_simbolo,
    } = faixa.expect("a faixa sempre é desenhada");
    let rect = quadro.response.rect;

    let foco_nas_acoes = ids_de_acoes(&ctx, salt)
        .iter()
        .any(|i| ctx.memory(|m| m.has_focus(*i)));
    let dentro = editando || comando || foco_nas_acoes;
    let ativa = dentro || selecionada;
    let hover = ctx.pointer_hover_pos().is_some_and(|p| rect.contains(p));
    if com_acoes && (dentro || hover) {
        if let Some(ev) = acoes(ui, e, salt, rect, estado, rotulos) {
            evento = Some(ev);
        }
    } else {
        ctx.data_mut(|d| d.insert_temp(salt.with("acoes"), Vec::<Id>::new()));
    }
    pintar_fundo_celula(ui, e, inicio_do_fundo, rect, estado, ativa);
    pintar_margem_celula_com(
        ui,
        e,
        g_rect,
        numero,
        estado,
        rotulos,
        ativa,
        margem_compacta,
    );
    if comando {
        foco_em(ui, e, g_rect, e.raio(2));
    }
    let entrada_foco = r_entrada.as_ref().is_some_and(|r| r.has_focus());
    if entrada_foco && !sem_caixa_de_entrada {
        foco_em(ui, e, interior, e.raio(2));
    }

    if pediu_simbolo {
        // No campo, o clique numa célula inativa a ativa (o seletor já abriu).
        evento = Some(if simbolos_no_campo && !editando {
            EventoCelula::EntrouNaEdicao
        } else {
            EventoCelula::InserirSimbolo
        });
    }
    if evento.is_none()
        && let Some(entrada_resp) = &r_entrada
        && entrada_resp.gained_focus()
        && !editando
    {
        evento = Some(EventoCelula::EntrouNaEdicao);
    }
    if evento.is_none() {
        if r_entrada.as_ref().is_some_and(|r| r.changed()) {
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

/// O que a faixa (margem + entrada, e a saída quando fica ao lado) precisa para se desenhar.
struct Faixa<'a> {
    e: &'a EstiloDs,
    id_margem: Id,
    gutter_l: f32,
    numero: Option<u32>,
    estado: EstadoCelula,
    rotulos: &'a RotulosCelula<'a>,
    somente_leitura: bool,
    /// `Some(id do editor)` com o botão Ω.
    simbolos: Option<Id>,
    /// Configuração do seletor do botão Ω (`None`: `math`).
    config_simbolos: Option<&'a ConfigSeletor>,
    /// O Ω fica dentro do campo do app, sem reservar largura.
    simbolos_no_campo: bool,
    /// Sem a caixa (fundo, borda e margem) da entrada.
    sem_caixa: bool,
    /// Sem a caixa da saída.
    sem_caixa_saida: bool,
    /// Esmaece a saída em `Desatualizada`.
    esmaecer: bool,
    /// Espaço entre a margem e a entrada.
    vao_da_margem: f32,
    /// Margem compacta.
    compacta: bool,
    /// Sem atalhos de teclado: a margem não entra na ordem do Tab.
    sem_modos_de_teclado: bool,
    /// Espaçamento do ui do app, devolvido ao conteúdo dele.
    espaco: Vec2,
}

/// O que a faixa devolve.
struct Faixa2 {
    margem: egui::Response,
    g_rect: Rect,
    r_entrada: Option<egui::Response>,
    interior: Rect,
    pediu_simbolo: bool,
}

/// A margem à esquerda e, à direita, a entrada (e a saída, se `saida` vem aqui).
fn desenhar_faixa<S, C>(
    ui: &mut Ui,
    f: &Faixa<'_>,
    cabecalho: Option<C>,
    corpo_entrada: impl FnOnce(&mut Ui) -> Option<egui::Response>,
    saida: Option<(EstadoCelula, S)>,
) -> Faixa2
where
    S: FnOnce(&mut Ui),
    C: FnOnce(&mut Ui),
{
    let e = f.e;
    let vao = e.medidas.vao;
    let mut r_margem = None;
    let mut dentro = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let (_, g) = ui.allocate_space(vec2(f.gutter_l, e.medidas.altura_controle * 2.0));
        // A margem só é focável (Tab) quando tem ação de teclado: `Enter` entra na edição e
        // `Shift/Ctrl+Enter` executam. Sem os modos de teclado ela só recebe clique.
        let sentido = if f.sem_modos_de_teclado {
            Sense::CLICK
        } else {
            Sense::click()
        };
        ui.add_space(f.vao_da_margem);
        let margem = ui.interact(g, f.id_margem, sentido);
        let nome = format!(
            "{} {}: {}",
            f.rotulos.celula,
            f.numero.map_or_else(String::new, |n| n.to_string()),
            nome_do_estado(f.rotulos, f.estado)
        );
        margem.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, &nome));
        let margem = if f.compacta {
            margem.on_hover_text(nome_do_estado(f.rotulos, f.estado))
        } else {
            margem
        };
        r_margem = Some((margem, g));
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = vao;
            ui.set_width(ui.available_width());
            if let Some(cabecalho) = cabecalho {
                // Fora da caixa: o conteúdo do app vê o espaçamento dele, não o zerado da faixa.
                ui.scope(|ui| {
                    ui.spacing_mut().item_spacing = f.espaco;
                    cabecalho(ui);
                });
            }
            let (resp, rect, simbolo) = quadro_da_entrada(ui, f, corpo_entrada);
            if let Some((estado, corpo)) = saida {
                quadro_da_saida(
                    ui,
                    e,
                    estado,
                    f.espaco,
                    f.sem_caixa_saida,
                    f.esmaecer,
                    corpo,
                );
            }
            dentro = Some((resp, rect, simbolo));
        });
    });
    let (margem, g_rect) = r_margem.expect("margem sempre existe");
    let (r_entrada, interior, pediu_simbolo) = dentro.expect("entrada sempre existe");
    Faixa2 {
        margem,
        g_rect,
        r_entrada,
        interior,
        pediu_simbolo,
    }
}

/// Largura da margem (gutter) da célula: a maior palavra de estado de `rotulos`, medida com a
/// fonte auxiliar (mais o indicador giratório de "executando" e o respiro dos controles), nunca
/// menos que `2 × altura_controle`. Não depende do estado atual: as células não pulam quando o
/// estado muda. O app que monta a própria célula (com [`pintar_margem_celula`]) usa o mesmo
/// valor para alocar a margem.
#[must_use]
pub fn largura_da_margem_celula(ui: &Ui, e: &EstiloDs, rotulos: &RotulosCelula<'_>) -> f32 {
    let minimo = e.medidas.altura_controle * 2.0;
    let fonte = e.fonte_auxiliar();
    let cor = e.cor("color-text-secondary");
    let medir = |t: &str| -> f32 {
        ui.painter()
            .layout_no_wrap(t.to_owned(), fonte.clone(), cor)
            .size()
            .x
    };
    // O indicador giratório (diâmetro, vão e traço) fica à esquerda da palavra "executando".
    let giro = 2.0 * fonte.size * 0.4 + e.medidas.vao / 2.0 + 2.0 * e.medidas.largura_foco;
    let palavras = [
        medir(rotulos.ociosa),
        medir(rotulos.executando) + giro,
        medir(rotulos.ok),
        medir(rotulos.erro),
        medir(rotulos.desatualizada),
    ];
    let maior = palavras.into_iter().fold(0.0_f32, f32::max);
    (maior + 2.0 * e.medidas.respiro_controle)
        .ceil()
        .max(minimo)
}

/// Como [`largura_da_margem_celula`], respeitando a configuração: [`ConfigMoldura::margem`]
/// (fixa) vence; com [`ConfigMoldura::margem_compacta`] é a da marca (a mais larga entre `[*]`
/// e `[n]` do número de `cfg`) mais o respiro, igual em todos os estados; senão a medida pela
/// maior palavra de estado. O app que monta a própria célula usa este valor para alocar a margem
/// e [`pintar_margem_celula_com`] para pintá-la.
#[must_use]
pub fn largura_da_margem_com(ui: &Ui, e: &EstiloDs, cfg: &ConfigMoldura<'_>) -> f32 {
    if let Some(m) = cfg.margem {
        return m.max(0.0);
    }
    if cfg.margem_compacta {
        let fonte = e.fonte_mono();
        let cor = e.cor("color-text-secondary");
        let medir =
            |t: String| -> f32 { ui.painter().layout_no_wrap(t, fonte.clone(), cor).size().x };
        let marca = cfg
            .numero
            .map_or_else(|| "[ ]".to_owned(), |n| format!("[{n}]"));
        let maior = medir(marca).max(medir("[*]".to_owned()));
        return (maior + 2.0 * e.medidas.respiro_controle).ceil();
    }
    largura_da_margem_celula(ui, e, &cfg.rotulos)
}

fn nome_do_estado<'a>(r: &RotulosCelula<'a>, e: EstadoCelula) -> &'a str {
    match e {
        EstadoCelula::Ociosa => r.ociosa,
        EstadoCelula::Executando => r.executando,
        EstadoCelula::Ok => r.ok,
        EstadoCelula::Erro => r.erro,
        EstadoCelula::Desatualizada => r.desatualizada,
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

/// O quadro do campo de entrada (`field-bg`, borda de foco); o conteúdo é do chamador. Devolve a
/// resposta do editor, o retângulo do quadro e se o botão Ω (`simbolos` = id do editor) foi
/// clicado. Com o botão, o `ui` do conteúdo já perde a largura dele (fica à direita, no topo).
fn quadro_da_entrada(
    ui: &mut Ui,
    f: &Faixa<'_>,
    corpo: impl FnOnce(&mut Ui) -> Option<egui::Response>,
) -> (Option<egui::Response>, Rect, bool) {
    let Faixa {
        e,
        somente_leitura,
        simbolos,
        config_simbolos,
        simbolos_no_campo,
        sem_caixa,
        espaco,
        ..
    } = *f;
    let fundo = if somente_leitura {
        e.cor("field-bg-readonly")
    } else {
        e.cor("field-bg")
    };
    // A borda entra na conta desde o início (o `Frame` a soma à margem total em `begin`): a
    // caixa com borda não passa da largura disponível. Só a cor muda depois, pelo foco.
    let mut quadro = if sem_caixa {
        Frame::new()
    } else {
        Frame::new()
            .fill(fundo)
            .corner_radius(e.raio(2))
            .inner_margin(Margin::same(e.medidas.vao.round() as i8))
            .stroke(Stroke::new(e.medidas.borda, e.cor("field-border")))
    }
    .begin(ui);
    let cheia = quadro.content_ui.max_rect();
    let lado = botao_simbolo::lado_na_celula(e);
    let tinha_foco = simbolos.is_some_and(|id| ui.memory(|m| m.has_focus(id)));
    let no_canto = simbolos.filter(|_| !simbolos_no_campo);
    if no_canto.is_some() {
        let largura = (cheia.width() - lado).max(0.0);
        quadro.content_ui.set_max_width(largura);
    }
    quadro.content_ui.spacing_mut().item_spacing = espaco;
    let resp = corpo(&mut quadro.content_ui);
    let mut clicou = false;
    if let (Some(origem), true, Some(r)) = (simbolos, simbolos_no_campo, resp.as_ref()) {
        let config = config_simbolos.cloned().unwrap_or_else(ConfigSeletor::math);
        // O campo vai até a borda direita da coluna: o Ω fica na largura que o app reservou
        // no editor, sem cobrir o texto (o clique também iria ao `TextEdit` por baixo).
        let mut campo = r.rect;
        campo.max.x = campo.max.x.max(cheia.right());
        clicou = botao_simbolo::botao_de_simbolos_em_com(ui, campo, origem, config).clicked();
    }
    if let Some(origem) = no_canto {
        let botao = Rect::from_min_size(pos2(cheia.right() - lado, cheia.top()), vec2(lado, lado));
        // O quadro cobre o botão (largura e altura mínima).
        quadro.content_ui.expand_to_include_rect(botao);
        clicou = botao_simbolo::botao_simbolo(ui, e, botao, origem, tinha_foco);
    }
    if !sem_caixa {
        let foco = resp.as_ref().is_some_and(|r| r.has_focus());
        quadro.frame.stroke.color = if foco {
            e.cor("field-border-focus")
        } else {
            e.cor("field-border")
        };
    }
    let r = quadro.end(ui);
    if clicou && let Some(origem) = no_canto {
        botao_simbolo::abrir(ui.ctx(), r.rect, origem, config_simbolos);
    }
    (resp, r.rect, clicou)
}

/// O quadro da saída (`cell-output-bg`); em erro a borda é de perigo, em `Desatualizada` o
/// conteúdo sai esmaecido e a borda de aviso.
fn quadro_da_saida(
    ui: &mut Ui,
    e: &EstiloDs,
    estado: EstadoCelula,
    espaco: Vec2,
    sem_caixa: bool,
    esmaecer: bool,
    corpo: impl FnOnce(&mut Ui),
) {
    if sem_caixa {
        // Sem fundo, borda nem margem interna; a largura continua exata e o esmaecimento de
        // `Desatualizada` fica. O estado aparece só na margem.
        let mut filho = ui.new_child(
            UiBuilder::new()
                .max_rect(ui.available_rect_before_wrap())
                .layout(Layout::top_down(Align::Min)),
        );
        filho.set_width(filho.available_width());
        if esmaecer && estado == EstadoCelula::Desatualizada {
            filho.multiply_opacity(OPACIDADE_DESATUALIZADA);
        }
        filho.spacing_mut().item_spacing = espaco;
        corpo(&mut filho);
        ui.allocate_rect(filho.min_rect(), Sense::hover());
        return;
    }
    // A borda (transparente fora de `Erro`/`Desatualizada`) entra na conta desde o início, como
    // na entrada: a caixa não passa da largura disponível quando a cor aparece.
    let mut quadro = Frame::new()
        .fill(e.cor("cell-output-bg"))
        .corner_radius(e.raio(2))
        .inner_margin(Margin::same(e.medidas.vao.round() as i8))
        .stroke(Stroke::new(e.medidas.borda, Color32::TRANSPARENT))
        .begin(ui);
    quadro
        .content_ui
        .set_width(quadro.content_ui.available_width());
    if esmaecer && estado == EstadoCelula::Desatualizada {
        quadro.content_ui.multiply_opacity(OPACIDADE_DESATUALIZADA);
    }
    quadro.content_ui.spacing_mut().item_spacing = espaco;
    corpo(&mut quadro.content_ui);
    match estado {
        EstadoCelula::Erro => {
            quadro.frame.stroke = Stroke::new(e.medidas.borda, e.cor("color-danger"));
        }
        EstadoCelula::Desatualizada => {
            quadro.frame.stroke = Stroke::new(e.medidas.borda, e.cor("color-warning"));
        }
        _ => {}
    }
    quadro.end(ui);
}

/// Opacidade da saída de uma célula `Desatualizada`.
const OPACIDADE_DESATUALIZADA: f32 = 0.6;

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

/// Reserva o lugar do fundo da célula na pintura: chame **antes** de desenhar o conteúdo e passe o
/// resultado a [`pintar_fundo_celula`] depois de medir o retângulo (o fundo fica atrás do
/// conteúdo).
pub fn reservar_fundo_celula(ui: &Ui) -> egui::layers::ShapeIdx {
    ui.painter().add(Shape::Noop)
}

/// Pinta o fundo da célula em `rect` no lugar reservado por [`reservar_fundo_celula`]: cartão
/// `cell-bg` com borda, e a faixa de célula ativa na borda esquerda quando `ativa` (forma, não só
/// cor). `Desatualizada` leva borda de aviso (`color-warning`); `Erro`, a faixa e a borda de
/// perigo seguem a saída, não o fundo.
pub fn pintar_fundo_celula(
    ui: &Ui,
    e: &EstiloDs,
    onde: egui::layers::ShapeIdx,
    rect: Rect,
    estado: EstadoCelula,
    ativa: bool,
) {
    let raio = e.raio(3);
    let borda = if estado == EstadoCelula::Desatualizada {
        e.cor("color-warning")
    } else {
        e.cor("color-border-visual")
    };
    let mut formas = vec![Shape::rect_filled(rect, raio, e.cor("cell-bg"))];
    formas.push(Shape::rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, borda),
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
    ui.painter().set(onde, Shape::Vec(formas));
}

/// Pinta a margem (gutter) `g` da célula: a marca `[n]` (`[*]` executando, `[ ]` sem número) e a
/// palavra do estado em `rotulos`, na cor do estado (`color-warning` em `Desatualizada`), com o
/// indicador giratório em `Executando`. O retângulo da margem tem, no mínimo, `2 × altura_controle` de
/// largura (veja [`largura_da_margem_celula`]); o app que monta a própria célula aloca esse espaço à esquerda do conteúdo.
pub fn pintar_margem_celula(
    ui: &Ui,
    e: &EstiloDs,
    g: Rect,
    numero: Option<u32>,
    estado: EstadoCelula,
    r: &RotulosCelula<'_>,
    ativa: bool,
) {
    pintar_margem_celula_com(ui, e, g, numero, estado, r, ativa, false);
}

/// Como [`pintar_margem_celula`]; com `compacta` pinta só a marca e, abaixo, um selo pequeno na
/// cor do estado (círculo cheio; vazado em `Ociosa`; giratório em `Executando`), sem a palavra.
#[allow(clippy::too_many_arguments)]
pub fn pintar_margem_celula_com(
    ui: &Ui,
    e: &EstiloDs,
    g: Rect,
    numero: Option<u32>,
    estado: EstadoCelula,
    r: &RotulosCelula<'_>,
    ativa: bool,
    compacta: bool,
) {
    let cor_estado = match estado {
        EstadoCelula::Executando => e.cor("color-pending"),
        EstadoCelula::Ok => e.cor("color-success"),
        EstadoCelula::Erro => e.cor("color-danger"),
        EstadoCelula::Desatualizada => e.cor("color-warning"),
        _ => e.cor("color-text-secondary"),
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
    if compacta {
        let raio = e.fonte_auxiliar().size * 0.3;
        match estado {
            EstadoCelula::Executando if ui.style().animation_time > 0.0 => {
                gira(ui, e, linha2, cor_estado);
            }
            EstadoCelula::Ociosa => {
                p.circle_stroke(
                    linha2,
                    raio,
                    Stroke::new(e.medidas.largura_foco, cor_estado),
                );
            }
            _ => {
                p.circle_filled(linha2, raio, cor_estado);
            }
        }
        return;
    }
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
