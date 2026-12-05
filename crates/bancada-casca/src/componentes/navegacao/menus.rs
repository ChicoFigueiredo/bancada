//! Menu contextual e menu aninhado (submenus à direita ou à esquerda, conforme a borda), com
//! teclado completo. O menu é dirigido por dados ([`ItemDeMenu`]) e o estado é do app
//! ([`EstadoDoMenu`]); cada nível desenha numa camada própria acima do conteúdo e entra na pilha
//! de overlays (`Camada::Menu`) para a dica não abrir por baixo e o foco voltar ao acionador.

use super::comum::{Lado, consumir, seta};
use crate::componentes::estilo::EstiloDs;
use crate::overlays::{self, Camada, Overlay};
use egui::{
    Align2, Area, Context, Id, Key, LayerId, Order, PointerButton, Pos2, Rect, Response, Sense, Ui,
    Vec2, WidgetInfo, WidgetType, pos2, vec2,
};

/// Uma ação de menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AcaoDeMenu {
    /// Identidade devolvida quando a ação é acionada.
    pub id: String,
    /// Rótulo.
    pub rotulo: String,
    /// Atalho, só como texto (o app registra o atalho de verdade).
    pub atalho: Option<String>,
    /// `Some` mostra uma marca de seleção (marcado ou não).
    pub marcado: Option<bool>,
    /// `Some(motivo)`: desabilitada; o motivo aparece na dica e na descrição acessível.
    pub desabilitado: Option<String>,
    /// Ação destrutiva (cor de perigo).
    pub perigo: bool,
}

/// Um item de menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemDeMenu {
    /// Ação acionável.
    Acao(AcaoDeMenu),
    /// Linha divisória entre grupos.
    Separador,
    /// Título de grupo (não navegável).
    Titulo(String),
    /// Submenu.
    Submenu {
        /// Rótulo.
        rotulo: String,
        /// Itens do submenu.
        itens: Vec<ItemDeMenu>,
        /// Motivo de estar desabilitado.
        desabilitado: Option<String>,
    },
}

impl ItemDeMenu {
    /// Ação com `id` e rótulo.
    pub fn acao(id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        Self::Acao(AcaoDeMenu {
            id: id.into(),
            rotulo: rotulo.into(),
            atalho: None,
            marcado: None,
            desabilitado: None,
            perigo: false,
        })
    }

    /// Submenu com rótulo e itens.
    pub fn submenu(rotulo: impl Into<String>, itens: Vec<ItemDeMenu>) -> Self {
        Self::Submenu {
            rotulo: rotulo.into(),
            itens,
            desabilitado: None,
        }
    }

    /// Mostra o atalho (só texto).
    #[must_use]
    pub fn atalho(mut self, atalho: impl Into<String>) -> Self {
        if let Self::Acao(a) = &mut self {
            a.atalho = Some(atalho.into());
        }
        self
    }

    /// Mostra a marca de seleção.
    #[must_use]
    pub fn marcado(mut self, marcado: bool) -> Self {
        if let Self::Acao(a) = &mut self {
            a.marcado = Some(marcado);
        }
        self
    }

    /// Desabilita com o motivo.
    #[must_use]
    pub fn desabilitado(mut self, motivo: impl Into<String>) -> Self {
        match &mut self {
            Self::Acao(a) => a.desabilitado = Some(motivo.into()),
            Self::Submenu { desabilitado, .. } => *desabilitado = Some(motivo.into()),
            _ => {}
        }
        self
    }

    /// Marca como destrutiva.
    #[must_use]
    pub fn perigo(mut self) -> Self {
        if let Self::Acao(a) = &mut self {
            a.perigo = true;
        }
        self
    }

    fn navegavel(&self) -> bool {
        matches!(self, Self::Acao(_) | Self::Submenu { .. })
    }

    fn habilitado(&self) -> bool {
        match self {
            Self::Acao(a) => a.desabilitado.is_none(),
            Self::Submenu { desabilitado, .. } => desabilitado.is_none(),
            _ => false,
        }
    }

