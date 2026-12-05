//! Estado vazio e as três variações prontas: offline, permissão negada e reconexão.

use super::comum::{Urgencia, anunciar, botao, icone};
use super::estado::EstadoDeFeedback;
use super::progresso::{Progresso, carregando};
use crate::componentes::estilo::EstiloDs;
use crate::icones::FamiliaDeIcones;
use egui::{RichText, Ui, WidgetInfo, WidgetType, vec2};

/// Qual das quatro variações.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoDeBloco {
    /// Nada para mostrar ainda; a ação primária cria o primeiro item.
    Vazio,
    /// Sem rede; as ações de tentar de novo ou trabalhar offline.
    Offline,
    /// O usuário não tem acesso; a ação pede acesso ou troca de conta.
    PermissaoNegada,
    /// Conexão caiu e o app tenta de novo; mostra contagem regressiva conduzida pelo app.
    Reconexao,
}

/// O que o usuário acionou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoDeBloco {
    /// Nada.
    Nenhum,
    /// A ação primária ("Criar projeto", "Tentar de novo", "Pedir acesso").
    Primaria,
    /// A ação secundária ("Trabalhar offline", "Trocar de conta").
    Secundaria,
}

/// Bloco centralizado: ícone, título, explicação e ações. Ocupa o espaço onde o conteúdo
/// estaria. O app escolhe a variação pelo construtor e conduz o estado (a contagem regressiva
/// e o "tentando" são dele).
#[derive(Debug, Clone)]
pub struct BlocoDeEstado<'a> {
    tipo: TipoDeBloco,
    titulo: &'a str,
    explicacao: &'a str,
    icone: &'a str,
    primaria: &'a str,
    secundaria: &'a str,
    contagem: Option<(&'a str, Option<f32>)>,
    ocupado: &'a str,
    motivo: &'a str,
    icones: Option<&'a FamiliaDeIcones>,
}

impl<'a> BlocoDeEstado<'a> {
    fn base(tipo: TipoDeBloco, titulo: &'a str, explicacao: &'a str) -> Self {
        let icone = match tipo {
            TipoDeBloco::Vazio => "arquivo",
            TipoDeBloco::Offline => "sem-conexao",
            TipoDeBloco::PermissaoNegada => "cadeado",
            TipoDeBloco::Reconexao => "sincronizar",
        };
        Self {
            tipo,
            titulo,
            explicacao,
            icone,
            primaria: "",
            secundaria: "",
            contagem: None,
            ocupado: "",
            motivo: "",
            icones: None,
        }
    }

    /// Estado vazio: diga o que fica aqui e como começar.
    #[must_use]
    pub fn vazio(titulo: &'a str, explicacao: &'a str) -> Self {
        Self::base(TipoDeBloco::Vazio, titulo, explicacao)
    }

    /// Sem conexão. `tentar` é o rótulo da ação primária ("Tentar de novo").
    #[must_use]
    pub fn offline(titulo: &'a str, explicacao: &'a str, tentar: &'a str) -> Self {
        Self::base(TipoDeBloco::Offline, titulo, explicacao).acao(tentar)
    }

    /// Permissão negada. `pedir` é a ação primária ("Pedir acesso").
    #[must_use]
    pub fn permissao_negada(titulo: &'a str, explicacao: &'a str, pedir: &'a str) -> Self {
        Self::base(TipoDeBloco::PermissaoNegada, titulo, explicacao).acao(pedir)
    }

    /// Reconexão em curso. `tentar` é a ação primária ("Tentar de novo agora").
    #[must_use]
    pub fn reconexao(titulo: &'a str, explicacao: &'a str, tentar: &'a str) -> Self {
        Self::base(TipoDeBloco::Reconexao, titulo, explicacao).acao(tentar)
    }

    /// A variação.
    #[must_use]
    pub fn tipo(&self) -> TipoDeBloco {
        self.tipo
    }

    /// Troca o ícone (id do catálogo).
    #[must_use]
    pub fn icone(mut self, id: &'a str) -> Self {
        self.icone = id;
        self
    }

    /// Define a ação primária (verbo e objeto).
    #[must_use]
    pub fn acao(mut self, rotulo: &'a str) -> Self {
        self.primaria = rotulo;
        self
    }

    /// Define a ação secundária.
    #[must_use]
    pub fn secundaria(mut self, rotulo: &'a str) -> Self {
        self.secundaria = rotulo;
        self
    }

