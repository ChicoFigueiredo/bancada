//! Campo de data (`dd/mm/aaaa`) e de hora (`hh:mm`): texto com máscara, validação de calendário
//! e, na data, um calendário em popover navegável pelo teclado.

use super::{CHEVRON_PARA_BAIXO, Campo, Leitura, Opcoes, botao_interno, largura_do_botao};
use crate::componentes::estilo::EstiloDs;
use egui::{
    Align2, EventFilter, Frame, Id, Key, Margin, Modifiers, Popup, PopupCloseBehavior, Rect,
    RectAlign, Response, Sense, Stroke, StrokeKind, Ui, WidgetInfo, WidgetType, pos2, vec2,
};
use std::fmt;

/// Uma data do calendário gregoriano, sempre válida quando criada por [`Data::nova`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Data {
    /// Ano (1 a 9999).
    pub ano: u16,
    /// Mês (1 a 12).
    pub mes: u8,
    /// Dia (1 a 31, conforme o mês).
    pub dia: u8,
}

impl Data {
    /// A data, se existir no calendário (rejeita 31/04, 29/02 de ano comum, ano 0).
    ///
    /// ```
    /// # use bancada_casca::componentes::entrada::Data;
    /// assert!(Data::nova(2024, 2, 29).is_some());
    /// assert!(Data::nova(2023, 2, 29).is_none());
    /// ```
    #[must_use]
    pub fn nova(ano: u16, mes: u8, dia: u8) -> Option<Self> {
        ((1..=9999).contains(&ano)
            && (1..=12).contains(&mes)
            && dia >= 1
            && dia <= Self::dias_no_mes(ano, mes))
        .then_some(Self { ano, mes, dia })
    }

    /// Ano bissexto?
    #[must_use]
    pub const fn bissexto(ano: u16) -> bool {
        (ano.is_multiple_of(4) && !ano.is_multiple_of(100)) || ano.is_multiple_of(400)
    }

    /// Dias do mês (0 se o mês for inválido).
    #[must_use]
    pub const fn dias_no_mes(ano: u16, mes: u8) -> u8 {
        match mes {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 => {
                if Self::bissexto(ano) {
                    29
                } else {
                    28
                }
            }
            _ => 0,
        }
    }

    /// Lê `dd/mm/aaaa` (dois, dois e quatro dígitos). Rejeita datas que não existem.
    ///
    /// ```
    /// # use bancada_casca::componentes::entrada::Data;
    /// assert_eq!(Data::ler("05/03/2024"), Some(Data { ano: 2024, mes: 3, dia: 5 }));
    /// assert_eq!(Data::ler("31/04/2024"), None);
    /// ```
    #[must_use]
    pub fn ler(texto: &str) -> Option<Self> {
        let mut p = texto.trim().split('/');
        let (d, m, a) = (p.next()?, p.next()?, p.next()?);
        if p.next().is_some() || d.len() != 2 || m.len() != 2 || a.len() != 4 {
            return None;
        }
        Self::nova(a.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    }

    /// Dias desde 01/01/1970 (negativo antes), pelo algoritmo civil de Howard Hinnant.
    #[must_use]
    pub fn dias_desde_1970(self) -> i64 {
        let a = i64::from(self.ano) - i64::from(self.mes <= 2);
        let era = a.div_euclid(400);
        let yoe = a.rem_euclid(400);
        let mp = (i64::from(self.mes) + 9) % 12;
        let doy = (153 * mp + 2) / 5 + i64::from(self.dia) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        era * 146_097 + doe - 719_468
    }

    /// A data `dias` dias depois de 01/01/1970 (inverso de [`Data::dias_desde_1970`]); `None` fora
    /// de 1 a 9999.
    #[must_use]
    pub fn de_dias(dias: i64) -> Option<Self> {
        let z = dias + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let dia = doy - (153 * mp + 2) / 5 + 1;
        let mes = if mp < 10 { mp + 3 } else { mp - 9 };
        let ano = yoe + era * 400 + i64::from(mes <= 2);
        Self::nova(
            u16::try_from(ano).ok()?,
            u8::try_from(mes).ok()?,
            u8::try_from(dia).ok()?,
        )
    }

    /// Soma `dias` (pode ser negativo); `None` se sair do intervalo de anos.
    #[must_use]
    pub fn somar_dias(self, dias: i64) -> Option<Self> {
        Self::de_dias(self.dias_desde_1970() + dias)
    }

    /// Dia da semana: 0 = domingo … 6 = sábado.
    #[must_use]
    pub fn dia_da_semana(self) -> u8 {
        // 01/01/1970 foi quinta-feira (4).
        u8::try_from((self.dias_desde_1970() + 4).rem_euclid(7)).unwrap_or(0)
    }

    /// Mesmo dia `n` meses depois (negativo = antes), ajustando o dia ao fim do mês se preciso.
    #[must_use]
    pub fn somar_meses(self, n: i32) -> Option<Self> {
        let total = i32::from(self.ano) * 12 + i32::from(self.mes) - 1 + n;
        let ano = u16::try_from(total.div_euclid(12)).ok()?;
        let mes = u8::try_from(total.rem_euclid(12) + 1).ok()?;
        Self::nova(ano, mes, self.dia.min(Self::dias_no_mes(ano, mes)))
    }

    /// A data de hoje (UTC) pelo relógio do sistema; `None` no web, onde o app informa a data
    /// com [`Campo::hoje`].
    #[must_use]
    pub fn hoje() -> Option<Self> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let s = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .ok()?
                .as_secs();
            Self::de_dias(i64::try_from(s / 86_400).ok()?)
        }
        #[cfg(target_arch = "wasm32")]
        {
            None
        }
    }
}

