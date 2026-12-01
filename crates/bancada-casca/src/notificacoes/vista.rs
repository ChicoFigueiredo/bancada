//! O desenho das Notificações: a coluna de Pilhas, o Leque, a linha "+N assuntos" e a Âncora
//! (por cima da janela ou num viewport próprio). Só desenha e devolve eventos; quem decide o
//! que acontece é o modelo ([`super::Notificacoes`]).

use super::kwin::app_id_do_monitor;
use super::{
    ALTURA_BOTAO, ALTURA_CABECALHO_FOLHA, ALTURA_LINK_TEXTO, Alvo, Ancora, Bloco, BotaoNotificacao,
    DestinoBotao, Folha, Notificacao, Notificacoes, PropriaDaCasca, RESPIRO, Resposta,
    TAMANHO_MONITOR, TipoResposta, VAO_INTERNO, altura_da_folha, drenar, notificar, quebrar_botoes,
    recorte_do_texto,
};
use crate::app::{AppCasca, Tom};
use crate::casca::{Casca, Estado};
use crate::i18n::Textos;
use crate::pedidos;
use crate::vista::glifos::{self, Glifo};
use egui::epaint::{CornerRadius, StrokeKind};
use egui::{
    Align2, Area, Color32, Context, FontId, Id, Order, Rect, ScrollArea, Sense, Stroke,
    TextureHandle, Ui, UiBuilder, Visuals, pos2, vec2,
};
use std::sync::Arc;
use std::time::Duration;

/// Id do botão da Notificação que oferece a regra do KWin.
const BOTAO_INSTALAR_REGRA: &str = "instalar-regra-kwin";
const COLUNA_DO_GLIFO: f32 = 20.0;
const LINHAS_MAXIMAS: usize = 8;
const TAMANHO_ICONE: f32 = 16.0;
/// Lado do X vetorial dentro do botão "Dispensar tudo".
const LADO_GLIFO_BOTAO: f32 = 12.0;

/// A cor de um Tom. É o único lugar que escolhe cor: trocar por tokens da paleta semântica
/// do tema é mexer só aqui. Sem token próprio, deriva de [`Visuals`].
pub fn cor_do_tom(visuals: &Visuals, tom: Tom) -> Color32 {
    match tom {
        Tom::Neutro => visuals.weak_text_color(),
        Tom::Info => visuals.hyperlink_color,
        Tom::Sucesso => {
            if visuals.dark_mode {
                Color32::from_rgb(0x6f, 0xcf, 0x8e)
            } else {
                Color32::from_rgb(0x1f, 0x8a, 0x4c)
            }
        }
        Tom::Aviso => visuals.warn_fg_color,
        Tom::Perigo => visuals.error_fg_color,
    }
}

/// A cor do Tom pela paleta semântica do Tema ativo (tokens `info`, `success`…); sem Tema
/// na casca, deriva dos `Visuals`.
fn cor_do_tema(ctx: &egui::Context, tom: Tom) -> Color32 {
    crate::tema::TemaAtivo::cor_do_tom(ctx, tom).texto
}

/// Cor nunca é o único sinal: cada Tom leva um glifo.
fn glifo_do_tom(tom: Tom) -> &'static str {
    match tom {
        Tom::Neutro => "•",
        Tom::Info => "ℹ",
        Tom::Sucesso => "✔",
        Tom::Aviso => "⚠",
        Tom::Perigo => "⛔",
    }
}

/// O que o desenho pede ao modelo.
#[derive(Debug, Clone, PartialEq)]
enum Evento {
    Dispensar(u64),
    DispensarTudo(String),
    Botao(u64, usize),
    AbrirLeque(String),
    FecharLeque,
    AlternarMais,
    /// "Mostrar mais" / "Mostrar menos" do texto de uma folha.
    AlternarTexto(u64),
}

#[derive(Default)]
struct Saida {
    eventos: Vec<Evento>,
    sob_mouse: Vec<String>,
    alvos: Vec<(Alvo, Rect)>,
}

