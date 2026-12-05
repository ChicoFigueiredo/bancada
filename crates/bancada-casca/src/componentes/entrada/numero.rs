//! Campo numérico com stepper, no locale pt-BR (vírgula decimal).
//!
//! Digitação livre com rascunho: o texto vira valor quando se lê como número e é ajustado à faixa
//! ao sair do campo. `↑`/`↓` incrementam o passo, `Shift` o passo grande (também `PageUp`/
//! `PageDown`); os botões `−`/`+` fazem o mesmo (com `Shift` pressionado, o passo grande).

use super::{Campo, Leitura, Opcoes, botao_interno, largura_do_botao};
use crate::componentes::estilo::EstiloDs;
use egui::{Id, Key, Modifiers, Response, Ui};

/// Faixa, passo e casas decimais de um número.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Limites {
    /// Menor valor.
    pub min: f64,
    /// Maior valor.
    pub max: f64,
    /// Passo de `↑`/`↓` e dos botões.
    pub passo: f64,
    /// Passo com `Shift` (ou `PageUp`/`PageDown`).
    pub passo_grande: f64,
    /// Casas decimais exibidas e mantidas.
    pub casas: usize,
}

impl Limites {
    /// Faixa `min..=max`, passo `passo` (grande = dez passos) e `casas` decimais.
    #[must_use]
    pub const fn novo(min: f64, max: f64, passo: f64, casas: usize) -> Self {
        Self {
            min,
            max,
            passo,
            passo_grande: passo * 10.0,
            casas,
        }
    }

    /// Troca o passo grande.
    #[must_use]
    pub const fn com_passo_grande(mut self, passo_grande: f64) -> Self {
        self.passo_grande = passo_grande;
        self
    }

    /// Arredonda às casas e limita à faixa (NaN vira o mínimo).
    #[must_use]
    pub fn ajustar(&self, v: f64) -> f64 {
        if v.is_nan() {
            return self.min;
        }
        let f = 10f64.powi(i32::try_from(self.casas).unwrap_or(0));
        ((v * f).round() / f).clamp(self.min, self.max)
    }
}

impl Default for Limites {
    fn default() -> Self {
        Self::novo(0.0, 100.0, 1.0, 0)
    }
}

/// Formata no locale pt-BR: vírgula decimal, sem separador de milhar (o campo é de edição).
///
/// ```
/// # use bancada_casca::componentes::entrada::formatar_numero;
/// assert_eq!(formatar_numero(1234.5, 2), "1234,50");
/// assert_eq!(formatar_numero(-12.34, 1), "-12,3");
/// assert_eq!(formatar_numero(-0.04, 1), "0,0");
/// ```
#[must_use]
pub fn formatar_numero(v: f64, casas: usize) -> String {
    let texto = format!("{v:.casas$}");
    let texto = texto
        .strip_prefix('-')
        .filter(|r| r.chars().all(|c| matches!(c, '0' | '.')))
        .unwrap_or(&texto)
        .to_owned();
    texto.replace('.', ",")
}

/// Lê um número pt-BR: `1234,5`, `1.234,5` (ponto de milhar) ou `12.5` (ponto sozinho, sem grupo
/// de três dígitos, é decimal). Devolve `None` se não for número finito.
///
/// ```
/// # use bancada_casca::componentes::entrada::ler_numero;
/// assert_eq!(ler_numero("1.234,5"), Some(1234.5));
/// assert_eq!(ler_numero("1.234"), Some(1234.0));
/// assert_eq!(ler_numero("12.5"), Some(12.5));
/// assert_eq!(ler_numero("abc"), None);
/// ```
#[must_use]
pub fn ler_numero(texto: &str) -> Option<f64> {
    let t = texto.trim().replace([' ', '\u{a0}'], "");
    if t.is_empty() {
        return None;
    }
    let normal = if t.contains(',') {
        t.replace('.', "").replace(',', ".")
    } else if t.matches('.').count() > 1 || grupo_de_milhar(&t) {
        t.replace('.', "")
    } else {
        t
    };
    normal.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// `1.234`: um ponto seguido de exatamente três dígitos (milhar, não decimal).
fn grupo_de_milhar(t: &str) -> bool {
    t.split_once('.').is_some_and(|(a, b)| {
        b.len() == 3
            && b.chars().all(|c| c.is_ascii_digit())
            && a.trim_start_matches('-').len() <= 3
            && !a.trim_start_matches('-').is_empty()
    })
}

/// Campo numérico sem rótulo (veja [`Campo::numero`]).
pub fn campo_numero(ui: &mut Ui, valor: &mut f64, lim: Limites) -> Response {
    Campo::novo("").numero(ui, valor, lim)
}

impl Campo<'_> {
    /// Campo numérico com stepper. O texto digitado fica como rascunho até ser válido; ao sair,
    /// o valor é ajustado a `lim`. Compare `valor` (não só `changed()`) para saber se mudou.
    pub fn numero(&self, ui: &mut Ui, valor: &mut f64, lim: Limites) -> Response {
        *valor = lim.ajustar(*valor);
        let e = EstiloDs::do_contexto(ui.ctx());
        let id: Id = self.id_base(ui);
        let fmt = |v: &f64| formatar_numero(*v, lim.casas);
        let ler = |s: &str| {
            if s.is_empty() || s == "-" {
                Leitura::Pendente
            } else {
                ler_numero(s).map_or(Leitura::Invalido, |v| Leitura::Valido(lim.ajustar(v)))
            }
        };
        let teclas = |ui: &mut Ui, v: &f64| -> Option<f64> {
            let sinal = ui.input_mut(|i| {
                let mut s = 0.0;
                if i.consume_key(Modifiers::SHIFT, Key::ArrowUp)
                    || i.consume_key(Modifiers::NONE, Key::PageUp)
                {
                    s = lim.passo_grande;
                } else if i.consume_key(Modifiers::NONE, Key::ArrowUp) {
                    s = lim.passo;
                } else if i.consume_key(Modifiers::SHIFT, Key::ArrowDown)
                    || i.consume_key(Modifiers::NONE, Key::PageDown)
                {
                    s = -lim.passo_grande;
                } else if i.consume_key(Modifiers::NONE, Key::ArrowDown) {
                    s = -lim.passo;
                }
                s
            });
            (sinal != 0.0).then(|| lim.ajustar(*v + sinal))
        };
        let (diminuir, aumentar) = (self.textos.diminuir, self.textos.aumentar);
        let mut extras = |ui: &mut Ui, e: &EstiloDs, v: &f64| -> Option<f64> {
            let passo = if ui.input(|i| i.modifiers.shift) {
                lim.passo_grande
            } else {
                lim.passo
            };
            let menos = botao_interno(ui, e, id.with("menos"), "−", diminuir, *v > lim.min);
            let mais = botao_interno(ui, e, id.with("mais"), "+", aumentar, *v < lim.max);
            if menos.clicked() {
                Some(lim.ajustar(*v - passo))
            } else if mais.clicked() {
                Some(lim.ajustar(*v + passo))
            } else {
                None
            }
        };
        let reservado = if self.somente_leitura {
            0.0
        } else {
            2.0 * largura_do_botao(ui, &e, "−") + e.medidas.vao
        };
        let r = self.editar_validado(
            ui,
            valor,
            &fmt,
            &ler,
            Opcoes {
                mascara: None,
                direita: true,
                reservado,
                teclas: Some(&teclas),
                extras: Some(&mut extras),
            },
        );
        let enabled = ui.is_enabled();
        let atual = *valor;
        r.widget_info(|| egui::WidgetInfo::drag_value(enabled, atual));
        r
    }
}
