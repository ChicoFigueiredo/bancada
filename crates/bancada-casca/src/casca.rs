//! A casca em si: o estado da janela (Ribbon, KeyTips, Paleta, histórico, flutuantes, dock,
//! Tema) e o laço de cada quadro. O desenho de cada parte fica em [`crate::vista`].

use crate::acoes::{Acao, ErroAcoes, IdAcao, ListaDeAcoes};
use crate::app::AppCasca;
use crate::atalhos::Atalho;
use crate::i18n::{Idioma, Textos};
use crate::icones::FamiliaDeIcones;
use crate::navegacao::{EstadoMenu, EstiloMenu, Flutuantes, Historico, Local, Rota};
use crate::notificacoes::{Ancora, EXPIRACAO_PADRAO_S, EXPIRACOES_S, Notificacoes};
use crate::paleta::EstadoPaleta;
use crate::pedidos::{self, Pedido};
use crate::persistencia::{self, JanelaSalva, Persistencia};
use crate::plataforma::{Plataforma, plataforma_padrao};
use crate::ribbon::{self, EstadoRibbon, KeyTips, ModoRibbon, ResultadoKeyTip};
use crate::tema::{CatalogoDeTemas, Densidade, ErroTokens, EstiloDeRolagem, TemaAtivo};
use egui::{Key, PointerButton};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::Arc;

/// Ids das Ações da casca.
pub mod ids {
    pub const VOLTAR: &str = "casca.voltar";
    pub const AVANCAR: &str = "casca.avancar";
    pub const PALETA: &str = "casca.paleta";
    pub const MAPA_DE_ATALHOS: &str = "casca.mapa-atalhos";
    pub const RIBBON_RECOLHER: &str = "casca.ribbon.recolher";
    pub const RIBBON_CLASSICO: &str = "casca.ribbon.classico";
    pub const RIBBON_SIMPLES: &str = "casca.ribbon.simples";
    pub const DENSIDADE_COMPACTA: &str = "casca.densidade.compacta";
    pub const TELA_CHEIA: &str = "casca.tela-cheia";
    pub const MODO_FOCO: &str = "casca.modo-foco";
    /// Estilo do menu lateral (alternâncias, uma marcada por vez).
    pub const MENU_PLANO: &str = "casca.menu.plano";
    pub const MENU_ACORDEAO: &str = "casca.menu.acordeao";
    pub const MENU_SUBMENUS: &str = "casca.menu.submenus";
    /// Âncora Janela das Notificações (alternância com a Monitor).
    pub const NOTIFICACOES_JANELA: &str = "casca.notificacoes.janela";
    /// Âncora Monitor das Notificações.
    pub const NOTIFICACOES_MONITOR: &str = "casca.notificacoes.monitor";
    /// Menu do tempo de Expiração das Notificações.
    pub const NOTIFICACOES_EXPIRACAO: &str = "casca.notificacoes.expiracao";
    /// Prefixo das opções do menu de Expiração: `casca.notificacoes.expiracao.<segundos>`.
    pub const PREFIXO_EXPIRACAO: &str = "casca.notificacoes.expiracao.";
    /// Prefixo das alternâncias de painel do dock: `casca.painel.<id do painel>`.
    pub const PREFIXO_PAINEL: &str = "casca.painel.";
    /// Abas fixas da Ribbon (§7.6): ids estáveis em qualquer modo.
    pub const ABA_ARQUIVO: &str = crate::ribbon::ABA_ARQUIVO;
    pub const ABA_INICIO: &str = crate::ribbon::ABA_INICIO;
    pub const ABA_INSERIR: &str = crate::ribbon::ABA_INSERIR;
    pub const ABA_EXIBIR: &str = crate::ribbon::ABA_EXIBIR;

    /// Id da opção do menu de Expiração com esta duração.
    pub fn expiracao(segundos: u32) -> String {
        format!("{PREFIXO_EXPIRACAO}{segundos}")
    }

    /// Id da Ação que mostra ou esconde um painel do dock.
    pub fn painel(id: &str) -> String {
        format!("{PREFIXO_PAINEL}{id}")
    }
}

/// Como a casca começa.
#[derive(Debug)]
pub struct ConfigCasca {
    /// Título da janela.
    pub titulo: String,
    /// Texto do `tokens.json` do app.
    pub tokens_json: String,
    /// Texto do `temas.json` do app.
    pub temas_json: String,
    pub tema_inicial: String,
    pub densidade: Densidade,
    pub escala: f32,
    /// Estilo das barras de rolagem (padrão: sólida, sempre visível). Ver [`EstiloDeRolagem`].
    pub rolagem: EstiloDeRolagem,
    /// Os ícones do app. A casca sempre acrescenta embaixo o conjunto-base
    /// ([`FamiliaDeIcones::com_base`]) como reserva: o glifo do app vence quando o nome existe
    /// nos dois; o que o app não define cai no conjunto-base em vez de ficar sem ícone.
    pub icones: FamiliaDeIcones,
    /// Textos (pt-BR da casca + os do app, acrescentados antes).
    pub textos: Textos,
    /// Idioma dos textos da casca (padrão `PtBr`). Se difere do de `textos`, a casca refaz os
    /// textos nesse idioma mantendo os recursos que o app acrescentou.
    pub idioma: Idioma,
    /// Fonte da interface (Manrope no SBF), à frente da proporcional padrão do egui.
    pub fonte_interface: Option<Vec<u8>>,
    /// Definições de fonte do app, se ele quiser trocar as do egui (`set_fonts` uma vez, no
    /// primeiro quadro). A fonte da interface e a de ícones entram por cima, com `add_font`. O
    /// app também pode chamar `ctx.add_font` quando quiser; só não deve chamar `set_fonts`
    /// depois do primeiro quadro, senão some a família de ícones da casca.
    pub definicoes_de_fontes: Option<egui::FontDefinitions>,
    /// Ícone da janela (RGBA). `None` = o padrão do eframe.
    pub icone_janela: Option<egui::IconData>,
    /// Id do app para o gerenciador de janelas (`app_id` no Wayland, `WM_CLASS` no X11); deve
    /// casar com o `.desktop` para o ícone aparecer na barra de tarefas.
    pub id_app: Option<String>,
    /// Arquivo JSON onde a própria casca lê e grava as [`Preferencias`] (opt-in). `None` = a
    /// casca não grava nada; o app grava em `ao_mudar_preferencias`, como sempre.
    pub arquivo_de_preferencias: Option<PathBuf>,
    /// Reabre, na próxima sessão, a última rota do centro (precisa do arquivo ou de
    /// `aplicar_preferencias`). O app pode vetar rotas por `AppCasca::pode_restaurar_rota`.
    pub restaurar_rota: bool,
    /// Lembra tamanho, posição e maximizada da janela e os restaura ao abrir.
    pub lembrar_janela: bool,
    /// Percebe o zoom mudado por Ctrl+/Ctrl− (e `ctx.set_zoom_factor`) e o reflete na Escala.
    /// Ligado por padrão; desligue se o app controla o zoom sozinho.
    pub acompanhar_zoom: bool,
    /// O estilo do menu lateral enquanto o usuário não escolher outro (padrão: `Plano`).
    pub estilo_menu: EstiloMenu,
    /// Área de transferência e diálogos de arquivo, que o app usa por
    /// [`crate::plataforma`]. Padrão: [`crate::plataforma::plataforma_padrao`].
    pub plataforma: Arc<dyn Plataforma>,
    /// Quem desenha a moldura da janela (`window.frame`): a barra de título própria do Bancada
    /// (`custom`, padrão) ou a decoração do sistema (`native`). Ver [`crate::janela`].
    pub moldura: crate::janela::Moldura,
}

impl ConfigCasca {
    /// Bancada 2.0: só o Design System (cinco famílias × claro/escuro), tema `bancada-claro`.
    pub fn padrao(titulo: impl Into<String>) -> Self {
        Self::nova(titulo, "", "")
    }

    /// Modo de compatibilidade: os temas do Design System mais os do `tokens.json`/`temas.json`
    /// do app (formato 1.x). Com os dois textos vazios equivale a [`ConfigCasca::padrao`].
    pub fn nova(titulo: impl Into<String>, tokens_json: &str, temas_json: &str) -> Self {
        Self {
            titulo: titulo.into(),
            tokens_json: tokens_json.to_owned(),
            temas_json: temas_json.to_owned(),
            tema_inicial: String::new(),
            densidade: Densidade::Padrao,
            escala: 1.0,
            rolagem: EstiloDeRolagem::default(),
            icones: FamiliaDeIcones::sem_fonte(),
            textos: Textos::pt_br(),
            idioma: Idioma::PtBr,
            fonte_interface: None,
            definicoes_de_fontes: None,
            icone_janela: None,
            id_app: None,
            arquivo_de_preferencias: None,
            restaurar_rota: false,
            lembrar_janela: false,
            acompanhar_zoom: true,
            estilo_menu: EstiloMenu::Plano,
            plataforma: plataforma_padrao(),
            moldura: crate::janela::Moldura::Propria,
        }
    }

    /// Escolhe o idioma dos textos da casca.
    pub fn idioma(mut self, idioma: Idioma) -> Self {
        self.idioma = idioma;
        self
    }

    /// Escolhe o estilo das barras de rolagem.
    pub fn rolagem(mut self, rolagem: EstiloDeRolagem) -> Self {
        self.rolagem = rolagem;
        self
    }

    /// Escolhe a moldura da janela (`window.frame`).
    pub fn moldura(mut self, moldura: crate::janela::Moldura) -> Self {
        self.moldura = moldura;
        self
    }

