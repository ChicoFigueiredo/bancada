//! Ajudas para os testes dos apps (funções puras, sem janela).

use crate::acoes::{Acao, IdAcao};
use crate::icones::FamiliaDeIcones;
use crate::ribbon::Aba;
use std::collections::HashSet;

/// As Ações referenciadas pela Ribbon (nos Grupos das `abas`, visíveis ou não) que não têm
/// ícone resolvível na `icones` (nome vazio ou sem glifo no app nem no conjunto-base), na ordem
/// em que aparecem, sem repetição. Ids que não estão em `acoes` são ignorados (quem os
/// valida é `validar_abas`). Os apps chamam isto nos próprios testes:
///
/// ```ignore
/// assert!(acoes_sem_icone(&app.acoes(), &app.abas(), &icones()).is_empty());
/// ```
pub fn acoes_sem_icone(acoes: &[Acao], abas: &[Aba], icones: &FamiliaDeIcones) -> Vec<IdAcao> {
    let mut vistos = HashSet::new();
    let mut fora = Vec::new();
    for id in abas.iter().flat_map(Aba::acoes) {
        if !vistos.insert(id) {
            continue;
        }
        let Some(acao) = acoes.iter().find(|a| a.id == id) else {
            continue;
        };
        if icones.glifo_e_familia(&acao.icone).is_none() {
            fora.push(acao.id.clone());
        }
    }
    fora
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::ribbon::Grupo;

    #[test]
    fn lista_so_as_da_ribbon_sem_icone_e_sem_repetir() {
        let acoes = vec![
            Acao::nova("a.novo", "Novo").icone("novo"),
            Acao::nova("a.mudo", "Mudo"),
            Acao::nova("a.estranho", "Estranho").icone("nao-existe"),
            Acao::nova("a.solto", "Solto"),
            Acao::nova("a.app", "App").icone("so-do-app"),
        ];
        let abas = vec![
            Aba::nova("inicio", "Início", "C")
                .grupo(Grupo::novo(
                    "g",
                    "G",
                    &["a.novo", "a.mudo", "a.estranho", "a.app", "a.fantasma"],
                ))
                .grupo(Grupo::novo("h", "H", &["a.mudo"])),
        ];
        let sem_base = FamiliaDeIcones::sem_fonte().glifo("so-do-app", "x");
        assert_eq!(
            acoes_sem_icone(&acoes, &abas, &sem_base),
            vec!["a.novo", "a.mudo", "a.estranho"]
        );
        assert_eq!(
            acoes_sem_icone(&acoes, &abas, &sem_base.com_base()),
            vec!["a.mudo", "a.estranho"]
        );
    }
}
