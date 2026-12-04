//! A vista Arquivo (§7.4): ocupa toda a área de trabalho abaixo da barra de título (a moldura e
//! os controles dela continuam), com a navegação à esquerda e o conteúdo da opção à direita.
//!
//! A navegação lista, nesta ordem: as operações comuns que o app declara como Ações (`arquivo.novo`,
//! `arquivo.abrir`, `arquivo.recentes`, `arquivo.salvar`, `arquivo.salvar-como`,
//! `arquivo.importar`, `arquivo.exportar`, `arquivo.imprimir`, ver
//! [`crate::comandos_comuns::arquivo`]) e as seções de bastidores
//! ([`crate::AppCasca::secoes_bastidores`]). As operações usam o rótulo, o ícone, o atalho e a
//! disponibilidade (com o motivo na dica) da própria Ação. O conteúdo de cada opção é
//! `AppCasca::desenhar_bastidores(ui, id)`; numa operação em que o app não desenha nada, a casca
//! mostra o resumo da Ação com um botão que a executa e volta ao documento. Ativar com clique ou
//! Enter uma operação sem conteúdo do app a executa direto.
//!
//! Sem operações nem seções, a casca oferece só a Aparência (Tema, Densidade e Escala).
//!
//! Em largura menor que [`LARGURA_PARA_RECOLHER`] a navegação vira um trilho só de ícones, com o
//! nome na dica; todas as opções continuam à mão. Setas, Home e End movem a seleção; Voltar ou
//! Escape fecham a vista com o documento intacto e o foco volta a quem a abriu (a guia Arquivo,
//! ou o controle que tinha o foco).

use super::{Quadro, botao_voltar_dos_bastidores, dica, glifos, opcoes_de_aparencia};
use crate::app::{AppCasca, Tom};
use crate::casca::Casca;
use crate::comandos_comuns::{self, arquivo};
use crate::overlays::{self, Camada, Overlay};
use crate::pedidos::{self, Pedido};
use egui::{
    Align2, Context, CornerRadius, FontId, Frame, Id, Margin, Rect, Sense, Stroke, Ui, pos2, vec2,
};
use std::sync::Arc;

/// Abaixo desta largura a navegação vira um trilho de ícones.
pub const LARGURA_PARA_RECOLHER: f32 = 720.0;
const LARGURA_NAVEGACAO: f32 = 232.0;
const LARGURA_TRILHO: f32 = 52.0;
/// Id da seção que a casca oferece quando o app não tem nenhuma opção.
const APARENCIA: &str = "casca.arquivo.aparencia";

/// O id do overlay da vista na pilha de [`crate::overlays`].
pub(crate) fn id_do_overlay() -> Id {
    Id::new("casca.arquivo")
}

fn id_do_item(id: &str) -> Id {
    Id::new(("casca.arquivo.item", id))
}