    /// Troca a Plataforma (por exemplo, a [`crate::PlataformaEmMemoria`] nos testes).
    pub fn plataforma(mut self, plataforma: Arc<dyn Plataforma>) -> Self {
        self.plataforma = plataforma;
        self
    }

    /// A casca lê e grava as Preferências neste arquivo JSON (gravação com debounce quando algo
    /// muda e na saída).
    pub fn arquivo_de_preferencias(mut self, caminho: impl Into<PathBuf>) -> Self {
        self.arquivo_de_preferencias = Some(caminho.into());
        self
    }

    /// Como [`Self::arquivo_de_preferencias`], em `~/.config/<id_app>/casca.json` (respeita
    /// `XDG_CONFIG_HOME`). Sem efeito se o `id_app` ainda não foi definido ou o sistema não
    /// tem pasta de configuração.
    pub fn preferencias_no_caminho_padrao(mut self) -> Self {
        if let Some(caminho) = self
            .id_app
            .as_deref()
            .and_then(persistencia::caminho_padrao)
        {
            self.arquivo_de_preferencias = Some(caminho);
        }
        self
    }

    /// Liga ou desliga a restauração da última rota.
    pub fn restaurar_rota(mut self, ligado: bool) -> Self {
        self.restaurar_rota = ligado;
        self
    }

    /// Liga ou desliga o lembrete de tamanho, posição e maximizada da janela.
    pub fn lembrar_janela(mut self, ligado: bool) -> Self {
        self.lembrar_janela = ligado;
        self
    }

    /// Liga ou desliga o acompanhamento do zoom (Ctrl+/Ctrl−).
    pub fn acompanhar_zoom(mut self, ligado: bool) -> Self {
        self.acompanhar_zoom = ligado;
        self
    }
}

/// Formato atual das [`Preferencias`]. 2 = Bancada 2.0 (Densidade em três níveis). Arquivo sem
/// `formato` é do 1.x: a `densidade` `confortavel` de lá vira [`Densidade::Padrao`].
pub const FORMATO_DAS_PREFERENCIAS: u32 = 2;

/// O que a janela lembra entre sessões. Serializável (JSON) para o app gravar onde quiser.
/// Ler um JSON do Bancada 1.x migra sozinho (ver [`FORMATO_DAS_PREFERENCIAS`]).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(remote = "Self")]
pub struct Preferencias {
    /// Versão do formato; ausente = 1.x.
    #[serde(default)]
    pub formato: u32,
    pub tema: String,
    pub densidade: Densidade,
    pub escala: f32,
    pub modo_ribbon: ModoRibbon,
    pub paineis_visiveis: BTreeMap<String, bool>,
    #[serde(default)]
    pub tela_cheia: bool,
    #[serde(default)]
    pub modo_foco: bool,
    /// Onde as Notificações aparecem.
    #[serde(default)]
    pub ancora_notificacoes: Ancora,
    /// Segundos até uma Notificação de Info ou Sucesso expirar.
    #[serde(default = "expiracao_padrao")]
    pub expiracao_notificacoes_s: f32,
    /// O arranjo do dock (abas arrastadas, divisões, aba ativa de cada pilha). Só vale se o
    /// conjunto de painéis bater com o do app; arquivo antigo ou ilegível vale `None`.
    #[serde(default, deserialize_with = "dock_tolerante")]
    pub dock: Option<egui_tiles::Tree<String>>,
    /// A rota aberta no centro, em texto. Só preenchida com `restaurar_rota` ligado.
    #[serde(default)]
    pub ultima_rota: Option<String>,
    /// Tamanho, posição e maximizada da janela. Só preenchida com `lembrar_janela` ligado.
    /// O zoom é a própria `escala`.
    #[serde(default)]
    pub janela: Option<JanelaSalva>,
    /// O estilo do menu lateral que o usuário escolheu. `None` = nunca escolheu: vale o do app.
    #[serde(default)]
    pub estilo_menu: Option<EstiloMenu>,
    /// Grupos e itens do menu lateral que o usuário abriu (`true`) ou recolheu (`false`).
    #[serde(default)]
    pub menu_aberto: BTreeMap<String, bool>,
    /// O estilo das barras de rolagem que o app ou o usuário escolheu (`definir_rolagem` ou
    /// `Pedido::DefinirRolagem`). `None` = nunca escolhido (arquivo antigo, sem o campo): vale
    /// o `rolagem` da [`ConfigCasca`].
    #[serde(default)]
    pub rolagem: Option<EstiloDeRolagem>,
    /// Largura do menu lateral, em pontos lógicos, como o usuário a deixou ao arrastar a borda.
    /// `None` = nunca redimensionou: vale a padrão. O conteúdo nunca altera este valor.
    #[serde(default)]
    pub largura_menu: Option<f32>,
}

impl serde::Serialize for Preferencias {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        Preferencias::serialize(self, s)
    }
}

impl<'de> serde::Deserialize<'de> for Preferencias {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let mut p = Preferencias::deserialize(d)?;
        p.migrar();
        Ok(p)
    }
}

impl Preferencias {
    /// Leva preferências de um formato antigo ao atual. Idempotente.
    pub fn migrar(&mut self) {
        if self.formato < 2 && self.densidade == Densidade::Confortavel {
            // O "confortável" do 1.x tinha controles de 32 px: é o Padrão do 2.0.
            self.densidade = Densidade::Padrao;
        }
        self.formato = FORMATO_DAS_PREFERENCIAS;
    }
}

impl Default for Preferencias {
    /// Tema vazio (cai no primeiro do catálogo), Densidade e modo do Ribbon padrão, Escala 1.
    /// Serve para `Preferencias { campo, ..Default::default() }` em testes e migrações.
    fn default() -> Self {
        Self {
            formato: FORMATO_DAS_PREFERENCIAS,
            tema: String::new(),
            densidade: Densidade::default(),
            escala: 1.0,
            modo_ribbon: ModoRibbon::default(),
            paineis_visiveis: BTreeMap::new(),
            tela_cheia: false,
            modo_foco: false,
            ancora_notificacoes: Ancora::default(),
            expiracao_notificacoes_s: expiracao_padrao(),
            dock: None,
            ultima_rota: None,
            janela: None,
            estilo_menu: None,
            menu_aberto: BTreeMap::new(),
            rolagem: None,
            largura_menu: None,
        }
    }
}

fn expiracao_padrao() -> f32 {
    EXPIRACAO_PADRAO_S
}

/// Uma árvore que não deserializa não pode derrubar as outras preferências.
fn dock_tolerante<'de, D>(d: D) -> Result<Option<egui_tiles::Tree<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = <serde_json::Value as serde::Deserialize>::deserialize(d)?;
    Ok(serde_json::from_value(v).ok().flatten())
}

/// A árvore guardada só serve se tem exatamente os painéis do app, cada um uma vez.
pub(crate) fn dock_confere(arvore: &egui_tiles::Tree<String>, ids: &[String]) -> bool {
    let mut na_arvore: Vec<&String> = arvore
        .tiles
        .iter()
        .filter_map(|(_, t)| match t {
            egui_tiles::Tile::Pane(id) => Some(id),
            egui_tiles::Tile::Container(_) => None,
        })
        .collect();
    let mut esperados: Vec<&String> = ids.iter().collect();
    na_arvore.sort();
    esperados.sort();
    arvore.root().is_some() && na_arvore == esperados
}

/// Torna o painel a aba ativa da pilha dele (e das pilhas que o contêm).
pub(crate) fn ativar_painel(arvore: &mut egui_tiles::Tree<String>, id: &str) {
    arvore.make_active(|_, t| matches!(t, egui_tiles::Tile::Pane(p) if p == id));
}

/// Detecta o toque de Alt sozinho (aperta e solta sem outra tecla nem clique no meio).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct DetectorAlt {
    segurando: bool,
    sozinho: bool,
}

impl DetectorAlt {
    /// Um quadro: `alt` agora, se houve outra tecla ou clique. Devolve `true` no toque.
    pub(crate) fn quadro(&mut self, alt: bool, outra_entrada: bool) -> bool {
        let toque = match (self.segurando, alt) {
            (false, true) => {
                self.sozinho = !outra_entrada;
                false
            }
            (true, true) => {
                if outra_entrada {
                    self.sozinho = false;
                }
                false
            }
            (true, false) => self.sozinho && !outra_entrada,
            (false, false) => false,
        };
        self.segurando = alt;
        toque
    }
}

