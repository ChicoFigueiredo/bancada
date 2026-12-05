//! O modelo puro da janela: moldura, posição dos controles, capacidades do host, ações do menu
//! de sistema, bordas de redimensionamento e o fluxo de fechamento com confirmação. Nada aqui
//! desenha nem fala com o egui além dos tipos de comando; o desenho fica em
//! `vista/barra_de_titulo.rs` e tudo é testável sem janela.
//!
//! ## Capacidades por host
//!
//! A casca **não inventa** o que o sistema não entrega. [`CapacidadesDaJanela::detectar`] olha
//! o `target_os` (e, no Linux, o ambiente da sessão) e devolve o que o egui/winit realmente
//! consegue; o que falta fica registrado em [`CapacidadesDaJanela::excecoes`], para a galeria
//! mostrar:
//!
//! | Host | Arraste | Resize pela borda | Menu de sistema | Snap |
//! |---|---|---|---|---|
//! | Windows | `StartDrag` nativo | `BeginResize` nativo | o do app (Alt+Espaço), não o do SO | **só por Win+Z e arraste**: o egui não tem hit-test `HTMAXBUTTON`, então passar o mouse no Maximizar não abre os layouts do Snap (exceção declarada) |
//! | macOS | `StartDrag` nativo | **não** (winit não oferece `drag_resize_window`) | não | não (use `Moldura::Nativa` se precisar de tiling) |
//! | Linux Wayland | `StartDrag` pelo compositor | `BeginResize` pelo compositor | não exposto: o menu do app espelha só as ações disponíveis | pelo compositor, via arraste; posição restaurável **não** (o Wayland não informa) |
//! | Linux X11 | `StartDrag` pelo gerenciador | `BeginResize` pelo gerenciador | não exposto: idem | pelo gerenciador, via arraste |
//! | Web | não | não | não | não: sem controles de janela |
//!
//! Com [`Moldura::Nativa`] quem manda é o sistema: ele desenha a moldura, o menu e o Snap, e a
//! casca só desenha a Barra de Acesso Rápido e o título.

use egui::{Pos2, Rect, ResizeDirection, ViewportCommand};
use serde::{Deserialize, Serialize};

/// A propriedade `window.frame` da especificação: quem desenha a moldura da janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Moldura {
    /// A barra de título do Bancada (`custom`), sem decoração do sistema. É o padrão.
    #[default]
    #[serde(rename = "custom")]
    Propria,
    /// A decoração do sistema (`native`).
    #[serde(rename = "native")]
    Nativa,
}

impl Moldura {
    /// O valor de `window.frame` no JSON.
    pub fn como_texto(self) -> &'static str {
        match self {
            Moldura::Propria => "custom",
            Moldura::Nativa => "native",
        }
    }

    /// Lê `custom` ou `native`; ausente ou desconhecido é a moldura própria (o padrão).
    pub fn do_texto(texto: &str) -> Self {
        match texto.trim() {
            "native" => Moldura::Nativa,
            _ => Moldura::Propria,
        }
    }
}

/// De que lado ficam os controles de janela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LadoDosControles {
    /// À esquerda, na ordem do macOS: fechar, minimizar, maximizar (família "bruma").
    Inicio,
    /// À direita, na ordem do Windows e do GNOME/Plasma: minimizar, maximizar, fechar.
    #[default]
    Fim,
}

/// A gramática da barra de título que o Tema decide. A casca preenche a partir do Tema e grava
/// no `Context` com [`definir_aparencia_da_barra`]; sem nada gravado valem Fim e 36.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AparenciaDaBarra {
    pub lado: LadoDosControles,
    /// Altura da barra, em pontos.
    pub altura: f32,
}

impl Default for AparenciaDaBarra {
    fn default() -> Self {
        Self {
            lado: LadoDosControles::Fim,
            altura: 36.0,
        }
    }
}

/// A chave em `ctx.data` onde mora a [`AparenciaDaBarra`].
pub fn id_da_aparencia_da_barra() -> egui::Id {
    egui::Id::new("bancada-casca.aparencia-barra")
}

/// O ponto único de leitura: a aparência gravada no `Context` ou o padrão.
pub fn aparencia_da_barra(ctx: &egui::Context) -> AparenciaDaBarra {
    ctx.data(|d| d.get_temp::<AparenciaDaBarra>(id_da_aparencia_da_barra()))
        .unwrap_or_default()
}