impl fmt::Display for Data {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}/{:02}/{:04}", self.dia, self.mes, self.ano)
    }
}

/// Hora do dia (`hh:mm`), sempre válida quando criada por [`Hora::nova`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hora {
    /// Hora (0 a 23).
    pub hora: u8,
    /// Minuto (0 a 59).
    pub minuto: u8,
}

impl Hora {
    /// A hora, se existir.
    #[must_use]
    pub fn nova(hora: u8, minuto: u8) -> Option<Self> {
        (hora < 24 && minuto < 60).then_some(Self { hora, minuto })
    }

    /// Lê `hh:mm`.
    ///
    /// ```
    /// # use bancada_casca::componentes::entrada::Hora;
    /// assert_eq!(Hora::ler("09:30"), Hora::nova(9, 30));
    /// assert_eq!(Hora::ler("24:00"), None);
    /// ```
    #[must_use]
    pub fn ler(texto: &str) -> Option<Self> {
        let (h, m) = texto.trim().split_once(':')?;
        if h.len() != 2 || m.len() != 2 {
            return None;
        }
        Self::nova(h.parse().ok()?, m.parse().ok()?)
    }

    /// Minutos desde 00:00.
    #[must_use]
    pub fn minutos(self) -> i32 {
        i32::from(self.hora) * 60 + i32::from(self.minuto)
    }

    /// Soma `minutos` (pode ser negativo), dando a volta em 24 h.
    #[must_use]
    pub fn somar_minutos(self, minutos: i32) -> Self {
        let t = (self.minutos() + minutos).rem_euclid(24 * 60);
        Self {
            hora: u8::try_from(t / 60).unwrap_or(0),
            minuto: u8::try_from(t % 60).unwrap_or(0),
        }
    }
}

impl fmt::Display for Hora {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hora, self.minuto)
    }
}

/// Textos do calendário (o padrão é pt-BR).
#[derive(Debug, Clone)]
pub struct TextosDeCalendario<'a> {
    /// Nomes dos meses, janeiro a dezembro.
    pub meses: [&'a str; 12],
    /// Dias da semana abreviados, domingo a sábado.
    pub dias: [&'a str; 7],
    /// Botão de mês anterior (nome acessível).
    pub mes_anterior: &'a str,
    /// Botão de mês seguinte (nome acessível).
    pub mes_seguinte: &'a str,
}

impl Default for TextosDeCalendario<'_> {
    fn default() -> Self {
        Self {
            meses: [
                "Janeiro",
                "Fevereiro",
                "Março",
                "Abril",
                "Maio",
                "Junho",
                "Julho",
                "Agosto",
                "Setembro",
                "Outubro",
                "Novembro",
                "Dezembro",
            ],
            dias: ["D", "S", "T", "Q", "Q", "S", "S"],
            mes_anterior: "Mês anterior",
            mes_seguinte: "Próximo mês",
        }
    }
}

