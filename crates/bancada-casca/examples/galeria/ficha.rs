//! A ficha obrigatória de cada componente (spec §6), mostrada na galeria.

/// Estados que a ficha declara aplicáveis (spec §6: documentar a aplicabilidade).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum Estado {
    Padrao,
    Hover,
    Pressionado,
    FocoVisivel,
    Selecionado,
    Desabilitado,
    SomenteLeitura,
    Carregando,
    Vazio,
    Sucesso,
    Aviso,
    Erro,
}

/// A ficha de um componente.
#[derive(Debug, Clone, Copy)]
pub struct Ficha {
    /// Nome exibido ("Botão primário").
    pub nome: &'static str,
    /// Caminho da API (`componentes::acoes::botao`).
    pub api: &'static str,
    /// Propósito em uma frase.
    pub proposito: &'static str,
    /// Quando usar (e quando não).
    pub quando_usar: &'static str,
    /// Tokens de componente que pinta.
    pub tokens: &'static [&'static str],
    /// Variantes.
    pub variantes: &'static [&'static str],
    /// Estados aplicáveis.
    pub estados: &'static [Estado],
    /// Teclado e ponteiro (o contrato de foco).
    pub teclado: &'static str,
    /// Acessibilidade e i18n.
    pub acessibilidade: &'static str,
    /// Exemplo de código para copiar.
    pub exemplo: &'static str,
}
