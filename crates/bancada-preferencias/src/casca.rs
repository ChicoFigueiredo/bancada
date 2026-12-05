//! Registro de constantes da casca: GUIDs fixos e declarações dos controles internos.
//!
//! Cada app salva suas próprias preferências (tema e versão principal incluídos) por estas
//! declarações, sempre no escopo `App` (app + perfil). Nunca mude um GUID publicado: se
//! precisar, declare o antigo em `com_guids_anteriores`.

use crate::declaracao::Declaracao;
use crate::guid::Guid;
use crate::registro::{ErroDeRegistro, RegistroDePreferencias};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Escala lógica da UI (independente do DPI e do zoom do documento).
pub const GUID_ESCALA_DA_UI: Guid = Guid::de_u128(0x2ce3_8ee3_c79a_4f9f_be7d_5c3b_4743_c5db);
/// Tema (id do catálogo de temas do app).
pub const GUID_TEMA_DA_UI: Guid = Guid::de_u128(0xf3f3_6ad8_6f6a_4344_a7e2_c077_cb59_2f6c);
/// Versão principal da interface (1 ou 2...).
pub const GUID_VERSAO_PRINCIPAL_DA_UI: Guid =
    Guid::de_u128(0xd7c0_0c87_a6ac_4290_8d6d_99f9_1946_26f9);
/// Densidade da interface.
pub const GUID_DENSIDADE_DA_UI: Guid = Guid::de_u128(0x433f_777a_f45e_42ae_90e6_cb6a_309b_ba8d);
/// Esquema de cor (claro, escuro, sistema).
pub const GUID_ESQUEMA_DE_COR: Guid = Guid::de_u128(0x4c8c_ca37_fd1a_4aba_8443_9219_2040_72de);
/// Modo do Ribbon.
pub const GUID_MODO_DO_RIBBON: Guid = Guid::de_u128(0x5702_0b08_7165_47b5_9a25_ff3f_dd2c_1b60);
/// Âncora das notificações.
pub const GUID_ANCORA_DE_NOTIFICACOES: Guid =
    Guid::de_u128(0x79c3_6ef1_441b_4494_824c_f88c_5c8f_f561);
/// Expiração das notificações.
pub const GUID_EXPIRACAO_DE_NOTIFICACOES: Guid =
    Guid::de_u128(0x6119_c80d_6e6f_411d_b6b4_4c1e_f6c3_d49e);
/// Estilo do menu lateral.
pub const GUID_ESTILO_DO_MENU: Guid = Guid::de_u128(0xd8f5_57be_391b_4c17_b5fa_4506_4a1d_ec6b);
/// Grupos e itens do menu lateral abertos ou recolhidos.
pub const GUID_MENU_ABERTO: Guid = Guid::de_u128(0x7da6_86df_2391_4b75_949c_bad1_50b4_155e);
/// Painéis visíveis.
pub const GUID_PAINEIS_VISIVEIS: Guid = Guid::de_u128(0xebe5_49cc_8552_4191_9108_7b8a_e2b7_dd01);
/// Arranjo do dock.
pub const GUID_LAYOUT_DO_DOCK: Guid = Guid::de_u128(0x238d_a615_df99_46cb_92de_d1ce_ca04_0e90);
/// Tamanho, posição e maximizada da janela.
pub const GUID_JANELA: Guid = Guid::de_u128(0x15d3_4c77_f81b_4e7d_8e94_5bd4_b38f_8c35);
/// Última rota aberta.
pub const GUID_ULTIMA_ROTA: Guid = Guid::de_u128(0x0a27_26d1_f4b7_43eb_aeea_3659_938f_649b);
/// Marca de migração do legado (metadado: sobrevive a resets em massa).
pub const GUID_MARCA_DE_MIGRACAO: Guid = Guid::de_u128(0x859e_8fe2_98ae_48b2_8efe_71b4_c6bd_e0b5);
/// Backup da fonte antiga (metadado: sobrevive a resets em massa).
pub const GUID_BACKUP_DO_LEGADO: Guid = Guid::de_u128(0x6596_30e6_0e85_495b_8afd_c0e1_f98d_cfb1);

/// Id do mapa de legado do JSON de `bancada_casca::Preferencias`.
pub const ID_LEGADO_CASCA: &str = "casca_preferencias_json_v1";