fn id_foco_inicial() -> Id {
    Id::new("casca.arquivo.foco-inicial")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tipo {
    Operacao,
    Secao,
    Aparencia,
}

#[derive(Debug, Clone)]
struct Item {
    id: String,
    rotulo: String,
    icone: String,
    atalho: String,
    dica: String,
    motivo: Option<String>,
    tipo: Tipo,
}

impl Item {
    fn habilitado(&self) -> bool {
        self.motivo.is_none()
    }
}

fn itens<A: AppCasca>(casca: &Casca<A>, q: &Quadro) -> Vec<Item> {
    let t = &casca.estado.textos;
    let mut itens = Vec::new();
    for id in arquivo::TODAS {
        let Some(acao) = q.acoes.get(id) else {
            continue;
        };
        let (icone, chave) = comandos_comuns::dados_de_arquivo(id).unwrap_or(("", ""));
        itens.push(Item {
            id: id.to_owned(),
            rotulo: if acao.rotulo.is_empty() {
                t.t(chave)
            } else {
                acao.rotulo.clone()
            },
            icone: if acao.icone.is_empty() {
                icone.to_owned()
            } else {
                acao.icone.clone()
            },
            atalho: acao.atalho.map(|a| a.to_string()).unwrap_or_default(),
            dica: acao.dica.clone(),
            motivo: acao.motivo().map(str::to_owned),
            tipo: Tipo::Operacao,
        });
    }
    for s in casca.app.secoes_bastidores() {
        itens.push(Item {
            id: s.id,
            rotulo: s.rotulo,
            icone: s.icone,
            atalho: String::new(),
            dica: String::new(),
            motivo: None,
            tipo: Tipo::Secao,
        });
    }
    if itens.is_empty() {
        itens.push(Item {
            id: APARENCIA.to_owned(),
            rotulo: t.t("casca-arquivo-aparencia"),
            icone: String::new(),
            atalho: String::new(),
            dica: String::new(),
            motivo: None,
            tipo: Tipo::Aparencia,
        });
    }
    itens
}

/// Detecta a abertura e o fechamento da vista (por qualquer caminho: guia, KeyTip, pedido,
/// Escape, Voltar, rota aberta) para guardar o foco de origem, registrar o overlay e devolver o
/// foco ao fechar.
pub(super) fn transicoes<A: AppCasca>(casca: &mut Casca<A>, ctx: &Context) {
    let aberto = casca.estado.ribbon.bastidores_abertos;
    let visto = casca.estado.ribbon.arquivo_visto_aberto;
    if aberto && !visto {
        let origem = casca
            .estado
            .ribbon
            .origem_foco
            .take()
            .or_else(|| ctx.memory(|m| m.focused()));
        casca.estado.ribbon.origem_foco = origem;
        casca.estado.keytips.fechar();
        let mut overlay = Overlay::novo(Camada::Modal, id_do_overlay()).sem_captura();
        if let Some(o) = origem {
            overlay = overlay.acionador(o);
        }
        overlays::abrir(ctx, overlay);
        ctx.data_mut(|d| d.insert_temp(id_foco_inicial(), true));
    } else if !aberto && visto {
        // Já fechado pelo Escape do gestor? Então o foco já voltou.
        overlays::fechar(ctx, id_do_overlay());
        casca.estado.ribbon.origem_foco = None;
    }
    casca.estado.ribbon.arquivo_visto_aberto = aberto;
}

/// Uma linha da navegação. `estreito`: só o ícone, centralizado.
fn linha(
    ui: &mut Ui,
    item: &Item,
    selecionado: bool,
    estreito: bool,
    icones: &crate::icones::FamiliaDeIcones,
    tema: &crate::tema::TemaAtivo,
) -> egui::Response {
    let (p, m) = (tema.paleta, tema.medidas);
    let (rect, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), m.altura_controle),
        Sense::hover(),
    );
    let resp = ui.interact(rect, id_do_item(&item.id), Sense::click());
    // As setas verticais são da vista (movem a seleção), não do foco espacial do egui.
    ui.ctx().memory_mut(|m| {
        m.set_focus_lock_filter(
            resp.id,
            egui::EventFilter {
                vertical_arrows: true,
                ..Default::default()
            },
        )
    });
    let cor = if item.habilitado() {
        p.sobre_destaque
    } else {
        p.sobre_destaque.gamma_multiply(0.6)
    };
    let canto = CornerRadius::same(m.raio_m as u8);
    if selecionado || resp.hovered() {
        ui.painter().rect_filled(rect, canto, p.destaque_hover);
    }
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.shrink(1.0),
            canto,
            Stroke::new(2.0, p.sobre_destaque),
            egui::StrokeKind::Inside,
        );
    }
    let glifo = icones.glifo_e_familia(&item.icone);
    let mut x = rect.left() + 10.0;
    if estreito {
        let centro = rect.center();
        match glifo {
            Some((g, fam)) => {
                let gal = ui
                    .painter()
                    .layout_no_wrap(g.to_owned(), FontId::new(18.0, fam), cor);
                ui.painter().galley(centro - gal.size() / 2.0, gal, cor);
            }
            None => {
                let inicial: String = item.rotulo.chars().take(1).collect();
                ui.painter().text(
                    centro,
                    Align2::CENTER_CENTER,
                    inicial,
                    FontId::proportional(16.0),
                    cor,
                );
            }
        }
    } else {
        if let Some((g, fam)) = glifo {
            let gal = ui
                .painter()
                .layout_no_wrap(g.to_owned(), FontId::new(14.0, fam), cor);
            let larg = gal.size().x;
            ui.painter()
                .galley(pos2(x, rect.center().y - gal.size().y / 2.0), gal, cor);
            x += larg.max(14.0) + 8.0;
        } else if !item.icone.is_empty() {
            x += 22.0;
        }
        let mut fonte = FontId::proportional(14.0);
        if selecionado {
            fonte.size += 0.5;
        }
        ui.painter().text(
            pos2(x, rect.center().y),
            Align2::LEFT_CENTER,
            &item.rotulo,
            fonte,
            cor,
        );
        if !item.atalho.is_empty() {
            ui.painter().text(
                pos2(rect.right() - 10.0, rect.center().y),
                Align2::RIGHT_CENTER,
                &item.atalho,
                FontId::proportional(11.5),
                cor.gamma_multiply(0.8),
            );
        }
    }
    let nome = item.rotulo.clone();
    let (habilitado, marcado) = (item.habilitado(), selecionado);
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            habilitado,
            marcado,
            &nome,
        )
    });
    // Dica: o nome no trilho, e sempre o motivo de uma operação indisponível.
    if estreito || item.motivo.is_some() || !item.dica.is_empty() {
        let mut c = dica::ConteudoDica::novo(&item.rotulo)
            .atalho(&item.atalho)
            .descricao(&item.dica);
        if let Some(motivo) = &item.motivo {
            c = c.motivo(Tom::Aviso, motivo);
        }
        return dica::dica_rica(resp, c, p);
    }
    resp
}

