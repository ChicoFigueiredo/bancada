//! Controles de transporte e scrubber: tocar/pausar, parar, gravar, voltar ao início, loop,
//! andamento (BPM com stepper) e tempo `mm:ss.cc`; e a barra de posição com arraste, marcadores
//! e região de loop. O app dirige o relógio (avança `posicao` enquanto `reproduzindo`); os
//! componentes só mudam o estado por ação do usuário e devolvem o evento.

use super::comum::{
    BotaoCompacto, Conteudo, FaseDoGesto, Glifo, RespostaMidia, SETAS_H, botao_compacto, coalescer,
    foco_em, reter_teclas,
};
use super::regua::Vista;
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align, FontFamily, FontId, Frame, Id, Key, Layout, Margin, Modifiers, Rect, Sense, Shape,
    Stroke, Ui, WidgetInfo, WidgetType, pos2, vec2,
};
use std::hash::Hash;

// ---------------------------------------------------------------------------------------------
// Transporte
// ---------------------------------------------------------------------------------------------

/// O estado do transporte (do app).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EstadoTransporte {
    /// Está tocando.
    pub reproduzindo: bool,
    /// Está gravando.
    pub gravando: bool,
    /// Repete a região de loop (ou a peça toda).
    pub em_loop: bool,
    /// Andamento, em batidas por minuto.
    pub bpm: u32,
    /// Posição, em segundos.
    pub posicao: f64,
}

impl Default for EstadoTransporte {
    fn default() -> Self {
        Self {
            reproduzindo: false,
            gravando: false,
            em_loop: false,
            bpm: 120,
            posicao: 0.0,
        }
    }
}

/// Configuração dos controles.
#[derive(Debug, Clone, Copy)]
pub struct ConfigTransporte<'a> {
    /// Menor andamento.
    pub bpm_min: u32,
    /// Maior andamento.
    pub bpm_max: u32,
    /// Mostra o botão de gravar.
    pub com_gravacao: bool,
    /// Se `Some`, gravar está desabilitado e a mensagem diz por quê ("Sem microfone").
    pub gravar_indisponivel: Option<&'a str>,
}

impl Default for ConfigTransporte<'_> {
    fn default() -> Self {
        Self {
            bpm_min: 20,
            bpm_max: 300,
            com_gravacao: true,
            gravar_indisponivel: None,
        }
    }
}

/// Textos do transporte e do scrubber (vêm do chamador, i18n).
#[derive(Debug, Clone, Copy)]
pub struct RotulosTransporte<'a> {
    /// Nome do grupo ("Controles de transporte").
    pub transporte: &'a str,
    /// "Tocar".
    pub tocar: &'a str,
    /// "Pausar".
    pub pausar: &'a str,
    /// "Parar".
    pub parar: &'a str,
    /// "Gravar".
    pub gravar: &'a str,
    /// "Voltar ao início".
    pub inicio: &'a str,
    /// "Repetir".
    pub repetir: &'a str,
    /// "Andamento".
    pub andamento: &'a str,
    /// "BPM".
    pub bpm: &'a str,
    /// "Diminuir andamento".
    pub menos_bpm: &'a str,
    /// "Aumentar andamento".
    pub mais_bpm: &'a str,
    /// "Posição".
    pub posicao: &'a str,
    /// Nome do scrubber ("Posição de reprodução").
    pub scrubber: &'a str,
    /// "Início do loop".
    pub inicio_do_loop: &'a str,
    /// "Fim do loop".
    pub fim_do_loop: &'a str,
}

impl RotulosTransporte<'static> {
    /// Textos em português do Brasil.
    pub const PT_BR: Self = Self {
        transporte: "Controles de transporte",
        tocar: "Tocar",
        pausar: "Pausar",
        parar: "Parar",
        gravar: "Gravar",
        inicio: "Voltar ao início",
        repetir: "Repetir (loop)",
        andamento: "Andamento",
        bpm: "BPM",
        menos_bpm: "Diminuir andamento",
        mais_bpm: "Aumentar andamento",
        posicao: "Posição",
        scrubber: "Posição de reprodução",
        inicio_do_loop: "Início do loop",
        fim_do_loop: "Fim do loop",
    };
}