/// O GUID é de um metadado do próprio store (marca de migração, backup)?
#[must_use]
pub fn eh_metadado(guid: &Guid) -> bool {
    *guid == GUID_MARCA_DE_MIGRACAO || *guid == GUID_BACKUP_DO_LEGADO
}

/// Densidade. No Bancada 2.0 são três valores; o antigo `confortavel` de 32 px equivale ao novo
/// `padrao`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Densidade {
    /// Controles de 24 px.
    Compacta,
    /// Controles de 32 px (o `confortavel` antigo).
    #[default]
    Padrao,
    /// Mais espaço que o padrão.
    Confortavel,
}

/// Esquema de cor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Esquema {
    /// Segue o sistema.
    #[default]
    Sistema,
    /// Claro.
    Claro,
    /// Escuro.
    Escuro,
}

/// Modo do Ribbon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoDoRibbon {
    /// Grupos com botão grande e rótulos.
    #[default]
    Classico,
    /// Uma linha só.
    Simples,
    /// Só as abas.
    Recolhido,
}

/// Onde as notificações aparecem.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AncoraDeNotificacoes {
    /// No canto da janela.
    #[default]
    Janela,
    /// No canto do monitor.
    Monitor,
}

/// Estilo do menu lateral.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstiloDoMenu {
    /// Tudo à mostra.
    #[default]
    Plano,
    /// Abre e fecha no lugar.
    Acordeao,
    /// Troca o painel pela lista dos filhos.
    Submenus,
}

fn sempre<T>(_: &T) -> bool {
    true
}

fn escala_padrao() -> f32 {
    1.0
}
fn escala_valida(v: &f32) -> bool {
    v.is_finite() && (0.5..=3.0).contains(v)
}
fn texto_padrao() -> String {
    String::new()
}
fn versao_principal_padrao() -> u32 {
    2
}
fn versao_principal_valida(v: &u32) -> bool {
    (1..=99).contains(v)
}
fn expiracao_padrao() -> f32 {
    6.0
}
fn expiracao_valida(v: &f32) -> bool {
    v.is_finite() && (1.0..=600.0).contains(v)
}
fn mapa_padrao() -> BTreeMap<String, bool> {
    BTreeMap::new()
}
fn nulo() -> Value {
    Value::Null
}
fn objeto_ou_nulo(v: &Value) -> bool {
    v.is_object() || v.is_null()
}
fn rota_padrao() -> Option<String> {
    None
}

/// Escala lógica da UI: 0,5 a 3,0.
pub const ESCALA_DA_UI: Declaracao<f32> =
    Declaracao::nova(GUID_ESCALA_DA_UI, "escala", 1, escala_padrao, escala_valida);
/// Tema: id do catálogo (vazio cai no primeiro do catálogo).
pub const TEMA_DA_UI: Declaracao<String> =
    Declaracao::nova(GUID_TEMA_DA_UI, "tema", 1, texto_padrao, sempre::<String>);
