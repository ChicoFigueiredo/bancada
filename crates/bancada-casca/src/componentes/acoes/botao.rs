//! O botão do Design System e seus derivados: ícone, alternância e item de menu.

use crate::componentes::estilo::EstiloDs;
use egui::response::Flags;
use egui::{
    Color32, CornerRadius, Id, Key, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind,
    TextStyle, TextWrapMode, Ui, Vec2, Widget, WidgetInfo, WidgetText, WidgetType, vec2,
};

/// A aparência (e a hierarquia) de um [`Botao`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variante {
    /// A ação principal da tela ou do diálogo (`button-primary-*`). Um por contexto.
    #[default]
    Primario,
    /// Ação comum, com contorno (`button-secondary-*`).
    Secundario,
    /// Ação discreta, sem fundo até o hover (`button-quiet-*`): barras de ferramentas, linhas.
    Quieto,
    /// Ação irreversível ou que apaga (`button-destructive-*`).
    Destrutivo,
}

/// Detalhes de forma usados pelos componentes compostos (botão dividido, botão de menu, item de
/// menu). Não fazem parte da API pública.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Forma {
    /// Cantos próprios (o botão dividido arredonda só um lado).
    pub cantos: Option<CornerRadius>,
    /// Seta para baixo depois do rótulo (botão de menu).
    pub seta_final: bool,
    /// Só a seta, quadrada (a metade do botão dividido que abre o menu).
    pub seta_unica: bool,
    /// Divisória fina na borda esquerda (a metade-seta do botão dividido primário).
    pub divisor: bool,
    /// Ocupa a largura disponível, com o rótulo à esquerda (item de menu).
    pub largura_total: bool,
}

/// Um botão. Construa com [`Botao::novo`], encadeie e passe a `ui.add(..)`:
///
/// ```ignore
/// if ui.add(Botao::novo("Salvar").variante(Variante::Primario).padrao(true)).clicked() { … }
/// ```
///
/// A largura é estável: o spinner de [`Botao::ocupado`] ocupa o lugar do ícone (ou fica à
/// esquerda do rótulo, se não há ícone) e o rótulo sempre permanece. Um botão ocupado ou
/// desabilitado não é clicável.
#[derive(Debug)]
#[must_use = "um Botao só desenha quando passa por ui.add(..)"]
pub struct Botao<'a> {
    rotulo: &'a str,
    variante: Variante,
    icone: Option<RichText>,
    ocupado: bool,
    /// `ocupado(..)` foi chamado (com `true` ou `false`): reserva o lugar do spinner, mesmo sem
    /// ícone, para o botão não mudar de largura quando ocupar.
    reserva_spinner: bool,
    motivo: Option<&'a str>,
    padrao: bool,
    selecionado: Option<bool>,
    somente_icone: bool,
    id: Option<Id>,
    forma: Forma,
}

impl<'a> Botao<'a> {
    /// Botão primário com o rótulo dado (também é o nome acessível).
    pub fn novo(rotulo: &'a str) -> Self {
        Self {
            rotulo,
            variante: Variante::Primario,
            icone: None,
            ocupado: false,
            reserva_spinner: false,
            motivo: None,
            padrao: false,
            selecionado: None,
            somente_icone: false,
            id: None,
            forma: Forma::default(),
        }
    }

    /// A aparência.
    pub fn variante(mut self, variante: Variante) -> Self {
        self.variante = variante;
        self
    }

    /// Ícone antes do rótulo (prepare o `RichText` com `FamiliaDeIcones::texto`).
    pub fn icone(mut self, glifo: impl Into<RichText>) -> Self {
        self.icone = Some(glifo.into());
        self
    }

    /// Mostra só o ícone: o rótulo vira nome acessível e dica. Sem ícone, mostra o rótulo.
    pub fn somente_icone(mut self, sim: bool) -> Self {
        self.somente_icone = sim;
        self
    }

    /// Ocupado: spinner no lugar do ícone (sem ícone, à esquerda do rótulo, que continua
    /// visível), a mesma largura, sem clique. Sem ícone o lugar do spinner fica reservado desde
    /// que `ocupado` seja chamado, com `true` ou `false`: chame-o sempre, com o estado atual, em
    /// botões que podem ficar ocupados. O app decide quando termina; esconda o resultado pelo
    /// próprio estado.
    pub fn ocupado(mut self, sim: bool) -> Self {
        self.ocupado = sim;
        self.reserva_spinner = true;
        self
    }

    /// Desabilita o botão e explica o porquê na dica (e para leitores de tela).
    pub fn desabilitado_com_motivo(mut self, motivo: &'a str) -> Self {
        self.motivo = Some(motivo);
        self
    }

