//! Capturas de referência: roda um app da casca numa cena preparada, pede a captura da tela ao
//! egui num quadro fixo, grava o arquivo (PNG; PPM se a extensão for `.ppm`) e fecha a janela.
//!
//! Serve a qualquer app. O app só precisa de um fechamento que leve a casca até a cena pedida:
//!
//! ```no_run
//! use bancada_casca::captura::{OpcoesDeCaptura, executar_com_captura};
//! # fn exemplo(casca: bancada_casca::Casca<impl bancada_casca::AppCasca + 'static>) -> eframe::Result {
//! let opcoes = OpcoesDeCaptura::do_ambiente().unwrap_or_default();
//! executar_com_captura(casca, opcoes, |casca, _ctx, cena| {
//!     if cena == "escuro" {
//!         casca.definir_aparencia(Some("noite"), None, None);
//!     }
//! })
//! # }
//! ```
//!
//! Variáveis de ambiente lidas por [`OpcoesDeCaptura::do_ambiente`]: `BANCADA_CAPTURA` (arquivo
//! de saída), `BANCADA_CENA` (nome da cena), `BANCADA_LARGURA` e `BANCADA_ALTURA` (pontos).
//! `BANCADA_X` e `BANCADA_Y` (pontos) fazem o ponteiro repousar nessa posição, o que abre dicas
//! e destaques de passar o mouse; a captura espera então o atraso da dica. A cena também pode
//! pedir o ponteiro com [`fixar_ponteiro`] (o ambiente, se existir, vale mais).
//! Sem `BANCADA_CAPTURA` a cena aparece numa janela normal, sem gravar nada.
//! `scripts/capturar.sh` sobe um Xvfb, roda o binário e grava o PNG.

use crate::{AppCasca, Casca};
use eframe::egui;
use std::fmt;
use std::path::{Path, PathBuf};

/// Como e onde capturar.
#[derive(Debug, Clone, PartialEq)]
pub struct OpcoesDeCaptura {
    /// Arquivo de saída (`.png` ou `.ppm`). `None`: só mostra a cena, sem gravar.
    pub saida: Option<PathBuf>,
    /// Nome da cena, repassado ao fechamento `preparar_cena` no primeiro quadro. Vazio: início.
    pub cena: String,
    /// Largura inicial da janela, em pontos.
    pub largura: f32,
    /// Altura inicial da janela, em pontos.
    pub altura: f32,
    /// Quadro em que a captura é pedida (dá tempo de ícones e animações assentarem).
    pub quadro: u32,
    /// Onde o ponteiro repousa durante a captura (injeta `PointerMoved` e espera [`ESPERA_PONTEIRO`]).
    /// `None`: sem ponteiro, a menos que a cena o peça com [`fixar_ponteiro`].
    pub ponteiro: Option<egui::Pos2>,
}

/// Segundos de espera antes da captura quando há ponteiro (a dica só abre com ele parado).
pub const ESPERA_PONTEIRO: f64 = 2.0;

/// Para uso na `preparar_cena`: o ponteiro deve repousar em `pos` (coordenadas em pontos).
/// `OpcoesDeCaptura::ponteiro` (ambiente `BANCADA_X`/`BANCADA_Y`) tem precedência.
pub fn fixar_ponteiro(ctx: &egui::Context, pos: egui::Pos2) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("bancada_captura_ponteiro"), pos));
}

impl Default for OpcoesDeCaptura {
    fn default() -> Self {
        Self {
            saida: None,
            cena: String::new(),
            largura: 1280.0,
            altura: 800.0,
            quadro: 12,
            ponteiro: None,
        }
    }
}

impl OpcoesDeCaptura {
    /// Lê `BANCADA_CAPTURA`, `BANCADA_CENA`, `BANCADA_LARGURA` e `BANCADA_ALTURA`, `BANCADA_X` e `BANCADA_Y`.
    /// `None` quando nem a captura nem a cena foram pedidas (execução normal do app).
    pub fn do_ambiente() -> Option<Self> {
        let saida = std::env::var_os("BANCADA_CAPTURA").map(PathBuf::from);
        let cena = std::env::var("BANCADA_CENA").unwrap_or_default();
        if saida.is_none() && cena.is_empty() {
            return None;
        }
        let numero = |nome: &str, padrao: f32| {
            std::env::var(nome)
                .ok()
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| *v > 0.0)
                .unwrap_or(padrao)
        };
        let padrao = Self::default();
        let ponteiro = match (std::env::var("BANCADA_X"), std::env::var("BANCADA_Y")) {
            (Ok(x), Ok(y)) => x
                .parse::<f32>()
                .ok()
                .zip(y.parse::<f32>().ok())
                .map(|(x, y)| egui::pos2(x, y)),
            _ => None,
        };
        Some(Self {
            ponteiro,
            saida,
            cena,
            largura: numero("BANCADA_LARGURA", padrao.largura),
            altura: numero("BANCADA_ALTURA", padrao.altura),
            quadro: padrao.quadro,
        })
    }
}

