//! [`ToggleDeGrupo`] (botões de alternância múltipla) e [`EscolhaDeDispositivo`].

use super::popup::{pintar_truncado, travar_teclas};
use super::{
    EventoSelecao, Linha, Opcao, RespostaSelecao, TextosSelecao, avisar_removidas, montar_linhas,
};
use crate::componentes::estilo::EstiloDs;
use crate::vista::glifos;
use egui::{
    Align2, CornerRadius, Id as IdDoWidget, Key, Modifiers, Rect, Response, Sense, Stroke,
    StrokeKind, Ui, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

/// Raio de cada segmento de um grupo de `n` botões: só as pontas arredondam.
fn raio_do_segmento(e: &EstiloDs, i: usize, n: usize) -> CornerRadius {
    let r = e.raio(2);
    CornerRadius {
        nw: if i == 0 { r.nw } else { 0 },
        sw: if i == 0 { r.sw } else { 0 },
        ne: if i + 1 == n { r.ne } else { 0 },
        se: if i + 1 == n { r.se } else { 0 },
    }
}

/// Consome ←/→ e devolve o sentido (−1, 0, +1).
fn setas_horizontais(ui: &Ui) -> isize {
    ui.input_mut(|i| {
        isize::from(i.consume_key(Modifiers::NONE, Key::ArrowRight))
            - isize::from(i.consume_key(Modifiers::NONE, Key::ArrowLeft))
    })
}

/// Toggle de grupo: botões de alternância múltipla lado a lado (negrito/itálico, dias da
/// semana…). O app guarda os `id`s ligados (`Vec<Id>`).
///
/// Eventos: [`EventoSelecao::Marcada`], [`EventoSelecao::Desmarcada`], [`EventoSelecao::Removida`]
/// (valor guardado que sumiu: segmento "removida" em `color-warning`, que só desliga).
/// Ligado = fundo `button-selected-bg` e borda mais grossa `button-selected-border` (não só cor).
/// Teclado: Tab percorre os botões, ←/→ movem o foco entre os habilitados, Espaço/Enter alternam.
#[derive(Debug)]
pub struct ToggleDeGrupo<'a, Id> {
    salt: IdDoWidget,
    opcoes: &'a [Opcao<Id>],
    ligados: &'a mut Vec<Id>,
    persistidos: &'a [(Id, String)],
    rotulo: &'a str,
    minimo_um: bool,
    desabilitado: Option<&'a str>,
    textos: &'a TextosSelecao,
}

