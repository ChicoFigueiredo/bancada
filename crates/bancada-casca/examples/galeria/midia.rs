//! Página da galeria: família `midia` ("Edição e mídia"): célula de notebook, alternador de
//! representação, grade editável, régua de zoom/pan, canvas com camadas, transporte e scrubber.
//! A pilha de desfazer (Ctrl+Z) mostra que cada componente devolve eventos atômicos.

use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::componentes::midia::{
    BuffersPorVista, Camada, CelulaNotebook, ColunaGrade, ConfigCanvas, ConfigMoldura, ConfigRegua,
    ConfigScrubber, ConfigTransporte, EstadoCanvas, EstadoCelula, EstadoGrade, EstadoTransporte,
    EventoAlternador, EventoCamada, EventoCanvas, EventoCelula, EventoGrade, EventoRegua,
    EventoScrubber, EventoToolbarCanvas, FaseDoGesto, GradeEditavel, Marcador, Representacao,
    RotulosCamadas, RotulosCelula, RotulosGrade, RotulosRegua, RotulosToolbarCanvas,
    RotulosTransporte, Vista, Vista2D, alternador_de_representacao, canvas,
    controles_de_transporte, focar_celula, formatar_tempo, id_entrada_celula, inserir_na_celula,
    lista_de_camadas, regua_de_zoom, scrubber, toolbar_do_canvas,
};
use bancada_casca::componentes::seletor_unicode::seletor_unicode;
use bancada_casca::egui::{self, Key, Modifiers, Pos2, Rect, RichText, Stroke, Ui, pos2, vec2};

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Gabarito de célula de notebook",
        api: "componentes::midia::CelulaNotebook",
        proposito: "Uma célula de código ou fórmula com margem de número e estado, entrada mono editável, saída abaixo e ações ao pairar ou focar.",
        quando_usar: "Notebooks matemáticos e roteiros executáveis (Math Derive); para texto livre use o campo multilinha.",
        tokens: &[
            "cell-bg",
            "cell-active-mark",
            "cell-output-bg",
            "field-bg",
            "field-border",
            "field-border-focus",
            "color-success",
            "color-danger",
            "color-pending",
        ],
        variantes: &[
            "ociosa, executando, concluída, erro",
            "com e sem saída",
            "somente leitura",
            "ações ocultas",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::SomenteLeitura,
            Estado::Carregando,
            Estado::Vazio,
            Estado::Sucesso,
            Estado::Erro,
        ],
        teclado: "Modo comando (foco na margem): Enter edita, Shift+Enter executa e avança, Ctrl+Enter executa sem avançar, setas movem entre células. Modo edição: Esc volta ao comando, Shift/Ctrl+Enter executam, Tab sai.",
        acessibilidade: "O estado é dito em palavra no gutter e no nome acessível da margem (célula, número, estado); a entrada tem nome próprio; erro em texto e borda, não só cor. Rótulos vêm do chamador.",
        exemplo: "let r = CelulaNotebook::new((\"celula\", id), &mut c.codigo, RotulosCelula::PT_BR).numero(c.n).estado(c.estado).saida(c.saida.as_deref()).show(ui);\nif let Some(EventoCelula::Executar { avancar }) = r.evento { executar(&c); if avancar { focar_celula(ui.ctx(), proxima) } }",
    },
    Ficha {
        nome: "Alternador de representação",
        api: "componentes::midia::{alternador_de_representacao, BuffersPorVista}",
        proposito: "Mostrar a mesma informação como Fórmula, Gráfico ou Tabela num grupo segmentado compacto.",
        quando_usar: "Vistas equivalentes do mesmo dado; para navegar entre documentos use abas.",
        tokens: &[
            "segmented-bg",
            "segmented-selected-bg",
            "field-border",
            "button-selected-border",
            "button-fg",
            "button-disabled-fg",
        ],
        variantes: &[
            "três vistas",
            "vista desabilitada com motivo",
            "duas vistas",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Uma só parada de Tab; ←/→ (↑/↓) movem e já selecionam, pulando as desabilitadas; Home/End vão às pontas; clique escolhe.",
        acessibilidade: "Grupo de rádio com nome acessível e a vista atual; a vista desabilitada diz o motivo na dica; o app guarda um buffer por vista, então trocar nunca perde o que foi digitado.",
        exemplo: "if let Some(EventoAlternador::Mudou { para, .. }) = alternador_de_representacao(ui, \"vista\", &mut i, &op, \"Representação\").evento { buffers.selecionar(para); }",
    },
    Ficha {
        nome: "Grade editável",
        api: "componentes::midia::{GradeEditavel, EstadoGrade, ColunaGrade}",
        proposito: "Uma planilha simples: células em linhas e colunas, com edição por teclado e validação pelo app.",
        quando_usar: "Lançamentos, tabelas de valores e pequenos conjuntos de dados; para milhares de linhas ordenáveis use a tabela virtualizada.",
        tokens: &[
            "field-bg",
            "field-bg-readonly",
            "table-header-bg",
            "table-grid",
            "table-row-selected",
            "field-border-focus",
            "color-danger",
        ],
        variantes: &[
            "coluna de texto",
            "coluna numérica à direita",
            "coluna calculada (somente leitura)",
            "vazia",
            "com erro de validação",
        ],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::SomenteLeitura,
            Estado::Vazio,
            Estado::Erro,
        ],
        teclado: "Uma parada de Tab. Setas, Tab/Shift+Tab, Home/End, Ctrl+Home/End, PgUp/PgDn movem; Enter ou F2 edita; digitar já edita; Enter confirma e desce, Tab confirma e vai à direita, Esc cancela; Delete limpa.",
        acessibilidade: "A célula ativa é anunciada com linha, coluna e valor; erro com triângulo e mensagem junto da célula; cabeçalhos fixos ao rolar; só as linhas visíveis são desenhadas.",
        exemplo: "let r = GradeEditavel::new(\"lanc\", &colunas, n, RotulosGrade::PT_BR).show(ui, &mut estado, &|l, c| dado(l, c), &|_, _| None);\nif let Some(EventoGrade::Confirmou { linha, coluna, texto }) = r.evento { if invalido(&texto) { estado.rejeitar(linha, coluna, &texto, \"Valor inválido\") } }",
    },
    Ficha {
        nome: "Régua de zoom/pan",
        api: "componentes::midia::{regua_de_zoom, Vista}",
        proposito: "Controlar o recorte e o aumento de um conteúdo linear, com marcas legíveis e controle −/100 %/+.",
        quando_usar: "Linhas do tempo, partituras e eixos; o zoom é do conteúdo, nunca da escala da interface.",
        tokens: &[
            "ruler-bg",
            "ruler-tick",
            "color-border-visual",
            "button-quiet-hover",
            "button-selected-bg",
        ],
        variantes: &[
            "sem limites",
            "com limites de conteúdo",
            "zoom mínimo e máximo",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::Pressionado,
            Estado::FocoVisivel,
            Estado::Desabilitado,
        ],
        teclado: "Ctrl+roda dá zoom ancorado no ponteiro; arrastar faz pan; com foco: ←/→ pan (Shift ×5), + e − zoom, 0 volta a 100 %, Home vai ao início. − e + desabilitam nos limites.",
        acessibilidade: "Controle deslizante com o zoom em % como valor; os botões têm nome e dica; o gesto contínuo vira um único item de desfazer (Concluido com a vista de antes).",
        exemplo: "if let Some(EventoRegua::Concluido { antes, depois }) = regua_de_zoom(ui, \"r\", &mut vista, &ConfigRegua::default(), &RotulosRegua::PT_BR).evento { desfazer.push((antes, depois)); }",
    },
    Ficha {
        nome: "Canvas e toolbar de camada",
        api: "componentes::midia::{canvas, toolbar_do_canvas, lista_de_camadas, Camada}",
        proposito: "Desenhar e editar sobre uma área com grade e encaixe, organizando o conteúdo em camadas.",
        quando_usar: "Tabuleiros, diagramas e anotações sobre partitura; para gráficos só de leitura use o gráfico de dados.",
        tokens: &[
            "color-canvas",
            "color-border-visual",
            "color-focus",
            "color-selection-active",
            "table-row-selected",
            "cell-active-mark",
            "button-selected-bg",
        ],
        variantes: &[
            "grade ligada/desligada",
            "encaixe ligado/desligado",
            "camada oculta",
            "camada bloqueada",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
            Estado::Vazio,
        ],
        teclado: "Canvas: setas movem o cursor um passo da grade (Shift ×10), Espaço aponta, Enter começa e termina um arraste, Esc cancela, Ctrl+setas movem a vista, + − 0 dão zoom. Camadas: ↑/↓ escolhem, Alt+↑/↓ reordenam, Espaço alterna a visibilidade, F2 renomeia.",
        acessibilidade: "O canvas anuncia a posição do cursor; o encaixe aparece como marca antes do gesto; camadas dizem 'oculta' e 'bloqueada' no nome; todo gesto sai em coordenadas do modelo, já encaixadas, como evento atômico.",
        exemplo: "let r = canvas(ui, \"cv\", &mut estado, &mut vista, &cfg, 280.0, \"Quadro\", |p, t| desenhar(p, t));\nif let Some(EventoCanvas::Arrasto { de, para, fase: FaseDoGesto::Concluido }) = r.evento { criar(de, para) }",
    },
    Ficha {
        nome: "Controles de transporte e scrubber",
        api: "componentes::midia::{controles_de_transporte, scrubber, EstadoTransporte, formatar_tempo}",
        proposito: "Tocar, pausar, parar, gravar, repetir e ajustar o andamento de uma peça, com a barra de posição, marcadores e região de loop.",
        quando_usar: "Áudio, MIDI e partitura animada (Piano-Tutor); o app dirige o relógio.",
        tokens: &[
            "transport-bg",
            "progress-track",
            "progress-fill",
            "scrubber-buffer",
            "color-selection-active",
            "color-focus",
            "field-bg",
        ],
        variantes: &[
            "gravação disponível",
            "gravação indisponível com motivo",
            "com e sem região de loop",
            "com marcadores",
            "vista com zoom",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::Pressionado,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
            Estado::Carregando,
        ],
        teclado: "Botões: Tab, Enter/Espaço. BPM: ↑/↓ ±1, Shift ou PgUp/PgDn ±10, Home/End extremos. Scrubber: ←/→ ±1 s, Shift ±10 s, Home/End, PgUp/PgDn entre marcadores, [ e ] fixam o loop, Delete o remove; Shift+arrastar cria a região, as alças a ajustam.",
        acessibilidade: "Tempo em mm:ss.cc de largura fixa e nome acessível; o scrubber é um controle deslizante com o tempo; tocar/pausar troca de nome; gravar indisponível diz o motivo; símbolos de mídia não dependem de cor.",
        exemplo: "if let Some(EventoTransporte::Andamento { antes, depois }) = controles_de_transporte(ui, \"tr\", &mut estado, &cfg, &RotulosTransporte::PT_BR).evento { desfazer.push(antes, depois) }\nscrubber(ui, \"sc\", &mut estado.posicao, &mut regiao, &cfg_sc, &RotulosTransporte::PT_BR);",
    },
];

