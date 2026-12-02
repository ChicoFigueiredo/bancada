//! Serviços da plataforma que o egui não cobre: área de transferência sob demanda e diálogos de
//! abrir e salvar arquivo. O app os usa por [`plataforma`] (só com o `egui::Context`) e a casca
//! os recebe por [`crate::ConfigCasca::plataforma`], para um teste trocar o sistema real por
//! [`PlataformaEmMemoria`].
//!
//! Quem não configura nada recebe [`plataforma_padrao`]: a [`PlataformaNativa`] (arboard e rfd)
//! no desktop com a feature `plataforma-nativa` (ligada por padrão), a [`PlataformaWeb`] no
//! wasm e a [`PlataformaNula`] nos demais casos.
//!
//! Os métodos são **síncronos** e podem bloquear o quadro (um diálogo de arquivo é modal). Em
//! todos, "não deu" (cancelado pelo usuário, sem suporte ou erro de E/S) é `false` ou `None`;
//! a Plataforma não distingue os casos.

use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

/// Um filtro dos diálogos de arquivo: nome mostrado e extensões sem o ponto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FiltroArquivo {
    pub nome: String,
    pub extensoes: Vec<String>,
}

impl FiltroArquivo {
    /// `FiltroArquivo::novo("Caderno", &["mdnb", "json"])`.
    pub fn novo(nome: impl Into<String>, extensoes: &[&str]) -> Self {
        Self {
            nome: nome.into(),
            extensoes: extensoes.iter().map(|e| (*e).to_owned()).collect(),
        }
    }
}

/// O que a casca pede ao sistema. Implemente para trocar o sistema real (testes, outro
/// ambiente gráfico). `Send + Sync` porque o `egui::Context` guarda a Plataforma.
pub trait Plataforma: Send + Sync + fmt::Debug {
    /// Copia o texto para a área de transferência. `false` se não foi possível.
    fn copiar_texto(&self, texto: &str) -> bool;

    /// Lê o texto da área de transferência agora, sob demanda. `None` se vazia, sem texto ou
    /// sem suporte. É o caminho de atalhos como Ctrl+Alt+V, que o egui não entrega como
    /// `Event::Paste` com o texto que o app quer.
    fn ler_texto(&self) -> Option<String>;

    /// Abre o diálogo de escolher um arquivo e o lê. Devolve o nome do arquivo (sem a pasta) e
    /// os bytes, ou `None` se cancelou ou falhou.
    fn abrir_arquivo(&self, filtros: &[FiltroArquivo]) -> Option<(String, Vec<u8>)>;

    /// Abre o diálogo de salvar com o nome sugerido e grava os bytes. Devolve o caminho
    /// escolhido (no web, o nome do arquivo baixado), ou `None` se cancelou ou falhou.
    fn salvar_arquivo(
        &self,
        nome_sugerido: &str,
        bytes: &[u8],
        filtros: &[FiltroArquivo],
    ) -> Option<String>;
}

/// Sem nada disponível: não copia, não lê, não abre e não salva.
#[derive(Debug, Default, Clone, Copy)]
pub struct PlataformaNula;

impl Plataforma for PlataformaNula {
    fn copiar_texto(&self, _texto: &str) -> bool {
        false
    }
    fn ler_texto(&self) -> Option<String> {
        None
    }
    fn abrir_arquivo(&self, _filtros: &[FiltroArquivo]) -> Option<(String, Vec<u8>)> {
        None
    }
    fn salvar_arquivo(
        &self,
        _nome_sugerido: &str,
        _bytes: &[u8],
        _filtros: &[FiltroArquivo],
    ) -> Option<String> {
        None
    }
}

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Debug, Default)]
struct EstadoEmMemoria {
    area: Option<String>,
    a_abrir: Option<(String, Vec<u8>)>,
    salvos: Vec<(String, Vec<u8>)>,
    filtros_vistos: Vec<Vec<FiltroArquivo>>,
}

