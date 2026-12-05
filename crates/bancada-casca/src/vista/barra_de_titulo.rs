//! A barra de título própria: ícone do app (que abre o menu de sistema), a Barra de Acesso
//! Rápido, título e documento com o indicador de modificação, e os controles separáveis de
//! minimizar, maximizar/restaurar e fechar. O modelo (moldura, capacidades, ações disponíveis,
//! fluxo de fechamento) fica em [`crate::janela`]; aqui só se desenha e se enviam
//! `ViewportCommand`s.
//!
//! * Arraste: `StartDrag` ao arrastar o **fundo** da barra; botões, abas e busca ficam por cima
//!   do fundo no hit-test do egui e não iniciam o arraste. Duplo clique no fundo alterna
//!   maximizar e restaurar.
//! * Redimensionar: sem decoração, as bordas da janela mandam `BeginResize`.
//! * Fechar: todo `close_requested` (botão, Alt+F4, menu) passa por [`AppCasca::pode_fechar`].
//! * Moldura nativa: o sistema cuida da moldura; fica a Barra de Acesso Rápido e o título.

use super::{TamanhoBotao, botao_acao, medir_icone};
use crate::app::AppCasca;
use crate::casca::{Casca, Quadro, ids};
use crate::componentes::estilo::EstiloDs;
use crate::janela::{
    AcaoDeJanela, AparenciaDaBarra, Borda, CapacidadesDaJanela, ControleDeJanela, Decisao,
    EstadoDaJanela, LadoDosControles, Moldura, RumoDoFechamento, acao_do_duplo_clique,
    aparencia_da_barra, borda_em, em_zona_protegida, itens_do_menu_de_sistema, ordem_dos_controles,
    proteger_do_arraste, virar_zonas_do_quadro,
};
use crate::pedidos;
use crate::ribbon::NivelKeyTip;
use crate::tema::Paleta;
use egui::{
    Align, Color32, CornerRadius, Frame, Id, Key, Layout, Margin, Modifiers, Rect, Sense, Stroke,
    Ui, UiBuilder, ViewportCommand, WidgetInfo, WidgetType, pos2, vec2,
};
use std::sync::Arc;

/// Largura de cada controle de janela.
const LARGURA_CONTROLE: f32 = 46.0;
/// Largura da área de cada círculo (fechar, minimizar, zoom) na moldura do macOS.
const LARGURA_CIRCULO: f32 = 22.0;
/// Respiro antes do primeiro círculo.
const RESPIRO_DOS_CIRCULOS: f32 = 8.0;
/// Diâmetro do círculo.
const DIAMETRO_DO_CIRCULO: f32 = 13.0;
/// Faixa da borda que redimensiona a janela sem decoração.
const MARGEM_DA_BORDA: f32 = 5.0;