/// Falha ao gravar a captura.
#[derive(Debug)]
pub enum ErroDeCaptura {
    Arquivo(std::io::Error),
    Png(String),
}

impl fmt::Display for ErroDeCaptura {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Arquivo(e) => write!(f, "não gravei a captura: {e}"),
            Self::Png(e) => write!(f, "não codifiquei o PNG: {e}"),
        }
    }
}

impl std::error::Error for ErroDeCaptura {}

/// Grava a imagem em `caminho`: PPM (P6) se a extensão for `.ppm`, PNG nos demais casos.
pub fn gravar(imagem: &egui::ColorImage, caminho: &Path) -> Result<(), ErroDeCaptura> {
    let [largura, altura] = imagem.size;
    let mut rgb = Vec::with_capacity(largura * altura * 3);
    for p in &imagem.pixels {
        rgb.extend_from_slice(&[p.r(), p.g(), p.b()]);
    }
    let ppm = caminho
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("ppm"));
    if ppm {
        let mut bytes = format!("P6\n{largura} {altura}\n255\n").into_bytes();
        bytes.extend_from_slice(&rgb);
        return std::fs::write(caminho, bytes).map_err(ErroDeCaptura::Arquivo);
    }
    let arquivo = std::fs::File::create(caminho).map_err(ErroDeCaptura::Arquivo)?;
    let mut codificador = png::Encoder::new(
        std::io::BufWriter::new(arquivo),
        largura as u32,
        altura as u32,
    );
    codificador.set_color(png::ColorType::Rgb);
    codificador.set_depth(png::BitDepth::Eight);
    let mut escritor = codificador
        .write_header()
        .map_err(|e| ErroDeCaptura::Png(e.to_string()))?;
    escritor
        .write_image_data(&rgb)
        .map_err(|e| ErroDeCaptura::Png(e.to_string()))
}

/// Envolve a casca: prepara a cena no primeiro quadro, pede a captura no quadro configurado,
/// grava e fecha.
struct Capturadora<A: AppCasca, F> {
    casca: Casca<A>,
    opcoes: OpcoesDeCaptura,
    preparar_cena: F,
    quadros: u32,
    ponteiro: Option<egui::Pos2>,
    t0: Option<f64>,
    pediu: bool,
}

impl<A: AppCasca, F> fmt::Debug for Capturadora<A, F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Capturadora")
            .field("opcoes", &self.opcoes)
            .field("quadros", &self.quadros)
            .finish_non_exhaustive()
    }
}

impl<A, F> eframe::App for Capturadora<A, F>
where
    A: AppCasca,
    F: FnMut(&mut Casca<A>, &egui::Context, &str),
{
    fn raw_input_hook(&mut self, ctx: &egui::Context, raw_input: &mut egui::RawInput) {
        // Só move o ponteiro se ele não estiver lá: movimento a cada quadro o impediria de
        // ficar "parado", e a dica só abre com ele parado.
        if let Some(pos) = self.ponteiro
            && self.quadros >= 2
            && ctx.input(|i| i.pointer.latest_pos()) != Some(pos)
        {
            raw_input.events.push(egui::Event::PointerMoved(pos));
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.quadros == 1 {
            (self.preparar_cena)(&mut self.casca, &ctx, &self.opcoes.cena);
            if self.ponteiro.is_none() {
                self.ponteiro = ctx
                    .data(|d| d.get_temp::<egui::Pos2>(egui::Id::new("bancada_captura_ponteiro")));
            }
        }
        eframe::App::ui(&mut self.casca, ui, frame);
        self.quadros += 1;
        let Some(caminho) = &self.opcoes.saida else {
            return;
        };
        let agora = ctx.input(|i| i.time);
        let t0 = *self.t0.get_or_insert(agora);
        let pronto = if self.ponteiro.is_some() {
            agora - t0 > ESPERA_PONTEIRO
        } else {
            self.quadros == self.opcoes.quadro
        };
        if pronto && !self.pediu {
            self.pediu = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let imagem = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = imagem {
            if let Err(erro) = gravar(&img, caminho) {
                eprintln!("{erro}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }

    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        eframe::App::clear_color(&self.casca, visuals)
    }
}

/// Abre a janela com a casca, prepara a cena (`preparar_cena(casca, ctx, nome_da_cena)`, no
/// primeiro quadro), e, se `opcoes.saida` existir, grava a captura e fecha.
pub fn executar_com_captura<A, F>(
    casca: Casca<A>,
    opcoes: OpcoesDeCaptura,
    preparar_cena: F,
) -> eframe::Result
where
    A: AppCasca + 'static,
    F: FnMut(&mut Casca<A>, &egui::Context, &str) + 'static,
{
    let viewport =
        egui::ViewportBuilder::default().with_inner_size([opcoes.largura, opcoes.altura]);
    let titulo = casca.estado.titulo.clone();
    let nativas = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        &titulo,
        nativas,
        Box::new(move |_cc| {
            Ok(Box::new(Capturadora {
                ponteiro: opcoes.ponteiro,
                t0: None,
                pediu: false,
                casca,
                opcoes,
                preparar_cena,
                quadros: 0,
            }))
        }),
    )
}
