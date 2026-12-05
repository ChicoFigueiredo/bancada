//! Textos com Fluent. A casca traz os próprios em `i18n/<idioma>/casca.ftl`, embutidos no
//! binário (o app é offline e a tradução nunca pode faltar). O app acrescenta os dele com
//! [`Textos::acrescentar`] e pode usar o mesmo `Textos` para os rótulos das Ações.

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource, FluentValue};
use std::fmt;
use unic_langid::LanguageIdentifier;

const CASCA_PT_BR: &str = include_str!("../i18n/pt-BR/casca.ftl");
const CASCA_EN_US: &str = include_str!("../i18n/en-US/casca.ftl");

/// Idioma dos textos da casca. O padrão é `PtBr`. `EnUs` traduz os rótulos, as dicas e os
/// motivos das Ações comuns (edição, Inserir símbolo, Arquivo); o resto cai no pt-BR.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Idioma {
    #[default]
    PtBr,
    EnUs,
}

impl Idioma {
    fn identificador(self) -> LanguageIdentifier {
        match self {
            Idioma::PtBr => unic_langid::langid!("pt-BR"),
            Idioma::EnUs => unic_langid::langid!("en-US"),
        }
    }
}

/// Por que um recurso Fluent foi recusado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErroTextos(pub String);

impl fmt::Display for ErroTextos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "recurso Fluent inválido: {}", self.0)
    }
}

impl std::error::Error for ErroTextos {}

/// Os textos de um idioma.
pub struct Textos {
    pacote: FluentBundle<FluentResource>,
    idioma: Idioma,
    /// Recursos acrescentados pelo app, para refazer o pacote em [`Textos::com_idioma`].
    extras: Vec<String>,
}

impl fmt::Debug for Textos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Textos")
            .field("idiomas", &self.pacote.locales)
            .finish_non_exhaustive()
    }
}

impl Default for Textos {
    fn default() -> Self {
        Self::pt_br()
    }
}

impl Textos {
    /// pt-BR com os textos da casca.
    pub fn pt_br() -> Self {
        Self::novo(Idioma::PtBr)
    }

    /// en-US: as Ações comuns traduzidas; o que não tem tradução cai no pt-BR.
    pub fn en_us() -> Self {
        Self::novo(Idioma::EnUs)
    }

    /// Os textos da casca no idioma dado.
    pub fn novo(idioma: Idioma) -> Self {
        let mut pacote = FluentBundle::new(vec![idioma.identificador()]);
        // Sem os caracteres de isolamento bidirecional: a interface é só da esquerda para a
        // direita, e eles apareceriam como quadradinhos em algumas fontes.
        pacote.set_use_isolating(false);
        let mut textos = Self {
            pacote,
            idioma,
            extras: Vec::new(),
        };
        // Os recursos embutidos são conferidos pelos testes; erro aqui é de build.
        if let Err(erro) = textos.acrescentar_base(CASCA_PT_BR, false) {
            debug_assert!(false, "casca.ftl inválido: {erro}");
        }
        if idioma == Idioma::EnUs
            && let Err(erro) = textos.acrescentar_base(CASCA_EN_US, true)
        {
            debug_assert!(false, "casca.ftl (en-US) inválido: {erro}");
        }
        textos
    }

    /// O idioma destes textos.
    pub fn idioma(&self) -> Idioma {
        self.idioma
    }

    /// Os mesmos textos da casca no outro idioma, mantendo os recursos que o app acrescentou.
    pub fn com_idioma(self, idioma: Idioma) -> Self {
        if self.idioma == idioma {
            return self;
        }
        let mut novo = Self::novo(idioma);
        for ftl in self.extras {
            // Já foram aceitos antes; um id repetido com a base é recusado como sempre.
            let _ = novo.acrescentar(&ftl);
        }
        novo
    }