    /// Desabilita só se `motivo` for `Some`.
    pub fn desabilitado_se(mut self, motivo: Option<&'a str>) -> Self {
        self.motivo = motivo;
        self
    }

    /// Ação padrão: o Enter aciona este botão quando nenhum outro controle está com o foco
    /// (um campo de uma linha que acabou de ceder o foco no Enter conta). Um por formulário ou
    /// diálogo, e o botão deve ser desenhado depois dos campos.
    pub fn padrao(mut self, sim: bool) -> Self {
        self.padrao = sim;
        self
    }

    /// Botão de alternância: `Some(ligado)` pinta o estado selecionado e o expõe como
    /// "pressionado" para leitores de tela.
    pub fn selecionado(mut self, ligado: Option<bool>) -> Self {
        self.selecionado = ligado;
        self
    }

    /// Id explícito (para dois botões com o mesmo rótulo no mesmo contêiner).
    pub fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    pub(crate) fn variante_atual(&self) -> Variante {
        self.variante
    }

    pub(crate) fn motivo_atual(&self) -> Option<&'a str> {
        self.motivo
    }

    pub(crate) fn forma(mut self, forma: Forma) -> Self {
        self.forma = forma;
        self
    }
}

impl Widget for Botao<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        desenhar(ui, self)
    }
}

/// Cores de um estado do botão.
struct Paleta {
    fundo: Color32,
    borda: Option<Color32>,
    fg: Color32,
}

fn paleta(
    e: &EstiloDs,
    v: Variante,
    desabilitado: bool,
    selecionado: bool,
    padrao: bool,
    hover: bool,
    pressionado: bool,
) -> Paleta {
    let mut p = match v {
        Variante::Primario => Paleta {
            fundo: if pressionado {
                e.cor("button-primary-bg-pressed")
            } else if hover {
                e.cor("button-primary-bg-hover")
            } else {
                e.cor("button-primary-bg")
            },
            borda: None,
            fg: e.cor("button-primary-fg"),
        },
        Variante::Secundario => Paleta {
            fundo: if pressionado {
                e.cor("button-quiet-pressed")
            } else if hover {
                e.cor("button-quiet-hover")
            } else {
                e.cor("button-secondary-bg")
            },
            borda: Some(e.cor("button-secondary-border")),
            fg: e.cor("button-fg"),
        },
        Variante::Quieto => Paleta {
            fundo: if pressionado {
                e.cor("button-quiet-pressed")
            } else if hover {
                e.cor("button-quiet-hover")
            } else {
                Color32::TRANSPARENT
            },
            borda: None,
            fg: e.cor("button-fg"),
        },
        Variante::Destrutivo => {
            let base = e.cor("button-destructive-bg");
            let fg = e.cor("button-destructive-fg");
            let t = if pressionado {
                0.3
            } else if hover {
                0.15
            } else {
                0.0
            };
            Paleta {
                fundo: base.lerp_to_gamma(fg, t),
                borda: None,
                fg,
            }
        }
    };
    if selecionado {
        p.fundo = e.cor("button-selected-bg");
        p.borda = Some(e.cor("button-selected-border"));
        p.fg = e.cor("button-fg");
    } else if padrao && v != Variante::Primario && v != Variante::Destrutivo {
        p.borda = Some(e.cor("button-selected-border"));
    }
    if desabilitado {
        p.fg = e.cor("button-disabled-fg");
        if matches!(v, Variante::Primario | Variante::Destrutivo) || selecionado {
            p.fundo = e.cor("button-secondary-bg");
            p.borda = Some(e.cor("color-border-visual"));
        } else if v == Variante::Secundario {
            p.fundo = e.cor("button-secondary-bg");
        }
    }
    p
}

/// Uma seta para baixo (chevron) centrada em `c`.
fn seta(ui: &Ui, c: Pos2, lado: f32, cor: Color32, espessura: f32) {
    let meio = lado / 2.0;
    let pts = vec![
        Pos2::new(c.x - meio, c.y - meio / 2.0),
        Pos2::new(c.x, c.y + meio / 2.0),
        Pos2::new(c.x + meio, c.y - meio / 2.0),
    ];
    ui.painter()
        .add(egui::Shape::line(pts, Stroke::new(espessura, cor)));
}