/// O que os controles devolvem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventoTransporte {
    /// Tocar ou pausar: `tocando` é o estado novo.
    Reproducao {
        /// Passou a tocar?
        tocando: bool,
    },
    /// Parar: para de tocar e gravar e volta ao início.
    Parou,
    /// Gravar ligado ou desligado.
    Gravacao {
        /// Passou a gravar?
        gravando: bool,
    },
    /// Voltou ao início (a posição foi a zero; segue tocando se estava).
    VoltouAoInicio,
    /// Loop ligado ou desligado.
    Loop {
        /// Ativo?
        ativo: bool,
    },
    /// Andamento mudou (um passo de desfazer).
    Andamento {
        /// BPM antes.
        antes: u32,
        /// BPM depois.
        depois: u32,
    },
}

/// Formata segundos como `mm:ss.cc` (minutos sem limite; centésimos truncados).
#[must_use]
pub fn formatar_tempo(segundos: f64) -> String {
    let s = if segundos.is_finite() {
        segundos.max(0.0)
    } else {
        0.0
    };
    let total_cs = (s * 100.0 + 1e-6).floor() as u64;
    let (cs, seg) = (total_cs % 100, total_cs / 100);
    format!("{:02}:{:02}.{:02}", seg / 60, seg % 60, cs)
}

/// Os controles de transporte: `[início][tocar/pausar][parar][gravar] [loop]  mm:ss.cc  BPM [−] n [+]`.
pub fn controles_de_transporte(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    estado: &mut EstadoTransporte,
    cfg: &ConfigTransporte<'_>,
    rotulos: &RotulosTransporte<'_>,
) -> RespostaMidia<EventoTransporte> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let mut evento = None;
    let moldura = Frame::new()
        .fill(e.cor("transport-bg"))
        .stroke(Stroke::new(e.medidas.borda, e.cor("color-border-visual")))
        .corner_radius(e.raio(3))
        .inner_margin(Margin::same(e.medidas.vao.round() as i8))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = e.medidas.vao;
                let b = |ui: &mut Ui, k: &str, g: Glifo, nome: &str, sel: bool| {
                    botao_compacto(
                        ui,
                        &e,
                        (id, k),
                        BotaoCompacto::novo(Conteudo::Glifo(g), nome).selecionado(sel),
                    )
                };
                if b(ui, "inicio", Glifo::Inicio, rotulos.inicio, false).clicked() {
                    estado.posicao = 0.0;
                    evento = Some(EventoTransporte::VoltouAoInicio);
                }
                let (g, nome) = if estado.reproduzindo {
                    (Glifo::Pausar, rotulos.pausar)
                } else {
                    (Glifo::Tocar, rotulos.tocar)
                };
                if b(ui, "tocar", g, nome, estado.reproduzindo).clicked() {
                    estado.reproduzindo = !estado.reproduzindo;
                    evento = Some(EventoTransporte::Reproducao {
                        tocando: estado.reproduzindo,
                    });
                }
                if b(ui, "parar", Glifo::Parar, rotulos.parar, false).clicked() {
                    estado.reproduzindo = false;
                    estado.gravando = false;
                    estado.posicao = 0.0;
                    evento = Some(EventoTransporte::Parou);
                }
                if cfg.com_gravacao {
                    let habilitado = cfg.gravar_indisponivel.is_none();
                    let r = botao_compacto(
                        ui,
                        &e,
                        (id, "gravar"),
                        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Gravar), rotulos.gravar)
                            .selecionado(estado.gravando)
                            .habilitado(habilitado, cfg.gravar_indisponivel)
                            .perigo(true),
                    );
                    if r.clicked() {
                        estado.gravando = !estado.gravando;
                        evento = Some(EventoTransporte::Gravacao {
                            gravando: estado.gravando,
                        });
                    }
                }
                if b(ui, "loop", Glifo::Repetir, rotulos.repetir, estado.em_loop).clicked() {
                    estado.em_loop = !estado.em_loop;
                    evento = Some(EventoTransporte::Loop {
                        ativo: estado.em_loop,
                    });
                }
                ui.add_space(e.medidas.vao_grupo);
                mostrador(ui, &e, id, estado.posicao, rotulos);
                ui.add_space(e.medidas.vao_grupo);
                if let Some(ev) = andamento(ui, &e, id, &mut estado.bpm, cfg, rotulos) {
                    evento = Some(ev);
                }
            });
        });
    let mut resp = moldura.response;
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, rotulos.transporte));
    if evento.is_some() {
        resp.mark_changed();
    }
    RespostaMidia::nova(resp, evento)
}