    fn acrescentar_base(&mut self, ftl: &str, sobrepor: bool) -> Result<(), ErroTextos> {
        let recurso = FluentResource::try_new(ftl.to_owned())
            .map_err(|(_, erros)| ErroTextos(format!("{erros:?}")))?;
        if sobrepor {
            self.pacote.add_resource_overriding(recurso);
            Ok(())
        } else {
            self.pacote
                .add_resource(recurso)
                .map_err(|erros| ErroTextos(format!("{erros:?}")))
        }
    }

    /// Acrescenta um recurso `.ftl` do app. Uma mensagem com id já existente é recusada (os ids
    /// da casca começam por `casca-`).
    pub fn acrescentar(&mut self, ftl: &str) -> Result<(), ErroTextos> {
        let recurso = FluentResource::try_new(ftl.to_owned())
            .map_err(|(_, erros)| ErroTextos(format!("{erros:?}")))?;
        self.pacote
            .add_resource(recurso)
            .map_err(|erros| ErroTextos(format!("{erros:?}")))?;
        self.extras.push(ftl.to_owned());
        Ok(())
    }

    pub fn tem(&self, id: &str) -> bool {
        self.pacote.has_message(id)
    }

    /// O texto da mensagem; o próprio id se faltar (visível, para ninguém deixar passar).
    pub fn t(&self, id: &str) -> String {
        self.formatar(id, None)
    }

    /// O texto com argumentos (`{ $nome }`).
    pub fn t_com(&self, id: &str, args: &[(&str, &str)]) -> String {
        let mut fa = FluentArgs::new();
        for (k, v) in args {
            fa.set(*k, FluentValue::from(*v));
        }
        self.formatar(id, Some(&fa))
    }

    fn formatar(&self, id: &str, args: Option<&FluentArgs>) -> String {
        let Some(msg) = self.pacote.get_message(id) else {
            return id.to_owned();
        };
        let Some(padrao) = msg.value() else {
            return id.to_owned();
        };
        let mut erros = Vec::new();
        self.pacote
            .format_pattern(padrao, args, &mut erros)
            .into_owned()
    }
}

/// Os textos fixos que o desenho dos botões, a Paleta e o leitor de tela precisam e que a
/// `Textos` não alcança (a `Ui` não a carrega). A `Casca` resolve-os uma vez por quadro e os
/// guarda no `egui::Context`; sem casca (widget solto, testes) valem os padrões em pt-BR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct TextosFixos {
    /// "Alt, depois {letras}".
    keytip: String,
    pub abre_o_grupo: String,
    /// "Mais opções de {nome}".
    mais_opcoes: String,
    pub ligada: String,
    pub desligada: String,
    pub mudando: String,
    pub atencao: String,
    pub erro: String,
    /// "Inserir símbolo (Ctrl+Shift+Espaço)": nome e dica do botão Ω dos campos.
    simbolo: String,
    /// O mesmo com `Cmd` (macOS).
    simbolo_mac: String,
}

const MARCA_LETRAS: &str = "{letras}";
const MARCA_NOME: &str = "{nome}";

impl Default for TextosFixos {
    fn default() -> Self {
        Self::de(&Textos::pt_br())
    }
}

impl TextosFixos {
    pub(crate) fn de(t: &Textos) -> Self {
        Self {
            keytip: t.t_com("casca-dica-keytip", &[("letras", MARCA_LETRAS)]),
            abre_o_grupo: t.t("casca-dica-abre-o-grupo"),
            mais_opcoes: t.t_com("casca-mais-opcoes-de", &[("nome", MARCA_NOME)]),
            ligada: t.t("casca-estado-ligada"),
            desligada: t.t("casca-estado-desligada"),
            mudando: t.t("casca-estado-mudando"),
            atencao: t.t("casca-estado-atencao"),
            erro: t.t("casca-estado-erro"),
            simbolo: t.t("casca-botao-simbolo"),
            simbolo_mac: t.t("casca-botao-simbolo-mac"),
        }
    }

    fn id() -> egui::Id {
        egui::Id::new("bancada.textos-fixos")
    }

