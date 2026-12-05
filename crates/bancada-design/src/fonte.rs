//! O arquivo-fonte versionado do Design System (`dados/design-system.json`), lido por serde.
//! Paletas de oito papéis-base por família e esquema, estados por esquema e a direção de arte
//! (espaço, densidade, tipo, forma e ícone) de cada família.

use serde::{Deserialize, Serialize};

/// Texto do arquivo-fonte embutido.
pub const FONTE_JSON: &str = include_str!("../dados/design-system.json");

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FonteDesignSystem {
    pub versao: String,
    pub aprovacao: String,
    pub autor: String,
    pub licenca: String,
    pub escala_de_espaco: Vec<u16>,
    pub movimento: Movimento,
    pub interacao: Interacao,
    pub camadas: Camadas,
    pub foco: Foco,
    pub linhas: Linhas,
    pub tipografia_comum: TipografiaComum,
    pub estados: Estados,
    pub familias: Vec<FonteFamilia>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Movimento {
    pub entrada_ms: u32,
    pub transicao_ms: u32,
    pub saida_ms: u32,
    pub curva: [f32; 4],
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Interacao {
    pub dica_hover_ms: u32,
    pub dica_foco_ms: u32,
    pub dica_troca_ms: u32,
    pub dica_fechar_ms: u32,
    pub dica_distancia: f32,
    pub dica_largura_em: f32,
    pub busca_debounce_ms: u32,
    pub preferencia_debounce_ms: u32,
    pub tolerancia_arraste: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Camadas {
    pub conteudo: i32,
    pub dock: i32,
    pub popover: i32,
    pub dica: i32,
    pub modal: i32,
    pub sistema: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Foco {
    pub largura: f32,
    pub afastamento: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Linhas {
    pub compacta: f32,
    pub padrao: f32,
    pub confortavel: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TipografiaComum {
    pub auxiliar: f32,
    pub subtitulo: f32,
    pub titulo: f32,
    pub destaque: f32,
    pub mono: String,
    pub matematica: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Estados {
    pub claro: EstadosDoEsquema,
    pub escuro: EstadosDoEsquema,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EstadosDoEsquema {
    pub info: String,
    pub sucesso: String,
    pub aviso: String,
    pub perigo: String,
    pub pendente: String,
    pub neutro: String,
    pub perigo_fundo: String,
    pub sobre_perigo: String,
    pub mistura_popup: String,
    pub sombra: String,
}

/// Os oito papéis-base de uma variante (spec §4, "Paleta inicial em sRGB").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PapeisBase {
    pub canvas: String,
    pub superficie: String,
    pub texto: String,
    pub texto_2: String,
    pub acao: String,
    pub sobre_acao: String,
    pub foco: String,
    pub contorno: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EsquemasDaFamilia {
    pub claro: PapeisBase,
    pub escuro: PapeisBase,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FonteFamilia {
    pub id: String,
    pub nome: String,
    pub versao: String,
    pub inspiracao: String,
    pub contraste: String,
    pub fonte_ui: String,
    pub texto: f32,
    pub linha: f32,
    pub peso_rotulo: u16,
    pub peso_titulo: u16,
    pub controle: f32,
    pub controle_compacto: f32,
    pub controle_px: f32,
    pub controle_vao: f32,
    pub grupo_vao: f32,
    pub inset_conteudo: f32,
    pub barra_titulo: f32,
    pub toolbar: f32,
    pub raios: [f32; 4],
    pub traco: f32,
    pub terminacao: String,
    pub borda: f32,
    pub controles_janela: String,
    pub elevacao_cromo: bool,
    #[serde(default)]
    pub foco_largura: Option<f32>,
    pub esquemas: EsquemasDaFamilia,
}

impl FonteDesignSystem {
    pub fn ler(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}