/// O estado da janela que não é do app.
#[derive(Debug)]
pub struct Estado {
    pub(crate) titulo: String,
    pub(crate) catalogo: Arc<CatalogoDeTemas>,
    pub(crate) tema: Arc<TemaAtivo>,
    pub(crate) tema_aplicado: bool,
    pub(crate) textos: Textos,
    pub(crate) icones: FamiliaDeIcones,
    pub(crate) fonte_interface: Option<Vec<u8>>,
    pub(crate) definicoes_de_fontes: Option<egui::FontDefinitions>,
    pub(crate) fontes_instaladas: bool,
    /// Passo do egui em que as fontes do app entraram (as do Design System vêm no passo seguinte,
    /// lendo as definições já aplicadas).
    pub(crate) passo_das_fontes: u64,
    /// O Tema para onde cai um id que o catálogo não tem (preferência de um tema removido):
    /// o `tema_inicial` da `ConfigCasca`, ou o padrão do Design System.
    pub(crate) tema_de_reserva: String,
    /// Família de fonte do Design System e traço de ícone em vigor (`None` = fontes do app).
    pub(crate) fontes_do_tema: Option<(Option<String>, crate::icones::TracoDeIcone)>,
    pub(crate) icone_janela: Option<egui::IconData>,
    pub(crate) id_app: Option<String>,
    pub ribbon: EstadoRibbon,
    pub keytips: KeyTips,
    pub paleta: EstadoPaleta,
    pub mapa_de_atalhos_aberto: bool,
    pub historico: Historico,
    pub flutuantes: Flutuantes,
    pub(crate) paineis_visiveis: HashMap<String, bool>,
    pub(crate) dock: Option<egui_tiles::Tree<String>>,
    pub(crate) assinatura_dock: Vec<String>,
    /// Painel a tornar aba ativa assim que o dock existir (pedido antes da árvore montada).
    pub(crate) painel_a_ativar: Option<String>,
    pub(crate) alt: DetectorAlt,
    pub secao_bastidores: Option<String>,
    /// A Ação com menu cujo menu está aberto.
    pub menu_aberto: Option<IdAcao>,
    /// Modo Foco (F10): só a barra de título e o centro (porte do `focus.rs` do Chess).
    pub modo_foco: bool,
    /// Tela cheia (F11).
    pub tela_cheia: bool,
    /// O painel do dock ou a região do app maximizada no centro (Esc restaura).
    pub(crate) maximizado: Option<String>,
    pub(crate) plataforma: Arc<dyn Plataforma>,
    /// Moldura, capacidades do host, menu de sistema e fluxo de fechamento.
    pub(crate) janela: crate::janela::JanelaDaCasca,
    pub(crate) tela_cheia_aplicada: bool,
    /// O estilo do menu lateral que o app definiu e o que o usuário escolheu por cima.
    pub(crate) estilo_menu_do_app: EstiloMenu,
    pub(crate) estilo_menu_escolhido: Option<EstiloMenu>,
    /// O estilo de rolagem escolhido em tempo de execução (ou lido das preferências).
    pub(crate) rolagem_escolhida: Option<EstiloDeRolagem>,
    /// Aberto/fechado e nível do menu lateral.
    pub menu: EstadoMenu,
    /// A largura do menu lateral que o usuário deixou (a que vai para as Preferências).
    pub(crate) largura_menu: Option<f32>,
    /// Largura a impor ao painel no próximo quadro (preferência recém-aplicada).
    pub(crate) largura_menu_pendente: Option<f32>,
    /// A largura que o painel do menu lateral teve no último quadro.
    pub(crate) largura_menu_vista: f32,
    /// As linhas do menu lateral desenhadas no último quadro.
    pub(crate) linhas_do_menu: Vec<crate::vista::LinhaDoMenu>,
    /// Pilhas, Leque e configuração das Notificações.
    pub notificacoes: Notificacoes,
    /// Larguras medidas dos grupos do Ribbon (modo simples), do quadro anterior.
    pub(crate) larguras_grupos: HashMap<String, f32>,
    /// Onde cada KeyTip é desenhado neste quadro.
    pub(crate) pontos_keytip: Vec<(String, egui::Rect)>,
    /// Erros de validação da lista de Ações ou das abas (mostrados na barra de status).
    pub erros: Vec<String>,
    pub(crate) ultimo_titulo: String,
    pub(crate) abas_do_quadro: Vec<String>,
    pub(crate) ultimas_preferencias: Option<Preferencias>,
    pub(crate) persistencia: Persistencia,
}

impl Estado {
    /// As letras dos KeyTips desenhados no último quadro (vazio com os KeyTips desligados).
    pub fn keytips_desenhados(&self) -> Vec<&str> {
        if !self.keytips.ativo() {
            return Vec::new();
        }
        self.pontos_keytip.iter().map(|(l, _)| l.as_str()).collect()
    }

    /// O estilo do menu lateral em vigor.
    pub fn estilo_menu(&self) -> EstiloMenu {
        self.estilo_menu_escolhido
            .unwrap_or(self.estilo_menu_do_app)
    }

    /// A largura (pontos lógicos) que o painel do menu lateral teve no último quadro.
    pub fn largura_do_menu(&self) -> f32 {
        self.largura_menu_vista
    }

    /// As linhas do menu lateral desenhadas no último quadro (rótulo, chave e retângulo).
    pub fn linhas_do_menu(&self) -> &[crate::vista::LinhaDoMenu] {
        &self.linhas_do_menu
    }

    /// Os ids das abas do app visíveis no último quadro (normais e contextuais).
    pub fn abas_visiveis(&self) -> &[String] {
        &self.abas_do_quadro
    }
}

/// Lista e abas do quadro, já com as Ações da casca.
#[derive(Debug)]
pub(crate) struct Quadro {
    pub acoes: ListaDeAcoes,
    pub abas: Vec<ribbon::Aba>,
    pub guias: Vec<ribbon::Guia>,
    pub acesso_rapido: Vec<IdAcao>,
}

/// A casca hospedando um app. Implementa `eframe::App`; nos testes, chame [`Casca::desenhar`]
/// dentro de `egui::Context::run_ui`.
#[derive(Debug)]
pub struct Casca<A: AppCasca> {
    pub app: A,
    pub estado: Estado,
}

impl<A: AppCasca> Casca<A> {
    pub fn nova(app: A, config: ConfigCasca) -> Result<Self, ErroTokens> {
        // Bancada 2.0: o catálogo nasce do Design System. Tokens do app (1.x) entram em modo de
        // compatibilidade, somando os temas dele aos dez do Design System.
        let catalogo = Arc::new(if config.tokens_json.trim().is_empty() {
            CatalogoDeTemas::design_system()
        } else {
            CatalogoDeTemas::com_design_system(CatalogoDeTemas::ler(
                &config.tokens_json,
                &config.temas_json,
            )?)
        });
        let tema_inicial = if config.tema_inicial.is_empty() {
            crate::tema::ds::TEMA_PADRAO
        } else {
            config.tema_inicial.as_str()
        };
        let tema = Arc::new(
            TemaAtivo::novo(&catalogo, tema_inicial, config.densidade, config.escala)?
                .com_rolagem(config.rolagem),
        );
        let tema_de_reserva = tema.tema.id.clone();
        let historico = Historico::novo(app.rota_inicial());
        let mut persistencia = Persistencia::nova();
        persistencia.arquivo = config.arquivo_de_preferencias.clone();
        persistencia.restaurar_rota = config.restaurar_rota;
        persistencia.lembrar_janela = config.lembrar_janela;
        persistencia.acompanhar_zoom = config.acompanhar_zoom;
        let paineis_visiveis = app
            .paineis()
            .into_iter()
            .map(|p| (p.id, p.visivel_por_padrao))
            .collect();
        let mut casca = Self {
            app,
            estado: Estado {
                titulo: config.titulo,
                catalogo,
                tema,
                tema_aplicado: false,
                textos: config.textos.com_idioma(config.idioma),
                icones: config.icones.com_base(),
                fonte_interface: config.fonte_interface,
                definicoes_de_fontes: config.definicoes_de_fontes,
                fontes_instaladas: false,
                passo_das_fontes: 0,
                tema_de_reserva,
                fontes_do_tema: None,
                icone_janela: config.icone_janela,
                id_app: config.id_app,
                ribbon: EstadoRibbon::default(),
                keytips: KeyTips::default(),
                paleta: EstadoPaleta::default(),
                mapa_de_atalhos_aberto: false,
                historico,
                flutuantes: Flutuantes::default(),
                paineis_visiveis,
                dock: None,
                assinatura_dock: Vec::new(),
                painel_a_ativar: None,
                alt: DetectorAlt::default(),
                secao_bastidores: None,
                menu_aberto: None,
                modo_foco: false,
                tela_cheia: false,
                maximizado: None,
                plataforma: config.plataforma,
                janela: crate::janela::JanelaDaCasca::nova(config.moldura),
                tela_cheia_aplicada: false,
                estilo_menu_do_app: config.estilo_menu,
                estilo_menu_escolhido: None,
                rolagem_escolhida: None,
                menu: EstadoMenu::default(),
                largura_menu: None,
                largura_menu_pendente: None,
                largura_menu_vista: 0.0,
                linhas_do_menu: Vec::new(),
                notificacoes: Notificacoes::default(),
                larguras_grupos: HashMap::new(),
                pontos_keytip: Vec::new(),
                erros: Vec::new(),
                ultimo_titulo: String::new(),
                abas_do_quadro: Vec::new(),
                ultimas_preferencias: None,
                persistencia,
            },
        };
        if let Some(lidas) = casca
            .estado
            .persistencia
            .arquivo
            .as_deref()
            .and_then(persistencia::ler_arquivo)
        {
            casca.aplicar_preferencias(&lidas);
            casca.estado.persistencia.gravado = Some(casca.preferencias());
        }
        Ok(casca)
    }

    /// Abre a janela com eframe e roda até fechar. Só no desktop; no web use `executar_web`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn executar(self) -> eframe::Result
    where
        A: 'static,
    {
        let titulo = self.estado.titulo.clone();
        let mut viewport = egui::ViewportBuilder::default()
            .with_title(titulo.clone())
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([720.0, 480.0]);
        if self.estado.janela.moldura == crate::janela::Moldura::Propria {
            // Barra de título própria: sem decoração do sistema e sem transparência.
            viewport = viewport.with_decorations(false).with_transparent(false);
        }
        if let Some(janela) = self.estado.persistencia.janela.assentado() {
            viewport = janela.aplicar(viewport);
        }
        if let Some(icone) = self.estado.icone_janela.clone() {
            viewport = viewport.with_icon(icone);
        }
        if let Some(id) = self.estado.id_app.clone() {
            viewport = viewport.with_app_id(id);
        }
        let opcoes = eframe::NativeOptions {
            viewport,
            ..Default::default()
        };
        eframe::run_native(&titulo, opcoes, Box::new(move |_cc| Ok(Box::new(self))))
    }