/// Desenha a barra de título e, por cima, o menu de sistema e o diálogo de fechamento; trata o
/// pedido de fechar e as bordas de redimensionamento.
pub(crate) fn desenhar<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui, q: &Quadro) {
    let ctx = ui.ctx().clone();
    let tema = Arc::clone(&casca.estado.tema);
    let p = tema.paleta;
    let aparencia = aparencia_da_barra(&ctx);
    let moldura = casca.estado.janela.moldura;
    let caps = casca.estado.janela.capacidades().clone();
    let mut estado = EstadoDaJanela::do_contexto(&ctx);
    estado.tela_cheia |= casca.estado.tela_cheia;
    let controles = caps.desenha_controles(moldura);
    let circulos = caps.controles_em_circulos();

    atender_pedido_de_fechar(casca, &ctx);
    virar_zonas_do_quadro(&ctx);
    if controles {
        bordas_de_redimensionar(&ctx, &caps, moldura, &estado);
        if ctx.input_mut(|i| i.consume_key(Modifiers::ALT, Key::Space)) {
            let aberto = &mut casca.estado.janela.menu_de_sistema_aberto;
            *aberto = !*aberto;
            casca.estado.janela.foco_pendente = *aberto;
        }
    }

    let mut pontos = Vec::new();
    let mut ancora_do_menu: Option<Rect> = None;
    egui::Panel::top("casca.titulo")
        .exact_size(aparencia.altura)
        .frame(Frame::new().fill(p.superficie_0).inner_margin(Margin::ZERO))
        .show(ui, |ui| {
            let rect = ui.max_rect();
            ui.painter().hline(
                rect.x_range(),
                rect.bottom() - 0.5,
                Stroke::new(1.0, p.borda),
            );
            // O fundo vem primeiro: tudo que se desenha depois fica por cima dele no hit-test.
            let sentido = if controles {
                Sense::click_and_drag()
            } else {
                Sense::hover()
            };
            let fundo = ui.interact(rect, Id::new("casca.titulo.fundo"), sentido);
            if controles {
                // O fundo sente arraste e os botões só clique: o arraste de um botão vazaria para
                // o fundo. Quem apertou dentro de uma zona protegida não arrasta a janela.
                let apertou_em_widget = ui
                    .ctx()
                    .input(|i| i.pointer.press_origin())
                    .is_some_and(|o| em_zona_protegida(ui.ctx(), o));
                if fundo.drag_started_by(egui::PointerButton::Primary)
                    && caps.arraste_nativo
                    && !apertou_em_widget
                {
                    ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
                }
                if fundo.double_clicked()
                    && let Some(acao) = acao_do_duplo_clique(&estado)
                {
                    aplicar(ui.ctx(), acao, &estado);
                }
                if fundo.secondary_clicked() {
                    casca.estado.janela.menu_de_sistema_aberto = true;
                    casca.estado.janela.foco_pendente = true;
                }
            }

            let largura_controles = match (controles, circulos) {
                (false, _) => 0.0,
                (true, true) => RESPIRO_DOS_CIRCULOS + LARGURA_CIRCULO * 3.0,
                (true, false) => LARGURA_CONTROLE * 3.0,
            };
            let (area_controles, resto) = match aparencia.lado {
                LadoDosControles::Fim => (
                    Rect::from_min_max(
                        pos2(rect.right() - largura_controles, rect.top()),
                        rect.max,
                    ),
                    Rect::from_min_max(
                        rect.min,
                        pos2(rect.right() - largura_controles, rect.bottom()),
                    ),
                ),
                LadoDosControles::Inicio => (
                    Rect::from_min_max(
                        rect.min,
                        pos2(rect.left() + largura_controles, rect.bottom()),
                    ),
                    Rect::from_min_max(pos2(rect.left() + largura_controles, rect.top()), rect.max),
                ),
            };
            if controles {
                desenhar_controles(ui, area_controles, &aparencia, circulos, &estado, &p, casca);
            }
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(resto)
                    .layout(Layout::left_to_right(Align::Center)),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    ui.add_space(6.0);
                    if controles {
                        ancora_do_menu = Some(icone_do_app(ui, &aparencia, &estado, &p, casca));
                    }
                    for (i, id) in q.acesso_rapido.iter().enumerate() {
                        if let Some(acao) = q.acoes.get(id) {
                            let r = botao_acao(
                                ui,
                                acao,
                                TamanhoBotao::Icone,
                                &casca.estado.icones,
                                &p,
                                &tema.medidas,
                            );
                            proteger_do_arraste(ui.ctx(), r.rect);
                            if i < 9 {
                                pontos.push(((i + 1).to_string(), r.rect));
                            }
                        }
                    }
                    ui.add_space(10.0);
                    titulo_e_documento(ui, casca, &estado, &p);
                },
            );
        });
    if casca.estado.keytips.nivel() == &NivelKeyTip::Guias {
        casca.estado.pontos_keytip.extend(pontos);
    }
    if controles && casca.estado.janela.menu_de_sistema_aberto {
        menu_de_sistema(casca, &ctx, ancora_do_menu, &estado, &caps, &p);
    }
    dialogo_de_fechamento(casca, &ctx);
}

