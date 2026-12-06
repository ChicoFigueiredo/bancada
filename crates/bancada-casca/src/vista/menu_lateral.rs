//! O desenho do menu lateral nos três estilos (Plano, Acordeão, Submenus). Quem decide o que
//! aparece é o modelo puro de [`crate::navegacao`] ([`navegacao::linhas`]); aqui só se pinta e
//! se anotam os toques, aplicados no fim do quadro.

use super::{selo_pilula, sentido};
use crate::app::AppCasca;
use crate::casca::Casca;
use crate::icones::FamiliaDeIcones;
use crate::navegacao::{self, Linha, Local, Rota, Seta};
use crate::pedidos;
use crate::tema::{Medidas, Paleta};
use egui::{
    Align2, CornerRadius, FontId, Frame, Margin, Painter, Rect, RichText, Shape, Stroke, Ui, pos2,
    vec2,
};

/// Uma linha que o menu lateral desenhou no último quadro (para testes e acessibilidade).
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaDoMenu {
    /// A chave do grupo ou do item (`"<voltar>"` na linha de voltar do Submenus).
    pub chave: String,
    pub rotulo: String,
    pub rect: Rect,
}

/// Chave da linha "‹ pai" do estilo Submenus.
pub const CHAVE_VOLTAR: &str = "<voltar>";

/// O que um toque pediu; aplicado depois do desenho.
enum Toque {
    Alternar { chave: String, padrao: bool },
    Definir { chave: String, aberto: bool },
    Entrar(String),
    Voltar,
}

/// Largura inicial do menu lateral (pontos lógicos), quando o usuário nunca a mexeu.
pub(crate) const LARGURA_PADRAO_DO_MENU: f32 = 232.0;
const FAIXA_DO_MENU: std::ops::RangeInclusive<f32> = 160.0..=420.0;
const ID_DO_PAINEL: &str = "casca.navegacao";

/// Leva uma largura para dentro da faixa que o painel aceita.
pub(crate) fn limitar_largura_do_menu(largura: f32) -> f32 {
    largura.clamp(*FAIXA_DO_MENU.start(), *FAIXA_DO_MENU.end())
}