/// Grava a aparência no `Context` (quem liga ao Tema chama isto a cada troca de Tema).
pub fn definir_aparencia_da_barra(ctx: &egui::Context, aparencia: AparenciaDaBarra) {
    ctx.data_mut(|d| d.insert_temp(id_da_aparencia_da_barra(), aparencia));
}

/// Registra um retângulo da barra de título (aba, busca, botão do app) que **não** inicia o
/// arraste da janela, mesmo vazando de um widget que só sente clique. Vale por quadro: registre
/// a cada quadro em que o widget aparece. A barra própria já registra os dela.
pub fn proteger_do_arraste(ctx: &egui::Context, rect: Rect) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<ZonasDoQuadro>(egui::Id::new(
            "bancada-casca.zonas-sem-arraste",
        ))
        .atual
        .push(rect);
    });
}

#[derive(Clone, Default)]
pub(crate) struct ZonasDoQuadro {
    atual: Vec<Rect>,
    anterior: Vec<Rect>,
}

/// Começa um quadro da barra: o que foi registrado no quadro passado vira a proteção deste.
pub(crate) fn virar_zonas_do_quadro(ctx: &egui::Context) {
    ctx.data_mut(|d| {
        let z = d.get_temp_mut_or_default::<ZonasDoQuadro>(egui::Id::new(
            "bancada-casca.zonas-sem-arraste",
        ));
        z.anterior = std::mem::take(&mut z.atual);
    });
}

/// O ponto está numa zona protegida (do quadro passado ou já registrada neste)?
pub(crate) fn em_zona_protegida(ctx: &egui::Context, pos: Pos2) -> bool {
    ctx.data(|d| {
        d.get_temp::<ZonasDoQuadro>(egui::Id::new("bancada-casca.zonas-sem-arraste"))
            .is_some_and(|z| {
                z.anterior
                    .iter()
                    .chain(z.atual.iter())
                    .any(|r| r.contains(pos))
            })
    })
}

/// O lado dos controles que uma família de Temas pede: "bruma" fica à esquerda.
pub fn lado_da_familia(familia: &str) -> LadoDosControles {
    if familia.eq_ignore_ascii_case("bruma") {
        LadoDosControles::Inicio
    } else {
        LadoDosControles::Fim
    }
}

/// O lado dos controles num host: no macOS ficam sempre no início (os três círculos do sistema),
/// nos outros o lado vem da família do Tema ([`lado_da_familia`]).
pub fn lado_dos_controles(host: HostDeJanela, familia: &str) -> LadoDosControles {
    if host == HostDeJanela::MacOs {
        LadoDosControles::Inicio
    } else {
        lado_da_familia(familia)
    }
}

/// O host onde a janela roda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum HostDeJanela {
    Windows,
    MacOs,
    LinuxWayland,
    LinuxX11,
    /// Linux sem sessão gráfica reconhecida.
    LinuxOutro,
    Web,
    Outro,
}

/// O que a janela do host realmente consegue, para a casca só oferecer o que funciona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CapacidadesDaJanela {
    pub host: HostDeJanela,
    /// `ViewportCommand::StartDrag` move a janela.
    pub arraste_nativo: bool,
    /// `ViewportCommand::BeginResize` redimensiona pela borda (janela sem decoração).
    pub resize_nativo: bool,
    /// O sistema entrega um menu de sistema próprio para a janela sem decoração. Falso em todo
    /// host do egui: o menu é o da casca (Alt+Espaço), que espelha só as ações disponíveis.
    pub menu_de_sistema_nativo: bool,
    /// O hover no botão Maximizar abre os layouts do Snap (precisa de `HTMAXBUTTON`, que o egui
    /// não expõe): falso em todo host com a moldura própria. Win+Z e o arraste às bordas
    /// continuam sendo do sistema.
    pub snap_no_botao_maximizar: bool,
    /// Há controles de janela (minimizar, maximizar, fechar). Falso no web.
    pub controles_de_janela: bool,
    /// Tela cheia por `ViewportCommand::Fullscreen`.
    pub tela_cheia: bool,
    /// Mover a janela pelo teclado a partir do menu de sistema. Nenhum host do egui oferece
    /// (o `StartDrag` precisa do botão do mouse pressionado): o item Mover nunca aparece.
    pub mover_pelo_teclado: bool,
    /// A posição da janela pode ser restaurada (o Wayland não informa nem aceita posição).
    pub posicao_restauravel: bool,
    /// O que o host não entrega, em português, para a galeria e o relatório de exceções.
    pub excecoes: Vec<&'static str>,
}