// ---------------------------------------------------------------------------------------------
// Desfazer
// ---------------------------------------------------------------------------------------------

/// Um passo desfeito por Ctrl+Z: cada evento atômico dos componentes vira um destes.
enum Passo {
    Celulas(Vec<Celula>),
    Representacao(usize),
    Celula { l: usize, c: usize, antes: String },
    VistaRegua(Vista),
    Camadas(Vec<Camada>),
    Retangulo,
    VistaCanvas(Vista2D),
    Andamento(u32),
    Posicao(f64),
    Regiao(Option<(f64, f64)>),
}

#[derive(Clone)]
struct Celula {
    id: u64,
    codigo: String,
    estado: EstadoCelula,
    numero: Option<u32>,
    saida: Option<String>,
    inicio: f64,
    leitura: bool,
}

struct Retangulo {
    camada: u64,
    a: Pos2,
    b: Pos2,
}

const DURACAO: f64 = 90.0;
const MARCADORES: [Marcador<'static>; 4] = [
    Marcador {
        tempo: 0.0,
        rotulo: "Introdução",
    },
    Marcador {
        tempo: 18.5,
        rotulo: "Tema A",
    },
    Marcador {
        tempo: 42.0,
        rotulo: "Desenvolvimento",
    },
    Marcador {
        tempo: 70.0,
        rotulo: "Coda",
    },
];