pub(super) fn painel_de_navegacao<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let grupos = navegacao::normalizar(&casca.app.navegacao());
    let estilo = casca.estado.estilo_menu();
    let atual = casca.estado.historico.atual().clone();
    let caminho = navegacao::caminho_ativo(&grupos, &atual);
    casca
        .estado
        .menu
        .sincronizar(estilo, &atual, caminho.as_ref());
    casca.estado.menu.podar_pilha(&grupos);
    let linhas = navegacao::linhas(&grupos, estilo, &casca.estado.menu, caminho.as_ref());
    let icones = casca.estado.icones.clone();
    // Dentro de um item com filhos (Submenus), os topos do grupo e dos itens da pilha seguem no
    // alto do painel, do grupo para o item mais fundo, cada um uma vez.
    let topos_do_submenu = topos_da_pilha(&grupos, casca.estado.menu.pilha());
    let mut toques = Vec::new();
    let mut desenhadas = Vec::new();
    let id_do_painel = egui::Id::new(ID_DO_PAINEL);
    // Uma preferência recém-aplicada vale por cima do que o egui lembra do painel.
    if let Some(largura) = casca.estado.largura_menu_pendente.take() {
        let estado = egui::containers::panel::PanelState {
            outer_rect: Rect::from_min_size(pos2(0.0, 0.0), vec2(largura, 0.0)),
        };
        ui.ctx()
            .data_mut(|d| d.insert_persisted(id_do_painel, estado));
    }
    let resposta = egui::Panel::left(id_do_painel)
        .resizable(true)
        .default_size(casca.estado.largura_menu.unwrap_or(LARGURA_PADRAO_DO_MENU))
        .size_range(FAIXA_DO_MENU)
        .frame(
            Frame::new()
                .fill(p.superficie_1)
                .inner_margin(Margin::symmetric(6, 8))
                .stroke(Stroke::new(1.0, p.borda)),
        )
        .show(ui, |pai| {
            // O conteúdo mora num Ui filho de largura fixa e recortado: o que ele desenhar
            // além disso (combo largo, rótulo longo) é cortado e não alarga o painel.
            let area = pai.available_rect_before_wrap();
            let mut filho = pai.new_child(
                egui::UiBuilder::new()
                    .max_rect(area)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            filho.set_clip_rect(area.intersect(pai.clip_rect()));
            let ui = &mut filho;
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    for linha in &linhas {
                        match linha {
                            Linha::Grupo {
                                chave,
                                grupo,
                                seta,
                                soma,
                                contem_ativo,
                            } => {
                                ui.add_space(6.0);
                                let rect = if *seta == Seta::Nenhuma {
                                    cabecalho_fixo(ui, grupo, &p)
                                } else {
                                    cabecalho_recolhivel(
                                        ui,
                                        grupo,
                                        *seta,
                                        *soma,
                                        *contem_ativo,
                                        &mut toques,
                                        &p,
                                        &m,
                                    )
                                };
                                desenhadas.push(LinhaDoMenu {
                                    chave: chave.clone(),
                                    rotulo: grupo.rotulo.clone(),
                                    rect,
                                });
                                ui.add_space(2.0);
                                if *seta != Seta::Fechado
                                    && let Some(id) = &grupo.topo
                                {
                                    casca.app.desenhar_topo_do_grupo(ui, id);
                                }
                            }
                            Linha::Item {
                                chave,
                                item,
                                profundidade,
                                seta,
                                ativo,
                                contem_ativo,
                                contagem,
                            } => {
                                let (rect, resposta) = item_de_navegacao(
                                    ui,
                                    &ItemDesenhado {
                                        chave,
                                        item,
                                        profundidade: *profundidade,
                                        seta: *seta,
                                        ativo: *ativo,
                                        contem_ativo: *contem_ativo,
                                        contagem: *contagem,
                                    },
                                    &icones,
                                    &mut toques,
                                    &p,
                                    &m,
                                );
                                desenhadas.push(LinhaDoMenu {
                                    chave: chave.clone(),
                                    rotulo: item.rotulo.clone(),
                                    rect,
                                });
                                // Menu de contexto (botão direito): só se o app o quer, para este
                                // item. Pasta não tem rota própria e fica de fora.
                                if let Some(rota) = item.rota_propria()
                                    && casca.app.item_tem_menu_de_contexto(rota)
                                {
                                    resposta.context_menu(|ui| {
                                        casca.app.menu_de_contexto_do_item(ui, rota);
                                    });
                                }
                                // Topo do item: aberto no Acordeão, sempre no Plano; nos Submenus
                                // ele fica no alto do painel, ao entrar no item.
                                let aberto = match estilo {
                                    navegacao::EstiloMenu::Plano => true,
                                    navegacao::EstiloMenu::Acordeao => {
                                        casca.estado.menu.aberto(chave, false)
                                            && item.indisponivel.is_none()
                                    }
                                    navegacao::EstiloMenu::Submenus => false,
                                };
                                if aberto && let Some(id) = &item.topo {
                                    casca.app.desenhar_topo_do_grupo(ui, id);
                                }
                            }
                            Linha::Voltar { rotulo } => {
                                for id in &topos_do_submenu {
                                    casca.app.desenhar_topo_do_grupo(ui, id);
                                }
                                let rect = linha_de_voltar(ui, rotulo, &mut toques, &p, &m);
                                desenhadas.push(LinhaDoMenu {
                                    chave: CHAVE_VOLTAR.to_owned(),
                                    rotulo: format!("‹ {rotulo}"),
                                    rect,
                                });
                                ui.add_space(4.0);
                            }
                        }
                    }
                });
            let usado = vec2(area.width(), filho.min_rect().height());
            pai.allocate_rect(Rect::from_min_size(area.min, usado), egui::Sense::hover());
        });
    casca.estado.largura_menu_vista = resposta.response.rect.width();
    // Só o usuário mexe na largura guardada: ao soltar a alça de redimensionar. O que o
    // conteúdo desenha nunca entra aqui.
    let alca = ui.ctx().read_response(id_do_painel.with("__resize"));
    if alca.is_some_and(|r| r.drag_stopped()) {
        casca.estado.largura_menu = Some(limitar_largura_do_menu(resposta.response.rect.width()));
    }
    casca.estado.linhas_do_menu = desenhadas;
    for toque in toques {
        match toque {
            Toque::Alternar { chave, padrao } => casca.estado.menu.alternar(&chave, padrao),
            Toque::Definir { chave, aberto } => casca.estado.menu.definir(&chave, aberto),
            Toque::Entrar(chave) => casca.estado.menu.entrar(&chave),
            Toque::Voltar => {
                casca.estado.menu.voltar();
            }
        }
    }
}