impl CapacidadesDaJanela {
    /// As capacidades do host em que o binário roda. No Linux, Wayland ou X11 pela sessão.
    pub fn detectar() -> Self {
        Self::do_host(host_atual())
    }

    /// As capacidades de um host (puro; os testes usam isto).
    pub fn do_host(host: HostDeJanela) -> Self {
        let base = Self {
            host,
            arraste_nativo: true,
            resize_nativo: true,
            menu_de_sistema_nativo: false,
            snap_no_botao_maximizar: false,
            controles_de_janela: true,
            tela_cheia: true,
            mover_pelo_teclado: false,
            posicao_restauravel: true,
            excecoes: Vec::new(),
        };
        match host {
            HostDeJanela::Windows => Self {
                excecoes: vec![
                    "Snap: sem hit-test HTMAXBUTTON no egui; os layouts do botão Maximizar não \
                     abrem. Snap só por Win+Z e por arraste às bordas (ou use a moldura nativa).",
                    "Menu de sistema: o do Windows não aparece na moldura própria; Alt+Espaço abre \
                     o menu da casca.",
                ],
                ..base
            },
            HostDeJanela::MacOs => Self {
                resize_nativo: false,
                excecoes: vec![
                    "Redimensionar pela borda: o winit não oferece drag_resize_window no macOS; \
                     com a moldura própria use a moldura nativa se precisar redimensionar.",
                    "Sem gerenciamento de janelas nativo (tiling) na moldura própria.",
                ],
                ..base
            },
            HostDeJanela::LinuxWayland => Self {
                posicao_restauravel: false,
                excecoes: vec![
                    "Posição da janela: o Wayland não informa nem aceita; só o tamanho é \
                     restaurado.",
                    "Menu de sistema do compositor não é exposto; o menu da casca espelha as \
                     ações disponíveis.",
                ],
                ..base
            },
            HostDeJanela::LinuxX11 | HostDeJanela::LinuxOutro => Self {
                excecoes: vec![
                    "Menu de sistema do gerenciador não é exposto; o menu da casca espelha as \
                     ações disponíveis.",
                ],
                ..base
            },
            HostDeJanela::Web => Self {
                arraste_nativo: false,
                resize_nativo: false,
                controles_de_janela: false,
                tela_cheia: false,
                excecoes: vec!["Web: sem controles de janela; o navegador é a moldura."],
                ..base
            },
            HostDeJanela::Outro => Self {
                excecoes: vec!["Host desconhecido: nenhuma integração verificada."],
                ..base
            },
        }
    }

    /// Os controles são os três círculos coloridos (fechar, minimizar, zoom) com o glifo só ao
    /// pairar, como no macOS. Nos outros hosts são botões retangulares com ícone.
    pub fn controles_em_circulos(&self) -> bool {
        self.host == HostDeJanela::MacOs
    }

    /// O Snap do sistema está disponível com esta moldura? Só na nativa (quem manda é o
    /// sistema); na própria o Snap não é simulado.
    pub fn snap_disponivel(&self, moldura: Moldura) -> bool {
        self.host != HostDeJanela::Web
            && match moldura {
                Moldura::Nativa => true,
                Moldura::Propria => self.snap_no_botao_maximizar,
            }
    }

    /// A casca desenha os controles de janela com esta moldura?
    pub fn desenha_controles(&self, moldura: Moldura) -> bool {
        moldura == Moldura::Propria && self.controles_de_janela
    }

    /// Redimensionar pelas bordas desenhadas pela casca (só sem decoração).
    pub fn redimensiona_pela_borda(&self, moldura: Moldura) -> bool {
        moldura == Moldura::Propria && self.resize_nativo
    }
}

/// O host do binário atual.
pub fn host_atual() -> HostDeJanela {
    #[cfg(target_arch = "wasm32")]
    {
        HostDeJanela::Web
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
    {
        HostDeJanela::Windows
    }
    #[cfg(all(not(target_arch = "wasm32"), target_os = "macos"))]
    {
        HostDeJanela::MacOs
    }
    #[cfg(all(
        not(target_arch = "wasm32"),
        any(
            target_os = "linux",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "openbsd",
            target_os = "dragonfly"
        )
    ))]
    {
        host_linux(
            std::env::var("WAYLAND_DISPLAY").ok().as_deref(),
            std::env::var("XDG_SESSION_TYPE").ok().as_deref(),
            std::env::var("DISPLAY").ok().as_deref(),
        )
    }
    #[cfg(all(
        not(target_arch = "wasm32"),
        not(any(
            target_os = "windows",
            target_os = "macos",
            target_os = "linux",
            target_os = "freebsd",
            target_os = "netbsd",
            target_os = "openbsd",
            target_os = "dragonfly"
        ))
    ))]
    {
        HostDeJanela::Outro
    }
}

