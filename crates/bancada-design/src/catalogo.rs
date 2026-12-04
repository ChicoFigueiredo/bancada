//! Manifesto, versões e catálogo de temas (spec §4, "Versionamento de temas" e o mínimo do
//! pacote). O catálogo guarda versões completas; a preferência guarda o id e a versão principal.
//! Dentro da principal, vale a versão instalada mais recente; se ela não existir, vale o
//! fallback declarado, sem perder a escolha salva.

use crate::fonte::{FONTE_JSON, FonteDesignSystem};
use crate::tema::{Contraste, ErroDesign, Esquema, TemaDs, resolver};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::fmt;
use std::sync::OnceLock;

/// Versão semântica `maior.menor.correcao`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Versao {
    pub maior: u32,
    pub menor: u32,
    pub correcao: u32,
}

impl Versao {
    pub const fn nova(maior: u32, menor: u32, correcao: u32) -> Self {
        Self {
            maior,
            menor,
            correcao,
        }
    }

    pub fn ler(texto: &str) -> Option<Self> {
        let mut p = texto.trim().split('.').map(|n| n.parse::<u32>().ok());
        let v = Self::nova(p.next()??, p.next()??, p.next()??);
        p.next().is_none().then_some(v)
    }
}

impl Ord for Versao {
    fn cmp(&self, o: &Self) -> Ordering {
        (self.maior, self.menor, self.correcao).cmp(&(o.maior, o.menor, o.correcao))
    }
}

impl PartialOrd for Versao {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl fmt::Display for Versao {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.maior, self.menor, self.correcao)
    }
}

/// O mínimo do pacote de um tema (spec §4): id, versão, compatibilidade, autor, licença,
/// família, esquema, contraste e fallback, mais a referência ao design aprovado.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Manifesto {
    /// Id estável da família (`bancada`, `bruma`…).
    pub id: String,
    pub nome: String,
    pub versao: Versao,
    /// Versão do formato de tokens que o tema cumpre.
    pub compatibilidade: u32,
    pub autor: String,
    pub licenca: String,
    pub esquemas: Vec<Esquema>,
    pub contraste: Contraste,
    /// Família usada enquanto a versão escolhida não estiver instalada.
    pub fallback: String,
    /// A versão aprovada da proposta (Cloud Design) que o tema implementa.
    pub aprovacao: String,
    pub inspiracao: String,
}

impl Manifesto {
    /// Nome exibido com a versão principal (`Bancada V1`).
    pub fn nome_exibido(&self) -> String {
        format!("{} V{}", self.nome, self.versao.maior)
    }
}

/// Versão do formato de tokens desta biblioteca.
pub const FORMATO_DE_TOKENS: u32 = 1;

/// Uma versão instalada de uma família, já resolvida nos dois esquemas.
#[derive(Debug, Clone, PartialEq)]
pub struct Instalada {
    pub manifesto: Manifesto,
    pub claro: TemaDs,
    pub escuro: TemaDs,
}

impl Instalada {
    pub fn no_esquema(&self, esquema: Esquema) -> &TemaDs {
        match esquema {
            Esquema::Claro => &self.claro,
            Esquema::Escuro => &self.escuro,
        }
    }
}

/// O que a preferência guarda: família e versão principal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EscolhaDeTema {
    pub familia: String,
    pub versao_principal: u32,
}

/// Como uma escolha foi atendida.
#[derive(Debug, Clone, PartialEq)]
pub enum Atendimento<'a> {
    /// A versão principal pedida, na mais recente instalada.
    Escolhida(&'a Instalada),
    /// A pedida não está instalada: vale o fallback, e a escolha salva fica como está.
    Fallback {
        usada: &'a Instalada,
        pedida: EscolhaDeTema,
    },
}

impl<'a> Atendimento<'a> {
    pub fn tema(&self) -> &'a Instalada {
        match self {
            Atendimento::Escolhida(t) => t,
            Atendimento::Fallback { usada, .. } => usada,
        }
    }
}

/// O catálogo de temas: as cinco famílias do Bancada e o que mais for instalado.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Catalogo {
    instaladas: Vec<Instalada>,
}

/// Família padrão do catálogo.
pub const FAMILIA_PADRAO: &str = "bancada";

/// As cinco famílias principais, na ordem da galeria.
pub const FAMILIAS: [&str; 5] = ["bancada", "bruma", "oficina", "estudio", "alto-contraste"];

