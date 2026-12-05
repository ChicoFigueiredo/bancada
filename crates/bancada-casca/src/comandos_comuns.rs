//! Comandos comuns da casca (§7.5 e §7.6 do Design System): os de edição (Recortar, Copiar,
//! Colar, Colar especial, Desfazer, Refazer), "Inserir símbolo ou emoji" e as operações da vista
//! Arquivo (Novo, Abrir, Recentes, Salvar…).
//!
//! A casca registra as Ações `editar.*` e `inserir.simbolo` na lista única do quadro, com
//! rótulo, ícone, atalho e disponibilidade; quem diz o que está disponível é o app, por
//! [`crate::AppCasca::estado_edicao`]. Executá-las chega ao app em `ao_executar` (as de edição) ou
//! em `ao_inserir_simbolo`. Se o app declara uma Ação com o mesmo id em `acoes()`, a dele vale e
//! a da casca sai da lista.
//!
//! Com um `TextEdit` em foco os atalhos de edição (Ctrl+X/C/V, Ctrl+Z/Y, Ctrl+Shift+Z) continuam
//! sendo do campo: a casca não os dispara. A exceção é o Colar especial (Ctrl+Alt+V), que o
//! campo não tem e que dispara mesmo digitando. Sem campo de texto em foco, `Event::Cut/Copy/Paste` (como o
//! egui-winit entrega Ctrl+X/C/V) viram as Ações habilitadas `editar.recortar/copiar/colar`.
//!
//! As operações de Arquivo **não** são registradas pela casca: o app as declara (ids de
//! [`arquivo`]) e a vista Arquivo as reconhece. [`acao_de_arquivo`] devolve uma Ação pronta, com
//! o rótulo, o ícone e o atalho padrão da casca, para o app só acrescentar a disponibilidade.

use crate::acoes::{Acao, IdAcao, ListaDeAcoes};
use crate::atalhos::Atalho;
use crate::i18n::Textos;
use egui::Key;

pub const RECORTAR: &str = "editar.recortar";
pub const COPIAR: &str = "editar.copiar";
pub const COLAR: &str = "editar.colar";
pub const COLAR_ESPECIAL: &str = "editar.colar-especial";
pub const DESFAZER: &str = "editar.desfazer";
pub const REFAZER: &str = "editar.refazer";
/// Prefixo das Ações de formato do Colar especial: `editar.colar-especial.<formato>`.
pub const PREFIXO_COLAR_ESPECIAL: &str = "editar.colar-especial.";
/// "Inserir símbolo ou emoji" (aba Inserir). O seletor é do app (ver `componentes`).
pub const INSERIR_SIMBOLO: &str = "inserir.simbolo";

/// Id da Ação de um formato do Colar especial.
pub fn colar_especial(formato: &str) -> IdAcao {
    format!("{PREFIXO_COLAR_ESPECIAL}{formato}")
}

/// Ids das operações da vista Arquivo, na ordem em que a casca as apresenta.
pub mod arquivo {
    pub const NOVO: &str = "arquivo.novo";
    pub const ABRIR: &str = "arquivo.abrir";
    pub const RECENTES: &str = "arquivo.recentes";
    pub const SALVAR: &str = "arquivo.salvar";
    pub const SALVAR_COMO: &str = "arquivo.salvar-como";
    pub const IMPORTAR: &str = "arquivo.importar";
    pub const EXPORTAR: &str = "arquivo.exportar";
    pub const IMPRIMIR: &str = "arquivo.imprimir";

    /// As operações comuns, na ordem da vista Arquivo.
    pub const TODAS: [&str; 8] = [
        NOVO,
        ABRIR,
        RECENTES,
        SALVAR,
        SALVAR_COMO,
        IMPORTAR,
        EXPORTAR,
        IMPRIMIR,
    ];
}

/// O que o editor ativo aceita agora. O padrão é tudo falso: os comandos ficam desabilitados,
/// cada um com o motivo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoEdicao {
    pub pode_recortar: bool,
    pub pode_copiar: bool,
    pub pode_colar: bool,
    /// Formatos do Colar especial: `(id, rótulo)`, como `("latex", "Colar como LaTeX")`. Cada um
    /// vira a Ação `editar.colar-especial.<id>`, no menu da seta do botão Colar.
    pub formatos_colar_especial: Vec<(String, String)>,
    pub pode_desfazer: bool,
    pub pode_refazer: bool,
}

impl EstadoEdicao {
    /// Tudo disponível, sem formatos de Colar especial.
    pub fn completo() -> Self {
        Self {
            pode_recortar: true,
            pode_copiar: true,
            pode_colar: true,
            formatos_colar_especial: Vec::new(),
            pode_desfazer: true,
            pode_refazer: true,
        }
    }

    /// Acrescenta um formato ao Colar especial.
    pub fn formato(mut self, id: impl Into<String>, rotulo: impl Into<String>) -> Self {
        self.formatos_colar_especial
            .push((id.into(), rotulo.into()));
        self
    }
}

/// É um id dos comandos de edição (`editar.*`)?
pub fn e_de_edicao(id: &str) -> bool {
    id.starts_with("editar.")
}