/// Wayland ou X11 pelas variáveis da sessão (puro). `XDG_SESSION_TYPE` manda; sem ele, a
/// presença de `WAYLAND_DISPLAY` (o winit prefere o Wayland) e depois a de `DISPLAY`.
pub fn host_linux(
    wayland_display: Option<&str>,
    tipo_da_sessao: Option<&str>,
    display: Option<&str>,
) -> HostDeJanela {
    let tem = |v: Option<&str>| v.is_some_and(|s| !s.is_empty());
    match tipo_da_sessao.map(str::to_ascii_lowercase).as_deref() {
        Some("wayland") => HostDeJanela::LinuxWayland,
        Some("x11") => HostDeJanela::LinuxX11,
        _ if tem(wayland_display) => HostDeJanela::LinuxWayland,
        _ if tem(display) => HostDeJanela::LinuxX11,
        _ => HostDeJanela::LinuxOutro,
    }
}

/// Os três controles de janela, que se separam (o app ou o Tema podem esconder um).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControleDeJanela {
    Minimizar,
    /// Maximizar ou Restaurar, conforme o estado real.
    Maximizar,
    Fechar,
}

/// A ordem dos controles da esquerda para a direita: fechar primeiro no início (macOS), fechar
/// por último no fim.
pub fn ordem_dos_controles(lado: LadoDosControles) -> [ControleDeJanela; 3] {
    match lado {
        LadoDosControles::Inicio => [
            ControleDeJanela::Fechar,
            ControleDeJanela::Minimizar,
            ControleDeJanela::Maximizar,
        ],
        LadoDosControles::Fim => [
            ControleDeJanela::Minimizar,
            ControleDeJanela::Maximizar,
            ControleDeJanela::Fechar,
        ],
    }
}

/// Uma ação de janela (menu de sistema e controles).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AcaoDeJanela {
    Restaurar,
    /// Mover pelo teclado. Nenhum host do egui oferece: nunca aparece enquanto
    /// [`CapacidadesDaJanela`] não ganhar essa capacidade.
    Mover,
    Minimizar,
    Maximizar,
    Fechar,
    /// Entrar na tela cheia (comando e estado próprios, separados de maximizar).
    TelaCheia,
    SairDaTelaCheia,
}

impl AcaoDeJanela {
    /// A chave Fluent do nome, com verbo.
    pub fn chave_do_nome(self) -> &'static str {
        match self {
            AcaoDeJanela::Restaurar => "casca-janela-restaurar",
            AcaoDeJanela::Mover => "casca-janela-mover",
            AcaoDeJanela::Minimizar => "casca-janela-minimizar",
            AcaoDeJanela::Maximizar => "casca-janela-maximizar",
            AcaoDeJanela::Fechar => "casca-janela-fechar",
            AcaoDeJanela::TelaCheia => "casca-janela-tela-cheia",
            AcaoDeJanela::SairDaTelaCheia => "casca-janela-sair-da-tela-cheia",
        }
    }

    /// O nome do ícone no catálogo.
    pub fn icone(self) -> &'static str {
        match self {
            AcaoDeJanela::Restaurar => "restaurar-janela",
            AcaoDeJanela::Mover => "menu-sistema",
            AcaoDeJanela::Minimizar => "minimizar",
            AcaoDeJanela::Maximizar => "maximizar",
            AcaoDeJanela::Fechar => "fechar-janela",
            AcaoDeJanela::TelaCheia => "tela-cheia",
            AcaoDeJanela::SairDaTelaCheia => "sair-tela-cheia",
        }
    }

    /// O comando de viewport que executa a ação. `Mover` não tem; `Restaurar` desfaz a
    /// maximização. `SairDaTelaCheia` e `TelaCheia` ficam com a casca (estado dela), por isso
    /// `None` aqui.
    pub fn comando(self) -> Option<ViewportCommand> {
        match self {
            AcaoDeJanela::Restaurar => Some(ViewportCommand::Maximized(false)),
            AcaoDeJanela::Maximizar => Some(ViewportCommand::Maximized(true)),
            AcaoDeJanela::Minimizar => Some(ViewportCommand::Minimized(true)),
            AcaoDeJanela::Fechar => Some(ViewportCommand::Close),
            AcaoDeJanela::Mover | AcaoDeJanela::TelaCheia | AcaoDeJanela::SairDaTelaCheia => None,
        }
    }
}