impl Catalogo {
    /// Lê o arquivo-fonte e resolve todas as famílias.
    pub fn da_fonte(fonte: &FonteDesignSystem) -> Result<Self, ErroDesign> {
        let mut c = Catalogo::default();
        for f in &fonte.familias {
            let versao = Versao::ler(&f.versao).ok_or_else(|| ErroDesign::Valor {
                campo: format!("{}.versao", f.id),
                valor: f.versao.clone(),
            })?;
            let claro = resolver(fonte, f, Esquema::Claro)?;
            let escuro = resolver(fonte, f, Esquema::Escuro)?;
            let manifesto = Manifesto {
                id: f.id.clone(),
                nome: f.nome.clone(),
                versao,
                compatibilidade: FORMATO_DE_TOKENS,
                autor: fonte.autor.clone(),
                licenca: fonte.licenca.clone(),
                esquemas: Esquema::TODOS.to_vec(),
                contraste: claro.contraste,
                fallback: FAMILIA_PADRAO.to_owned(),
                aprovacao: fonte.aprovacao.clone(),
                inspiracao: f.inspiracao.clone(),
            };
            c.instalar(Instalada {
                manifesto,
                claro,
                escuro,
            })?;
        }
        Ok(c)
    }

    /// O catálogo embutido no Bancada (as cinco famílias, V1).
    pub fn embutido() -> &'static Catalogo {
        static C: OnceLock<Catalogo> = OnceLock::new();
        C.get_or_init(|| {
            FonteDesignSystem::ler(FONTE_JSON)
                .map_err(|e| ErroDesign::Json(e.to_string()))
                .and_then(|f| Catalogo::da_fonte(&f))
                .unwrap_or_default()
        })
    }

    /// Instala uma versão. Recusa o mesmo id na mesma versão completa e manifesto de outro
    /// formato de tokens.
    pub fn instalar(&mut self, t: Instalada) -> Result<(), ErroDesign> {
        if t.manifesto.compatibilidade != FORMATO_DE_TOKENS {
            return Err(ErroDesign::Valor {
                campo: format!("{}.compatibilidade", t.manifesto.id),
                valor: t.manifesto.compatibilidade.to_string(),
            });
        }
        if self
            .instaladas
            .iter()
            .any(|i| i.manifesto.id == t.manifesto.id && i.manifesto.versao == t.manifesto.versao)
        {
            return Err(ErroDesign::FamiliaRepetida(format!(
                "{} {}",
                t.manifesto.id, t.manifesto.versao
            )));
        }
        self.instaladas.push(t);
        Ok(())
    }

    pub fn instaladas(&self) -> &[Instalada] {
        &self.instaladas
    }

    /// Uma entrada por (família, versão principal), a mais recente de cada, na ordem de
    /// instalação. É o que a galeria e as Opções mostram ("Drácula V1", "Drácula V2").
    pub fn selecionaveis(&self) -> Vec<&Instalada> {
        let mut v: Vec<&Instalada> = Vec::new();
        for i in &self.instaladas {
            let chave = (&i.manifesto.id, i.manifesto.versao.maior);
            if let Some(j) = v
                .iter()
                .position(|x| (&x.manifesto.id, x.manifesto.versao.maior) == chave)
            {
                if i.manifesto.versao > v[j].manifesto.versao {
                    v[j] = i;
                }
            } else {
                v.push(i);
            }
        }
        v
    }

    /// A mais recente instalada da família na versão principal.
    pub fn versao(&self, familia: &str, principal: u32) -> Option<&Instalada> {
        self.instaladas
            .iter()
            .filter(|i| i.manifesto.id == familia && i.manifesto.versao.maior == principal)
            .max_by_key(|i| i.manifesto.versao)
    }

    /// A mais recente de qualquer versão principal.
    pub fn mais_recente(&self, familia: &str) -> Option<&Instalada> {
        self.instaladas
            .iter()
            .filter(|i| i.manifesto.id == familia)
            .max_by_key(|i| i.manifesto.versao)
    }

    /// Atende uma escolha salva. Nunca troca a versão principal sozinho.
    pub fn atender(&self, escolha: &EscolhaDeTema) -> Option<Atendimento<'_>> {
        if let Some(t) = self.versao(&escolha.familia, escolha.versao_principal) {
            return Some(Atendimento::Escolhida(t));
        }
        let fallback = self
            .mais_recente(&escolha.familia)
            .map(|t| t.manifesto.fallback.clone())
            .unwrap_or_else(|| FAMILIA_PADRAO.to_owned());
        let usada = self
            .mais_recente(&fallback)
            .or_else(|| self.mais_recente(FAMILIA_PADRAO))
            .or_else(|| self.instaladas.first())?;
        Some(Atendimento::Fallback {
            usada,
            pedida: escolha.clone(),
        })
    }
}
