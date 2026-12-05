//! Abas de conteúdo: troca entre painéis irmãos, com setas, Home/End e overflow no menu "mais".

use super::comum::{Lado, consumir, largura_do_texto, seta, travar_setas};
use super::menus::{EstadoDoMenu, ItemDeMenu, menu_do_botao};
use crate::componentes::estilo::EstiloDs;
use egui::{Key, Rect, Response, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};
use std::hash::Hash;

/// Opções de [`abas_de_conteudo_com`].
#[derive(Debug, Clone, Copy)]
pub struct OpcoesDeAbas<'a> {
    /// Rótulo do botão de overflow (vem do chamador, para i18n).
    pub rotulo_mais: &'a str,
    /// Índices de abas desabilitadas (não recebem seleção; o motivo é do chamador na dica).
    pub desabilitadas: &'a [usize],
    /// Motivo mostrado no menu "mais" para aba desabilitada (i18n do chamador).
    pub motivo_desabilitada: &'a str,
}

impl Default for OpcoesDeAbas<'_> {
    fn default() -> Self {
        Self {
            rotulo_mais: "Mais",
            desabilitadas: &[],
            motivo_desabilitada: "Indisponível",
        }
    }
}

/// Abas de conteúdo com as opções padrão. `ativa` é o índice da aba selecionada (o app guarda
/// e persiste). A `Response` devolvida marca `changed()` quando a seleção mudou.
pub fn abas_de_conteudo(ui: &mut Ui, ativa: &mut usize, rotulos: &[&str]) -> Response {
    abas_de_conteudo_com(ui, rotulos, ativa, rotulos, OpcoesDeAbas::default())
}

/// Índice de aba válido para restaurar uma preferência salva (último uso) numa lista de
/// `total` abas: `0` se não houver valor ou se ele não existir mais.
#[must_use]
pub fn aba_restaurada(salva: Option<usize>, total: usize) -> usize {
    salva.filter(|i| *i < total).unwrap_or(0)
}

/// Quais abas cabem: sempre inclui a ativa; o resto vai ao menu "mais".
fn visiveis(larguras: &[f32], ativa: usize, disponivel: f32, mais: f32) -> Vec<usize> {
    let total: f32 = larguras.iter().sum();
    if total <= disponivel {
        return (0..larguras.len()).collect();
    }
    let cabe = (disponivel - mais).max(0.0);
    let mut vis = Vec::new();
    let mut soma = 0.0;
    for (i, w) in larguras.iter().enumerate() {
        if soma + w > cabe {
            break;
        }
        soma += w;
        vis.push(i);
    }
    if !vis.contains(&ativa) && ativa < larguras.len() {
        while !vis.is_empty() && soma + larguras[ativa] > cabe {
            if let Some(u) = vis.pop() {
                soma -= larguras[u];
            }
        }
        vis.push(ativa);
    }
    vis
}