    fn rotulo(&self) -> &str {
        match self {
            Self::Acao(a) => &a.rotulo,
            Self::Submenu { rotulo, .. } | Self::Titulo(rotulo) => rotulo,
            Self::Separador => "",
        }
    }
}

/// O estado de um menu: aberto ou não, onde, e qual item está destacado. O app o guarda.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct EstadoDoMenu {
    aberto: bool,
    pos: Pos2,
    /// Índices dos submenus abertos, do nível 0 para dentro.
    abertos: Vec<usize>,
    /// Item destacado no nível mais interno.
    ativo: Option<usize>,
    /// Abriu por teclado: destaca o primeiro item na primeira vez.
    pendente_primeiro: bool,
    acionador: Option<Id>,
}

impl EstadoDoMenu {
    /// O menu está aberto?
    #[must_use]
    pub fn aberto(&self) -> bool {
        self.aberto
    }

    /// O item destacado no nível mais interno (para testes e para o app espelhar).
    #[must_use]
    pub fn ativo(&self) -> Option<usize> {
        self.ativo
    }

    /// Quantos submenus estão abertos.
    #[must_use]
    pub fn submenus_abertos(&self) -> usize {
        self.abertos.len()
    }

    /// Abre o menu em `pos`. `por_teclado` destaca o primeiro item. O foco volta a `acionador`
    /// (padrão: o widget com foco agora) quando o menu fecha.
    pub fn abrir_em(&mut self, ctx: &Context, pos: Pos2, por_teclado: bool, acionador: Option<Id>) {
        self.aberto = true;
        self.pos = pos;
        self.abertos.clear();
        self.ativo = None;
        self.pendente_primeiro = por_teclado;
        self.acionador = acionador.or_else(|| ctx.memory(|m| m.focused()));
    }

    /// Fecha o menu (sem devolver o foco: use ao fechar por clique fora).
    pub fn fechar(&mut self) {
        self.aberto = false;
        self.abertos.clear();
        self.ativo = None;
    }
}

struct Nivel<'a> {
    itens: &'a [ItemDeMenu],
    rect: Rect,
    /// Retângulo da linha de cada item (vazio para separador/título sem altura útil).
    linhas: Vec<Rect>,
}

struct Medidas {
    linha: f32,
    pad: f32,
    sep: f32,
    marca: f32,
    seta: f32,
    folga: f32,
}

fn itens_do_nivel<'a>(raiz: &'a [ItemDeMenu], abertos: &[usize], nivel: usize) -> &'a [ItemDeMenu] {
    let mut atual = raiz;
    for &i in abertos.iter().take(nivel) {
        match atual.get(i) {
            Some(ItemDeMenu::Submenu { itens, .. }) => atual = itens,
            _ => return &[],
        }
    }
    atual
}

fn medir(ctx: &Context, e: &EstiloDs, m: &Medidas, itens: &[ItemDeMenu]) -> Vec2 {
    let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::new("menu-medida")));
    let fonte = e.fonte_corpo();
    let aux = e.fonte_auxiliar();
    let larg = |t: &str, f: &egui::FontId| {
        p.layout_no_wrap(t.to_owned(), f.clone(), egui::Color32::PLACEHOLDER)
            .size()
            .x
    };
    let mut w: f32 = 160.0;
    let mut h = 2.0 * m.pad;
    for it in itens {
        match it {
            ItemDeMenu::Separador => h += m.sep,
            ItemDeMenu::Titulo(t) => {
                h += m.linha;
                w = w.max(larg(t, &aux) + 2.0 * m.pad + m.marca);
            }
            ItemDeMenu::Acao(a) => {
                h += m.linha;
                let at = a.atalho.as_deref().map_or(0.0, |s| larg(s, &aux) + m.folga);
                w = w.max(larg(&a.rotulo, &fonte) + at + m.marca + m.seta + 2.0 * m.pad);
            }
            ItemDeMenu::Submenu { rotulo, .. } => {
                h += m.linha;
                w = w.max(larg(rotulo, &fonte) + m.marca + m.seta + 2.0 * m.pad);
            }
        }
    }
    vec2(w + 2.0 * m.pad, h)
}

