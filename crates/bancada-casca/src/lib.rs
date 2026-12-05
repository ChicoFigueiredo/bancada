//! # bancada-casca
//!
//! A shell desktop compartilhada pelo Seu Bolso Feliz e pelo Chess Studio (ADR-018 do SBF),
//! em egui/eframe puro, sem Bevy e sem domínio. O app é um `impl` de [`AppCasca`]: fornece a
//! lista única de Ações, as abas do Ribbon, a navegação, os painéis do dock, a barra de status
//! e o desenho das páginas; a casca devolve os eventos (Ação executada, rota aberta).
//!
//! De cima para baixo: barra de título com a Barra de Acesso Rápido; Ribbon (clássico, simples
//! e recolhido, KeyTips com Alt, abas contextuais, bastidores na aba Arquivo); painel de
//! navegação à esquerda; trilha com Voltar/Avançar e o centro; dock com egui_tiles à direita;
//! barra de status. Por cima: Paleta (Ctrl+K), Mapa de atalhos (Ctrl+/) e painéis flutuantes
//! (Ctrl+clique num [`link_item`]), que podem ser destacados em janela do sistema.
//!
//! As Notificações empilháveis (Pilha por Assunto, Leque, Expiração por Tom) saem de
//! [`notificar`] e voltam em [`AppCasca::ao_responder_notificacao`].
//!
//! No desktop, [`Casca::executar`] abre a janela; no web (`wasm32-unknown-unknown`),
//! `Casca::executar_web` ocupa um canvas. Área de transferência e diálogos de arquivo ficam
//! atrás de [`Plataforma`].
//!
//! Veja o `README.md` do crate para o exemplo mínimo e `examples/demonstracao.rs`.

pub mod acoes;
pub mod app;
pub mod atalhos;
#[cfg(not(target_arch = "wasm32"))]
pub mod captura;
pub mod casca;
pub mod comandos_comuns;
pub mod componentes;
pub mod fontes;
pub mod i18n;
pub mod icones;
pub mod janela;
pub mod navegacao;
pub mod notificacoes;
pub mod overlays;
pub mod paleta;
pub mod pedidos;
pub mod persistencia;
pub mod plataforma;
pub mod ribbon;
pub mod tema;
pub mod teste;
pub mod vista;

pub use acoes::{Acao, Disponibilidade, EstadoChave, IdAcao, ListaDeAcoes, TipoAcao};
pub use app::{AppCasca, PainelDock, SecaoBastidores, SegmentoStatus, Tom};
pub use atalhos::Atalho;
/// O catálogo, a busca e a memória do seletor de símbolos, para o app depender só da casca.
pub use bancada_unicode;
pub use casca::{Casca, ConfigCasca, Estado, FORMATO_DAS_PREFERENCIAS, Preferencias, ids};
pub use comandos_comuns::EstadoEdicao;
pub use i18n::{Idioma, Textos};
pub use icones::FamiliaDeIcones;
pub use janela::{
    AparenciaDaBarra, CapacidadesDaJanela, Decisao, FechamentoPedido, HostDeJanela,
    LadoDosControles, Moldura, aparencia_da_barra, definir_aparencia_da_barra,
};
pub use navegacao::{
    Elo, EstiloMenu, GrupoNavegacao, Historico, ItemNavegacao, Local, PROFUNDIDADE_MAXIMA, Rota,
};
pub use notificacoes::kwin::{Kwin, KwinDoSistema, KwinNulo, instalar_regra_kwin, regra_kwin};
pub use notificacoes::{
    Ancora, BotaoNotificacao, DestinoBotao, Notificacao, Notificacoes, Resposta, TipoResposta,
    notificar,
};
pub use paleta::Destino;
pub use pedidos::{
    Pedido, abrir, abrir_flutuante, abrir_grupo_recolhido, definir_idioma, definir_rolagem,
    executar, link_item, maximizado, maximizar, mostrar_painel, pedir, restaurar,
};
pub use persistencia::JanelaSalva;
#[cfg(all(feature = "plataforma-nativa", not(target_arch = "wasm32")))]
pub use plataforma::PlataformaNativa;
#[cfg(target_arch = "wasm32")]
pub use plataforma::PlataformaWeb;
pub use plataforma::{FiltroArquivo, Plataforma, PlataformaEmMemoria, PlataformaNula, plataforma};
pub use ribbon::{Aba, AbaFixa, Grupo, ModoRibbon, TamanhoAcao};
pub use tema::{
    CoresDoTom, Densidade, EstiloDeRolagem, Paleta, TemaAtivo, faixa_de_tom,
    faixa_de_tom_com_acoes, selo_de_estado, selo_de_tom,
};

pub use bancada_design;
pub use icones::{TracoDeIcone, catalogo_json, ids_do_catalogo, instalar_traco, resolver_alias};

// Reexportados para o app usar as mesmas versões.
pub use eframe;
pub use egui;
