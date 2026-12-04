#![allow(dead_code, clippy::ptr_arg)]

use bancada_preferencias::{Declaracao, Escopo, Guid, RegistroDePreferencias, casca};
use serde_json::Value;
use std::sync::Arc;

pub const APP: &str = "chess-studio";
pub const OUTRO_APP: &str = "math-derive";

pub const GUID_COMBO: Guid = Guid::de_u128(0xaaaa_0000_0000_4000_8000_0000_0000_0001);
pub const GUID_COMBO_ANTIGO: Guid = Guid::de_u128(0xaaaa_0000_0000_4000_8000_0000_0000_00ff);
pub const GUID_ZOOM: Guid = Guid::de_u128(0xaaaa_0000_0000_4000_8000_0000_0000_0002);

fn modo_padrao() -> String {
    "classico".to_owned()
}
fn modo_valido(m: &String) -> bool {
    ["rapido", "classico", "blitz"].contains(&m.as_str())
}
fn modo_valido_v2(m: &String) -> bool {
    ["rapido", "classico"].contains(&m.as_str())
}
fn zoom_padrao() -> f64 {
    1.0
}
fn zoom_valido(z: &f64) -> bool {
    z.is_finite() && (0.25..=8.0).contains(z)
}
/// v1 guardava porcentagem (150); v2 guarda fator (1.5).
fn zoom_v1_para_v2(versao: u32, valor: &Value) -> Option<Value> {
    (versao == 1)
        .then(|| valor.as_f64().map(|p| Value::from(p / 100.0)))
        .flatten()
}

/// Combo de modo, com "blitz" ainda existente.
pub const COMBO_MODO: Declaracao<String> =
    Declaracao::nova(GUID_COMBO, "selecionado", 1, modo_padrao, modo_valido);
/// O mesmo combo numa versão do app em que "blitz" foi removido.
pub const COMBO_MODO_SEM_BLITZ: Declaracao<String> =
    Declaracao::nova(GUID_COMBO, "selecionado", 1, modo_padrao, modo_valido_v2);
/// O combo depois de o GUID mudar (o antigo é declarado).
pub const COMBO_MODO_GUID_NOVO: Declaracao<String> = Declaracao::nova(
    GUID_COMBO_ANTIGO,
    "selecionado",
    1,
    modo_padrao,
    modo_valido,
);
pub const COMBO_COM_GUID_MIGRADO: Declaracao<String> =
    Declaracao::nova(GUID_COMBO, "selecionado", 1, modo_padrao, modo_valido)
        .com_guids_anteriores(&[GUID_COMBO_ANTIGO]);
pub const ZOOM_PARTITURA: Declaracao<f64> =
    Declaracao::nova(GUID_ZOOM, "zoom", 1, zoom_padrao, zoom_valido);
pub const ZOOM_PARTITURA_V2: Declaracao<f64> =
    Declaracao::nova(GUID_ZOOM, "zoom", 2, zoom_padrao, zoom_valido).com_migrador(zoom_v1_para_v2);

pub fn registro() -> Arc<RegistroDePreferencias> {
    let mut r = RegistroDePreferencias::novo();
    casca::registrar(&mut r).expect("casca");
    r.registrar(&COMBO_MODO).expect("combo");
    r.registrar(&ZOOM_PARTITURA).expect("zoom");
    Arc::new(r)
}

pub fn app(perfil: &str) -> Escopo {
    Escopo::app(APP, perfil)
}

pub fn documento(perfil: &str, id: &str) -> Escopo {
    Escopo::documento(APP, perfil, id)
}