/// Plataforma de mentira para testes: tudo fica na memória. O teste guarda um `Arc` dela para
/// preparar e conferir:
///
/// ```
/// use std::sync::Arc;
/// use bancada_casca::plataforma::{Plataforma, PlataformaEmMemoria};
///
/// let mem = Arc::new(PlataformaEmMemoria::nova().com_texto("colado"));
/// let p: Arc<dyn Plataforma> = mem.clone(); // vai para `ConfigCasca::plataforma(p)`
/// assert_eq!(p.ler_texto().as_deref(), Some("colado"));
/// assert!(p.copiar_texto("copiado"));
/// assert_eq!(mem.texto().as_deref(), Some("copiado"));
/// ```
#[derive(Debug, Default)]
pub struct PlataformaEmMemoria {
    estado: Mutex<EstadoEmMemoria>,
}

impl PlataformaEmMemoria {
    pub fn nova() -> Self {
        Self::default()
    }

    /// Começa com este texto na área de transferência.
    pub fn com_texto(self, texto: impl Into<String>) -> Self {
        travar(&self.estado).area = Some(texto.into());
        self
    }

    /// O próximo `abrir_arquivo` devolve este arquivo (uma vez; depois, `None`, como um
    /// cancelamento).
    pub fn com_arquivo_para_abrir(self, nome: impl Into<String>, bytes: Vec<u8>) -> Self {
        travar(&self.estado).a_abrir = Some((nome.into(), bytes));
        self
    }

    /// O texto que está na área de transferência.
    pub fn texto(&self) -> Option<String> {
        travar(&self.estado).area.clone()
    }

    /// Os arquivos salvos, na ordem: (nome sugerido, bytes).
    pub fn salvos(&self) -> Vec<(String, Vec<u8>)> {
        travar(&self.estado).salvos.clone()
    }

    /// Os filtros de cada diálogo aberto (abrir e salvar), na ordem.
    pub fn filtros_vistos(&self) -> Vec<Vec<FiltroArquivo>> {
        travar(&self.estado).filtros_vistos.clone()
    }
}

impl Plataforma for PlataformaEmMemoria {
    fn copiar_texto(&self, texto: &str) -> bool {
        travar(&self.estado).area = Some(texto.to_owned());
        true
    }

    fn ler_texto(&self) -> Option<String> {
        travar(&self.estado).area.clone().filter(|t| !t.is_empty())
    }

    fn abrir_arquivo(&self, filtros: &[FiltroArquivo]) -> Option<(String, Vec<u8>)> {
        let mut e = travar(&self.estado);
        e.filtros_vistos.push(filtros.to_vec());
        e.a_abrir.take()
    }

    fn salvar_arquivo(
        &self,
        nome_sugerido: &str,
        bytes: &[u8],
        filtros: &[FiltroArquivo],
    ) -> Option<String> {
        let mut e = travar(&self.estado);
        e.filtros_vistos.push(filtros.to_vec());
        e.salvos.push((nome_sugerido.to_owned(), bytes.to_vec()));
        Some(nome_sugerido.to_owned())
    }
}

/// A Plataforma que a casca usa quando o app não configura outra.
///
/// Uma instância só por processo (a área de transferência do X11 precisa de um dono vivo).
pub fn plataforma_padrao() -> Arc<dyn Plataforma> {
    static PADRAO: OnceLock<Arc<dyn Plataforma>> = OnceLock::new();
    Arc::clone(PADRAO.get_or_init(|| {
        #[cfg(all(feature = "plataforma-nativa", not(target_arch = "wasm32")))]
        {
            Arc::new(PlataformaNativa::nova())
        }
        #[cfg(target_arch = "wasm32")]
        {
            Arc::new(PlataformaWeb)
        }
        #[cfg(all(not(feature = "plataforma-nativa"), not(target_arch = "wasm32")))]
        {
            Arc::new(PlataformaNula)
        }
    }))
}

fn id_no_contexto() -> egui::Id {
    egui::Id::new("bancada-casca.plataforma")
}