fn linhas_de(rect: Rect, m: &Medidas, itens: &[ItemDeMenu]) -> Vec<Rect> {
    let mut y = rect.top() + m.pad;
    itens
        .iter()
        .map(|it| {
            let h = if matches!(it, ItemDeMenu::Separador) {
                m.sep
            } else {
                m.linha
            };
            let r = Rect::from_min_size(
                pos2(rect.left() + m.pad, y),
                vec2(rect.width() - 2.0 * m.pad, h),
            );
            y += h;
            r
        })
        .collect()
}

/// Posiciona o nível 0 perto de `pos`: vira para a esquerda/para cima na borda e se ajusta à tela.
fn posicao_inicial(tela: Rect, pos: Pos2, tam: Vec2) -> Pos2 {
    let x = if pos.x + tam.x > tela.right() {
        pos.x - tam.x
    } else {
        pos.x
    };
    let y = if pos.y + tam.y > tela.bottom() {
        pos.y - tam.y
    } else {
        pos.y
    };
    pos2(
        x.clamp(tela.left(), (tela.right() - tam.x).max(tela.left())),
        y.clamp(tela.top(), (tela.bottom() - tam.y).max(tela.top())),
    )
}

/// Posiciona um submenu ao lado da linha-mãe: à direita; se não couber, à esquerda.
fn posicao_do_submenu(tela: Rect, mae: Rect, nivel_mae: Rect, tam: Vec2, pad: f32) -> Pos2 {
    let x = if nivel_mae.right() + tam.x <= tela.right() {
        nivel_mae.right() - 2.0
    } else {
        nivel_mae.left() - tam.x + 2.0
    };
    let y = (mae.top() - pad).clamp(tela.top(), (tela.bottom() - tam.y).max(tela.top()));
    pos2(x.max(tela.left()), y)
}

fn montar<'a>(
    ctx: &Context,
    e: &EstiloDs,
    m: &Medidas,
    raiz: &'a [ItemDeMenu],
    est: &EstadoDoMenu,
) -> Vec<Nivel<'a>> {
    let tela = ctx.content_rect();
    let mut niveis: Vec<Nivel<'a>> = Vec::new();
    for k in 0..=est.abertos.len() {
        let itens = itens_do_nivel(raiz, &est.abertos, k);
        let tam = medir(ctx, e, m, itens);
        let pos = if k == 0 {
            posicao_inicial(tela, est.pos, tam)
        } else {
            let mae: &Nivel<'a> = &niveis[k - 1];
            let linha = mae
                .linhas
                .get(est.abertos[k - 1])
                .copied()
                .unwrap_or(mae.rect);
            posicao_do_submenu(tela, linha, mae.rect, tam, m.pad)
        };
        let rect = Rect::from_min_size(pos, tam);
        let linhas = linhas_de(rect, m, itens);
        niveis.push(Nivel {
            itens,
            rect,
            linhas,
        });
    }
    niveis
}

fn primeiro(itens: &[ItemDeMenu]) -> Option<usize> {
    itens.iter().position(ItemDeMenu::navegavel)
}

fn vizinho(itens: &[ItemDeMenu], de: Option<usize>, passo: isize) -> Option<usize> {
    let n = itens.len() as isize;
    let mut i = de.map_or(if passo > 0 { -1 } else { n }, |d| d as isize);
    loop {
        i += passo;
        if i < 0 || i >= n {
            return de;
        }
        if itens[i as usize].navegavel() {
            return Some(i as usize);
        }
    }
}

/// O que um quadro pediu ao menu.
enum Pedido {
    Nada,
    Acionar(String),
    Fechar { devolver_foco: bool },
}