/// Os ids de topo a desenhar no alto do painel dos Submenus: o do grupo do primeiro item da
/// pilha e, em seguida, o de cada item da pilha, do mais alto ao mais fundo.
fn topos_da_pilha(grupos: &[navegacao::GrupoNavegacao], pilha: &[String]) -> Vec<String> {
    let mut ids = Vec::new();
    let Some(primeira) = pilha.first() else {
        return ids;
    };
    if let Some(id) = grupos
        .iter()
        .find(|g| primeira.starts_with(&format!("{}>", g.chave())))
        .and_then(|g| g.topo.clone())
    {
        ids.push(id);
    }
    for chave in pilha {
        if let Some(id) = navegacao::item_pela_chave(grupos, chave).and_then(|i| i.topo.clone()) {
            ids.push(id);
        }
    }
    ids
}

/// Cabeçalho de grupo que não recolhe: como sempre foi.
fn cabecalho_fixo(ui: &mut Ui, grupo: &navegacao::GrupoNavegacao, p: &Paleta) -> Rect {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(grupo.rotulo.to_uppercase())
                .small()
                .strong()
                .color(p.tinta_suave),
        );
        if let Some(selo) = &grupo.selo {
            selo_pilula(ui, selo, p);
        }
    })
    .response
    .rect
}

/// Cabeçalho de grupo recolhível: setinha, nome, selo e, recolhido, a soma dos contadores.
#[allow(clippy::too_many_arguments)]
fn cabecalho_recolhivel(
    ui: &mut Ui,
    grupo: &navegacao::GrupoNavegacao,
    seta: Seta,
    soma: Option<u64>,
    contem_ativo: bool,
    toques: &mut Vec<Toque>,
    p: &Paleta,
    m: &Medidas,
) -> Rect {
    let altura = (m.altura_controle * 0.75).max(22.0);
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), altura), egui::Sense::click());
    let canto = CornerRadius::same(m.raio_m as u8);
    if contem_ativo {
        ui.painter().rect_filled(rect, canto, p.destaque_sutil);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, canto, p.superficie_3);
    }
    let cor = if contem_ativo {
        p.destaque_tinta
    } else {
        p.tinta_suave
    };
    desenhar_seta(
        ui.painter(),
        pos2(rect.left() + 12.0, rect.center().y),
        seta,
        cor,
    );
    let fonte = egui::TextStyle::Small.resolve(ui.style());
    let x_nome = rect.left() + 24.0;
    let reserva = 8.0 + soma.map_or(0.0, |n| medir(ui.painter(), &n.to_string(), 12.0) + 6.0);
    let nome = rotulo_truncado(
        ui.painter(),
        &grupo.rotulo.to_uppercase(),
        fonte,
        cor,
        rect.right() - reserva - x_nome,
    );
    let resp = if nome.elided {
        resp.on_hover_text(&grupo.rotulo)
    } else {
        resp
    };
    let largura_nome = nome.size().x;
    ui.painter().galley(
        pos2(x_nome, rect.center().y - nome.size().y / 2.0),
        nome,
        cor,
    );
    if let Some(selo) = &grupo.selo {
        pilula_em(
            ui.painter(),
            pos2(x_nome + largura_nome + 6.0, rect.center().y),
            selo,
            p,
        );
    }
    if let Some(n) = soma {
        ui.painter().text(
            pos2(rect.right() - 8.0, rect.center().y),
            Align2::RIGHT_CENTER,
            n.to_string(),
            FontId::proportional(12.0),
            cor,
        );
    }
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &grupo.rotulo));
    if resp.clicked() {
        toques.push(Toque::Alternar {
            chave: grupo.chave().to_owned(),
            padrao: !grupo.recolhido_por_padrao,
        });
    }
    rect
}

