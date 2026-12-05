//! Páginas transversais da galeria: a mesma cena em dois temas, o inspetor de tokens, o
//! catálogo de ícones, o relatório de contraste e o contrato de foco.

use crate::eixos::Vigente;
use bancada_casca::bancada_design::contraste::{Par, relatorio};
use bancada_casca::bancada_design::{Rgba, TemaDs};
use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::egui::{
    self, Align2, Color32, CornerRadius, FontId, Id, Rect, RichText, Sense, Stroke, StrokeKind,
    pos2, vec2,
};
use bancada_casca::icones::TracoDeIcone;
use bancada_casca::tema::ds::cor_egui;
use bancada_casca::{FamiliaDeIcones, ids_do_catalogo};
use std::collections::BTreeMap;
use std::sync::Arc;

/// O nível dos tokens no inspetor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Nivel {
    Primitivos,
    Semanticos,
    #[default]
    Componentes,
}

/// Um desenho do catálogo de ícones.
struct Desenho {
    id: String,
    dominio: String,
    espelha: bool,
}

/// O estado das páginas transversais.
#[derive(Default)]
pub struct Transversais {
    cena_a: Option<String>,
    cena_b: Option<String>,
    tokens_tema: Option<String>,
    tokens_filtro: String,
    tokens_nivel: Nivel,
    icones_filtro: String,
    icones_tamanho: Option<f32>,
    desenhos: Vec<Desenho>,
    contraste_tema: Option<String>,
    so_falhas: bool,
    resumo: Option<Vec<(String, usize, usize)>>,
    trilha_de_foco: Vec<Id>,
    foco_anterior: Option<Id>,
    sonda: SondaDeFoco,
}

#[derive(Default)]
struct SondaDeFoco {
    texto: String,
    marcado: bool,
    valor: f32,
    escolha: usize,
}

/// Os temas do catálogo do `Context`: id, nome e o tema do Design System.
fn temas_do_catalogo(ctx: &egui::Context) -> Vec<(String, String, Arc<TemaDs>)> {
    bancada_casca::casca::catalogo_do_contexto(ctx)
        .map(|c| {
            c.temas_do_design_system()
                .filter_map(|t| t.ds.clone().map(|ds| (t.id.clone(), t.nome.clone(), ds)))
                .collect()
        })
        .unwrap_or_default()
}

fn escolher_tema(
    ui: &mut egui::Ui,
    id_salt: &str,
    escolhido: &mut Option<String>,
    padrao: &str,
    temas: &[(String, String, Arc<TemaDs>)],
) -> Option<Arc<TemaDs>> {
    let atual = escolhido.clone().unwrap_or_else(|| padrao.to_owned());
    let nome = temas
        .iter()
        .find(|(i, _, _)| *i == atual)
        .map_or(atual.as_str(), |(_, n, _)| n.as_str());
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(nome)
        .show_ui(ui, |ui| {
            for (i, n, _) in temas {
                if ui.selectable_label(*i == atual, n).clicked() {
                    *escolhido = Some(i.clone());
                }
            }
        });
    let atual = escolhido.clone().unwrap_or_else(|| padrao.to_owned());
    temas
        .iter()
        .find(|(i, _, _)| *i == atual)
        .map(|(_, _, ds)| Arc::clone(ds))
}

fn hex(c: Rgba) -> String {
    if c.a == 255 {
        format!("#{:02x}{:02x}{:02x}", c.r, c.g, c.b)
    } else {
        format!("#{:02x}{:02x}{:02x}{:02x}", c.r, c.g, c.b, c.a)
    }
}

/// As cores da cena, tiradas de UM tema (não do `Context`): é o que permite pintar dois temas
/// no mesmo quadro.
struct CoresDaCena {
    fundo: Color32,
    painel: Color32,
    painel_2: Color32,
    texto: Color32,
    texto_2: Color32,
    texto_desabilitado: Color32,
    borda: Color32,
    borda_visual: Color32,
    acao: Color32,
    acao_texto: Color32,
    selecao: Color32,
    foco: Color32,
    perigo: Color32,
    sucesso: Color32,
    aviso: Color32,
    sombra: Color32,
}