impl<'a, Id: Clone + PartialEq + Hash> ToggleDeGrupo<'a, Id> {
    /// Grupo com `salt`, `opcoes` e os ligados do app.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        opcoes: &'a [Opcao<Id>],
        ligados: &'a mut Vec<Id>,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-toggle-grupo", salt)),
            opcoes,
            ligados,
            persistidos: &[],
            rotulo: "",
            minimo_um: false,
            desabilitado: None,
            textos: TextosSelecao::padrao(),
        }
    }

    /// Nome acessível do grupo.
    #[must_use]
    pub fn rotulo(mut self, rotulo: &'a str) -> Self {
        self.rotulo = rotulo;
        self
    }

    /// Não deixa desligar o último botão ligado.
    #[must_use]
    pub fn minimo_um(mut self, sim: bool) -> Self {
        self.minimo_um = sim;
        self
    }

    /// Os rótulos que o app guardou junto dos valores (para as opções que sumirem).
    #[must_use]
    pub fn rotulos_persistidos(mut self, persistidos: &'a [(Id, String)]) -> Self {
        self.persistidos = persistidos;
        self
    }

    /// Desabilita o grupo inteiro, com o motivo (dica).
    #[must_use]
    pub fn desabilitado(mut self, motivo: &'a str) -> Self {
        self.desabilitado = Some(motivo);
        self
    }

    /// Textos fixos (tradução).
    #[must_use]
    pub fn textos(mut self, textos: &'a TextosSelecao) -> Self {
        self.textos = textos;
        self
    }

    /// Desenha o grupo.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            opcoes,
            ligados,
            persistidos,
            rotulo,
            minimo_um,
            desabilitado,
            textos,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let linhas = montar_linhas(opcoes, ligados, persistidos, textos);
        let mut eventos: Vec<EventoSelecao<Id>> = avisar_removidas(&ctx, id, &linhas)
            .into_iter()
            .map(EventoSelecao::Removida)
            .collect();
        let n = linhas.len();
        let ids: Vec<IdDoWidget> = (0..n).map(|i| id.with(i)).collect();
        let habil: Vec<bool> = linhas
            .iter()
            .map(|l| l.habilitada() && desabilitado.is_none())
            .collect();

        // ←/→ movem o foco entre os botões habilitados.
        if let Some(atual) = ids.iter().position(|i| ctx.memory(|m| m.has_focus(*i))) {
            let passo = setas_horizontais(ui);
            if passo != 0
                && let Some(d) = super::vizinho_habilitado(&habil, Some(atual), passo)
                && d != atual
            {
                ctx.memory_mut(|m| m.request_focus(ids[d]));
            }
        }

        let mut alternar: Option<usize> = None;
        let mut grupo: Option<Response> = None;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (i, l) in linhas.iter().enumerate() {
                let ligado = ligados.contains(&l.id);
                let r = botao_do_grupo(
                    ui,
                    &e,
                    ids[i],
                    l,
                    ligado,
                    habil[i],
                    raio_do_segmento(&e, i, n),
                    textos,
                );
                let r = match (l.motivo.as_deref(), desabilitado) {
                    (Some(m), _) | (None, Some(m)) => r.on_hover_text(m),
                    _ => r,
                };
                if r.clicked() && habil[i] {
                    alternar = Some(i);
                }
                grupo = Some(match grupo.take() {
                    Some(g) => g.union(r),
                    None => r,
                });
            }
        });
        let mut resp =
            grupo.unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()));
        if let Some(i) = alternar {
            let l = &linhas[i];
            if ligados.contains(&l.id) {
                if !(minimo_um && ligados.len() <= 1) {
                    ligados.retain(|v| v != &l.id);
                    eventos.push(EventoSelecao::Desmarcada(l.id.clone()));
                    resp.mark_changed();
                }
            } else {
                ligados.push(l.id.clone());
                eventos.push(EventoSelecao::Marcada(l.id.clone()));
                resp.mark_changed();
            }
        }
        for i in &ids {
            travar_teclas(&ctx, *i, true, false, false);
        }
        resp.widget_info(|| {
            WidgetInfo::labeled(WidgetType::RadioGroup, desabilitado.is_none(), rotulo)
        });
        RespostaSelecao {
            resposta: resp,
            eventos,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn botao_do_grupo<Id>(
    ui: &mut Ui,
    e: &EstiloDs,
    id: IdDoWidget,
    l: &Linha<Id>,
    ligado: bool,
    habilitado: bool,
    raio: CornerRadius,
    textos: &TextosSelecao,
) -> Response {
    let texto = match &l.icone {
        Some(i) => format!("{i} {}", l.rotulo),
        None => l.rotulo.clone(),
    };
    let tag = l.removida.then_some(textos.removida.as_str());
    let g = ui
        .painter()
        .layout_no_wrap(texto, e.fonte_corpo(), e.cor("button-fg"));
    let g_tag = tag.map(|t| {
        ui.painter()
            .layout_no_wrap(t.to_owned(), e.fonte_auxiliar(), e.cor("color-warning"))
    });
    let largura = g.size().x
        + g_tag.as_ref().map_or(0.0, |t| t.size().x + e.medidas.vao)
        + e.medidas.respiro_controle * 2.0;
    let (rect, _) =
        ui.allocate_exact_size(vec2(largura, e.medidas.altura_controle), Sense::hover());
    let r = ui.interact(
        rect,
        id,
        if habilitado {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    r.widget_info(|| WidgetInfo::selected(WidgetType::Button, habilitado, ligado, &l.rotulo));
    if ui.is_rect_visible(rect) {
        let fundo = if ligado {
            e.cor("button-selected-bg")
        } else if r.hovered() && habilitado {
            e.cor("button-quiet-hover")
        } else {
            e.cor("button-secondary-bg")
        };
        let borda = if l.removida {
            Stroke::new(e.medidas.borda * 1.5, e.cor("color-warning"))
        } else if ligado {
            Stroke::new(e.medidas.borda * 2.0, e.cor("button-selected-border"))
        } else {
            Stroke::new(e.medidas.borda, e.cor("button-secondary-border"))
        };
        ui.painter()
            .rect(rect, raio, fundo, borda, StrokeKind::Inside);
        let cor = if habilitado {
            e.cor("button-fg")
        } else {
            e.cor("button-disabled-fg")
        };
        let x = rect.left() + e.medidas.respiro_controle;
        ui.painter()
            .galley(pos2(x, rect.center().y - g.size().y / 2.0), g.clone(), cor);
        if let Some(t) = g_tag {
            ui.painter().galley(
                pos2(
                    x + g.size().x + e.medidas.vao,
                    rect.center().y - t.size().y / 2.0,
                ),
                t,
                e.cor("color-warning"),
            );
        }
        e.desenhar_foco(ui, &r, raio);
    }
    r
}

/// O estado de um dispositivo na lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstadoDeDispositivo {
    /// Pode ser escolhido.
    #[default]
    Disponivel,
    /// É o que o sistema usa agora (continua escolhível): leva a marca "atual".
    Atual,
    /// Não pode ser escolhido agora (desconectado, ocupado): leva a marca "indisponível" e a
    /// dica com o motivo.
    Indisponivel,
}

/// Um dispositivo da [`EscolhaDeDispositivo`].
#[derive(Debug, Clone, PartialEq)]
pub struct Dispositivo<Id> {
    /// Identidade estável, nome, ícone e motivo de indisponibilidade (a dica).
    pub opcao: Opcao<Id>,
    /// Disponível, atual ou indisponível.
    pub estado: EstadoDeDispositivo,
}

impl<Id> Dispositivo<Id> {
    /// Dispositivo disponível.
    pub fn novo(id: Id, rotulo: impl Into<String>, icone: impl Into<String>) -> Self {
        Self {
            opcao: Opcao::nova(id, rotulo).com_icone(icone),
            estado: EstadoDeDispositivo::Disponivel,
        }
    }

    /// É o dispositivo em uso agora.
    #[must_use]
    pub fn atual(mut self) -> Self {
        self.estado = EstadoDeDispositivo::Atual;
        self
    }

    /// Está indisponível, pelo `motivo`.
    #[must_use]
    pub fn indisponivel(mut self, motivo: impl Into<String>) -> Self {
        self.estado = EstadoDeDispositivo::Indisponivel;
        self.opcao.desabilitada_com_motivo = Some(motivo.into());
        self
    }
}

/// Escolha de dispositivo: lista de cartões de rádio com ícone, nome e a marca "atual" ou
/// "indisponível". O app guarda o `id` escolhido (`Option<Id>`); "atual" é o dispositivo em uso
/// e não se confunde com o escolhido.
///
/// Evento: [`EventoSelecao::Escolhida`], e [`EventoSelecao::Removida`] se o dispositivo guardado
/// não está mais na lista (continua no topo, marcado "removida" — desconectado). Teclado: Tab
/// entra, ↑/↓ movem a escolha entre os disponíveis, Enter/Espaço escolhem.
#[derive(Debug)]
pub struct EscolhaDeDispositivo<'a, Id> {
    salt: IdDoWidget,
    dispositivos: &'a [Dispositivo<Id>],
    valor: &'a mut Option<Id>,
    persistido: Option<&'a str>,
    rotulo: &'a str,
    textos: &'a TextosSelecao,
}

impl<'a, Id: Clone + PartialEq + Hash> EscolhaDeDispositivo<'a, Id> {
    /// Escolha com `salt`, os `dispositivos` e o valor guardado pelo app.
    pub fn new(
        salt: impl Hash + std::fmt::Debug,
        dispositivos: &'a [Dispositivo<Id>],
        valor: &'a mut Option<Id>,
    ) -> Self {
        Self {
            salt: IdDoWidget::new(("bancada-dispositivo", salt)),
            dispositivos,
            valor,
            persistido: None,
            rotulo: "",
            textos: TextosSelecao::padrao(),
        }
    }

    /// Nome acessível do grupo.
    #[must_use]
    pub fn rotulo(mut self, rotulo: &'a str) -> Self {
        self.rotulo = rotulo;
        self
    }

    /// O nome que o app guardou do dispositivo escolhido (mostrado se ele sumir da lista).
    #[must_use]
    pub fn rotulo_persistido(mut self, rotulo: &'a str) -> Self {
        self.persistido = Some(rotulo);
        self
    }

    /// Textos fixos (tradução).
    #[must_use]
    pub fn textos(mut self, textos: &'a TextosSelecao) -> Self {
        self.textos = textos;
        self
    }

    /// Desenha a lista.
    pub fn mostrar(self, ui: &mut Ui) -> RespostaSelecao<Id> {
        let Self {
            salt,
            dispositivos,
            valor,
            persistido,
            rotulo,
            textos,
        } = self;
        let e = EstiloDs::do_contexto(ui.ctx());
        let ctx = ui.ctx().clone();
        let id = ui.make_persistent_id(salt);
        let opcoes: Vec<Opcao<Id>> = dispositivos.iter().map(|d| d.opcao.clone()).collect();
        let persist: Vec<(Id, String)> = match (&*valor, persistido) {
            (Some(v), Some(r)) => vec![(v.clone(), r.to_owned())],
            _ => Vec::new(),
        };
        let atuais: Vec<Id> = valor.iter().cloned().collect();
        let linhas = montar_linhas(&opcoes, &atuais, &persist, textos);
        let mut eventos: Vec<EventoSelecao<Id>> = avisar_removidas(&ctx, id, &linhas)
            .into_iter()
            .map(EventoSelecao::Removida)
            .collect();
        let deslocamento = linhas.len() - dispositivos.len();
        let estado_de = |i: usize| {
            i.checked_sub(deslocamento)
                .map_or(EstadoDeDispositivo::Disponivel, |k| dispositivos[k].estado)
        };
        let n = linhas.len();
        let ids: Vec<IdDoWidget> = (0..n).map(|i| id.with(i)).collect();
        let habil: Vec<bool> = (0..n)
            .map(|i| estado_de(i) != EstadoDeDispositivo::Indisponivel && !linhas[i].removida)
            .collect();

        let mut escolher: Option<usize> = None;
        if let Some(atual) = ids.iter().position(|i| ctx.memory(|m| m.has_focus(*i))) {
            let passo = ui.input_mut(|i| {
                isize::from(i.consume_key(Modifiers::NONE, Key::ArrowDown))
                    - isize::from(i.consume_key(Modifiers::NONE, Key::ArrowUp))
            });
            if passo != 0
                && let Some(d) = super::vizinho_habilitado(&habil, Some(atual), passo)
                && d != atual
            {
                ctx.memory_mut(|m| m.request_focus(ids[d]));
                escolher = Some(d);
            }
        }

        let mut grupo: Option<Response> = None;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = e.medidas.vao;
            for (i, l) in linhas.iter().enumerate() {
                let marcado = valor.as_ref() == Some(&l.id);
                let r = cartao_de_dispositivo(
                    ui,
                    &e,
                    ids[i],
                    l,
                    estado_de(i),
                    marcado,
                    habil[i],
                    textos,
                );
                let r = match &l.motivo {
                    Some(m) => r.on_hover_text(m),
                    None => r,
                };
                if r.clicked() && habil[i] {
                    escolher = Some(i);
                }
                grupo = Some(match grupo.take() {
                    Some(g) => g.union(r),
                    None => r,
                });
            }
        });
        let mut resp =
            grupo.unwrap_or_else(|| ui.allocate_response(vec2(0.0, 0.0), Sense::hover()));
        if let Some(i) = escolher
            && let Some(l) = linhas.get(i)
            && habil[i]
            && valor.as_ref() != Some(&l.id)
        {
            *valor = Some(l.id.clone());
            eventos.push(EventoSelecao::Escolhida(l.id.clone()));
            resp.mark_changed();
        }
        for i in &ids {
            travar_teclas(&ctx, *i, false, true, false);
        }
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::RadioGroup, true, rotulo));
        RespostaSelecao {
            resposta: resp,
            eventos,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn cartao_de_dispositivo<Id>(
    ui: &mut Ui,
    e: &EstiloDs,
    id: IdDoWidget,
    l: &Linha<Id>,
    estado: EstadoDeDispositivo,
    marcado: bool,
    habilitado: bool,
    textos: &TextosSelecao,
) -> Response {
    let altura = e.medidas.altura_controle * 1.5;
    let (rect, _) = ui.allocate_exact_size(
        vec2(
            ui.available_width().min(e.medidas.altura_controle * 12.0),
            altura,
        ),
        Sense::hover(),
    );
    let r = ui.interact(
        rect,
        id,
        if habilitado {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let etiqueta = if l.removida {
        Some((textos.removida.as_str(), "color-warning"))
    } else {
        match estado {
            EstadoDeDispositivo::Atual => Some((textos.atual.as_str(), "color-success")),
            EstadoDeDispositivo::Indisponivel => {
                Some((textos.indisponivel.as_str(), "color-text-secondary"))
            }
            EstadoDeDispositivo::Disponivel => None,
        }
    };
    r.widget_info(|| {
        let nome = match etiqueta {
            Some((t, _)) => format!("{}, {t}", l.rotulo),
            None => l.rotulo.clone(),
        };
        WidgetInfo::selected(WidgetType::RadioButton, habilitado, marcado, nome)
    });
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let fundo = if marcado {
            e.cor("option-selected")
        } else if r.hovered() && habilitado {
            e.cor("option-hover")
        } else {
            e.cor("tile-bg")
        };
        let borda = if l.removida {
            Stroke::new(e.medidas.borda * 1.5, e.cor("color-warning"))
        } else if marcado {
            Stroke::new(e.medidas.borda * 2.0, e.cor("button-selected-border"))
        } else {
            Stroke::new(e.medidas.borda, e.cor("color-border-visual"))
        };
        p.rect(rect, e.raio(3), fundo, borda, StrokeKind::Inside);
        let cor = if habilitado {
            e.cor("field-fg")
        } else {
            e.cor("button-disabled-fg")
        };
        // Botão de rádio.
        let lado = e.medidas.icone_p;
        let c = pos2(
            rect.left() + e.medidas.respiro_controle + lado / 2.0,
            rect.center().y,
        );
        p.circle_stroke(
            c,
            lado / 2.0 - 1.0,
            Stroke::new(
                e.medidas.borda * 1.5,
                if habilitado {
                    e.cor("check-border")
                } else {
                    cor
                },
            ),
        );
        if marcado {
            p.circle_filled(c, lado / 4.0, e.cor("check-on-bg"));
        }
        let mut x = c.x + lado / 2.0 + e.medidas.vao * 2.0;
        if let Some(ic) = &l.icone {
            let g = p.text(
                pos2(x, rect.center().y),
                Align2::LEFT_CENTER,
                ic,
                egui::FontId::proportional(e.fonte_titulo().size),
                cor,
            );
            x = g.right() + e.medidas.vao * 2.0;
        }
        let mut direita = rect.right() - e.medidas.respiro_controle;
        if let Some((t, token)) = etiqueta {
            let marca = estado == EstadoDeDispositivo::Atual && !l.removida;
            let g = p.layout_no_wrap(t.to_owned(), e.fonte_auxiliar(), e.cor(token));
            let caixa = Rect::from_min_size(
                pos2(
                    direita - g.size().x - e.medidas.vao * 2.0 - if marca { lado } else { 0.0 },
                    rect.center().y - g.size().y / 2.0 - e.medidas.vao / 2.0,
                ),
                vec2(
                    g.size().x + e.medidas.vao * 2.0 + if marca { lado } else { 0.0 },
                    g.size().y + e.medidas.vao,
                ),
            );
            p.rect_stroke(
                caixa,
                e.raio(4),
                Stroke::new(e.medidas.borda, e.cor(token)),
                StrokeKind::Inside,
            );
            let mut tx = caixa.left() + e.medidas.vao;
            if marca {
                glifos::marca(
                    p,
                    Rect::from_center_size(
                        pos2(tx + lado / 2.0, caixa.center().y),
                        vec2(lado, lado),
                    ),
                    e.cor(token),
                );
                tx += lado;
            }
            p.galley(
                pos2(tx, caixa.center().y - g.size().y / 2.0),
                g,
                e.cor(token),
            );
            direita = caixa.left() - e.medidas.vao;
        }
        pintar_truncado(
            p,
            &l.rotulo,
            e.fonte_corpo(),
            cor,
            pos2(x, rect.center().y),
            (direita - x).max(1.0),
        );
        e.desenhar_foco(ui, &r, e.raio(3));
    }
    r
}
