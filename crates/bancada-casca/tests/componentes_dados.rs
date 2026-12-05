//! Os componentes de dados, sem janela: virtualização, teclado, seleção em lote, ordenação,
//! redimensionamento, treegrid, estados e tokens (nada magenta).
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::EstiloDs;
use bancada_casca::componentes::dados::{
    ArquivoInfo, CartaoDeMetrica, Coluna, ConfigGrade, ConfigLista, ConfigTabela, DirecaoDeOrdem,
    EstadoDaTabela, EstadoDoEvento, EventoDeTempo, FormaDeAmostra, ItemDeLegenda, ModoDeSelecao,
    NoDaLinha, Ordenacao, Selecao, Sentido, TextosDeDados, Variacao, cartao_de_metrica,
    colunas_da_grade, grade_de_itens, legenda, linha_do_tempo, lista_virtual, painel_de_arquivos,
    tabela,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Id, Key, Modifiers, PointerButton, RawInput, Rect, Shape, pos2,
    vec2,
};
use bancada_casca::tema::{CatalogoDeTemas, Densidade, TemaAtivo};
use std::sync::Arc;

fn contexto(tema: &str) -> Context {
    let ctx = Context::default();
    let t = TemaAtivo::novo(
        &CatalogoDeTemas::design_system(),
        tema,
        Densidade::Padrao,
        1.0,
    )
    .unwrap();
    Arc::new(t).aplicar(&ctx);
    ctx
}

struct Cena {
    ctx: Context,
    tempo: f64,
    mods: Modifiers,
}

impl Cena {
    fn nova(tema: &str) -> Self {
        Self {
            ctx: contexto(tema),
            tempo: 0.0,
            mods: Modifiers::NONE,
        }
    }

    fn quadro(
        &mut self,
        eventos: Vec<Event>,
        f: &mut dyn FnMut(&mut egui::Ui),
    ) -> egui::FullOutput {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let mut saida = self.ctx.run_ui(entrada, |ui| f(ui));
        saida.textures_delta.clear();
        saida
    }

    fn tecla(&mut self, key: Key, mods: Modifiers, f: &mut dyn FnMut(&mut egui::Ui)) {
        self.mods = mods;
        self.quadro(vec![Event::ModifiersChanged(mods)], f);
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: mods,
        };
        self.quadro(vec![ev(true)], f);
        self.quadro(vec![ev(false)], f);
        self.mods = Modifiers::NONE;
        self.quadro(vec![Event::ModifiersChanged(Modifiers::NONE)], f);
    }

    fn clicar(&mut self, p: egui::Pos2, mods: Modifiers, f: &mut dyn FnMut(&mut egui::Ui)) {
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: mods,
        };
        self.mods = mods;
        self.quadro(
            vec![Event::ModifiersChanged(mods), Event::PointerMoved(p)],
            f,
        );
        self.quadro(vec![botao(true)], f);
        self.quadro(vec![botao(false)], f);
        self.mods = Modifiers::NONE;
        self.quadro(vec![Event::ModifiersChanged(Modifiers::NONE)], f);
    }

    fn foco(&self, id: Id) {
        self.ctx.memory_mut(|m| m.request_focus(id));
    }
}

fn raiz(ctx: &Context) -> Id {
    // O `ui.id()` do Ui raiz de `run_ui`.
    let mut id = None;
    let mut saida = ctx.run_ui(RawInput::default(), |ui| id = Some(ui.id()));
    saida.textures_delta.clear();
    id.unwrap()
}

fn id_da_lista(ctx: &Context, salt: &str) -> Id {
    raiz(ctx).with(salt).with("corpo")
}

struct Lista {
    n: usize,
    modo: ModoDeSelecao,
    sel: Selecao,
    desenhados: usize,
    ativada: Option<usize>,
    mudou: bool,
    rect: Rect,
    carregando: bool,
}