/// A largura da faixa à esquerda do rótulo: a do ícone, ou a de um ícone vazio quando só o
/// spinner pode ocupar o lugar (`ocupado` foi chamado); 0 sem as duas coisas.
fn largura_da_reserva(b: &Botao<'_>, icone: Option<&egui::Galley>, icone_p: f32) -> f32 {
    match icone {
        Some(g) => g.size().x.max(icone_p),
        None if b.reserva_spinner => icone_p,
        None => 0.0,
    }
}

fn desenhar(ui: &mut Ui, b: Botao<'_>) -> Response {
    crate::componentes::estilo::sem_esmaecer_de_novo(ui, |ui| {
        let e = EstiloDs::do_contexto(ui.ctx());
        let m = e.medidas;
        let forma = b.forma;
        let habilitado = ui.is_enabled() && b.motivo.is_none();
        let ativo = habilitado && !b.ocupado;
        let selecionado = b.selecionado == Some(true);
        let fg = paleta(
            &e,
            b.variante,
            !habilitado,
            selecionado,
            b.padrao,
            false,
            false,
        )
        .fg;

        let mostra_rotulo = !(b.somente_icone && b.icone.is_some()) && !forma.seta_unica;
        let rotulo = mostra_rotulo.then(|| {
            ui.painter()
                .layout_no_wrap(b.rotulo.to_owned(), e.fonte_corpo(), fg)
        });
        let icone = b.icone.as_ref().map(|rt| {
            WidgetText::from(rt.clone()).into_galley(
                ui,
                Some(TextWrapMode::Extend),
                f32::INFINITY,
                TextStyle::Button,
            )
        });
        let lado_seta = m.icone_p * 0.6;
        let tem_icone = icone.is_some();
        let largura_icone = largura_da_reserva(&b, icone.as_deref(), m.icone_p);
        let tem_reserva = largura_icone > 0.0;
        let largura_texto = rotulo.as_ref().map_or(0.0, |g| g.size().x);
        let quadrado = (b.somente_icone && tem_icone) || forma.seta_unica;
        let largura = if quadrado {
            m.altura_controle
        } else {
            let miolo = largura_icone
                + if tem_reserva && mostra_rotulo {
                    m.vao
                } else {
                    0.0
                }
                + largura_texto
                + if forma.seta_final {
                    m.vao + lado_seta
                } else {
                    0.0
                };
            (2.0 * m.respiro_controle + miolo).max(m.altura_controle)
        };
        let tamanho = if forma.largura_total {
            vec2(ui.available_width().max(largura), m.altura_controle)
        } else {
            vec2(largura, m.altura_controle)
        };
        let sentido = if ativo {
            Sense::click()
        } else {
            Sense::focusable_noninteractive()
        };
        let (rect, mut resp) = match b.id {
            Some(id) => {
                let (rect, _) = ui.allocate_exact_size(tamanho, Sense::hover());
                (rect, ui.interact(rect, id, sentido))
            }
            None => ui.allocate_exact_size(tamanho, sentido),
        };

        // Ação padrão: o Enter, sem foco em outro controle, vale como clique.
        if b.padrao
            && ativo
            && !resp.has_focus()
            && ui.input(|i| i.key_pressed(Key::Enter))
            && ui.memory(|mem| mem.focused().is_none())
        {
            resp.flags.insert(Flags::FAKE_PRIMARY_CLICKED);
        }

        let (rotulo_a11y, ligado) = (b.rotulo, b.selecionado);
        resp.widget_info(|| match ligado {
            Some(l) => WidgetInfo::selected(WidgetType::Button, ativo, l, rotulo_a11y),
            None => WidgetInfo::labeled(WidgetType::Button, ativo, rotulo_a11y),
        });

        if ui.is_rect_visible(rect) {
            let raio = forma.cantos.unwrap_or_else(|| e.raio(2));
            let p = paleta(
                &e,
                b.variante,
                !habilitado,
                selecionado,
                b.padrao,
                ativo && resp.hovered(),
                ativo && resp.is_pointer_button_down_on(),
            );
            let borda = p.borda.map_or(Stroke::NONE, |c| Stroke::new(m.borda, c));
            ui.painter()
                .rect(rect, raio, p.fundo, borda, StrokeKind::Inside);
            if forma.divisor {
                let x = rect.left() + m.borda / 2.0;
                ui.painter().line_segment(
                    [
                        Pos2::new(x, rect.top() + 4.0),
                        Pos2::new(x, rect.bottom() - 4.0),
                    ],
                    Stroke::new(m.borda, p.fg.gamma_multiply(0.4)),
                );
            }
            pintar_conteudo(ui, &e, &b, &forma, rect, &p, rotulo, icone, lado_seta);
            e.desenhar_foco(ui, &resp, raio);
        }

        if let Some(motivo) = b.motivo {
            resp = resp.on_hover_text(motivo);
        } else if b.somente_icone || forma.seta_unica {
            resp = resp.on_hover_text(b.rotulo);
        }
        resp
    })
}