impl CoresDaCena {
    fn de(ds: &TemaDs) -> Self {
        let c = |n: &str| cor_egui(ds.exigir(n));
        Self {
            fundo: c("color-canvas"),
            painel: c("color-surface-1"),
            painel_2: c("color-surface-2"),
            texto: c("color-text-primary"),
            texto_2: c("color-text-secondary"),
            texto_desabilitado: c("color-text-disabled"),
            borda: c("color-border-functional"),
            borda_visual: c("color-border-visual"),
            acao: c("color-action-primary-bg"),
            acao_texto: c("color-action-primary-fg"),
            selecao: c("color-selection-active"),
            foco: c("color-focus"),
            perigo: c("color-danger"),
            sucesso: c("color-success"),
            aviso: c("color-warning"),
            sombra: c("color-shadow"),
        }
    }
}

fn raio(px: f32) -> CornerRadius {
    CornerRadius::same(px.round().clamp(0.0, 255.0) as u8)
}

/// Pinta a cena de um tema: cartão (sombra ou contorno, conforme a família), botões nos quatro
/// estados, campo com foco, lista com seleção e selos de tom.
fn pintar_cena(ui: &mut egui::Ui, ds: &TemaDs) {
    let c = CoresDaCena::de(ds);
    let m = &ds.metricas;
    let h = m.controle;
    // Os quatro botões ficam numa linha se couberem; senão passam para as linhas de baixo, em
    // vez de sair do cartão. A área ganha a altura das linhas extras.
    const BOTOES: usize = 4;
    const LARGURA_DO_BOTAO: f32 = 74.0;
    const VAO: f32 = 8.0;
    let largura_util = (ui.available_width() - 24.0 - 28.0).max(0.0);
    let por_linha =
        (((largura_util + VAO) / (LARGURA_DO_BOTAO + VAO)).floor() as usize).clamp(1, BOTOES);
    let linhas_de_botoes = BOTOES.div_ceil(por_linha);
    let largura_do_botao = ((largura_util - VAO * (por_linha - 1) as f32) / por_linha as f32)
        .clamp(40.0, LARGURA_DO_BOTAO);
    let extra = (linhas_de_botoes - 1) as f32 * (h + VAO);
    let (area, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), h * 9.5 + 40.0 + extra),
        Sense::hover(),
    );
    let p = ui.painter_at(area);
    p.rect_filled(area, raio(m.raios[2]), c.fundo);
    let cartao = area.shrink(12.0);
    if m.elevacao_cromo {
        let sombra = egui::Shadow {
            offset: [0, 4],
            blur: 14,
            spread: 0,
            color: c.sombra,
        };
        p.add(sombra.as_shape(cartao, raio(m.raios[2])));
        p.rect_filled(cartao, raio(m.raios[2]), c.painel);
    } else {
        p.rect_filled(cartao, raio(m.raios[2]), c.painel);
        p.rect_stroke(
            cartao,
            raio(m.raios[2]),
            Stroke::new(m.borda, c.borda_visual),
            StrokeKind::Inside,
        );
    }
    let fonte = |t: f32| FontId::proportional(t);
    let x0 = cartao.left() + 14.0;
    let mut y = cartao.top() + 14.0;
    p.text(
        pos2(x0, y),
        Align2::LEFT_TOP,
        "Lançamentos de dezembro",
        fonte(m.subtitulo),
        c.texto,
    );
    y += m.subtitulo + 4.0;
    p.text(
        pos2(x0, y),
        Align2::LEFT_TOP,
        "12 pendentes de revisão",
        fonte(m.auxiliar),
        c.texto_2,
    );
    y += m.auxiliar + 12.0;

    // Botões: primário, secundário, desabilitado, destrutivo.
    for (i, (rotulo, fundo, texto, contorno)) in [
        ("Aprovar", c.acao, c.acao_texto, None),
        ("Editar", c.painel, c.texto, Some(c.borda)),
        ("Enviar", c.painel_2, c.texto_desabilitado, None),
        ("Excluir", c.painel, c.perigo, Some(c.perigo)),
    ]
    .into_iter()
    .enumerate()
    {
        let (linha, coluna) = (i / por_linha, i % por_linha);
        let r = Rect::from_min_size(
            pos2(
                x0 + coluna as f32 * (largura_do_botao + VAO),
                y + linha as f32 * (h + VAO),
            ),
            vec2(largura_do_botao, h),
        );
        p.rect_filled(r, raio(m.raios[1]), fundo);
        if let Some(cor) = contorno {
            p.rect_stroke(
                r,
                raio(m.raios[1]),
                Stroke::new(m.borda, cor),
                StrokeKind::Inside,
            );
        }
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            rotulo,
            fonte(m.controle_px.max(m.texto)),
            texto,
        );
    }
    y += linhas_de_botoes as f32 * (h + VAO) + 4.0;

    // Campo com foco.
    let campo = Rect::from_min_size(pos2(x0, y), vec2(cartao.width() - 28.0, h));
    p.rect_filled(campo, raio(m.raios[1]), c.painel_2);
    p.rect_stroke(
        campo,
        raio(m.raios[1]),
        Stroke::new(m.borda, c.borda),
        StrokeKind::Inside,
    );
    p.rect_stroke(
        campo.expand(m.foco_afastamento + m.foco_largura / 2.0),
        raio(m.raios[1]),
        Stroke::new(m.foco_largura, c.foco),
        StrokeKind::Middle,
    );
    p.text(
        campo.left_center() + vec2(10.0, 0.0),
        Align2::LEFT_CENTER,
        "Mercado Exemplo",
        fonte(m.texto),
        c.texto,
    );
    y += h + 14.0;

    // Linhas da lista (a primeira selecionada) com selos de tom.
    for (i, (nome, selo, cor)) in [
        ("Energia Exemplo", "Pago", c.sucesso),
        ("Aluguel", "Vence hoje", c.aviso),
        ("Cartão Exemplo", "Atrasado", c.perigo),
    ]
    .into_iter()
    .enumerate()
    {
        let r = Rect::from_min_size(pos2(x0, y), vec2(cartao.width() - 28.0, h));
        if i == 0 {
            p.rect_filled(r, raio(m.raios[0]), c.selecao);
        }
        p.text(
            r.left_center() + vec2(8.0, 0.0),
            Align2::LEFT_CENTER,
            nome,
            fonte(m.texto),
            c.texto,
        );
        let g = p.layout_no_wrap(selo.to_owned(), fonte(m.auxiliar), cor);
        let selo_r = Rect::from_min_size(
            pos2(
                r.right() - g.size().x - 20.0,
                r.center().y - g.size().y / 2.0 - 2.0,
            ),
            g.size() + vec2(12.0, 4.0),
        );
        p.rect_stroke(
            selo_r,
            raio(m.raios[0]),
            Stroke::new(m.borda, cor),
            StrokeKind::Inside,
        );
        p.galley(selo_r.min + vec2(6.0, 2.0), g, cor);
        y += h;
    }
}