/// A Plataforma da casca, para o app usar de dentro do desenho ou de `ao_executar`, só com o
/// `egui::Context`. Fora de uma casca (sem nenhum quadro desenhado) devolve a padrão.
///
/// ```ignore
/// // Ação com atalho Ctrl+Alt+V: cola o texto da área de transferência no ponto atual.
/// fn ao_executar(&mut self, ctx: &egui::Context, id: &str) {
///     if id == "editar.colar-especial" {
///         if let Some(texto) = bancada_casca::plataforma(ctx).ler_texto() {
///             self.inserir(&texto);
///         }
///     }
/// }
/// ```
pub fn plataforma(ctx: &egui::Context) -> Arc<dyn Plataforma> {
    ctx.data(|d| d.get_temp::<Arc<dyn Plataforma>>(id_no_contexto()))
        .unwrap_or_else(plataforma_padrao)
}

pub(crate) fn publicar(ctx: &egui::Context, p: &Arc<dyn Plataforma>) {
    ctx.data_mut(|d| d.insert_temp(id_no_contexto(), Arc::clone(p)));
}

#[cfg(all(feature = "plataforma-nativa", not(target_arch = "wasm32")))]
pub use nativa::PlataformaNativa;

#[cfg(all(feature = "plataforma-nativa", not(target_arch = "wasm32")))]
mod nativa {
    use super::{FiltroArquivo, Mutex, Plataforma, travar};
    use std::fmt;

    /// Área de transferência pelo `arboard` e diálogos pelo `rfd` (no Linux, pelo portal XDG).
    pub struct PlataformaNativa {
        /// Criada na primeira vez e mantida: no X11 o texto copiado some quando o `Clipboard`
        /// que o serve é descartado.
        area: Mutex<Option<arboard::Clipboard>>,
    }