/// O tempo `mm:ss.cc`, em largura fixa (não pula ao mudar de dígito).
fn mostrador(ui: &mut Ui, e: &EstiloDs, id: Id, segundos: f64, r: &RotulosTransporte<'_>) {
    let fonte = FontId::new(e.fonte_titulo().size, FontFamily::Monospace);
    let texto = formatar_tempo(segundos);
    let largura = ui
        .painter()
        .layout_no_wrap(
            "000:00.00".to_owned(),
            fonte.clone(),
            e.cor("color-text-primary"),
        )
        .size()
        .x;
    let (rect, resp) = ui.allocate_exact_size(
        vec2(largura, e.medidas.altura_controle),
        Sense::focusable_noninteractive(),
    );
    let _ = id;
    resp.widget_info(|| {
        WidgetInfo::labeled(WidgetType::Label, true, format!("{}: {texto}", r.posicao))
    });
    ui.painter().text(
        rect.right_center(),
        egui::Align2::RIGHT_CENTER,
        texto,
        fonte,
        e.cor("color-text-primary"),
    );
    if resp.has_focus() {
        foco_em(ui, e, rect, e.raio(2));
    }
}

/// `BPM [−] 120 [+]`; o valor é focável: ↑/↓ ±1, `Shift` ou PgUp/PgDn ±10, Home/End extremos.
fn andamento(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    bpm: &mut u32,
    cfg: &ConfigTransporte<'_>,
    r: &RotulosTransporte<'_>,
) -> Option<EventoTransporte> {
    let antes = *bpm;
    ui.label(
        egui::RichText::new(r.bpm)
            .font(e.fonte_auxiliar())
            .color(e.cor("color-text-secondary")),
    );
    ui.spacing_mut().item_spacing.x = 0.0;
    let passo = ui.input(|i| if i.modifiers.shift { 10 } else { 1 });
    let menos = botao_compacto(
        ui,
        e,
        (id, "bpm-menos"),
        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Menos), r.menos_bpm)
            .habilitado(*bpm > cfg.bpm_min, Some("Andamento mínimo")),
    );
    if menos.clicked() {
        *bpm = bpm.saturating_sub(passo).max(cfg.bpm_min);
    }
    let texto = bpm.to_string();
    let largura = ui
        .painter()
        .layout_no_wrap("000".to_owned(), e.fonte_mono(), e.cor("button-fg"))
        .size()
        .x
        + 2.0 * e.medidas.respiro_controle;
    let (_, rect) = ui.allocate_space(vec2(largura, e.medidas.altura_controle));
    let id_valor = id.with("bpm");
    let valor = ui.interact(rect, id_valor, Sense::click());
    reter_teclas(
        ui,
        id_valor,
        egui::EventFilter {
            vertical_arrows: true,
            ..Default::default()
        },
    );
    if valor.clicked() {
        valor.request_focus();
    }
    if valor.has_focus() {
        let (mais, menos_k, pg_mais, pg_menos, home, end) = ui.input_mut(|i| {
            // Shift+seta antes da seta (o egui ignora o Shift extra ao casar o atalho).
            let (s_mais, s_menos) = (
                i.consume_key(Modifiers::SHIFT, Key::ArrowUp),
                i.consume_key(Modifiers::SHIFT, Key::ArrowDown),
            );
            (
                if s_mais {
                    10
                } else {
                    u32::from(i.consume_key(Modifiers::NONE, Key::ArrowUp))
                },
                if s_menos {
                    10
                } else {
                    u32::from(i.consume_key(Modifiers::NONE, Key::ArrowDown))
                },
                i.consume_key(Modifiers::NONE, Key::PageUp),
                i.consume_key(Modifiers::NONE, Key::PageDown),
                i.consume_key(Modifiers::NONE, Key::Home),
                i.consume_key(Modifiers::NONE, Key::End),
            )
        });
        *bpm = bpm.saturating_add(mais).saturating_sub(menos_k);
        if pg_mais {
            *bpm = bpm.saturating_add(10);
        }
        if pg_menos {
            *bpm = bpm.saturating_sub(10);
        }
        if home {
            *bpm = cfg.bpm_min;
        }
        if end {
            *bpm = cfg.bpm_max;
        }
    }
    valor.widget_info(|| {
        WidgetInfo::slider(
            true,
            f64::from(*bpm),
            format!("{} ({})", r.andamento, r.bpm),
        )
    });
    ui.painter().rect(
        rect,
        e.raio(2),
        e.cor("field-bg"),
        Stroke::new(e.medidas.borda, e.cor("field-border")),
        egui::StrokeKind::Inside,
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        &texto,
        e.fonte_mono(),
        e.cor("field-fg"),
    );
    if valor.has_focus() {
        foco_em(ui, e, rect, e.raio(2));
    }
    let mais = botao_compacto(
        ui,
        e,
        (id, "bpm-mais"),
        BotaoCompacto::novo(Conteudo::Glifo(Glifo::Mais), r.mais_bpm)
            .habilitado(*bpm < cfg.bpm_max, Some("Andamento máximo")),
    );
    if mais.clicked() {
        *bpm = bpm.saturating_add(passo).min(cfg.bpm_max);
    }
    *bpm = (*bpm).clamp(cfg.bpm_min, cfg.bpm_max);
    (*bpm != antes).then_some(EventoTransporte::Andamento {
        antes,
        depois: *bpm,
    })
}