    /// A Plataforma em uso (área de transferência e diálogos de arquivo).
    pub fn plataforma(&self) -> &Arc<dyn Plataforma> {
        &self.estado.plataforma
    }

    /// Troca a Plataforma depois de criada a casca (valem a partir do próximo quadro).
    pub fn usar_plataforma(&mut self, plataforma: Arc<dyn Plataforma>) {
        self.estado.plataforma = plataforma;
    }

    /// Roda a casca num `<canvas>` da página (só no `wasm32-unknown-unknown`). Devolve o
    /// `WebRunner`, que o app guarda se quiser `destroy()`. Chame de uma tarefa async, por
    /// exemplo com `wasm_bindgen_futures::spawn_local`:
    ///
    /// ```ignore
    /// wasm_bindgen_futures::spawn_local(async {
    ///     let casca = Casca::nova(MeuApp::novo(), MeuApp::config()).expect("temas");
    ///     if let Err(e) = casca.executar_web("canvas-do-app").await {
    ///         web_sys::console::error_1(&e);
    ///     }
    /// });
    /// ```
    ///
    /// Sem janelas do sistema no web: os painéis flutuantes e o Monitor das Notificações ficam
    /// dentro do canvas. Preferências: `arquivo_de_preferencias` vira uma chave do
    /// `localStorage`; `PlataformaWeb` é a Plataforma padrão.
    #[cfg(target_arch = "wasm32")]
    pub async fn executar_web(
        self,
        id_do_canvas: &str,
    ) -> Result<eframe::WebRunner, eframe::wasm_bindgen::JsValue>
    where
        A: 'static,
    {
        use eframe::wasm_bindgen::{JsCast as _, JsValue};
        let canvas = web_sys::window()
            .and_then(|w| w.document())
            .and_then(|d| d.get_element_by_id(id_do_canvas))
            .ok_or_else(|| JsValue::from_str(&format!("canvas #{id_do_canvas} não encontrado")))?
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .map_err(|_| JsValue::from_str(&format!("#{id_do_canvas} não é um <canvas>")))?;
        let runner = eframe::WebRunner::new();
        runner
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(move |_cc| Ok(Box::new(self))),
            )
            .await?;
        Ok(runner)
    }

    /// O painel do dock ou a região do app maximizada, se há.
    pub fn maximizado(&self) -> Option<&str> {
        self.estado.maximizado.as_deref()
    }

    /// Maximiza um painel do dock ou uma região do app (o mesmo que [`Pedido::Maximizar`]).
    pub fn maximizar(&mut self, id: impl Into<String>) {
        self.estado.maximizado = Some(id.into());
    }

    /// Desfaz o maximizado.
    pub fn restaurar(&mut self) {
        self.estado.maximizado = None;
    }

    /// Liga os KeyTips no nível das abas, como o toque de Alt.
    pub fn mostrar_keytips(&mut self) {
        if !self.estado.keytips.ativo() {
            self.estado.keytips.tratar(
                ribbon::EntradaKeyTip::ToqueAlt,
                &[],
                &[],
                &[],
                &ListaDeAcoes::default(),
            );
        }
    }

    pub fn tema(&self) -> &Arc<TemaAtivo> {
        &self.estado.tema
    }

    pub fn textos(&self) -> &Textos {
        &self.estado.textos
    }

    pub fn painel_visivel(&self, id: &str) -> bool {
        self.estado
            .paineis_visiveis
            .get(id)
            .copied()
            .unwrap_or(false)
    }

    /// As Ações da casca, com o estado atual.
    pub(crate) fn acoes_da_casca(&self) -> Vec<Acao> {
        let t = &self.estado.textos;
        let e = &self.estado;
        let modo = e.ribbon.modo;
        let mut acoes = vec![
            Acao::nova(ids::VOLTAR, t.t("casca-voltar"))
                .icone("voltar")
                .dica(t.t("casca-voltar-dica"))
                .atalho(Atalho::alt(Key::ArrowLeft))
                .habilitada_se(e.historico.pode_voltar(), t.t("casca-voltar-dica")),
            Acao::nova(ids::AVANCAR, t.t("casca-avancar"))
                .icone("avancar")
                .dica(t.t("casca-avancar-dica"))
                .atalho(Atalho::alt(Key::ArrowRight))
                .habilitada_se(e.historico.pode_avancar(), t.t("casca-avancar-dica")),
            Acao::nova(ids::PALETA, t.t("casca-paleta"))
                .icone("paleta")
                .dica(t.t("casca-paleta-dica"))
                .atalho(Atalho::ctrl(Key::K))
                .fora_da_paleta(),
            Acao::nova(ids::MAPA_DE_ATALHOS, t.t("casca-mapa-atalhos"))
                .icone("atalhos")
                .dica(t.t("casca-mapa-atalhos-dica"))
                .atalho(Atalho::ctrl(Key::Slash)),
            Acao::nova(ids::RIBBON_RECOLHER, t.t("casca-ribbon-recolher"))
                .icone(if modo == ModoRibbon::Recolhido {
                    "expandir"
                } else {
                    "recolher"
                })
                .dica(t.t("casca-ribbon-recolher-dica"))
                .atalho(Atalho::ctrl(Key::F1))
                .alternancia(modo == ModoRibbon::Recolhido),
            Acao::nova(ids::RIBBON_CLASSICO, t.t("casca-ribbon-classico"))
                .icone("ribbon-classico")
                .dica(t.t("casca-ribbon-classico-dica"))
                .alternancia(modo == ModoRibbon::Classico),
            Acao::nova(ids::RIBBON_SIMPLES, t.t("casca-ribbon-simples"))
                .icone("ribbon-simples")
                .dica(t.t("casca-ribbon-simples-dica"))
                .alternancia(modo == ModoRibbon::Simples),
            Acao::nova(ids::TELA_CHEIA, t.t("casca-tela-cheia"))
                .icone("tela-cheia")
                .dica(t.t("casca-tela-cheia-dica"))
                .atalho(Atalho::tecla(Key::F11))
                .alternancia(e.tela_cheia),
            Acao::nova(ids::MODO_FOCO, t.t("casca-modo-foco"))
                .icone("foco")
                .dica(t.t("casca-modo-foco-dica"))
                .atalho(Atalho::tecla(Key::F10))
                .alternancia(e.modo_foco),
            Acao::nova(ids::DENSIDADE_COMPACTA, t.t("casca-densidade-compacta"))
                .icone("densidade")
                .dica(t.t("casca-densidade-compacta-dica"))
                .alternancia(e.tema.densidade == Densidade::Compacta),
            Acao::nova(ids::MENU_PLANO, t.t("casca-menu-plano"))
                .icone("menu-plano")
                .dica(t.t("casca-menu-plano-dica"))
                .alternancia(e.estilo_menu() == EstiloMenu::Plano),
            Acao::nova(ids::MENU_ACORDEAO, t.t("casca-menu-acordeao"))
                .icone("menu-acordeao")
                .dica(t.t("casca-menu-acordeao-dica"))
                .alternancia(e.estilo_menu() == EstiloMenu::Acordeao),
            Acao::nova(ids::MENU_SUBMENUS, t.t("casca-menu-submenus"))
                .icone("menu-submenus")
                .dica(t.t("casca-menu-submenus-dica"))
                .alternancia(e.estilo_menu() == EstiloMenu::Submenus),
            Acao::nova(ids::NOTIFICACOES_JANELA, t.t("casca-notificacoes-janela"))
                .dica(t.t("casca-notificacoes-janela-dica"))
                .alternancia(e.notificacoes.ancora() == Ancora::Janela),
            Acao::nova(ids::NOTIFICACOES_MONITOR, t.t("casca-notificacoes-monitor"))
                .dica(t.t("casca-notificacoes-monitor-dica"))
                .alternancia(e.notificacoes.ancora() == Ancora::Monitor),
        ];
        let opcoes: Vec<String> = EXPIRACOES_S.iter().map(|s| ids::expiracao(*s)).collect();
        let refs: Vec<&str> = opcoes.iter().map(String::as_str).collect();
        acoes.push(
            Acao::nova(
                ids::NOTIFICACOES_EXPIRACAO,
                t.t("casca-notificacoes-expiracao"),
            )
            .dica(t.t("casca-notificacoes-expiracao-dica"))
            .menu(&refs),
        );
        for s in EXPIRACOES_S {
            let rotulo = t.t_com("casca-notificacoes-segundos", &[("n", &s.to_string())]);
            let atual = (e.notificacoes.expiracao_s() - s as f32).abs() < 0.01;
            acoes.push(Acao::nova(ids::expiracao(s), rotulo).alternancia(atual));
        }
        for p in self.app.paineis() {
            let visivel = self.painel_visivel(&p.id);
            acoes.push(
                Acao::nova(ids::painel(&p.id), p.titulo.clone())
                    .icone(p.icone.clone())
                    .dica(t.t_com("casca-painel-dica", &[("nome", &p.titulo)]))
                    .alternancia(visivel),
            );
        }
        acoes.extend(crate::comandos_comuns::acoes_comuns(
            &self.app.estado_edicao(),
            self.app.pode_inserir_simbolo(),
            t,
        ));
        acoes
    }

    /// Monta a lista única do quadro (app + casca) e as abas. Erro de validação não derruba a
    /// janela: a Ação repetida sai, o atalho em conflito é retirado da segunda, e o erro vai
    /// para a barra de status.
    pub(crate) fn montar_quadro(&mut self) -> Quadro {
        let mut todas = self.app.acoes();
        // As Ações comuns (`editar.*`, `inserir.simbolo`) que o app já declara valem no lugar das
        // da casca.
        let do_app: std::collections::HashSet<String> =
            todas.iter().map(|a| a.id.clone()).collect();
        todas.extend(
            self.acoes_da_casca()
                .into_iter()
                .filter(|a| !(crate::comandos_comuns::e_comum(&a.id) && do_app.contains(&a.id))),
        );
        let mut erros = Vec::new();
        let acoes = loop {
            match ListaDeAcoes::nova(todas.clone()) {
                Ok(lista) => break lista,
                Err(erro) => {
                    // Um atalho que as Ações comuns da casca perdem para o app não é erro.
                    let silencioso = matches!(&erro, ErroAcoes::AtalhoEmConflito { primeira, segunda, .. }
                        if (crate::comandos_comuns::e_comum(primeira) || crate::comandos_comuns::e_comum(segunda))
                            && !(primeira.starts_with("casca.") || segunda.starts_with("casca.")));
                    if !silencioso {
                        erros.push(erro.to_string());
                    }
                    match erro {
                        ErroAcoes::IdVazio => todas.retain(|a| !a.id.is_empty()),
                        ErroAcoes::IdRepetido(id) => {
                            if let Some(pos) = todas.iter().rposition(|a| a.id == id) {
                                todas.remove(pos);
                            }
                        }
                        ErroAcoes::AtalhoEmConflito {
                            primeira, segunda, ..
                        } => {
                            // O atalho da casca vence; entre duas do app, fica com a primeira.
                            let comum = crate::comandos_comuns::e_comum;
                            let perde = if comum(&segunda) {
                                segunda
                            } else if comum(&primeira) || segunda.starts_with("casca.") {
                                primeira
                            } else {
                                segunda
                            };
                            for a in todas.iter_mut().filter(|a| a.id == perde) {
                                a.atalho = None;
                            }
                        }
                    }
                }
            }
        };
        erros.extend(crate::navegacao::validar(&self.app.navegacao()));
        let paineis: Vec<String> = self.app.paineis().into_iter().map(|p| p.id).collect();
        let abas = ribbon::montar_abas(self.app.abas(), &self.estado.textos, &paineis);
        if let Err(erro) = ribbon::validar_abas(&abas, &acoes) {
            erros.push(erro.to_string());
        }
        // Arquivo, Início, Inserir e Exibir existem sempre (§7.6).
        let guias = ribbon::guias_visiveis(&abas, true);
        self.estado.ribbon.normalizar(&guias);
        let do_app: Vec<IdAcao> = self.app.acesso_rapido();
        // Desfazer e Refazer entram na Barra de Acesso Rápido quando o editor os oferece.
        let historico = [
            crate::comandos_comuns::DESFAZER,
            crate::comandos_comuns::REFAZER,
        ]
        .into_iter()
        .filter(|id| acoes.esta_habilitada(id) && !do_app.iter().any(|a| a == id))
        .map(str::to_owned)
        .collect::<Vec<_>>();
        let acesso_rapido = historico
            .into_iter()
            .chain(do_app)
            .filter(|id| acoes.get(id).is_some())
            .collect();
        self.estado.erros = erros;
        self.estado.abas_do_quadro = guias
            .iter()
            .filter_map(|g| match g {
                ribbon::Guia::Aba(id) => Some(id.clone()),
                ribbon::Guia::Arquivo => None,
            })
            .collect();
        Quadro {
            acoes,
            abas,
            guias,
            acesso_rapido,
        }
    }

    /// Executa uma Ação pela lista do quadro: desabilitada não roda; `casca.*` a casca trata.
    pub(crate) fn executar_acao(&mut self, ctx: &egui::Context, quadro: &Quadro, id: &str) {
        if !quadro.acoes.esta_habilitada(id) {
            return;
        }
        if quadro.acoes.get(id).is_some_and(|a| !a.menu.is_empty()) {
            // Ação com menu: abre (ou fecha) o menu; o app recebe só a Ação escolhida nele.
            let ja_aberto = self.estado.menu_aberto.as_deref() == Some(id);
            self.estado.menu_aberto = (!ja_aberto).then(|| id.to_owned());
            return;
        }
        self.estado.menu_aberto = None;
        self.estado.ribbon.apos_executar();
        if id.starts_with("casca.") {
            self.tratar_acao_da_casca(ctx, id);
        } else if id == crate::comandos_comuns::INSERIR_SIMBOLO {
            self.app.ao_inserir_simbolo(ctx);
        } else {
            self.app.ao_executar(ctx, id);
        }
    }

    fn tratar_acao_da_casca(&mut self, ctx: &egui::Context, id: &str) {
        let e = &mut self.estado;
        match id {
            ids::VOLTAR => pedidos::pedir(ctx, Pedido::Voltar(Local::Centro)),
            ids::AVANCAR => pedidos::pedir(ctx, Pedido::Avancar(Local::Centro)),
            ids::PALETA => e.paleta.alternar(),
            ids::MAPA_DE_ATALHOS => e.mapa_de_atalhos_aberto = !e.mapa_de_atalhos_aberto,
            ids::RIBBON_RECOLHER => e.ribbon.alternar_recolhido(),
            ids::TELA_CHEIA => e.tela_cheia = !e.tela_cheia,
            ids::MODO_FOCO => e.modo_foco = !e.modo_foco,
            ids::RIBBON_CLASSICO => e.ribbon.definir_modo(ModoRibbon::Classico),
            ids::RIBBON_SIMPLES => e.ribbon.definir_modo(ModoRibbon::Simples),
            ids::MENU_PLANO => self.definir_estilo_menu(EstiloMenu::Plano),
            ids::MENU_ACORDEAO => self.definir_estilo_menu(EstiloMenu::Acordeao),
            ids::MENU_SUBMENUS => self.definir_estilo_menu(EstiloMenu::Submenus),
            ids::DENSIDADE_COMPACTA => {
                let nova = match e.tema.densidade {
                    Densidade::Compacta => Densidade::Padrao,
                    Densidade::Padrao | Densidade::Confortavel => Densidade::Compacta,
                };
                pedidos::pedir(ctx, Pedido::Densidade(nova));
            }
            ids::NOTIFICACOES_JANELA => e.notificacoes.definir_ancora(Ancora::Janela),
            ids::NOTIFICACOES_MONITOR => e.notificacoes.definir_ancora(Ancora::Monitor),
            outro => {
                if let Some(segundos) = outro.strip_prefix(ids::PREFIXO_EXPIRACAO) {
                    if let Ok(s) = segundos.parse::<f32>() {
                        e.notificacoes.definir_expiracao(s);
                    }
                } else if let Some(painel) = outro.strip_prefix(ids::PREFIXO_PAINEL) {
                    let v = e.paineis_visiveis.entry(painel.to_owned()).or_insert(false);
                    *v = !*v;
                }
            }
        }
    }

    /// As preferências atuais da janela.
    pub fn preferencias(&self) -> Preferencias {
        let t = &self.estado.tema;
        // Recolhido também é preferência (o Office lembra).
        let modo = self.estado.ribbon.modo;
        Preferencias {
            formato: FORMATO_DAS_PREFERENCIAS,
            tema: t.tema.id.clone(),
            densidade: t.densidade,
            escala: t.escala,
            modo_ribbon: modo,
            paineis_visiveis: self
                .estado
                .paineis_visiveis
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect(),
            tela_cheia: self.estado.tela_cheia,
            modo_foco: self.estado.modo_foco,
            ancora_notificacoes: self.estado.notificacoes.ancora(),
            expiracao_notificacoes_s: self.estado.notificacoes.expiracao_s(),
            dock: self.estado.dock.clone(),
            ultima_rota: self
                .estado
                .persistencia
                .restaurar_rota
                .then(|| self.estado.historico.atual().como_texto().to_owned()),
            janela: self
                .estado
                .persistencia
                .lembrar_janela
                .then(|| self.estado.persistencia.janela.assentado().copied())
                .flatten(),
            estilo_menu: self.estado.estilo_menu_escolhido,
            menu_aberto: self.estado.menu.abertos().clone(),
            rolagem: self.estado.rolagem_escolhida,
            largura_menu: self.estado.largura_menu,
        }
    }

    /// Troca o estilo do menu lateral (a escolha do usuário vale por cima do padrão do app).
    pub fn definir_estilo_menu(&mut self, estilo: EstiloMenu) {
        self.estado.estilo_menu_escolhido = Some(estilo);
        self.estado.menu.esquecer_sincronia();
    }

    /// Aplica preferências gravadas. Tema desconhecido cai no primeiro do catálogo; painel que
    /// o app não tem mais é ignorado.
    pub fn aplicar_preferencias(&mut self, p: &Preferencias) {
        self.definir_aparencia(Some(&p.tema), Some(p.densidade), Some(p.escala));
        self.estado.ribbon.definir_modo(p.modo_ribbon);
        self.estado.tela_cheia = p.tela_cheia;
        self.estado.modo_foco = p.modo_foco;
        self.estado.estilo_menu_escolhido = p.estilo_menu;
        self.estado.menu = EstadoMenu::de_preferencias(&p.menu_aberto);
        if let Some(r) = p.rolagem {
            self.definir_rolagem(r);
        }
        self.estado.largura_menu = p
            .largura_menu
            .filter(|l| l.is_finite())
            .map(crate::vista::limitar_largura_do_menu);
        self.estado.largura_menu_pendente = Some(
            self.estado
                .largura_menu
                .unwrap_or(crate::vista::LARGURA_PADRAO_DO_MENU),
        );
        self.estado
            .notificacoes
            .definir_ancora(p.ancora_notificacoes);
        self.estado
            .notificacoes
            .definir_expiracao(p.expiracao_notificacoes_s);
        let paineis = self.app.paineis();
        let conhecidos: Vec<String> = paineis.iter().map(|x| x.id.clone()).collect();
        for (id, visivel) in &p.paineis_visiveis {
            if conhecidos.contains(id) {
                self.estado.paineis_visiveis.insert(id.clone(), *visivel);
            }
        }
        if let Some(arvore) = p.dock.as_ref().filter(|a| dock_confere(a, &conhecidos)) {
            self.estado.dock = Some(arvore.clone());
            self.estado.assinatura_dock = conhecidos;
            for x in &paineis {
                self.estado
                    .paineis_visiveis
                    .entry(x.id.clone())
                    .or_insert(x.visivel_por_padrao);
            }
        }
        self.restaurar_rota_e_janela(p);
        self.estado.ultimas_preferencias = Some(self.preferencias());
    }

    /// A parte opt-in de `aplicar_preferencias`: a última rota (aberta no primeiro quadro, com
    /// `ao_abrir_rota`) e a janela (vale para quem ainda vai chamar `executar`).
    fn restaurar_rota_e_janela(&mut self, p: &Preferencias) {
        let persistencia = &mut self.estado.persistencia;
        if persistencia.restaurar_rota {
            persistencia.rota_a_restaurar = p
                .ultima_rota
                .as_deref()
                .filter(|t| !t.is_empty())
                .map(Rota::nova)
                .filter(|r| self.app.pode_restaurar_rota(r));
        }
        let persistencia = &mut self.estado.persistencia;
        if persistencia.lembrar_janela {
            persistencia.janela =
                persistencia::Assentamento::com(p.janela.filter(JanelaSalva::valida));
        }
    }

    /// Troca o KWin que a casca consulta (os testes usam um falso para não tocar o sistema).
    pub fn usar_kwin(&mut self, kwin: Box<dyn crate::notificacoes::kwin::Kwin>) {
        self.estado.notificacoes.kwin = kwin;
    }

    /// Mostra o painel do dock e o torna a aba ativa da pilha dele.
    pub fn mostrar_painel(&mut self, id: &str) {
        self.estado.paineis_visiveis.insert(id.to_owned(), true);
        match self.estado.dock.as_mut() {
            Some(arvore) => ativar_painel(arvore, id),
            None => self.estado.painel_a_ativar = Some(id.to_owned()),
        }
    }

    /// Troca o idioma dos textos da casca em tempo de execução (o mesmo que
    /// [`Pedido::DefinirIdioma`]). Refaz os [`Textos`] no idioma novo mantendo os recursos que o
    /// app acrescentou com [`Textos::acrescentar`]; os rótulos das Ações comuns e os textos fixos
    /// dos componentes saem no idioma novo a partir do próximo quadro. Sem efeito se já é o
    /// idioma em uso. O app que monta os próprios rótulos com [`Casca::textos`] os relê a cada
    /// quadro.
    pub fn definir_idioma(&mut self, idioma: Idioma) {
        if self.estado.textos.idioma() == idioma {
            return;
        }
        let atuais = std::mem::take(&mut self.estado.textos);
        self.estado.textos = atuais.com_idioma(idioma);
    }

    /// Troca o estilo das barras de rolagem em tempo de execução (o mesmo que
    /// [`Pedido::DefinirRolagem`]); vale a partir do próximo quadro.
    pub fn definir_rolagem(&mut self, rolagem: EstiloDeRolagem) {
        self.estado.rolagem_escolhida = Some(rolagem);
        if self.estado.tema.rolagem == rolagem {
            return;
        }
        let novo = (*self.estado.tema).clone().com_rolagem(rolagem);
        self.estado.tema = Arc::new(novo);
        self.estado.tema_aplicado = false;
    }

    /// Troca o Tema, a Densidade ou a Escala (o que vier `Some`).
    pub fn definir_aparencia(
        &mut self,
        tema: Option<&str>,
        densidade: Option<Densidade>,
        escala: Option<f32>,
    ) {
        let atual = &self.estado.tema;
        let mut tema_id = tema.unwrap_or(&atual.tema.id).to_owned();
        if self.estado.catalogo.tema(&tema_id).is_none() {
            // Tema gravado que não existe mais: vale o `tema_inicial` do app, não o primeiro do
            // catálogo.
            tema_id = self.estado.tema_de_reserva.clone();
        }
        let densidade = densidade.unwrap_or(atual.densidade);
        let escala = escala.unwrap_or(atual.escala).clamp(0.5, 3.0);
        let rolagem = atual.rolagem;
        if let Ok(novo) = TemaAtivo::novo(&self.estado.catalogo, &tema_id, densidade, escala) {
            self.estado.tema = Arc::new(novo.com_rolagem(rolagem));
            self.estado.tema_aplicado = false;
        }
    }

    /// Atende os pedidos da fila.
    pub(crate) fn atender_pedidos(&mut self, ctx: &egui::Context, quadro: &Quadro) {
        // Um pedido pode gerar outro (Ação da casca que pede Voltar): até esvaziar, com limite.
        for _ in 0..4 {
            let fila = pedidos::drenar(ctx);
            if fila.is_empty() {
                break;
            }
            for pedido in fila {
                self.atender(ctx, quadro, pedido);
            }
        }
    }

    fn atender(&mut self, ctx: &egui::Context, quadro: &Quadro, pedido: Pedido) {
        match pedido {
            Pedido::Abrir { rota, local } => self.abrir(ctx, rota, local),
            Pedido::AbrirFlutuante(rota) => {
                let id = self.estado.flutuantes.abrir(rota.clone());
                self.app.ao_abrir_rota(ctx, &rota, Local::Flutuante(id));
            }
            Pedido::Voltar(local) => self.mover_no_historico(ctx, local, true),
            Pedido::Avancar(local) => self.mover_no_historico(ctx, local, false),
            Pedido::Executar(id) => self.executar_acao(ctx, quadro, &id),
            Pedido::AbrirMenu(id) => {
                if quadro.acoes.get(&id).is_some_and(|a| a.esta_habilitada()) {
                    let ja_aberto = self.estado.menu_aberto.as_deref() == Some(id.as_str());
                    self.estado.menu_aberto = (!ja_aberto).then_some(id);
                }
            }
            Pedido::Tema(id) => self.definir_aparencia(Some(&id), None, None),
            Pedido::Densidade(d) => self.definir_aparencia(None, Some(d), None),
            Pedido::Escala(e) => self.definir_aparencia(None, None, Some(e)),
            Pedido::DefinirIdioma(i) => self.definir_idioma(i),
            Pedido::DefinirRolagem(r) => self.definir_rolagem(r),
            Pedido::AbrirPaleta => self.estado.paleta.abrir(),
            Pedido::Maximizar(id) => self.maximizar(id),
            Pedido::Restaurar => self.restaurar(),
            Pedido::FecharBastidores => self.estado.ribbon.bastidores_abertos = false,
            Pedido::MostrarPainel(id) => self.mostrar_painel(&id),
            Pedido::AbrirAba(id) => self.estado.ribbon.abrir_aba(&id),
            Pedido::AbrirGrupoRecolhido { aba, grupo } => {
                self.estado.ribbon.pedir_grupo_recolhido(&aba, &grupo)
            }
        }
    }

    /// Abre a rota no lugar pedido. Um painel flutuante que já fechou vira o centro.
    pub fn abrir(&mut self, ctx: &egui::Context, rota: Rota, local: Local) {
        let local = match local {
            Local::Flutuante(id) => match self.estado.flutuantes.get_mut(id) {
                Some(p) => {
                    p.historico.navegar(rota.clone());
                    Local::Flutuante(id)
                }
                None => {
                    self.estado.historico.navegar(rota.clone());
                    Local::Centro
                }
            },
            Local::Centro => {
                self.estado.historico.navegar(rota.clone());
                self.estado.ribbon.bastidores_abertos = false;
                Local::Centro
            }
        };
        self.app.ao_abrir_rota(ctx, &rota, local);
    }

    fn mover_no_historico(&mut self, ctx: &egui::Context, local: Local, voltar: bool) {
        let historico = match local {
            Local::Centro => Some(&mut self.estado.historico),
            Local::Flutuante(id) => self.estado.flutuantes.get_mut(id).map(|p| &mut p.historico),
        };
        let Some(h) = historico else {
            return;
        };
        let mudou = if voltar { h.voltar() } else { h.avancar() };
        if mudou {
            let rota = h.atual().clone();
            self.app.ao_abrir_rota(ctx, &rota, local);
        }
    }

    /// Teclado e mouse globais: Alt (KeyTips), botões laterais do mouse e atalhos.
    pub(crate) fn tratar_entrada(&mut self, ctx: &egui::Context, quadro: &Quadro) {
        // O Escape é da camada superior (dica, vista Arquivo…) antes de qualquer outro tratamento.
        crate::overlays::tratar_escape(ctx);
        if crate::overlays::consumir_fechamento(ctx, crate::vista::arquivo::id_do_overlay()) {
            self.estado.ribbon.bastidores_abertos = false;
        }
        // Botões laterais do mouse: Voltar e Avançar no centro.
        let (voltar, avancar) = ctx.input(|i| {
            (
                i.pointer.button_pressed(PointerButton::Extra1),
                i.pointer.button_pressed(PointerButton::Extra2),
            )
        });
        if voltar {
            pedidos::pedir(ctx, Pedido::Voltar(Local::Centro));
        }
        if avancar {
            pedidos::pedir(ctx, Pedido::Avancar(Local::Centro));
        }

        // Toque de Alt.
        let (alt, outra) = ctx.input(|i| {
            let outra = i.events.iter().any(|e| {
                matches!(
                    e,
                    egui::Event::Key { pressed: true, .. }
                        | egui::Event::PointerButton { pressed: true, .. }
                )
            });
            (i.modifiers.alt, outra)
        });
        let modal_aberto = self.estado.paleta.aberta || self.estado.mapa_de_atalhos_aberto;
        if self.estado.alt.quadro(alt, outra) && !modal_aberto {
            let r = self.estado.keytips.tratar(
                ribbon::EntradaKeyTip::ToqueAlt,
                &quadro.abas,
                &quadro.guias,
                &quadro.acesso_rapido,
                &quadro.acoes,
            );
            self.aplicar_keytip(ctx, quadro, r);
        }

        // KeyTips ativos: as letras são deles.
        if self.estado.keytips.ativo() {
            let teclas: Vec<Key> = ctx.input_mut(|i| {
                let mut teclas = Vec::new();
                i.events.retain(|e| match e {
                    egui::Event::Key {
                        key, pressed: true, ..
                    } if letra_de(*key).is_some() || *key == Key::Escape => {
                        teclas.push(*key);
                        false
                    }
                    egui::Event::Text(_) => false,
                    _ => true,
                });
                teclas
            });
            for tecla in teclas {
                let entrada = match tecla {
                    Key::Escape => ribbon::EntradaKeyTip::Esc,
                    outra => match letra_de(outra) {
                        Some(c) => ribbon::EntradaKeyTip::Letra(c),
                        None => continue,
                    },
                };
                let r = self.estado.keytips.tratar(
                    entrada,
                    &quadro.abas,
                    &quadro.guias,
                    &quadro.acesso_rapido,
                    &quadro.acoes,
                );
                self.aplicar_keytip(ctx, quadro, r);
            }
            // Clique em qualquer lugar fecha os KeyTips.
            if ctx.input(|i| i.pointer.any_pressed()) {
                self.estado.keytips.fechar();
            }
            return;
        }

        // Alt+letra direto (Office): abre os KeyTips já na aba daquela letra, se nenhuma Ação
        // usar esse atalho.
        if !modal_aberto {
            let letras: Vec<char> = ctx.input_mut(|i| {
                let mut letras = Vec::new();
                i.events.retain(|e| match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } if *modifiers == egui::Modifiers::ALT
                        && quadro.acoes.por_atalho(*key, *modifiers).is_none() =>
                    {
                        match letra_de(*key) {
                            Some(c) => {
                                letras.push(c);
                                false
                            }
                            None => true,
                        }
                    }
                    _ => true,
                });
                letras
            });
            for c in letras {
                for entrada in [
                    ribbon::EntradaKeyTip::ToqueAlt,
                    ribbon::EntradaKeyTip::Letra(c),
                ] {
                    if entrada == ribbon::EntradaKeyTip::ToqueAlt && self.estado.keytips.ativo() {
                        continue;
                    }
                    let r = self.estado.keytips.tratar(
                        entrada,
                        &quadro.abas,
                        &quadro.guias,
                        &quadro.acesso_rapido,
                        &quadro.acoes,
                    );
                    self.aplicar_keytip(ctx, quadro, r);
                }
            }
        }

        // Esc fecha os bastidores.
        if self.estado.ribbon.bastidores_abertos
            && !modal_aberto
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
        {
            self.estado.ribbon.bastidores_abertos = false;
        }

        // Esc restaura o maximizado, se nada mais aberto quer o Esc (Paleta, Mapa, menus, Leque,
        // painel do Ribbon, popups). Consumido mesmo com um campo de texto em foco.
        if self.estado.maximizado.is_some()
            && !modal_aberto
            && !self.ha_sobreposicao_com_esc(ctx)
            && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
        {
            self.estado.maximizado = None;
        }

        // Atalhos: modificadores exatos; com um campo de texto em foco, só os com Ctrl ou Alt,
        // ou os de Ações que pediram `dispara_digitando`.
        let digitando = ctx.egui_wants_keyboard_input();
        // Com um campo de texto em foco, Ctrl+X/C/V, Ctrl+Z/Y… são do campo (§7.5).
        let texto_em_foco = ctx.text_edit_focused();
        let modificadores = ctx.input(|i| i.modifiers);
        for id in crate::comandos_comuns::eventos_de_edicao(
            ctx,
            &quadro.acoes,
            texto_em_foco || modal_aberto,
        ) {
            self.executar_acao(ctx, quadro, &id);
        }
        let disparadas: Vec<(IdAcao, bool)> = ctx.input_mut(|i| {
            let mut ids = Vec::new();
            i.events.retain(|e| {
                let veio_do_paste = matches!(e, egui::Event::Paste(_));
                let (key, modifiers) = match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => (key, modifiers),
                    // O egui-winit troca Ctrl+V por `Event::Paste` e não manda a tecla. Com Alt
                    // ou Shift junto, o Paste vira o atalho Ctrl+Alt+V (ou Ctrl+Shift+V), que o
                    // app trata lendo a área de transferência sob demanda (`plataforma`). Sem
                    // Ação com esse atalho, o Paste segue para o campo de texto como sempre.
                    egui::Event::Paste(_)
                        if modificadores.command && (modificadores.alt || modificadores.shift) =>
                    {
                        (&egui::Key::V, &modificadores)
                    }
                    _ => return true,
                };
                let Some(acao) = quadro.acoes.por_atalho(*key, *modifiers).or_else(|| {
                    crate::comandos_comuns::refazer_por_ctrl_shift_z(
                        &quadro.acoes,
                        *key,
                        *modifiers,
                    )
                }) else {
                    return true;
                };
                if texto_em_foco && crate::comandos_comuns::e_do_campo(&acao.id) {
                    return true;
                }
                let forte = acao.atalho.is_some_and(|a| a.tem_modificador_forte());
                if digitando && !forte && !acao.dispara_digitando {
                    return true;
                }
                // Com a Paleta aberta só o próprio Ctrl+K (fecha) passa.
                if modal_aberto && acao.id != ids::PALETA && acao.id != ids::MAPA_DE_ATALHOS {
                    return true;
                }
                ids.push((acao.id.clone(), veio_do_paste));
                false
            });
            ids
        });
        // Um backend que manda a tecla e o Paste (web) não dispara a Ação duas vezes.
        let disparadas: Vec<&IdAcao> = disparadas
            .iter()
            .filter(|(id, paste)| !*paste || !disparadas.iter().any(|(o, p)| o == id && !*p))
            .map(|(id, _)| id)
            .collect();
        for id in disparadas.into_iter().cloned().collect::<Vec<_>>() {
            self.executar_acao(ctx, quadro, &id);
        }
    }

    /// Há algo aberto que fecha com Esc e tem preferência sobre restaurar o maximizado.
    fn ha_sobreposicao_com_esc(&self, ctx: &egui::Context) -> bool {
        let r = &self.estado.ribbon;
        self.estado.menu_aberto.is_some()
            || self.estado.notificacoes.leque_aberto().is_some()
            || r.grupo_aberto.is_some()
            || (r.modo == ModoRibbon::Recolhido && r.corpo_aberto)
            || egui::Popup::is_any_open(ctx)
    }

    fn aplicar_keytip(&mut self, ctx: &egui::Context, quadro: &Quadro, r: ResultadoKeyTip) {
        match r {
            ResultadoKeyTip::Nada => {}
            ResultadoKeyTip::AbrirAba(id) => {
                let guia = ribbon::Guia::Aba(id.clone());
                let e = &mut self.estado.ribbon;
                e.bastidores_abertos = false;
                e.selecionar_aba(&id);
                if e.modo == ModoRibbon::Recolhido {
                    e.corpo_aberto = true;
                } else {
                    e.clicar_guia(&guia, false);
                }
            }
            ResultadoKeyTip::AbrirBastidores => {
                self.estado
                    .ribbon
                    .clicar_guia(&ribbon::Guia::Arquivo, false);
            }
            ResultadoKeyTip::Executar(id) => self.executar_acao(ctx, quadro, &id),
        }
    }

    /// Um quadro inteiro, dentro da `Ui` raiz da janela.
    pub fn desenhar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        // Antes de qualquer campo: o símbolo escolhido no quadro anterior para um campo que o app
        // só conhece pelo id entra agora, se o campo ainda tem o foco.
        crate::componentes::aplicar_insercao_como_digitada(&ctx);
        self.acompanhar_zoom(&ctx);
        self.preparar_contexto(&ctx);
        crate::i18n::TextosFixos::de(&self.estado.textos).guardar(&ctx);
        self.abrir_rota_restaurada(&ctx);
        crate::plataforma::publicar(&ctx, &self.estado.plataforma);
        let quadro = self.montar_quadro();
        crate::overlays::sincronizar_da_casca(&ctx, &self.estado);
        pedidos::publicar_maximizado(&ctx, self.estado.maximizado.as_deref());
        self.tratar_entrada(&ctx, &quadro);
        pedidos::publicar_maximizado(&ctx, self.estado.maximizado.as_deref());
        self.estado.pontos_keytip.clear();
        // No primeiro quadro a fonte de ícones ainda não entrou (`add_font` vale na passada
        // seguinte): desenha só com rótulos e pede outro quadro.
        let icones_prontos = self.estado.icones.pronta(&ctx);
        let guardada = (!icones_prontos)
            .then(|| std::mem::replace(&mut self.estado.icones, FamiliaDeIcones::sem_fonte()));
        crate::vista::desenhar_janela(self, ui, &quadro);
        crate::notificacoes::vista::desenhar(self, &ctx);
        if let Some(icones) = guardada {
            self.estado.icones = icones;
            ctx.request_repaint();
        }
        self.atender_pedidos(&ctx, &quadro);
        if self.estado.tela_cheia != self.estado.tela_cheia_aplicada {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.estado.tela_cheia));
            self.estado.tela_cheia_aplicada = self.estado.tela_cheia;
        }
        self.observar_janela(&ctx);
        let agora = self.preferencias();
        self.gravar_preferencias(&ctx, &agora);
        match &self.estado.ultimas_preferencias {
            None => self.estado.ultimas_preferencias = Some(agora),
            Some(antes) if *antes != agora => {
                self.app.ao_mudar_preferencias(&agora);
                self.estado.ultimas_preferencias = Some(agora);
            }
            Some(_) => {}
        }
        let titulo = format!(
            "{} — {}",
            self.app.titulo_da_rota(self.estado.historico.atual()),
            self.estado.titulo
        );
        if titulo != self.estado.ultimo_titulo {
            ctx.send_viewport_cmd(egui::ViewportCommand::Title(titulo.clone()));
            self.estado.ultimo_titulo = titulo;
        }
    }

    /// O zoom do egui mudou fora da casca (Ctrl+/Ctrl−, `ctx.set_zoom_factor`): a Escala segue.
    /// Só vale com o Tema já aplicado; um `Pedido::Escala` ainda não aplicado não é desfeito.
    fn acompanhar_zoom(&mut self, ctx: &egui::Context) {
        if !self.estado.persistencia.acompanhar_zoom || !self.estado.tema_aplicado {
            return;
        }
        let zoom = ctx.zoom_factor();
        if (zoom - self.estado.tema.escala).abs() > 1e-3 {
            self.definir_aparencia(None, None, Some(zoom));
        }
    }

    /// Abre a rota restaurada, uma vez, no primeiro quadro.
    fn abrir_rota_restaurada(&mut self, ctx: &egui::Context) {
        if let Some(rota) = self.estado.persistencia.rota_a_restaurar.take()
            && rota != *self.estado.historico.atual()
        {
            self.abrir(ctx, rota, Local::Centro);
        }
    }

    /// Lê tamanho, posição e maximizada da janela (com o zoom desfeito) e as assenta.
    fn observar_janela(&mut self, ctx: &egui::Context) {
        if !self.estado.persistencia.lembrar_janela {
            return;
        }
        let zoom = ctx.zoom_factor();
        let (hora, info) = ctx.input(|i| (i.time, i.viewport().clone()));
        if info.minimized == Some(true) || info.fullscreen == Some(true) {
            return;
        }
        let maximizada = info.maximized == Some(true);
        let anterior = self.estado.persistencia.janela.assentado().copied();
        let visto = match (info.inner_rect, maximizada, anterior) {
            // Maximizada: guarda só o estado; o tamanho restaurado é o de antes.
            (_, true, Some(a)) => JanelaSalva {
                maximizada: true,
                ..a
            },
            (Some(r), maximizada, _) => JanelaSalva {
                largura: (r.width() * zoom).round(),
                altura: (r.height() * zoom).round(),
                x: info.outer_rect.map(|o| (o.min.x * zoom).round()),
                y: info.outer_rect.map(|o| (o.min.y * zoom).round()),
                maximizada,
            },
            _ => return,
        };
        if !visto.valida() {
            return;
        }
        let p = &mut self.estado.persistencia;
        p.janela
            .observar(visto, hora, persistencia::ESPERA_DA_GRAVACAO);
        if p.janela.pendente() {
            ctx.request_repaint_after_secs(persistencia::ESPERA_DA_GRAVACAO as f32);
        }
    }

    /// Grava o arquivo de preferências (se ligado) com debounce, e já ao fechar a janela.
    fn gravar_preferencias(&mut self, ctx: &egui::Context, agora: &Preferencias) {
        let (hora, fechando) = ctx.input(|i| (i.time, i.viewport().close_requested()));
        if self
            .estado
            .persistencia
            .gravar_se_preciso(agora, hora, fechando)
        {
            ctx.request_repaint_after_secs(persistencia::ESPERA_DA_GRAVACAO as f32);
        }
    }

    /// Grava já o arquivo de preferências (se ligado), sem esperar o debounce. Devolve o erro
    /// da última gravação, se houve.
    pub fn gravar_preferencias_agora(&mut self) -> Option<String> {
        let agora = self.preferencias();
        self.estado
            .persistencia
            .gravar_se_preciso(&agora, 0.0, true);
        self.estado.persistencia.erro.clone()
    }

    fn preparar_contexto(&mut self, ctx: &egui::Context) {
        if !self.estado.fontes_instaladas {
            // Só `set_fonts` se o app deu definições próprias; o resto entra por `add_font`, que
            // soma às fontes existentes (as que o app instalar depois também somam).
            if let Some(definicoes) = self.estado.definicoes_de_fontes.take() {
                ctx.set_fonts(definicoes);
            }
            if let Some(bytes) = &self.estado.fonte_interface {
                ctx.add_font(egui::epaint::text::FontInsert::new(
                    "bancada-interface",
                    egui::FontData::from_owned(bytes.clone()),
                    vec![egui::epaint::text::InsertFontFamily {
                        family: egui::FontFamily::Proportional,
                        priority: egui::epaint::text::FontPriority::Highest,
                    }],
                ));
            }
            for insercao in self.estado.icones.insercoes() {
                ctx.add_font(insercao);
            }
            self.estado.fontes_instaladas = true;
            self.estado.passo_das_fontes = ctx.cumulative_pass_nr();
        } else if ctx.cumulative_pass_nr() > self.estado.passo_das_fontes {
            self.aplicar_fontes_do_tema(ctx);
        }
        if !self.estado.tema_aplicado {
            self.estado.tema.aplicar(ctx);
            self.aplicar_cromo_do_tema(ctx);
            ctx.data_mut(|d| {
                d.insert_temp(
                    egui::Id::new("bancada-casca.catalogo"),
                    Arc::clone(&self.estado.catalogo),
                );
            });
            self.estado.tema_aplicado = true;
        }
    }
}