/// O que o desenho precisa saber do app e da janela.
struct Quem<'a> {
    textos: &'a Textos,
    nome_do_app: &'a str,
    icone: Option<&'a TextureHandle>,
    /// O modelo, só para saber quais textos estão expandidos.
    modelo: &'a Notificacoes,
}

/// O id do app para o gerenciador de janelas; sem `id_app`, deriva do título.
fn id_do_app(e: &Estado) -> String {
    e.id_app.clone().unwrap_or_else(|| {
        let s: String = e
            .titulo
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        s.trim_matches('-').to_owned()
    })
}

fn textura_do_icone(ctx: &Context, e: &Estado) -> Option<TextureHandle> {
    let id = Id::new("bancada-casca.notificacoes.icone");
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return Some(t);
    }
    let icone = e.icone_janela.as_ref()?;
    let (l, a) = (icone.width as usize, icone.height as usize);
    if l == 0 || a == 0 || icone.rgba.len() != l * a * 4 {
        return None;
    }
    let imagem = egui::ColorImage::from_rgba_unmultiplied([l, a], &icone.rgba);
    let t = ctx.load_texture(
        "casca.notificacoes.icone",
        imagem,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    Some(t)
}

/// Um quadro das Notificações: avança a Expiração, recebe as emissões, desenha, aplica os
/// cliques e entrega as Respostas ao app. Chamado no fim do quadro da casca.
pub(crate) fn desenhar<A: AppCasca>(casca: &mut Casca<A>, ctx: &Context) {
    let agora = ctx.input(|i| i.time);
    let mut respostas = {
        let n = &mut casca.estado.notificacoes;
        let sob = std::mem::take(&mut n.sob_mouse);
        n.avancar(agora, |a| sob.iter().any(|s| s == a))
    };
    oferecer_regra(&mut casca.estado, ctx);
    for (id, n) in drenar(ctx) {
        casca.estado.notificacoes.emitir(id, n);
    }

    let mut destinos = Vec::new();
    let e = &mut casca.estado;
    if e.notificacoes.total_de_folhas() == 0 {
        e.notificacoes.alvos.clear();
    } else {
        let icone = textura_do_icone(ctx, e);
        let quem = Quem {
            textos: &e.textos,
            nome_do_app: &e.titulo,
            icone: icone.as_ref(),
            modelo: &e.notificacoes,
        };
        let saida = if e.notificacoes.ancora() == Ancora::Monitor && !ctx.embed_viewports() {
            desenhar_no_monitor(ctx, &e.notificacoes, &quem, &id_do_app(e))
        } else {
            desenhar_blocos(ctx, ctx.content_rect(), &e.notificacoes, &quem)
        };
        let mudou = !saida.eventos.is_empty();
        e.notificacoes.sob_mouse = saida.sob_mouse;
        e.notificacoes.alvos = saida.alvos;
        for ev in saida.eventos {
            aplicar(&mut e.notificacoes, ev, &mut respostas, &mut destinos);
        }
        if mudou {
            ctx.request_repaint();
        }
        if let Some(s) = e.notificacoes.proximo_vencimento() {
            ctx.request_repaint_after(Duration::from_secs_f64(s.max(0.05) + 0.02));
        }
    }

    for destino in destinos {
        match destino {
            DestinoBotao::Nenhum => {}
            DestinoBotao::Acao(id) => pedidos::executar(ctx, id),
            DestinoBotao::LinkExterno(url) => ctx.open_url(egui::OpenUrl::new_tab(url)),
            DestinoBotao::LinkRota(rota) => pedidos::abrir(ctx, rota),
        }
    }
    for r in respostas {
        match casca
            .estado
            .notificacoes
            .proprias
            .iter()
            .position(|(id, _)| *id == r.notificacao)
        {
            Some(i) => {
                let (_, tipo) = casca.estado.notificacoes.proprias.remove(i);
                tratar_propria(&mut casca.estado, ctx, tipo, &r);
            }
            None => casca.app.ao_responder_notificacao(ctx, r),
        }
    }
}

