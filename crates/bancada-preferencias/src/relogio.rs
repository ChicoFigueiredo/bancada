//! Relógio injetável e debounce.

use std::fmt;
use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};

/// Fonte de tempo (milissegundos desde a época Unix). Injetável para testar sem dormir.
pub trait Relogio: Send + Sync + fmt::Debug {
    /// Agora, em ms desde 1970-01-01 UTC.
    fn agora_ms(&self) -> i64;
}

/// Relógio do sistema (no wasm, `Date.now()`).
#[derive(Debug, Clone, Copy, Default)]
pub struct RelogioDoSistema;

impl Relogio for RelogioDoSistema {
    #[cfg(not(target_arch = "wasm32"))]
    fn agora_ms(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
    }

    #[cfg(target_arch = "wasm32")]
    #[allow(clippy::cast_possible_truncation)]
    fn agora_ms(&self) -> i64 {
        js_sys::Date::now() as i64
    }
}

/// Relógio manual, para testes: só anda quando mandado. Clones compartilham o mesmo tempo.
#[derive(Debug, Clone, Default)]
pub struct RelogioManual(Arc<AtomicI64>);

impl RelogioManual {
    /// Começa em `inicio_ms`.
    #[must_use]
    pub fn novo(inicio_ms: i64) -> Self {
        Self(Arc::new(AtomicI64::new(inicio_ms)))
    }

    /// Avança `ms`.
    pub fn avancar(&self, ms: i64) {
        self.0.fetch_add(ms, Ordering::SeqCst);
    }

    /// Fixa o tempo.
    pub fn definir(&self, ms: i64) {
        self.0.store(ms, Ordering::SeqCst);
    }
}

impl Relogio for RelogioManual {
    fn agora_ms(&self) -> i64 {
        self.0.load(Ordering::SeqCst)
    }
}

/// Atraso mínimo permitido do debounce (ms).
pub const ATRASO_MINIMO_MS: u32 = 300;
/// Atraso máximo permitido do debounce (ms).
pub const ATRASO_MAXIMO_MS: u32 = 600;
/// Atraso padrão do debounce (ms).
pub const ATRASO_PADRAO_MS: u32 = 450;
/// Mesmo com alterações contínuas, grava no máximo depois disto (ms): evita inanição.
pub const ESPERA_MAXIMA_MS: i64 = 2_000;

/// Política de debounce: o atraso fica sempre entre 300 e 600 ms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoliticaDeDebounce {
    atraso_ms: u32,
}

impl PoliticaDeDebounce {
    /// Política com `atraso_ms` limitado a 300..=600.
    #[must_use]
    pub fn nova(atraso_ms: u32) -> Self {
        Self {
            atraso_ms: atraso_ms.clamp(ATRASO_MINIMO_MS, ATRASO_MAXIMO_MS),
        }
    }

    /// O atraso efetivo.
    #[must_use]
    pub const fn atraso_ms(&self) -> u32 {
        self.atraso_ms
    }
}

impl Default for PoliticaDeDebounce {
    fn default() -> Self {
        Self::nova(ATRASO_PADRAO_MS)
    }
}

/// Agenda a gravação: cada alteração empurra o prazo; o fim de um gesto o antecipa para já.
#[derive(Debug, Clone)]
pub struct Debounce {
    politica: PoliticaDeDebounce,
    relogio: Arc<dyn Relogio>,
    primeiro_toque: Option<i64>,
    prazo: Option<i64>,
}

impl Debounce {
    /// Novo agendador sem nada pendente.
    #[must_use]
    pub fn novo(politica: PoliticaDeDebounce, relogio: Arc<dyn Relogio>) -> Self {
        Self {
            politica,
            relogio,
            primeiro_toque: None,
            prazo: None,
        }
    }

    /// Houve uma alteração: o prazo vira agora + atraso (limitado pela espera máxima).
    pub fn tocar(&mut self) {
        let agora = self.relogio.agora_ms();
        let primeiro = *self.primeiro_toque.get_or_insert(agora);
        let prazo = (agora + i64::from(self.politica.atraso_ms)).min(primeiro + ESPERA_MAXIMA_MS);
        self.prazo = Some(prazo);
    }

    /// Fim de um gesto (soltar o slider): deve gravar já.
    pub fn tocar_agora(&mut self) {
        let agora = self.relogio.agora_ms();
        self.primeiro_toque.get_or_insert(agora);
        self.prazo = Some(agora);
    }

    /// Já passou do prazo?
    #[must_use]
    pub fn devido(&self) -> bool {
        self.prazo.is_some_and(|p| self.relogio.agora_ms() >= p)
    }

    /// Há algo agendado?
    #[must_use]
    pub fn agendado(&self) -> bool {
        self.prazo.is_some()
    }

    /// Instante (ms) em que fica devido; a UI pode pedir um redesenho até lá.
    #[must_use]
    pub fn prazo_ms(&self) -> Option<i64> {
        self.prazo
    }

    /// Descarta o agendamento (depois de gravar).
    pub fn limpar(&mut self) {
        self.primeiro_toque = None;
        self.prazo = None;
    }

    /// A política em uso.
    #[must_use]
    pub const fn politica(&self) -> PoliticaDeDebounce {
        self.politica
    }
}