/// É um comando de edição que, com um campo de texto em foco, continua sendo do campo
/// (Ctrl+X/C/V, Ctrl+Z, Ctrl+Y, Ctrl+Shift+Z)? O Colar especial (Ctrl+Alt+V) não: o campo não
/// tem equivalente, e a casca o dispara mesmo digitando, como sempre (README, "Ctrl+Alt+V").
pub fn e_do_campo(id: &str) -> bool {
    e_de_edicao(id) && id != COLAR_ESPECIAL
}

/// É um id que a casca registra por conta própria e que o app pode redefinir (`editar.*` e
/// `inserir.simbolo`)? Nos conflitos de atalho, essas perdem para as do app.
pub fn e_comum(id: &str) -> bool {
    e_de_edicao(id) || id == INSERIR_SIMBOLO
}

/// As Ações de edição com o estado dado. Recortar, Copiar e Colar levam KeyTip (V, C, X, E);
/// Desfazer e Refazer vão para a Barra de Acesso Rápido.
pub fn acoes_de_edicao(e: &EstadoEdicao, t: &Textos) -> Vec<Acao> {
    let formatos: Vec<IdAcao> = e
        .formatos_colar_especial
        .iter()
        .map(|(id, _)| colar_especial(id))
        .collect();
    let mut menu_do_colar: Vec<&str> = vec![COLAR_ESPECIAL];
    menu_do_colar.extend(formatos.iter().map(String::as_str));
    let mut acoes = vec![
        Acao::nova(RECORTAR, t.t("casca-editar-recortar"))
            .icone("recortar")
            .dica(t.t("casca-editar-recortar-dica"))
            .atalho(Atalho::ctrl(Key::X))
            .keytip("X")
            .habilitada_se(e.pode_recortar, t.t("casca-editar-recortar-motivo")),
        Acao::nova(COPIAR, t.t("casca-editar-copiar"))
            .icone("copiar")
            .dica(t.t("casca-editar-copiar-dica"))
            .atalho(Atalho::ctrl(Key::C))
            .keytip("C")
            .habilitada_se(e.pode_copiar, t.t("casca-editar-copiar-motivo")),
        Acao::nova(COLAR, t.t("casca-editar-colar"))
            .icone("colar")
            .dica(t.t("casca-editar-colar-dica"))
            .atalho(Atalho::ctrl(Key::V))
            .keytip("V")
            .dividida(&menu_do_colar)
            .habilitada_se(e.pode_colar, t.t("casca-editar-colar-motivo")),
        Acao::nova(COLAR_ESPECIAL, t.t("casca-editar-colar-especial"))
            .icone("colar")
            .dica(t.t("casca-editar-colar-especial-dica"))
            .atalho(Atalho {
                alt: true,
                ..Atalho::ctrl(Key::V)
            })
            .keytip("E")
            .habilitada_se(
                e.pode_colar && !formatos.is_empty(),
                t.t("casca-editar-colar-especial-motivo"),
            ),
        Acao::nova(DESFAZER, t.t("casca-editar-desfazer"))
            .icone("desfazer")
            .dica(t.t("casca-editar-desfazer-dica"))
            .atalho(Atalho::ctrl(Key::Z))
            .habilitada_se(e.pode_desfazer, t.t("casca-editar-desfazer-motivo")),
        Acao::nova(REFAZER, t.t("casca-editar-refazer"))
            .icone("refazer")
            .dica(t.t("casca-editar-refazer-dica"))
            .atalho(Atalho::ctrl(Key::Y))
            .habilitada_se(e.pode_refazer, t.t("casca-editar-refazer-motivo")),
    ];
    for (id, rotulo) in &e.formatos_colar_especial {
        acoes.push(
            Acao::nova(colar_especial(id), rotulo.clone())
                .icone("colar")
                .habilitada_se(e.pode_colar, t.t("casca-editar-colar-motivo")),
        );
    }
    acoes
}

/// A Ação "Inserir símbolo ou emoji" (`inserir.simbolo`, ícone `simbolo-unicode`).
pub fn acao_inserir_simbolo(t: &Textos, disponivel: bool) -> Acao {
    Acao::nova(INSERIR_SIMBOLO, t.t("casca-inserir-simbolo"))
        .icone("simbolo-unicode")
        .atalho(Atalho::ctrl(Key::Space).com_shift())
        .dica(t.t("casca-inserir-simbolo-dica"))
        .keytip("S")
        .habilitada_se(disponivel, t.t("casca-inserir-simbolo-motivo"))
}

/// Todas as Ações comuns que a casca registra no quadro.
pub(crate) fn acoes_comuns(e: &EstadoEdicao, pode_simbolo: bool, t: &Textos) -> Vec<Acao> {
    let mut acoes = acoes_de_edicao(e, t);
    acoes.push(acao_inserir_simbolo(t, pode_simbolo));
    acoes
}

