//! O corpo clássico do Ribbon: grupos com o tamanho que o app declara para cada Ação, redução
//! progressiva quando falta largura e o grupo recolhido num botão que abre um painel. A decisão
//! de qual degrau cada grupo usa é de [`crate::ribbon::reduzir`]; aqui só se mede e se desenha.

use super::{
    Acao, AppCasca, Casca, FamiliaDeIcones, Medidas, Paleta, TamanhoBotao, altura_das_acoes,
    botao_acao, botao_base, dica, lancador, medir_botao, tem_icone,
};
use crate::acoes::TipoAcao;
use crate::casca::Quadro;
use crate::ribbon::{self, Aba, DEGRAU_RECOLHIDO, Grupo, TamanhoAcao};
use egui::{Align, FontId, Frame, Id, Layout, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::collections::HashMap;

/// Espaço entre dois grupos, com o separador no meio: 6 + 1 + 6.
const FOLGA_GRUPOS: f32 = 13.0;
/// Espaço entre colunas de um grupo.
const ESPACO_COLUNAS: f32 = 2.0;
/// Altura do rótulo do grupo, sob as Ações.
const ALTURA_ROTULO: f32 = 16.0;
/// Largura suposta do controle do app até a primeira vez que ele é desenhado.
const LARGURA_CONTROLE_PADRAO: f32 = 120.0;

/// Uma Ação do grupo já resolvida na lista do quadro, com o tamanho declarado.
type Par<'a> = (&'a Acao, TamanhoAcao);

#[derive(Clone, Copy)]
struct Ambiente<'a> {
    icones: &'a FamiliaDeIcones,
    p: &'a Paleta,
    m: &'a Medidas,
}

fn botao_do(t: TamanhoAcao) -> TamanhoBotao {
    match t {
        TamanhoAcao::Grande => TamanhoBotao::Grande,
        TamanhoAcao::Medio => TamanhoBotao::Medio,
        TamanhoAcao::Pequeno => TamanhoBotao::Icone,
    }
}

fn pares<'a>(grupo: &Grupo, q: &'a Quadro) -> Vec<Par<'a>> {
    grupo
        .acoes
        .iter()
        .enumerate()
        .filter_map(|(i, id)| q.acoes.get(id).map(|a| (a, grupo.tamanho_da(i))))
        .collect()
}

/// Só vira "só ícone" a Ação que tem ícone resolvível e cujo estado ou menu não se perderia:
/// a Chave (o interruptor é a informação) e a Ação com menu ou divisão (a seta) ficam Médias.
fn pode_ser_so_icone(acao: &Acao, icones: &FamiliaDeIcones) -> bool {
    tem_icone(icones, &acao.icone)
        && acao.tipo != TipoAcao::Chave
        && acao.itens_do_menu().is_empty()
}

fn colunas_no_degrau(ps: &[Par], degrau: u8, icones: &FamiliaDeIcones) -> Vec<ribbon::Coluna> {
    let tamanhos: Vec<TamanhoAcao> = ps
        .iter()
        .map(|(a, t)| t.no_degrau(degrau).com_icone(pode_ser_so_icone(a, icones)))
        .collect();
    ribbon::colunas(&tamanhos)
}

fn chave(aba: &str, grupo: &Grupo) -> String {
    format!("{aba}/{}", grupo.id)
}

fn chave_do_controle(aba: &str, grupo: &Grupo) -> String {
    format!("{aba}/{}/controle", grupo.id)
}

/// A Ação que representa o grupo recolhido: ícone do grupo (ou o da 1ª Ação) e o rótulo. Leva um
/// menu de mentira só para a medição contar a seta.
fn acao_do_grupo(grupo: &Grupo, ps: &[Par], aberto: bool) -> Acao {
    let icone = grupo
        .icone
        .clone()
        .or_else(|| ps.first().map(|(a, _)| a.icone.clone()))
        .unwrap_or_default();
    let acao = Acao::nova(format!("casca.grupo.{}", grupo.id), grupo.rotulo.clone())
        .icone(icone)
        .menu(&["-"]);
    if aberto { acao.alternancia(true) } else { acao }
}

fn largura_do_rotulo(ui: &Ui, grupo: &Grupo, p: &Paleta) -> f32 {
    let pequeno = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Small)
        .map_or(12.0, |f| f.size);
    ui.painter()
        .layout_no_wrap(
            grupo.rotulo.clone(),
            FontId::proportional(pequeno),
            p.tinta_suave,
        )
        .size()
        .x
        + 8.0
        + if grupo.lancador.is_some() {
            lancador::RESERVA
        } else {
            0.0
        }
}

