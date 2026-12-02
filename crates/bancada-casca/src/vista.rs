//! O desenho da casca em egui: barra de título com a Barra de Acesso Rápido, Ribbon (três
//! modos), bastidores, painel de navegação, trilha, centro, dock, barra de status, painéis
//! flutuantes (e destacados), Paleta, Mapa de atalhos e KeyTips. A lógica fica em
//! [`crate::casca`] e nos modelos puros; aqui só se desenha e se enfileiram pedidos.

use crate::acoes::{Acao, TipoAcao};
use crate::app::{AppCasca, Tom};
use crate::casca::{Casca, Quadro, catalogo_do_contexto};
use crate::icones::FamiliaDeIcones;
use crate::navegacao::{self, Local};
use crate::paleta::{self, Alvo};
use crate::pedidos::{self, Pedido};
use crate::ribbon::{self, Guia, KEYTIP_ARQUIVO, ModoRibbon, NivelKeyTip};
use crate::tema::{Densidade, ESCALAS, Medidas, Paleta, TemaAtivo};
use crate::vista::glifos::Glifo;
use egui::{
    Align, Align2, Color32, CornerRadius, FontId, Frame, Id, Layout, Margin, Rect, Response,
    RichText, Sense, Stroke, Ui, pos2, vec2,
};
use std::collections::HashMap;
use std::sync::Arc;

mod dica;
mod estados;
pub mod glifos;
mod lancador;
mod marcador;
mod menu_lateral;
mod ribbon_corpo;
pub use menu_lateral::LinhaDoMenu;

/// Tamanho de um botão de Ação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TamanhoBotao {
    /// Ícone grande em cima, rótulo embaixo em bloco fixo de 2 linhas.
    Grande,
    /// Ícone pequeno e rótulo ao lado.
    Medio,
    /// Só o ícone (Barra de Acesso Rápido e Ações Pequenas do Ribbon); o rótulo vai na dica.
    Icone,
}

impl TamanhoBotao {
    /// Nome antigo de [`TamanhoBotao::Medio`].
    #[allow(non_upper_case_globals)]
    pub const Pequeno: TamanhoBotao = TamanhoBotao::Medio;
}

/// Glifos de reserva para os ícones da própria casca, das fontes padrão do egui: valem quando a
/// família do app não tem o nome.
pub const ICONES_PADRAO_DA_CASCA: [(&str, &str); 12] = [
    ("voltar", "⏴"),
    ("avancar", "⏵"),
    ("paleta", "🔍"),
    ("atalhos", "⌨"),
    ("recolher", "⏶"),
    ("expandir", "⏷"),
    ("ribbon-classico", "☰"),
    ("ribbon-simples", "▬"),
    ("densidade", "↕"),
    ("fechar", "✖"),
    ("tela-cheia", "⛶"),
    ("foco", "◎"),
];

/// O glifo do app para o nome, na família dele; senão a reserva da casca, na proporcional.
fn glifo_com_padrao<'a>(
    icones: &'a FamiliaDeIcones,
    nome: &str,
) -> Option<(&'a str, egui::FontFamily)> {
    if let Some(achado) = icones.glifo_e_familia(nome) {
        return Some(achado);
    }
    // Os ícones que a casca desenha em vetor não usam caractere de reserva (sem tofu).
    if Glifo::da_casca(nome).is_some() {
        return None;
    }
    ICONES_PADRAO_DA_CASCA
        .iter()
        .find(|(n, _)| *n == nome)
        .map(|(_, g)| (*g, egui::FontFamily::Proportional))
}

/// Largura mínima do botão Grande, em pontos.
pub(crate) const GRANDE_LARGURA_MIN: f32 = 44.0;
/// Até esta largura o rótulo do botão Grande fica numa linha só (a de cima).
const GRANDE_CABE_EM_UMA: f32 = 60.0;

/// O ícone de uma Ação, já medido: texto do app (fonte de ícones) ou glifo vetorial da casca.
pub(crate) enum IconeMedido {
    Texto(Arc<egui::Galley>),
    Vetor(Glifo, f32),
}

impl IconeMedido {
    pub(crate) fn tam(&self) -> egui::Vec2 {
        match self {
            IconeMedido::Texto(g) => g.size(),
            IconeMedido::Vetor(_, lado) => vec2(*lado, *lado),
        }
    }

    pub(crate) fn pintar(&self, painter: &egui::Painter, centro: egui::Pos2, cor: Color32) {
        match self {
            IconeMedido::Texto(g) => {
                painter.galley(centro - g.size() / 2.0, Arc::clone(g), cor);
            }
            IconeMedido::Vetor(v, lado) => {
                v.pintar(
                    painter,
                    Rect::from_center_size(centro, vec2(*lado, *lado)),
                    cor,
                );
            }
        }
    }
}

/// Lado do chevron que marca uma Ação com menu, para um corpo de `fonte` pontos.
pub(crate) fn lado_da_seta(fonte: f32) -> f32 {
    (fonte * 0.7).max(8.0)
}

/// Pinta o chevron de menu (a única fonte desse desenho) centrado em `centro`.
pub(crate) fn pintar_seta(painter: &egui::Painter, centro: egui::Pos2, lado: f32, cor: Color32) {
    glifos::chevron(
        painter,
        Rect::from_center_size(centro, vec2(lado, lado)),
        glifos::Direcao::Baixo,
        cor,
    );
}

/// O ícone da Ação: o glifo do app (ou o de reserva da casca), senão o vetor da casca; `None`
/// quando nenhum dos dois existe (a Ação fica sem ícone: o Grande mostra o marcador neutro).
pub(crate) fn medir_icone(
    painter: &egui::Painter,
    icones: &FamiliaDeIcones,
    nome: &str,
    lado: f32,
    cor: Color32,
) -> Option<IconeMedido> {
    match glifo_com_padrao(icones, nome) {
        Some((g, familia)) => Some(IconeMedido::Texto(painter.layout_no_wrap(
            g.to_owned(),
            FontId::new(lado, familia),
            cor,
        ))),
        None => Glifo::da_casca(nome).map(|v| IconeMedido::Vetor(v, lado)),
    }
}

/// Se a Ação tem um ícone que a casca consegue desenhar (do app, de reserva ou vetorial).
pub(crate) fn tem_icone(icones: &FamiliaDeIcones, nome: &str) -> bool {
    glifo_com_padrao(icones, nome).is_some() || Glifo::da_casca(nome).is_some()
}

/// O rótulo do botão Grande em até 2 linhas, já medido e com o chevron de menu reservado.
pub(crate) struct RotuloGrande {
    pub linha1: Arc<egui::Galley>,
    pub linha2: Option<Arc<egui::Galley>>,
    /// Lado do chevron de menu, se a Ação tem menu: vai ao fim da última linha.
    pub seta: Option<f32>,
    /// Altura de uma linha do rótulo: o bloco de 2 linhas é fixo para alinhar vizinhos.
    pub altura_linha: f32,
    /// Espaço entre o texto e o chevron.
    pub espaco: f32,
}

impl RotuloGrande {
    /// Quebra o rótulo em 2 linhas equilibradas (a seta pesa na última).
    pub(crate) fn medir(
        painter: &egui::Painter,
        rotulo: &str,
        pequeno: f32,
        cor: Color32,
        com_seta: bool,
    ) -> Self {
        let fonte = FontId::proportional(pequeno);
        let largura_de = |t: &str| {
            painter
                .layout_no_wrap(t.to_owned(), fonte.clone(), cor)
                .size()
                .x
        };
        let palavras: Vec<&str> = rotulo.split_whitespace().collect();
        let larguras: Vec<f32> = palavras.iter().map(|w| largura_de(w)).collect();
        let espaco = largura_de("a a") - largura_de("aa");
        let lado = lado_da_seta(pequeno);
        let extra = if com_seta { lado + espaco } else { 0.0 };
        let k = ribbon::ponto_de_quebra(&larguras, espaco, extra, GRANDE_CABE_EM_UMA);
        let primeira = palavras[..k].join(" ");
        let segunda = palavras[k..].join(" ");
        let linha = |t: String| painter.layout_no_wrap(t, fonte.clone(), cor);
        let linha1 = linha(primeira);
        let linha2 = (!segunda.is_empty()).then(|| linha(segunda));
        let altura_linha = linha("Ag".to_owned()).size().y;
        Self {
            linha1,
            linha2,
            seta: com_seta.then_some(lado),
            altura_linha,
            espaco,
        }
    }

    /// Largura da linha 2 com o chevron (a seta vai na 2ª linha; sozinha se não há 2ª linha).
    fn largura_da_linha2(&self) -> f32 {
        let texto = self.linha2.as_ref().map_or(0.0, |l| l.size().x);
        match (self.seta, texto > 0.0) {
            (Some(lado), true) => texto + self.espaco + lado,
            (Some(lado), false) => lado,
            (None, _) => texto,
        }
    }

    /// A largura do rótulo: a da linha mais larga.
    pub(crate) fn largura(&self) -> f32 {
        self.linha1.size().x.max(self.largura_da_linha2())
    }