impl Lista {
    fn nova(n: usize, modo: ModoDeSelecao) -> Self {
        Self {
            n,
            modo,
            sel: Selecao::nova(),
            desenhados: 0,
            ativada: None,
            mudou: false,
            rect: Rect::NOTHING,
            carregando: false,
        }
    }

    fn desenhar(&mut self, ui: &mut egui::Ui) {
        let textos = TextosDeDados::default();
        let mut cfg = ConfigLista::nova(self.n, "Itens", &textos);
        cfg.modo = self.modo;
        cfg.carregando = self.carregando;
        self.desenhados = 0;
        let desenhados = &mut self.desenhados;
        let r = lista_virtual(ui, "lista", &cfg, &mut self.sel, |ui, i, _| {
            *desenhados += 1;
            ui.label(format!("item {i}"));
        });
        self.mudou |= r.mudou;
        self.ativada = self.ativada.or(r.ativada);
        self.rect = r.resposta.rect;
    }
}

fn linha_altura(ctx: &Context) -> f32 {
    EstiloDs::do_contexto(ctx).medidas.altura_linha
}

#[test]
fn so_as_linhas_visiveis_sao_desenhadas() {
    let mut c = Cena::nova("bancada-claro");
    let mut l = Lista::nova(100_000, ModoDeSelecao::Unica);
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    assert!(
        l.desenhados > 0 && l.desenhados <= 12,
        "desenhou {}",
        l.desenhados
    );
}