impl Transversais {
    /// (1) A mesma cena em dois temas, lado a lado.
    pub fn cenas(&mut self, ui: &mut egui::Ui) {
        let v = Vigente::do_contexto(ui.ctx());
        let temas = temas_do_catalogo(ui.ctx());
        ui.label(
            "O tema ativo vive no Context; a segunda cena é pintada com as cores do TemaDs do \
             outro tema, e as duas usam a mesma função (cores por uma struct), então a \
             comparação é justa. Sombra e contorno seguem a família de cada tema.",
        );
        let oposto = format!(
            "{}-{}",
            v.familia,
            if v.esquema == bancada_casca::bancada_design::Esquema::Claro {
                "escuro"
            } else {
                "claro"
            }
        );
        ui.columns(2, |colunas| {
            if let Some(ds) =
                escolher_tema(&mut colunas[0], "cena-a", &mut self.cena_a, &v.id, &temas)
            {
                pintar_cena(&mut colunas[0], &ds);
            }
            if let Some(ds) =
                escolher_tema(&mut colunas[1], "cena-b", &mut self.cena_b, &oposto, &temas)
            {
                pintar_cena(&mut colunas[1], &ds);
            }
        });
    }

    /// (2) Inspetor de tokens: primitivo → semântico → componente, com amostra, hex e origem.
    pub fn tokens(&mut self, ui: &mut egui::Ui) {
        let v = Vigente::do_contexto(ui.ctx());
        let e = EstiloDs::do_contexto(ui.ctx());
        let temas = temas_do_catalogo(ui.ctx());
        ui.horizontal(|ui| {
            escolher_tema(ui, "tokens-tema", &mut self.tokens_tema, &v.id, &temas);
            ui.selectable_value(&mut self.tokens_nivel, Nivel::Primitivos, "Primitivos");
            ui.selectable_value(&mut self.tokens_nivel, Nivel::Semanticos, "Semânticos");
            ui.selectable_value(&mut self.tokens_nivel, Nivel::Componentes, "Componentes");
            ui.add(
                egui::TextEdit::singleline(&mut self.tokens_filtro)
                    .hint_text("Filtrar…")
                    .desired_width(180.0),
            );
        });
        let atual = self.tokens_tema.clone().unwrap_or_else(|| v.id.clone());
        let Some((_, _, ds)) = temas.iter().find(|(i, _, _)| *i == atual) else {
            ui.label("Tema fora do catálogo.");
            return;
        };
        let (tokens, origem): (&BTreeMap<String, Rgba>, Option<&BTreeMap<String, String>>) =
            match self.tokens_nivel {
                Nivel::Primitivos => (&ds.primitivos, None),
                Nivel::Semanticos => (&ds.semanticos, None),
                Nivel::Componentes => (&ds.componentes, Some(&ds.origem_dos_componentes)),
            };
        let filtro = self.tokens_filtro.to_lowercase();
        let linhas: Vec<(&String, &Rgba)> = tokens
            .iter()
            .filter(|(n, _)| filtro.is_empty() || n.to_lowercase().contains(&filtro))
            .collect();
        ui.label(format!(
            "{} token(s). Clique no nome para copiar.",
            linhas.len()
        ));
        let altura = e.medidas.altura_linha;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show_rows(ui, altura, linhas.len(), |ui, faixa| {
                for (nome, cor) in &linhas[faixa] {
                    ui.horizontal(|ui| {
                        amostra(ui, &e, **cor);
                        if ui
                            .add(
                                egui::Label::new(RichText::new(nome.as_str()).font(e.fonte_mono()))
                                    .sense(Sense::click()),
                            )
                            .clicked()
                        {
                            ui.ctx().copy_text((*nome).clone());
                        }
                        ui.label(RichText::new(hex(**cor)).font(e.fonte_mono()));
                        ui.label(RichText::new(origem_do(ds, nome, **cor, origem)).weak());
                    });
                }
            });
    }