    /// Pinta as duas linhas (a 2ª com o chevron) centradas em `x`, a partir de `y1`.
    pub(crate) fn pintar(&self, painter: &egui::Painter, x: f32, y1: f32, cor: Color32) {
        painter.galley(
            pos2(x - self.linha1.size().x / 2.0, y1),
            Arc::clone(&self.linha1),
            cor,
        );
        let y2 = y1 + self.altura_linha;
        let total = self.largura_da_linha2();
        let mut xi = x - total / 2.0;
        if let Some(l2) = &self.linha2 {
            painter.galley(pos2(xi, y2), Arc::clone(l2), cor);
            xi += l2.size().x + self.espaco;
        }
        if let Some(lado) = self.seta {
            pintar_seta(
                painter,
                pos2(xi + lado / 2.0, y2 + self.altura_linha / 2.0),
                lado,
                cor,
            );
        }
    }
}

/// Posições do botão Grande dentro do `rect`: o centro vertical do ícone e o `y` da 1ª linha.
/// Fixas, para que Grandes vizinhos (Ações, Chaves, divididas) fiquem alinhados.
pub(crate) fn posicoes_do_grande(rect: Rect, medidas: &Medidas) -> (f32, f32) {
    let topo = rect.top() + 2.0;
    let celula = medidas.icone_g + 2.0;
    (topo + celula / 2.0, topo + celula + 1.0)
}

/// O que o desenho do botão precisa além da medida: tema, cor do conteúdo e estado.
pub(crate) struct Visual<'a> {
    pub paleta: &'a Paleta,
    pub medidas: &'a Medidas,
    pub cor: Color32,
    pub habilitada: bool,
    /// Tamanho do corpo do texto (para o chevron do botão Médio).
    pub corpo: f32,
}

/// Pinta o ícone do Grande (ou o marcador neutro) na célula fixa e o rótulo de 2 linhas.
pub(crate) fn pintar_grande(
    painter: &egui::Painter,
    rect: Rect,
    v: &Visual<'_>,
    icone: Option<&IconeMedido>,
    rotulo: &RotuloGrande,
) {
    let (centro_y, y1) = posicoes_do_grande(rect, v.medidas);
    let centro = pos2(rect.center().x, centro_y);
    match icone {
        Some(i) => i.pintar(painter, centro, v.cor),
        None => {
            marcador::pintar_marcador_sem_icone(painter, centro, v.medidas, v.paleta, v.habilitada)
        }
    }
    rotulo.pintar(painter, rect.center().x, y1, v.cor);
}

/// O que um botão desenha, já medido: serve ao desenho e à medição sem desenhar.
enum Preparo {
    Grande {
        icone: Option<IconeMedido>,
        rotulo: RotuloGrande,
        tam: egui::Vec2,
    },
    Medio {
        icone: Option<IconeMedido>,
        rotulo: Arc<egui::Galley>,
        /// Lado do chevron de menu, se a Ação tem menu.
        seta: Option<f32>,
        tam: egui::Vec2,
    },
    Icone {
        icone: Option<IconeMedido>,
        tam: egui::Vec2,
    },
    Especial(estados::Medido),
}

impl Preparo {
    fn tam(&self) -> egui::Vec2 {
        match self {
            Preparo::Grande { tam, .. }
            | Preparo::Medio { tam, .. }
            | Preparo::Icone { tam, .. } => *tam,
            Preparo::Especial(m) => m.tam(),
        }
    }
}

/// Mede e quebra o botão: o mesmo cálculo para desenhar e para medir sem desenhar.
fn preparar(
    ui: &Ui,
    acao: &Acao,
    tamanho: TamanhoBotao,
    icones: &FamiliaDeIcones,
    medidas: &Medidas,
    cor_texto: Color32,
    com_seta: bool,
) -> Preparo {
    let corpo = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .map_or(14.0, |f| f.size);
    let pequeno = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Small)
        .map_or(12.0, |f| f.size);
    let painter = ui.painter();
    let alt_linha = (medidas.altura_controle * 0.75).max(22.0);
    if estados::tem_desenho_proprio(
        acao,
        tamanho == TamanhoBotao::Grande,
        tamanho == TamanhoBotao::Medio,
    ) {
        return Preparo::Especial(estados::medir(
            ui,
            acao,
            tamanho == TamanhoBotao::Grande,
            icones,
            medidas,
            cor_texto,
        ));
    }
    match tamanho {
        TamanhoBotao::Grande => {
            let rotulo = RotuloGrande::medir(painter, &acao.rotulo, pequeno, cor_texto, com_seta);
            let icone = medir_icone(painter, icones, &acao.icone, medidas.icone_g, cor_texto);
            let largura = rotulo
                .largura()
                .max(icone.as_ref().map_or(0.0, |g| g.tam().x))
                .max(GRANDE_LARGURA_MIN)
                + 12.0;
            let altura = altura_do_grande(medidas, rotulo.altura_linha);
            Preparo::Grande {
                icone,
                rotulo,
                tam: vec2(largura, altura),
            }
        }
        TamanhoBotao::Medio => {
            let fonte = corpo - 1.0;
            let rotulo =
                painter.layout_no_wrap(acao.rotulo.clone(), FontId::proportional(fonte), cor_texto);
            let icone = medir_icone(painter, icones, &acao.icone, medidas.icone_p, cor_texto);
            let seta = com_seta.then(|| lado_da_seta(fonte));
            let largura_icone = icone.as_ref().map_or(0.0, |g| g.tam().x + 6.0);
            let largura_seta = seta.map_or(0.0, |l| l + 4.0);
            let largura = rotulo.size().x + largura_icone + largura_seta + 12.0;
            Preparo::Medio {
                icone,
                rotulo,
                seta,
                tam: vec2(largura, alt_linha),
            }
        }
        TamanhoBotao::Icone => {
            let icone = medir_icone(painter, icones, &acao.icone, medidas.icone_p, cor_texto);
            let lado = alt_linha.max(icone.as_ref().map_or(0.0, |g| g.tam().x) + 8.0);
            Preparo::Icone {
                icone,
                tam: vec2(lado, alt_linha),
            }
        }
    }
}

/// A altura do botão Grande: respiro, célula do ícone, bloco fixo de 2 linhas de rótulo.
pub(crate) fn altura_do_grande(medidas: &Medidas, altura_linha: f32) -> f32 {
    let alt_linha = (medidas.altura_controle * 0.75).max(22.0);
    (alt_linha * 3.0).max(2.0 + medidas.icone_g + 2.0 + 1.0 + 2.0 * altura_linha)
}

/// A altura das Ações de um grupo no corpo clássico (a de um botão Grande).
pub(crate) fn altura_das_acoes(ui: &Ui, medidas: &Medidas) -> f32 {
    let pequeno = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Small)
        .map_or(12.0, |f| f.size);
    let h = ui
        .painter()
        .layout_no_wrap(
            "Ag".to_owned(),
            FontId::proportional(pequeno),
            Color32::BLACK,
        )
        .size()
        .y;
    altura_do_grande(medidas, h)
}

/// O tamanho que o botão terá, sem desenhá-lo.
pub(crate) fn medir_botao(
    ui: &Ui,
    acao: &Acao,
    tamanho: TamanhoBotao,
    icones: &FamiliaDeIcones,
    paleta: &Paleta,
    medidas: &Medidas,
) -> egui::Vec2 {
    preparar(
        ui,
        acao,
        tamanho,
        icones,
        medidas,
        paleta.tinta,
        !acao.menu.is_empty(),
    )
    .tam()
}

/// Aloca, pinta o fundo e o conteúdo do botão. Não enfileira pedido nem tem dica.
fn botao_base(
    ui: &mut Ui,
    acao: &Acao,
    tamanho: TamanhoBotao,
    icones: &FamiliaDeIcones,
    paleta: &Paleta,
    medidas: &Medidas,
    com_seta: bool,
) -> (Rect, Response) {
    let habilitada = acao.esta_habilitada();
    let cor_texto = if habilitada {
        paleta.tinta
    } else {
        paleta.tinta_desabilitada
    };
    // A alternância ligada leva o conteúdo na cor de destaque.
    let cor_texto = estados::cor_do_conteudo(acao, cor_texto, paleta);
    let preparo = preparar(ui, acao, tamanho, icones, medidas, cor_texto, com_seta);
    let corpo = ui
        .style()
        .text_styles
        .get(&egui::TextStyle::Body)
        .map_or(14.0, |f| f.size);
    let visual = Visual {
        paleta,
        medidas,
        cor: cor_texto,
        habilitada,
        corpo,
    };
    if let Preparo::Especial(m) = preparo {
        return estados::desenhar(ui, acao, m, &visual);
    }
    let (rect, resp) = ui.allocate_exact_size(preparo.tam(), sentido(habilitada));
    pintar_fundo(ui, &resp, rect, acao, paleta, medidas);
    let painter = ui.painter().clone();
    match preparo {
        Preparo::Especial(_) => {}
        Preparo::Grande { icone, rotulo, .. } => {
            pintar_grande(&painter, rect, &visual, icone.as_ref(), &rotulo);
        }
        Preparo::Medio {
            icone,
            rotulo,
            seta,
            ..
        } => {
            let mut x = rect.left() + 6.0;
            if let Some(i) = icone {
                i.pintar(
                    &painter,
                    pos2(x + i.tam().x / 2.0, rect.center().y),
                    cor_texto,
                );
                x += i.tam().x + 6.0;
            }
            let largura_rotulo = rotulo.size().x;
            painter.galley(
                pos2(x, rect.center().y - rotulo.size().y / 2.0),
                rotulo,
                cor_texto,
            );
            if let Some(lado) = seta {
                pintar_seta(
                    &painter,
                    pos2(x + largura_rotulo + 4.0 + lado / 2.0, rect.center().y),
                    lado,
                    cor_texto,
                );
            }
        }
        Preparo::Icone { icone, .. } => match icone {
            Some(i) => i.pintar(&painter, rect.center(), cor_texto),
            None => marcador::pintar_marcador_sem_icone(
                &painter,
                rect.center(),
                medidas,
                paleta,
                habilitada,
            ),
        },
    }
    (rect, resp)
}