/// Aplica uma ação de janela: comandos do host, ou o pedido da Ação de tela cheia da casca.
fn aplicar(ctx: &egui::Context, acao: AcaoDeJanela, _estado: &EstadoDaJanela) {
    match acao {
        AcaoDeJanela::TelaCheia | AcaoDeJanela::SairDaTelaCheia => {
            pedidos::executar(ctx, ids::TELA_CHEIA);
        }
        outra => {
            if let Some(comando) = outra.comando() {
                ctx.send_viewport_cmd(comando);
            }
        }
    }
}

/// O texto Fluent da ação de janela.
fn nome_da_acao<A: AppCasca>(casca: &Casca<A>, acao: AcaoDeJanela) -> String {
    casca.estado.textos.t(acao.chave_do_nome())
}

/// O texto do botão que alterna maximizar/restaurar conforme o estado real.
fn acao_do_botao_maximizar(estado: &EstadoDaJanela) -> AcaoDeJanela {
    if estado.maximizada {
        AcaoDeJanela::Restaurar
    } else {
        AcaoDeJanela::Maximizar
    }
}

fn desenhar_controles<A: AppCasca>(
    ui: &mut Ui,
    area: Rect,
    aparencia: &AparenciaDaBarra,
    circulos: bool,
    estado: &EstadoDaJanela,
    p: &Paleta,
    casca: &Casca<A>,
) {
    let ordem = ordem_dos_controles(aparencia.lado);
    // Nos círculos o glifo aparece em todos de uma vez quando o ponteiro está no grupo.
    let largura = if circulos {
        LARGURA_CIRCULO
    } else {
        LARGURA_CONTROLE
    };
    let inicio = area.left() + if circulos { RESPIRO_DOS_CIRCULOS } else { 0.0 };
    let grupo = Rect::from_min_size(pos2(inicio, area.top()), vec2(largura * 3.0, area.height()));
    let sobre_o_grupo = circulos && ui.rect_contains_pointer(grupo);
    for (i, controle) in ordem.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(inicio + largura * i as f32, area.top()),
            vec2(largura, area.height()),
        );
        let acao = match controle {
            ControleDeJanela::Minimizar => AcaoDeJanela::Minimizar,
            ControleDeJanela::Maximizar => acao_do_botao_maximizar(estado),
            ControleDeJanela::Fechar => AcaoDeJanela::Fechar,
        };
        let habilitado = match controle {
            ControleDeJanela::Maximizar => acao_do_duplo_clique(estado).is_some(),
            _ => true,
        };
        let nome = nome_da_acao(casca, acao);
        if circulos {
            circulo_de_janela(ui, rect, acao, &nome, habilitado, sobre_o_grupo, estado, p);
        } else {
            botao_de_janela(ui, rect, acao, &nome, habilitado, estado, p, casca);
        }
    }
}