fn aplicar(
    n: &mut Notificacoes,
    ev: Evento,
    respostas: &mut Vec<Resposta>,
    destinos: &mut Vec<DestinoBotao>,
) {
    match ev {
        Evento::Dispensar(id) => respostas.extend(n.dispensar(id)),
        Evento::DispensarTudo(a) => respostas.extend(n.dispensar_pilha(&a)),
        Evento::Botao(id, i) => {
            if let Some((r, d)) = n.clicar_botao(id, i) {
                respostas.push(r);
                destinos.push(d);
            }
        }
        Evento::AbrirLeque(a) => n.abrir_leque(&a),
        Evento::FecharLeque => n.fechar_leque(),
        Evento::AlternarMais => n.alternar_mais(),
        Evento::AlternarTexto(id) => n.alternar_texto(id),
    }
}

/// Na primeira vez que a Âncora Monitor é escolhida e a regra do KWin não existe, a casca
/// oferece instalá-la numa Notificação (nunca instala sozinha).
fn oferecer_regra(e: &mut Estado, ctx: &Context) {
    if e.notificacoes.ancora() != Ancora::Monitor || e.notificacoes.regra_oferecida {
        return;
    }
    e.notificacoes.regra_oferecida = true;
    let id_app = id_do_app(e);
    if !e.notificacoes.kwin.aplicavel() || e.notificacoes.kwin.regra_existe(&id_app) {
        return;
    }
    let t = &e.textos;
    let id = notificar(
        ctx,
        Notificacao::nova(
            t.t("casca-notificacoes-assunto"),
            Tom::Aviso,
            t.t("casca-notificacoes-regra-kwin"),
        )
        .botao(
            BOTAO_INSTALAR_REGRA,
            t.t("casca-notificacoes-regra-kwin-botao"),
        ),
    );
    e.notificacoes
        .proprias
        .push((id, PropriaDaCasca::OfertaRegraKwin));
}

/// A Resposta a uma Notificação da própria casca (não chega ao app).
fn tratar_propria(e: &mut Estado, ctx: &Context, tipo: PropriaDaCasca, r: &Resposta) {
    if tipo != PropriaDaCasca::OfertaRegraKwin
        || r.tipo != TipoResposta::Botao(BOTAO_INSTALAR_REGRA.into())
    {
        return;
    }
    let monitor = ctx
        .input(|i| i.viewport().monitor_size)
        .map_or((1920.0, 1080.0), |s| (s.x, s.y));
    let resultado = e.notificacoes.kwin.instalar(&id_do_app(e), monitor);
    let t = &e.textos;
    let (tom, texto) = match resultado {
        Ok(()) => (Tom::Sucesso, t.t("casca-notificacoes-regra-kwin-ok")),
        Err(erro) => (
            Tom::Perigo,
            t.t_com("casca-notificacoes-regra-kwin-erro", &[("erro", &erro)]),
        ),
    };
    let id = notificar(
        ctx,
        Notificacao::nova(t.t("casca-notificacoes-assunto"), tom, texto),
    );
    e.notificacoes.proprias.push((id, PropriaDaCasca::Aviso));
}