#[allow(clippy::too_many_arguments)]
fn pintar_conteudo(
    ui: &Ui,
    e: &EstiloDs,
    b: &Botao<'_>,
    forma: &Forma,
    rect: Rect,
    p: &Paleta,
    rotulo: Option<std::sync::Arc<egui::Galley>>,
    icone: Option<std::sync::Arc<egui::Galley>>,
    lado_seta: f32,
) {
    let m = e.medidas;
    let espessura = (m.borda * 1.5).max(1.5);
    if forma.seta_unica {
        seta(ui, rect.center(), lado_seta, p.fg, espessura);
        return;
    }
    let slot = Vec2::splat(m.icone_p);
    let largura_icone = largura_da_reserva(b, icone.as_deref(), m.icone_p);
    let largura_texto = rotulo.as_ref().map_or(0.0, |g| g.size().x);
    let tem_reserva = largura_icone > 0.0;
    let miolo = largura_icone
        + if tem_reserva && rotulo.is_some() {
            m.vao
        } else {
            0.0
        }
        + largura_texto
        + if forma.seta_final {
            m.vao + lado_seta
        } else {
            0.0
        };
    let x0 = if forma.largura_total {
        rect.left() + m.respiro_controle
    } else {
        rect.center().x - miolo / 2.0
    };
    let cy = rect.center().y;
    let mut x = x0;
    // O spinner entra no lugar do ícone (ou da reserva à esquerda do rótulo); o rótulo fica.
    if b.ocupado && tem_reserva {
        let r = Rect::from_center_size(Pos2::new(x + largura_icone / 2.0, cy), slot);
        egui::Spinner::new().color(p.fg).paint_at(ui, r);
    } else if let Some(g) = icone {
        let c = Pos2::new(x + largura_icone / 2.0, cy);
        ui.painter().galley(c - g.size() / 2.0, g, p.fg);
    }
    if tem_reserva {
        x += largura_icone + if rotulo.is_some() { m.vao } else { 0.0 };
    }
    if let Some(g) = rotulo {
        let pos = Pos2::new(x, cy - g.size().y / 2.0);
        x += g.size().x;
        ui.painter().galley(pos, g, p.fg);
    }
    if forma.seta_final {
        seta(
            ui,
            Pos2::new(x + m.vao + lado_seta / 2.0, cy),
            lado_seta,
            p.fg,
            espessura,
        );
    }
}

/// Botão só de ícone (quieto, quadrado). `rotulo_acessivel` é o nome para leitores de tela e a
/// dica ao pairar.
pub fn botao_icone(ui: &mut Ui, glifo: impl Into<RichText>, rotulo_acessivel: &str) -> Response {
    ui.add(
        Botao::novo(rotulo_acessivel)
            .variante(Variante::Quieto)
            .icone(glifo)
            .somente_icone(true),
    )
}

/// Botão de alternância: um clique (ou Enter/Espaço) inverte `ligado`; `changed()` na resposta
/// diz que mudou. Ligado, pinta `button-selected-*`.
pub fn alternancia(ui: &mut Ui, ligado: &mut bool, rotulo: &str) -> Response {
    let mut r = ui.add(
        Botao::novo(rotulo)
            .variante(Variante::Secundario)
            .selecionado(Some(*ligado)),
    );
    if r.clicked() {
        *ligado = !*ligado;
        r.mark_changed();
    }
    r
}

fn item(ui: &mut Ui, rotulo: &str, variante: Variante) -> Response {
    let r = ui.add(Botao::novo(rotulo).variante(variante).forma(Forma {
        largura_total: true,
        ..Forma::default()
    }));
    let pedido = Id::new("bancada-acoes-foco-no-primeiro-item");
    if ui.data_mut(|d| d.remove_temp::<bool>(pedido)).is_some() {
        r.request_focus();
    }
    r
}

/// Item de um menu (de [`botao_de_menu`](super::botao_de_menu), do botão dividido ou de qualquer
/// popup): largura total, rótulo à esquerda, quieto.
pub fn item_de_menu(ui: &mut Ui, rotulo: &str) -> Response {
    item(ui, rotulo, Variante::Quieto)
}

/// Como [`item_de_menu`], para uma ação destrutiva (apagar, remover).
pub fn item_de_menu_destrutivo(ui: &mut Ui, rotulo: &str) -> Response {
    item(ui, rotulo, Variante::Destrutivo)
}