/// Um dos três círculos da moldura do macOS: fechar (`color-danger`), minimizar
/// (`color-warning`) e zoom (`color-success`). O glifo só aparece com o ponteiro no grupo (ou com
/// o foco no controle); janela inativa e controle desabilitado ficam neutros.
#[allow(clippy::too_many_arguments)]
fn circulo_de_janela(
    ui: &mut Ui,
    rect: Rect,
    acao: AcaoDeJanela,
    nome: &str,
    habilitado: bool,
    glifo_visivel: bool,
    estado: &EstadoDaJanela,
    p: &Paleta,
) {
    let id = Id::new(("casca.janela.controle", acao.icone()));
    let sentido = if habilitado {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sentido);
    proteger_do_arraste(ui.ctx(), rect);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, habilitado, nome));
    let e = EstiloDs::do_contexto(ui.ctx());
    let (token, reserva) = match acao {
        AcaoDeJanela::Fechar => ("color-danger", p.perigo),
        AcaoDeJanela::Minimizar => ("color-warning", p.aviso),
        _ => ("color-success", p.sucesso),
    };
    let colorido = habilitado && (estado.ativa || glifo_visivel || resp.has_focus());
    let mut fundo = if colorido {
        e.tentar_cor(token).unwrap_or(reserva)
    } else {
        p.superficie_4
    };
    if habilitado && resp.is_pointer_button_down_on() {
        fundo = fundo.lerp_to_gamma(p.tinta, 0.25);
    }
    let centro = rect.center();
    let raio = DIAMETRO_DO_CIRCULO / 2.0;
    let painter = ui.painter();
    painter.circle(
        centro,
        raio,
        fundo,
        Stroke::new(1.0, fundo.lerp_to_gamma(p.tinta, 0.3)),
    );
    if resp.has_focus() {
        painter.circle_stroke(centro, raio + 2.5, Stroke::new(2.0, p.anel_de_foco));
    }
    if habilitado && (glifo_visivel || resp.has_focus()) {
        let cor = legivel_sobre(fundo, p);
        let lado = DIAMETRO_DO_CIRCULO * 0.5;
        let area = Rect::from_center_size(centro, vec2(lado, lado));
        match acao {
            AcaoDeJanela::Fechar | AcaoDeJanela::Mover => {
                super::glifos::Glifo::Fechar.pintar(painter, area.expand(1.5), cor);
            }
            AcaoDeJanela::Minimizar => {
                painter.hline(area.x_range(), centro.y, Stroke::new(1.4, cor));
            }
            AcaoDeJanela::Restaurar | AcaoDeJanela::SairDaTelaCheia => {
                painter.rect_stroke(
                    area.shrink(0.5),
                    CornerRadius::ZERO,
                    Stroke::new(1.2, cor),
                    egui::StrokeKind::Inside,
                );
            }
            AcaoDeJanela::Maximizar | AcaoDeJanela::TelaCheia => {
                super::glifos::Glifo::Mais.pintar(painter, area.expand(1.5), cor);
            }
        }
    }
    if habilitado && resp.clicked() {
        aplicar(ui.ctx(), acao, estado);
    }
    resp.on_hover_text(nome);
}

#[allow(clippy::too_many_arguments)]
fn botao_de_janela<A: AppCasca>(
    ui: &mut Ui,
    rect: Rect,
    acao: AcaoDeJanela,
    nome: &str,
    habilitado: bool,
    estado: &EstadoDaJanela,
    p: &Paleta,
    casca: &Casca<A>,
) {
    let id = Id::new(("casca.janela.controle", acao.icone()));
    let sentido = if habilitado {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sentido);
    proteger_do_arraste(ui.ctx(), rect);
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, habilitado, nome));
    let fechar = acao == AcaoDeJanela::Fechar;
    let (fundo, cor_do_icone) = if !habilitado {
        (None, p.tinta_desabilitada)
    } else if resp.is_pointer_button_down_on() {
        if fechar {
            (Some(p.perigo), legivel_sobre(p.perigo, p))
        } else {
            (Some(p.superficie_4), p.tinta)
        }
    } else if resp.hovered() || resp.has_focus() {
        if fechar {
            (Some(p.perigo), legivel_sobre(p.perigo, p))
        } else {
            (Some(p.superficie_3), p.tinta)
        }
    } else if estado.ativa {
        (None, p.tinta)
    } else {
        (None, p.tinta_suave)
    };
    if let Some(fundo) = fundo {
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fundo);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(2.0),
            CornerRadius::same(2),
            Stroke::new(2.0, p.anel_de_foco),
            egui::StrokeKind::Inside,
        );
    }
    pintar_icone_de_janela(ui, rect.center(), acao, cor_do_icone, casca);
    if habilitado && resp.clicked() {
        aplicar(ui.ctx(), acao, estado);
    }
    resp.on_hover_text(nome);
}

/// A cor de texto mais legível (maior contraste) sobre `fundo`, entre `sobre_destaque` e `tinta`.
fn legivel_sobre(fundo: Color32, p: &Paleta) -> Color32 {
    let a = contraste(fundo, p.sobre_destaque);
    let b = contraste(fundo, p.tinta);
    if a >= b { p.sobre_destaque } else { p.tinta }
}

