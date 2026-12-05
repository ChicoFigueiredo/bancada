//! Árvore simples navegável por teclado (sem arraste; para reordenar use `linha_de_arvore`).

use super::comum::{Lado, consumir, fundo_da_linha, seta, texto_esq, travar_setas};
use crate::componentes::estilo::EstiloDs;
use egui::{Id, Key, Rect, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};
use std::collections::HashSet;
use std::hash::Hash;

/// Um nó da árvore (os dados são do app).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoSimples {
    /// Identidade estável.
    pub id: String,
    /// Rótulo.
    pub rotulo: String,
    /// Filhos.
    pub filhos: Vec<NoSimples>,
}

impl NoSimples {
    /// Folha.
    pub fn folha(id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            filhos: Vec::new(),
        }
    }

    /// Nó com filhos.
    pub fn pai(id: impl Into<String>, rotulo: impl Into<String>, filhos: Vec<NoSimples>) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            filhos,
        }
    }
}

/// O estado da árvore, do app.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoDaArvore {
    /// Ids dos nós abertos.
    pub expandidos: HashSet<String>,
    /// Id do nó selecionado (e com o foco roving).
    pub selecionado: Option<String>,
}

/// O que aconteceu na árvore neste quadro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventoDaArvore {
    /// A seleção mudou para este nó.
    Selecionou(String),
    /// O nó abriu.
    Expandiu(String),
    /// O nó fechou.
    Recolheu(String),
    /// Enter, Espaço ou duplo clique no nó (abrir o item).
    Ativou(String),
}

struct Linha<'a> {
    no: &'a NoSimples,
    nivel: usize,
    pai: Option<usize>,
}

fn achatar<'a>(
    nos: &'a [NoSimples],
    est: &EstadoDaArvore,
    nivel: usize,
    pai: Option<usize>,
    saida: &mut Vec<Linha<'a>>,
) {
    for n in nos {
        let idx = saida.len();
        saida.push(Linha { no: n, nivel, pai });
        if !n.filhos.is_empty() && est.expandidos.contains(&n.id) {
            achatar(&n.filhos, est, nivel + 1, Some(idx), saida);
        }
    }
}

/// Árvore simples. Uma parada de Tab (o nó selecionado); ↑/↓ movem, → abre ou entra no
/// primeiro filho, ← fecha ou volta ao pai, Home/End, Enter/Espaço ativam; o clique seleciona e
/// o clique na seta (ou duplo clique) abre e fecha. Devolve o último evento do quadro.
pub fn arvore_simples(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    nos: &[NoSimples],
    estado: &mut EstadoDaArvore,
) -> Option<EventoDaArvore> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let base = ui.make_persistent_id(id_salt);
    let mut linhas = Vec::new();
    achatar(nos, estado, 0, None, &mut linhas);
    if linhas.is_empty() {
        return None;
    }
    let id_de = |n: &NoSimples| base.with(&n.id);
    let mut atual = estado
        .selecionado
        .as_ref()
        .and_then(|s| linhas.iter().position(|l| &l.no.id == s));
    let foco_idx = atual.unwrap_or(0);
    let mut evento = None;
    let mut pedir_foco: Option<Id> = None;

    // Teclado.
    let id_foco = id_de(linhas[foco_idx].no);
    travar_setas(ui, id_foco, true, true);
    if ui.memory(|m| m.has_focus(id_foco)) {
        let l = &linhas[foco_idx];
        let tem_filhos = !l.no.filhos.is_empty();
        let aberto = estado.expandidos.contains(&l.no.id);
        let mut alvo = None;
        if consumir(ui, Key::ArrowDown) {
            alvo = Some((foco_idx + 1).min(linhas.len() - 1));
        } else if consumir(ui, Key::ArrowUp) {
            alvo = Some(foco_idx.saturating_sub(1));
        } else if consumir(ui, Key::Home) {
            alvo = Some(0);
        } else if consumir(ui, Key::End) {
            alvo = Some(linhas.len() - 1);
        } else if consumir(ui, Key::ArrowRight) {
            if tem_filhos && !aberto {
                estado.expandidos.insert(l.no.id.clone());
                evento = Some(EventoDaArvore::Expandiu(l.no.id.clone()));
            } else if tem_filhos {
                alvo = Some(foco_idx + 1);
            }
        } else if consumir(ui, Key::ArrowLeft) {
            if tem_filhos && aberto {
                estado.expandidos.remove(&l.no.id);
                evento = Some(EventoDaArvore::Recolheu(l.no.id.clone()));
            } else {
                alvo = l.pai;
            }
        }
        if let Some(a) = alvo.filter(|a| *a != foco_idx) {
            atual = Some(a);
            estado.selecionado = Some(linhas[a].no.id.clone());
            pedir_foco = Some(id_de(linhas[a].no));
            evento = Some(EventoDaArvore::Selecionou(linhas[a].no.id.clone()));
        }
    }

    let alt = e.medidas.altura_linha;
    let recuo = e.medidas.icone_g + e.medidas.vao;
    let fonte = e.fonte_corpo();
    for (i, l) in linhas.iter().enumerate() {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), alt), Sense::hover());
        let sel = atual == Some(i);
        let rid = id_de(l.no);
        let sense = if i == foco_idx {
            Sense::click()
        } else {
            Sense::CLICK
        };
        let resp = ui.interact(rect, rid, sense);
        let tem_filhos = !l.no.filhos.is_empty();
        let aberto = estado.expandidos.contains(&l.no.id);
        resp.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, true, sel, &l.no.rotulo)
        });
        let seta_rect = Rect::from_min_size(
            pos2(
                rect.left() + e.medidas.vao + l.nivel as f32 * recuo,
                rect.top(),
            ),
            vec2(recuo, alt),
        );
        if resp.clicked() || resp.double_clicked() {
            ui.memory_mut(|m| m.request_focus(rid));
            let na_seta = tem_filhos
                && resp
                    .interact_pointer_pos()
                    .is_some_and(|p| seta_rect.contains(p));
            if na_seta || resp.double_clicked() {
                if aberto {
                    estado.expandidos.remove(&l.no.id);
                    evento = Some(EventoDaArvore::Recolheu(l.no.id.clone()));
                } else if tem_filhos {
                    estado.expandidos.insert(l.no.id.clone());
                    evento = Some(EventoDaArvore::Expandiu(l.no.id.clone()));
                }
            }
            if estado.selecionado.as_deref() != Some(&l.no.id) {
                estado.selecionado = Some(l.no.id.clone());
                evento = Some(EventoDaArvore::Selecionou(l.no.id.clone()));
            }
            if resp.double_clicked() || (resp.clicked() && resp.interact_pointer_pos().is_none()) {
                evento = Some(EventoDaArvore::Ativou(l.no.id.clone()));
            }
        }
        let p = ui.painter();
        fundo_da_linha(p, &e, rect, sel, resp.hovered());
        let cor = e.cor("color-text-primary");
        if tem_filhos {
            seta(
                p,
                seta_rect.center(),
                8.0,
                if aberto { Lado::Baixo } else { Lado::Direita },
                e.cor("color-text-secondary"),
            );
        }
        texto_esq(
            p,
            seta_rect.right() + e.medidas.vao,
            rect.center().y,
            &l.no.rotulo,
            fonte.clone(),
            cor,
        );
        e.desenhar_foco(ui, &resp, e.raio(2));
    }
    if let Some(f) = pedir_foco {
        ui.memory_mut(|m| m.request_focus(f));
    }
    evento
}