/// A Âncora Monitor: um viewport próprio, sem moldura, sempre por cima e sem foco, no tamanho
/// fixo que a regra do KWin posiciona.
fn desenhar_no_monitor(ctx: &Context, n: &Notificacoes, quem: &Quem, id_app: &str) -> Saida {
    let (l, a) = TAMANHO_MONITOR;
    let mut builder = egui::ViewportBuilder::default()
        .with_title(quem.textos.t_com(
            "casca-notificacoes-titulo-monitor",
            &[("app", quem.nome_do_app)],
        ))
        .with_app_id(app_id_do_monitor(id_app))
        .with_inner_size([l, a])
        .with_decorations(false)
        .with_resizable(false)
        .with_transparent(true)
        .with_always_on_top()
        .with_taskbar(false)
        .with_active(false);
    // No X11 o app posiciona; no Wayland vale a regra do KWin.
    if let Some(m) = ctx.input(|i| i.viewport().monitor_size) {
        builder = builder.with_position(pos2(m.x - l, (m.y - a - 48.0).max(0.0)));
    }
    let vid = egui::ViewportId::from_hash_of("bancada-casca.notificacoes.monitor");
    let mut saida = Saida::default();
    ctx.show_viewport_immediate(vid, builder, |ui, _classe| {
        let area = Rect::from_min_size(pos2(0.0, 0.0), vec2(l, a));
        saida = desenhar_blocos(ui.ctx(), area, n, quem);
        if ui.input(|i| i.viewport().close_requested()) {
            ui.ctx()
                .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    });
    saida
}

fn fonte_do_texto() -> FontId {
    FontId::proportional(13.5)
}

fn fonte_pequena() -> FontId {
    FontId::proportional(11.5)
}

fn largura_do_texto(largura_da_folha: f32) -> f32 {
    largura_da_folha - 2.0 * RESPIRO - 2.0 - COLUNA_DO_GLIFO
}

fn galley_com_linhas(
    ctx: &Context,
    texto: &str,
    largura_da_folha: f32,
    linhas: usize,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple(
        texto.to_owned(),
        fonte_do_texto(),
        Color32::PLACEHOLDER,
        largura_do_texto(largura_da_folha),
    );
    job.wrap.max_rows = linhas;
    ctx.fonts_mut(|f| f.layout_job(job))
}

/// O texto da folha já recortado em 3 linhas (a menos que esteja expandido) e se ela leva o
/// link "Mostrar mais" / "Mostrar menos".
fn texto_da_folha(
    ctx: &Context,
    texto: &str,
    largura_da_folha: f32,
    expandido: bool,
) -> (Arc<egui::Galley>, bool) {
    let inteiro = galley_com_linhas(ctx, texto, largura_da_folha, LINHAS_MAXIMAS);
    let (linhas, tem_link) = recorte_do_texto(inteiro.rows.len(), expandido);
    if linhas < inteiro.rows.len() {
        (
            galley_com_linhas(ctx, texto, largura_da_folha, linhas),
            tem_link,
        )
    } else {
        (inteiro, tem_link)
    }
}

fn larguras_dos_botoes(ctx: &Context, botoes: &[BotaoNotificacao]) -> Vec<f32> {
    botoes
        .iter()
        .map(|b| {
            let g = ctx.fonts_mut(|f| {
                f.layout_no_wrap(b.rotulo.clone(), fonte_pequena(), Color32::PLACEHOLDER)
            });
            (g.size().x + 16.0).max(48.0)
        })
        .collect()
}

fn altura_da_folha_medida(ctx: &Context, folha: &Folha, largura: f32, expandido: bool) -> f32 {
    let (texto, tem_link) = texto_da_folha(ctx, &folha.notificacao.texto, largura, expandido);
    let (_, linhas) = quebrar_botoes(
        &larguras_dos_botoes(ctx, &folha.notificacao.botoes),
        largura - 2.0 * RESPIRO - 2.0,
        VAO_INTERNO,
    );
    let link = if tem_link { ALTURA_LINK_TEXTO } else { 0.0 };
    altura_da_folha(texto.size().y.max(16.0) + link, linhas)
}

/// Desenha a coluna de blocos na `area` e devolve o que o usuário fez.
fn desenhar_blocos(ctx: &Context, area: Rect, n: &Notificacoes, quem: &Quem) -> Saida {
    let blocos = n.disposicao(area, &|f, l| {
        altura_da_folha_medida(ctx, f, l, n.texto_expandido(f.id))
    });
    let hover = ctx.pointer_hover_pos();
    let mut saida = Saida::default();
    let mut leque_total = None;
    for bloco in &blocos {
        match bloco {
            Bloco::Pilha {
                assunto,
                total,
                frente,
                tiras,
            } => {
                if hover.is_some_and(|p| total.contains(p)) {
                    saida.sob_mouse.push(assunto.clone());
                }
                let Some(pilha) = n.pilhas().iter().find(|p| &p.assunto == assunto) else {
                    continue;
                };
                bloco_pilha(
                    ctx,
                    pilha.folhas.as_slice(),
                    assunto,
                    *total,
                    *frente,
                    tiras,
                    quem,
                    &mut saida,
                );
            }
            Bloco::Leque {
                assunto,
                total,
                cabecalho,
                rolagem,
                folhas,
                altura_conteudo,
            } => {
                leque_total = Some(*total);
                if hover.is_some_and(|p| total.contains(p)) {
                    saida.sob_mouse.push(assunto.clone());
                }
                let Some(pilha) = n.pilhas().iter().find(|p| &p.assunto == assunto) else {
                    continue;
                };
                bloco_leque(
                    ctx,
                    pilha.folhas.as_slice(),
                    assunto,
                    (*total, *cabecalho, *rolagem),
                    folhas,
                    *altura_conteudo,
                    quem,
                    &mut saida,
                );
            }
            Bloco::Mais {
                ocultas,
                expandido,
                total,
            } => bloco_mais(ctx, *ocultas, *expandido, *total, quem, &mut saida),
        }
    }
    // Fechar o Leque: clique fora dele ou Esc.
    if n.leque_aberto().is_some() {
        let fora = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| leque_total.is_none_or(|t| !t.contains(p)))
        });
        let esc = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        if fora || esc {
            saida.eventos.push(Evento::FecharLeque);
        }
    }
    saida
}