pub struct Demo {
    pilha: Vec<(String, Passo)>,
    // Notebook
    celulas: Vec<Celula>,
    proximo_id: u64,
    moldura_codigo: String,
    moldura_estado: EstadoCelula,
    contador: u32,
    // Alternador
    buffers: BuffersPorVista<String>,
    vista_dois: usize,
    vista_tres: usize,
    // Grade
    estado_grade: EstadoGrade,
    lancamentos: Vec<[String; 3]>,
    estado_vazia: EstadoGrade,
    // Régua
    vista: Vista,
    vista_limitada: Vista,
    // Canvas
    cfg_canvas: ConfigCanvas,
    estado_canvas: EstadoCanvas,
    vista_canvas: Vista2D,
    camadas: Vec<Camada>,
    ativa: usize,
    retangulos: Vec<Retangulo>,
    aviso_canvas: String,
    // Transporte
    transporte: EstadoTransporte,
    regiao: Option<(f64, f64)>,
    vista_scrubber: Vista,
}

impl Default for Demo {
    fn default() -> Self {
        let c = |id, codigo: &str, estado, numero, saida: Option<&str>, inicio| Celula {
            id,
            codigo: codigo.to_owned(),
            estado,
            numero,
            saida: saida.map(str::to_owned),
            inicio,
            leitura: false,
        };
        Self {
            pilha: Vec::new(),
            celulas: vec![
                c(
                    1,
                    "f(x) := x^2 + 3x - 4\nsolve(f(x) = 0, x)",
                    EstadoCelula::Ok,
                    Some(1),
                    Some("x = -4   ou   x = 1"),
                    0.0,
                ),
                c(
                    2,
                    "integrate(sin(x), x, 0, pi)",
                    EstadoCelula::Ok,
                    Some(2),
                    Some("2"),
                    0.0,
                ),
                c(
                    3,
                    "1 / 0",
                    EstadoCelula::Erro,
                    Some(3),
                    Some("Erro: divisão por zero em 1 / 0 (linha 1, coluna 3)"),
                    0.0,
                ),
                c(
                    4,
                    "simulate(markov, 10^6)",
                    EstadoCelula::Executando,
                    None,
                    None,
                    f64::INFINITY,
                ),
                c(5, "", EstadoCelula::Ociosa, None, None, 0.0),
                c(
                    7,
                    "g(x) := f(x) / 2",
                    EstadoCelula::Desatualizada,
                    Some(1),
                    Some("g(x) = (x^2 + 3x - 4) / 2   (f mudou depois desta execução)"),
                    0.0,
                ),
                Celula {
                    leitura: true,
                    ..c(
                        6,
                        "# Somente leitura: importada do notebook compartilhado",
                        EstadoCelula::Ok,
                        Some(4),
                        Some(
                            "Uma saída muito longa que ocupa mais de uma linha para mostrar a quebra de texto dentro da área de saída da célula, sem estourar a largura disponível.",
                        ),
                        0.0,
                    )
                },
            ],
            proximo_id: 8,
            moldura_codigo: "derivar(x^3 + 2x)".to_owned(),
            moldura_estado: EstadoCelula::Desatualizada,
            contador: 4,
            buffers: BuffersPorVista::novo(vec![
                "f(x) = x^2 - 4".to_owned(),
                "x de -5 a 5, passo 0,5".to_owned(),
                "colunas: x, f(x)".to_owned(),
            ]),
            vista_dois: 0,
            vista_tres: 0,
            estado_grade: EstadoGrade::default(),
            lancamentos: vec![
                [
                    "Mercado do mês".into(),
                    "820,50".into(),
                    "Alimentação".into(),
                ],
                ["Aluguel".into(), "1.900,00".into(), "Moradia".into()],
                ["Conta de luz".into(), "143,27".into(), "Moradia".into()],
                [
                    "Assinatura de streaming de vídeo e música com plano familiar".into(),
                    "59,90".into(),
                    "Lazer".into(),
                ],
            ],
            estado_vazia: EstadoGrade::default(),
            vista: Vista::default(),
            vista_limitada: Vista::default(),
            cfg_canvas: ConfigCanvas::default(),
            estado_canvas: EstadoCanvas {
                cursor: pos2(20.0, 20.0),
                ancora: None,
            },
            vista_canvas: Vista2D::default(),
            camadas: vec![
                Camada::nova(1, "Anotações"),
                Camada::nova(2, "Peças"),
                Camada {
                    id: 3,
                    nome: "Tabuleiro (bloqueada)".into(),
                    visivel: true,
                    bloqueada: true,
                },
                Camada {
                    id: 4,
                    nome: "Rascunho (oculta)".into(),
                    visivel: false,
                    bloqueada: false,
                },
            ],
            ativa: 1,
            retangulos: vec![
                Retangulo {
                    camada: 2,
                    a: pos2(40.0, 40.0),
                    b: pos2(80.0, 70.0),
                },
                Retangulo {
                    camada: 3,
                    a: pos2(0.0, 0.0),
                    b: pos2(160.0, 120.0),
                },
            ],
            aviso_canvas: String::new(),
            transporte: EstadoTransporte {
                posicao: 18.5,
                bpm: 96,
                ..EstadoTransporte::default()
            },
            regiao: Some((18.5, 42.0)),
            vista_scrubber: Vista::default(),
        }
    }
}