fn abrir_submenu(est: &mut EstadoDoMenu, itens: &[ItemDeMenu], i: usize, destacar: bool) {
    if let Some(ItemDeMenu::Submenu {
        itens: filhos,
        desabilitado: None,
        ..
    }) = itens.get(i)
    {
        est.abertos.push(i);
        est.ativo = if destacar { primeiro(filhos) } else { None };
    }
}

fn teclado(ui_ctx: &Context, est: &mut EstadoDoMenu, raiz: &[ItemDeMenu]) -> Pedido {
    let k = |t: Key| ui_ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, t));
    let itens = itens_do_nivel(raiz, &est.abertos, est.abertos.len());
    if est.pendente_primeiro {
        est.pendente_primeiro = false;
        est.ativo = primeiro(itens);
    }
    if k(Key::ArrowDown) {
        est.ativo = vizinho(itens, est.ativo, 1);
    } else if k(Key::ArrowUp) {
        est.ativo = vizinho(itens, est.ativo, -1);
    } else if k(Key::Home) {
        est.ativo = primeiro(itens);
    } else if k(Key::End) {
        est.ativo = itens.iter().rposition(ItemDeMenu::navegavel);
    } else if k(Key::ArrowRight) {
        if let Some(i) = est.ativo {
            abrir_submenu(est, itens, i, true);
        }
    } else if k(Key::ArrowLeft) {
        if let Some(pai) = est.abertos.pop() {
            est.ativo = Some(pai);
        }
    } else if k(Key::Enter) || k(Key::Space) {
        match est.ativo.and_then(|i| itens.get(i).map(|it| (i, it))) {
            Some((_, ItemDeMenu::Acao(a))) if a.desabilitado.is_none() => {
                return Pedido::Acionar(a.id.clone());
            }
            Some((i, ItemDeMenu::Submenu { .. })) => abrir_submenu(est, itens, i, true),
            _ => {}
        }
    } else if k(Key::Escape) {
        return match est.abertos.pop() {
            Some(pai) => {
                est.ativo = Some(pai);
                Pedido::Nada
            }
            None => Pedido::Fechar {
                devolver_foco: true,
            },
        };
    } else if k(Key::Tab) {
        return Pedido::Fechar {
            devolver_foco: true,
        };
    }
    Pedido::Nada
}

