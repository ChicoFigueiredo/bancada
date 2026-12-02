//! Preferências gravadas pela própria casca (opt-in): arquivo JSON, gravação com debounce e o
//! tamanho/posição da janela. Quem não liga [`ConfigCasca::arquivo_de_preferencias`] segue como
//! antes: a casca só chama `AppCasca::ao_mudar_preferencias` e o app grava onde quiser.
//!
//! [`ConfigCasca::arquivo_de_preferencias`]: crate::casca::ConfigCasca::arquivo_de_preferencias

use crate::casca::Preferencias;
use crate::navegacao::Rota;
use std::io;
use std::path::{Path, PathBuf};

/// Quanto tempo (s) uma mudança fica quieta antes de ser gravada ou assentada.
pub const ESPERA_DA_GRAVACAO: f64 = 0.6;

/// Tamanho, posição e estado da janela do sistema, em pixels lógicos (os que o
/// `ViewportBuilder` espera), sem o zoom do egui. O tamanho e a posição são os da janela
/// restaurada, mesmo com ela maximizada.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct JanelaSalva {
    pub largura: f32,
    pub altura: f32,
    /// Posição do canto da janela na tela. Fica de fora onde o sistema não informa (Wayland).
    #[serde(default)]
    pub x: Option<f32>,
    #[serde(default)]
    pub y: Option<f32>,
    #[serde(default)]
    pub maximizada: bool,
}

impl JanelaSalva {
    /// Serve para abrir a janela? Descarta tamanho absurdo ou arquivo editado à mão.
    pub fn valida(&self) -> bool {
        let ok = |v: f32, min: f32| v.is_finite() && (min..=20_000.0).contains(&v);
        ok(self.largura, 200.0) && ok(self.altura, 150.0)
    }

    /// A posição, se existe e é plausível (uma janela salva num monitor que sumiu não deve
    /// abrir fora da tela: o sistema posiciona).
    pub fn posicao(&self) -> Option<[f32; 2]> {
        let (x, y) = (self.x?, self.y?);
        let ok = |v: f32| v.is_finite() && (-10_000.0..=20_000.0).contains(&v);
        (ok(x) && ok(y)).then_some([x, y])
    }

    /// Aplica ao `ViewportBuilder` da janela.
    pub fn aplicar(&self, mut viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
        if !self.valida() {
            return viewport;
        }
        viewport = viewport.with_inner_size([self.largura, self.altura]);
        if let Some(pos) = self.posicao() {
            viewport = viewport.with_position(pos);
        }
        if self.maximizada {
            viewport = viewport.with_maximized(true);
        }
        viewport
    }
}

/// Um valor que só "assenta" depois de ficar parado por `espera` segundos: a janela mudando de
/// tamanho a cada quadro não vira uma gravação por quadro.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Assentamento<T> {
    assentado: Option<T>,
    candidato: Option<(T, f64)>,
}

impl<T> Default for Assentamento<T> {
    fn default() -> Self {
        Self {
            assentado: None,
            candidato: None,
        }
    }
}

impl<T: Clone + PartialEq> Assentamento<T> {
    pub(crate) fn com(valor: Option<T>) -> Self {
        Self {
            assentado: valor,
            candidato: None,
        }
    }

    pub(crate) fn assentado(&self) -> Option<&T> {
        self.assentado.as_ref()
    }

    /// Há um valor novo esperando assentar.
    pub(crate) fn pendente(&self) -> bool {
        self.candidato.is_some()
    }

    /// Um quadro: o valor visto agora e a hora (s). Devolve `true` no quadro em que um valor
    /// novo assenta.
    pub(crate) fn observar(&mut self, visto: T, agora: f64, espera: f64) -> bool {
        if self.assentado.as_ref() == Some(&visto) {
            self.candidato = None;
            return false;
        }
        match &mut self.candidato {
            Some((c, _)) if *c == visto => {}
            outro => *outro = Some((visto, agora)),
        }
        match self.candidato.take() {
            Some((c, desde)) if agora - desde >= espera => {
                self.assentado = Some(c);
                true
            }
            pendente => {
                self.candidato = pendente;
                false
            }
        }
    }
}