/// O botão Voltar do trilho estreito: só a seta.
fn voltar_estreito(ui: &mut Ui, rotulo: &str, p: &crate::tema::Paleta) -> egui::Response {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let resp = ui.interact(rect, Id::new("casca.arquivo.voltar"), Sense::click());
    if resp.hovered() || resp.has_focus() {
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), p.destaque_hover);
    }
    glifos::seta(
        ui.painter(),
        Rect::from_center_size(rect.center(), vec2(16.0, 16.0)),
        glifos::Direcao::Esquerda,
        p.sobre_destaque,
    );
    let nome = rotulo.to_owned();
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, &nome));
    dica::dica_rica(resp, dica::ConteudoDica::novo(rotulo), *p)
}

/// O painel padrão de uma operação em que o app não desenhou nada. Devolve `true` se o botão
/// foi clicado.
fn painel_padrao(ui: &mut Ui, item: &Item, rotulo_do_botao: &str) -> bool {
    ui.heading(&item.rotulo);
    if !item.dica.is_empty() {
        ui.label(&item.dica);
    }
    if let Some(motivo) = &item.motivo {
        crate::tema::faixa_de_tom(ui, Tom::Aviso, motivo);
    }
    ui.add_space(8.0);
    ui.add_enabled(item.habilitado(), egui::Button::new(rotulo_do_botao))
        .clicked()
}