/// O ícone e a chave de texto de uma operação da vista Arquivo.
pub(crate) fn dados_de_arquivo(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id {
        arquivo::NOVO => ("novo", "casca-arquivo-novo"),
        arquivo::ABRIR => ("abrir", "casca-arquivo-abrir"),
        arquivo::RECENTES => ("historico", "casca-arquivo-recentes"),
        arquivo::SALVAR => ("salvar", "casca-arquivo-salvar"),
        arquivo::SALVAR_COMO => ("salvar-como", "casca-arquivo-salvar-como"),
        arquivo::IMPORTAR => ("importar", "casca-arquivo-importar"),
        arquivo::EXPORTAR => ("exportar", "casca-arquivo-exportar"),
        arquivo::IMPRIMIR => ("imprimir", "casca-arquivo-imprimir"),
        _ => return None,
    })
}

/// Uma operação de Arquivo pronta: rótulo e ícone da casca e o atalho usual (Ctrl+N, Ctrl+O,
/// Ctrl+S, Ctrl+Shift+S, Ctrl+P). O app a devolve em `acoes()` e acrescenta o que for dele
/// (`habilitada_se`, `dica`). `None` se o id não é de uma operação comum.
pub fn acao_de_arquivo(t: &Textos, id: &str) -> Option<Acao> {
    let (icone, chave) = dados_de_arquivo(id)?;
    let acao = Acao::nova(id, t.t(chave)).icone(icone);
    Some(match id {
        arquivo::NOVO => acao.atalho(Atalho::ctrl(Key::N)),
        arquivo::ABRIR => acao.atalho(Atalho::ctrl(Key::O)),
        arquivo::SALVAR => acao.atalho(Atalho::ctrl(Key::S)),
        arquivo::SALVAR_COMO => acao.atalho(Atalho::ctrl(Key::S).com_shift()),
        arquivo::IMPRIMIR => acao.atalho(Atalho::ctrl(Key::P)),
        _ => acao,
    })
}

/// `Event::Cut/Copy/Paste` sem Alt nem Shift viram as Ações de edição habilitadas, que a casca
/// executa. Só vale sem campo de texto em foco e sem modal (`bloqueado`): com um `TextEdit` em
/// foco o evento é do campo. O evento consumido não chega mais a ninguém.
pub(crate) fn eventos_de_edicao(
    ctx: &egui::Context,
    acoes: &ListaDeAcoes,
    bloqueado: bool,
) -> Vec<IdAcao> {
    if bloqueado {
        return Vec::new();
    }
    ctx.input_mut(|i| {
        let mut ids = Vec::new();
        if i.modifiers.alt || i.modifiers.shift {
            return ids;
        }
        i.events.retain(|e| {
            let id = match e {
                egui::Event::Cut => RECORTAR,
                egui::Event::Copy => COPIAR,
                egui::Event::Paste(_) => COLAR,
                _ => return true,
            };
            if acoes.esta_habilitada(id) {
                ids.push(id.to_owned());
                false
            } else {
                true
            }
        });
        ids
    })
}

/// Ctrl+Shift+Z também é Refazer (além do Ctrl+Y da Ação). Só vale se nenhuma Ação usa esse
/// atalho e `editar.refazer` existe.
pub(crate) fn refazer_por_ctrl_shift_z(
    acoes: &ListaDeAcoes,
    tecla: Key,
    mods: egui::Modifiers,
) -> Option<&Acao> {
    (tecla == Key::Z && mods.command && mods.shift && !mods.alt)
        .then(|| acoes.get(REFAZER))
        .flatten()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn padrao_tudo_desabilitado_com_motivo() {
        let t = Textos::pt_br();
        let acoes = acoes_de_edicao(&EstadoEdicao::default(), &t);
        for id in [RECORTAR, COPIAR, COLAR, COLAR_ESPECIAL, DESFAZER, REFAZER] {
            let a = acoes.iter().find(|a| a.id == id).unwrap();
            assert!(!a.esta_habilitada(), "{id}");
            assert!(!a.motivo().unwrap().is_empty(), "{id}");
            assert!(!a.rotulo.starts_with("casca-"), "texto faltando em {id}");
        }
    }

    #[test]
    fn formatos_viram_acoes_no_menu_do_colar() {
        let t = Textos::pt_br();
        let e = EstadoEdicao::completo().formato("latex", "Colar como LaTeX");
        let acoes = acoes_de_edicao(&e, &t);
        let colar = acoes.iter().find(|a| a.id == COLAR).unwrap();
        assert!(colar.e_dividida());
        assert_eq!(
            colar.itens_do_menu(),
            [COLAR_ESPECIAL, "editar.colar-especial.latex"]
        );
        assert!(acoes.iter().any(|a| a.id == "editar.colar-especial.latex"));
        assert!(
            acoes
                .iter()
                .find(|a| a.id == COLAR_ESPECIAL)
                .unwrap()
                .esta_habilitada()
        );
    }

    #[test]
    fn arquivo_tem_rotulo_e_icone_da_casca() {
        let t = Textos::pt_br();
        for id in arquivo::TODAS {
            let a = acao_de_arquivo(&t, id).unwrap();
            assert!(!a.rotulo.starts_with("casca-"), "texto faltando em {id}");
            assert!(!a.icone.is_empty());
        }
        assert!(acao_de_arquivo(&t, "arquivo.outra").is_none());
    }
}