/// Largura das Ações do grupo (com o controle do app) num degrau de 0 a 2, sem desenhar.
fn largura_do_conteudo(
    ui: &Ui,
    ps: &[Par],
    degrau: u8,
    controle: Option<f32>,
    amb: Ambiente,
) -> f32 {
    let cols = colunas_no_degrau(ps, degrau, amb.icones);
    let mut itens = Vec::new();
    if let Some(c) = controle {
        itens.push(c);
    }
    for col in &cols {
        let tb = botao_do(col.tamanho);
        let w = col
            .indices
            .iter()
            .map(|&i| medir_botao(ui, ps[i].0, tb, amb.icones, amb.p, amb.m).x)
            .fold(0.0, f32::max);
        itens.push(w);
    }
    itens.iter().sum::<f32>() + ESPACO_COLUNAS * itens.len().saturating_sub(1) as f32
}

fn separador(ui: &mut Ui, altura: f32, p: &Paleta) {
    let (r, _) = ui.allocate_exact_size(vec2(FOLGA_GRUPOS, altura), Sense::hover());
    let x = r.center().x;
    ui.painter().line_segment(
        [pos2(x, r.top() + 4.0), pos2(x, r.bottom() - 4.0)],
        Stroke::new(1.0, p.borda),
    );
}

/// O grupo expandido (degrau 0 a 2): controle do app, colunas de Ações e o rótulo embaixo.
#[allow(clippy::too_many_arguments)]
fn desenhar_grupo<A: AppCasca>(
    ui: &mut Ui,
    app: &mut A,
    aba: &str,
    grupo: &Grupo,
    ps: &[Par],
    lancador_acao: Option<&Acao>,
    degrau: u8,
    controle_w: Option<f32>,
    amb: Ambiente,
    altura_acoes: f32,
    pontos: &mut Vec<(String, Rect)>,
    novas: &mut HashMap<String, f32>,
) {
    let conteudo = largura_do_conteudo(ui, ps, degrau, controle_w, amb);
    let total = conteudo.max(largura_do_rotulo(ui, grupo, amb.p));
    let cols = colunas_no_degrau(ps, degrau, amb.icones);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = vec2(ESPACO_COLUNAS, 0.0);
        ui.set_min_width(total);
        ui.horizontal_top(|ui| {
            ui.set_min_height(altura_acoes);
            let folga = ((total - conteudo) / 2.0).floor();
            if folga >= 1.0 {
                ui.add_space(folga - ESPACO_COLUNAS);
            }
            if let Some(c) = &grupo.controle {
                let r = ui.vertical(|ui| app.desenhar_controle_ribbon(ui, c, false));
                novas.insert(chave_do_controle(aba, grupo), r.response.rect.width());
            }
            for col in &cols {
                let tb = botao_do(col.tamanho);
                ui.vertical(|ui| {
                    for &i in &col.indices {
                        let acao = ps[i].0;
                        let r = botao_acao(ui, acao, tb, amb.icones, amb.p, amb.m);
                        if !acao.keytip.is_empty() {
                            pontos.push((acao.keytip.clone(), r.rect));
                        }
                    }
                });
            }
        });
        // Rótulo do grupo centrado sob as Ações (Office).
        let linha = ui.allocate_ui_with_layout(
            vec2(total, ALTURA_ROTULO),
            Layout::top_down(Align::Center),
            |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new(&grupo.rotulo)
                            .small()
                            .color(amb.p.tinta_suave),
                    )
                    .wrap_mode(egui::TextWrapMode::Extend),
                );
            },
        );
        // O lançador fica no canto da mesma linha, à direita do rótulo.
        if let Some(acao) = lancador_acao {
            let id = ui.id().with(("casca.lancador", &grupo.id));
            let r = lancador::desenhar(ui, linha.response.rect, id, acao, amb.p);
            if !acao.keytip.is_empty() {
                pontos.push((acao.keytip.clone(), r.rect));
            }
        }
    });
}