/// Largura de um texto de uma linha numa fonte proporcional.
fn medir(painter: &Painter, texto: &str, tamanho: f32) -> f32 {
    painter
        .layout_no_wrap(
            texto.to_owned(),
            FontId::proportional(tamanho),
            egui::Color32::PLACEHOLDER,
        )
        .size()
        .x
}

/// O texto numa linha só, cortado com "…" ao passar de `largura`.
fn rotulo_truncado(
    painter: &Painter,
    texto: &str,
    fonte: FontId,
    cor: egui::Color32,
    largura: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(texto.to_owned(), fonte, cor);
    job.wrap = egui::text::TextWrapping::truncate_at_width(largura.max(12.0));
    painter.layout_job(job)
}

/// Como [`selo_pilula`], mas pintado numa posição (borda esquerda, centro vertical).
fn pilula_em(painter: &Painter, esquerda_centro: egui::Pos2, texto: &str, p: &Paleta) {
    let g = painter.layout_no_wrap(texto.to_owned(), FontId::proportional(10.5), p.tinta_suave);
    let caixa = Rect::from_min_size(
        pos2(
            esquerda_centro.x,
            esquerda_centro.y - (g.size().y + 4.0) / 2.0,
        ),
        g.size() + vec2(10.0, 4.0),
    );
    painter.rect_filled(caixa, CornerRadius::same(255), p.superficie_3);
    painter.galley(caixa.min + vec2(5.0, 2.0), g, p.tinta_suave);
}

/// A setinha: para baixo (aberto) ou para a direita (fechado e entrar), em traço, sem fonte.
fn desenhar_seta(painter: &Painter, centro: egui::Pos2, seta: Seta, cor: egui::Color32) {
    let traco = Stroke::new(1.5, cor);
    let pontos = match seta {
        Seta::Nenhuma => return,
        Seta::Aberto => vec![
            centro + vec2(-3.5, -1.5),
            centro + vec2(0.0, 2.0),
            centro + vec2(3.5, -1.5),
        ],
        Seta::Fechado | Seta::Entrar => vec![
            centro + vec2(-1.5, -3.5),
            centro + vec2(2.0, 0.0),
            centro + vec2(-1.5, 3.5),
        ],
    };
    painter.add(Shape::line(pontos, traco));
}

/// "‹ pai": volta um nível no estilo Submenus.
fn linha_de_voltar(
    ui: &mut Ui,
    pai: &str,
    toques: &mut Vec<Toque>,
    p: &Paleta,
    m: &Medidas,
) -> Rect {
    let altura = (m.altura_controle * 0.875).max(24.0);
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), altura), egui::Sense::click());
    if resp.hovered() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(m.raio_m as u8), p.superficie_3);
    }
    // O nome acessível leva o "‹"; o desenho usa o chevron vetorial.
    let texto = format!("‹  {pai}");
    let seta = Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(12.0, 14.0));
    super::glifos::chevron(
        ui.painter(),
        seta,
        super::glifos::Direcao::Esquerda,
        p.tinta,
    );
    let g = rotulo_truncado(
        ui.painter(),
        pai,
        FontId::proportional(13.5),
        p.tinta,
        rect.width() - 36.0,
    );
    let resp = if g.elided {
        resp.on_hover_text(pai)
    } else {
        resp
    };
    ui.painter().galley(
        pos2(rect.left() + 28.0, rect.center().y - g.size().y / 2.0),
        g,
        p.tinta,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &texto));
    if resp.clicked() {
        toques.push(Toque::Voltar);
    }
    rect
}

/// Os dados de um item a desenhar (a linha do modelo, desmontada).
struct ItemDesenhado<'a> {
    chave: &'a str,
    item: &'a navegacao::ItemNavegacao,
    profundidade: usize,
    seta: Seta,
    ativo: bool,
    contem_ativo: bool,
    contagem: Option<u64>,
}