/// `<config>/<id_app>/casca.json`: `$XDG_CONFIG_HOME`, senão `~/.config` (no Windows,
/// `%APPDATA%`). `None` se nenhuma das variáveis existe ou o id é vazio ou tem separador.
pub fn caminho_padrao(id_app: &str) -> Option<PathBuf> {
    if id_app.is_empty() || id_app.contains(['/', '\\']) || id_app.starts_with('.') {
        return None;
    }
    // No web não há pasta de configuração: o "caminho" é a chave do `localStorage`.
    #[cfg(target_arch = "wasm32")]
    return Some(Path::new(id_app).join("casca.json"));
    #[cfg(not(target_arch = "wasm32"))]
    caminho_padrao_do_sistema(id_app)
}

#[cfg(not(target_arch = "wasm32"))]
fn caminho_padrao_do_sistema(id_app: &str) -> Option<PathBuf> {
    let var = |n: &str| {
        std::env::var_os(n)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = var("XDG_CONFIG_HOME")
        .or_else(|| var("HOME").map(|h| h.join(".config")))
        .or_else(|| var("APPDATA"))?;
    Some(base.join(id_app).join("casca.json"))
}

/// Lê o arquivo. Ausente, ilegível ou corrompido vale `None` (a janela abre com o padrão);
/// campos que faltam (arquivo de versão antiga) ficam no padrão. No web, o "arquivo" é a
/// chave do `localStorage` com este nome.
pub fn ler_arquivo(caminho: &Path) -> Option<Preferencias> {
    let texto = ler_texto(caminho)?;
    serde_json::from_str(&texto).ok()
}

/// Grava de forma atômica (arquivo temporário ao lado e `rename`), criando a pasta. No web,
/// grava no `localStorage`.
pub fn gravar_arquivo(caminho: &Path, preferencias: &Preferencias) -> io::Result<()> {
    let texto = serde_json::to_string_pretty(preferencias).map_err(io::Error::other)?;
    gravar_texto(caminho, &texto)
}

#[cfg(not(target_arch = "wasm32"))]
fn ler_texto(caminho: &Path) -> Option<String> {
    std::fs::read_to_string(caminho).ok()
}

#[cfg(not(target_arch = "wasm32"))]
fn gravar_texto(caminho: &Path, texto: &str) -> io::Result<()> {
    if let Some(pasta) = caminho.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(pasta)?;
    }
    let mut tmp = caminho.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, caminho).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}

#[cfg(target_arch = "wasm32")]
fn armazenamento_local() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(target_arch = "wasm32")]
fn ler_texto(caminho: &Path) -> Option<String> {
    armazenamento_local()?
        .get_item(&caminho.to_string_lossy())
        .ok()
        .flatten()
}

#[cfg(target_arch = "wasm32")]
fn gravar_texto(caminho: &Path, texto: &str) -> io::Result<()> {
    let armazenamento = armazenamento_local()
        .ok_or_else(|| io::Error::other("localStorage indisponível neste navegador"))?;
    armazenamento
        .set_item(&caminho.to_string_lossy(), texto)
        .map_err(|_| io::Error::other("o navegador recusou gravar no localStorage"))
}

/// O que a casca guarda para as preferências opt-in.
#[derive(Debug)]
pub(crate) struct Persistencia {
    pub arquivo: Option<PathBuf>,
    pub restaurar_rota: bool,
    pub lembrar_janela: bool,
    pub acompanhar_zoom: bool,
    /// Rota lida do arquivo, a abrir no primeiro quadro (o app é avisado por `ao_abrir_rota`).
    pub rota_a_restaurar: Option<Rota>,
    pub janela: Assentamento<JanelaSalva>,
    /// O que está no arquivo (ou foi lido dele) agora.
    pub gravado: Option<Preferencias>,
    /// O que se viu no quadro anterior, para recomeçar a espera a cada mudança.
    pub visto: Option<Preferencias>,
    /// Desde quando (s) a mudança por gravar está quieta.
    pub sujo_desde: Option<f64>,
    /// O último erro de gravação, para o app mostrar se quiser.
    pub erro: Option<String>,
}

