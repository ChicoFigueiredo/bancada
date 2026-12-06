//! Cor sRGB com alfa, mistura em Oklab igual ao `color-mix(in oklab, …)` do CSS e razão de
//! contraste WCAG 2.

use std::fmt;

/// Cor sRGB de 8 bits por canal, alfa não pré-multiplicado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const TRANSPARENTE: Self = Self::rgba(0, 0, 0, 0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    #[allow(clippy::self_named_constructors)]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// `#rrggbb` ou `#rrggbbaa`.
    pub fn hex(texto: &str) -> Option<Self> {
        let d = texto.strip_prefix('#')?;
        let byte = |i: usize| u8::from_str_radix(d.get(i..i + 2)?, 16).ok();
        match d.len() {
            6 => Some(Self::rgb(byte(0)?, byte(2)?, byte(4)?)),
            8 => Some(Self::rgba(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
            _ => None,
        }
    }

    /// `#RRGGBB` (ou `#RRGGBBAA` se não for opaca).
    pub fn para_hex(self) -> String {
        if self.a == 255 {
            format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
        } else {
            format!("#{:02X}{:02X}{:02X}{:02X}", self.r, self.g, self.b, self.a)
        }
    }

    pub fn com_alfa(self, alfa: f32) -> Self {
        Self {
            a: (alfa.clamp(0.0, 1.0) * 255.0).round() as u8,
            ..self
        }
    }

    pub fn opaca(self) -> bool {
        self.a == 255
    }

    /// `color-mix(in oklab, self p, outra)`, com `p` em 0..=1 (CSS Color 5: interpolação com
    /// alfa pré-multiplicado).
    pub fn misturar(self, p: f32, outra: Rgba) -> Rgba {
        let p = p.clamp(0.0, 1.0);
        let (a1, a2) = (f32::from(self.a) / 255.0, f32::from(outra.a) / 255.0);
        let alfa = a1 * p + a2 * (1.0 - p);
        if alfa <= f32::EPSILON {
            return Rgba::TRANSPARENTE;
        }
        let l1 = oklab(self);
        let l2 = oklab(outra);
        let canal = |i: usize| (l1[i] * a1 * p + l2[i] * a2 * (1.0 - p)) / alfa;
        let mut c = de_oklab([canal(0), canal(1), canal(2)]);
        c.a = (alfa * 255.0).round() as u8;
        c
    }

    /// Esta cor (talvez translúcida) pintada sobre um fundo opaco.
    pub fn sobre(self, fundo: Rgba) -> Rgba {
        let a = f32::from(self.a) / 255.0;
        let c = |f: u8, b: u8| (f32::from(f) * a + f32::from(b) * (1.0 - a)).round() as u8;
        Rgba::rgb(c(self.r, fundo.r), c(self.g, fundo.g), c(self.b, fundo.b))
    }

    /// Luminância relativa WCAG 2.
    pub fn luminancia(self) -> f32 {
        let l = |c: u8| {
            let c = f32::from(c) / 255.0;
            if c <= 0.040_45 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * l(self.r) + 0.7152 * l(self.g) + 0.0722 * l(self.b)
    }
}

impl fmt::Display for Rgba {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.para_hex())
    }
}

/// Razão de contraste WCAG 2 entre a frente (composta sobre o fundo, se translúcida) e o fundo.
pub fn contraste(frente: Rgba, fundo: Rgba) -> f32 {
    let frente = if frente.opaca() {
        frente
    } else {
        frente.sobre(fundo)
    };
    let (a, b) = (frente.luminancia(), fundo.luminancia());
    let (claro, escuro) = if a > b { (a, b) } else { (b, a) };
    (claro + 0.05) / (escuro + 0.05)
}

fn linear(c: u8) -> f32 {
    let c = f32::from(c) / 255.0;
    if c <= 0.040_45 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn gama(c: f32) -> u8 {
    let c = c.clamp(0.0, 1.0);
    let s = if c <= 0.003_130_8 {
        12.92 * c
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round().clamp(0.0, 255.0) as u8
}

fn oklab(c: Rgba) -> [f32; 3] {
    let (r, g, b) = (linear(c.r), linear(c.g), linear(c.b));
    let l = (0.412_221_47 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

fn de_oklab([l, a, b]: [f32; 3]) -> Rgba {
    let l_ = (l + 0.396_337_78 * a + 0.215_803_76 * b).powi(3);
    let m_ = (l - 0.105_561_346 * a - 0.063_854_17 * b).powi(3);
    let s_ = (l - 0.089_484_18 * a - 1.291_485_5 * b).powi(3);
    Rgba::rgb(
        gama(4.076_741_7 * l_ - 3.307_711_6 * m_ + 0.230_969_94 * s_),
        gama(-1.268_438 * l_ + 2.609_757_4 * m_ - 0.341_319_38 * s_),
        gama(-0.004_196_086_3 * l_ - 0.703_418_6 * m_ + 1.707_614_7 * s_),
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ida_e_volta_oklab_preserva_a_cor() {
        for h in ["#2858C5", "#FFFFFF", "#000000", "#12685D", "#FFDF55"] {
            let c = Rgba::hex(h).unwrap();
            assert_eq!(c.misturar(1.0, Rgba::rgb(0, 0, 0)), c, "{h}");
        }
    }

    #[test]
    fn mistura_com_transparente_so_muda_o_alfa() {
        let c = Rgba::hex("#17202D")
            .unwrap()
            .misturar(0.07, Rgba::TRANSPARENTE);
        assert_eq!((c.r, c.g, c.b), (0x17, 0x20, 0x2D));
        assert_eq!(c.a, 18);
    }

    #[test]
    fn contraste_conhecido() {
        let preto = Rgba::rgb(0, 0, 0);
        let branco = Rgba::rgb(255, 255, 255);
        assert!((contraste(preto, branco) - 21.0).abs() < 0.01);
        // Spec §4: menor contraste texto da ação × ação = 6,38:1.
        let r = contraste(Rgba::hex("#FFFFFF").unwrap(), Rgba::hex("#2858C5").unwrap());
        assert!(r > 6.3, "{r}");
    }
}
