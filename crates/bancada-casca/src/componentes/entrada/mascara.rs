//! Campo com máscara (`###.###.###-##`): CPF, telefone, CEP.
//!
//! Padrão da máscara: `#` um dígito, `A` uma letra, `*` letra ou dígito; qualquer outro caractere
//! é literal e entra sozinho enquanto a pessoa digita (o literal final só aparece quando há mais
//! texto depois, para o Backspace apagar o que se vê).

use super::{Campo, CfgTexto, caixa_de_texto, cursor_no_fim, margem_vertical, moldura};
use crate::componentes::estilo::EstiloDs;
use egui::{Response, Ui};

fn aceita(espaco: char, c: char) -> bool {
    match espaco {
        '#' => c.is_ascii_digit(),
        'A' => c.is_alphabetic(),
        _ => c.is_alphanumeric(),
    }
}

fn e_espaco(c: char) -> bool {
    matches!(c, '#' | 'A' | '*')
}

/// Formata `entrada` pela `mascara`: descarta o que a máscara não aceita, insere os literais e
/// corta no tamanho da máscara.
///
/// ```
/// # use bancada_casca::componentes::entrada::aplicar_mascara;
/// assert_eq!(aplicar_mascara("12345678901", "###.###.###-##"), "123.456.789-01");
/// assert_eq!(aplicar_mascara("123.4", "###.###.###-##"), "123.4");
/// ```
#[must_use]
pub fn aplicar_mascara(entrada: &str, mascara: &str) -> String {
    let mut fonte = entrada
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect::<Vec<_>>()
        .into_iter()
        .peekable();
    let mut saida = String::new();
    let mut literais = String::new();
    for m in mascara.chars() {
        if !e_espaco(m) {
            literais.push(m);
            continue;
        }
        // Descarta o que não cabe neste espaço (letra num espaço de dígito).
        while fonte.peek().is_some_and(|c| !aceita(m, *c)) {
            fonte.next();
        }
        match fonte.next() {
            Some(c) => {
                saida.push_str(&literais);
                literais.clear();
                saida.push(c);
            }
            None => break,
        }
    }
    saida
}

/// Só os caracteres que ocupam espaços da máscara (`123.456.789-01` → `12345678901`).
#[must_use]
pub fn desmascarar(texto: &str, mascara: &str) -> String {
    let limpo = aplicar_mascara(texto, mascara);
    let mut fonte = limpo.chars().peekable();
    let mut saida = String::new();
    for m in mascara.chars() {
        if e_espaco(m) {
            match fonte.next() {
                Some(c) => saida.push(c),
                None => break,
            }
        } else if fonte.peek() == Some(&m) {
            fonte.next();
        }
    }
    saida
}

/// Todos os espaços da máscara estão preenchidos?
#[must_use]
pub fn mascara_completa(texto: &str, mascara: &str) -> bool {
    let espacos = mascara.chars().filter(|c| e_espaco(*c)).count();
    desmascarar(texto, mascara).chars().count() == espacos
}

/// Campo mascarado sem rótulo (veja [`Campo::mascarado`]).
pub fn campo_mascarado(ui: &mut Ui, texto: &mut String, mascara: &str) -> Response {
    Campo::novo("").mascarado(ui, texto, mascara)
}

impl Campo<'_> {
    /// Campo mascarado: `texto` guarda o valor já formatado (`123.456.789-01`); use
    /// [`desmascarar`] para os dígitos. Incompleto, com o foco fora, mostra erro.
    pub fn mascarado(&self, ui: &mut Ui, texto: &mut String, mascara: &str) -> Response {
        let e = EstiloDs::do_contexto(ui.ctx());
        let id = self.id_base(ui);
        let id_texto = id.with("texto");
        let largura = self.largura_efetiva(ui, &e);
        let leitura = self.somente_leitura;
        let h = super::altura_interna(&e);
        let ctx = ui.ctx().clone();
        let focado = ctx.memory(|m| m.has_focus(id_texto));
        let incompleto = !focado && !texto.is_empty() && !mascara_completa(texto, mascara);
        let mut mudou = false;
        let mut r = self.envolver(ui, self.textos.mascara_incompleta, |ui, rid| {
            let (r, _) = moldura(
                ui,
                &e,
                largura,
                leitura,
                self.erro.is_some() || incompleto,
                |ui| {
                    let cfg = CfgTexto {
                        id: id_texto,
                        multilinha: false,
                        linhas: 1,
                        placeholder: self.placeholder,
                        senha: false,
                        largura: ui.available_width(),
                        direita: false,
                        margem_v: margem_vertical(&e, h),
                    };
                    let mut origem: &str = texto.as_str();
                    let r = if leitura {
                        caixa_de_texto(ui, &e, &mut origem, &cfg)
                    } else {
                        let saida = caixa_de_texto(ui, &e, texto, &cfg);
                        if saida.changed() {
                            let novo = aplicar_mascara(texto, mascara);
                            if novo != *texto {
                                *texto = novo;
                                cursor_no_fim(&ctx, id_texto, texto);
                            }
                            mudou = true;
                        }
                        saida
                    };
                    (super::ComRotulo::labelled_por(r, rid), false)
                },
            );
            (r, incompleto && self.erro.is_none())
        });
        if mudou {
            r.mark_changed();
        }
        r
    }
}