fn luminancia(c: Color32) -> f32 {
    let canal = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.039_28 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * canal(c.r()) + 0.7152 * canal(c.g()) + 0.0722 * canal(c.b())
}

fn contraste(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminancia(a), luminancia(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// O ícone do catálogo (família do app ou conjunto-base); sem glifo, um desenho vetorial.
fn pintar_icone_de_janela<A: AppCasca>(
    ui: &Ui,
    centro: egui::Pos2,
    acao: AcaoDeJanela,
    cor: Color32,
    casca: &Casca<A>,
) {
    let painter = ui.painter();
    if let Some(icone) = medir_icone(painter, &casca.estado.icones, acao.icone(), 16.0, cor) {
        icone.pintar(painter, centro, cor);
        return;
    }
    let traco = Stroke::new(1.3, cor);
    let r = Rect::from_center_size(centro, vec2(10.0, 10.0));
    match acao {
        AcaoDeJanela::Minimizar => {
            painter.hline(r.x_range(), r.bottom() - 1.0, traco);
        }
        AcaoDeJanela::Maximizar | AcaoDeJanela::TelaCheia => {
            painter.rect_stroke(r, CornerRadius::ZERO, traco, egui::StrokeKind::Inside);
        }
        AcaoDeJanela::Restaurar | AcaoDeJanela::SairDaTelaCheia => {
            let (a, b) = (r.shrink2(vec2(0.0, 0.0)), r.translate(vec2(2.0, -2.0)));
            painter.rect_stroke(
                Rect::from_min_max(a.min + vec2(0.0, 2.0), a.max - vec2(2.0, 0.0)),
                CornerRadius::ZERO,
                traco,
                egui::StrokeKind::Inside,
            );
            painter.rect_stroke(
                Rect::from_min_max(b.min + vec2(0.0, 0.0), b.max - vec2(0.0, 2.0)),
                CornerRadius::ZERO,
                traco,
                egui::StrokeKind::Inside,
            );
        }
        AcaoDeJanela::Fechar | AcaoDeJanela::Mover => {
            super::glifos::Glifo::Fechar.pintar(painter, r, cor);
        }
    }
}

/// O ícone do app, à esquerda da barra: abre o menu de sistema. Devolve onde ancorar o menu.
fn icone_do_app<A: AppCasca>(
    ui: &mut Ui,
    aparencia: &AparenciaDaBarra,
    estado: &EstadoDaJanela,
    p: &Paleta,
    casca: &mut Casca<A>,
) -> Rect {
    let lado = aparencia.altura.min(32.0);
    let (rect, resp) = ui.allocate_exact_size(vec2(lado, aparencia.altura), Sense::click());
    proteger_do_arraste(ui.ctx(), rect);
    let nome = casca.estado.textos.t("casca-janela-menu-de-sistema");
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &nome));
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(
            rect.shrink2(vec2(0.0, 4.0)),
            CornerRadius::same(4),
            p.superficie_3,
        );
    }
    let cor = if estado.ativa { p.tinta } else { p.tinta_suave };
    let painter = ui.painter();
    if let Some(icone) = medir_icone(painter, &casca.estado.icones, "app", 18.0, cor) {
        icone.pintar(painter, rect.center(), cor);
    } else {
        painter.circle_filled(rect.center(), 5.0, cor);
    }
    if resp.clicked() {
        let aberto = &mut casca.estado.janela.menu_de_sistema_aberto;
        *aberto = !*aberto;
        casca.estado.janela.foco_pendente = *aberto;
    }
    resp.on_hover_text(nome);
    rect
}