/// Versão principal da interface (padrão 2).
pub const VERSAO_PRINCIPAL_DA_UI: Declaracao<u32> = Declaracao::nova(
    GUID_VERSAO_PRINCIPAL_DA_UI,
    "versao_principal",
    1,
    versao_principal_padrao,
    versao_principal_valida,
);
/// Densidade.
pub const DENSIDADE_DA_UI: Declaracao<Densidade> = Declaracao::nova(
    GUID_DENSIDADE_DA_UI,
    "densidade",
    1,
    Densidade::default,
    sempre::<Densidade>,
);
/// Esquema de cor.
pub const ESQUEMA_DE_COR: Declaracao<Esquema> = Declaracao::nova(
    GUID_ESQUEMA_DE_COR,
    "esquema",
    1,
    Esquema::default,
    sempre::<Esquema>,
);
/// Modo do Ribbon.
pub const MODO_DO_RIBBON: Declaracao<ModoDoRibbon> = Declaracao::nova(
    GUID_MODO_DO_RIBBON,
    "modo",
    1,
    ModoDoRibbon::default,
    sempre::<ModoDoRibbon>,
);
/// Âncora das notificações.
pub const ANCORA_DE_NOTIFICACOES: Declaracao<AncoraDeNotificacoes> = Declaracao::nova(
    GUID_ANCORA_DE_NOTIFICACOES,
    "ancora",
    1,
    AncoraDeNotificacoes::default,
    sempre::<AncoraDeNotificacoes>,
);
/// Segundos até uma notificação de Info ou Sucesso expirar.
pub const EXPIRACAO_DE_NOTIFICACOES: Declaracao<f32> = Declaracao::nova(
    GUID_EXPIRACAO_DE_NOTIFICACOES,
    "expiracao_s",
    1,
    expiracao_padrao,
    expiracao_valida,
);
/// Estilo do menu lateral.
pub const ESTILO_DO_MENU: Declaracao<EstiloDoMenu> = Declaracao::nova(
    GUID_ESTILO_DO_MENU,
    "estilo",
    1,
    EstiloDoMenu::default,
    sempre::<EstiloDoMenu>,
);
/// Grupos e itens do menu lateral abertos (`true`) ou recolhidos (`false`).
pub const MENU_ABERTO: Declaracao<BTreeMap<String, bool>> = Declaracao::nova(
    GUID_MENU_ABERTO,
    "aberto",
    1,
    mapa_padrao,
    sempre::<BTreeMap<String, bool>>,
);
/// Painéis visíveis por id.
pub const PAINEIS_VISIVEIS: Declaracao<BTreeMap<String, bool>> = Declaracao::nova(
    GUID_PAINEIS_VISIVEIS,
    "visiveis",
    1,
    mapa_padrao,
    sempre::<BTreeMap<String, bool>>,
);
/// Arranjo do dock, como JSON opaco da casca.
pub const LAYOUT_DO_DOCK: Declaracao<Value> =
    Declaracao::nova(GUID_LAYOUT_DO_DOCK, "layout", 1, nulo, objeto_ou_nulo);
/// Janela (tamanho, posição, maximizada), como JSON opaco da casca.
pub const JANELA: Declaracao<Value> =
    Declaracao::nova(GUID_JANELA, "janela", 1, nulo, objeto_ou_nulo);
/// Última rota aberta, em texto.
pub const ULTIMA_ROTA: Declaracao<Option<String>> = Declaracao::nova(
    GUID_ULTIMA_ROTA,
    "rota",
    1,
    rota_padrao,
    sempre::<Option<String>>,
);
/// Marca de migração do JSON antigo da casca (e do que foi importado).
pub const MARCA_DE_MIGRACAO_CASCA: Declaracao<Value> = Declaracao::nova(
    GUID_MARCA_DE_MIGRACAO,
    ID_LEGADO_CASCA,
    1,
    nulo,
    sempre::<Value>,
);
/// Cópia da fonte antiga da casca, intacta (inclusive chaves desconhecidas).
pub const BACKUP_DO_LEGADO_CASCA: Declaracao<Value> = Declaracao::nova(
    GUID_BACKUP_DO_LEGADO,
    ID_LEGADO_CASCA,
    1,
    nulo,
    sempre::<Value>,
);

/// Registra todas as constantes da casca.
///
/// # Errors
/// [`ErroDeRegistro`] se algo já estiver registrado (por exemplo, um app que reusou um GUID).
pub fn registrar(registro: &mut RegistroDePreferencias) -> Result<(), ErroDeRegistro> {
    registro.registrar(&ESCALA_DA_UI)?;
    registro.registrar(&TEMA_DA_UI)?;
    registro.registrar(&VERSAO_PRINCIPAL_DA_UI)?;
    registro.registrar(&DENSIDADE_DA_UI)?;
    registro.registrar(&ESQUEMA_DE_COR)?;
    registro.registrar(&MODO_DO_RIBBON)?;
    registro.registrar(&ANCORA_DE_NOTIFICACOES)?;
    registro.registrar(&EXPIRACAO_DE_NOTIFICACOES)?;
    registro.registrar(&ESTILO_DO_MENU)?;
    registro.registrar(&MENU_ABERTO)?;
    registro.registrar(&PAINEIS_VISIVEIS)?;
    registro.registrar(&LAYOUT_DO_DOCK)?;
    registro.registrar(&JANELA)?;
    registro.registrar(&ULTIMA_ROTA)?;
    registro.registrar(&MARCA_DE_MIGRACAO_CASCA)?;
    registro.registrar(&BACKUP_DO_LEGADO_CASCA)?;
    Ok(())
}