// ---------------------------------------------------------------------------------------------
// Scrubber
// ---------------------------------------------------------------------------------------------

/// Um marcador na linha do tempo.
#[derive(Debug, Clone, Copy)]
pub struct Marcador<'a> {
    /// Tempo, em segundos.
    pub tempo: f64,
    /// Rótulo ("Compasso 5", "Seção B").
    pub rotulo: &'a str,
}

/// Configuração do scrubber.
#[derive(Debug, Clone, Copy)]
pub struct ConfigScrubber<'a> {
    /// Duração total, em segundos.
    pub duracao: f64,
    /// Marcadores (ordem crescente de tempo).
    pub marcadores: &'a [Marcador<'a>],
    /// Até onde o conteúdo já está carregado (faixa `scrubber-buffer`), em segundos.
    pub carregado: Option<f64>,
    /// A janela visível: com `zoom` 1 mostra a duração toda.
    pub vista: Vista,
    /// Passo das setas (1 s) e de `Shift`+setas (10 s).
    pub passo: (f64, f64),
}

impl Default for ConfigScrubber<'_> {
    fn default() -> Self {
        Self {
            duracao: 60.0,
            marcadores: &[],
            carregado: None,
            vista: Vista::default(),
            passo: (1.0, 10.0),
        }
    }
}

/// O que o scrubber devolve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EventoScrubber {
    /// A posição mudou. O app move o cursor de reprodução; empilha só o `Concluido`.
    Posicao {
        /// Posição antes do gesto.
        antes: f64,
        /// Posição agora.
        depois: f64,
        /// Andamento ou fim.
        fase: FaseDoGesto,
    },
    /// A região de loop mudou (arrastar alças, `Shift`+arrastar, `[`, `]`, `Delete`).
    Regiao {
        /// Região antes do gesto.
        antes: Option<(f64, f64)>,
        /// Região agora.
        depois: Option<(f64, f64)>,
        /// Andamento ou fim.
        fase: FaseDoGesto,
    },
}

