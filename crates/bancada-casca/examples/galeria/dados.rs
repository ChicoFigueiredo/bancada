//! Página da galeria: família `dados` (lista virtualizada, grade, tabela, treegrid, métricas,
//! legenda, linha do tempo e painel de arquivo).

use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::EstiloDs;
use bancada_casca::componentes::dados::{
    ArquivoInfo, CartaoDeMetrica, Coluna, ConfigGrade, ConfigLista, ConfigTabela, DirecaoDeOrdem,
    EstadoDaTabela, EstadoDoEvento, EventoDeTempo, FormaDeAmostra, ItemDeLegenda, ModoDeSelecao,
    NoDaLinha, Ordenacao, Selecao, Sentido, TextosDeDados, Variacao, cartao_de_metrica,
    grade_de_itens, legenda, linha_do_tempo, lista_virtual, painel_de_arquivos, tabela,
};
use bancada_casca::componentes::entrada::deslizante;
use bancada_casca::egui::{self, Align, Layout, RichText};

const E_LISTA: &[Estado] = &[
    Estado::Padrao,
    Estado::Hover,
    Estado::FocoVisivel,
    Estado::Selecionado,
    Estado::SomenteLeitura,
    Estado::Carregando,
    Estado::Vazio,
];

const TECLADO_LISTA: &str = "Tab entra na lista (um só ponto de Tab); ↑/↓ movem o cursor, PgUp/PgDn/Home/End saltam; Espaço seleciona; Enter ativa; clique seleciona e duplo clique ativa. Em seleção múltipla: Shift+clique faixa, Ctrl+clique alterna, Shift+↑/↓ estende, Ctrl+A tudo, Esc limpa.";
const A11Y_LISTA: &str = "O corpo tem widget_info com o nome, o total e quantas estão selecionadas; cada item tem widget_info com rótulo e estado selecionado (rotulo_de_item do app, i18n). A seleção também aparece como barra lateral, não só cor.";

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Lista virtualizada",
        api: "componentes::dados::lista_virtual",
        proposito: "Mostrar milhares de itens numa coluna, desenhando só os visíveis.",
        quando_usar: "Coleções longas de uma coluna (arquivos, conversas, resultados). Para várias colunas use a tabela; para cartões, a grade.",
        tokens: &[
            "table-row-hover",
            "table-row-selected",
            "table-grid",
            "skeleton-bg",
        ],
        variantes: &["seleção única", "seleção múltipla", "somente leitura"],
        estados: E_LISTA,
        teclado: TECLADO_LISTA,
        acessibilidade: A11Y_LISTA,
        exemplo: "let cfg = ConfigLista::nova(itens.len(), \"Clientes\", &textos);\nlista_virtual(ui, \"clientes\", &cfg, &mut sel, |ui, i, _| { ui.label(&itens[i]); });",
    },
    Ficha {
        nome: "Grade de itens",
        api: "componentes::dados::grade_de_itens",
        proposito: "Cartões em grade responsiva, virtualizada por linha.",
        quando_usar: "Coleções visuais (miniaturas, projetos). O número de colunas segue a largura; com conteúdo textual denso prefira a tabela.",
        tokens: &[
            "tile-bg",
            "tile-selected",
            "table-row-hover",
            "color-border-visual",
        ],
        variantes: &["seleção única", "seleção múltipla", "somente leitura"],
        estados: E_LISTA,
        teclado: "Como a lista, e ←/→ movem o cursor entre cartões da mesma linha; ↑/↓ saltam uma linha de cartões.",
        acessibilidade: A11Y_LISTA,
        exemplo: "let cfg = ConfigGrade::nova(n, \"Projetos\", &textos, &estilo);\ngrade_de_itens(ui, \"projetos\", &cfg, &mut sel, |ui, i, _| { ui.label(nome(i)); });",
    },
    Ficha {
        nome: "Tabela",
        api: "componentes::dados::tabela",
        proposito: "Dados em colunas: ordenável, filtrável, redimensionável e com seleção em lote, sobre 100 mil linhas.",
        quando_usar: "Comparar atributos de muitos registros. O app ordena e filtra (a tabela só pede); para uma coluna use a lista.",
        tokens: &[
            "table-header-bg",
            "table-row-hover",
            "table-row-selected",
            "table-grid",
            "skeleton-bg",
        ],
        variantes: &[
            "ordenável",
            "filtro por coluna",
            "redimensionável",
            "seleção em lote",
            "somente leitura",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::SomenteLeitura,
            Estado::Carregando,
            Estado::Vazio,
        ],
        teclado: "Cada cabeçalho ordenável é um ponto de Tab: Enter/Espaço alterna crescente/decrescente; Shift+←/→ redimensiona a coluna com o foco; arrastar a borda também. A caixa do cabeçalho seleciona tudo. O corpo segue a lista: ↑/↓, PgUp/PgDn, Home/End, Espaço, Ctrl+A, Shift+clique, Ctrl+clique.",
        acessibilidade: "Cada cabeçalho tem widget_info com rótulo e a ordem (\"Nome, ordem crescente\"); a alça tem rótulo próprio; o indicador é um triângulo, nunca só cor. Textos do estado vazio e dos sufixos vêm do app (TextosDeDados).",
        exemplo: "let cfg = ConfigTabela::nova(&colunas, visiveis.len(), \"Clientes\", &textos);\nlet r = tabela(ui, \"t\", &cfg, EstadoDaTabela { larguras: &mut larg, ordem: &mut ordem, selecao: &mut sel, filtros: Some(&mut filtros) }, |ui, linha, col| { ui.label(texto(linha, col)); });\nif r.ordenou.is_some() { reordenar(); }",
    },
    Ficha {
        nome: "Treegrid e linha expansível",
        api: "componentes::dados::tabela + NoDaLinha",
        proposito: "Tabela com hierarquia (recuo e disclosure na primeira coluna) ou linhas que abrem um detalhe.",
        quando_usar: "Pastas, categorias, pedidos com itens. O app achata a árvore nas linhas visíveis e guarda quais estão abertas.",
        tokens: &[
            "table-header-bg",
            "table-row-hover",
            "table-row-selected",
            "table-grid",
        ],
        variantes: &["treegrid", "linha expansível (detalhe)"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
        ],
        teclado: "→ abre o nó ou desce ao primeiro filho; ← fecha o nó ou sobe ao pai; clique no triângulo alterna. Demais teclas como a tabela.",
        acessibilidade: "Cada linha tem rótulo próprio do app; o disclosure é triângulo (formas distintas para aberto e fechado) e a ação sai em alternou.",
        exemplo: "let arvore = |linha: usize| NoDaLinha { nivel, tem_filhos, aberto, detalhe: false };\nlet mut cfg = ConfigTabela::nova(&colunas, n, \"Arquivos\", &textos);\ncfg.arvore = Some(&arvore);",
    },
    Ficha {
        nome: "Cartão de métrica",
        api: "componentes::dados::cartao_de_metrica",
        proposito: "Um número-chave com rótulo e variação.",
        quando_usar: "Painéis e resumos. A variação traz seta e texto além da cor; marque favoravel pelo efeito no negócio, não pelo sinal.",
        tokens: &[
            "metric-bg",
            "metric-up",
            "metric-down",
            "color-border-visual",
            "skeleton-bg",
        ],
        variantes: &["com variação", "sem variação", "clicável"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Carregando,
        ],
        teclado: "Só clicável: Tab foca, Enter/Espaço acionam.",
        acessibilidade: "widget_info com \"Rótulo: valor, descrição da variação\"; a descrição acessível vem do app.",
        exemplo: "let mut c = CartaoDeMetrica::novo(\"Receita\", \"R$ 1,2 mi\");\nc.variacao = Some(Variacao { texto: \"+12,4%\", sentido: Sentido::Alta, favoravel: true, descricao: \"alta de 12,4%\" });\ncartao_de_metrica(ui, &c, 220.0);",
    },
    Ficha {
        nome: "Legenda",
        api: "componentes::dados::legenda",
        proposito: "Explicar as séries de um gráfico: amostra e rótulo.",
        quando_usar: "Junto a gráficos. A forma da amostra repete a série, para não depender só da cor; interativa, liga e desliga séries.",
        tokens: &[
            "chart-1",
            "chart-2",
            "chart-3",
            "chart-4",
            "chart-5",
            "chart-6",
            "color-text-disabled",
        ],
        variantes: &["horizontal", "vertical", "interativa"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Interativa: Tab entre itens; Enter/Espaço alterna a série.",
        acessibilidade: "Interativa: Checkbox com o rótulo e o estado; item desligado fica riscado e esmaecido.",
        exemplo: "if let Some(i) = legenda(ui, \"leg\", &itens, false, true) { visivel[i] = !visivel[i]; }",
    },
    Ficha {
        nome: "Linha do tempo",
        api: "componentes::dados::linha_do_tempo",
        proposito: "Eventos em sequência vertical com data, estado e descrição.",
        quando_usar: "Histórico, andamento de pedido, auditoria. Para milhares de eventos use a lista virtualizada.",
        tokens: &[
            "timeline-line",
            "color-success",
            "color-danger",
            "color-warning",
            "color-action-primary-bg",
        ],
        variantes: &["somente leitura", "interativa"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Sucesso,
            Estado::Aviso,
            Estado::Erro,
        ],
        teclado: "Interativa: Tab entre eventos; Enter/Espaço escolhem.",
        acessibilidade: "Cada evento: data, estado em texto (do app) e título. O marcador muda de forma conforme o estado.",
        exemplo: "linha_do_tempo(ui, \"hist\", &eventos, false);",
    },
    Ficha {
        nome: "Painel de arquivo e prévia",
        api: "componentes::dados::painel_de_arquivos",
        proposito: "Lista de arquivos com metadados ao lado de uma área de prévia.",
        quando_usar: "Navegadores de arquivos e anexos. O app carrega o conteúdo; o painel só reserva e recorta a área.",
        tokens: &[
            "preview-bg",
            "table-row-hover",
            "table-row-selected",
            "color-border-functional",
        ],
        variantes: &["lista + prévia", "área de prévia isolada (area_de_previa)"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Vazio,
            Estado::Carregando,
        ],
        teclado: "Como a lista; a prévia acompanha o cursor.",
        acessibilidade: "Cada arquivo: nome, tipo, tamanho e data no rótulo; a prévia é uma região \"Prévia\" e, sem item, mostra o texto de vazio do app.",
        exemplo: "painel_de_arquivos(ui, \"arq\", &infos, &cfg, &mut sel, |ui, i| { ui.label(infos[i].nome); });",
    },
];