/// Abas de conteúdo. `id_salt` separa grupos com os mesmos rótulos.
///
/// Teclado: Tab entra na aba ativa (uma só parada); ←/→ trocam a seleção (que segue o foco),
/// Home/End vão às pontas; Enter/Espaço selecionam a aba com foco. Sem espaço, as abas que não
/// cabem entram no menu do botão "mais"; a ativa nunca some.
pub fn abas_de_conteudo_com(
    ui: &mut Ui,
    id_salt: impl Hash + std::fmt::Debug,
    ativa: &mut usize,
    rotulos: &[&str],
    opcoes: OpcoesDeAbas<'_>,
) -> Response {
    let e = EstiloDs::do_contexto(ui.ctx());
    let id = ui.make_persistent_id(id_salt);
    let alt = e.medidas.altura_controle;
    let fonte = e.fonte_corpo();
    let (barra, mut geral) =
        ui.allocate_exact_size(vec2(ui.available_width(), alt), Sense::hover());
    if rotulos.is_empty() {
        return geral;
    }
    *ativa = (*ativa).min(rotulos.len() - 1);
    let pad = e.medidas.respiro_controle;
    let larguras: Vec<f32> = rotulos
        .iter()
        .map(|r| largura_do_texto(ui, r, fonte.clone()) + 2.0 * pad)
        .collect();
    let larg_mais = largura_do_texto(ui, opcoes.rotulo_mais, fonte.clone()) + 3.0 * pad + 8.0;
    let vis = visiveis(&larguras, *ativa, barra.width(), larg_mais);
    let aba_id = |i: usize| id.with(("aba", i));
    let habilitada = |i: usize| !opcoes.desabilitadas.contains(&i);
    let antes = *ativa;

    // Teclado: só quando a aba ativa tem o foco.
    travar_setas(ui, aba_id(*ativa), true, false);
    if ui.memory(|m| m.has_focus(aba_id(*ativa))) {
        let mut alvo = None;
        let rtl = ui.layout().prefer_right_to_left();
        let (menos, mais) = if rtl {
            (Key::ArrowRight, Key::ArrowLeft)
        } else {
            (Key::ArrowLeft, Key::ArrowRight)
        };
        if consumir(ui, menos) {
            alvo = (0..*ativa).rev().find(|i| habilitada(*i));
        } else if consumir(ui, mais) {
            alvo = (*ativa + 1..rotulos.len()).find(|i| habilitada(*i));
        } else if consumir(ui, Key::Home) {
            alvo = (0..rotulos.len()).find(|i| habilitada(*i));
        } else if consumir(ui, Key::End) {
            alvo = (0..rotulos.len()).rev().find(|i| habilitada(*i));
        }
        if let Some(a) = alvo {
            *ativa = a;
            ui.memory_mut(|m| m.request_focus(aba_id(a)));
        }
    }

    let mut x = barra.left();
    for &i in &vis {
        let r = Rect::from_min_size(pos2(x, barra.top()), vec2(larguras[i], alt));
        x += larguras[i];
        let sel = i == *ativa;
        let ligada = habilitada(i);
        let sense = match (ligada, sel) {
            (false, _) => Sense::hover(),
            (true, true) => Sense::click(),
            (true, false) => Sense::CLICK,
        };
        let resp = ui.interact(r, aba_id(i), sense);
        resp.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, ligada, sel, rotulos[i])
        });
        if resp.clicked() && ligada {
            *ativa = i;
            ui.memory_mut(|m| m.request_focus(aba_id(i)));
        }
        let cor = if !ligada {
            e.cor("button-disabled-fg")
        } else if sel {
            e.cor("tab-active-fg")
        } else if resp.hovered() {
            e.cor("color-text-primary")
        } else {
            e.cor("tab-fg")
        };
        let p = ui.painter();
        if resp.hovered() && ligada && !sel {
            p.rect_filled(
                r.shrink2(vec2(2.0, 4.0)),
                e.raio(2),
                e.cor("button-quiet-hover"),
            );
        }
        p.text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            rotulos[i],
            fonte.clone(),
            cor,
        );
        if sel {
            let y = r.bottom() - e.medidas.largura_foco;
            p.rect_filled(
                Rect::from_min_max(pos2(r.left() + 2.0, y), pos2(r.right() - 2.0, r.bottom())),
                e.raio(1),
                e.cor("tab-indicator"),
            );
        }
        e.desenhar_foco(ui, &resp, e.raio(2));
    }
    ui.painter().hline(
        barra.x_range(),
        barra.bottom(),
        egui::Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
    );

    // Overflow.
    if vis.len() < rotulos.len() {
        let r = Rect::from_min_size(pos2(x, barra.top()), vec2(larg_mais, alt));
        let mid = id.with("mais");
        let resp = ui.interact(r, mid, Sense::click());
        resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, opcoes.rotulo_mais));
        let p = ui.painter();
        if resp.hovered() {
            p.rect_filled(
                r.shrink2(vec2(2.0, 4.0)),
                e.raio(2),
                e.cor("button-quiet-hover"),
            );
        }
        p.text(
            pos2(r.left() + pad, r.center().y),
            egui::Align2::LEFT_CENTER,
            opcoes.rotulo_mais,
            fonte.clone(),
            e.cor("tab-fg"),
        );
        seta(
            p,
            pos2(r.right() - pad - 2.0, r.center().y),
            8.0,
            Lado::Baixo,
            e.cor("tab-fg"),
        );
        e.desenhar_foco(ui, &resp, e.raio(2));
        let mut estado: EstadoDoMenu = ui.data(|d| d.get_temp(mid)).unwrap_or_default();
        let itens: Vec<ItemDeMenu> = (0..rotulos.len())
            .filter(|i| !vis.contains(i))
            .map(|i| {
                let it = ItemDeMenu::acao(i.to_string(), rotulos[i]);
                if habilitada(i) {
                    it
                } else {
                    it.desabilitado(opcoes.motivo_desabilitada)
                }
            })
            .collect();
        if let Some(escolhida) = menu_do_botao(ui, &resp, &mut estado, &itens)
            && let Ok(i) = escolhida.parse::<usize>()
        {
            *ativa = i;
            ui.memory_mut(|m| m.request_focus(aba_id(i)));
        }
        ui.data_mut(|d| d.insert_temp(mid, estado));
    }
    if *ativa != antes {
        geral.mark_changed();
    }
    geral
}