/// O que o arraste em curso move.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Alvo {
    Cabeca,
    Inicio,
    Fim,
    Nova(f64),
}

/// O scrubber: barra de posição com o cursor, os marcadores, a região de loop e o que já está
/// carregado. Mouse: clique e arraste movem a posição, as alças da região a ajustam,
/// `Shift`+arraste cria a região. Teclado (em foco): ←/→ ±1 s, `Shift` ±10 s, Home/End, PgUp/PgDn
/// pulam de marcador em marcador, `[` e `]` fixam o início e o fim do loop, `Delete` o remove.
pub fn scrubber(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    posicao: &mut f64,
    regiao: &mut Option<(f64, f64)>,
    cfg: &ConfigScrubber<'_>,
    rotulos: &RotulosTransporte<'_>,
) -> RespostaMidia<EventoScrubber> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.id().with(id_salt);
    let dur = cfg.duracao.max(f64::EPSILON);
    let altura = e.medidas.altura_controle * 1.5;
    let (_, rect) = ui.allocate_space(vec2(ui.available_width(), altura));
    let resp = ui.interact(rect, id, Sense::click_and_drag());
    reter_teclas(ui, id, SETAS_H);
    let (pos0, reg0) = (*posicao, *regiao);
    let escala = f64::from(rect.width()) / dur * f64::from(cfg.vista.zoom);
    let desl = f64::from(cfg.vista.deslocamento);
    let tempo_em = |x: f32| (f64::from(x - rect.left()) / escala + desl).clamp(0.0, dur);
    let x_de = |t: f64| rect.left() + ((t - desl) * escala) as f32;
    let tolerancia = e.medidas.altura_controle * 0.4;

    let (mut c_pos, mut d_pos, mut f_pos) = (false, false, false);
    let (mut c_reg, mut d_reg, mut f_reg) = (false, false, false);
    let alvo_id = id.with("alvo");

    // Ponteiro.
    if resp.drag_started()
        && let Some(o) = ui.input(|i| i.pointer.press_origin())
    {
        let shift = ui.input(|i| i.modifiers.shift);
        let alvo = match *regiao {
            _ if shift => Alvo::Nova(tempo_em(o.x)),
            Some((a, _)) if (x_de(a) - o.x).abs() <= tolerancia => Alvo::Inicio,
            Some((_, b)) if (x_de(b) - o.x).abs() <= tolerancia => Alvo::Fim,
            _ => Alvo::Cabeca,
        };
        ui.data_mut(|d| d.insert_temp(alvo_id, alvo));
    }
    if resp.dragged()
        && let Some(p) = resp.interact_pointer_pos()
    {
        let t = tempo_em(p.x);
        match ui
            .data(|d| d.get_temp::<Alvo>(alvo_id))
            .unwrap_or(Alvo::Cabeca)
        {
            Alvo::Cabeca => {
                *posicao = t;
                c_pos = true;
            }
            Alvo::Inicio => {
                if let Some((_, b)) = *regiao {
                    *regiao = Some((t.min(b), b));
                    c_reg = true;
                }
            }
            Alvo::Fim => {
                if let Some((a, _)) = *regiao {
                    *regiao = Some((a, t.max(a)));
                    c_reg = true;
                }
            }
            Alvo::Nova(o) => {
                *regiao = Some((o.min(t), o.max(t)));
                c_reg = true;
            }
        }
    }
    if resp.drag_stopped() {
        f_pos = true;
        f_reg = true;
        ui.data_mut(|d| d.remove::<Alvo>(alvo_id));
    }
    if resp.clicked()
        && let Some(p) = resp.interact_pointer_pos()
    {
        *posicao = tempo_em(p.x);
        d_pos = true;
        resp.request_focus();
    }
    // Teclado.
    if resp.has_focus() {
        let (curto, longo) = cfg.passo;
        let mut delta = 0.0;
        let mut marcador = 0_i32;
        let (mut ini, mut fim, mut limpar, mut home, mut end) = (false, false, false, false, false);
        ui.input_mut(|i| {
            if i.consume_key(Modifiers::SHIFT, Key::ArrowRight) {
                delta += longo;
            } else if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                delta += curto;
            }
            if i.consume_key(Modifiers::SHIFT, Key::ArrowLeft) {
                delta -= longo;
            } else if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                delta -= curto;
            }
            if i.consume_key(Modifiers::NONE, Key::PageDown) {
                marcador = 1;
            }
            if i.consume_key(Modifiers::NONE, Key::PageUp) {
                marcador = -1;
            }
            ini = i.consume_key(Modifiers::NONE, Key::OpenBracket);
            fim = i.consume_key(Modifiers::NONE, Key::CloseBracket);
            limpar = i.consume_key(Modifiers::NONE, Key::Delete);
            home = i.consume_key(Modifiers::NONE, Key::Home);
            end = i.consume_key(Modifiers::NONE, Key::End);
        });
        if delta != 0.0 {
            *posicao = (*posicao + delta).clamp(0.0, dur);
            d_pos = true;
        }
        if home {
            *posicao = 0.0;
            d_pos = true;
        }
        if end {
            *posicao = dur;
            d_pos = true;
        }
        if marcador != 0
            && let Some(t) = marcador_vizinho(cfg.marcadores, *posicao, marcador)
        {
            *posicao = t.clamp(0.0, dur);
            d_pos = true;
        }
        if ini {
            let b = regiao.map_or(dur, |(_, b)| b.max(*posicao));
            *regiao = Some((*posicao, b));
            d_reg = true;
        }
        if fim {
            let a = regiao.map_or(0.0, |(a, _)| a.min(*posicao));
            *regiao = Some((a, *posicao));
            d_reg = true;
        }
        if limpar && regiao.is_some() {
            *regiao = None;
            d_reg = true;
        }
    }
    *posicao = posicao.clamp(0.0, dur);
    resp.widget_info(|| {
        WidgetInfo::slider(
            true,
            *posicao,
            format!("{}: {}", rotulos.scrubber, formatar_tempo(*posicao)),
        )
    });
    if ui.is_rect_visible(rect) {
        pintar_scrubber(
            ui, &e, &resp, rect, cfg, *posicao, *regiao, rotulos, &x_de, tolerancia,
        );
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let pos_ev = coalescer(
        ui,
        id.with("pos"),
        pos0,
        *posicao,
        (c_pos, d_pos, f_pos, resp.dragged()),
    )
    .map(|(antes, fase)| EventoScrubber::Posicao {
        antes,
        depois: *posicao,
        fase,
    });
    let reg_ev = coalescer(
        ui,
        id.with("reg"),
        reg0,
        *regiao,
        (c_reg, d_reg, f_reg, resp.dragged()),
    )
    .map(|(antes, fase)| EventoScrubber::Regiao {
        antes,
        depois: *regiao,
        fase,
    });
    let mut resp = resp;
    let evento = reg_ev.or(pos_ev);
    if evento.is_some() {
        resp.mark_changed();
    }
    RespostaMidia::nova(resp, evento)
}