/// Documento (com o indicador de modificação) e título da página, truncados no fim; o texto
/// completo vai na dica e no nome acessível.
fn titulo_e_documento<A: AppCasca>(
    ui: &mut Ui,
    casca: &Casca<A>,
    estado: &EstadoDaJanela,
    p: &Paleta,
) {
    use egui::text::{LayoutJob, TextFormat};
    use egui::{FontId, TextStyle};
    let rota = casca.app.titulo_da_rota(casca.estado.historico.atual());
    let titulo = format!("{rota} — {}", casca.estado.titulo);
    let documento = casca.app.documento_aberto();
    let modificado = documento.is_some() && casca.app.tem_alteracoes();
    let principal = if estado.ativa { p.tinta } else { p.tinta_suave };
    let fonte = TextStyle::Small.resolve(ui.style());
    let mut job = LayoutJob::default();
    let mut completo = String::new();
    if let Some(doc) = &documento {
        job.append(
            doc,
            0.0,
            TextFormat::simple(
                FontId::new(fonte.size + 1.0, fonte.family.clone()),
                principal,
            ),
        );
        completo.push_str(doc);
        if modificado {
            let marca = casca.estado.textos.t("casca-janela-modificado");
            job.append(" •", 0.0, TextFormat::simple(fonte.clone(), p.aviso));
            completo.push_str(&format!(" ({marca})"));
        }
        job.append(
            "  —  ",
            0.0,
            TextFormat::simple(fonte.clone(), p.tinta_suave),
        );
        completo.push_str(" — ");
    }
    job.append(&titulo, 0.0, TextFormat::simple(fonte, p.tinta_suave));
    completo.push_str(&titulo);
    let r = ui.add(
        egui::Label::new(job)
            .truncate()
            .selectable(false)
            .sense(Sense::hover()),
    );
    r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, &completo));
    r.on_hover_text(completo);
}

/// O menu de sistema: só as ações disponíveis, com nomes de verbo. Escape ou clique fora fecha.
fn menu_de_sistema<A: AppCasca>(
    casca: &mut Casca<A>,
    ctx: &egui::Context,
    ancora: Option<Rect>,
    estado: &EstadoDaJanela,
    caps: &CapacidadesDaJanela,
    p: &Paleta,
) {
    let itens = itens_do_menu_de_sistema(estado, caps, casca.estado.janela.moldura);
    let ancora = ancora.unwrap_or(Rect::from_min_size(pos2(0.0, 0.0), vec2(0.0, 36.0)));
    let mut escolhida = None;
    let foco = std::mem::take(&mut casca.estado.janela.foco_pendente);
    let resp = egui::Area::new(Id::new("casca.menu-de-sistema"))
        .order(egui::Order::Foreground)
        .fixed_pos(ancora.left_bottom() + vec2(0.0, 2.0))
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(p.superficie_1)
                .show(ui, |ui| {
                    ui.set_min_width(180.0);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, item) in itens.iter().enumerate() {
                        if item.acao == AcaoDeJanela::TelaCheia {
                            ui.separator();
                        }
                        let nome = nome_da_acao(casca, item.acao);
                        let r = ui.add_sized(
                            [ui.available_width(), 26.0],
                            egui::Button::new(nome)
                                .frame(false)
                                .fill(Color32::TRANSPARENT),
                        );
                        if foco && i == 0 {
                            r.request_focus();
                        }
                        if r.clicked() {
                            escolhida = Some(item.acao);
                        }
                    }
                });
        });
    let fora = resp.response.clicked_elsewhere();
    let escape = ctx.input(|i| i.key_pressed(Key::Escape));
    if let Some(acao) = escolhida {
        aplicar(ctx, acao, estado);
    }
    if escolhida.is_some() || fora || escape {
        casca.estado.janela.menu_de_sistema_aberto = false;
    }
}

/// Um `close_requested` passa pelo app: `Fechar` deixa o eframe fechar; `Pendente` cancela e
/// abre o diálogo.
fn atender_pedido_de_fechar<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context) {
    if !ctx.input(|i| i.viewport().close_requested()) {
        return;
    }
    let resposta = casca.app.pode_fechar();
    match casca.estado.janela.fechamento.ao_pedir(resposta) {
        RumoDoFechamento::Fechar => {}
        _ => {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            casca.estado.janela.foco_pendente = false;
            casca.estado.janela.dialogo_com_foco = false;
            ctx.request_repaint();
        }
    }
}