fn ponteiro(
    ctx: &Context,
    est: &mut EstadoDoMenu,
    niveis: &[Nivel<'_>],
    raiz: &[ItemDeMenu],
) -> Pedido {
    let (pos, clique, press) = ctx.input(|i| {
        (
            i.pointer.hover_pos(),
            i.pointer.button_clicked(PointerButton::Primary),
            i.pointer.button_pressed(PointerButton::Primary)
                || i.pointer.button_pressed(PointerButton::Secondary),
        )
    });
    let Some(pos) = pos else { return Pedido::Nada };
    let dentro = niveis.iter().rposition(|n| n.rect.contains(pos));
    if dentro.is_none() {
        return if press {
            Pedido::Fechar {
                devolver_foco: false,
            }
        } else {
            Pedido::Nada
        };
    }
    let (k, nivel) = (dentro.unwrap_or(0), &niveis[dentro.unwrap_or(0)]);
    let Some(j) = nivel.linhas.iter().position(|l| l.contains(pos)) else {
        return Pedido::Nada;
    };
    let item = &nivel.itens[j];
    if !item.navegavel() {
        return Pedido::Nada;
    }
    let mover = ctx.input(|i| i.pointer.delta() != Vec2::ZERO) || clique;
    if mover && !(k < est.abertos.len() && est.abertos[k] == j) {
        est.abertos.truncate(k);
        est.ativo = Some(j);
        abrir_submenu(est, itens_do_nivel(raiz, &est.abertos, k), j, false);
    }
    if clique
        && let ItemDeMenu::Acao(a) = item
        && a.desabilitado.is_none()
    {
        return Pedido::Acionar(a.id.clone());
    }
    Pedido::Nada
}

fn desenhar_nivel(
    ctx: &Context,
    e: &EstiloDs,
    m: &Medidas,
    id: Id,
    k: usize,
    n: &Nivel<'_>,
    est: &EstadoDoMenu,
) {
    let ativo_aqui = (k == est.abertos.len()).then_some(est.ativo).flatten();
    let pai_aqui = est.abertos.get(k).copied();
    Area::new(id.with(("nivel", k)))
        .order(Order::Foreground)
        .fixed_pos(n.rect.min)
        .interactable(true)
        .show(ctx, |ui| {
            let (_, fundo) = ui.allocate_exact_size(n.rect.size(), Sense::click());
            let p = ui.painter();
            p.add(e.sombra_popup().as_shape(n.rect, e.raio(3)));
            p.rect_filled(n.rect, e.raio(3), e.cor("menu-bg"));
            p.rect_stroke(n.rect, e.raio(3), e.borda(), egui::StrokeKind::Inside);
            drop(fundo);
            for (j, (it, r)) in n.itens.iter().zip(&n.linhas).enumerate() {
                desenhar_item(
                    ui,
                    e,
                    m,
                    id.with(("item", k, j)),
                    it,
                    *r,
                    ativo_aqui == Some(j),
                    pai_aqui == Some(j),
                );
            }
        });
}

#[allow(clippy::too_many_arguments)]
fn desenhar_item(
    ui: &mut Ui,
    e: &EstiloDs,
    m: &Medidas,
    id: Id,
    it: &ItemDeMenu,
    r: Rect,
    ativo: bool,
    pai: bool,
) {
    let p = ui.painter().clone();
    let cy = r.center().y;
    match it {
        ItemDeMenu::Separador => {
            p.hline(
                r.x_range(),
                cy,
                egui::Stroke::new(e.medidas.borda, e.cor("color-border-visual")),
            );
            return;
        }
        ItemDeMenu::Titulo(t) => {
            p.text(
                pos2(r.left() + m.marca, cy),
                Align2::LEFT_CENTER,
                t,
                e.fonte_auxiliar(),
                e.cor("color-text-secondary"),
            );
            return;
        }
        _ => {}
    }
    let ligado = it.habilitado();
    let resp: Response = ui.interact(r, id, Sense::CLICK);
    let rotulo_acc = match it {
        ItemDeMenu::Acao(AcaoDeMenu {
            desabilitado: Some(mo),
            rotulo,
            ..
        }) => format!("{rotulo} ({mo})"),
        _ => it.rotulo().to_owned(),
    };
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ligado, rotulo_acc.clone()));
    if ativo || pai || resp.hovered() {
        p.rect_filled(r, e.raio(2), e.cor("menu-item-hover"));
    }
    if ativo {
        p.rect_stroke(r, e.raio(2), e.anel_de_foco(), egui::StrokeKind::Inside);
    }
    let cor = match it {
        ItemDeMenu::Acao(a) if a.desabilitado.is_some() => e.cor("button-disabled-fg"),
        ItemDeMenu::Acao(a) if a.perigo => e.cor("color-danger"),
        ItemDeMenu::Submenu {
            desabilitado: Some(_),
            ..
        } => e.cor("button-disabled-fg"),
        _ => e.cor("color-text-primary"),
    };
    if let ItemDeMenu::Acao(a) = it {
        if a.marcado == Some(true) {
            let c = pos2(r.left() + m.marca * 0.5, cy);
            let s = m.marca * 0.18;
            p.line_segment(
                [c + vec2(-s * 1.4, 0.0), c + vec2(-s * 0.3, s)],
                egui::Stroke::new(1.6, cor),
            );
            p.line_segment(
                [c + vec2(-s * 0.3, s), c + vec2(s * 1.5, -s)],
                egui::Stroke::new(1.6, cor),
            );
        }
        if let Some(at) = &a.atalho {
            p.text(
                pos2(r.right() - m.seta, cy),
                Align2::RIGHT_CENTER,
                at,
                e.fonte_auxiliar(),
                e.cor("menu-shortcut"),
            );
        }
    }
    p.text(
        pos2(r.left() + m.marca, cy),
        Align2::LEFT_CENTER,
        it.rotulo(),
        e.fonte_corpo(),
        cor,
    );
    if matches!(it, ItemDeMenu::Submenu { .. }) {
        seta(
            &p,
            pos2(r.right() - m.seta * 0.5, cy),
            8.0,
            Lado::Direita,
            cor,
        );
    }
    let motivo = match it {
        ItemDeMenu::Acao(a) => a.desabilitado.clone(),
        ItemDeMenu::Submenu { desabilitado, .. } => desabilitado.clone(),
        _ => None,
    };
    if let Some(mo) = motivo {
        resp.on_hover_text(mo);
    }
}