/// O estado real da janela, lido do host a cada quadro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EstadoDaJanela {
    pub maximizada: bool,
    pub minimizada: bool,
    pub tela_cheia: bool,
    /// Janela com o foco do sistema. Sem informação do host conta como ativa.
    pub ativa: bool,
    pub redimensionavel: bool,
}

impl Default for EstadoDaJanela {
    fn default() -> Self {
        Self {
            maximizada: false,
            minimizada: false,
            tela_cheia: false,
            ativa: true,
            redimensionavel: true,
        }
    }
}

impl EstadoDaJanela {
    /// Lê o estado de `ctx.input(|i| i.viewport())`. Campos que o host não informa ficam no
    /// padrão (não maximizada, ativa).
    pub fn do_contexto(ctx: &egui::Context) -> Self {
        ctx.input(|i| {
            let v = i.viewport();
            Self {
                maximizada: v.maximized == Some(true),
                minimizada: v.minimized == Some(true),
                tela_cheia: v.fullscreen == Some(true),
                ativa: v.focused != Some(false),
                redimensionavel: true,
            }
        })
    }
}

/// Um item do menu de sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemDoMenuDeSistema {
    pub acao: AcaoDeJanela,
}

/// As ações do menu de sistema, na ordem do Windows: Restaurar, Mover, Minimizar, Maximizar,
/// Fechar, e a Tela cheia à parte. **Só as disponíveis**: quem não pode, não aparece.
pub fn itens_do_menu_de_sistema(
    estado: &EstadoDaJanela,
    capacidades: &CapacidadesDaJanela,
    moldura: Moldura,
) -> Vec<ItemDoMenuDeSistema> {
    if !capacidades.desenha_controles(moldura) {
        return Vec::new();
    }
    let mut v = Vec::new();
    let livre = !estado.tela_cheia;
    if livre && estado.maximizada {
        v.push(AcaoDeJanela::Restaurar);
    }
    if livre && !estado.maximizada && capacidades.mover_pelo_teclado {
        v.push(AcaoDeJanela::Mover);
    }
    if !estado.minimizada {
        v.push(AcaoDeJanela::Minimizar);
    }
    if livre && !estado.maximizada && estado.redimensionavel {
        v.push(AcaoDeJanela::Maximizar);
    }
    v.push(AcaoDeJanela::Fechar);
    if capacidades.tela_cheia {
        v.push(if estado.tela_cheia {
            AcaoDeJanela::SairDaTelaCheia
        } else {
            AcaoDeJanela::TelaCheia
        });
    }
    v.into_iter()
        .map(|acao| ItemDoMenuDeSistema { acao })
        .collect()
}

/// O que o duplo clique no fundo da barra faz: alterna maximizar/restaurar, se a janela puder.
pub fn acao_do_duplo_clique(estado: &EstadoDaJanela) -> Option<AcaoDeJanela> {
    if estado.tela_cheia || !estado.redimensionavel {
        None
    } else if estado.maximizada {
        Some(AcaoDeJanela::Restaurar)
    } else {
        Some(AcaoDeJanela::Maximizar)
    }
}

/// Uma borda ou canto da janela para redimensionar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Borda {
    Norte,
    Sul,
    Leste,
    Oeste,
    NordesteCanto,
    SudesteCanto,
    NoroesteCanto,
    SudoesteCanto,
}

impl Borda {
    pub fn direcao(self) -> ResizeDirection {
        match self {
            Borda::Norte => ResizeDirection::North,
            Borda::Sul => ResizeDirection::South,
            Borda::Leste => ResizeDirection::East,
            Borda::Oeste => ResizeDirection::West,
            Borda::NordesteCanto => ResizeDirection::NorthEast,
            Borda::SudesteCanto => ResizeDirection::SouthEast,
            Borda::NoroesteCanto => ResizeDirection::NorthWest,
            Borda::SudoesteCanto => ResizeDirection::SouthWest,
        }
    }

