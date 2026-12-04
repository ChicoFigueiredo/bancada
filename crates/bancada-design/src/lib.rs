//! # bancada-design
//!
//! A fonte única do Design System do Bancada, sem dependência de egui:
//!
//! - [`fonte`]: o arquivo-fonte versionado (`dados/design-system.json`) com as paletas sRGB da
//!   spec §4, os estados, e a direção de arte das cinco famílias (Bancada, Bruma, Oficina,
//!   Estúdio, Alto Contraste).
//! - [`tema`]: resolução em três níveis, primitivo → semântico → componente, com as mesmas
//!   regras de derivação (`color-mix` em Oklab) do kit HTML aprovado.
//! - [`catalogo`]: manifesto, versões (`Drácula V1` e `V2` lado a lado), escolha salva por id e
//!   versão principal, fallback que não apaga a escolha.
//! - [`contraste`]: relatório de pares por tema (AA ou AAA), que a CI usa.
//! - [`exportar`]: CSS e DTCG 2025.10 a partir da mesma fonte.
//!
//! A casca (`bancada-casca`) aplica esses temas ao egui; um adaptador web pode consumir o CSS.

pub mod catalogo;
pub mod contraste;
pub mod cor;
pub mod exportar;
pub mod fonte;
pub mod tema;

pub use catalogo::{
    Atendimento, Catalogo, EscolhaDeTema, FAMILIA_PADRAO, FAMILIAS, Instalada, Manifesto, Versao,
};
pub use cor::{Rgba, contraste as razao_de_contraste};
pub use tema::{
    COMPONENTES, Contraste, ErroDesign, Esquema, LadoDosControles, Metricas,
    SEMANTICOS_OBRIGATORIOS, TemaDs, Terminacao, id_do_tema,
};

/// A fonte embutida, já lida.
pub fn fonte_embutida() -> &'static fonte::FonteDesignSystem {
    static F: std::sync::OnceLock<fonte::FonteDesignSystem> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        fonte::FonteDesignSystem::ler(fonte::FONTE_JSON).unwrap_or_else(|e| {
            // O arquivo é embutido e testado na CI; ilegível aqui é defeito de build.
            panic!("design-system.json embutido ilegível: {e}")
        })
    })
}