fn item_de_navegacao(
    ui: &mut Ui,
    d: &ItemDesenhado,
    icones: &FamiliaDeIcones,
    toques: &mut Vec<Toque>,
    p: &Paleta,
    m: &Medidas,
) -> (Rect, egui::Response) {
    let item = d.item;
    let (ativo, seta) = (d.ativo, d.seta);
    let habilitado = item.indisponivel.is_none();
    let altura = (m.altura_controle * 0.875).max(24.0);
    let (rect, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), altura), sentido(habilitado));
    let canto = CornerRadius::same(m.raio_m as u8);
    if ativo {
        ui.painter().rect_filled(rect, canto, p.destaque_sutil);
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min + vec2(0.0, 4.0), vec2(3.0, rect.height() - 8.0)),
            CornerRadius::same(1),
            p.destaque,
        );
    } else if d.contem_ativo {
        ui.painter().rect_filled(rect, canto, p.destaque_sutil);
    } else if habilitado && resp.hovered() {
        ui.painter().rect_filled(rect, canto, p.superficie_3);
    }
    let cor = if !habilitado {
        p.tinta_desabilitada
    } else if ativo || d.contem_ativo {
        p.destaque_tinta
    } else {
        p.tinta
    };
    let mut x = rect.left() + 10.0 + 18.0 * d.profundidade as f32;
    if let Some((g, fam)) = icones.glifo_e_familia(&item.icone) {
        let gal = ui
            .painter()
            .layout_no_wrap(g.to_owned(), FontId::new(m.icone_p, fam), cor);
        ui.painter()
            .galley(pos2(x, rect.center().y - gal.size().y / 2.0), gal, cor);
        x += m.icone_p + 8.0;
    }
    let mut direita = rect.right() - 8.0;
    // A zona da setinha, na ponta direita (só nos estilos com setas).
    let zona_da_seta = (seta != Seta::Nenhuma).then(|| {
        let zona = Rect::from_min_max(pos2(rect.right() - 26.0, rect.top()), rect.right_bottom());
        desenhar_seta(ui.painter(), zona.center(), seta, cor);
        direita -= 20.0;
        zona
    });
    // Ação do fim da linha (fechar): aparece com o ponteiro ou o foco no item.
    let zona_da_acao = item.acao_final.as_ref().map(|_| {
        let lado = 18.0;
        let zona = Rect::from_center_size(
            pos2(direita - lado / 2.0, rect.center().y),
            vec2(lado, lado),
        );
        direita -= lado + 4.0;
        zona
    });
    let mostra_acao = habilitado && zona_da_acao.is_some() && (resp.hovered() || resp.has_focus());
    let mut clicou_acao: Option<String> = None;
    if let (Some((icone, id)), Some(zona)) = (&item.acao_final, zona_da_acao)
        && mostra_acao
    {
        let sobre = ui
            .input(|i| i.pointer.hover_pos())
            .is_some_and(|ponteiro| zona.contains(ponteiro));
        let tinta = if sobre { p.tinta } else { p.tinta_suave };
        if sobre {
            ui.painter()
                .rect_filled(zona, CornerRadius::same(m.raio_m as u8), p.superficie_4);
        }
        if icone == "fechar" {
            super::glifos::Glifo::Fechar.pintar(
                ui.painter(),
                Rect::from_center_size(zona.center(), vec2(8.0, 8.0)),
                tinta,
            );
        } else if let Some((g, fam)) = icones.glifo_e_familia(icone) {
            ui.painter().text(
                zona.center(),
                Align2::CENTER_CENTER,
                g,
                FontId::new(m.icone_p, fam),
                tinta,
            );
        }
        if resp.clicked()
            && resp
                .interact_pointer_pos()
                .is_some_and(|pos| zona.contains(pos))
        {
            clicou_acao = Some(id.clone());
        }
    }
    // Bolinha de estado: antes da ação do fim.
    if let Some((tom, _)) = &item.marca {
        let c = crate::tema::TemaAtivo::cor_do_tom(ui.ctx(), *tom);
        ui.painter()
            .circle_filled(pos2(direita - 5.0, rect.center().y), 4.0, c.texto);
        direita -= 16.0;
    }
    if let Some(ind) = &item.indisponivel {
        let selo = ui.painter().layout_no_wrap(
            ind.selo.clone(),
            FontId::proportional(11.0),
            p.tinta_suave,
        );
        let caixa = Rect::from_min_size(
            pos2(
                direita - selo.size().x - 10.0,
                rect.center().y - selo.size().y / 2.0 - 2.0,
            ),
            selo.size() + vec2(10.0, 4.0),
        );
        ui.painter()
            .rect_filled(caixa, CornerRadius::same(255), p.superficie_3);
        ui.painter()
            .galley(caixa.min + vec2(5.0, 2.0), selo, p.tinta_suave);
        direita = caixa.left() - 4.0;
    } else if let Some(n) = d.contagem {
        let texto =
            ui.painter()
                .layout_no_wrap(n.to_string(), FontId::proportional(12.0), p.tinta_suave);
        let largura = texto.size().x;
        ui.painter().galley(
            pos2(direita - largura, rect.center().y - texto.size().y / 2.0),
            texto,
            p.tinta_suave,
        );
        direita -= largura + 6.0;
    }
    // O rótulo ocupa o que sobrou; o que não cabe vira reticências.
    let fonte = if item.monoespacado {
        FontId::monospace(12.5)
    } else {
        FontId::proportional(13.5)
    };
    let mut job = egui::text::LayoutJob::simple(
        item.rotulo.clone(),
        fonte,
        cor,
        (direita - x - 4.0).max(24.0),
    );
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    job.wrap.overflow_character = Some('…');
    let rotulo = ui.painter().layout_job(job);
    let cortado = rotulo.elided;
    ui.painter().galley(
        pos2(x, rect.center().y - rotulo.size().y / 2.0),
        rotulo,
        cor,
    );
    // O nome acessível leva o rótulo e, se houver, o que a bolinha quer dizer.
    let nome = match &item.marca {
        Some((_, dica)) if !dica.is_empty() => format!("{}, {dica}", item.rotulo),
        _ => item.rotulo.clone(),
    };
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Link, habilitado, &nome));
    let resp = match &item.marca {
        Some((_, dica)) if !dica.is_empty() && item.indisponivel.is_none() => {
            resp.on_hover_text(dica)
        }
        _ => resp,
    };
    let resp = match &item.indisponivel {
        Some(ind) => resp.on_hover_text(&ind.motivo),
        None if cortado => resp.on_hover_text(&item.rotulo),
        None => resp,
    };
    if let Some(id) = clicou_acao {
        // O clique no botão do fim executa a Ação e não abre a rota do item.
        pedidos::executar(ui.ctx(), id);
    } else if habilitado && resp.clicked() {
        let na_seta = zona_da_seta
            .zip(resp.interact_pointer_pos())
            .is_some_and(|(z, pos)| z.contains(pos));
        let ctrl = ui.input(|i| i.modifiers.command);
        tocar_no_item(ui.ctx(), d, na_seta, ctrl, toques);
    } else if habilitado && !item.pasta && resp.middle_clicked() {
        pedidos::abrir_flutuante(ui.ctx(), item.rota.clone());
    }
    (rect, resp)
}