/// Mostra o menu `itens` enquanto o `estado` está aberto e devolve o `id` da ação acionada (o
/// menu fecha e o foco volta ao acionador). Chame todo quadro, depois de desenhar o acionador.
///
/// Teclado (o menu o captura enquanto é a camada superior): ↑/↓ movem, Home/End, → abre o
/// submenu, ← (ou Esc) fecha o submenu, Enter/Espaço acionam, Esc fecha o menu e Tab o fecha
/// devolvendo o foco. Ponteiro: hover destaca e abre submenus; clique aciona; clique fora fecha.
pub fn mostrar_menu(
    ctx: &Context,
    id: Id,
    estado: &mut EstadoDoMenu,
    itens: &[ItemDeMenu],
) -> Option<String> {
    let overlay = Overlay::novo(Camada::Menu, id);
    if !estado.aberto {
        if overlays::esta_aberto(ctx, id) {
            overlays::refletir(ctx, overlay, false);
        }
        return None;
    }
    let e = EstiloDs::do_contexto(ctx);
    let m = Medidas {
        linha: e.medidas.altura_linha.max(e.medidas.altura_controle * 0.85),
        pad: e.medidas.vao,
        sep: e.medidas.vao_grupo,
        marca: e.medidas.icone_p + e.medidas.vao * 2.0,
        seta: e.medidas.icone_p + e.medidas.vao,
        folga: e.medidas.vao_grupo * 2.0,
    };
    let overlay = match estado.acionador {
        Some(a) => overlay.acionador(a),
        None => overlay,
    };
    overlays::refletir(ctx, overlay, true);
    let sou_o_topo = overlays::superior(ctx).is_some_and(|o| o.id == id);
    let mut pedido = Pedido::Nada;
    if sou_o_topo {
        pedido = teclado(ctx, estado, itens);
    }
    let niveis = montar(ctx, &e, &m, itens, estado);
    if matches!(pedido, Pedido::Nada) && sou_o_topo {
        pedido = ponteiro(ctx, estado, &niveis, itens);
    }
    let niveis = montar(ctx, &e, &m, itens, estado);
    for (k, n) in niveis.iter().enumerate() {
        desenhar_nivel(ctx, &e, &m, id, k, n, estado);
    }
    match pedido {
        Pedido::Nada => None,
        Pedido::Acionar(a) => {
            estado.fechar();
            overlays::fechar(ctx, id);
            Some(a)
        }
        Pedido::Fechar { devolver_foco } => {
            estado.fechar();
            if devolver_foco {
                overlays::fechar(ctx, id);
            } else {
                overlays::refletir(ctx, overlay, false);
            }
            None
        }
    }
}