fn area_do_bloco(id: impl std::hash::Hash + std::fmt::Debug, rect: Rect) -> Area {
    Area::new(Id::new(("casca.notificacoes.bloco", id)))
        .order(Order::Foreground)
        .fixed_pos(rect.min)
        .constrain(false)
}

#[allow(clippy::too_many_arguments)]
fn bloco_pilha(
    ctx: &Context,
    folhas: &[Folha],
    assunto: &str,
    total: Rect,
    frente: Rect,
    tiras: &[Rect],
    quem: &Quem,
    saida: &mut Saida,
) {
    area_do_bloco(("pilha", assunto), total).show(ctx, |ui| {
        let (_, fundo) = ui.allocate_exact_size(total.size(), Sense::click());
        // As tirinhas, da mais distante para a mais próxima; a j-ésima é a folha anterior à
        // frente, j posições atrás.
        let v = ui.visuals().clone();
        for (j, tira) in tiras.iter().enumerate().rev() {
            let Some(f) = folhas.len().checked_sub(j + 2).map(|i| &folhas[i]) else {
                continue;
            };
            let cor = cor_do_tema(ui.ctx(), f.notificacao.tom);
            ui.painter().rect(
                *tira,
                CornerRadius {
                    nw: 6,
                    ne: 6,
                    sw: 0,
                    se: 0,
                },
                v.window_fill.lerp_to_gamma(cor, 0.22),
                Stroke::new(1.0, v.window_stroke.color),
                StrokeKind::Inside,
            );
        }
        if let Some(f) = folhas.last() {
            desenhar_folha(ui, frente, f, quem, saida);
        }
        saida.alvos.push((Alvo::Pilha(assunto.to_owned()), total));
        if folhas.len() > 1 {
            let fundo = fundo.on_hover_cursor(egui::CursorIcon::PointingHand);
            if fundo.clicked() {
                saida.eventos.push(Evento::AbrirLeque(assunto.to_owned()));
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn bloco_leque(
    ctx: &Context,
    folhas: &[Folha],
    assunto: &str,
    (total, cabecalho, rolagem): (Rect, Rect, Rect),
    posicoes: &[(u64, Rect)],
    altura_conteudo: f32,
    quem: &Quem,
    saida: &mut Saida,
) {
    area_do_bloco(("leque", assunto), total).show(ctx, |ui| {
        ui.allocate_rect(total, Sense::hover());
        let v = ui.visuals().clone();
        // Cabeçalho: o Assunto e "Dispensar tudo".
        ui.painter().rect(
            cabecalho,
            CornerRadius::same(8),
            v.window_fill,
            Stroke::new(1.0, v.window_stroke.color),
            StrokeKind::Inside,
        );
        ui.painter().text(
            pos2(cabecalho.left() + RESPIRO, cabecalho.center().y),
            Align2::LEFT_CENTER,
            assunto,
            FontId::proportional(13.0),
            v.strong_text_color(),
        );
        let rotulo = quem.textos.t("casca-notificacoes-dispensar-tudo");
        let g = ui
            .painter()
            .layout_no_wrap(rotulo.clone(), fonte_pequena(), v.text_color());
        let largura_botao = g.size().x + 16.0 + LADO_GLIFO_BOTAO + 4.0;
        let botao = Rect::from_center_size(
            pos2(
                cabecalho.right() - 6.0 - largura_botao / 2.0,
                cabecalho.center().y,
            ),
            vec2(largura_botao, ALTURA_BOTAO - 4.0),
        );
        let resp = ui
            .interact(
                botao,
                Id::new(("casca.notificacoes.dispensar-tudo", assunto)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        pintar_botao(ui, botao, &resp, v.error_fg_color.gamma_multiply(0.8));
        let x_glifo = Rect::from_center_size(
            pos2(
                botao.left() + 8.0 + LADO_GLIFO_BOTAO / 2.0,
                botao.center().y,
            ),
            vec2(LADO_GLIFO_BOTAO, LADO_GLIFO_BOTAO),
        );
        glifos::fechar(ui.painter(), x_glifo, v.text_color());
        ui.painter().galley(
            pos2(x_glifo.right() + 4.0, botao.center().y - g.size().y / 2.0),
            g,
            v.text_color(),
        );
        saida
            .alvos
            .push((Alvo::DispensarTudo(assunto.to_owned()), botao));
        if resp.clicked() {
            saida
                .eventos
                .push(Evento::DispensarTudo(assunto.to_owned()));
        }
        // As folhas, da mais antiga para a mais nova, numa área que rola.
        ui.scope_builder(UiBuilder::new().max_rect(rolagem), |ui| {
            ScrollArea::vertical()
                .id_salt(("casca.notificacoes.rolagem", assunto))
                .max_height(rolagem.height())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    let origem = ui.cursor().min.to_vec2();
                    ui.allocate_space(vec2(rolagem.width(), altura_conteudo));
                    for (id, rel) in posicoes {
                        if let Some(f) = folhas.iter().find(|f| f.id == *id) {
                            desenhar_folha(ui, rel.translate(origem), f, quem, saida);
                        }
                    }
                });
        });
    });
}

fn bloco_mais(
    ctx: &Context,
    ocultas: usize,
    expandido: bool,
    total: Rect,
    quem: &Quem,
    saida: &mut Saida,
) {
    area_do_bloco("mais", total).show(ctx, |ui| {
        let (_, resp) = ui.allocate_exact_size(total.size(), Sense::click());
        let v = ui.visuals().clone();
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        let fundo = if resp.hovered() {
            v.widgets.hovered.bg_fill
        } else {
            v.window_fill
        };
        ui.painter().rect(
            total,
            CornerRadius::same(8),
            fundo,
            Stroke::new(1.0, v.window_stroke.color),
            StrokeKind::Inside,
        );
        let texto = if expandido {
            quem.textos.t("casca-notificacoes-texto-mostrar-menos")
        } else if ocultas == 1 {
            quem.textos.t("casca-notificacoes-mais-um")
        } else {
            quem.textos
                .t_com("casca-notificacoes-mais", &[("n", &ocultas.to_string())])
        };
        ui.painter().text(
            total.center(),
            Align2::CENTER_CENTER,
            texto,
            fonte_pequena(),
            v.weak_text_color(),
        );
        saida.alvos.push((Alvo::Mais, total));
        if resp.clicked() {
            saida.eventos.push(Evento::AlternarMais);
        }
    });
}

fn pintar_botao(ui: &Ui, rect: Rect, resp: &egui::Response, contorno: Color32) {
    let v = ui.visuals();
    let fundo = if resp.is_pointer_button_down_on() {
        v.widgets.active.bg_fill
    } else if resp.hovered() {
        v.widgets.hovered.bg_fill
    } else {
        v.widgets.inactive.bg_fill
    };
    ui.painter().rect(
        rect,
        CornerRadius::same(5),
        fundo,
        Stroke::new(1.0, contorno),
        StrokeKind::Inside,
    );
}

/// Uma folha: moldura com a barra do Tom, ícone e nome do app, contador ×N, ✕, texto e Botões.
fn desenhar_folha(ui: &mut Ui, rect: Rect, folha: &Folha, quem: &Quem, saida: &mut Saida) {
    let v = ui.visuals().clone();
    let n = &folha.notificacao;
    let cor = cor_do_tema(ui.ctx(), n.tom);
    let pintor = ui.painter().clone();
    pintor.rect(
        rect,
        CornerRadius::same(8),
        v.window_fill,
        Stroke::new(1.0, v.window_stroke.color),
        StrokeKind::Inside,
    );
    pintor.rect_filled(
        Rect::from_min_size(rect.min, vec2(4.0, rect.height())),
        CornerRadius {
            nw: 8,
            sw: 8,
            ne: 0,
            se: 0,
        },
        cor,
    );
    let esq = rect.left() + RESPIRO + 2.0;
    let dir = rect.right() - RESPIRO;
    let cab = Rect::from_min_size(
        pos2(esq, rect.top() + RESPIRO),
        vec2(dir - esq, ALTURA_CABECALHO_FOLHA),
    );

    // Ícone e nome do app.
    let icone = Rect::from_center_size(
        pos2(cab.left() + TAMANHO_ICONE / 2.0, cab.center().y),
        vec2(TAMANHO_ICONE, TAMANHO_ICONE),
    );
    match quem.icone {
        Some(t) => {
            pintor.image(
                t.id(),
                icone,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
        None => {
            pintor.rect_filled(icone, CornerRadius::same(4), v.selection.bg_fill);
            let inicial = quem
                .nome_do_app
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_default();
            pintor.text(
                icone.center(),
                Align2::CENTER_CENTER,
                inicial,
                FontId::proportional(11.0),
                v.selection.stroke.color,
            );
        }
    }

    // Fechar (Dispensar), vetorial, e contador.
    let x = Rect::from_center_size(pos2(cab.right() - 10.0, cab.center().y), vec2(20.0, 20.0));
    let resp_x = ui
        .interact(
            x,
            Id::new(("casca.notificacoes.dispensar", folha.id)),
            Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(quem.textos.t("casca-notificacoes-dispensar"));
    if resp_x.hovered() {
        pintor.rect_filled(x, CornerRadius::same(4), v.widgets.hovered.bg_fill);
    }
    resp_x.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::Button,
            true,
            quem.textos.t("casca-notificacoes-dispensar"),
        )
    });
    glifos::pintar_botao_glifo(ui, &resp_x, x, Glifo::Fechar);
    saida.alvos.push((Alvo::Dispensar(folha.id), x));
    if resp_x.clicked() {
        saida.eventos.push(Evento::Dispensar(folha.id));
    }
    let mut limite_do_titulo = x.left() - 4.0;
    if folha.contagem > 1 {
        let r = pintor.text(
            pos2(x.left() - 4.0, cab.center().y),
            Align2::RIGHT_CENTER,
            format!("×{}", folha.contagem),
            FontId::proportional(12.0),
            cor,
        );
        limite_do_titulo = r.left() - 6.0;
    }
    // "Nome do app · Assunto", numa linha só, com reticências se não couber.
    let inicio_do_titulo = icone.right() + 6.0;
    let titulo = format!("{} · {}", quem.nome_do_app, n.assunto);
    let mut job = egui::text::LayoutJob::simple_singleline(
        titulo.clone(),
        fonte_pequena(),
        v.weak_text_color(),
    );
    job.wrap.max_width = (limite_do_titulo - inicio_do_titulo).max(20.0);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g_titulo = pintor.ctx().fonts_mut(|f| f.layout_job(job));
    pintor.galley(
        pos2(inicio_do_titulo, cab.center().y - g_titulo.size().y / 2.0),
        g_titulo,
        v.weak_text_color(),
    );

    // Texto, com o glifo do Tom na coluna da esquerda.
    let topo_texto = cab.bottom() + VAO_INTERNO;
    pintor.text(
        pos2(esq + COLUNA_DO_GLIFO / 2.0 - 2.0, topo_texto + 8.0),
        Align2::CENTER_CENTER,
        glifo_do_tom(n.tom),
        FontId::proportional(14.0),
        cor,
    );
    let expandido = quem.modelo.texto_expandido(folha.id);
    let (galley, tem_link) = texto_da_folha(ui.ctx(), &n.texto, rect.width(), expandido);
    let altura_galley = galley.size().y.max(16.0);
    pintor.galley(
        pos2(esq + COLUNA_DO_GLIFO, topo_texto),
        galley,
        v.text_color(),
    );
    let mut altura_texto = altura_galley;
    if tem_link {
        // "Mostrar mais" / "Mostrar menos": só muda o recorte, não mexe na Expiração.
        let rotulo = quem.textos.t(if expandido {
            "casca-notificacoes-texto-mostrar-menos"
        } else {
            "casca-notificacoes-texto-mostrar-mais"
        });
        let g = pintor.layout_no_wrap(rotulo.clone(), fonte_pequena(), v.hyperlink_color);
        let r = Rect::from_min_size(
            pos2(esq + COLUNA_DO_GLIFO, topo_texto + altura_galley),
            vec2(g.size().x + 4.0, ALTURA_LINK_TEXTO),
        );
        let resp = ui
            .interact(
                r,
                Id::new(("casca.notificacoes.texto", folha.id)),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &rotulo));
        let pos = pos2(r.left(), r.center().y - g.size().y / 2.0);
        pintor.galley(pos, g.clone(), v.hyperlink_color);
        if resp.hovered() {
            pintor.hline(
                r.left()..=r.left() + g.size().x,
                pos.y + g.size().y,
                Stroke::new(1.0, v.hyperlink_color),
            );
        }
        if resp.clicked() {
            saida.eventos.push(Evento::AlternarTexto(folha.id));
        }
        altura_texto += ALTURA_LINK_TEXTO;
    }

    // Botões da Notificação.
    if !n.botoes.is_empty() {
        let larguras = larguras_dos_botoes(ui.ctx(), &n.botoes);
        let (posicoes, _) = quebrar_botoes(&larguras, dir - esq, VAO_INTERNO);
        let topo_botoes = topo_texto + altura_texto + VAO_INTERNO;
        for (i, (b, (linha, bx))) in n.botoes.iter().zip(posicoes).enumerate() {
            let r = Rect::from_min_size(
                pos2(
                    esq + bx,
                    topo_botoes + linha as f32 * (ALTURA_BOTAO + VAO_INTERNO),
                ),
                vec2(larguras[i], ALTURA_BOTAO),
            );
            let resp = ui
                .interact(
                    r,
                    Id::new(("casca.notificacoes.botao", folha.id, i)),
                    Sense::click(),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            pintar_botao(ui, r, &resp, cor.gamma_multiply(0.7));
            pintor.text(
                r.center(),
                Align2::CENTER_CENTER,
                &b.rotulo,
                fonte_pequena(),
                v.text_color(),
            );
            saida.alvos.push((Alvo::Botao(folha.id, i), r));
            if resp.clicked() {
                saida.eventos.push(Evento::Botao(folha.id, i));
            }
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn cores_do_tom_derivam_do_visuals() {
        let v = Visuals::dark();
        assert_eq!(cor_do_tom(&v, Tom::Perigo), v.error_fg_color);
        assert_eq!(cor_do_tom(&v, Tom::Aviso), v.warn_fg_color);
        assert_eq!(cor_do_tom(&v, Tom::Info), v.hyperlink_color);
        assert_eq!(cor_do_tom(&v, Tom::Neutro), v.weak_text_color());
        let claro = Visuals::light();
        assert_ne!(
            cor_do_tom(&v, Tom::Sucesso),
            cor_do_tom(&claro, Tom::Sucesso)
        );
    }

    #[test]
    fn glifos_distintos_por_tom() {
        let tons = [
            Tom::Neutro,
            Tom::Info,
            Tom::Sucesso,
            Tom::Aviso,
            Tom::Perigo,
        ];
        let mut g: Vec<_> = tons.iter().map(|t| glifo_do_tom(*t)).collect();
        g.sort();
        g.dedup();
        assert_eq!(g.len(), 5);
    }
}