const MASCARA_DATA: &str = "##/##/####";
const MASCARA_HORA: &str = "##:##";

/// Campo de data sem rótulo (veja [`Campo::data`]).
pub fn campo_data(ui: &mut Ui, valor: &mut Option<Data>) -> Response {
    Campo::novo("").data(ui, valor)
}

/// Campo de hora sem rótulo (veja [`Campo::hora`]).
pub fn campo_hora(ui: &mut Ui, valor: &mut Option<Hora>) -> Response {
    Campo::novo("").hora(ui, valor)
}

impl Campo<'_> {
    /// Campo de data `dd/mm/aaaa` com calendário. Vazio é `None` (zerar); texto que não é data
    /// existente fica como rascunho com erro. `↓` ou o botão abrem o calendário.
    pub fn data(&self, ui: &mut Ui, valor: &mut Option<Data>) -> Response {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = self.id_base(ui);
        let fmt = |v: &Option<Data>| v.map(|d| d.to_string()).unwrap_or_default();
        let ler = |s: &str| {
            if s.is_empty() {
                Leitura::Valido(None)
            } else if s.chars().count() < MASCARA_DATA.len() {
                Leitura::Pendente
            } else {
                Data::ler(s).map_or(Leitura::Invalido, |d| Leitura::Valido(Some(d)))
            }
        };
        let hoje = self.hoje.or_else(Data::hoje);
        let textos = &self.textos;
        let mut extras = |ui: &mut Ui, e: &EstiloDs, v: &Option<Data>| -> Option<Option<Data>> {
            calendario_do_campo(ui, e, id, *v, hoje, textos)
        };
        let reservado = if self.somente_leitura {
            0.0
        } else {
            largura_do_botao(ui, &e, CHEVRON_PARA_BAIXO) + e.medidas.vao
        };
        self.editar_validado(
            ui,
            valor,
            &fmt,
            &ler,
            Opcoes {
                mascara: Some(MASCARA_DATA),
                direita: false,
                reservado,
                teclas: None,
                extras: Some(&mut extras),
            },
        )
    }

    /// Campo de hora `hh:mm`. `↑`/`↓` somam e subtraem um minuto (`Shift`: quinze).
    pub fn hora(&self, ui: &mut Ui, valor: &mut Option<Hora>) -> Response {
        let fmt = |v: &Option<Hora>| v.map(|h| h.to_string()).unwrap_or_default();
        let ler = |s: &str| {
            if s.is_empty() {
                Leitura::Valido(None)
            } else if s.chars().count() < MASCARA_HORA.len() {
                Leitura::Pendente
            } else {
                Hora::ler(s).map_or(Leitura::Invalido, |h| Leitura::Valido(Some(h)))
            }
        };
        let teclas = |ui: &mut Ui, v: &Option<Hora>| -> Option<Option<Hora>> {
            let base = v.unwrap_or(Hora { hora: 0, minuto: 0 });
            let delta = ui.input_mut(|i| {
                if i.consume_key(Modifiers::SHIFT, Key::ArrowUp) {
                    15
                } else if i.consume_key(Modifiers::SHIFT, Key::ArrowDown) {
                    -15
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    1
                } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    -1
                } else {
                    0
                }
            });
            (delta != 0).then(|| Some(base.somar_minutos(delta)))
        };
        self.editar_validado(
            ui,
            valor,
            &fmt,
            &ler,
            Opcoes {
                mascara: Some(MASCARA_HORA),
                direita: false,
                reservado: 0.0,
                teclas: Some(&teclas),
                extras: None,
            },
        )
    }
}