/// Um botão de Ação da lista única, com dica (motivo se desabilitada) e estado de alternância.
/// Devolve a resposta; o clique numa Ação habilitada já fica enfileirado como pedido.
pub fn botao_acao(
    ui: &mut Ui,
    acao: &Acao,
    tamanho: TamanhoBotao,
    icones: &FamiliaDeIcones,
    paleta: &Paleta,
    medidas: &Medidas,
) -> Response {
    let habilitada = acao.esta_habilitada();
    let (rect, resposta) = botao_base(
        ui,
        acao,
        tamanho,
        icones,
        paleta,
        medidas,
        !acao.menu.is_empty(),
    );
    if !acao.itens_do_menu().is_empty() {
        // Onde abrir o menu desta Ação (lido no fim do quadro por `menu_aberto`).
        ui.ctx()
            .data_mut(|d| d.insert_temp(Id::new(("casca.menu", acao.id.as_str())), rect));
    }
    estados::informar(&resposta, acao, habilitada);
    // A dica rica leva sempre o nome da Ação (o botão Pequeno não tem rótulo à vista).
    let resposta = dica::dica_da_acao(resposta, acao, paleta);
    if habilitada && resposta.clicked() {
        pedidos::executar(ui.ctx(), acao.id.clone());
    }
    resposta
}

fn sentido(habilitada: bool) -> Sense {
    if habilitada {
        Sense::click()
    } else {
        Sense::hover()
    }
}

fn pintar_fundo(ui: &Ui, resp: &Response, rect: Rect, acao: &Acao, p: &Paleta, m: &Medidas) {
    let canto = CornerRadius::same(m.raio_m as u8);
    let marcada = acao.tipo == TipoAcao::Alternancia && acao.marcada;
    if marcada && estados::pintar_ligada(ui, resp, rect, canto, acao.esta_habilitada(), p) {
        return;
    }
    let fundo = if !acao.esta_habilitada() {
        if marcada {
            p.superficie_3
        } else {
            Color32::TRANSPARENT
        }
    } else if resp.is_pointer_button_down_on() {
        p.superficie_4
    } else if marcada {
        p.destaque_sutil
    } else if resp.hovered() {
        p.superficie_3
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, canto, fundo);
    if resp.has_focus() {
        ui.painter().rect_stroke(
            rect.expand(1.0),
            canto,
            Stroke::new(2.0, p.anel_de_foco),
            egui::StrokeKind::Outside,
        );
    }
}

/// Um quadro da janela inteira.
pub(crate) fn desenhar_janela<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui, q: &Quadro) {
    // A Ui raiz do eframe não tem fundo: pinta a janela inteira com `surface-0`.
    let fundo = casca.estado.tema.paleta.superficie_0;
    ui.painter()
        .rect_filled(ui.max_rect(), CornerRadius::ZERO, fundo);
    barra_de_titulo(casca, ui, q);
    if casca.estado.modo_foco {
        // Modo Foco: só o centro, com o botão discreto de saída.
        centro_ou_maximizado(casca, ui);
        sair_do_foco(casca, ui.ctx());
        flutuantes(casca, ui.ctx());
        desenhar_paleta(casca, ui.ctx(), q);
        mapa_de_atalhos(casca, ui.ctx(), q);
        return;
    }
    let area_abas = desenhar_ribbon(casca, ui, q);
    barra_de_status(casca, ui);
    if casca.estado.ribbon.bastidores_abertos {
        bastidores(casca, ui);
    } else {
        if casca.estado.maximizado.is_some() {
            maximizado(casca, ui);
        } else {
            menu_lateral::painel_de_navegacao(casca, ui);
            dock(casca, ui);
            centro(casca, ui);
        }
    }
    corpo_recolhido(casca, ui.ctx(), q, area_abas);
    flutuantes(casca, ui.ctx());
    desenhar_paleta(casca, ui.ctx(), q);
    mapa_de_atalhos(casca, ui.ctx(), q);
    menu_aberto(casca, ui.ctx(), q);
    keytips(casca, ui.ctx());
}

fn sair_do_foco<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context) {
    let texto = casca.estado.textos.t("casca-sair-do-foco");
    egui::Area::new(Id::new("casca.sair-do-foco"))
        .order(egui::Order::Foreground)
        .anchor(Align2::RIGHT_TOP, vec2(-12.0, 40.0))
        .show(ctx, |ui| {
            if ui.button(format!("{texto} (F10)")).clicked() {
                pedidos::executar(ui.ctx(), crate::casca::ids::MODO_FOCO);
            }
        });
}

/// O menu de uma Ação com menu, logo abaixo do botão que o abriu.
fn menu_aberto<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context, q: &Quadro) {
    let Some(id) = casca.estado.menu_aberto.clone() else {
        return;
    };
    let Some(acao) = q.acoes.get(&id) else {
        casca.estado.menu_aberto = None;
        return;
    };
    let Some(ancora) = ctx.data(|d| d.get_temp::<Rect>(Id::new(("casca.menu", id.as_str()))))
    else {
        casca.estado.menu_aberto = None;
        return;
    };
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let icones = casca.estado.icones.clone();
    let mut escolheu = false;
    let resp = egui::Area::new(Id::new("casca.menu-aberto"))
        .order(egui::Order::Foreground)
        .fixed_pos(ancora.left_bottom() + vec2(0.0, 2.0))
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(p.superficie_1)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for item in acao.itens_do_menu().iter().filter_map(|i| q.acoes.get(i)) {
                        if botao_acao(ui, item, TamanhoBotao::Medio, &icones, &p, &m).clicked() {
                            escolheu = true;
                        }
                    }
                });
        });
    let no_botao = ctx
        .input(|i| i.pointer.interact_pos())
        .is_some_and(|pos| ancora.contains(pos));
    let fora = resp.response.clicked_elsewhere() && !no_botao;
    if escolheu || fora || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        casca.estado.menu_aberto = None;
    }
}

fn barra_de_titulo<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui, q: &Quadro) {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let mut pontos = Vec::new();
    egui::Panel::top("casca.titulo")
        .exact_size((m.altura_controle * 0.75).max(22.0) + 6.0)
        .frame(
            Frame::new()
                .fill(p.superficie_0)
                .inner_margin(Margin::symmetric(8, 3)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                ui.spacing_mut().item_spacing.x = 2.0;
                for (i, id) in q.acesso_rapido.iter().enumerate() {
                    if let Some(acao) = q.acoes.get(id) {
                        let r =
                            botao_acao(ui, acao, TamanhoBotao::Icone, &casca.estado.icones, &p, &m);
                        if i < 9 {
                            pontos.push(((i + 1).to_string(), r.rect));
                        }
                    }
                }
                ui.add_space(12.0);
                let titulo = format!(
                    "{} — {}",
                    casca.app.titulo_da_rota(casca.estado.historico.atual()),
                    casca.estado.titulo
                );
                ui.label(RichText::new(titulo).small().color(p.tinta_suave));
            });
        });
    if casca.estado.keytips.nivel() == &NivelKeyTip::Guias {
        casca.estado.pontos_keytip.extend(pontos);
    }
}