/// Menu contextual de `resp`: abre com o botão secundário (na posição do ponteiro) ou com
/// Shift+F10 quando `resp` tem o foco (junto do controle). Devolve a ação
/// acionada.
pub fn menu_contextual(
    ui: &Ui,
    resp: &Response,
    estado: &mut EstadoDoMenu,
    itens: &[ItemDeMenu],
) -> Option<String> {
    let ctx = ui.ctx();
    if resp.secondary_clicked() {
        let pos = ctx
            .input(|i| i.pointer.interact_pos())
            .unwrap_or(resp.rect.center());
        estado.abrir_em(ctx, pos, false, Some(resp.id));
    } else if resp.has_focus()
        && !estado.aberto
        && ctx.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, Key::F10))
    {
        estado.abrir_em(ctx, resp.rect.left_bottom(), true, Some(resp.id));
    }
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Other, true, "menu de contexto"));
    mostrar_menu(ctx, resp.id.with("menu-contextual"), estado, itens)
}

/// Botão que abre um menu aninhado abaixo dele (Enter, Espaço ou ↓ com foco abrem por teclado).
/// Devolve a ação acionada.
pub fn menu_aninhado(
    ui: &mut Ui,
    rotulo: &str,
    estado: &mut EstadoDoMenu,
    itens: &[ItemDeMenu],
) -> Option<String> {
    let e = EstiloDs::do_contexto(ui.ctx());
    let fonte = e.fonte_corpo();
    let larg = super::comum::largura_do_texto(ui, rotulo, fonte.clone())
        + 2.0 * e.medidas.respiro_controle
        + 16.0;
    let (rect, resp) =
        ui.allocate_exact_size(vec2(larg, e.medidas.altura_controle), Sense::click());
    resp.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, rotulo));
    let fundo = if estado.aberto() || resp.is_pointer_button_down_on() {
        e.cor("button-quiet-pressed")
    } else if resp.hovered() {
        e.cor("button-quiet-hover")
    } else {
        e.cor("button-secondary-bg")
    };
    let p = ui.painter();
    p.rect_filled(rect, e.raio(2), fundo);
    p.rect_stroke(
        rect,
        e.raio(2),
        egui::Stroke::new(e.medidas.borda, e.cor("button-secondary-border")),
        egui::StrokeKind::Inside,
    );
    let pad = e.medidas.respiro_controle;
    p.text(
        pos2(rect.left() + pad, rect.center().y),
        Align2::LEFT_CENTER,
        rotulo,
        fonte,
        e.cor("button-fg"),
    );
    seta(
        p,
        pos2(rect.right() - pad, rect.center().y),
        8.0,
        Lado::Baixo,
        e.cor("button-fg"),
    );
    e.desenhar_foco(ui, &resp, e.raio(2));
    menu_do_botao(ui, &resp, estado, itens)
}

/// Liga um botão a um menu: clique (ou ↓ com foco) abre abaixo dele; o clique no botão com o
/// menu aberto fecha sem reabrir. Devolve a ação acionada.
pub(crate) fn menu_do_botao(
    ui: &Ui,
    resp: &Response,
    estado: &mut EstadoDoMenu,
    itens: &[ItemDeMenu],
) -> Option<String> {
    super::comum::travar_setas(ui, resp.id, false, true);
    let ctx = ui.ctx();
    let flag = resp.id.with("fechou-no-press");
    let segurando = ctx.input(|i| i.pointer.any_down());
    let veio_do_press: bool = ctx.data(|d| d.get_temp(flag)).unwrap_or(false);
    if !segurando && !resp.clicked() {
        ctx.data_mut(|d| d.insert_temp(flag, false));
    }
    if !estado.aberto() {
        if resp.clicked() {
            if !veio_do_press {
                estado.abrir_em(ctx, resp.rect.left_bottom(), false, Some(resp.id));
            }
            ctx.data_mut(|d| d.insert_temp(flag, false));
        } else if resp.has_focus() && consumir(ui, Key::ArrowDown) {
            estado.abrir_em(ctx, resp.rect.left_bottom(), true, Some(resp.id));
        }
    }
    let estava = estado.aberto();
    let r = mostrar_menu(ctx, resp.id.with("menu-do-botao"), estado, itens);
    let sobre = ctx
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|p| resp.rect.contains(p));
    if estava && !estado.aberto() && sobre && segurando {
        ctx.data_mut(|d| d.insert_temp(flag, true));
    }
    r
}