// ---------------------------------------------------------------------------------------------
// Dados fictícios determinísticos.

fn mistura(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

const NOMES: &[&str] = &[
    "Ana", "Bruno", "Carla", "Diego", "Elisa", "Fábio", "Gabriela", "Hugo", "Inês", "João",
];
const SOBRENOMES: &[&str] = &[
    "Almeida", "Barbosa", "Cardoso", "Dias", "Esteves", "Ferraz", "Gomes", "Holanda",
];
const CIDADES: &[&str] = &[
    "Belo Horizonte",
    "Curitiba",
    "Fortaleza",
    "Manaus",
    "Porto Alegre",
    "Recife",
    "Salvador",
    "São Paulo",
];
const STATUS: &[&str] = &["Ativo", "Pendente", "Suspenso", "Encerrado"];
const TOTAL: usize = 100_000;

struct Registro {
    nome: String,
    cidade: usize,
    valor: u32,
    status: usize,
}

fn registro(i: u32) -> Registro {
    let h = mistura(u64::from(i));
    Registro {
        nome: format!(
            "{} {}",
            NOMES[(h % 10) as usize],
            SOBRENOMES[((h >> 8) % 8) as usize]
        ),
        cidade: ((h >> 16) % 8) as usize,
        valor: ((h >> 24) % 1_000_000) as u32,
        status: ((h >> 40) % 4) as usize,
    }
}

fn texto_da_celula(i: u32, coluna: usize) -> String {
    let r = registro(i);
    match coluna {
        0 => format!("{:06}", i + 1),
        1 => r.nome,
        2 => CIDADES[r.cidade].to_owned(),
        3 => format!("R$ {},{:02}", r.valor / 100, r.valor % 100),
        _ => STATUS[r.status].to_owned(),
    }
}

fn ordenar(indices: &mut [u32], o: Ordenacao) {
    match o.coluna {
        1 => indices.sort_by_cached_key(|&i| registro(i).nome),
        2 => indices.sort_by_key(|&i| registro(i).cidade),
        3 => indices.sort_by_key(|&i| registro(i).valor),
        4 => indices.sort_by_key(|&i| registro(i).status),
        _ => indices.sort_unstable(),
    }
    if o.direcao == DirecaoDeOrdem::Decrescente {
        indices.reverse();
    }
}

struct Nodo {
    nome: String,
    tamanho: String,
    nivel: usize,
    filhos: usize,
}

fn arvore_ficticia() -> Vec<Nodo> {
    let mut v = Vec::new();
    for a in 0..5 {
        v.push(Nodo {
            nome: format!("pasta-{}", a + 1),
            tamanho: "—".into(),
            nivel: 0,
            filhos: 3,
        });
        for b in 0..3 {
            v.push(Nodo {
                nome: format!("modulo-{}-{}", a + 1, b + 1),
                tamanho: "—".into(),
                nivel: 1,
                filhos: if b == 0 { 2 } else { 0 },
            });
            if b == 0 {
                for c in 0..2 {
                    v.push(Nodo {
                        nome: format!("arquivo-{}.rs", c + 1),
                        tamanho: format!("{} KB", 4 + a * 3 + c),
                        nivel: 2,
                        filhos: 0,
                    });
                }
            }
        }
    }
    v
}

/// Índices dos nós visíveis dado quais pastas estão abertas.
fn nos_visiveis(nodos: &[Nodo], abertos: &[bool]) -> Vec<usize> {
    let mut saida = Vec::new();
    let mut ocultar_abaixo: Option<usize> = None;
    for (i, n) in nodos.iter().enumerate() {
        if let Some(nivel) = ocultar_abaixo {
            if n.nivel > nivel {
                continue;
            }
            ocultar_abaixo = None;
        }
        saida.push(i);
        if n.filhos > 0 && !abertos[i] {
            ocultar_abaixo = Some(n.nivel);
        }
    }
    saida
}

struct ArquivoDono {
    nome: String,
    tipo: &'static str,
    tamanho: String,
    modificado: String,
}

const TIPOS: &[&str] = &["PDF", "Imagem", "Planilha", "Texto", "Pasta"];

fn arquivo(i: usize) -> ArquivoDono {
    let h = mistura(i as u64 + 7);
    let tipo = TIPOS[(h % 5) as usize];
    let ext = ["pdf", "png", "xlsx", "txt", ""][(h % 5) as usize];
    ArquivoDono {
        nome: if ext.is_empty() {
            format!("pasta-{i}")
        } else {
            format!("documento-{i}.{ext}")
        },
        tipo,
        tamanho: if tipo == "Pasta" {
            "—".into()
        } else {
            format!("{},{} MB", (h >> 8) % 90, (h >> 16) % 10)
        },
        modificado: format!("{:02}/{:02}/2026", 1 + (h >> 20) % 28, 1 + (h >> 28) % 12),
    }
}

// ---------------------------------------------------------------------------------------------

/// Estado das demonstrações.
pub struct Demo {
    zoom: f32,
    somente_leitura: bool,
    carregando: bool,
    vazio: bool,
    textos: TextosDeDados,
    lista: Selecao,
    lista_multipla: bool,
    grade: Selecao,
    tab_larguras: Vec<f32>,
    tab_ordem: Option<Ordenacao>,
    tab_sel: Selecao,
    tab_filtros: Vec<String>,
    ordenada: Vec<u32>,
    visiveis: Vec<u32>,
    ultimo_evento: String,
    arv_sel: Selecao,
    arv_larguras: Vec<f32>,
    nodos: Vec<Nodo>,
    abertos: Vec<bool>,
    ped_sel: Selecao,
    ped_larguras: Vec<f32>,
    ped_abertos: Vec<bool>,
    legenda_ativa: Vec<bool>,
    evento_escolhido: Option<usize>,
    arquivos: Vec<ArquivoDono>,
    arq_sel: Selecao,
}

impl Default for Demo {
    fn default() -> Self {
        let nodos = arvore_ficticia();
        let n = nodos.len();
        let ordenada: Vec<u32> = (0..TOTAL as u32).collect();
        Self {
            zoom: 0.0,
            somente_leitura: false,
            carregando: false,
            vazio: false,
            textos: TextosDeDados::default(),
            lista: Selecao::nova(),
            lista_multipla: true,
            grade: Selecao::nova(),
            tab_larguras: Vec::new(),
            tab_ordem: None,
            tab_sel: Selecao::nova(),
            tab_filtros: vec![String::new(); 5],
            visiveis: ordenada.clone(),
            ordenada,
            ultimo_evento: String::new(),
            arv_sel: Selecao::nova(),
            arv_larguras: Vec::new(),
            nodos,
            abertos: vec![true; n],
            ped_sel: Selecao::nova(),
            ped_larguras: Vec::new(),
            ped_abertos: vec![false; 30],
            legenda_ativa: vec![true; 4],
            evento_escolhido: None,
            arquivos: (0..1500).map(arquivo).collect(),
            arq_sel: Selecao::nova(),
        }
    }
}

fn texto_na_celula(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.add(egui::Label::new(t.into()).truncate());
}

fn texto_a_direita(ui: &mut egui::Ui, t: impl Into<String>) {
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.add(egui::Label::new(t.into()).truncate());
    });
}

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.controles(ui);
        ui.heading(FICHAS[0].nome);
        self.lista(ui);
        ui.heading(FICHAS[1].nome);
        self.grade(ui);
        ui.heading(FICHAS[2].nome);
        self.tabela(ui);
        ui.heading(FICHAS[3].nome);
        self.treegrid(ui);
        self.pedidos(ui);
        ui.heading(FICHAS[4].nome);
        self.metricas(ui);
        ui.heading(FICHAS[5].nome);
        self.legendas(ui);
        ui.heading(FICHAS[6].nome);
        self.timeline(ui);
        ui.heading(FICHAS[7].nome);
        self.arquivos(ui);
    }

    fn modo(&self, multiplo: bool) -> ModoDeSelecao {
        if self.somente_leitura {
            ModoDeSelecao::Nenhuma
        } else if multiplo {
            ModoDeSelecao::Multipla
        } else {
            ModoDeSelecao::Unica
        }
    }

    fn n(&self, total: usize) -> usize {
        if self.vazio { 0 } else { total }
    }

    fn controles(&mut self, ui: &mut egui::Ui) {
        if self.zoom == 0.0 {
            self.zoom = ui.ctx().zoom_factor();
        }
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.somente_leitura, "Somente leitura");
            ui.checkbox(&mut self.carregando, "Carregando");
            ui.checkbox(&mut self.vazio, "Vazio");
            ui.checkbox(&mut self.lista_multipla, "Lista em lote");
            let antes = self.zoom;
            ui.label("Zoom");
            let mut zoom = f64::from(self.zoom);
            deslizante(ui, &mut zoom, 0.75..=1.75);
            self.zoom = zoom as f32;
            if (self.zoom - antes).abs() > f32::EPSILON {
                ui.ctx().set_zoom_factor(self.zoom);
            }
            if ui.button("100%").clicked() {
                self.zoom = 1.0;
                ui.ctx().set_zoom_factor(1.0);
            }
        });
        ui.label(
            RichText::new("A altura de linha vem da Densidade (28/34/40) e o zoom é a escala do contexto; as listas têm 100 mil linhas geradas na hora.")
                .small(),
        );
    }

    fn lista(&mut self, ui: &mut egui::Ui) {
        let modo = self.modo(self.lista_multipla);
        let mut cfg = ConfigLista::nova(self.n(TOTAL), "Clientes", &self.textos);
        cfg.modo = modo;
        cfg.carregando = self.carregando;
        let r = lista_virtual(ui, "lista", &cfg, &mut self.lista, |ui, i, _| {
            let r = registro(i as u32);
            texto_na_celula(
                ui,
                format!("{:06}  {} · {}", i + 1, r.nome, CIDADES[r.cidade]),
            );
        });
        if let Some(i) = r.ativada {
            self.ultimo_evento = format!("Lista: item {} ativado", i + 1);
        }
        ui.label(format!(
            "{} itens, {}",
            cfg.n,
            self.textos.selecionadas(self.lista.quantidade())
        ));
        if !self.ultimo_evento.is_empty() {
            ui.label(&self.ultimo_evento);
        }
    }

    fn grade(&mut self, ui: &mut egui::Ui) {
        let e = EstiloDs::do_contexto(ui.ctx());
        let mut cfg = ConfigGrade::nova(self.n(5000), "Projetos", &self.textos, &e);
        cfg.modo = self.modo(true);
        cfg.carregando = self.carregando;
        grade_de_itens(ui, "grade", &cfg, &mut self.grade, |ui, i, _| {
            ui.vertical(|ui| {
                ui.add(
                    egui::Label::new(RichText::new(format!("Projeto {}", i + 1)).strong())
                        .truncate(),
                );
                texto_na_celula(ui, CIDADES[registro(i as u32).cidade]);
            });
        });
    }

    fn tabela(&mut self, ui: &mut egui::Ui) {
        let colunas = [
            Coluna::nova("ID").ordenavel(),
            Coluna::nova("Nome").ordenavel().filtravel(),
            Coluna::nova("Cidade").ordenavel().filtravel(),
            Coluna::nova("Valor").ordenavel(),
            Coluna::nova("Status").ordenavel().filtravel(),
        ];
        let visiveis = std::mem::take(&mut self.visiveis);
        let n = if self.vazio { 0 } else { visiveis.len() };
        let mut cfg = ConfigTabela::nova(&colunas, n, "Clientes", &self.textos);
        cfg.modo = self.modo(true);
        cfg.carregando = self.carregando;
        let r = tabela(
            ui,
            "tabela",
            &cfg,
            EstadoDaTabela {
                larguras: &mut self.tab_larguras,
                ordem: &mut self.tab_ordem,
                selecao: &mut self.tab_sel,
                filtros: Some(&mut self.tab_filtros),
            },
            |ui, linha, coluna| {
                let t = texto_da_celula(visiveis[linha], coluna);
                if coluna == 3 || coluna == 0 {
                    texto_a_direita(ui, t)
                } else {
                    texto_na_celula(ui, t)
                }
            },
        );
        self.visiveis = visiveis;
        if let Some(o) = r.ordenou {
            ordenar(&mut self.ordenada, o);
            self.refiltrar();
        }
        if r.filtro_mudou.is_some() {
            self.refiltrar();
        }
        ui.label(format!(
            "{} linhas de {TOTAL}, {}",
            self.visiveis.len(),
            self.textos.selecionadas(self.tab_sel.quantidade())
        ));
    }

    fn refiltrar(&mut self) {
        self.tab_sel.limpar();
        let filtros: Vec<String> = self.tab_filtros.iter().map(|f| f.to_lowercase()).collect();
        self.visiveis = if filtros.iter().all(String::is_empty) {
            self.ordenada.clone()
        } else {
            self.ordenada
                .iter()
                .copied()
                .filter(|&i| {
                    filtros.iter().enumerate().all(|(c, f)| {
                        f.is_empty() || texto_da_celula(i, c).to_lowercase().contains(f.as_str())
                    })
                })
                .collect()
        };
    }

    fn treegrid(&mut self, ui: &mut egui::Ui) {
        let colunas = [Coluna::nova("Nome"), Coluna::nova("Tamanho")];
        let vis = nos_visiveis(&self.nodos, &self.abertos);
        let arvore = |linha: usize| {
            let i = vis[linha];
            let n = &self.nodos[i];
            NoDaLinha {
                nivel: n.nivel,
                tem_filhos: n.filhos > 0,
                aberto: self.abertos[i],
                detalhe: false,
            }
        };
        let rotulo = |linha: usize| {
            let n = &self.nodos[vis[linha]];
            format!("{}, nível {}", n.nome, n.nivel + 1)
        };
        let mut cfg = ConfigTabela::nova(&colunas, vis.len(), "Arquivos do projeto", &self.textos);
        cfg.modo = self.modo(false);
        cfg.carregando = self.carregando;
        cfg.linhas_visiveis = 8;
        cfg.arvore = Some(&arvore);
        cfg.rotulo_de_linha = Some(&rotulo);
        let nodos = &self.nodos;
        let r = tabela(
            ui,
            "treegrid",
            &cfg,
            EstadoDaTabela {
                larguras: &mut self.arv_larguras,
                ordem: &mut None,
                selecao: &mut self.arv_sel,
                filtros: None,
            },
            |ui, linha, coluna| {
                let n = &nodos[vis[linha]];
                texto_na_celula(
                    ui,
                    if coluna == 0 {
                        n.nome.clone()
                    } else {
                        n.tamanho.clone()
                    },
                );
            },
        );
        if let Some((linha, aberto)) = r.alternou {
            self.abertos[vis[linha]] = aberto;
        }
    }

    fn pedidos(&mut self, ui: &mut egui::Ui) {
        ui.label("Linha expansível (o detalhe é uma linha a mais, de largura total):");
        let colunas = [
            Coluna::nova("Pedido"),
            Coluna::nova("Cliente"),
            Coluna::nova("Total"),
        ];
        // Linhas visíveis: (pedido, é detalhe).
        let mut linhas: Vec<(usize, bool)> = Vec::new();
        for p in 0..self.ped_abertos.len() {
            linhas.push((p, false));
            if self.ped_abertos[p] {
                linhas.push((p, true));
            }
        }
        let abertos = &self.ped_abertos;
        let arvore = |l: usize| {
            let (p, d) = linhas[l];
            NoDaLinha {
                nivel: 0,
                tem_filhos: !d,
                aberto: abertos[p],
                detalhe: d,
            }
        };
        let mut cfg = ConfigTabela::nova(&colunas, linhas.len(), "Pedidos", &self.textos);
        cfg.modo = self.modo(false);
        cfg.linhas_visiveis = 6;
        cfg.arvore = Some(&arvore);
        let l2 = &linhas;
        let r = tabela(
            ui,
            "pedidos",
            &cfg,
            EstadoDaTabela {
                larguras: &mut self.ped_larguras,
                ordem: &mut None,
                selecao: &mut self.ped_sel,
                filtros: None,
            },
            |ui, linha, coluna| {
                let (p, d) = l2[linha];
                if d {
                    texto_na_celula(
                        ui,
                        format!(
                            "Itens do pedido {}: 3 × caneta, 1 × caderno · entrega em 3 dias úteis",
                            p + 1
                        ),
                    );
                } else {
                    let h = registro(p as u32);
                    match coluna {
                        0 => texto_na_celula(ui, format!("#{:04}", p + 1)),
                        1 => texto_na_celula(ui, h.nome),
                        _ => texto_a_direita(ui, format!("R$ {},00", h.valor / 1000)),
                    }
                }
            },
        );
        if let Some((linha, aberto)) = r.alternou {
            let p = linhas[linha].0;
            self.ped_abertos[p] = aberto;
        }
    }

    fn metricas(&mut self, ui: &mut egui::Ui) {
        let e = EstiloDs::do_contexto(ui.ctx());
        let vao = e.medidas.vao_grupo;
        let largura = ((ui.available_width() - vao * 3.0) / 4.0).max(e.medidas.altura_linha * 5.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(vao, vao);
            let mut receita = CartaoDeMetrica::novo("Receita", "R$ 1,24 mi");
            receita.variacao = Some(Variacao {
                texto: "+12,4%",
                sentido: Sentido::Alta,
                favoravel: true,
                descricao: "alta de 12,4% sobre o mês anterior",
            });
            receita.apoio = Some("vs. mês anterior");
            receita.carregando = self.carregando;
            receita.clicavel = true;
            cartao_de_metrica(ui, &receita, largura);
            let mut custo = CartaoDeMetrica::novo("Custo por pedido", "R$ 18,40");
            custo.variacao = Some(Variacao {
                texto: "+3,1%",
                sentido: Sentido::Alta,
                favoravel: false,
                descricao: "alta de 3,1%, desfavorável",
            });
            custo.carregando = self.carregando;
            cartao_de_metrica(ui, &custo, largura);
            let mut churn = CartaoDeMetrica::novo("Cancelamentos", "2,3%");
            churn.variacao = Some(Variacao {
                texto: "−0,4 p.p.",
                sentido: Sentido::Baixa,
                favoravel: true,
                descricao: "queda de 0,4 ponto percentual, favorável",
            });
            churn.carregando = self.carregando;
            cartao_de_metrica(ui, &churn, largura);
            let mut est =
                CartaoDeMetrica::novo("Rótulo bem comprido que não cabe no cartão", "9.876");
            est.variacao = Some(Variacao {
                texto: "0,0%",
                sentido: Sentido::Estavel,
                favoravel: true,
                descricao: "estável",
            });
            est.carregando = self.carregando;
            cartao_de_metrica(ui, &est, largura);
        });
    }

    fn legendas(&mut self, ui: &mut egui::Ui) {
        let nomes = ["Receita", "Custo", "Meta", "Projeção"];
        let formas = [
            FormaDeAmostra::Quadrado,
            FormaDeAmostra::Circulo,
            FormaDeAmostra::Linha,
            FormaDeAmostra::Tracejada,
        ];
        let cores = ["chart-1", "chart-2", "chart-3", "chart-4"];
        let itens: Vec<ItemDeLegenda<'_>> = (0..4)
            .map(|i| ItemDeLegenda {
                rotulo: nomes[i],
                cor: cores[i],
                forma: formas[i],
                ativo: self.legenda_ativa[i],
            })
            .collect();
        if let Some(i) = legenda(ui, "leg-h", &itens, false, true) {
            self.legenda_ativa[i] = !self.legenda_ativa[i];
        }
        ui.label("Vertical, só leitura:");
        legenda(ui, "leg-v", &itens, true, false);
    }

    fn timeline(&mut self, ui: &mut egui::Ui) {
        let eventos = [
            EventoDeTempo {
                data: "02/12/2026 09:14",
                titulo: "Pedido criado",
                descricao: "Recebido pelo portal.",
                estado: EstadoDoEvento::Concluido,
                estado_texto: "concluído",
            },
            EventoDeTempo {
                data: "02/12/2026 11:40",
                titulo: "Pagamento aprovado",
                descricao: "",
                estado: EstadoDoEvento::Concluido,
                estado_texto: "concluído",
            },
            EventoDeTempo {
                data: "03/12/2026 08:05",
                titulo: "Separação",
                descricao: "Um item aguarda reposição; o restante já foi separado e conferido, e a descrição longa quebra em várias linhas para mostrar o overflow.",
                estado: EstadoDoEvento::Aviso,
                estado_texto: "atenção",
            },
            EventoDeTempo {
                data: "04/12/2026 14:22",
                titulo: "Em transporte",
                descricao: "Com a transportadora.",
                estado: EstadoDoEvento::Atual,
                estado_texto: "em andamento",
            },
            EventoDeTempo {
                data: "05/12/2026",
                titulo: "Tentativa de entrega",
                descricao: "Endereço não localizado.",
                estado: EstadoDoEvento::Erro,
                estado_texto: "falhou",
            },
            EventoDeTempo {
                data: "previsto",
                titulo: "Entrega",
                descricao: "",
                estado: EstadoDoEvento::Pendente,
                estado_texto: "pendente",
            },
        ];
        if let Some(i) = linha_do_tempo(ui, "tempo", &eventos, true) {
            self.evento_escolhido = Some(i);
        }
        if let Some(i) = self.evento_escolhido {
            ui.label(format!("Evento escolhido: {}", eventos[i].titulo));
        }
    }

    fn arquivos(&mut self, ui: &mut egui::Ui) {
        let infos: Vec<ArquivoInfo<'_>> = self
            .arquivos
            .iter()
            .take(self.n(self.arquivos.len()))
            .map(|a| ArquivoInfo {
                nome: &a.nome,
                tipo: a.tipo,
                tamanho: &a.tamanho,
                modificado: &a.modificado,
            })
            .collect();
        let mut cfg = ConfigLista::nova(infos.len(), "Arquivos", &self.textos);
        cfg.modo = self.modo(false);
        cfg.carregando = self.carregando;
        cfg.linhas_visiveis = 9;
        painel_de_arquivos(ui, "arquivos", &infos, &cfg, &mut self.arq_sel, |ui, i| {
            ui.vertical(|ui| {
                ui.heading(infos[i].nome);
                ui.label(format!(
                    "{} · {} · modificado em {}",
                    infos[i].tipo, infos[i].tamanho, infos[i].modificado
                ));
                ui.separator();
                ui.label("Aqui o app desenha a prévia: imagem, texto ou miniatura de página.");
            });
        });
    }
}