/// Desenha a faixa das abas e o corpo (clássico ou simples). Devolve o retângulo da faixa das
/// abas, para o corpo recolhido abrir logo abaixo.
fn desenhar_ribbon<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui, q: &Quadro) -> Rect {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let textos_arquivo = casca.estado.textos.t("casca-aba-arquivo");
    let ativa = casca.estado.ribbon.aba_efetiva(&q.guias).map(str::to_owned);
    let mut clique: Option<(Guia, bool)> = None;
    let mut pontos = Vec::new();
    let mut area_abas = Rect::NOTHING;
    let modo = casca.estado.ribbon.modo;
    let mostra_corpo = casca.estado.ribbon.mostra_corpo() && modo != ModoRibbon::Recolhido;
    let nivel = casca.estado.keytips.nivel().clone();
    // Altura fixa por modo: a faixa das abas mais o corpo (clássico ou simples).
    let corpo = if !mostra_corpo || ativa.is_none() {
        0.0
    } else if modo == ModoRibbon::Simples {
        m.altura_ribbon_simples + 1.0
    } else {
        m.altura_ribbon_classico + 1.0
    };
    egui::Panel::top("casca.ribbon")
        .exact_size(m.altura_abas_ribbon + corpo + 2.0)
        .frame(
            Frame::new()
                .fill(p.superficie_2)
                .inner_margin(Margin::symmetric(8, 0))
                .stroke(Stroke::new(1.0, p.borda)),
        )
        .show(ui, |ui| {
            // A altura do Ribbon é a dos tokens: sem respiro vertical extra entre as linhas.
            ui.spacing_mut().item_spacing.y = 0.0;
            let faixa = ui.horizontal(|ui| {
                ui.set_height(m.altura_abas_ribbon);
                ui.spacing_mut().item_spacing.x = 2.0;
                for guia in &q.guias {
                    let (rotulo, keytip, contextual) = match guia {
                        Guia::Arquivo => (textos_arquivo.clone(), KEYTIP_ARQUIVO.to_owned(), false),
                        Guia::Aba(id) => match q.abas.iter().find(|a| &a.id == id) {
                            Some(a) => (a.rotulo.clone(), a.keytip.clone(), a.contextual),
                            None => continue,
                        },
                    };
                    let selecionada = match guia {
                        Guia::Arquivo => casca.estado.ribbon.bastidores_abertos,
                        Guia::Aba(id) => {
                            !casca.estado.ribbon.bastidores_abertos
                                && casca.estado.ribbon.mostra_corpo()
                                && ativa.as_deref() == Some(id.as_str())
                        }
                    };
                    let r = guia_ribbon(
                        ui,
                        &rotulo,
                        selecionada,
                        *guia == Guia::Arquivo,
                        contextual,
                        &p,
                        &m,
                    );
                    if r.clicked() || r.double_clicked() {
                        clique = Some((guia.clone(), r.double_clicked()));
                    }
                    if !keytip.is_empty() {
                        pontos.push((keytip, r.rect));
                    }
                }
                // À direita: recolher/expandir o Ribbon (Ctrl+F1).
                if let Some(recolher) = q.acoes.get(crate::casca::ids::RIBBON_RECOLHER) {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        botao_acao(
                            ui,
                            recolher,
                            TamanhoBotao::Icone,
                            &casca.estado.icones,
                            &p,
                            &m,
                        );
                    });
                }
            });
            area_abas = faixa.response.rect;
            if mostra_corpo
                && let Some(id) = &ativa
                && let Some(aba) = q.abas.iter().find(|a| &a.id == id)
            {
                let (linha, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
                ui.painter().rect_filled(linha, CornerRadius::ZERO, p.borda);
                let pts = corpo_do_ribbon(ui, aba, modo, q, casca, &p, &m);
                if nivel == NivelKeyTip::Acoes(aba.id.clone()) {
                    casca.estado.pontos_keytip.extend(pts);
                }
            }
        });
    if let Some((guia, duplo)) = clique {
        // O duplo clique chega também como clique simples no quadro anterior: desfaz o efeito
        // do simples antes de alternar o recolhido.
        casca.estado.ribbon.clicar_guia(&guia, duplo);
    }
    if nivel == NivelKeyTip::Guias {
        casca.estado.pontos_keytip.extend(pontos);
    }
    area_abas
}

fn guia_ribbon(
    ui: &mut Ui,
    rotulo: &str,
    selecionada: bool,
    arquivo: bool,
    contextual: bool,
    p: &Paleta,
    m: &Medidas,
) -> Response {
    let fonte = FontId::proportional(
        ui.style()
            .text_styles
            .get(&egui::TextStyle::Body)
            .map_or(14.0, |f| f.size),
    );
    let cor = if arquivo {
        p.sobre_destaque
    } else if selecionada {
        p.destaque_tinta
    } else if contextual {
        p.info
    } else {
        p.tinta
    };
    let g = ui.painter().layout_no_wrap(rotulo.to_owned(), fonte, cor);
    let tam = vec2(g.size().x + 20.0, m.altura_abas_ribbon - 4.0);
    let (rect, resp) = ui.allocate_exact_size(tam, Sense::click());
    let canto = CornerRadius::same(m.raio_m as u8);
    if arquivo {
        let fundo = if resp.hovered() {
            p.destaque_hover
        } else {
            p.destaque
        };
        ui.painter().rect_filled(rect, canto, fundo);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, canto, p.superficie_3);
    }
    if contextual {
        ui.painter().rect_filled(
            Rect::from_min_size(rect.min, vec2(rect.width(), 3.0)),
            CornerRadius::ZERO,
            p.info,
        );
    }
    ui.painter().galley(rect.center() - g.size() / 2.0, g, cor);
    if selecionada && !arquivo {
        ui.painter().rect_filled(
            Rect::from_min_max(
                pos2(rect.left() + 6.0, rect.bottom() - 2.0),
                pos2(rect.right() - 6.0, rect.bottom()),
            ),
            CornerRadius::same(1),
            p.destaque,
        );
    }
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, selecionada, rotulo)
    });
    resp
}

/// O corpo de uma aba. Devolve os KeyTips das Ações desenhadas.
fn corpo_do_ribbon<A: AppCasca>(
    ui: &mut Ui,
    aba: &ribbon::Aba,
    modo: ModoRibbon,
    q: &Quadro,
    casca: &mut Casca<A>,
    p: &Paleta,
    m: &Medidas,
) -> Vec<(String, Rect)> {
    let icones = casca.estado.icones.clone();
    let mut pontos = Vec::new();
    let anotar = |acao: &Acao, r: &Response, pontos: &mut Vec<(String, Rect)>| {
        if !acao.keytip.is_empty() {
            pontos.push((acao.keytip.clone(), r.rect));
        }
    };
    let simples = match modo {
        ModoRibbon::Simples => true,
        ModoRibbon::Classico => false,
        ModoRibbon::Recolhido => casca.estado.ribbon.modo_expandido == ModoRibbon::Simples,
    };
    if !simples {
        let recolhido = modo == ModoRibbon::Recolhido;
        pontos = ribbon_corpo::corpo_classico(ui, aba, recolhido, q, casca, p, m);
        ui.add_space(2.0);
    } else {
        let disponivel = ui.available_width();
        let larguras: Vec<f32> = aba
            .grupos
            .iter()
            .map(|g| {
                casca
                    .estado
                    .larguras_grupos
                    .get(&format!("{}/{}", aba.id, g.id))
                    .copied()
                    .unwrap_or(80.0)
            })
            .collect();
        let corte = ribbon::cortar(&larguras, 10.0, disponivel, 40.0);
        let mut medidas_novas = HashMap::new();
        ui.horizontal(|ui| {
            ui.set_min_height(m.altura_ribbon_simples - 8.0);
            for (n, grupo) in aba.grupos.iter().enumerate().take(corte.visiveis) {
                if n > 0 {
                    ui.separator();
                }
                let r = ui.horizontal(|ui| {
                    if let Some(c) = &grupo.controle {
                        casca.app.desenhar_controle_ribbon(ui, c, true);
                    }
                    ui.spacing_mut().item_spacing.x = 2.0;
                    for acao in grupo.acoes.iter().filter_map(|id| q.acoes.get(id)) {
                        let r = botao_acao(ui, acao, TamanhoBotao::Medio, &icones, p, m);
                        anotar(acao, &r, &mut pontos);
                    }
                    // Sem rótulo de grupo para ancorá-lo, o lançador vira um ícone ao fim.
                    if let Some(acao) = grupo.lancador.as_ref().and_then(|id| q.acoes.get(id)) {
                        let (area, _) = ui.allocate_exact_size(
                            vec2(lancador::LADO + 4.0, lancador::LADO),
                            Sense::hover(),
                        );
                        let id = ui.id().with(("casca.lancador", &grupo.id));
                        let r = lancador::desenhar(ui, area, id, acao, p);
                        anotar(acao, &r, &mut pontos);
                    }
                });
                medidas_novas.insert(format!("{}/{}", aba.id, grupo.id), r.response.rect.width());
            }
            if !corte.excedentes.is_empty() {
                ui.separator();
                let mais = casca.estado.textos.t("casca-ribbon-mais");
                ui.menu_button(RichText::new("…").strong(), |ui| {
                    for &i in &corte.excedentes {
                        let grupo = &aba.grupos[i];
                        ui.label(RichText::new(&grupo.rotulo).small().color(p.tinta_suave));
                        for acao in grupo.acoes.iter().filter_map(|id| q.acoes.get(id)) {
                            let r = botao_acao(ui, acao, TamanhoBotao::Medio, &icones, p, m);
                            if r.clicked() {
                                ui.close();
                            }
                        }
                        // O lançador do grupo que não coube: um item no fim da lista dele.
                        if let Some(acao) = grupo.lancador.as_ref().and_then(|id| q.acoes.get(id)) {
                            let texto = casca
                                .estado
                                .textos
                                .t_com("casca-ribbon-mais-opcoes", &[("grupo", &grupo.rotulo)]);
                            let r =
                                ui.add_enabled(acao.esta_habilitada(), egui::Button::new(texto));
                            if r.clicked() {
                                pedidos::executar(ui.ctx(), acao.id.clone());
                                ui.close();
                            }
                        }
                        ui.separator();
                    }
                })
                .response
                .on_hover_text(mais);
            }
        });
        casca.estado.larguras_grupos.extend(medidas_novas);
    }
    pontos
}