impl<A: AppCasca> Casca<A> {
    /// Fonte da família e traço dos ícones do tema em vigor (Bancada-exclusivo no 2.0: num tema
    /// do Design System a tipografia e o traço são da família, não do app). Só chama
    /// `set_fonts` quando a família ou o traço mudam.
    fn aplicar_fontes_do_tema(&mut self, ctx: &egui::Context) {
        let tema = &self.estado.tema.tema;
        let traco = crate::icones::TracoDeIcone::da_familia(&tema.familia);
        let familia = tema.ds.as_ref().map(|d| d.familia.clone());
        let alvo = (familia, traco);
        if self.estado.fontes_do_tema.as_ref() == Some(&alvo) {
            return;
        }
        let atuais = ctx.fonts(|f| f.definitions().clone());
        let defs = match &alvo.0 {
            Some(f) => crate::fontes::definicoes_com_familia(f, atuais),
            None => crate::fontes::definicoes_sem_familia(atuais),
        };
        ctx.set_fonts(crate::icones::definicoes_com_traco(defs, traco));
        self.estado.fontes_do_tema = Some(alvo);
    }

    /// Barra de título e tempos de dica do tema em vigor.
    fn aplicar_cromo_do_tema(&mut self, ctx: &egui::Context) {
        let host = self.estado.janela.capacidades().host;
        let tema = &self.estado.tema;
        let lado = crate::janela::lado_dos_controles(host, &tema.tema.familia);
        crate::janela::definir_aparencia_da_barra(
            ctx,
            crate::janela::AparenciaDaBarra {
                lado,
                altura: tema.medidas.altura_titulo,
            },
        );
        let i = &bancada_design::fonte_embutida().interacao;
        crate::overlays::definir_tempos(
            ctx,
            crate::overlays::TemposDeDica {
                hover_s: f64::from(i.dica_hover_ms) / 1000.0,
                foco_s: f64::from(i.dica_foco_ms) / 1000.0,
                troca_s: f64::from(i.dica_troca_ms) / 1000.0,
                fechar_s: f64::from(i.dica_fechar_ms) / 1000.0,
            },
        );
    }
}