    pub fn cursor(self) -> egui::CursorIcon {
        match self {
            Borda::Norte => egui::CursorIcon::ResizeNorth,
            Borda::Sul => egui::CursorIcon::ResizeSouth,
            Borda::Leste => egui::CursorIcon::ResizeEast,
            Borda::Oeste => egui::CursorIcon::ResizeWest,
            Borda::NordesteCanto => egui::CursorIcon::ResizeNorthEast,
            Borda::SudesteCanto => egui::CursorIcon::ResizeSouthEast,
            Borda::NoroesteCanto => egui::CursorIcon::ResizeNorthWest,
            Borda::SudoesteCanto => egui::CursorIcon::ResizeSouthWest,
        }
    }
}

/// Em que borda (ou canto) da janela `rect` está o ponteiro, numa faixa de `margem` pontos.
/// Os cantos têm o dobro da margem. Fora da faixa, `None`.
pub fn borda_em(pos: Pos2, rect: Rect, margem: f32) -> Option<Borda> {
    if !rect.contains(pos) {
        return None;
    }
    let canto = margem * 2.0;
    let esq = pos.x - rect.min.x;
    let dir = rect.max.x - pos.x;
    let cima = pos.y - rect.min.y;
    let baixo = rect.max.y - pos.y;
    let (perto_esq, perto_dir, perto_cima, perto_baixo) =
        (esq < margem, dir < margem, cima < margem, baixo < margem);
    let (canto_esq, canto_dir, canto_cima, canto_baixo) =
        (esq < canto, dir < canto, cima < canto, baixo < canto);
    if (perto_esq && canto_cima) || (perto_cima && canto_esq) {
        Some(Borda::NoroesteCanto)
    } else if (perto_dir && canto_cima) || (perto_cima && canto_dir) {
        Some(Borda::NordesteCanto)
    } else if (perto_esq && canto_baixo) || (perto_baixo && canto_esq) {
        Some(Borda::SudoesteCanto)
    } else if (perto_dir && canto_baixo) || (perto_baixo && canto_dir) {
        Some(Borda::SudesteCanto)
    } else if perto_esq {
        Some(Borda::Oeste)
    } else if perto_dir {
        Some(Borda::Leste)
    } else if perto_cima {
        Some(Borda::Norte)
    } else if perto_baixo {
        Some(Borda::Sul)
    } else {
        None
    }
}

/// A resposta do app a um pedido de fechamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FechamentoPedido {
    /// Pode fechar agora (padrão).
    #[default]
    Fechar,
    /// Há alterações ou uma operação em curso: a casca pergunta Salvar, Descartar ou Cancelar.
    Pendente,
}

/// A decisão do usuário no diálogo de fechamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Decisao {
    Salvar,
    Descartar,
    Cancelar,
}

/// O que a casca faz depois de uma etapa do fluxo de fechamento.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RumoDoFechamento {
    /// Deixa a janela fechar (não cancela o `close_requested`).
    Fechar,
    /// Cancela o fechamento (`CancelClose`) e fica no diálogo.
    Perguntar,
    /// Cancela o fechamento e volta ao trabalho.
    Ficar,
    /// Cancela o fechamento deste pedido e pede de novo (`Close`): o app já tratou a decisão e
    /// será perguntado outra vez (um Salvar que ainda não terminou volta ao diálogo).
    Repetir,
}

/// O fluxo de fechamento: o pedido do sistema, a pergunta ao app e o diálogo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FluxoDeFechamento {
    perguntando: bool,
    liberado: bool,
}

impl FluxoDeFechamento {
    /// O diálogo Salvar/Descartar/Cancelar está aberto.
    pub fn perguntando(&self) -> bool {
        self.perguntando
    }

    /// Chega um `close_requested` (botão Fechar, Alt+F4, menu, X do sistema).
    pub fn ao_pedir(&mut self, resposta: FechamentoPedido) -> RumoDoFechamento {
        if self.liberado {
            return RumoDoFechamento::Fechar;
        }
        match resposta {
            FechamentoPedido::Fechar => RumoDoFechamento::Fechar,
            FechamentoPedido::Pendente => {
                self.perguntando = true;
                RumoDoFechamento::Perguntar
            }
        }
    }

    /// O usuário decidiu no diálogo. Salvar pede o fechamento de novo (o app é perguntado
    /// outra vez); Descartar libera o fechamento sem perguntar; Cancelar volta ao trabalho.
    pub fn decidir(&mut self, decisao: Decisao) -> RumoDoFechamento {
        self.perguntando = false;
        match decisao {
            Decisao::Salvar => RumoDoFechamento::Repetir,
            Decisao::Descartar => {
                self.liberado = true;
                RumoDoFechamento::Repetir
            }
            Decisao::Cancelar => RumoDoFechamento::Ficar,
        }
    }
}