/// Modo recolhido: o corpo da aba abre por cima do conteúdo, logo abaixo das abas.
fn corpo_recolhido<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context, q: &Quadro, abas: Rect) {
    let e = &casca.estado.ribbon;
    if e.modo != ModoRibbon::Recolhido || !e.corpo_aberto || e.bastidores_abertos {
        return;
    }
    let Some(id) = e.aba_efetiva(&q.guias).map(str::to_owned) else {
        return;
    };
    let Some(aba) = q.abas.iter().find(|a| a.id == id) else {
        return;
    };
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let nivel = casca.estado.keytips.nivel().clone();
    let resp = egui::Area::new(Id::new("casca.ribbon.recolhido"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(abas.left(), abas.bottom() + 1.0))
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(p.superficie_2)
                .show(ui, |ui| {
                    // Numa Area a altura é livre: limita à do corpo expandido (os separadores
                    // verticais ocupam toda a altura disponível).
                    let altura = if casca.estado.ribbon.modo_expandido == ModoRibbon::Simples {
                        m.altura_ribbon_simples
                    } else {
                        m.altura_ribbon_classico
                    };
                    ui.set_max_height(altura);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    corpo_do_ribbon(ui, aba, ModoRibbon::Recolhido, q, casca, &p, &m)
                })
                .inner
        });
    if nivel == NivelKeyTip::Acoes(aba.id.clone()) {
        casca.estado.pontos_keytip.extend(resp.inner);
    }
    // O painel de um grupo recolhido é uma camada própria: clicar nele não é clicar fora.
    let painel_do_grupo = ctx.data(|d| d.get_temp::<Rect>(Id::new("casca.painel-grupo")));
    let fora = resp.response.clicked_elsewhere()
        && !ctx.input(|i| i.pointer.interact_pos()).is_some_and(|pos| {
            abas.contains(pos)
                || (casca.estado.ribbon.grupo_aberto.is_some()
                    && painel_do_grupo.is_some_and(|r| r.contains(pos)))
        });
    if fora || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        casca.estado.ribbon.corpo_aberto = false;
    }
}

fn bastidores<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let secoes = casca.app.secoes_bastidores();
    let atual = casca
        .estado
        .secao_bastidores
        .clone()
        .filter(|s| secoes.iter().any(|x| &x.id == s))
        .or_else(|| secoes.first().map(|s| s.id.clone()));
    let voltar = casca.estado.textos.t("casca-bastidores-voltar");
    let icones = casca.estado.icones.clone();
    let mut escolhida = None;
    egui::CentralPanel::default()
        .frame(Frame::new().fill(p.superficie_1))
        .show(ui, |ui| {
            egui::Panel::left("casca.bastidores.menu")
                .exact_size(220.0)
                .frame(Frame::new().fill(p.destaque).inner_margin(Margin::same(8)))
                .show(ui, |ui| {
                    if botao_voltar_dos_bastidores(ui, &icones, &voltar, p.sobre_destaque).clicked()
                    {
                        pedidos::pedir(ui.ctx(), Pedido::FecharBastidores);
                    }
                    ui.add_space(12.0);
                    for s in &secoes {
                        let sel = atual.as_deref() == Some(s.id.as_str());
                        let rotulo = RichText::new(s.rotulo.clone()).color(p.sobre_destaque);
                        let rotulo = if sel { rotulo.strong() } else { rotulo };
                        let (rect, resp) = ui.allocate_exact_size(
                            vec2(ui.available_width(), m.altura_controle),
                            Sense::click(),
                        );
                        if sel || resp.hovered() {
                            ui.painter().rect_filled(
                                rect,
                                CornerRadius::same(m.raio_m as u8),
                                p.destaque_hover,
                            );
                        }
                        let mut x_texto = rect.left() + 10.0;
                        if let Some((g, fam)) = icones.glifo_e_familia(&s.icone) {
                            let gal = ui.painter().layout_no_wrap(
                                g.to_owned(),
                                FontId::new(14.0, fam),
                                p.sobre_destaque,
                            );
                            let larg = gal.size().x;
                            ui.painter().galley(
                                pos2(x_texto, rect.center().y - gal.size().y / 2.0),
                                gal,
                                p.sobre_destaque,
                            );
                            x_texto += larg.max(14.0) + 8.0;
                        }
                        ui.painter().text(
                            pos2(x_texto, rect.center().y),
                            Align2::LEFT_CENTER,
                            rotulo.text(),
                            FontId::proportional(14.0),
                            p.sobre_destaque,
                        );
                        if resp.clicked() {
                            escolhida = Some(s.id.clone());
                        }
                    }
                });
            egui::CentralPanel::default()
                .frame(
                    Frame::new()
                        .fill(p.superficie_1)
                        .inner_margin(Margin::same(24)),
                )
                .show(ui, |ui| {
                    if let Some(id) = &atual {
                        egui::ScrollArea::vertical()
                            .auto_shrink(false)
                            .show(ui, |ui| casca.app.desenhar_bastidores(ui, id));
                    }
                });
        });
    if let Some(id) = escolhida {
        casca.estado.secao_bastidores = Some(id);
    } else if casca.estado.secao_bastidores.is_none() {
        casca.estado.secao_bastidores = atual;
    }
}

/// Selo em pílula ("fatia 2"): a única forma arredondada além dos chips (ADR-018).
fn selo_pilula(ui: &mut Ui, texto: &str, p: &Paleta) {
    let g =
        ui.painter()
            .layout_no_wrap(texto.to_owned(), FontId::proportional(10.5), p.tinta_suave);
    let (rect, _) = ui.allocate_exact_size(g.size() + vec2(10.0, 4.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(255), p.superficie_3);
    ui.painter()
        .galley(rect.min + vec2(5.0, 2.0), g, p.tinta_suave);
}

/// Voltar e Avançar da trilha: o glifo do app quando a família tem o nome, senão a seta vetorial.
fn botao_de_navegacao(
    ui: &mut Ui,
    icones: &FamiliaDeIcones,
    nome: &str,
    habilitado: bool,
    dica: &str,
) -> Response {
    if let Some(g) = icones.get(nome) {
        let texto = RichText::new(g).font(FontId::new(14.0, icones.familia()));
        let r = ui.add_enabled(habilitado, egui::Button::new(texto).frame(false));
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, habilitado, dica));
        return r.on_hover_text(dica);
    }
    let vetor = Glifo::da_casca(nome).unwrap_or(Glifo::Mais);
    ui.add_enabled_ui(habilitado, |ui| glifos::botao_glifo(ui, vetor, 22.0, dica))
        .inner
}

/// "Voltar" no alto do menu dos Bastidores: seta do app ou vetorial, mais o rótulo.
fn botao_voltar_dos_bastidores(
    ui: &mut Ui,
    icones: &FamiliaDeIcones,
    rotulo: &str,
    cor: Color32,
) -> Response {
    let g = ui
        .painter()
        .layout_no_wrap(rotulo.to_owned(), FontId::proportional(14.0), cor);
    let seta = icones.get("voltar").map(|t| {
        ui.painter()
            .layout_no_wrap(t.to_owned(), FontId::new(14.0, icones.familia()), cor)
    });
    let largura_seta = seta.as_ref().map_or(16.0, |s| s.size().x);
    let (rect, resp) = ui.allocate_exact_size(
        vec2(largura_seta + 8.0 + g.size().x + 8.0, 26.0),
        Sense::click(),
    );
    if resp.hovered() || resp.has_focus() {
        ui.painter().rect_filled(
            rect,
            CornerRadius::same(4),
            ui.visuals().widgets.hovered.weak_bg_fill,
        );
    }
    let x = rect.left() + 4.0;
    match seta {
        Some(s) => {
            ui.painter()
                .galley(pos2(x, rect.center().y - s.size().y / 2.0), s, cor);
        }
        None => glifos::seta(
            ui.painter(),
            Rect::from_center_size(pos2(x + 8.0, rect.center().y), vec2(16.0, 16.0)),
            glifos::Direcao::Esquerda,
            cor,
        ),
    }
    ui.painter().galley(
        pos2(x + largura_seta + 8.0, rect.center().y - g.size().y / 2.0),
        g,
        cor,
    );
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, rotulo));
    resp
}

/// Voltar, Avançar e a trilha de um lugar. Com `controles`, reserva o resto da linha à direita
/// para `AppCasca::desenhar_controles_da_trilha`; o painel flutuante passa `false` e chama o
/// método ele mesmo, junto dos botões dele.
fn barra_da_trilha<A: AppCasca>(
    ui: &mut Ui,
    app: &mut A,
    historico: &navegacao::Historico,
    local: Local,
    controles: bool,
    icones: &FamiliaDeIcones,
    p: &Paleta,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let rv = botao_de_navegacao(
            ui,
            icones,
            "voltar",
            historico.pode_voltar(),
            "Voltar (Alt+←)",
        );
        if rv.clicked() {
            pedidos::pedir(ui.ctx(), Pedido::Voltar(local));
        }
        let ra = botao_de_navegacao(
            ui,
            icones,
            "avancar",
            historico.pode_avancar(),
            "Avançar (Alt+→)",
        );
        if ra.clicked() {
            pedidos::pedir(ui.ctx(), Pedido::Avancar(local));
        }
        ui.add_space(6.0);
        let trilha = app.trilha(historico.atual());
        let n = trilha.len();
        for (i, elo) in trilha.into_iter().enumerate() {
            if i > 0 {
                let (r, _) = ui.allocate_exact_size(vec2(12.0, 16.0), Sense::hover());
                glifos::chevron(
                    ui.painter(),
                    r.expand2(vec2(-1.0, 0.0)),
                    glifos::Direcao::Direita,
                    p.tinta_suave,
                );
            }
            let ultimo = i + 1 == n;
            match elo.rota {
                Some(rota) if !ultimo => {
                    pedidos::link_item(ui, elo.rotulo, rota);
                }
                _ => {
                    let t = RichText::new(elo.rotulo);
                    ui.label(if ultimo {
                        t.strong().color(p.tinta)
                    } else {
                        t.color(p.tinta_suave)
                    });
                }
            }
        }
        if controles {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                app.desenhar_controles_da_trilha(ui, historico.atual(), local);
            });
        }
    });
}