/// O catálogo de Temas guardado no `Context` (para a seção de Opções do app).
pub fn catalogo_do_contexto(ctx: &egui::Context) -> Option<Arc<CatalogoDeTemas>> {
    ctx.data(|d| d.get_temp::<Arc<CatalogoDeTemas>>(egui::Id::new("bancada-casca.catalogo")))
}

/// A letra de uma tecla para os KeyTips (`A`–`Z`, `0`–`9`).
pub(crate) fn letra_de(tecla: Key) -> Option<char> {
    let nome = tecla.name();
    let mut chars = nome.chars();
    let c = chars.next()?;
    (chars.next().is_none() && c.is_ascii_alphanumeric()).then_some(c.to_ascii_uppercase())
}

impl<A: AppCasca> eframe::App for Casca<A> {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.desenhar(ui);
    }

    /// Transparente: a janela do Monitor (Notificações) só mostra os cartões. As demais janelas
    /// pintam o próprio fundo.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::TRANSPARENT.to_normalized_gamma_f32()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn toque_de_alt_sozinho() {
        let mut d = DetectorAlt::default();
        assert!(!d.quadro(true, false));
        assert!(d.quadro(false, false), "aperta e solta: toque");
        assert!(!d.quadro(true, false));
        assert!(!d.quadro(true, true), "Alt+← não é toque");
        assert!(!d.quadro(false, false));
        assert!(!d.quadro(false, false));
    }

    #[test]
    fn letras_dos_keytips() {
        assert_eq!(letra_de(Key::T), Some('T'));
        assert_eq!(letra_de(Key::Num1), Some('1'));
        assert_eq!(letra_de(Key::F1), None);
        assert_eq!(letra_de(Key::Escape), None);
    }
}