/// O tempo do marcador anterior (`-1`) ou seguinte (`1`) à posição.
fn marcador_vizinho(ms: &[Marcador<'_>], pos: f64, sentido: i32) -> Option<f64> {
    let eps = 1e-6;
    if sentido > 0 {
        ms.iter()
            .map(|m| m.tempo)
            .filter(|t| *t > pos + eps)
            .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |x| x.min(t))))
    } else {
        ms.iter()
            .map(|m| m.tempo)
            .filter(|t| *t < pos - eps)
            .fold(None, |a: Option<f64>, t| Some(a.map_or(t, |x| x.max(t))))
    }
}

#[allow(clippy::too_many_arguments)]
fn pintar_scrubber(
    ui: &Ui,
    e: &EstiloDs,
    resp: &egui::Response,
    rect: Rect,
    cfg: &ConfigScrubber<'_>,
    posicao: f64,
    regiao: Option<(f64, f64)>,
    rotulos: &RotulosTransporte<'_>,
    x_de: &dyn Fn(f64) -> f32,
    tolerancia: f32,
) {
    let p = ui.painter_at(rect);
    let raio = e.raio(2);
    let faixa_h = e.medidas.altura_controle * 0.5;
    let trilho = Rect::from_min_max(pos2(rect.left(), rect.bottom() - faixa_h), rect.max);
    p.rect_filled(trilho, raio, e.cor("progress-track"));
    if let Some(c) = cfg.carregado {
        let r = Rect::from_min_max(
            trilho.min,
            pos2(
                x_de(c.clamp(0.0, cfg.duracao)).min(rect.right()),
                trilho.bottom(),
            ),
        );
        p.rect_filled(r, raio, e.cor("scrubber-buffer").gamma_multiply(0.5));
    }
    if let Some((a, b)) = regiao {
        let r = Rect::from_min_max(pos2(x_de(a), rect.top()), pos2(x_de(b), rect.bottom()));
        p.rect_filled(r, 0.0, e.cor("color-selection-active").gamma_multiply(0.6));
        // Alças: barras verticais (forma, não só cor), com a letra da ponta.
        let alca = Stroke::new(e.medidas.largura_foco * 1.5, e.cor("color-focus"));
        p.line_segment([r.left_top(), r.left_bottom()], alca);
        p.line_segment([r.right_top(), r.right_bottom()], alca);
        let _ = (rotulos.inicio_do_loop, rotulos.fim_do_loop, tolerancia);
    }
    // Preenchido até a posição.
    let x = x_de(posicao).clamp(rect.left(), rect.right());
    let feito = Rect::from_min_max(trilho.min, pos2(x, trilho.bottom()));
    p.rect_filled(feito, raio, e.cor("progress-fill"));
    // Marcadores: triângulo no topo e rótulo.
    let lado = e.medidas.altura_controle * 0.25;
    for (i, m) in cfg.marcadores.iter().enumerate() {
        let mx = x_de(m.tempo);
        if mx < rect.left() - lado || mx > rect.right() + lado {
            continue;
        }
        let cor = e.cor("color-text-secondary");
        p.add(Shape::convex_polygon(
            vec![
                pos2(mx - lado / 2.0, rect.top()),
                pos2(mx + lado / 2.0, rect.top()),
                pos2(mx, rect.top() + lado),
            ],
            cor,
            Stroke::NONE,
        ));
        let fim = cfg
            .marcadores
            .get(i + 1)
            .map_or(rect.right(), |n| x_de(n.tempo));
        let area = Rect::from_min_max(
            pos2(mx + lado, rect.top()),
            pos2(fim.min(rect.right()) - 2.0, rect.top() + lado * 2.0),
        );
        if area.width() > 4.0 {
            p.with_clip_rect(area).text(
                pos2(mx + lado, rect.top()),
                egui::Align2::LEFT_TOP,
                m.rotulo,
                e.fonte_auxiliar(),
                cor,
            );
        }
    }
    // Cursor de reprodução: linha e cabeça.
    let cor = e.cor("color-action-primary-bg");
    p.line_segment(
        [pos2(x, rect.top()), pos2(x, rect.bottom())],
        Stroke::new(e.medidas.largura_foco, cor),
    );
    p.circle_filled(
        pos2(x, trilho.center().y),
        e.medidas.altura_controle * 0.22,
        cor,
    );
    p.circle_stroke(
        pos2(x, trilho.center().y),
        e.medidas.altura_controle * 0.22,
        Stroke::new(e.medidas.borda, e.cor("color-surface-1")),
    );
    ui.painter().rect_stroke(
        rect,
        raio,
        Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
        egui::StrokeKind::Inside,
    );
    if resp.has_focus() {
        foco_em(ui, e, rect, raio);
    }
    let _ = (Align::Min, Layout::left_to_right(Align::Min));
}