/// O que um clique num item faz, por estilo:
/// - sem filhos (ou Plano): abre a rota, como sempre;
/// - Acordeão: a setinha e a pasta abrem/fecham; o item com rota abre a página e, fechado,
///   também se abre;
/// - Submenus: o item com filhos entra neles (e, tendo rota, abre a página também).
fn tocar_no_item(
    ctx: &egui::Context,
    d: &ItemDesenhado,
    na_seta: bool,
    ctrl: bool,
    toques: &mut Vec<Toque>,
) {
    let abrir = |ctx: &egui::Context, rota: &Rota| {
        pedidos::pedir(
            ctx,
            pedidos::pedido_do_clique(rota.clone(), Local::Centro, ctrl),
        );
    };
    match d.seta {
        Seta::Nenhuma => abrir(ctx, &d.item.rota),
        Seta::Aberto | Seta::Fechado => {
            if na_seta || d.item.pasta {
                toques.push(Toque::Alternar {
                    chave: d.chave.to_owned(),
                    padrao: false,
                });
            } else {
                abrir(ctx, &d.item.rota);
                if d.seta == Seta::Fechado {
                    toques.push(Toque::Definir {
                        chave: d.chave.to_owned(),
                        aberto: true,
                    });
                }
            }
        }
        Seta::Entrar => {
            toques.push(Toque::Entrar(d.chave.to_owned()));
            if !d.item.pasta {
                abrir(ctx, &d.item.rota);
            }
        }
    }
}