    /// Contagem regressiva já formatada pelo app ("Nova tentativa em 8 s") e a fração decorrida
    /// (0 a 1) para a barra fina; `None` mostra só o texto. O app decrementa a cada segundo e
    /// pede repintura; o componente não tem relógio próprio.
    #[must_use]
    pub fn contagem(mut self, texto: &'a str, fracao: Option<f32>) -> Self {
        self.contagem = Some((texto, fracao));
        self
    }

    /// Tentativa em curso: mostra o spinner com este rótulo ("Reconectando…") e desabilita a
    /// ação primária, com este mesmo rótulo como motivo.
    #[must_use]
    pub fn ocupado(mut self, rotulo: &'a str) -> Self {
        self.ocupado = rotulo;
        self
    }

    /// Desabilita a ação primária explicando o motivo ("Você não é administrador").
    #[must_use]
    pub fn desabilitar(mut self, motivo: &'a str) -> Self {
        self.motivo = motivo;
        self
    }

    /// Ícones (família do app ou `FamiliaDeIcones::base()`).
    #[must_use]
    pub fn icones(mut self, icones: &'a FamiliaDeIcones) -> Self {
        self.icones = Some(icones);
        self
    }

    fn estado(&self) -> EstadoDeFeedback {
        match self.tipo {
            TipoDeBloco::Vazio => EstadoDeFeedback::Neutro,
            TipoDeBloco::Offline | TipoDeBloco::PermissaoNegada => EstadoDeFeedback::Aviso,
            TipoDeBloco::Reconexao => EstadoDeFeedback::Pendente,
        }
    }

    /// Desenha centralizado na largura disponível (no máximo 28 vezes o corpo do texto).
    pub fn mostrar(self, ui: &mut Ui) -> EventoDeBloco {
        let e = EstiloDs::do_contexto(ui.ctx());
        let mut evento = EventoDeBloco::Nenhum;
        let maximo = e.fonte_corpo().size * 28.0;
        let r = ui
            .vertical_centered(|ui| {
                ui.set_max_width(maximo.min(ui.available_width()));
                ui.add_space(e.medidas.vao_grupo);
                self.desenhar_icone(ui, &e);
                ui.add_space(e.medidas.vao_grupo);
                ui.label(
                    RichText::new(self.titulo)
                        .font(e.fonte_titulo())
                        .strong()
                        .color(e.cor("color-text-primary")),
                );
                ui.label(RichText::new(self.explicacao).color(e.cor("color-text-secondary")));
                if let Some((texto, fracao)) = self.contagem {
                    ui.add_space(e.medidas.vao_grupo);
                    match fracao {
                        Some(f) => {
                            Progresso::novo(texto, Some(f)).valor("").mostrar(ui);
                        }
                        None => {
                            ui.label(RichText::new(texto).color(e.cor("color-text-primary")));
                        }
                    }
                }
                if !self.ocupado.is_empty() {
                    ui.add_space(e.medidas.vao_grupo);
                    carregando(ui, self.ocupado);
                }
                ui.add_space(e.medidas.vao_grupo);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = e.medidas.vao_grupo;
                    let motivo = if self.ocupado.is_empty() {
                        self.motivo
                    } else {
                        self.ocupado
                    };
                    let ativa = motivo.is_empty();
                    if !self.primaria.is_empty()
                        && botao(ui, self.primaria, true, ativa, motivo).clicked()
                    {
                        evento = EventoDeBloco::Primaria;
                    }
                    if !self.secundaria.is_empty()
                        && botao(ui, self.secundaria, false, true, "").clicked()
                    {
                        evento = EventoDeBloco::Secundaria;
                    }
                });
            })
            .response;
        let nome = format!("{}. {}", self.titulo, self.explicacao);
        r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &nome));
        if self.tipo != TipoDeBloco::Vazio {
            anunciar(ui, ("bloco", self.titulo), &nome, Urgencia::Gentil);
        }
        evento
    }

    fn desenhar_icone(&self, ui: &mut Ui, e: &EstiloDs) {
        let lado = e.medidas.altura_controle * 2.0;
        let (rect, _) = ui.allocate_exact_size(vec2(lado, lado), egui::Sense::hover());
        let estado = self.estado();
        let forte = if estado == EstadoDeFeedback::Neutro {
            e.cor("color-text-secondary")
        } else {
            e.cor(estado.token())
        };
        ui.painter()
            .circle_filled(rect.center(), lado / 2.0, e.cor(estado.token_suave()));
        if let Some(i) = self
            .icones
            .and_then(|i| icone(ui.ctx(), i, self.icone, lado * 0.5, forte))
        {
            ui.put(rect, egui::Label::new(i).selectable(false));
        }
    }
}