    impl fmt::Debug for PlataformaNativa {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("PlataformaNativa").finish_non_exhaustive()
        }
    }

    impl Default for PlataformaNativa {
        fn default() -> Self {
            Self::nova()
        }
    }

    impl PlataformaNativa {
        pub fn nova() -> Self {
            Self {
                area: Mutex::new(None),
            }
        }

        fn com_area<T>(&self, f: impl FnOnce(&mut arboard::Clipboard) -> Option<T>) -> Option<T> {
            let mut guarda = travar(&self.area);
            if guarda.is_none() {
                *guarda = arboard::Clipboard::new().ok();
            }
            guarda.as_mut().and_then(f)
        }
    }

    fn dialogo(filtros: &[FiltroArquivo]) -> rfd::FileDialog {
        filtros.iter().fold(rfd::FileDialog::new(), |d, f| {
            d.add_filter(&f.nome, &f.extensoes)
        })
    }

    impl Plataforma for PlataformaNativa {
        fn copiar_texto(&self, texto: &str) -> bool {
            self.com_area(|c| c.set_text(texto.to_owned()).ok())
                .is_some()
        }

        fn ler_texto(&self) -> Option<String> {
            self.com_area(|c| c.get_text().ok())
                .filter(|t| !t.is_empty())
        }

        fn abrir_arquivo(&self, filtros: &[FiltroArquivo]) -> Option<(String, Vec<u8>)> {
            let caminho = dialogo(filtros).pick_file()?;
            let bytes = std::fs::read(&caminho).ok()?;
            let nome = caminho.file_name()?.to_string_lossy().into_owned();
            Some((nome, bytes))
        }

        fn salvar_arquivo(
            &self,
            nome_sugerido: &str,
            bytes: &[u8],
            filtros: &[FiltroArquivo],
        ) -> Option<String> {
            let caminho = dialogo(filtros).set_file_name(nome_sugerido).save_file()?;
            std::fs::write(&caminho, bytes).ok()?;
            Some(caminho.to_string_lossy().into_owned())
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use web::PlataformaWeb;

#[cfg(target_arch = "wasm32")]
mod web {
    use super::{FiltroArquivo, Plataforma};
    use eframe::wasm_bindgen::JsCast as _;

    /// A Plataforma do navegador. Só `salvar_arquivo` funciona: baixa o arquivo (o navegador
    /// escolhe a pasta e devolve o nome sugerido). A área de transferência e o diálogo de abrir
    /// arquivo do navegador são assíncronos e pedem permissão, então a leitura devolve `None` e
    /// a cópia `false`; Ctrl+C e Ctrl+V dos campos de texto continuam sendo do egui.
    #[derive(Debug, Default, Clone, Copy)]
    pub struct PlataformaWeb;

    fn baixar(nome: &str, bytes: &[u8]) -> Option<()> {
        let partes = js_sys::Array::new();
        partes.push(&js_sys::Uint8Array::from(bytes));
        let opcoes = web_sys::BlobPropertyBag::new();
        opcoes.set_type("application/octet-stream");
        let blob = web_sys::Blob::new_with_u8_array_sequence_and_options(&partes, &opcoes).ok()?;
        let url = web_sys::Url::create_object_url_with_blob(&blob).ok()?;
        let documento = web_sys::window()?.document()?;
        let ancora = documento
            .create_element("a")
            .ok()?
            .dyn_into::<web_sys::HtmlAnchorElement>()
            .ok()?;
        ancora.set_href(&url);
        ancora.set_download(nome);
        ancora.click();
        let _ = web_sys::Url::revoke_object_url(&url);
        Some(())
    }

    impl Plataforma for PlataformaWeb {
        fn copiar_texto(&self, _texto: &str) -> bool {
            false
        }

        fn ler_texto(&self) -> Option<String> {
            None
        }

        fn abrir_arquivo(&self, _filtros: &[FiltroArquivo]) -> Option<(String, Vec<u8>)> {
            None
        }

        fn salvar_arquivo(
            &self,
            nome_sugerido: &str,
            bytes: &[u8],
            _filtros: &[FiltroArquivo],
        ) -> Option<String> {
            baixar(nome_sugerido, bytes).map(|()| nome_sugerido.to_owned())
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn nula_nao_faz_nada() {
        let p = PlataformaNula;
        assert!(!p.copiar_texto("x"));
        assert_eq!(p.ler_texto(), None);
        assert_eq!(p.abrir_arquivo(&[]), None);
        assert_eq!(p.salvar_arquivo("a.txt", b"x", &[]), None);
    }

    #[test]
    fn em_memoria_copia_le_abre_uma_vez_e_salva() {
        let p = PlataformaEmMemoria::nova().com_arquivo_para_abrir("a.json", b"{}".to_vec());
        assert_eq!(p.ler_texto(), None, "área vazia");
        assert!(p.copiar_texto("oi"));
        assert_eq!(p.ler_texto().as_deref(), Some("oi"));
        let filtro = FiltroArquivo::novo("JSON", &["json"]);
        assert_eq!(
            p.abrir_arquivo(std::slice::from_ref(&filtro)),
            Some(("a.json".to_owned(), b"{}".to_vec()))
        );
        assert_eq!(p.abrir_arquivo(&[]), None, "o segundo é um cancelamento");
        assert_eq!(
            p.salvar_arquivo("saida.json", b"[1]", std::slice::from_ref(&filtro)),
            Some("saida.json".to_owned())
        );
        assert_eq!(p.salvos(), vec![("saida.json".to_owned(), b"[1]".to_vec())]);
        assert_eq!(
            p.filtros_vistos(),
            vec![vec![filtro.clone()], vec![], vec![filtro]]
        );
    }

    #[test]
    fn fora_de_uma_casca_o_contexto_devolve_a_padrao() {
        let ctx = egui::Context::default();
        let _ = plataforma(&ctx);
        let mem: Arc<dyn Plataforma> = Arc::new(PlataformaEmMemoria::nova().com_texto("t"));
        publicar(&ctx, &mem);
        assert_eq!(plataforma(&ctx).ler_texto().as_deref(), Some("t"));
    }
}