    /// (3) Catálogo de ícones na família de fonte `bancada-icones-base`.
    pub fn icones(&mut self, ui: &mut egui::Ui) {
        if self.desenhos.is_empty() {
            self.desenhos = carregar_desenhos();
        }
        let e = EstiloDs::do_contexto(ui.ctx());
        let tamanho = self.icones_tamanho.get_or_insert(24.0);
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.icones_filtro)
                    .hint_text("Filtrar por nome ou domínio…")
                    .desired_width(220.0),
            );
            for t in [16.0, 20.0, 24.0, 32.0] {
                ui.selectable_value(tamanho, t, format!("{t:.0}"));
            }
            ui.label(
                RichText::new(format!(
                    "Traço da família {}: {:?}",
                    e.familia(),
                    TracoDeIcone::da_familia(e.familia())
                ))
                .weak(),
            );
        });
        let tamanho = *tamanho;
        let base = FamiliaDeIcones::base();
        let filtro = self.icones_filtro.to_lowercase();
        let ids = ids_do_catalogo();
        let visiveis: Vec<&Desenho> = self
            .desenhos
            .iter()
            .filter(|d| ids.contains(&d.id.as_str()))
            .filter(|d| {
                filtro.is_empty()
                    || d.id.contains(&filtro)
                    || d.dominio.to_lowercase().contains(&filtro)
            })
            .collect();
        ui.label(format!(
            "{} de {} desenhos. As setas e os desenhos marcados com (espelha) espelham no RTL.",
            visiveis.len(),
            ids.len()
        ));
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    for d in visiveis {
                        celula_de_icone(ui, &e, &base, d, tamanho);
                    }
                });
            });
    }

    /// (4) Relatório de contraste do tema escolhido e o resumo dos dez temas.
    pub fn contraste(&mut self, ui: &mut egui::Ui) {
        let v = Vigente::do_contexto(ui.ctx());
        let e = EstiloDs::do_contexto(ui.ctx());
        let temas = temas_do_catalogo(ui.ctx());
        if self.resumo.is_none() {
            self.resumo = Some(
                temas
                    .iter()
                    .map(|(i, _, ds)| {
                        let r = relatorio(ds);
                        (i.clone(), r.iter().filter(|p| !p.passa()).count(), r.len())
                    })
                    .collect(),
            );
        }
        ui.horizontal(|ui| {
            escolher_tema(
                ui,
                "contraste-tema",
                &mut self.contraste_tema,
                &v.id,
                &temas,
            );
            ui.checkbox(&mut self.so_falhas, "Só as falhas");
        });
        if let Some(resumo) = &self.resumo {
            ui.horizontal_wrapped(|ui| {
                for (id, falhas, total) in resumo {
                    let ok = *falhas == 0;
                    let cor = e.cor(if ok { "color-success" } else { "color-danger" });
                    // Sem quebra: cada resumo ("OK <tema>: 0/44") vai inteiro para a linha de
                    // baixo quando não cabe, em vez de separar o "OK" do nome do tema.
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!(
                                "{} {id}: {falhas}/{total}",
                                if ok { "OK" } else { "FALHA" }
                            ))
                            .font(e.fonte_auxiliar())
                            .color(cor),
                        )
                        .wrap_mode(egui::TextWrapMode::Extend),
                    );
                }
            });
        }
        let atual = self.contraste_tema.clone().unwrap_or_else(|| v.id.clone());
        let Some((_, _, ds)) = temas.iter().find(|(i, _, _)| *i == atual) else {
            return;
        };
        let pares: Vec<Par> = relatorio(ds)
            .into_iter()
            .filter(|p| !self.so_falhas || !p.passa())
            .collect();
        ui.label(format!("{} par(es) em {atual}.", pares.len()));
        // Rola também na horizontal: a grade tem seis colunas e, em janelas estreitas, a de
        // "Razão" ficava cortada na borda.
        egui::ScrollArea::both()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                egui::Grid::new("contraste-grade")
                    .striped(true)
                    .show(ui, |ui| {
                        for t in ["Resultado", "Razão", "Mínimo", "Papel", "Frente", "Fundo"] {
                            ui.label(RichText::new(t).strong());
                        }
                        ui.end_row();
                        for p in &pares {
                            let (palavra, cor) = if p.passa() {
                                ("Passa", e.cor("color-success"))
                            } else {
                                ("FALHA", e.cor("color-danger"))
                            };
                            ui.label(RichText::new(palavra).color(cor).strong());
                            // Razão e mínimo logo depois do resultado: em janelas estreitas o
                            // que importa fica visível e o que corta são os hex.
                            ui.label(RichText::new(format!("{:.2}:1", p.razao)).color(cor));
                            ui.label(format!("{:.1}:1", p.minimo));
                            ui.label(&p.papel);
                            ui.label(RichText::new(&p.frente).font(e.fonte_mono()));
                            ui.label(RichText::new(&p.fundo).font(e.fonte_mono()));
                            ui.end_row();
                        }
                    });
            });
    }

    /// (5) Contrato de foco: a ordem de Tab observada, não declarada.
    pub fn foco(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        let e = EstiloDs::do_contexto(&ctx);
        ui.label(
            "O egui não expõe a lista de widgets focáveis, só o que tem foco agora. Esta página \
             registra a ordem OBSERVADA: aperte Tab e Shift+Tab na sonda abaixo e cada widget \
             recebe o número da visita. A ordem de Tab é a ordem de criação dos widgets no \
             quadro; Esc devolve o foco ao que abriu um popover.",
        );
        let foco = ctx.memory(|m| m.focused());
        if foco != self.foco_anterior {
            if let Some(id) = foco {
                self.trilha_de_foco.push(id);
                if self.trilha_de_foco.len() > 40 {
                    self.trilha_de_foco.remove(0);
                }
            }
            self.foco_anterior = foco;
        }
        ui.horizontal(|ui| {
            ui.label(format!(
                "Foco atual: {}",
                foco.map_or("nenhum".to_owned(), |i| format!("{i:?}"))
            ));
            if ui.button("Limpar trilha").clicked() {
                self.trilha_de_foco.clear();
            }
        });
        ui.separator();
        let s = &mut self.sonda;
        ui.horizontal_wrapped(|ui| {
            let _ = ui.button("Primeiro");
            let _ = ui.button("Segundo");
            ui.checkbox(&mut s.marcado, "Marcável");
            ui.add(
                egui::TextEdit::singleline(&mut s.texto)
                    .hint_text("Campo de texto")
                    .desired_width(140.0),
            );
            ui.add(egui::Slider::new(&mut s.valor, 0.0..=10.0));
            egui::ComboBox::from_id_salt("sonda-combo")
                .selected_text(["Um", "Dois", "Três"][s.escolha])
                .show_ui(ui, |ui| {
                    for (i, n) in ["Um", "Dois", "Três"].iter().enumerate() {
                        ui.selectable_value(&mut s.escolha, i, *n);
                    }
                });
            ui.add_enabled(
                false,
                egui::Button::new("Desabilitado (pulado)").wrap_mode(egui::TextWrapMode::Extend),
            );
        });
        let camada = egui::LayerId::new(egui::Order::Foreground, Id::new("galeria-trilha"));
        let p = ctx.layer_painter(camada);
        for (n, id) in self.trilha_de_foco.iter().enumerate() {
            if let Some(r) = ctx.read_response(*id) {
                let centro = r.rect.left_top();
                p.circle_filled(centro, 9.0, e.cor("color-action-primary-bg"));
                p.text(
                    centro,
                    Align2::CENTER_CENTER,
                    (n + 1).to_string(),
                    e.fonte_auxiliar(),
                    e.cor("color-action-primary-fg"),
                );
            }
        }
        ui.separator();
        ui.label(format!(
            "Trilha: {} visita(s). Widgets desabilitados não recebem foco.",
            self.trilha_de_foco.len()
        ));
    }
}