fn centro<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let p = tema.paleta;
    let rota = casca.estado.historico.atual().clone();
    let icones = casca.estado.icones.clone();
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(p.superficie_0)
                .inner_margin(Margin::symmetric(12, 6)),
        )
        .show(ui, |ui| {
            pedidos::definir_local(ui.ctx(), Local::Centro);
            barra_da_trilha(
                ui,
                &mut casca.app,
                &casca.estado.historico,
                Local::Centro,
                true,
                &icones,
                &p,
            );
            ui.separator();
            casca.app.desenhar_pagina(ui, &rota, Local::Centro);
        });
}

fn centro_ou_maximizado<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    if casca.estado.maximizado.is_some() {
        maximizado(casca, ui);
    } else {
        centro(casca, ui);
    }
}

/// O painel do dock ou a região do app maximizada: um cabeçalho (título e Restaurar) e o
/// conteúdo ocupando todo o centro. Ribbon e barra de status continuam.
fn maximizado<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    let Some(id) = casca.estado.maximizado.clone() else {
        return;
    };
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let p = tema.paleta;
    let painel = casca.app.paineis().into_iter().find(|x| x.id == id);
    let titulo = match &painel {
        Some(x) => x.titulo.clone(),
        None => casca.app.titulo_da_regiao(&id),
    };
    let restaurar = casca.estado.textos.t("casca-restaurar");
    let dica = casca.estado.textos.t("casca-restaurar-dica");
    egui::CentralPanel::default()
        .frame(
            Frame::new()
                .fill(p.superficie_0)
                .inner_margin(Margin::symmetric(12, 6)),
        )
        .show(ui, |ui| {
            pedidos::definir_local(ui.ctx(), Local::Centro);
            ui.horizontal(|ui| {
                ui.label(RichText::new(titulo).strong().color(p.tinta));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(restaurar).on_hover_text(dica).clicked() {
                        pedidos::restaurar(ui.ctx());
                    }
                });
            });
            ui.separator();
            if painel.is_some() {
                egui::ScrollArea::vertical()
                    .id_salt(("casca.maximizado", id.as_str()))
                    .auto_shrink(false)
                    .show(ui, |ui| casca.app.desenhar_painel(ui, &id));
            } else {
                casca.app.desenhar_regiao(ui, &id);
            }
        });
}

struct ComportamentoDock<'a, A> {
    app: &'a mut A,
    titulos: &'a HashMap<String, String>,
    altura_aba: f32,
    paleta: Paleta,
    /// Painéis fechados pelo X da aba neste quadro (viram "escondidos", não somem da árvore).
    fechados: Vec<String>,
}

impl<A: AppCasca> egui_tiles::Behavior<String> for ComportamentoDock<'_, A> {
    fn pane_ui(
        &mut self,
        ui: &mut Ui,
        _tile: egui_tiles::TileId,
        pane: &mut String,
    ) -> egui_tiles::UiResponse {
        Frame::new().inner_margin(Margin::same(8)).show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt(("casca.dock", pane.as_str()))
                .auto_shrink(false)
                .show(ui, |ui| self.app.desenhar_painel(ui, pane));
        });
        egui_tiles::UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &String) -> egui::WidgetText {
        self.titulos
            .get(pane)
            .cloned()
            .unwrap_or_else(|| pane.clone())
            .into()
    }

    fn tab_bar_height(&self, _style: &egui::Style) -> f32 {
        self.altura_aba
    }

    fn tab_bar_color(&self, _visuals: &egui::Visuals) -> Color32 {
        self.paleta.superficie_2
    }

    fn is_tab_closable(
        &self,
        tiles: &egui_tiles::Tiles<String>,
        tile_id: egui_tiles::TileId,
    ) -> bool {
        matches!(tiles.get(tile_id), Some(egui_tiles::Tile::Pane(_)))
    }

    fn on_tab_close(
        &mut self,
        tiles: &mut egui_tiles::Tiles<String>,
        tile_id: egui_tiles::TileId,
    ) -> bool {
        if let Some(egui_tiles::Tile::Pane(id)) = tiles.get(tile_id) {
            self.fechados.push(id.clone());
        }
        // Não remove: o painel só fica escondido e volta pela caixa dele em Exibir.
        false
    }

    fn simplification_options(&self) -> egui_tiles::SimplificationOptions {
        egui_tiles::SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..Default::default()
        }
    }
}

/// Monta a árvore do dock: uma pilha de abas por número de `pilha`, empilhadas de cima para
/// baixo.
pub(crate) fn montar_dock(paineis: &[crate::app::PainelDock]) -> egui_tiles::Tree<String> {
    let mut tiles = egui_tiles::Tiles::default();
    let mut pilhas: Vec<u8> = paineis.iter().map(|p| p.pilha).collect();
    pilhas.sort_unstable();
    pilhas.dedup();
    let grupos: Vec<egui_tiles::TileId> = pilhas
        .iter()
        .map(|n| {
            let filhos = paineis
                .iter()
                .filter(|p| p.pilha == *n)
                .map(|p| tiles.insert_pane(p.id.clone()))
                .collect();
            tiles.insert_tab_tile(filhos)
        })
        .collect();
    let raiz = if grupos.len() == 1 {
        grupos[0]
    } else {
        tiles.insert_vertical_tile(grupos)
    };
    egui_tiles::Tree::new("casca.dock", raiz, tiles)
}

fn dock<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    let paineis = casca.app.paineis();
    if paineis.is_empty() {
        return;
    }
    let assinatura: Vec<String> = paineis.iter().map(|p| p.id.clone()).collect();
    if casca.estado.dock.is_none() || casca.estado.assinatura_dock != assinatura {
        casca.estado.dock = Some(montar_dock(&paineis));
        casca.estado.assinatura_dock = assinatura;
        for p in &paineis {
            casca
                .estado
                .paineis_visiveis
                .entry(p.id.clone())
                .or_insert(p.visivel_por_padrao);
        }
    }
    if let Some(id) = casca.estado.painel_a_ativar.take()
        && let Some(arvore) = casca.estado.dock.as_mut()
    {
        crate::casca::ativar_painel(arvore, &id);
    }
    let algum = paineis.iter().any(|p| casca.painel_visivel(&p.id));
    if !algum {
        return;
    }
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let titulos: HashMap<String, String> = paineis
        .iter()
        .map(|x| (x.id.clone(), x.titulo.clone()))
        .collect();
    let visiveis = casca.estado.paineis_visiveis.clone();
    let Some(arvore) = casca.estado.dock.as_mut() else {
        return;
    };
    let ids: Vec<(egui_tiles::TileId, String)> = arvore
        .tiles
        .iter()
        .filter_map(|(tid, t)| match t {
            egui_tiles::Tile::Pane(id) => Some((*tid, id.clone())),
            egui_tiles::Tile::Container(_) => None,
        })
        .collect();
    for (tid, id) in ids {
        arvore.set_visible(tid, visiveis.get(&id).copied().unwrap_or(false));
    }
    let app = &mut casca.app;
    let fechados = egui::Panel::right("casca.dock")
        .resizable(true)
        .default_size(340.0)
        .size_range(220.0..=720.0)
        .frame(
            Frame::new()
                .fill(p.superficie_1)
                .stroke(Stroke::new(1.0, p.borda)),
        )
        .show(ui, |ui| {
            pedidos::definir_local(ui.ctx(), Local::Centro);
            let mut comportamento = ComportamentoDock {
                app,
                titulos: &titulos,
                altura_aba: m.altura_cabecalho_painel,
                paleta: p,
                fechados: Vec::new(),
            };
            arvore.ui(&mut comportamento, ui);
            comportamento.fechados
        })
        .inner;
    for id in fechados {
        casca.estado.paineis_visiveis.insert(id, false);
    }
}