/// O botão do calendário e o popover. Devolve a data escolhida.
fn calendario_do_campo(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    atual: Option<Data>,
    hoje: Option<Data>,
    textos: &super::TextosDoCampo<'_>,
) -> Option<Option<Data>> {
    let botao = botao_interno(
        ui,
        e,
        id.with("cal"),
        CHEVRON_PARA_BAIXO,
        textos.abrir_calendario,
        true,
    );
    let id_pop = id.with("popup");
    let id_est = id.with("cal-ativo");
    let quadro = Frame::new()
        .fill(e.cor("color-popup"))
        .stroke(e.borda())
        .corner_radius(e.raio(3))
        .inner_margin(Margin::same(super::margem(e.medidas.inset / 2.0)))
        .shadow(e.sombra_popup());
    let mut escolhida = None;
    let aberto = Popup::is_id_open(ui.ctx(), id_pop);
    let r = Popup::from_toggle_button_response(&botao)
        .id(id_pop)
        .align(RectAlign::BOTTOM_END)
        .align_alternatives(&[RectAlign::TOP_END, RectAlign::BOTTOM_START])
        .gap(e.medidas.vao)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .frame(quadro)
        .show(|ui| {
            let ativo: Data = ui
                .data(|d| d.get_temp(id_est))
                .or(atual)
                .or(hoje)
                .or(Data::nova(2000, 1, 1))
                .unwrap_or(Data {
                    ano: 2000,
                    mes: 1,
                    dia: 1,
                });
            let (novo_ativo, escolha) = grade(ui, e, id, ativo, atual, hoje, textos, !aberto);
            ui.data_mut(|d| d.insert_temp(id_est, novo_ativo));
            escolha
        });
    if let Some(Some(d)) = r.map(|r| r.inner) {
        escolhida = Some(Some(d));
        Popup::close_id(ui.ctx(), id_pop);
    }
    if !Popup::is_id_open(ui.ctx(), id_pop) {
        ui.data_mut(|d| d.remove::<Data>(id_est));
    }
    escolhida
}