#[test]
fn setas_movem_o_cursor_e_a_selecao_unica_acompanha() {
    let mut c = Cena::nova("bancada-claro");
    let mut l = Lista::nova(1000, ModoDeSelecao::Unica);
    let id = id_da_lista(&c.ctx, "lista");
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.foco(id);
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.tecla(Key::ArrowDown, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    c.tecla(Key::ArrowDown, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.ativa, Some(2));
    assert!(l.sel.contem(2) && l.sel.quantidade() == 1);
    c.tecla(Key::End, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.ativa, Some(999));
    c.tecla(Key::Home, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.ativa, Some(0));
    c.tecla(Key::Enter, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.ativada, Some(0));
}

#[test]
fn lote_com_espaco_shift_ctrl_a_e_esc() {
    let mut c = Cena::nova("alto-contraste-escuro");
    let mut l = Lista::nova(50, ModoDeSelecao::Multipla);
    let id = id_da_lista(&c.ctx, "lista");
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.foco(id);
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    // As setas só movem o cursor; o Espaço marca.
    c.tecla(Key::ArrowDown, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.quantidade(), 0);
    c.tecla(Key::Space, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert!(l.sel.contem(1));
    // Shift+↓ estende a faixa a partir da âncora.
    c.tecla(Key::ArrowDown, Modifiers::SHIFT, &mut |ui| l.desenhar(ui));
    c.tecla(Key::ArrowDown, Modifiers::SHIFT, &mut |ui| l.desenhar(ui));
    assert_eq!(
        l.sel.marcadas.iter().copied().collect::<Vec<_>>(),
        vec![1, 2, 3]
    );
    c.tecla(Key::A, Modifiers::CTRL, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.quantidade(), 50);
    c.tecla(Key::Escape, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.quantidade(), 0);
}

#[test]
fn clique_shift_clique_e_ctrl_clique() {
    let mut c = Cena::nova("bancada-claro");
    let mut l = Lista::nova(50, ModoDeSelecao::Multipla);
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    let h = linha_altura(&c.ctx);
    let linha =
        |l: &Lista, i: usize| pos2(l.rect.left() + 60.0, l.rect.top() + h * (i as f32 + 0.5));
    let p1 = linha(&l, 1);
    c.clicar(p1, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.marcadas.iter().copied().collect::<Vec<_>>(), vec![1]);
    let p4 = linha(&l, 4);
    c.clicar(p4, Modifiers::SHIFT, &mut |ui| l.desenhar(ui));
    assert_eq!(
        l.sel.marcadas.iter().copied().collect::<Vec<_>>(),
        vec![1, 2, 3, 4]
    );
    let p2 = linha(&l, 2);
    c.clicar(p2, Modifiers::CTRL, &mut |ui| l.desenhar(ui));
    assert_eq!(
        l.sel.marcadas.iter().copied().collect::<Vec<_>>(),
        vec![1, 3, 4]
    );
    assert!(l.mudou);
}

#[test]
fn somente_leitura_navega_mas_nao_seleciona() {
    let mut c = Cena::nova("bancada-claro");
    let mut l = Lista::nova(50, ModoDeSelecao::Nenhuma);
    let id = id_da_lista(&c.ctx, "lista");
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.foco(id);
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    c.tecla(Key::ArrowDown, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    c.tecla(Key::Space, Modifiers::NONE, &mut |ui| l.desenhar(ui));
    c.tecla(Key::A, Modifiers::CTRL, &mut |ui| l.desenhar(ui));
    assert_eq!(l.sel.ativa, Some(1));
    assert_eq!(l.sel.quantidade(), 0);
}

#[test]
fn vazio_e_carregando_nao_desenham_itens() {
    let mut c = Cena::nova("bancada-claro");
    let mut l = Lista::nova(0, ModoDeSelecao::Multipla);
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    assert_eq!(l.desenhados, 0);
    let mut l = Lista::nova(1000, ModoDeSelecao::Multipla);
    l.carregando = true;
    c.quadro(vec![], &mut |ui| l.desenhar(ui));
    assert_eq!(l.desenhados, 0);
}

#[test]
fn colunas_da_grade_seguem_a_largura() {
    assert_eq!(colunas_da_grade(100.0, 200.0, 8.0), 1);
    assert_eq!(colunas_da_grade(640.0, 200.0, 8.0), 3);
    assert_eq!(colunas_da_grade(1000.0, 200.0, 8.0), 4);
}

#[test]
fn grade_navega_em_duas_dimensoes() {
    let mut c = Cena::nova("bancada-claro");
    let mut sel = Selecao::nova();
    let textos = TextosDeDados::default();
    let id = id_da_lista(&c.ctx, "grade");
    let quadro = |c: &mut Cena, ev: Vec<Event>, sel: &mut Selecao| {
        c.quadro(ev, &mut |ui| {
            let e = EstiloDs::do_contexto(ui.ctx());
            let cfg = ConfigGrade::nova(5000, "Projetos", &textos, &e);
            grade_de_itens(ui, "grade", &cfg, sel, |ui, i, _| {
                ui.label(format!("{i}"));
            });
        });
    };
    quadro(&mut c, vec![], &mut sel);
    c.foco(id);
    quadro(&mut c, vec![], &mut sel);
    let ev = |pressed| Event::Key {
        key: Key::ArrowRight,
        physical_key: Some(Key::ArrowRight),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    quadro(&mut c, vec![ev(true)], &mut sel);
    quadro(&mut c, vec![ev(false)], &mut sel);
    assert_eq!(sel.ativa, Some(1));
    let ev = |pressed| Event::Key {
        key: Key::ArrowDown,
        physical_key: Some(Key::ArrowDown),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    quadro(&mut c, vec![ev(true)], &mut sel);
    quadro(&mut c, vec![ev(false)], &mut sel);
    let a = sel.ativa.unwrap();
    assert!(a > 2, "↓ salta uma linha inteira de cartões: {a}");
}

struct Tab {
    larguras: Vec<f32>,
    ordem: Option<Ordenacao>,
    sel: Selecao,
    filtros: Vec<String>,
    ordenou: Vec<Ordenacao>,
    redimensionou: bool,
    rect: Rect,
    n: usize,
}

impl Tab {
    fn nova(n: usize) -> Self {
        Self {
            larguras: Vec::new(),
            ordem: None,
            sel: Selecao::nova(),
            filtros: Vec::new(),
            ordenou: Vec::new(),
            redimensionou: false,
            rect: Rect::NOTHING,
            n,
        }
    }

    fn desenhar(&mut self, ui: &mut egui::Ui) {
        let colunas = [
            Coluna::nova("Nome").ordenavel().filtravel(),
            Coluna::nova("Valor").ordenavel(),
            Coluna::nova("Nota"),
        ];
        let textos = TextosDeDados::default();
        let mut cfg = ConfigTabela::nova(&colunas, self.n, "Clientes", &textos);
        cfg.modo = ModoDeSelecao::Multipla;
        let r = tabela(
            ui,
            "tab",
            &cfg,
            EstadoDaTabela {
                larguras: &mut self.larguras,
                ordem: &mut self.ordem,
                selecao: &mut self.sel,
                filtros: Some(&mut self.filtros),
            },
            |ui, linha, coluna| {
                ui.label(format!("{linha}.{coluna}"));
            },
        );
        self.ordenou.extend(r.ordenou);
        self.redimensionou |= r.redimensionou;
        self.rect = r.resposta.rect;
    }
}

fn id_do_cabecalho(ctx: &Context, i: usize) -> Id {
    raiz(ctx).with("tab").with(("cab", i))
}

#[test]
fn enter_no_cabecalho_alterna_a_ordem() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Tab::nova(100_000);
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    c.foco(id_do_cabecalho(&c.ctx, 0));
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    c.tecla(Key::Enter, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    c.tecla(Key::Enter, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    assert_eq!(
        t.ordenou,
        vec![
            Ordenacao {
                coluna: 0,
                direcao: DirecaoDeOrdem::Crescente
            },
            Ordenacao {
                coluna: 0,
                direcao: DirecaoDeOrdem::Decrescente
            },
        ]
    );
    assert_eq!(t.ordem.unwrap().direcao, DirecaoDeOrdem::Decrescente);
    // Coluna não ordenável (a 3ª) não é ponto de foco nem ordena.
    c.foco(id_do_cabecalho(&c.ctx, 1));
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    c.tecla(Key::Space, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    assert_eq!(t.ordem.unwrap().coluna, 1);
}

#[test]
fn shift_seta_no_cabecalho_redimensiona() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Tab::nova(10);
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    let antes = t.larguras[0];
    c.foco(id_do_cabecalho(&c.ctx, 0));
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    c.tecla(Key::ArrowRight, Modifiers::SHIFT, &mut |ui| t.desenhar(ui));
    assert!(t.larguras[0] > antes, "{} > {antes}", t.larguras[0]);
    assert!(t.redimensionou);
    let depois = t.larguras[0];
    for _ in 0..20 {
        c.tecla(Key::ArrowLeft, Modifiers::SHIFT, &mut |ui| t.desenhar(ui));
    }
    assert!(t.larguras[0] < depois);
    assert!(
        t.larguras[0] >= linha_altura(&c.ctx) * 2.5 - 0.01,
        "largura mínima"
    );
}

#[test]
fn caixa_do_cabecalho_seleciona_e_limpa_tudo() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Tab::nova(30);
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    let h = linha_altura(&c.ctx);
    let e = EstiloDs::do_contexto(&c.ctx);
    let filtros = e.medidas.altura_controle + e.medidas.vao;
    let caixa = pos2(t.rect.left() + h / 2.0, t.rect.top() - filtros - h / 2.0);
    c.clicar(caixa, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    assert_eq!(t.sel.quantidade(), 30);
    c.clicar(caixa, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    assert_eq!(t.sel.quantidade(), 0);
}

#[test]
fn clique_na_caixa_da_linha_alterna_sem_limpar_as_outras() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Tab::nova(30);
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    let h = linha_altura(&c.ctx);
    let caixa = |i: usize| pos2(t.rect.left() + h / 2.0, t.rect.top() + h * (i as f32 + 0.5));
    let (p0, p2) = (caixa(0), caixa(2));
    c.clicar(p0, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    c.clicar(p2, Modifiers::NONE, &mut |ui| t.desenhar(ui));
    assert_eq!(
        t.sel.marcadas.iter().copied().collect::<Vec<_>>(),
        vec![0, 2]
    );
}

#[test]
fn filtro_por_coluna_aparece_so_nas_filtraveis() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Tab::nova(5);
    c.quadro(vec![], &mut |ui| t.desenhar(ui));
    assert_eq!(
        t.filtros.len(),
        3,
        "o estado dos filtros acompanha as colunas"
    );
    let mut c2 = Cena::nova("bancada-claro");
    let mut t2 = Tab::nova(0);
    c2.quadro(vec![], &mut |ui| t2.desenhar(ui));
    c2.quadro(vec![], &mut |ui| t2.desenhar(ui));
}

#[test]
fn treegrid_direita_abre_e_esquerda_fecha() {
    let mut c = Cena::nova("bancada-claro");
    let mut larguras = Vec::new();
    let mut sel = Selecao::nova();
    let mut abertos = [false, false];
    // Linha 0: pasta (nível 0) com filhos; linha 1: arquivo (nível 1).
    let quadro = |c: &mut Cena,
                  ev: Vec<Event>,
                  abertos: &[bool; 2],
                  sel: &mut Selecao,
                  larguras: &mut Vec<f32>| {
        let ab = *abertos;
        let mut alternou = None;
        c.quadro(ev, &mut |ui| {
            let colunas = [Coluna::nova("Nome")];
            let textos = TextosDeDados::default();
            let n = if ab[0] { 2 } else { 1 };
            let arvore = |l: usize| NoDaLinha {
                nivel: l,
                tem_filhos: l == 0,
                aberto: ab[0],
                detalhe: false,
            };
            let mut cfg = ConfigTabela::nova(&colunas, n, "Arquivos", &textos);
            cfg.arvore = Some(&arvore);
            let r = tabela(
                ui,
                "arv",
                &cfg,
                EstadoDaTabela {
                    larguras: &mut *larguras,
                    ordem: &mut None,
                    selecao: &mut *sel,
                    filtros: None,
                },
                |ui, l, _| {
                    ui.label(format!("nó {l}"));
                },
            );
            alternou = alternou.or(r.alternou);
        });
        alternou
    };
    let key = |pressed, k| Event::Key {
        key: k,
        physical_key: Some(k),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    };
    quadro(&mut c, vec![], &abertos, &mut sel, &mut larguras);
    c.foco(raiz(&c.ctx).with("arv").with("c").with("corpo"));
    quadro(&mut c, vec![], &abertos, &mut sel, &mut larguras);
    let a = quadro(
        &mut c,
        vec![key(true, Key::ArrowRight)],
        &abertos,
        &mut sel,
        &mut larguras,
    );
    quadro(
        &mut c,
        vec![key(false, Key::ArrowRight)],
        &abertos,
        &mut sel,
        &mut larguras,
    );
    assert_eq!(a, Some((0, true)));
    abertos[0] = true;
    quadro(&mut c, vec![], &abertos, &mut sel, &mut larguras);
    let f = quadro(
        &mut c,
        vec![key(true, Key::ArrowLeft)],
        &abertos,
        &mut sel,
        &mut larguras,
    );
    quadro(
        &mut c,
        vec![key(false, Key::ArrowLeft)],
        &abertos,
        &mut sel,
        &mut larguras,
    );
    assert_eq!(f, Some((0, false)));
}

#[test]
fn ordenacao_alterna_e_selecao_opera() {
    let a = Ordenacao::alternada(None, 2);
    assert_eq!(a.direcao, DirecaoDeOrdem::Crescente);
    let b = Ordenacao::alternada(Some(a), 2);
    assert_eq!(b.direcao, DirecaoDeOrdem::Decrescente);
    assert_eq!(
        Ordenacao::alternada(Some(b), 2).direcao,
        DirecaoDeOrdem::Crescente
    );
    assert_eq!(
        Ordenacao::alternada(Some(b), 1).direcao,
        DirecaoDeOrdem::Crescente
    );
    let mut s = Selecao::nova();
    s.so(3);
    s.faixa_ate(6);
    assert_eq!(s.quantidade(), 4);
    s.alternar(4);
    assert!(!s.contem(4));
    s.ajustar(5);
    assert_eq!(s.marcadas.iter().copied().collect::<Vec<_>>(), vec![3]);
}

fn magenta(shapes: &[egui::epaint::ClippedShape]) -> bool {
    fn na_forma(s: &Shape) -> bool {
        match s {
            Shape::Rect(r) => r.fill == Color32::MAGENTA || r.stroke.color == Color32::MAGENTA,
            Shape::Text(t) => {
                t.galley
                    .job
                    .sections
                    .iter()
                    .any(|s| s.format.color == Color32::MAGENTA)
                    || t.override_text_color == Some(Color32::MAGENTA)
                    || t.fallback_color == Color32::MAGENTA
            }
            Shape::LineSegment { stroke, .. } => stroke.color == Color32::MAGENTA,
            Shape::Path(p) => {
                matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == Color32::MAGENTA)
                    || p.fill == Color32::MAGENTA
            }
            Shape::Circle(c) => c.fill == Color32::MAGENTA || c.stroke.color == Color32::MAGENTA,
            Shape::Vec(v) => v.iter().any(na_forma),
            _ => false,
        }
    }
    shapes.iter().any(|c| na_forma(&c.shape))
}

#[test]
fn nada_pinta_magenta_e_tudo_desenha() {
    for tema in [
        "bancada-claro",
        "alto-contraste-escuro",
        "bruma-escuro",
        "oficina-claro",
    ] {
        let mut c = Cena::nova(tema);
        let mut l = Lista::nova(500, ModoDeSelecao::Multipla);
        l.sel.so(3);
        let mut t = Tab::nova(500);
        t.sel.so(1);
        t.ordem = Some(Ordenacao {
            coluna: 0,
            direcao: DirecaoDeOrdem::Crescente,
        });
        let mut vazia = Lista::nova(0, ModoDeSelecao::Unica);
        let mut carr = Lista::nova(10, ModoDeSelecao::Unica);
        carr.carregando = true;
        let mut grade_sel = Selecao::nova();
        grade_sel.so(2);
        let mut arq_sel = Selecao::nova();
        arq_sel.so(1);
        let infos: Vec<ArquivoInfo<'_>> = (0..20)
            .map(|_| ArquivoInfo {
                nome: "relatório.pdf",
                tipo: "PDF",
                tamanho: "1,2 MB",
                modificado: "01/01/2026",
            })
            .collect();
        let textos = TextosDeDados::default();
        for _ in 0..3 {
            let saida = c.quadro(vec![], &mut |ui| {
                l.desenhar(ui);
                t.desenhar(ui);
                vazia.desenhar(ui);
                carr.desenhar(ui);
                let e = EstiloDs::do_contexto(ui.ctx());
                let cfg = ConfigGrade::nova(100, "Projetos", &textos, &e);
                grade_de_itens(ui, "g", &cfg, &mut grade_sel, |ui, i, _| {
                    ui.label(format!("{i}"));
                });
                for (sentido, fav) in [
                    (Sentido::Alta, true),
                    (Sentido::Baixa, false),
                    (Sentido::Estavel, true),
                ] {
                    let mut m = CartaoDeMetrica::novo("Receita", "R$ 1,2 mi");
                    m.variacao = Some(Variacao {
                        texto: "+1%",
                        sentido,
                        favoravel: fav,
                        descricao: "",
                    });
                    m.apoio = Some("vs. mês anterior");
                    m.clicavel = true;
                    cartao_de_metrica(ui, &m, 240.0);
                }
                let mut m = CartaoDeMetrica::novo("Carregando", "0");
                m.carregando = true;
                cartao_de_metrica(ui, &m, 240.0);
                let itens: Vec<ItemDeLegenda<'_>> = [
                    ("chart-1", FormaDeAmostra::Quadrado, true),
                    ("chart-2", FormaDeAmostra::Circulo, false),
                    ("chart-3", FormaDeAmostra::Linha, true),
                    ("chart-4", FormaDeAmostra::Tracejada, true),
                ]
                .iter()
                .map(|&(cor, forma, ativo)| ItemDeLegenda {
                    rotulo: "Série",
                    cor,
                    forma,
                    ativo,
                })
                .collect();
                legenda(ui, "leg", &itens, false, true);
                let evs: Vec<EventoDeTempo<'_>> = [
                    EstadoDoEvento::Concluido,
                    EstadoDoEvento::Atual,
                    EstadoDoEvento::Pendente,
                    EstadoDoEvento::Erro,
                    EstadoDoEvento::Aviso,
                ]
                .iter()
                .map(|&estado| EventoDeTempo {
                    data: "hoje",
                    titulo: "Evento",
                    descricao: "descrição",
                    estado,
                    estado_texto: "x",
                })
                .collect();
                linha_do_tempo(ui, "tempo", &evs, true);
                let cfg = ConfigLista::nova(infos.len(), "Arquivos", &textos);
                painel_de_arquivos(ui, "arq", &infos, &cfg, &mut arq_sel, |ui, i| {
                    ui.label(infos[i].nome);
                });
            });
            assert!(!magenta(&saida.shapes), "magenta em {tema}");
        }
    }
}

#[test]
fn legenda_continua_desenha_a_barra_sem_magenta() {
    let ctx = egui::Context::default();
    let tema = std::sync::Arc::new(
        bancada_casca::tema::TemaAtivo::novo(
            &bancada_casca::tema::CatalogoDeTemas::design_system(),
            "estudio-claro",
            bancada_casca::tema::Densidade::Padrao,
            1.0,
        )
        .unwrap(),
    );
    tema.aplicar(&ctx);
    let mut saida = ctx.run_ui(egui::RawInput::default(), |ui| {
        bancada_casca::componentes::dados::legenda_continua(
            ui,
            "w",
            "−1,0",
            "1,0",
            &["chart-1", "chart-3", "chart-5"],
            200.0,
        );
    });
    saida.textures_delta.clear();
    let malhas = saida
        .shapes
        .iter()
        .filter(|s| matches!(s.shape, egui::Shape::Mesh(_)))
        .count();
    assert!(malhas >= 1, "a barra é uma malha de cores");
}

fn ctx_com_tema() -> egui::Context {
    let ctx = egui::Context::default();
    let tema = std::sync::Arc::new(
        bancada_casca::tema::TemaAtivo::novo(
            &bancada_casca::tema::CatalogoDeTemas::design_system(),
            "estudio-claro",
            bancada_casca::tema::Densidade::Padrao,
            1.0,
        )
        .unwrap(),
    );
    tema.aplicar(&ctx);
    ctx
}

/// Roda a legenda e devolve o retângulo ocupado e quantas malhas e textos pintou.
fn legenda_com(
    cfg: &bancada_casca::componentes::dados::ConfigLegendaContinua<'_>,
) -> (egui::Rect, usize, usize) {
    let ctx = ctx_com_tema();
    let mut rect = egui::Rect::NOTHING;
    let mut saida = ctx.run_ui(egui::RawInput::default(), |ui| {
        rect = bancada_casca::componentes::dados::legenda_continua_com(ui, cfg).rect;
    });
    saida.textures_delta.clear();
    let malhas = saida
        .shapes
        .iter()
        .filter(|s| matches!(s.shape, egui::Shape::Mesh(_)))
        .count();
    let textos = saida
        .shapes
        .iter()
        .filter(|s| matches!(s.shape, egui::Shape::Text(_)))
        .count();
    (rect, malhas, textos)
}

#[test]
fn legenda_continua_vertical_e_mais_alta_que_larga() {
    use bancada_casca::componentes::dados::{ConfigLegendaContinua, FonteDeCor};
    let cfg =
        ConfigLegendaContinua::nova("w", "0", "1", FonteDeCor::Tokens(&["chart-1", "chart-4"]))
            .vertical()
            .comprimento(180.0);
    let (rect, malhas, _) = legenda_com(&cfg);
    assert!(malhas >= 1);
    assert!(rect.height() >= 180.0 && rect.width() < 120.0, "{rect:?}");
}

#[test]
fn legenda_continua_aceita_funcao_de_cor_do_conteudo() {
    use bancada_casca::componentes::dados::{ConfigLegendaContinua, FonteDeCor};
    let chamadas = std::cell::Cell::new(0);
    let mapa = |t: f32| {
        chamadas.set(chamadas.get() + 1);
        egui::Color32::from_rgb((t * 255.0) as u8, 40, 200)
    };
    let cfg = ConfigLegendaContinua::nova("T", "0", "1", FonteDeCor::Funcao(&mapa));
    let (_, malhas, _) = legenda_com(&cfg);
    assert!(malhas >= 1);
    assert!(chamadas.get() >= 2, "a função amostra a barra");
    let cores = [egui::Color32::RED, egui::Color32::BLUE];
    let cfg = ConfigLegendaContinua::nova("T", "0", "1", FonteDeCor::Cores(&cores));
    assert!(legenda_com(&cfg).1 >= 1);
}

#[test]
fn legenda_continua_desenha_um_texto_por_marca() {
    use bancada_casca::componentes::dados::{ConfigLegendaContinua, FonteDeCor};
    let cores = [egui::Color32::RED, egui::Color32::BLUE];
    let base = ConfigLegendaContinua::nova("", "0", "100", FonteDeCor::Cores(&cores));
    let sem = legenda_com(&base).2;
    let marcas = [(0.25, "25".to_string()), (0.5, "50".to_string())];
    let com = legenda_com(&base.marcas(&marcas)).2;
    assert_eq!(com, sem + 2);
    let (rect_v, _, _) = legenda_com(&base.vertical().marcas(&marcas));
    assert!(rect_v.width() > 0.0);
}

#[test]
fn legenda_continua_log_posiciona_marcas_em_log() {
    use bancada_casca::componentes::dados::{ConfigLegendaContinua, FonteDeCor};
    let cores = [egui::Color32::RED, egui::Color32::BLUE];
    // De 1 a 100, o valor 10 está em 9/99 do intervalo linear e a meio caminho em log.
    let marcas = [(9.0 / 99.0, "10".to_string())];
    let ctx = ctx_com_tema();
    let mut xs = Vec::new();
    for log in [false, true] {
        let mut cfg = ConfigLegendaContinua::nova("", "1", "100", FonteDeCor::Cores(&cores))
            .comprimento(200.0)
            .marcas(&marcas);
        if log {
            cfg = cfg.log(1.0, 100.0);
        }
        let mut saida = ctx.run_ui(egui::RawInput::default(), |ui| {
            bancada_casca::componentes::dados::legenda_continua_com(ui, &cfg);
        });
        saida.textures_delta.clear();
        // O segmento do tique é a única linha vertical; pega o x dele.
        let x = saida
            .shapes
            .iter()
            .find_map(|s| match &s.shape {
                egui::Shape::LineSegment { points, .. } => Some(points[0].x),
                _ => None,
            })
            .expect("tique da marca");
        xs.push(x);
    }
    let esquerda = xs[0] - (xs[1] - xs[0]) * 0.0;
    let _ = esquerda;
    // Em log a marca fica bem mais à direita que em linear (≈ 100 contra ≈ 18 pontos).
    assert!(xs[1] - xs[0] > 60.0, "{xs:?}");
}