fn barra_de_status<A: AppCasca>(casca: &mut Casca<A>, ui: &mut Ui) {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let segmentos = casca.app.status();
    let erros = casca.estado.erros.clone();
    let icones = casca.estado.icones.clone();
    let mut clicado = None;
    egui::Panel::bottom("casca.status")
        .exact_size(m.altura_status)
        .frame(
            Frame::new()
                .fill(p.superficie_2)
                .inner_margin(Margin::symmetric(8, 0))
                .stroke(Stroke::new(1.0, p.borda)),
        )
        .show(ui, |ui| {
            // Controles da barra cabem na altura dela (o padrão do egui é 32 px).
            ui.spacing_mut().interact_size.y = m.altura_status - 4.0;
            ui.spacing_mut().button_padding.y = 0.0;
            ui.horizontal_centered(|ui| {
                let mut desenhar = |ui: &mut Ui, s: &crate::app::SegmentoStatus| {
                    let cor = match s.tom {
                        Tom::Neutro => p.tinta_suave,
                        Tom::Info => p.info,
                        Tom::Sucesso => p.sucesso,
                        Tom::Aviso => p.aviso,
                        Tom::Perigo => p.perigo,
                    };
                    // Ícone e texto em rótulos separados: a fonte do ícone tem outras métricas
                    // e, no mesmo texto, desalinharia a linha de base.
                    if let Some((g, fam)) = icones.glifo_e_familia(&s.icone) {
                        ui.add(
                            egui::Label::new(
                                RichText::new(g).font(FontId::new(11.0, fam)).color(cor),
                            )
                            .selectable(false),
                        );
                    }
                    let rt = RichText::new(&s.texto).small().color(cor);
                    let r = if s.clicavel {
                        ui.add(egui::Button::new(rt).frame(false))
                    } else {
                        ui.label(rt)
                    };
                    let r = if s.dica.is_empty() {
                        r
                    } else {
                        r.on_hover_text(&s.dica)
                    };
                    if s.clicavel && r.clicked() {
                        clicado = Some(s.id.clone());
                    }
                };
                for s in segmentos.iter().filter(|s| !s.a_direita) {
                    desenhar(ui, s);
                    ui.label(RichText::new("·").small().color(p.borda_forte));
                }
                for erro in &erros {
                    ui.label(RichText::new(format!("⚠ {erro}")).small().color(p.perigo));
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    for s in segmentos.iter().filter(|s| s.a_direita) {
                        desenhar(ui, s);
                    }
                });
            });
        });
    if let Some(id) = clicado {
        casca.app.ao_clicar_status(ui.ctx(), &id);
    }
}

fn flutuantes<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context) {
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let p = tema.paleta;
    let icones = casca.estado.icones.clone();
    let t_centro = casca.estado.textos.t("casca-flutuante-abrir-no-centro");
    let t_destacar = casca.estado.textos.t("casca-flutuante-destacar");
    let t_recolocar = casca.estado.textos.t("casca-flutuante-recolocar");
    for id in casca.estado.flutuantes.ids() {
        let Some(painel) = casca.estado.flutuantes.get(id).cloned() else {
            continue;
        };
        let rota = painel.historico.atual().clone();
        let titulo = casca.app.titulo_da_rota(&rota);
        let local = Local::Flutuante(id);
        let mut acao_cabecalho: Option<bool> = None;
        let app = &mut casca.app;
        let conteudo = |ui: &mut Ui, app: &mut A, acao: &mut Option<bool>| {
            ui.horizontal(|ui| {
                barra_da_trilha(ui, app, &painel.historico, local, false, &icones, &p);
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let rotulo = if painel.destacado {
                        &t_recolocar
                    } else {
                        &t_destacar
                    };
                    if ui.small_button(rotulo).clicked() {
                        *acao = Some(!painel.destacado);
                    }
                    if ui.small_button(&t_centro).clicked() {
                        pedidos::pedir(
                            ui.ctx(),
                            Pedido::Abrir {
                                rota: rota.clone(),
                                local: Local::Centro,
                            },
                        );
                    }
                    app.desenhar_controles_da_trilha(ui, &rota, local);
                });
            });
            ui.separator();
            pedidos::definir_local(ui.ctx(), local);
            app.desenhar_pagina(ui, &rota, local);
            pedidos::definir_local(ui.ctx(), Local::Centro);
        };
        let mut fechar = false;
        if painel.destacado {
            let vid = egui::ViewportId::from_hash_of(("casca.flutuante", id));
            let construtor = egui::ViewportBuilder::default()
                .with_title(titulo.clone())
                .with_inner_size([560.0, 640.0]);
            let recolocar = ctx.show_viewport_immediate(vid, construtor, |ui, classe| {
                match classe {
                    egui::ViewportClass::EmbeddedWindow => conteudo(ui, app, &mut acao_cabecalho),
                    _ => {
                        egui::CentralPanel::default()
                            .frame(
                                Frame::new()
                                    .fill(p.superficie_1)
                                    .inner_margin(Margin::same(10)),
                            )
                            .show(ui, |ui| conteudo(ui, app, &mut acao_cabecalho));
                    }
                }
                ui.input(|i| i.viewport().close_requested())
            });
            if recolocar {
                acao_cabecalho = Some(false);
            }
        } else {
            let mut aberto = true;
            // Em cascata a partir do centro da área livre, para não cobrir o Ribbon.
            let area = ctx.content_rect();
            let passo = (id % 6) as f32 * 28.0;
            egui::Window::new(titulo)
                .id(Id::new(("casca.flutuante", id)))
                .default_pos(pos2(
                    area.center().x - 160.0 + passo,
                    area.top() + 190.0 + passo,
                ))
                .open(&mut aberto)
                .default_size([480.0, 520.0])
                .resizable(true)
                .collapsible(false)
                .show(ctx, |ui| conteudo(ui, app, &mut acao_cabecalho));
            fechar = !aberto;
        }
        if let Some(destacar) = acao_cabecalho {
            casca.estado.flutuantes.destacar(id, destacar);
        }
        if fechar {
            casca.estado.flutuantes.fechar(id);
        }
    }
}

fn desenhar_paleta<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context, q: &Quadro) {
    if !casca.estado.paleta.aberta {
        return;
    }
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let (p, m) = (tema.paleta, tema.medidas);
    let entradas = paleta::entradas_com_textos(
        &q.acoes,
        &casca.app.navegacao(),
        &casca.app.destinos(),
        &casca.estado.textos.t("casca-paleta-area"),
        &crate::i18n::TextosFixos::do_contexto(ctx),
    );
    let dica = casca.estado.textos.t("casca-paleta-busca");
    let icones = casca.estado.icones.clone();
    let estado = &mut casca.estado.paleta;
    let mostradas = paleta::visiveis(&entradas, &estado.busca);
    let (baixo, cima, enter, ctrl) = ctx.input_mut(|i| {
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
            i.key_pressed(egui::Key::Enter),
            i.modifiers.command,
        )
    });
    if baixo {
        estado.mover(1, mostradas.len());
    }
    if cima {
        estado.mover(-1, mostradas.len());
    }
    let mut ativar_linha: Option<usize> = enter.then_some(estado.selecionada);
    let vazia = casca.estado.textos.t_com(
        "casca-paleta-vazia",
        &[("busca", &casca.estado.paleta.busca)],
    );
    let estado = &mut casca.estado.paleta;
    let resposta = egui::Modal::new(Id::new("casca.paleta"))
        .frame(
            Frame::popup(&ctx.global_style())
                .fill(p.superficie_1)
                .corner_radius(CornerRadius::same(m.raio_xl as u8)),
        )
        .show(ctx, |ui| {
            ui.set_width(560.0);
            let campo = ui.add(
                egui::TextEdit::singleline(&mut estado.busca)
                    .hint_text(dica)
                    .font(egui::TextStyle::Name(crate::tema::CORPO_GRANDE.into()))
                    .desired_width(f32::INFINITY),
            );
            campo.request_focus();
            if campo.changed() {
                estado.selecionada = 0;
            }
            ui.add_space(4.0);
            if mostradas.is_empty() {
                ui.label(RichText::new(vazia).color(p.tinta_suave));
            }
            egui::ScrollArea::vertical()
                .max_height(380.0)
                .show(ui, |ui| {
                    for (linha, &i) in mostradas.iter().enumerate().take(80) {
                        let e = &entradas[i];
                        let sel = linha == estado.selecionada;
                        let (rect, r) = ui.allocate_exact_size(
                            vec2(ui.available_width(), m.altura_controle),
                            Sense::click(),
                        );
                        if sel || r.hovered() {
                            ui.painter().rect_filled(
                                rect,
                                CornerRadius::same(m.raio_m as u8),
                                if sel {
                                    p.destaque_sutil
                                } else {
                                    p.superficie_3
                                },
                            );
                        }
                        if sel {
                            ui.scroll_to_rect(rect, None);
                        }
                        let cor = if e.habilitada() {
                            p.tinta
                        } else {
                            p.tinta_desabilitada
                        };
                        let mut x = rect.left() + 8.0;
                        if let Some((g, fam)) = icones.glifo_e_familia(&e.icone) {
                            ui.painter().text(
                                pos2(x, rect.center().y),
                                Align2::LEFT_CENTER,
                                g,
                                FontId::new(m.icone_p, fam),
                                cor,
                            );
                        }
                        x += m.icone_p + 8.0;
                        ui.painter().text(
                            pos2(x, rect.center().y),
                            Align2::LEFT_CENTER,
                            &e.rotulo,
                            FontId::proportional(14.0),
                            cor,
                        );
                        let detalhe = match &e.motivo {
                            Some(motivo) => motivo.clone(),
                            None => e.detalhe.clone(),
                        };
                        ui.painter().text(
                            pos2(rect.right() - 8.0, rect.center().y),
                            Align2::RIGHT_CENTER,
                            detalhe,
                            FontId::proportional(12.0),
                            p.tinta_suave,
                        );
                        if r.clicked() {
                            ativar_linha = Some(linha);
                        }
                    }
                });
        });
    if let Some(linha) = ativar_linha
        && let Some(alvo) = paleta::ativar(&entradas, &mostradas, linha)
    {
        match alvo {
            Alvo::Acao(id) => pedidos::executar(ctx, id),
            Alvo::Destino(rota) => {
                pedidos::pedir(ctx, pedidos::pedido_do_clique(rota, Local::Centro, ctrl))
            }
        }
        casca.estado.paleta.fechar();
    }
    if resposta.should_close() {
        casca.estado.paleta.fechar();
    }
}