    /// Guarda no `Context` (uma vez por quadro, em `Casca::desenhar`).
    pub(crate) fn guardar(&self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(Self::id(), self.clone()));
    }

    /// Os do `Context`, ou os padrões em pt-BR.
    pub(crate) fn do_contexto(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp::<Self>(Self::id()))
            .unwrap_or_default()
    }

    pub(crate) fn rodape_do_keytip(&self, letras: &str) -> String {
        self.keytip.replace(MARCA_LETRAS, letras)
    }

    /// Nome e dica do botão Ω de um campo (`Cmd` no macOS, `Ctrl` nos outros).
    pub(crate) fn inserir_simbolo(&self, macos: bool) -> &str {
        if macos {
            &self.simbolo_mac
        } else {
            &self.simbolo
        }
    }

    pub(crate) fn mais_opcoes_de(&self, nome: &str) -> String {
        self.mais_opcoes.replace(MARCA_NOME, nome)
    }

    pub(crate) fn estado(&self, e: &crate::acoes::EstadoChave) -> &str {
        use crate::acoes::EstadoChave as E;
        match e {
            E::Ligada => &self.ligada,
            E::Desligada => &self.desligada,
            E::Mudando => &self.mudando,
            E::Atencao(_) => &self.atencao,
            E::Erro(_) => &self.erro,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn textos_fixos_vem_do_fluent() {
        let mut t = Textos::pt_br();
        let f = TextosFixos::de(&t);
        assert_eq!(f.rodape_do_keytip("DS"), "Alt, depois DS");
        assert_eq!(f.mais_opcoes_de("Colar"), "Mais opções de Colar");
        assert_eq!(f.erro, "Erro");
        assert_eq!(
            f.inserir_simbolo(false),
            "Inserir símbolo (Ctrl+Shift+Espaço)"
        );
        assert_eq!(
            f.inserir_simbolo(true),
            "Inserir símbolo (Cmd+Shift+Espaço)"
        );
        let en = TextosFixos::de(&Textos::en_us());
        assert_eq!(
            en.inserir_simbolo(false),
            "Insert symbol (Ctrl+Shift+Space)"
        );
        assert_eq!(en.inserir_simbolo(true), "Insert symbol (Cmd+Shift+Space)");
        assert_eq!(TextosFixos::default(), f);
        // Um app em outro idioma troca o recurso inteiro; aqui só conferimos que o id existe.
        assert!(t.tem("casca-dica-abre-o-grupo"));
        t.acrescentar("app-x = x").unwrap();
    }

    #[test]
    fn textos_da_casca_em_pt_br() {
        let t = Textos::pt_br();
        assert_eq!(t.t("casca-voltar"), "Voltar");
        assert_eq!(
            t.t_com("casca-painel", &[("nome", "Detalhe")]),
            "Painel Detalhe"
        );
        assert_eq!(t.t("nao-existe"), "nao-existe");
    }

    #[test]
    fn todo_texto_da_casca_usado_no_codigo_existe_no_ftl() {
        let t = Textos::pt_br();
        let fontes = [
            include_str!("casca.rs"),
            include_str!("vista.rs"),
            include_str!("paleta.rs"),
            include_str!("notificacoes/vista.rs"),
        ];
        let mut usados = 0;
        for fonte in fontes {
            for (pos, _) in fonte.match_indices("(\"casca-") {
                let resto = &fonte[pos + 2..];
                let fim = resto.find('"').unwrap_or(0);
                let id = &resto[..fim];
                assert!(t.tem(id), "falta no casca.ftl: {id}");
                usados += 1;
            }
        }
        assert!(usados > 20, "achou só {usados} usos");
    }

    #[test]
    fn o_app_acrescenta_os_dele_sem_sobrescrever() {
        let mut t = Textos::pt_br();
        t.acrescentar("sbf-triagem = Triagem").unwrap();
        assert_eq!(t.t("sbf-triagem"), "Triagem");
        assert!(t.acrescentar("casca-voltar = Outro").is_err());
        assert_eq!(t.t("casca-voltar"), "Voltar");
        assert!(t.acrescentar("isto não é fluent {").is_err());
    }
}