impl Persistencia {
    pub(crate) fn nova() -> Self {
        Self {
            arquivo: None,
            restaurar_rota: false,
            lembrar_janela: false,
            acompanhar_zoom: true,
            rota_a_restaurar: None,
            janela: Assentamento::default(),
            gravado: None,
            visto: None,
            sujo_desde: None,
            erro: None,
        }
    }

    /// Um quadro: marca sujo se `agora` difere do que está no arquivo e grava quando a mudança
    /// ficou quieta por [`ESPERA_DA_GRAVACAO`] (ou de imediato com `forcar`). Devolve `true` se
    /// ainda há gravação pendente (o chamador pede novo quadro).
    pub(crate) fn gravar_se_preciso(
        &mut self,
        agora: &Preferencias,
        hora: f64,
        forcar: bool,
    ) -> bool {
        let Some(caminho) = self.arquivo.clone() else {
            return false;
        };
        if self.gravado.as_ref() == Some(agora) {
            self.sujo_desde = None;
            return false;
        }
        if self.visto.as_ref() != Some(agora) {
            self.visto = Some(agora.clone());
            self.sujo_desde = Some(hora);
        }
        let desde = *self.sujo_desde.get_or_insert(hora);
        if !forcar && hora - desde < ESPERA_DA_GRAVACAO {
            return true;
        }
        match gravar_arquivo(&caminho, agora) {
            Ok(()) => self.erro = None,
            Err(e) => self.erro = Some(format!("{}: {e}", caminho.display())),
        }
        // Mesmo com erro: não insiste a cada quadro; tenta de novo na próxima mudança.
        self.gravado = Some(agora.clone());
        self.sujo_desde = None;
        false
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn janela(l: f32) -> JanelaSalva {
        JanelaSalva {
            largura: l,
            altura: 700.0,
            x: Some(10.0),
            y: Some(20.0),
            maximizada: false,
        }
    }

    #[test]
    fn assenta_so_depois_de_ficar_quieto() {
        let mut a = Assentamento::default();
        assert!(!a.observar(janela(900.0), 0.0, 0.5));
        assert!(a.pendente());
        // Muda de novo antes da espera: recomeça a contagem.
        assert!(!a.observar(janela(910.0), 0.3, 0.5));
        assert!(!a.observar(janela(910.0), 0.7, 0.5));
        assert!(a.observar(janela(910.0), 0.9, 0.5));
        assert_eq!(a.assentado(), Some(&janela(910.0)));
        assert!(!a.pendente());
        // O mesmo valor depois de assentado não faz nada.
        assert!(!a.observar(janela(910.0), 5.0, 0.5));
    }

    #[test]
    fn voltar_ao_valor_assentado_cancela_a_espera() {
        let mut a = Assentamento::com(Some(janela(900.0)));
        assert!(!a.observar(janela(950.0), 0.0, 0.5));
        assert!(a.pendente());
        assert!(!a.observar(janela(900.0), 0.2, 0.5));
        assert!(!a.pendente());
    }

    #[test]
    fn janela_invalida_nao_abre_a_janela() {
        let mut j = janela(5.0);
        assert!(!j.valida());
        j = janela(f32::NAN);
        assert!(!j.valida());
        assert!(janela(1000.0).valida());
        let mut longe = janela(1000.0);
        longe.x = Some(1.0e9);
        assert_eq!(longe.posicao(), None);
        assert_eq!(janela(1000.0).posicao(), Some([10.0, 20.0]));
    }

    #[test]
    fn caminho_padrao_recusa_id_perigoso() {
        assert_eq!(caminho_padrao(""), None);
        assert_eq!(caminho_padrao("../x"), None);
        assert_eq!(caminho_padrao("a/b"), None);
    }
}