/// O estado da janela que a casca guarda de um quadro para o outro.
#[derive(Debug, Clone, Default)]
pub struct JanelaDaCasca {
    pub moldura: Moldura,
    pub fechamento: FluxoDeFechamento,
    pub menu_de_sistema_aberto: bool,
    /// O diálogo acabou de abrir: o foco vai para Cancelar uma vez.
    pub(crate) foco_pendente: bool,
    /// O diálogo de fechamento já deu o foco inicial a Salvar.
    pub(crate) dialogo_com_foco: bool,
    pub(crate) capacidades: Option<CapacidadesDaJanela>,
}

impl JanelaDaCasca {
    pub fn nova(moldura: Moldura) -> Self {
        Self {
            moldura,
            ..Self::default()
        }
    }

    /// As capacidades do host (detectadas uma vez).
    pub fn capacidades(&mut self) -> &CapacidadesDaJanela {
        self.capacidades
            .get_or_insert_with(CapacidadesDaJanela::detectar)
    }

    /// Troca as capacidades (testes e hosts especiais).
    pub fn usar_capacidades(&mut self, capacidades: CapacidadesDaJanela) {
        self.capacidades = Some(capacidades);
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use egui::{pos2, vec2};

    #[test]
    fn moldura_usa_os_nomes_da_especificacao() {
        assert_eq!(Moldura::default(), Moldura::Propria);
        assert_eq!(
            serde_json::to_string(&Moldura::Propria).unwrap(),
            "\"custom\""
        );
        assert_eq!(
            serde_json::from_str::<Moldura>("\"native\"").unwrap(),
            Moldura::Nativa
        );
        assert_eq!(Moldura::do_texto("nada"), Moldura::Propria);
        assert_eq!(Moldura::Nativa.como_texto(), "native");
    }

    #[test]
    fn familia_bruma_fica_no_inicio() {
        assert_eq!(lado_da_familia("bruma"), LadoDosControles::Inicio);
        assert_eq!(lado_da_familia("oficina"), LadoDosControles::Fim);
        assert_eq!(
            ordem_dos_controles(LadoDosControles::Inicio)[0],
            ControleDeJanela::Fechar
        );
        assert_eq!(
            ordem_dos_controles(LadoDosControles::Fim)[2],
            ControleDeJanela::Fechar
        );
    }

    #[test]
    fn no_macos_os_controles_ficam_sempre_no_inicio() {
        for familia in ["bancada", "bruma", "oficina", "estudio", "alto-contraste"] {
            assert_eq!(
                lado_dos_controles(HostDeJanela::MacOs, familia),
                LadoDosControles::Inicio,
                "{familia}"
            );
            assert_eq!(
                lado_dos_controles(HostDeJanela::Windows, familia),
                lado_da_familia(familia)
            );
        }
        assert!(CapacidadesDaJanela::do_host(HostDeJanela::MacOs).controles_em_circulos());
        assert!(!CapacidadesDaJanela::do_host(HostDeJanela::Windows).controles_em_circulos());
    }

    #[test]
    fn linux_distingue_wayland_de_x11() {
        assert_eq!(
            host_linux(Some("wayland-0"), None, Some(":0")),
            HostDeJanela::LinuxWayland
        );
        assert_eq!(
            host_linux(Some("wayland-0"), Some("x11"), Some(":0")),
            HostDeJanela::LinuxX11
        );
        assert_eq!(host_linux(None, None, Some(":0")), HostDeJanela::LinuxX11);
        assert_eq!(host_linux(None, None, None), HostDeJanela::LinuxOutro);
    }

    #[test]
    fn nao_ha_snap_fictico() {
        let w = CapacidadesDaJanela::do_host(HostDeJanela::Windows);
        assert!(!w.snap_no_botao_maximizar);
        assert!(!w.snap_disponivel(Moldura::Propria));
        assert!(w.snap_disponivel(Moldura::Nativa));
        assert!(!w.excecoes.is_empty());
        let web = CapacidadesDaJanela::do_host(HostDeJanela::Web);
        assert!(!web.desenha_controles(Moldura::Propria));
        assert!(!web.snap_disponivel(Moldura::Nativa));
        assert!(!CapacidadesDaJanela::do_host(HostDeJanela::LinuxWayland).posicao_restauravel);
    }

    #[test]
    fn menu_de_sistema_so_tem_o_que_esta_disponivel() {
        let caps = CapacidadesDaJanela::do_host(HostDeJanela::LinuxX11);
        let acoes = |e: EstadoDaJanela, m| {
            itens_do_menu_de_sistema(&e, &caps, m)
                .into_iter()
                .map(|i| i.acao)
                .collect::<Vec<_>>()
        };
        use AcaoDeJanela::*;
        assert_eq!(
            acoes(EstadoDaJanela::default(), Moldura::Propria),
            vec![Minimizar, Maximizar, Fechar, TelaCheia]
        );
        let max = EstadoDaJanela {
            maximizada: true,
            ..Default::default()
        };
        assert_eq!(
            acoes(max, Moldura::Propria),
            vec![Restaurar, Minimizar, Fechar, TelaCheia]
        );
        let cheia = EstadoDaJanela {
            tela_cheia: true,
            ..Default::default()
        };
        assert_eq!(
            acoes(cheia, Moldura::Propria),
            vec![Minimizar, Fechar, SairDaTelaCheia]
        );
        assert!(acoes(EstadoDaJanela::default(), Moldura::Nativa).is_empty());
    }

    #[test]
    fn duplo_clique_alterna() {
        let mut e = EstadoDaJanela::default();
        assert_eq!(acao_do_duplo_clique(&e), Some(AcaoDeJanela::Maximizar));
        e.maximizada = true;
        assert_eq!(acao_do_duplo_clique(&e), Some(AcaoDeJanela::Restaurar));
        e.tela_cheia = true;
        assert_eq!(acao_do_duplo_clique(&e), None);
    }

    #[test]
    fn bordas_e_cantos() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 80.0));
        assert_eq!(borda_em(pos2(50.0, 40.0), r, 4.0), None);
        assert_eq!(borda_em(pos2(1.0, 40.0), r, 4.0), Some(Borda::Oeste));
        assert_eq!(borda_em(pos2(99.0, 40.0), r, 4.0), Some(Borda::Leste));
        assert_eq!(borda_em(pos2(50.0, 1.0), r, 4.0), Some(Borda::Norte));
        assert_eq!(borda_em(pos2(50.0, 79.0), r, 4.0), Some(Borda::Sul));
        assert_eq!(borda_em(pos2(1.0, 1.0), r, 4.0), Some(Borda::NoroesteCanto));
        assert_eq!(
            borda_em(pos2(99.0, 6.0), r, 4.0),
            Some(Borda::NordesteCanto)
        );
        assert_eq!(
            borda_em(pos2(6.0, 79.0), r, 4.0),
            Some(Borda::SudoesteCanto)
        );
        assert_eq!(
            borda_em(pos2(99.0, 79.0), r, 4.0),
            Some(Borda::SudesteCanto)
        );
        assert_eq!(borda_em(pos2(-1.0, 40.0), r, 4.0), None);
        assert_eq!(Borda::Leste.direcao(), ResizeDirection::East);
    }

    #[test]
    fn fluxo_de_fechamento() {
        let mut f = FluxoDeFechamento::default();
        assert_eq!(
            f.ao_pedir(FechamentoPedido::Fechar),
            RumoDoFechamento::Fechar
        );
        assert_eq!(
            f.ao_pedir(FechamentoPedido::Pendente),
            RumoDoFechamento::Perguntar
        );
        assert!(f.perguntando());
        assert_eq!(f.decidir(Decisao::Cancelar), RumoDoFechamento::Ficar);
        assert!(!f.perguntando());
        // Salvar: o app é perguntado de novo; se ainda houver pendência, volta ao diálogo.
        f.ao_pedir(FechamentoPedido::Pendente);
        assert_eq!(f.decidir(Decisao::Salvar), RumoDoFechamento::Repetir);
        assert_eq!(
            f.ao_pedir(FechamentoPedido::Pendente),
            RumoDoFechamento::Perguntar
        );
        // Descartar libera o pedido seguinte sem perguntar.
        assert_eq!(f.decidir(Decisao::Descartar), RumoDoFechamento::Repetir);
        assert_eq!(
            f.ao_pedir(FechamentoPedido::Pendente),
            RumoDoFechamento::Fechar
        );
    }

    #[test]
    fn aparencia_padrao_e_gravada_no_contexto() {
        let ctx = egui::Context::default();
        assert_eq!(aparencia_da_barra(&ctx), AparenciaDaBarra::default());
        let a = AparenciaDaBarra {
            lado: LadoDosControles::Inicio,
            altura: 40.0,
        };
        definir_aparencia_da_barra(&ctx, a);
        assert_eq!(aparencia_da_barra(&ctx), a);
    }
}