/// A amostra de cor sobre um xadrez simples (para os translúcidos aparecerem).
fn amostra(ui: &mut egui::Ui, e: &EstiloDs, cor: Rgba) {
    let (r, _) = ui.allocate_exact_size(vec2(28.0, 16.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, e.raio(1), e.cor("color-surface-2"));
    let meio = Rect::from_min_max(pos2(r.center().x, r.top()), r.max);
    p.rect_filled(meio, 0.0, e.cor("color-text-secondary"));
    p.rect_filled(r, e.raio(1), cor_egui(cor));
    p.rect_stroke(
        r,
        e.raio(1),
        Stroke::new(1.0, e.cor("color-border-functional")),
        StrokeKind::Inside,
    );
}

/// A origem de um token: para componente, o semântico de onde vem; para semântico, o primitivo
/// de mesmo valor, se houver.
fn origem_do(
    ds: &TemaDs,
    nome: &str,
    cor: Rgba,
    origem: Option<&BTreeMap<String, String>>,
) -> String {
    if let Some(mapa) = origem {
        let sem = mapa.get(nome).cloned().unwrap_or_default();
        let prim = ds.semanticos.get(&sem).and_then(|c| primitivo_de(ds, *c));
        return match prim {
            Some(p) => format!("{sem} → {p}"),
            None => sem,
        };
    }
    primitivo_de(ds, cor).map_or_else(String::new, |p| format!("= {p}"))
}

fn primitivo_de(ds: &TemaDs, cor: Rgba) -> Option<&str> {
    ds.primitivos
        .iter()
        .find(|(_, c)| **c == cor)
        .map(|(n, _)| n.as_str())
}

fn carregar_desenhos() -> Vec<Desenho> {
    let v: serde_json::Value =
        serde_json::from_str(bancada_casca::catalogo_json()).unwrap_or_default();
    v["icones"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|i| {
                    Some(Desenho {
                        id: i["id"].as_str()?.to_owned(),
                        dominio: i["dominio"].as_str().unwrap_or("").to_owned(),
                        espelha: i["rtl"].as_str() == Some("espelha"),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn celula_de_icone(
    ui: &mut egui::Ui,
    e: &EstiloDs,
    base: &FamiliaDeIcones,
    d: &Desenho,
    tamanho: f32,
) {
    let (r, resp) = ui.allocate_exact_size(vec2(104.0, tamanho + 44.0), Sense::click());
    let p = ui.painter_at(r);
    if resp.hovered() {
        p.rect_filled(r, e.raio(2), e.cor("color-control-hover"));
    }
    if let Some((glifo, familia)) = base.glifo_e_familia(&d.id) {
        p.text(
            pos2(r.center().x, r.top() + 8.0 + tamanho / 2.0),
            Align2::CENTER_CENTER,
            glifo,
            FontId::new(tamanho, familia),
            e.cor("color-text-primary"),
        );
    } else {
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            "?",
            e.fonte_corpo(),
            e.cor("color-danger"),
        );
    }
    let nome = if d.espelha {
        format!("{} (espelha)", d.id)
    } else {
        d.id.clone()
    };
    // O nome quebra dentro da célula (ids longos e o marcador "(espelha)" não passam da borda).
    let g = p.layout(
        nome,
        e.fonte_auxiliar(),
        e.cor("color-text-secondary"),
        r.width() - 8.0,
    );
    p.galley(
        pos2(
            r.center().x - g.size().x / 2.0,
            r.bottom() - 4.0 - g.size().y,
        ),
        g,
        e.cor("color-text-secondary"),
    );
    let resp = resp.on_hover_text(format!(
        "{} · {} (clique para copiar o nome)",
        d.id, d.dominio
    ));
    if resp.clicked() {
        ui.ctx().copy_text(d.id.clone());
    }
}