/// A grade do calendário: cabeçalho de mês, dias da semana e dias. Uma só área focável, com as
/// setas movendo o dia ativo. Devolve o dia ativo e a data confirmada (clique ou Enter/Espaço).
#[allow(clippy::too_many_arguments)]
fn grade(
    ui: &mut Ui,
    e: &EstiloDs,
    id: Id,
    mut ativo: Data,
    atual: Option<Data>,
    hoje: Option<Data>,
    textos: &super::TextosDoCampo<'_>,
    recem_aberto: bool,
) -> (Data, Option<Data>) {
    let cal = &textos.calendario;
    let lado = e.medidas.altura_controle;
    let cabeca = lado * 0.9;
    ui.spacing_mut().item_spacing = vec2(e.medidas.vao / 2.0, e.medidas.vao / 2.0);
    ui.horizontal(|ui| {
        let ant = botao_cab(ui, e, id.with("ant"), "‹", cal.mes_anterior, cabeca);
        let titulo = format!("{} {}", cal.meses[usize::from(ativo.mes - 1)], ativo.ano);
        let (rect, _) = ui.allocate_exact_size(vec2(lado * 5.0, cabeca), Sense::hover());
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            titulo,
            e.fonte_corpo(),
            e.cor("color-text-primary"),
        );
        let seg = botao_cab(ui, e, id.with("seg"), "›", cal.mes_seguinte, cabeca);
        if ant.clicked() {
            ativo = ativo.somar_meses(-1).unwrap_or(ativo);
        }
        if seg.clicked() {
            ativo = ativo.somar_meses(1).unwrap_or(ativo);
        }
    });
    let tamanho = vec2(lado * 7.0, lado * 7.0);
    let (rect, resp) = ui.allocate_exact_size(tamanho, Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, textos.abrir_calendario));
    if recem_aberto {
        resp.request_focus();
    }
    let mut escolha = None;
    if resp.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                resp.id,
                EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    tab: false,
                    escape: false,
                },
            );
        });
        let passo = ui.input_mut(|i| {
            let mut p: Option<(i64, i32)> = None;
            if i.consume_key(Modifiers::NONE, Key::ArrowLeft) {
                p = Some((-1, 0));
            } else if i.consume_key(Modifiers::NONE, Key::ArrowRight) {
                p = Some((1, 0));
            } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                p = Some((-7, 0));
            } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                p = Some((7, 0));
            } else if i.consume_key(Modifiers::SHIFT, Key::PageUp) {
                p = Some((0, -12));
            } else if i.consume_key(Modifiers::SHIFT, Key::PageDown) {
                p = Some((0, 12));
            } else if i.consume_key(Modifiers::NONE, Key::PageUp) {
                p = Some((0, -1));
            } else if i.consume_key(Modifiers::NONE, Key::PageDown) {
                p = Some((0, 1));
            }
            p
        });
        if let Some((dias, meses)) = passo {
            let novo = if meses == 0 {
                ativo.somar_dias(dias)
            } else {
                ativo.somar_meses(meses)
            };
            ativo = novo.unwrap_or(ativo);
        }
        let (inicio, fim) = (
            Data { dia: 1, ..ativo },
            Data {
                dia: Data::dias_no_mes(ativo.ano, ativo.mes),
                ..ativo
            },
        );
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Home)) {
            ativo = inicio;
        }
        if ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::End)) {
            ativo = fim;
        }
    }
    let primeiro = Data { dia: 1, ..ativo }.dia_da_semana();
    let celula = |dia: u8| -> Rect {
        let idx = usize::from(primeiro) + usize::from(dia) - 1;
        let (lin, col) = (idx / 7 + 1, idx % 7);
        Rect::from_min_size(
            pos2(
                rect.left() + col as f32 * lado,
                rect.top() + lin as f32 * lado,
            ),
            vec2(lado, lado),
        )
    };
    let sob_o_ponteiro = resp.hover_pos().and_then(|p| {
        (1..=Data::dias_no_mes(ativo.ano, ativo.mes)).find(|d| celula(*d).contains(p))
    });
    if resp.clicked() {
        let dia = resp.interact_pointer_pos().map_or(Some(ativo.dia), |p| {
            (1..=Data::dias_no_mes(ativo.ano, ativo.mes)).find(|d| celula(*d).contains(p))
        });
        if let Some(d) = dia {
            let escolhida = Data { dia: d, ..ativo };
            ativo = escolhida;
            escolha = Some(escolhida);
        }
    }
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        for (i, nome) in cal.dias.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(rect.left() + i as f32 * lado, rect.top()),
                vec2(lado, lado),
            );
            p.text(
                r.center(),
                Align2::CENTER_CENTER,
                nome,
                e.fonte_auxiliar(),
                e.cor("field-help"),
            );
        }
        for dia in 1..=Data::dias_no_mes(ativo.ano, ativo.mes) {
            let c = celula(dia);
            let data = Data { dia, ..ativo };
            let escolhido = atual == Some(data);
            let miolo = c.shrink(e.medidas.borda * 2.0);
            let mut cor_texto = e.cor("color-text-primary");
            if escolhido {
                p.rect_filled(miolo, e.raio(2), e.cor("check-on-bg"));
                cor_texto = e.cor("check-on-fg");
            } else if sob_o_ponteiro == Some(dia) {
                p.rect_filled(miolo, e.raio(2), e.cor("button-quiet-hover"));
            }
            if hoje == Some(data) {
                p.rect_stroke(
                    miolo,
                    e.raio(2),
                    Stroke::new(e.medidas.borda, e.cor("color-border-functional")),
                    StrokeKind::Inside,
                );
            }
            if resp.has_focus() && ativo.dia == dia {
                p.rect_stroke(
                    miolo.expand(e.medidas.borda),
                    e.raio(2),
                    e.anel_de_foco(),
                    StrokeKind::Middle,
                );
            }
            p.text(
                c.center(),
                Align2::CENTER_CENTER,
                dia.to_string(),
                e.fonte_corpo(),
                cor_texto,
            );
        }
    }
    (ativo, escolha)
}

/// Botão quadrado do cabeçalho do calendário.
fn botao_cab(ui: &mut Ui, e: &EstiloDs, id: Id, texto: &str, dica: &str, lado: f32) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(lado, lado), Sense::hover());
    let r = ui.interact(rect, id, Sense::click());
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, dica));
    if r.hovered() {
        ui.painter()
            .rect_filled(rect, e.raio(1), e.cor("button-quiet-hover"));
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        texto,
        e.fonte_corpo(),
        e.cor("button-fg"),
    );
    e.desenhar_foco(ui, &r, e.raio(1));
    r.on_hover_text(dica)
}