fn secao(ui: &mut Ui, i: usize) {
    ui.add_space(12.0);
    ui.heading(FICHAS[i].nome);
    ui.separator();
}

fn legenda(ui: &mut Ui, texto: &str) {
    let e = EstiloDs::do_contexto(ui.ctx());
    ui.label(
        RichText::new(texto)
            .font(e.fonte_auxiliar())
            .color(e.cor("color-text-secondary")),
    );
}

fn ler_numero(t: &str) -> Option<f64> {
    t.trim().replace('.', "").replace(',', ".").parse().ok()
}

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.desfazer_global(ui);
        self.pilha_ui(ui);
        self.notebook(ui);
        self.alternador(ui);
        self.grade(ui);
        self.regua(ui);
        self.canvas(ui);
        self.transporte(ui);
    }

    fn empilha(&mut self, descricao: impl Into<String>, passo: Passo) {
        self.pilha.push((descricao.into(), passo));
        if self.pilha.len() > 50 {
            self.pilha.remove(0);
        }
    }

    /// Ctrl+Z desfaz o último passo, a menos que um campo de texto esteja com o foco (ele tem o seu).
    fn desfazer_global(&mut self, ui: &mut Ui) {
        let editando = ui.ctx().egui_wants_keyboard_input();
        let quer = !editando && ui.input_mut(|i| i.consume_key(Modifiers::COMMAND, Key::Z));
        if quer {
            self.desfazer();
        }
    }

    fn desfazer(&mut self) {
        let Some((_, passo)) = self.pilha.pop() else {
            return;
        };
        match passo {
            Passo::Celulas(v) => self.celulas = v,
            Passo::Representacao(i) => {
                self.buffers.selecionar(i);
            }
            Passo::Celula { l, c, antes } => self.lancamentos[l][c] = antes,
            Passo::VistaRegua(v) => self.vista = v,
            Passo::Camadas(v) => self.camadas = v,
            Passo::Retangulo => {
                self.retangulos.pop();
            }
            Passo::VistaCanvas(v) => self.vista_canvas = v,
            Passo::Andamento(b) => self.transporte.bpm = b,
            Passo::Posicao(p) => self.transporte.posicao = p,
            Passo::Regiao(r) => self.regiao = r,
        }
    }

    fn pilha_ui(&mut self, ui: &mut Ui) {
        let e = EstiloDs::do_contexto(ui.ctx());
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    !self.pilha.is_empty(),
                    egui::Button::new("Desfazer (Ctrl+Z)"),
                )
                .on_disabled_hover_text("Nada a desfazer: faça uma edição nos componentes abaixo")
                .clicked()
            {
                self.desfazer();
            }
            legenda(ui, &format!("Pilha de desfazer ({}):", self.pilha.len()));
            for (d, _) in self.pilha.iter().rev().take(5) {
                ui.label(RichText::new(format!("· {d}")).font(e.fonte_auxiliar()));
            }
            if self.pilha.is_empty() {
                legenda(ui, "vazia");
            }
        });
        legenda(
            ui,
            "Cada componente devolve um evento atômico; um gesto contínuo (arrastar, roda) vira um só passo.",
        );
    }

    // -----------------------------------------------------------------------------------------
    fn notebook(&mut self, ui: &mut Ui) {
        secao(ui, 0);
        legenda(
            ui,
            "Clique na margem ou Tab até uma célula: Enter edita, Shift+Enter executa e avança, Ctrl+Enter executa, Esc sai da edição. Passe o mouse para ver as ações.",
        );
        let agora = ui.input(|i| i.time);
        let ids: Vec<u64> = self.celulas.iter().map(|c| c.id).collect();
        let mut evento = None;
        let n = self.celulas.len();
        for i in 0..n {
            // A execução simulada termina depois de um segundo.
            let c = &mut self.celulas[i];
            if c.estado == EstadoCelula::Executando && agora - c.inicio > 1.0 {
                self.contador += 1;
                c.numero = Some(self.contador);
                if c.codigo.contains("/ 0") {
                    c.estado = EstadoCelula::Erro;
                    c.saida = Some("Erro: divisão por zero".to_owned());
                } else {
                    c.estado = EstadoCelula::Ok;
                    c.saida = Some(format!("› {}", c.codigo.lines().last().unwrap_or("")));
                }
            }
            if c.estado == EstadoCelula::Executando && c.inicio.is_finite() {
                ui.ctx().request_repaint();
            }
            let (id, numero, estado) = (c.id, c.numero, c.estado);
            let saida = c.saida.clone();
            let r = CelulaNotebook::new(("celula", id), &mut c.codigo, RotulosCelula::PT_BR)
                .numero(numero)
                .estado(estado)
                .saida(saida.as_deref())
                .somente_leitura(c.leitura)
                .com_simbolos(true)
                .dica("Digite uma expressão ou use Inserir › Símbolo (Ctrl+.)")
                .show(ui);
            if let Some(ev) = r.evento
                && !matches!(
                    ev,
                    EventoCelula::Editada
                        | EventoCelula::Selecionada
                        | EventoCelula::EntrouNaEdicao
                        | EventoCelula::SairDaEdicao
                )
            {
                evento = Some((i, ev));
            }
            ui.add_space(8.0);
        }
        if let Some((i, ev)) = evento {
            let antes = self.celulas.clone();
            match ev {
                EventoCelula::Executar { avancar } => {
                    let c = &mut self.celulas[i];
                    c.estado = EstadoCelula::Executando;
                    c.inicio = agora;
                    c.saida = None;
                    if avancar && let Some(prox) = ids.get(i + 1) {
                        focar_celula(ui.ctx(), ("celula", *prox));
                    }
                }
                EventoCelula::Interromper => {
                    self.celulas[i].estado = EstadoCelula::Ociosa;
                    self.celulas[i].saida = None;
                    self.empilha("Interromper execução", Passo::Celulas(antes));
                }
                EventoCelula::Duplicar => {
                    let mut nova = self.celulas[i].clone();
                    nova.id = self.proximo_id;
                    nova.estado = EstadoCelula::Ociosa;
                    nova.saida = None;
                    nova.numero = None;
                    self.proximo_id += 1;
                    self.celulas.insert(i + 1, nova);
                    self.empilha("Duplicar célula", Passo::Celulas(antes));
                }
                EventoCelula::Excluir => {
                    self.celulas.remove(i);
                    self.empilha("Excluir célula", Passo::Celulas(antes));
                }
                EventoCelula::MoverAcima if i > 0 => {
                    self.celulas.swap(i, i - 1);
                    self.empilha("Mover célula para cima", Passo::Celulas(antes));
                }
                EventoCelula::MoverAbaixo if i + 1 < n => {
                    self.celulas.swap(i, i + 1);
                    self.empilha("Mover célula para baixo", Passo::Celulas(antes));
                }
                _ => {}
            }
        }
        self.moldura(ui);
        // O seletor de símbolos aberto pelo botão Ω de uma célula (ou pelo da moldura): a escolha
        // entra no cursor da entrada de origem.
        let ctx = ui.ctx().clone();
        if let Some(escolha) = seletor_unicode(&ctx) {
            if let Some(c) = self
                .celulas
                .iter_mut()
                .find(|c| id_entrada_celula(("celula", c.id)) == escolha.origem)
            {
                inserir_na_celula(&ctx, ("celula", c.id), &mut c.codigo, &escolha.texto);
            } else if id_entrada_celula("celula-moldura") == escolha.origem {
                inserir_na_celula(
                    &ctx,
                    "celula-moldura",
                    &mut self.moldura_codigo,
                    &escolha.texto,
                );
            }
        }
        if self.celulas.is_empty() {
            legenda(ui, "Notebook vazio.");
            if ui.button("Adicionar célula").clicked() {
                let id = self.proximo_id;
                self.proximo_id += 1;
                self.celulas.push(Celula {
                    id,
                    codigo: String::new(),
                    estado: EstadoCelula::Ociosa,
                    numero: None,
                    saida: None,
                    inicio: 0.0,
                    leitura: false,
                });
            }
        }
    }

    /// A moldura: o mesmo gabarito com editor e saída do app (aqui, um campo simples e uma saída
    /// em duas linhas, com o estado trocável).
    fn moldura(&mut self, ui: &mut Ui) {
        legenda(
            ui,
            "Moldura (CelulaNotebook::moldura): o app entrega o editor e a saída rica; a margem, o fundo, o foco e o teclado são os da célula.",
        );
        ui.horizontal(|ui| {
            for (estado, nome) in [
                (EstadoCelula::Ok, "Ok"),
                (EstadoCelula::Desatualizada, "Desatualizada"),
                (EstadoCelula::Erro, "Erro"),
            ] {
                if ui
                    .selectable_label(self.moldura_estado == estado, nome)
                    .clicked()
                {
                    self.moldura_estado = estado;
                }
            }
        });
        let estado = self.moldura_estado;
        let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
            .numero(Some(9))
            .estado(estado)
            .com_simbolos(true);
        let codigo = &mut self.moldura_codigo;
        CelulaNotebook::moldura(
            ui,
            "celula-moldura",
            &cfg,
            |ui| {
                Some(
                    ui.add(
                        egui::TextEdit::multiline(codigo)
                            .id(id_entrada_celula("celula-moldura"))
                            .frame(egui::Frame::NONE)
                            .desired_width(f32::INFINITY)
                            .desired_rows(1),
                    ),
                )
            },
            Some(|ui: &mut Ui| {
                ui.label("Passo 1: regra da potência em x^3  →  3x^2");
                ui.label("Passo 2: derivada de 2x  →  2");
                ui.label("Resultado: 3x^2 + 2");
            }),
        );
        ui.add_space(8.0);
    }

    // -----------------------------------------------------------------------------------------
    fn alternador(&mut self, ui: &mut Ui) {
        secao(ui, 1);
        legenda(
            ui,
            "Cada vista guarda o seu buffer: edite, troque de vista e volte — nada se perde. Setas movem e selecionam.",
        );
        let op = [
            Representacao::nova("Fórmula").com_dica("Editar a expressão"),
            Representacao::nova("Gráfico").com_dica("Ver a curva"),
            Representacao::nova("Tabela").com_dica("Ver os valores"),
        ];
        let mut i = self.buffers.atual();
        let r = alternador_de_representacao(ui, "alt-3", &mut i, &op, "Representação");
        if let Some(EventoAlternador::Mudou { de, para }) = r.evento {
            self.buffers.selecionar(para);
            self.empilha("Trocar de representação", Passo::Representacao(de));
        }
        let atual = self.buffers.atual();
        let rotulo = ["Expressão", "Faixa do eixo", "Colunas"][atual];
        ui.horizontal(|ui| {
            ui.label(rotulo);
            if let Some(b) = self.buffers.buffer_mut() {
                ui.add(egui::TextEdit::singleline(b).desired_width(260.0));
            }
        });
        legenda(
            ui,
            &format!(
                "Buffers preservados — Fórmula: «{}» · Gráfico: «{}» · Tabela: «{}»",
                self.buffers.de(0).map_or("", String::as_str),
                self.buffers.de(1).map_or("", String::as_str),
                self.buffers.de(2).map_or("", String::as_str)
            ),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let com_motivo = [
                Representacao::nova("Fórmula"),
                Representacao::nova("Gráfico"),
                Representacao::nova("Tabela").desabilitada("Sem dados numéricos para tabular"),
            ];
            alternador_de_representacao(
                ui,
                "alt-motivo",
                &mut self.vista_dois,
                &com_motivo,
                "Representação (com vista indisponível)",
            );
            ui.add_space(16.0);
            let duas = [Representacao::nova("Lista"), Representacao::nova("Grade")];
            alternador_de_representacao(ui, "alt-2", &mut self.vista_tres, &duas, "Exibição");
        });
        legenda(
            ui,
            "À direita: duas vistas; ao centro, a terceira está desabilitada e a dica diz por quê.",
        );
    }

    // -----------------------------------------------------------------------------------------
    fn grade(&mut self, ui: &mut Ui) {
        secao(ui, 2);
        legenda(
            ui,
            "Setas, Tab, Enter/F2 editam; digite para substituir; Esc cancela. Valor inválido (ex.: 'abc') volta para edição com a mensagem.",
        );
        let colunas = [
            ColunaGrade::nova("Descrição").largura(7.0),
            ColunaGrade::nova("Valor (R$)").largura(4.5).numerica(),
            ColunaGrade::nova("Categoria").largura(4.5),
            ColunaGrade::nova("Acumulado")
                .largura(4.5)
                .numerica()
                .somente_leitura(),
        ];
        let mut acumulado = 0.0;
        let linhas: Vec<[String; 4]> = self
            .lancamentos
            .iter()
            .map(|l| {
                acumulado += ler_numero(&l[1]).unwrap_or(0.0);
                let a = format!("{acumulado:.2}").replace('.', ",");
                [l[0].clone(), l[1].clone(), l[2].clone(), a]
            })
            .collect();
        let r = GradeEditavel::new("lancamentos", &colunas, linhas.len(), RotulosGrade::PT_BR)
            .altura_maxima(220.0)
            .show(
                ui,
                &mut self.estado_grade,
                &|l, c| linhas[l][c].clone(),
                &|l, c| {
                    (c == 1 && ler_numero(&linhas[l][1]).is_none())
                        .then(|| "Valor inválido".to_owned())
                },
            );
        match r.evento {
            Some(EventoGrade::Confirmou {
                linha,
                coluna,
                texto,
            }) => {
                let invalido = coluna == 1 && ler_numero(&texto).is_none();
                if invalido {
                    self.estado_grade.rejeitar(
                        linha,
                        coluna,
                        &texto,
                        "Digite um valor numérico, como 1.250,00",
                    );
                } else if self.lancamentos[linha][coluna] != texto {
                    let antes = std::mem::replace(&mut self.lancamentos[linha][coluna], texto);
                    self.empilha(
                        format!(
                            "Editar célula {}{}",
                            (b'A' + coluna as u8) as char,
                            linha + 1
                        ),
                        Passo::Celula {
                            l: linha,
                            c: coluna,
                            antes,
                        },
                    );
                }
            }
            Some(EventoGrade::Limpou { linha, coluna }) => {
                let antes = std::mem::take(&mut self.lancamentos[linha][coluna]);
                if !antes.is_empty() {
                    self.empilha(
                        format!(
                            "Limpar célula {}{}",
                            (b'A' + coluna as u8) as char,
                            linha + 1
                        ),
                        Passo::Celula {
                            l: linha,
                            c: coluna,
                            antes,
                        },
                    );
                }
            }
            _ => {}
        }
        ui.add_space(8.0);
        legenda(ui, "Grade vazia:");
        GradeEditavel::new("lancamentos-vazia", &colunas, 0, RotulosGrade::PT_BR).show(
            ui,
            &mut self.estado_vazia,
            &|_, _| String::new(),
            &|_, _| None,
        );
    }

    // -----------------------------------------------------------------------------------------
    fn regua(&mut self, ui: &mut Ui) {
        secao(ui, 3);
        let e = EstiloDs::do_contexto(ui.ctx());
        legenda(
            ui,
            "Ctrl+roda dá zoom no ponteiro; arraste para panoramar; clique na régua e use + − 0 ← →. O conteúdo abaixo segue a Vista; o texto não escala com ela.",
        );
        let cfg = ConfigRegua {
            base: 12.0,
            unidade: "s",
            ..ConfigRegua::default()
        };
        let r = regua_de_zoom(ui, "regua", &mut self.vista, &cfg, &RotulosRegua::PT_BR);
        if let Some(EventoRegua::Concluido { antes, .. }) = r.evento {
            self.empilha("Zoom/pan da régua", Passo::VistaRegua(antes));
        }
        let (_, faixa) = ui.allocate_space(vec2(
            r.resposta.rect.width(),
            e.medidas.altura_controle * 1.5,
        ));
        let p = ui.painter_at(faixa);
        p.rect_filled(faixa, e.raio(2), e.cor("color-surface-2"));
        for (k, nome) in ["Intro", "Tema A", "Tema B", "Coda"].iter().enumerate() {
            let t0 = 4.0 + 18.0 * k as f32;
            let (x0, x1) = (
                faixa.left() + self.vista.para_tela(t0, 12.0),
                faixa.left() + self.vista.para_tela(t0 + 14.0, 12.0),
            );
            let bloco =
                Rect::from_min_max(pos2(x0, faixa.top() + 4.0), pos2(x1, faixa.bottom() - 4.0))
                    .intersect(faixa);
            if bloco.width() > 0.0 {
                p.rect_filled(bloco, e.raio(1), e.cor(&format!("chart-{}", k + 1)));
                p.with_clip_rect(bloco).text(
                    bloco.left_center() + vec2(4.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    nome,
                    e.fonte_auxiliar(),
                    e.cor("color-text-inverse"),
                );
            }
        }
        legenda(
            ui,
            &format!(
                "Zoom do conteúdo: {} % · deslocamento: {:.1} s · escala da interface: {:.0} % (independente: mude a escala na barra da galeria e o zoom não se move)",
                self.vista.percentual(),
                self.vista.deslocamento,
                ui.ctx().zoom_factor() * 100.0
            ),
        );
        ui.add_space(8.0);
        legenda(
            ui,
            "Com limites do conteúdo (0 a 60 s) e zoom entre 50 % e 400 %: o pan não passa das pontas e − e + desabilitam nos extremos.",
        );
        let cfg = ConfigRegua {
            base: 12.0,
            unidade: "s",
            zoom_min: 0.5,
            zoom_max: 4.0,
            limites: Some((0.0, 60.0)),
            ..ConfigRegua::default()
        };
        regua_de_zoom(
            ui,
            "regua-limitada",
            &mut self.vista_limitada,
            &cfg,
            &RotulosRegua::PT_BR,
        );
    }

    // -----------------------------------------------------------------------------------------
    fn canvas(&mut self, ui: &mut Ui) {
        secao(ui, 4);
        legenda(
            ui,
            "Clique ou arraste para criar um retângulo na camada ativa (encaixa na grade). Teclado: setas, Espaço, Enter-setas-Enter, Esc. A camada bloqueada e a oculta não recebem desenho.",
        );
        let mut cfg = self.cfg_canvas;
        let rt = toolbar_do_canvas(ui, "tb-canvas", &mut cfg, &RotulosToolbarCanvas::PT_BR);
        if let Some(ev) = rt.evento {
            self.aviso_canvas = match ev {
                EventoToolbarCanvas::Grade(v) => {
                    format!("Grade {}", if v { "ligada" } else { "desligada" })
                }
                EventoToolbarCanvas::Encaixe(v) => {
                    format!("Encaixe {}", if v { "ligado" } else { "desligado" })
                }
            };
        }
        self.cfg_canvas = cfg;
        ui.add_space(4.0);
        // Régua sobre o canvas, ligada à mesma Vista horizontal.
        let mut h = self.vista_canvas.horizontal();
        let antes_h = h;
        let cfg_r = ConfigRegua {
            base: self.cfg_canvas.base,
            zoom_min: self.cfg_canvas.zoom_min,
            zoom_max: self.cfg_canvas.zoom_max,
            ..ConfigRegua::default()
        };
        let rr = regua_de_zoom(ui, "regua-canvas", &mut h, &cfg_r, &RotulosRegua::PT_BR);
        if h != antes_h {
            self.vista_canvas = self.vista_canvas.com_horizontal(h);
        }
        if let Some(EventoRegua::Concluido { antes, .. }) = rr.evento {
            let v2 = Vista2D {
                deslocamento: vec2(antes.deslocamento, self.vista_canvas.deslocamento.y),
                zoom: antes.zoom,
            };
            self.empilha("Zoom/pan do canvas", Passo::VistaCanvas(v2));
        }
        ui.add_space(4.0);
        let largura = ui.available_width();
        let lateral = (largura * 0.28).clamp(200.0, 300.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width((largura - lateral - 12.0).max(200.0));
                self.canvas_area(ui);
            });
            ui.vertical(|ui| {
                ui.set_width(lateral);
                self.camadas_ui(ui);
            });
        });
        legenda(
            ui,
            &format!(
                "Cursor: ({:.0}, {:.0}) · {} · zoom {} %",
                self.estado_canvas.cursor.x,
                self.estado_canvas.cursor.y,
                if self.aviso_canvas.is_empty() {
                    "sem avisos"
                } else {
                    &self.aviso_canvas
                },
                self.vista_canvas.zoom * 100.0
            ),
        );
    }

    fn canvas_area(&mut self, ui: &mut Ui) {
        let e = EstiloDs::do_contexto(ui.ctx());
        let (camadas, retangulos) = (&self.camadas, &self.retangulos);
        let cfg = self.cfg_canvas;
        let r = canvas(
            ui,
            "canvas",
            &mut self.estado_canvas,
            &mut self.vista_canvas,
            &cfg,
            "Quadro de desenho",
            |p, t| {
                // O topo da lista de camadas desenha por último.
                for (n, c) in camadas.iter().enumerate().rev() {
                    if !c.visivel {
                        continue;
                    }
                    for rt in retangulos.iter().filter(|r| r.camada == c.id) {
                        let r = Rect::from_two_pos(t.para_tela(rt.a), t.para_tela(rt.b));
                        let cor = e.cor(&format!("chart-{}", n % 6 + 1));
                        p.rect(
                            r,
                            e.raio(1),
                            cor.gamma_multiply(0.35),
                            Stroke::new(e.medidas.largura_foco, cor),
                            egui::StrokeKind::Inside,
                        );
                    }
                }
            },
        );
        match r.evento {
            Some(EventoCanvas::Apontou { ponto }) => self.criar_retangulo(
                ponto,
                ponto + vec2(self.cfg_canvas.passo * 3.0, self.cfg_canvas.passo * 2.0),
            ),
            Some(EventoCanvas::Arrasto {
                de,
                para,
                fase: FaseDoGesto::Concluido,
            }) if de != para => self.criar_retangulo(de, para),
            Some(EventoCanvas::Cancelou) => self.aviso_canvas = "Arraste cancelado".to_owned(),
            Some(EventoCanvas::Vista {
                antes,
                fase: FaseDoGesto::Concluido,
                ..
            }) => {
                self.empilha("Zoom/pan do canvas", Passo::VistaCanvas(antes));
            }
            _ => {}
        }
    }

    fn criar_retangulo(&mut self, a: Pos2, b: Pos2) {
        let Some(c) = self.camadas.get(self.ativa) else {
            return;
        };
        if c.bloqueada || !c.visivel {
            self.aviso_canvas = format!(
                "A camada «{}» está {}.",
                c.nome,
                if c.bloqueada { "bloqueada" } else { "oculta" }
            );
            return;
        }
        self.aviso_canvas = "Retângulo criado".to_owned();
        let camada = c.id;
        self.retangulos.push(Retangulo { camada, a, b });
        self.empilha("Criar retângulo", Passo::Retangulo);
    }

    fn camadas_ui(&mut self, ui: &mut Ui) {
        ui.strong("Camadas");
        let r = lista_de_camadas(
            ui,
            "camadas",
            &self.camadas,
            self.ativa,
            &RotulosCamadas::PT_BR,
        );
        let antes = self.camadas.clone();
        match r.evento {
            Some(EventoCamada::Ativou { indice }) => self.ativa = indice,
            Some(EventoCamada::Visibilidade { indice, visivel }) => {
                self.camadas[indice].visivel = visivel;
                self.empilha("Visibilidade da camada", Passo::Camadas(antes));
            }
            Some(EventoCamada::Bloqueio { indice, bloqueada }) => {
                self.camadas[indice].bloqueada = bloqueada;
                self.empilha("Bloqueio da camada", Passo::Camadas(antes));
            }
            Some(EventoCamada::Renomeou { indice, nome, .. }) => {
                self.camadas[indice].nome = nome;
                self.empilha("Renomear camada", Passo::Camadas(antes));
            }
            Some(EventoCamada::Reordenou { de, para }) => {
                let ativa_id = self.camadas.get(self.ativa).map(|c| c.id);
                let c = self.camadas.remove(de);
                self.camadas.insert(para, c);
                self.ativa = ativa_id
                    .and_then(|id| self.camadas.iter().position(|c| c.id == id))
                    .unwrap_or(0);
                self.empilha("Reordenar camadas", Passo::Camadas(antes));
            }
            None => {}
        }
        if ui.button("Nova camada").clicked() {
            let id = self.camadas.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            self.empilha("Nova camada", Passo::Camadas(self.camadas.clone()));
            self.camadas
                .insert(0, Camada::nova(id, format!("Camada {id}")));
            self.ativa = 0;
        }
        legenda(
            ui,
            "Topo da lista = camada de cima. F2 ou duplo clique renomeia.",
        );
    }

    // -----------------------------------------------------------------------------------------
    fn transporte(&mut self, ui: &mut Ui) {
        secao(ui, 5);
        legenda(
            ui,
            "O app dirige o relógio: toque e veja a posição avançar (loop na região). Altere o andamento com −/+ ou ↑/↓ no valor.",
        );
        let dt = f64::from(ui.input(|i| i.stable_dt));
        if self.transporte.reproduzindo {
            // O andamento escala o relógio em relação a 120 BPM.
            self.transporte.posicao += dt * f64::from(self.transporte.bpm) / 120.0;
            let fim = self
                .regiao
                .filter(|_| self.transporte.em_loop)
                .map_or(DURACAO, |(_, b)| b);
            if self.transporte.posicao >= fim {
                if self.transporte.em_loop {
                    self.transporte.posicao = self.regiao.map_or(0.0, |(a, _)| a);
                } else {
                    self.transporte.posicao = DURACAO.min(fim);
                    self.transporte.reproduzindo = false;
                }
            }
            ui.ctx().request_repaint();
        }
        let r = controles_de_transporte(
            ui,
            "transporte",
            &mut self.transporte,
            &ConfigTransporte::default(),
            &RotulosTransporte::PT_BR,
        );
        if let Some(bancada_casca::componentes::midia::EventoTransporte::Andamento {
            antes, ..
        }) = r.evento
        {
            self.empilha("Andamento", Passo::Andamento(antes));
        }
        ui.add_space(8.0);
        let cfg = ConfigScrubber {
            duracao: DURACAO,
            marcadores: &MARCADORES,
            carregado: Some(DURACAO * 0.7),
            vista: self.vista_scrubber,
            ..ConfigScrubber::default()
        };
        let s = scrubber(
            ui,
            "scrubber",
            &mut self.transporte.posicao,
            &mut self.regiao,
            &cfg,
            &RotulosTransporte::PT_BR,
        );
        match s.evento {
            Some(EventoScrubber::Posicao {
                antes,
                fase: FaseDoGesto::Concluido,
                ..
            }) => self.empilha("Mover posição", Passo::Posicao(antes)),
            Some(EventoScrubber::Regiao {
                antes,
                fase: FaseDoGesto::Concluido,
                ..
            }) => self.empilha("Região de loop", Passo::Regiao(antes)),
            _ => {}
        }
        legenda(
            ui,
            &format!(
                "Posição {} de {} · região de loop {} · faixa cinza: já carregado até {}",
                formatar_tempo(self.transporte.posicao),
                formatar_tempo(DURACAO),
                self.regiao.map_or("nenhuma".to_owned(), |(a, b)| format!(
                    "{}–{}",
                    formatar_tempo(a),
                    formatar_tempo(b)
                )),
                formatar_tempo(DURACAO * 0.7)
            ),
        );
        legenda(
            ui,
            "Zoom do scrubber (a mesma régua de zoom/pan controla a janela visível):",
        );
        let cfg_r = ConfigRegua {
            base: 12.0,
            unidade: "s",
            limites: Some((0.0, DURACAO as f32)),
            ..ConfigRegua::default()
        };
        regua_de_zoom(
            ui,
            "regua-scrubber",
            &mut self.vista_scrubber,
            &cfg_r,
            &RotulosRegua::PT_BR,
        );
        ui.add_space(8.0);
        legenda(
            ui,
            "Gravar indisponível (o motivo aparece na dica e no nome acessível):",
        );
        let mut so_leitura = EstadoTransporte {
            posicao: 3.2,
            bpm: 72,
            ..EstadoTransporte::default()
        };
        let cfg = ConfigTransporte {
            gravar_indisponivel: Some("Sem microfone conectado"),
            ..ConfigTransporte::default()
        };
        controles_de_transporte(
            ui,
            "transporte-sem-gravar",
            &mut so_leitura,
            &cfg,
            &RotulosTransporte::PT_BR,
        );
    }
}
