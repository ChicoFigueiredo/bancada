//! Busca por digitação (type-ahead) com o debounce do Design System.

use super::{Linha, normalizar};
use egui::{Context, Event, Ui};
use std::time::Duration;

/// Tempo sem digitar depois do qual a busca recomeça do zero, em segundos.
const REINICIO_S: f64 = 1.0;

/// O debounce de busca do Design System (`interacao.busca_debounce_ms`), em milissegundos.
#[must_use]
pub fn debounce_ms() -> u32 {
    bancada_design::fonte_embutida().interacao.busca_debounce_ms
}

/// O texto digitado e quando; a busca só se aplica `debounce_ms` depois da última tecla.
#[derive(Debug, Clone, Default)]
pub(crate) struct BuscaDigitada {
    buffer: String,
    ultima: f64,
    aplicada: bool,
}

impl BuscaDigitada {
    /// Junta o texto digitado neste quadro (eventos `Text`).
    pub fn alimentar(&mut self, ui: &Ui) {
        let agora = ui.input(|i| i.time);
        let digitado: String = ui.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    Event::Text(t) if !t.chars().all(char::is_control) => Some(t.as_str()),
                    _ => None,
                })
                .collect()
        });
        // O espaço é de quem escolhe; só é busca no meio de uma palavra.
        if digitado.is_empty() || (digitado.trim().is_empty() && self.buffer.is_empty()) {
            return;
        }
        if agora - self.ultima > REINICIO_S {
            self.buffer.clear();
        }
        self.buffer.push_str(&digitado);
        self.ultima = agora;
        self.aplicada = false;
    }

    /// A busca pronta (passado o debounce desde a última tecla), uma vez por digitação.
    pub fn pronta(&mut self, ctx: &Context) -> Option<String> {
        if self.aplicada || self.buffer.is_empty() {
            return None;
        }
        let agora = ctx.input(|i| i.time);
        let espera = f64::from(debounce_ms()) / 1000.0;
        if agora - self.ultima >= espera {
            self.aplicada = true;
            Some(self.buffer.clone())
        } else {
            ctx.request_repaint_after(Duration::from_secs_f64(
                (espera - (agora - self.ultima)).max(0.0),
            ));
            None
        }
    }

    /// Há texto sendo digitado (para o espaço não escolher no meio da palavra).
    pub fn digitando(&self, agora: f64) -> bool {
        !self.buffer.is_empty() && agora - self.ultima <= REINICIO_S
    }
}

/// A primeira linha habilitada, a partir de `depois` (circular), cujo rótulo começa por `busca`.
pub(crate) fn achar<Id>(linhas: &[Linha<Id>], busca: &str, depois: Option<usize>) -> Option<usize> {
    let q = normalizar(busca);
    let n = linhas.len();
    if n == 0 || q.is_empty() {
        return None;
    }
    // Letra repetida ("aaa") circula entre as que começam por ela; senão começa na atual.
    let repetida = q.chars().count() > 1 && q.chars().all(|c| q.starts_with(c));
    let (q, saltar) = if repetida {
        (q.chars().take(1).collect::<String>(), 1)
    } else {
        (q, 0)
    };
    let inicio = depois.map_or(0, |d| d + saltar) % n;
    (0..n)
        .map(|k| (inicio + k) % n)
        .find(|&i| linhas[i].habilitada() && normalizar(&linhas[i].rotulo).starts_with(&q))
}