fn mapa_de_atalhos<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context, q: &Quadro) {
    if !casca.estado.mapa_de_atalhos_aberto {
        return;
    }
    let tema = std::sync::Arc::clone(&casca.estado.tema);
    let p = tema.paleta;
    let titulo = casca.estado.textos.t("casca-mapa-atalhos");
    let da_janela = casca.estado.textos.t("casca-mapa-atalhos-casca");
    let outros = casca.estado.textos.t("casca-mapa-atalhos-outros");
    let mapa = q.acoes.mapa_de_atalhos();
    let resposta = egui::Modal::new(Id::new("casca.mapa-atalhos")).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.heading(titulo);
        ui.add_space(8.0);
        egui::ScrollArea::vertical()
            .max_height(480.0)
            .show(ui, |ui| {
                for (cabecalho, da_casca) in [
                    (da_janela.as_str(), true),
                    (casca.estado.titulo.as_str(), false),
                ] {
                    ui.label(
                        RichText::new(cabecalho)
                            .small()
                            .strong()
                            .color(p.tinta_suave),
                    );
                    egui::Grid::new(("casca.mapa", da_casca))
                        .striped(true)
                        .num_columns(2)
                        .show(ui, |ui| {
                            for (atalho, rotulo, id) in mapa
                                .iter()
                                .filter(|(_, _, id)| id.starts_with("casca.") == da_casca)
                            {
                                ui.label(RichText::new(atalho.to_string()).monospace());
                                ui.label(*rotulo).on_hover_text(*id);
                                ui.end_row();
                            }
                        });
                    ui.add_space(8.0);
                }
                // KeyTips e mouse, que não são Ações.
                ui.label(RichText::new(outros.as_str()).small().color(p.tinta_suave));
            });
    });
    if resposta.should_close() {
        casca.estado.mapa_de_atalhos_aberto = false;
    }
}

fn keytips<A: AppCasca>(casca: &mut Casca<A>, ctx: &egui::Context) {
    if !casca.estado.keytips.ativo() {
        return;
    }
    let p = casca.estado.tema.paleta;
    let digitado = casca.estado.keytips.digitado().to_owned();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Tooltip,
        Id::new("casca.keytips"),
    ));
    for (letras, rect) in &casca.estado.pontos_keytip {
        if !letras.starts_with(&digitado) {
            continue;
        }
        let g = painter.layout_no_wrap(letras.clone(), FontId::proportional(11.0), p.superficie_0);
        let caixa = Rect::from_center_size(
            pos2(rect.center().x, rect.bottom() - 2.0),
            g.size() + vec2(8.0, 4.0),
        );
        painter.rect_filled(caixa, CornerRadius::same(3), p.tinta);
        painter.galley(caixa.min + vec2(4.0, 2.0), g, p.superficie_0);
    }
}

/// Seletor de Tema, Densidade e Escala, para o app pôr na seção de Opções dos bastidores. Lê o
/// estado do `Context` e enfileira os pedidos de troca.
pub fn opcoes_de_aparencia(ui: &mut Ui, textos: &crate::i18n::Textos) {
    let (Some(ativo), Some(catalogo)) = (
        TemaAtivo::do_contexto(ui.ctx()),
        catalogo_do_contexto(ui.ctx()),
    ) else {
        return;
    };
    ui.heading(textos.t("casca-aparencia-tema"));
    let mut familias: Vec<&str> = Vec::new();
    for d in catalogo.descricoes() {
        if !familias.contains(&d.familia.as_str()) {
            familias.push(&d.familia);
        }
    }
    for familia in familias {
        ui.label(
            RichText::new(familia)
                .small()
                .color(ativo.paleta.tinta_suave),
        );
        ui.horizontal_wrapped(|ui| {
            for d in catalogo
                .descricoes()
                .iter()
                .filter(|d| d.familia == familia)
            {
                let sel = d.id == ativo.tema.id;
                let r = ui
                    .add(egui::Button::selectable(sel, &d.nome))
                    .on_hover_text(&d.inspiracao);
                if r.clicked() && !sel {
                    pedidos::pedir(ui.ctx(), Pedido::Tema(d.id.clone()));
                }
            }
        });
    }
    ui.add_space(12.0);
    ui.heading(textos.t("casca-aparencia-densidade"));
    ui.horizontal(|ui| {
        for (d, rotulo) in [
            (
                Densidade::Confortavel,
                textos.t("casca-aparencia-confortavel"),
            ),
            (Densidade::Compacta, textos.t("casca-aparencia-compacta")),
        ] {
            if ui
                .add(egui::Button::selectable(ativo.densidade == d, rotulo))
                .clicked()
            {
                pedidos::pedir(ui.ctx(), Pedido::Densidade(d));
            }
        }
    });
    ui.add_space(12.0);
    ui.heading(textos.t("casca-aparencia-escala"));
    ui.horizontal(|ui| {
        for e in ESCALAS {
            let sel = (ativo.escala - e).abs() < 0.001;
            if ui
                .add(egui::Button::selectable(sel, format!("{:.0}%", e * 100.0)))
                .clicked()
            {
                pedidos::pedir(ui.ctx(), Pedido::Escala(e));
            }
        }
    });
}

/// Uma aba da página de um item ("Movimentações", "Registros · a conferir", "Rastro").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AbaDePagina {
    pub id: String,
    pub rotulo: String,
    pub contagem: Option<u64>,
    /// Desabilitada, com o motivo na dica ("Chega com o livro-caixa, na fatia 2").
    pub motivo_indisponivel: Option<String>,
}

impl AbaDePagina {
    pub fn nova(id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            contagem: None,
            motivo_indisponivel: None,
        }
    }

    pub fn contagem(mut self, n: u64) -> Self {
        self.contagem = Some(n);
        self
    }

    pub fn indisponivel(mut self, motivo: impl Into<String>) -> Self {
        self.motivo_indisponivel = Some(motivo.into());
        self
    }
}

/// A aba guardada para a página da rota, ou a primeira disponível.
pub fn aba_escolhida(
    ctx: &egui::Context,
    rota: &crate::Rota,
    abas: &[AbaDePagina],
) -> Option<String> {
    let id = Id::new(("casca.abas-de-pagina", rota.como_texto()));
    let guardada = ctx.data(|d| d.get_temp::<String>(id));
    guardada
        .filter(|g| {
            abas.iter()
                .any(|a| &a.id == g && a.motivo_indisponivel.is_none())
        })
        .or_else(|| {
            abas.iter()
                .find(|a| a.motivo_indisponivel.is_none())
                .map(|a| a.id.clone())
        })
}

/// As abas da página de um item, com as indisponíveis desabilitadas e o motivo na dica. A
/// escolha fica guardada por rota (Voltar devolve a página na mesma aba). Devolve o id da aba
/// aberta.
pub fn abas_de_pagina(ui: &mut Ui, rota: &crate::Rota, abas: &[AbaDePagina]) -> Option<String> {
    let atual = aba_escolhida(ui.ctx(), rota, abas);
    let p = TemaAtivo::paleta_do_contexto(ui.ctx());
    let (tinta, tinta_ativa, desabilitada, sublinhado, borda) = match p {
        Some(p) => (
            p.tinta,
            p.destaque_tinta,
            p.tinta_desabilitada,
            p.destaque,
            p.borda,
        ),
        None => {
            let v = ui.visuals();
            (
                v.text_color(),
                v.hyperlink_color,
                v.weak_text_color(),
                v.hyperlink_color,
                v.window_stroke.color,
            )
        }
    };
    let mut nova = None;
    let faixa = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        for aba in abas {
            let ativa = atual.as_deref() == Some(aba.id.as_str());
            let habilitada = aba.motivo_indisponivel.is_none();
            let cor = if !habilitada {
                desabilitada
            } else if ativa {
                tinta_ativa
            } else {
                tinta
            };
            let texto = match aba.contagem {
                Some(n) => format!("{}  {n}", aba.rotulo),
                None => aba.rotulo.clone(),
            };
            let g = ui
                .painter()
                .layout_no_wrap(texto, FontId::proportional(13.5), cor);
            let (rect, resp) =
                ui.allocate_exact_size(g.size() + vec2(20.0, 12.0), sentido(habilitada));
            if habilitada && resp.hovered() && !ativa {
                ui.painter().rect_filled(
                    rect,
                    CornerRadius::same(4),
                    ui.visuals().widgets.hovered.weak_bg_fill,
                );
            }
            ui.painter().galley(rect.center() - g.size() / 2.0, g, cor);
            if ativa {
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        pos2(rect.left() + 6.0, rect.bottom() - 2.0),
                        pos2(rect.right() - 6.0, rect.bottom()),
                    ),
                    CornerRadius::same(1),
                    sublinhado,
                );
            }
            let resp = match &aba.motivo_indisponivel {
                Some(m) => resp.on_hover_text(m),
                None => resp,
            };
            if habilitada && resp.clicked() {
                nova = Some(aba.id.clone());
            }
        }
    });
    let r = faixa.response.rect;
    ui.painter()
        .hline(r.x_range(), r.bottom(), Stroke::new(1.0, borda));
    if let Some(id) = nova {
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                Id::new(("casca.abas-de-pagina", rota.como_texto())),
                id.clone(),
            )
        });
        return Some(id);
    }
    atual
}