/// O diálogo Salvar, Descartar, Cancelar. Foco inicial em Salvar; Escape ou clique fora é
/// Cancelar.
fn dialogo_de_fechamento<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context) {
    if !casca.estado.janela.fechamento.perguntando() {
        return;
    }
    let t = |c: &str| casca.estado.textos.t(c);
    let (titulo, corpo_padrao) = (t("casca-fechar-titulo"), t("casca-fechar-corpo"));
    let (salvar, descartar, cancelar) = (
        t("casca-fechar-salvar"),
        t("casca-fechar-descartar"),
        t("casca-fechar-cancelar"),
    );
    let corpo = casca.app.mensagem_de_fechamento().unwrap_or(corpo_padrao);
    let dar_foco = !casca.estado.janela.dialogo_com_foco;
    let mut decisao = None;
    let modal = egui::Modal::new(Id::new("casca.fechar-dialogo")).show(ctx, |ui| {
        ui.set_max_width(380.0);
        ui.heading(&titulo);
        ui.add_space(6.0);
        ui.label(&corpo);
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let rs = ui.button(&salvar);
            if dar_foco {
                rs.request_focus();
            }
            if rs.clicked() {
                decisao = Some(Decisao::Salvar);
            }
            if ui.button(&descartar).clicked() {
                decisao = Some(Decisao::Descartar);
            }
            if ui.button(&cancelar).clicked() {
                decisao = Some(Decisao::Cancelar);
            }
        });
    });
    casca.estado.janela.dialogo_com_foco = true;
    if decisao.is_none() && modal.should_close() {
        decisao = Some(Decisao::Cancelar);
    }
    if let Some(d) = decisao {
        casca.app.ao_decidir_fechamento(ctx, d);
        if casca.estado.janela.fechamento.decidir(d) == RumoDoFechamento::Repetir {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
        casca.estado.janela.dialogo_com_foco = false;
    }
}

/// Sem decoração, as bordas da janela redimensionam: cursor de resize e `BeginResize` ao apertar.
fn bordas_de_redimensionar(
    ctx: &egui::Context,
    caps: &CapacidadesDaJanela,
    moldura: Moldura,
    estado: &EstadoDaJanela,
) {
    if !caps.redimensiona_pela_borda(moldura)
        || estado.maximizada
        || estado.tela_cheia
        || !estado.redimensionavel
    {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos().or(i.pointer.interact_pos())) else {
        return;
    };
    let Some(borda) = borda_em(pos, ctx.content_rect(), MARGEM_DA_BORDA) else {
        return;
    };
    ctx.set_cursor_icon(Borda::cursor(borda));
    if ctx.input(|i| i.pointer.button_pressed(egui::PointerButton::Primary)) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(borda.direcao()));
    }
}

impl<A: AppCasca> Casca<A> {
    /// A moldura em uso (`window.frame`).
    pub fn moldura(&self) -> Moldura {
        self.estado.janela.moldura
    }

    /// Troca as capacidades do host (testes e hosts especiais; o padrão é
    /// [`CapacidadesDaJanela::detectar`]).
    pub fn usar_capacidades_da_janela(&mut self, capacidades: CapacidadesDaJanela) {
        self.estado.janela.usar_capacidades(capacidades);
        // O lado dos controles depende do host: a aparência da barra é gravada de novo.
        self.estado.tema_aplicado = false;
    }

    /// As capacidades da janela em uso.
    pub fn capacidades_da_janela(&mut self) -> &CapacidadesDaJanela {
        self.estado.janela.capacidades()
    }

    /// O diálogo Salvar, Descartar, Cancelar está aberto.
    pub fn fechamento_em_pergunta(&self) -> bool {
        self.estado.janela.fechamento.perguntando()
    }

    /// O menu de sistema da barra de título está aberto.
    pub fn menu_de_sistema_aberto(&self) -> bool {
        self.estado.janela.menu_de_sistema_aberto
    }
}