/// A vista Arquivo, no lugar do centro, da navegação e do dock.
pub(super) fn desenhar<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui, q: &Quadro) {
    let ctx = ui.ctx().clone();
    let tema = Arc::clone(&casca.estado.tema);
    let p = tema.paleta;
    let icones = casca.estado.icones.clone();
    let itens = itens(casca, q);
    let mut selecionado = casca
        .estado
        .secao_bastidores
        .clone()
        .filter(|s| itens.iter().any(|i| &i.id == s))
        .or_else(|| itens.first().map(|i| i.id.clone()));

    // Teclado: setas, Home e End movem a seleção e o foco entre as opções.
    let foco = itens
        .iter()
        .position(|i| ctx.memory(|m| m.has_focus(id_do_item(&i.id))));
    if let Some(i) = foco {
        let ultimo = itens.len() - 1;
        let destino = ctx.input_mut(|inp| {
            use egui::{Key, Modifiers};
            if inp.consume_key(Modifiers::NONE, Key::ArrowDown) {
                Some((i + 1).min(ultimo))
            } else if inp.consume_key(Modifiers::NONE, Key::ArrowUp) {
                Some(i.saturating_sub(1))
            } else if inp.consume_key(Modifiers::NONE, Key::Home) {
                Some(0)
            } else if inp.consume_key(Modifiers::NONE, Key::End) {
                Some(ultimo)
            } else {
                None
            }
        });
        if let Some(d) = destino {
            selecionado = Some(itens[d].id.clone());
            ctx.memory_mut(|m| m.request_focus(id_do_item(&itens[d].id)));
        }
    }
    // Na abertura, o foco vai para a opção selecionada.
    if ctx
        .data_mut(|d| d.remove_temp::<bool>(id_foco_inicial()))
        .unwrap_or(false)
        && let Some(s) = &selecionado
    {
        ctx.memory_mut(|m| m.request_focus(id_do_item(s)));
    }

    let estreito = ui.available_width() < LARGURA_PARA_RECOLHER;
    let voltar = casca.estado.textos.t("casca-bastidores-voltar");
    let nav_nome = casca.estado.textos.t("casca-arquivo-navegacao");
    let mut fechar = false;
    let mut ativar: Option<String> = None;
    let mut executar_e_fechar: Option<String> = None;

    egui::CentralPanel::default()
        .frame(Frame::new().fill(p.superficie_1))
        .show(ui, |ui| {
            egui::Panel::left("casca.arquivo.menu")
                .exact_size(if estreito {
                    LARGURA_TRILHO
                } else {
                    LARGURA_NAVEGACAO
                })
                .frame(
                    Frame::new()
                        .fill(p.destaque)
                        .inner_margin(Margin::same(if estreito { 4 } else { 8 })),
                )
                .show(ui, |ui| {
                    let r = if estreito {
                        voltar_estreito(ui, &voltar, &p)
                    } else {
                        botao_voltar_dos_bastidores(ui, &icones, &voltar, p.sobre_destaque)
                    };
                    if r.clicked() {
                        fechar = true;
                    }
                    ui.add_space(if estreito { 8.0 } else { 12.0 });
                    ui.spacing_mut().item_spacing.y = 2.0;
                    let mut anterior = None;
                    for item in &itens {
                        if anterior == Some(Tipo::Operacao) && item.tipo != Tipo::Operacao {
                            ui.add_space(6.0);
                            let (r, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 1.0),
                                Sense::hover(),
                            );
                            ui.painter()
                                .rect_filled(r, 0.0, p.sobre_destaque.gamma_multiply(0.3));
                            ui.add_space(6.0);
                        }
                        anterior = Some(item.tipo);
                        let sel = selecionado.as_deref() == Some(item.id.as_str());
                        let r = linha(ui, item, sel, estreito, &icones, &tema);
                        if r.clicked() {
                            selecionado = Some(item.id.clone());
                            ativar = Some(item.id.clone());
                        }
                    }
                    let _ = &nav_nome;
                });
            egui::CentralPanel::default()
                .frame(
                    Frame::new()
                        .fill(p.superficie_1)
                        .inner_margin(Margin::same(24)),
                )
                .show(ui, |ui| {
                    let Some(id) = selecionado.clone() else {
                        return;
                    };
                    let Some(item) = itens.iter().find(|i| i.id == id).cloned() else {
                        return;
                    };
                    egui::ScrollArea::vertical()
                        .auto_shrink(false)
                        .show(ui, |ui| match item.tipo {
                            Tipo::Aparencia => {
                                ui.heading(&item.rotulo);
                                opcoes_de_aparencia(ui, &casca.estado.textos);
                            }
                            Tipo::Secao => casca.app.desenhar_bastidores(ui, &id),
                            Tipo::Operacao => {
                                // Se o app não desenhou nada, a casca mostra o resumo da Ação.
                                let r = ui.scope(|ui| casca.app.desenhar_bastidores(ui, &id));
                                let do_app = r.response.rect.height() > 0.5;
                                if !do_app {
                                    let botao = casca
                                        .estado
                                        .textos
                                        .t_com("casca-arquivo-executar", &[("acao", &item.rotulo)]);
                                    if painel_padrao(ui, &item, &botao)
                                        || (ativar.as_deref() == Some(id.as_str())
                                            && item.habilitado())
                                    {
                                        executar_e_fechar = Some(id.clone());
                                    }
                                }
                            }
                        });
                });
        });

    casca.estado.secao_bastidores = selecionado;
    if let Some(id) = executar_e_fechar {
        pedidos::executar(&ctx, id);
        fechar = true;
    }
    if fechar {
        pedidos::pedir(&ctx, Pedido::FecharBastidores);
    }
}