/// O corpo clássico de uma aba. Devolve os KeyTips das Ações desenhadas.
pub(super) fn corpo_classico<A: AppCasca>(
    ui: &mut Ui,
    aba: &Aba,
    recolhido: bool,
    q: &Quadro,
    casca: &mut Casca<A>,
    p: &Paleta,
    m: &Medidas,
) -> Vec<(String, Rect)> {
    let icones = casca.estado.icones.clone();
    let amb = Ambiente {
        icones: &icones,
        p,
        m,
    };
    let ctx = ui.ctx().clone();
    let disponivel = if recolhido {
        ctx.content_rect().right() - ui.max_rect().left() - 12.0
    } else {
        ui.available_width()
    };
    let altura_acoes = altura_das_acoes(ui, m);
    let todos: Vec<Vec<Par>> = aba.grupos.iter().map(|g| pares(g, q)).collect();
    let lancadores: Vec<Option<&Acao>> = aba
        .grupos
        .iter()
        .map(|g| g.lancador.as_ref().and_then(|id| q.acoes.get(id)))
        .collect();

    // O controle do app tem largura fixa: a do último desenho, ou uma suposta na 1ª vez.
    let largura_controle = |casca: &Casca<A>, g: &Grupo| -> Option<f32> {
        g.controle.as_ref().map(|_| {
            casca
                .estado
                .larguras_grupos
                .get(&chave_do_controle(&aba.id, g))
                .copied()
                .unwrap_or(LARGURA_CONTROLE_PADRAO)
        })
    };
    let controles: Vec<Option<f32>> = aba
        .grupos
        .iter()
        .map(|g| largura_controle(casca, g))
        .collect();

    // Larguras de cada grupo em cada degrau, pelo mesmo cálculo do desenho.
    let mut larguras: Vec<[f32; 4]> = Vec::new();
    for (n, (g, ps)) in aba.grupos.iter().zip(&todos).enumerate() {
        let rotulo = largura_do_rotulo(ui, g, p);
        let mut l = [0.0; 4];
        for d in 0..DEGRAU_RECOLHIDO {
            l[d as usize] = largura_do_conteudo(ui, ps, d, controles[n], amb).max(rotulo);
        }
        let sintetica = acao_do_grupo(g, ps, false);
        l[DEGRAU_RECOLHIDO as usize] =
            medir_botao(ui, &sintetica, TamanhoBotao::Grande, &icones, p, m).x;
        larguras.push(l);
    }
    let prioridades: Vec<i32> = aba.grupos.iter().map(|g| g.prioridade).collect();
    let degraus = ribbon::reduzir(&larguras, &prioridades, FOLGA_GRUPOS, disponivel);

    // Um pedido de abrir grupo recolhido (`Pedido::AbrirGrupoRecolhido`) espera o grupo aparecer
    // recolhido; antes disso o painel aberto seria zerado no mesmo quadro.
    if let Some((alvo, restantes)) = casca.estado.ribbon.grupo_pedido.clone() {
        let recolhido = aba
            .grupos
            .iter()
            .zip(&degraus)
            .any(|(g, d)| *d >= DEGRAU_RECOLHIDO && chave(&aba.id, g) == alvo);
        if recolhido {
            casca.estado.ribbon.grupo_aberto = Some(alvo);
            casca.estado.ribbon.grupo_pedido = None;
        } else if restantes <= 1 {
            casca.estado.ribbon.grupo_pedido = None;
        } else {
            casca.estado.ribbon.grupo_pedido = Some((alvo, restantes - 1));
            ctx.request_repaint();
        }
    }
    let aberto = casca.estado.ribbon.grupo_aberto.clone();
    let mut pontos = Vec::new();
    let mut novas = HashMap::new();
    let mut clique: Option<String> = None;
    let mut ancora: Option<(usize, Rect)> = None;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        for (n, grupo) in aba.grupos.iter().enumerate() {
            if n > 0 {
                separador(ui, altura_acoes + ALTURA_ROTULO, p);
            }
            let ps = &todos[n];
            if degraus[n] < DEGRAU_RECOLHIDO {
                desenhar_grupo(
                    ui,
                    &mut casca.app,
                    &aba.id,
                    grupo,
                    ps,
                    lancadores[n],
                    degraus[n],
                    controles[n],
                    amb,
                    altura_acoes,
                    &mut pontos,
                    &mut novas,
                );
                continue;
            }
            let minha = chave(&aba.id, grupo);
            let esta_aberto = aberto.as_deref() == Some(minha.as_str());
            let sintetica = acao_do_grupo(grupo, ps, esta_aberto);
            ui.vertical(|ui| {
                let (rect, resp) =
                    botao_base(ui, &sintetica, TamanhoBotao::Grande, &icones, p, m, true);
                ui.add_space(ALTURA_ROTULO);
                let resp = dica::dica_rica(
                    resp,
                    dica::ConteudoDica::do_grupo(
                        &grupo.rotulo,
                        &crate::i18n::TextosFixos::do_contexto(ui.ctx()),
                    ),
                    *p,
                );
                if resp.clicked() {
                    clique = Some(minha.clone());
                }
                if esta_aberto {
                    ancora = Some((n, rect));
                }
            });
        }
    });

    if let Some(minha) = clique {
        casca.estado.ribbon.grupo_aberto =
            (aberto.as_deref() != Some(minha.as_str())).then_some(minha);
    }

    // O painel do grupo recolhido: o grupo inteiro, no degrau declarado, logo abaixo do botão.
    match (aberto.as_deref(), ancora) {
        (Some(chave_aberta), Some((n, botao))) => {
            let grupo = &aba.grupos[n];
            let ps = &todos[n];
            let area = egui::Area::new(Id::new(("casca.ribbon.grupo", chave_aberta)))
                .order(egui::Order::Foreground)
                .fixed_pos(botao.left_bottom() + vec2(0.0, 2.0))
                .show(&ctx, |ui| {
                    Frame::popup(ui.style())
                        .fill(p.superficie_2)
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 0.0;
                            desenhar_grupo(
                                ui,
                                &mut casca.app,
                                &aba.id,
                                grupo,
                                ps,
                                lancadores[n],
                                0,
                                controles[n],
                                amb,
                                altura_acoes,
                                &mut pontos,
                                &mut novas,
                            );
                        });
                });
            let rect = area.response.rect;
            ctx.data_mut(|d| d.insert_temp(Id::new("casca.painel-grupo"), rect));
            let no_botao = ctx
                .input(|i| i.pointer.interact_pos())
                .is_some_and(|pos| botao.contains(pos));
            let esc = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
            if esc || (area.response.clicked_elsewhere() && !no_botao) {
                casca.estado.ribbon.grupo_aberto = None;
            }
        }
        (Some(chave_aberta), None) if chave_aberta.starts_with(&format!("{}/", aba.id)) => {
            // O grupo deixou de estar recolhido (a janela cresceu): o painel não faz mais sentido.
            casca.estado.ribbon.grupo_aberto = None;
        }
        _ => {}
    }

    if novas.iter().any(|(k, v)| {
        casca
            .estado
            .larguras_grupos
            .get(k)
            .is_none_or(|a| (a - v).abs() > 0.5)
    }) {
        // A largura de um controle mudou: o próximo quadro reparte o espaço com a nova medida.
        ctx.request_repaint();
    }
    casca.estado.larguras_grupos.extend(novas);
    pontos
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn acao_sem_icone_nunca_vira_so_icone_na_reducao() {
        let com = Acao::nova("a", "Abrir").icone("abrir");
        let sem = Acao::nova("b", "Rotular");
        let desconhecido = Acao::nova("c", "Outro").icone("nao-existe");
        let chave = Acao::nova("d", "Vigia")
            .icone("atualizar")
            .chave(crate::acoes::EstadoChave::Ligada);
        let com_menu = Acao::nova("e", "Estado").icone("filtrar").menu(&["a"]);
        let ps: Vec<Par> = vec![
            (&com, TamanhoAcao::Grande),
            (&sem, TamanhoAcao::Grande),
            (&desconhecido, TamanhoAcao::Pequeno),
            (&chave, TamanhoAcao::Grande),
            (&com_menu, TamanhoAcao::Grande),
        ];
        let icones = FamiliaDeIcones::base();
        let tams = |d: u8| -> Vec<TamanhoAcao> {
            colunas_no_degrau(&ps, d, &icones)
                .iter()
                .flat_map(|c| c.indices.iter().map(move |&i| (i, c.tamanho)))
                .map(|(_, t)| t)
                .collect()
        };
        assert_eq!(tams(0)[0], TamanhoAcao::Grande);
        // No degrau 2 só o ícone resolvível vira Pequeno; os sem ícone ficam Médios.
        let d2 = colunas_no_degrau(&ps, 2, &icones);
        assert_eq!(d2[0].tamanho, TamanhoAcao::Pequeno);
        // Sem ícone, Chave e Ação com menu ficam Médias: o rótulo, o interruptor e a seta
        // continuam à vista.
        assert!(d2[1..].iter().all(|c| c.tamanho == TamanhoAcao::Medio));
        assert_eq!(d2[1..].iter().map(|c| c.indices.len()).sum::<usize>(), 4);
    }
}
