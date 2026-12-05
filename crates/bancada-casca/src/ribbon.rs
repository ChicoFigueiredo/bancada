//! Modelo puro do Ribbon (sem desenho): abas do app (normais e contextuais), grupos que
//! referenciam a lista única de Ações, os três modos (clássico, simples e recolhido), o corte
//! do modo simples e a máquina de estados dos KeyTips. Porte do `ribbon/model.rs` do Chess
//! Studio, agora parametrizado pelo app.

use crate::acoes::{IdAcao, ListaDeAcoes};
use crate::i18n::Textos;
use std::collections::HashSet;
use std::fmt;

/// Id da aba fixa Arquivo (a vista Arquivo, §7.4). Sempre presente, em qualquer modo.
pub const ABA_ARQUIVO: &str = "casca.aba.arquivo";
/// Id da aba fixa Início.
pub const ABA_INICIO: &str = "casca.aba.inicio";
/// Id da aba fixa Inserir.
pub const ABA_INSERIR: &str = "casca.aba.inserir";
/// Id da aba fixa Exibir.
pub const ABA_EXIBIR: &str = "casca.aba.exibir";
/// KeyTip reservado para a aba Arquivo.
pub const KEYTIP_ARQUIVO: &str = "A";
/// KeyTip reservado para a aba Início.
pub const KEYTIP_INICIO: &str = "I";
/// KeyTip reservado para a aba Inserir.
pub const KEYTIP_INSERIR: &str = "N";
/// KeyTip reservado para a aba Exibir.
pub const KEYTIP_EXIBIR: &str = "X";

/// As abas fixas dos apps (§7.6), nesta ordem, com id, nome e KeyTip estáveis.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AbaFixa {
    /// A vista Arquivo; seus grupos, se o app der algum, são ignorados.
    Arquivo,
    Inicio,
    Inserir,
    Exibir,
}

impl AbaFixa {
    /// As quatro, na ordem da faixa.
    pub const TODAS: [AbaFixa; 4] = [
        AbaFixa::Arquivo,
        AbaFixa::Inicio,
        AbaFixa::Inserir,
        AbaFixa::Exibir,
    ];

    pub fn id(self) -> &'static str {
        match self {
            AbaFixa::Arquivo => ABA_ARQUIVO,
            AbaFixa::Inicio => ABA_INICIO,
            AbaFixa::Inserir => ABA_INSERIR,
            AbaFixa::Exibir => ABA_EXIBIR,
        }
    }

    pub fn keytip(self) -> &'static str {
        match self {
            AbaFixa::Arquivo => KEYTIP_ARQUIVO,
            AbaFixa::Inicio => KEYTIP_INICIO,
            AbaFixa::Inserir => KEYTIP_INSERIR,
            AbaFixa::Exibir => KEYTIP_EXIBIR,
        }
    }

    /// O nome em pt-BR (a casca usa o do Fluent, `casca-aba-*`).
    pub fn rotulo(self) -> &'static str {
        match self {
            AbaFixa::Arquivo => "Arquivo",
            AbaFixa::Inicio => "Início",
            AbaFixa::Inserir => "Inserir",
            AbaFixa::Exibir => "Exibir",
        }
    }

    fn chave_de_texto(self) -> &'static str {
        match self {
            AbaFixa::Arquivo => "casca-aba-arquivo",
            AbaFixa::Inicio => "casca-aba-inicio",
            AbaFixa::Inserir => "casca-aba-inserir",
            AbaFixa::Exibir => "casca-aba-exibir",
        }
    }

    /// A aba fixa com este id.
    pub fn de_id(id: &str) -> Option<AbaFixa> {
        Self::TODAS.into_iter().find(|a| a.id() == id)
    }
}

/// O id é de uma aba fixa?
pub fn e_fixa(id: &str) -> bool {
    AbaFixa::de_id(id).is_some()
}

/// O id do botão da guia na faixa (o foco volta a ele quando a vista Arquivo fecha).
pub fn id_da_guia(id: &str) -> egui::Id {
    egui::Id::new(("casca.guia", id))
}

/// Um grupo do corpo de uma aba: rótulo e as Ações, na ordem, cada uma com o tamanho que o app
/// declara ([`TamanhoAcao`]). `Grupo::novo` mantém o padrão: a primeira Ação grande e o resto
/// médio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grupo {
    pub id: String,
    pub rotulo: String,
    pub acoes: Vec<IdAcao>,
    /// Tamanho de cada Ação, na mesma ordem de `acoes`. Se for mais curto (alguém acrescentou
    /// em `acoes` direto), o que falta segue o padrão: a primeira Grande, as outras Médias.
    pub tamanhos: Vec<TamanhoAcao>,
    /// Controle desenhado pelo próprio app (seletor com busca, campo, deslizante), antes das
    /// Ações do grupo. A casca chama [`crate::AppCasca::desenhar_controle_ribbon`] com este id.
    pub controle: Option<String>,
    /// Nome do ícone do grupo recolhido; sem ele vale o da primeira Ação.
    pub icone: Option<String>,
    /// Quem reduz por último quando falta largura: maior número, mais tarde. O padrão é 0.
    pub prioridade: i32,
    /// A Ação que abre as opções completas do grupo (o lançador, a setinha ↘ ao lado do
    /// rótulo). Não conta entre as `acoes` do grupo: não entra na redução nem na largura.
    pub lancador: Option<IdAcao>,
}

impl Grupo {
    pub fn novo(id: impl Into<String>, rotulo: impl Into<String>, acoes: &[&str]) -> Self {
        let mut grupo = Self {
            id: id.into(),
            rotulo: rotulo.into(),
            acoes: acoes.iter().map(|a| (*a).to_owned()).collect(),
            tamanhos: Vec::new(),
            controle: None,
            icone: None,
            prioridade: 0,
            lancador: None,
        };
        grupo.completar_tamanhos();
        grupo
    }

    /// O tamanho declarado da Ação na posição `i`.
    pub fn tamanho_da(&self, i: usize) -> TamanhoAcao {
        self.tamanhos.get(i).copied().unwrap_or(if i == 0 {
            TamanhoAcao::Grande
        } else {
            TamanhoAcao::Medio
        })
    }

    fn completar_tamanhos(&mut self) {
        while self.tamanhos.len() < self.acoes.len() {
            let t = self.tamanho_da(self.tamanhos.len());
            self.tamanhos.push(t);
        }
    }

    fn com_acao(mut self, id: impl Into<String>, tamanho: TamanhoAcao) -> Self {
        self.completar_tamanhos();
        self.acoes.push(id.into());
        self.tamanhos.push(tamanho);
        self
    }

    /// Acrescenta uma Ação Grande (ícone de 32, rótulo embaixo).
    pub fn grande(self, id: impl Into<String>) -> Self {
        self.com_acao(id, TamanhoAcao::Grande)
    }

    /// Acrescenta uma Ação Média (ícone de 16, rótulo ao lado).
    pub fn media(self, id: impl Into<String>) -> Self {
        self.com_acao(id, TamanhoAcao::Medio)
    }

    /// Acrescenta uma Ação Pequena (só o ícone; o rótulo vai na dica).
    pub fn pequena(self, id: impl Into<String>) -> Self {
        self.com_acao(id, TamanhoAcao::Pequeno)
    }

    /// O ícone do botão em que o grupo se recolhe.
    pub fn icone(mut self, nome: impl Into<String>) -> Self {
        self.icone = Some(nome.into());
        self
    }

    /// A prioridade na redução: maior número reduz mais tarde (ver [`reduzir`]).
    pub fn prioridade(mut self, n: i32) -> Self {
        self.prioridade = n;
        self
    }

    /// O lançador do grupo: a Ação (da lista única) que abre as opções completas dele. Aparece
    /// como um botãozinho ↘ ao lado do rótulo do grupo; a Ação não precisa estar em `acoes`.
    pub fn lancador(mut self, id_acao: impl Into<String>) -> Self {
        self.lancador = Some(id_acao.into());
        self
    }

    /// Acrescenta um controle desenhado pelo app (ver [`Grupo::controle`]).
    pub fn com_controle(mut self, id: impl Into<String>) -> Self {
        self.controle = Some(id.into());
        self
    }
}

/// Uma aba do Ribbon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aba {
    pub id: String,
    pub rotulo: String,
    /// Letra(s) do KeyTip, únicas entre as abas visíveis.
    pub keytip: String,
    /// Aba contextual: só aparece quando `visivel` (por exemplo "Achado", com um selecionado).
    pub contextual: bool,
    pub visivel: bool,
    pub grupos: Vec<Grupo>,
}

impl Aba {
    pub fn nova(id: impl Into<String>, rotulo: impl Into<String>, keytip: &str) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            keytip: keytip.to_ascii_uppercase(),
            contextual: false,
            visivel: true,
            grupos: Vec::new(),
        }
    }

    /// Contribui grupos para uma aba fixa (§7.6): `Aba::fixa(AbaFixa::Inicio).grupo(..)`. Uma
    /// aba do app com o mesmo id (`ids::ABA_INICIO`…) tem o mesmo efeito. O nome e o KeyTip são
    /// sempre os da casca; um grupo do app com o id de um grupo da casca o substitui.
    pub fn fixa(fixa: AbaFixa) -> Self {
        Self::nova(fixa.id(), fixa.rotulo(), fixa.keytip())
    }

    /// É uma aba fixa?
    pub fn e_fixa(&self) -> bool {
        e_fixa(&self.id)
    }

    /// Aba contextual, visível só quando `visivel`.
    pub fn contextual(mut self, visivel: bool) -> Self {
        self.contextual = true;
        self.visivel = visivel;
        self
    }

    pub fn grupo(mut self, grupo: Grupo) -> Self {
        self.grupos.push(grupo);
        self
    }

    /// Todas as Ações que a aba referencia: as dos grupos e, ao fim, os lançadores (que têm
    /// KeyTip e precisam existir na lista).
    pub fn acoes(&self) -> impl Iterator<Item = &str> {
        let dos_grupos = self
            .grupos
            .iter()
            .flat_map(|g| g.acoes.iter().map(String::as_str));
        let lancadores = self.grupos.iter().filter_map(|g| g.lancador.as_deref());
        dos_grupos.chain(lancadores)
    }
}

/// Por que o conjunto de abas não é válido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ErroAbas {
    IdRepetido(String),
    KeyTipRepetido(String),
    /// Aba que referencia uma Ação que não está na lista única.
    AcaoInexistente {
        aba: String,
        acao: String,
    },
    /// Duas Ações da mesma aba com o mesmo KeyTip, ou um KeyTip prefixo de outro.
    KeyTipDeAcaoAmbiguo {
        aba: String,
        keytip: String,
    },
}

impl fmt::Display for ErroAbas {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ErroAbas::IdRepetido(id) => write!(f, "aba repetida: {id}"),
            ErroAbas::KeyTipRepetido(k) => write!(f, "KeyTip de aba repetido: {k}"),
            ErroAbas::AcaoInexistente { aba, acao } => {
                write!(f, "a aba {aba} usa a Ação {acao}, que não está na lista")
            }
            ErroAbas::KeyTipDeAcaoAmbiguo { aba, keytip } => {
                write!(f, "KeyTip ambíguo na aba {aba}: {keytip}")
            }
        }
    }
}

impl std::error::Error for ErroAbas {}

/// Confere as abas contra a lista de Ações: ids e KeyTips únicos, toda Ação referenciada existe
/// e, dentro de cada aba, nenhum KeyTip repete nem é prefixo de outro (senão o de duas letras
/// nunca seria alcançado).
pub fn validar_abas(abas: &[Aba], acoes: &ListaDeAcoes) -> Result<(), ErroAbas> {
    let mut ids = HashSet::new();
    // As letras das quatro abas fixas são reservadas; uma aba do app com o id de uma fixa se
    // funde a ela e pode repetir a letra dela.
    let mut keytips: HashSet<String> = AbaFixa::TODAS
        .iter()
        .map(|f| f.keytip().to_owned())
        .collect();
    for aba in abas {
        if !ids.insert(aba.id.as_str()) {
            return Err(ErroAbas::IdRepetido(aba.id.clone()));
        }
        let fixa = AbaFixa::TODAS.iter().copied().find(|f| f.id() == aba.id);
        let mesma_letra_da_fixa = fixa.is_some_and(|f| f.keytip() == aba.keytip);
        if !aba.keytip.is_empty() && !mesma_letra_da_fixa && !keytips.insert(aba.keytip.clone()) {
            return Err(ErroAbas::KeyTipRepetido(aba.keytip.clone()));
        }
        let mut letras: Vec<&str> = Vec::new();
        let mut vistas = HashSet::new();
        for id in aba.acoes() {
            // A mesma Ação em dois grupos da aba usa o mesmo KeyTip: não é ambiguidade.
            if !vistas.insert(id) {
                continue;
            }
            let Some(acao) = acoes.get(id) else {
                return Err(ErroAbas::AcaoInexistente {
                    aba: aba.id.clone(),
                    acao: id.to_owned(),
                });
            };
            if acao.keytip.is_empty() {
                continue;
            }
            if letras
                .iter()
                .any(|l| l.starts_with(&acao.keytip) || acao.keytip.starts_with(l))
            {
                return Err(ErroAbas::KeyTipDeAcaoAmbiguo {
                    aba: aba.id.clone(),
                    keytip: acao.keytip.clone(),
                });
            }
            letras.push(&acao.keytip);
        }
    }
    Ok(())
}

/// O que uma aba mostra na faixa: a aba Arquivo (bastidores) ou uma aba do app.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Guia {
    Arquivo,
    Aba(String),
}

/// As guias visíveis, na ordem: Arquivo (se houver bastidores), as normais e as contextuais
/// visíveis (as contextuais sempre depois das normais, como no Office).
pub fn guias_visiveis(abas: &[Aba], com_arquivo: bool) -> Vec<Guia> {
    let mut guias = Vec::new();
    if com_arquivo {
        guias.push(Guia::Arquivo);
    }
    guias.extend(
        abas.iter()
            .filter(|a| !a.contextual && a.visivel)
            .map(|a| Guia::Aba(a.id.clone())),
    );
    guias.extend(
        abas.iter()
            .filter(|a| a.contextual && a.visivel)
            .map(|a| Guia::Aba(a.id.clone())),
    );
    guias
}

/// Os grupos que a casca põe nas abas fixas. Início: Edição (Colar, Recortar, Copiar). Inserir:
/// Símbolos. Exibir: Painéis do dock, Ribbon, Menu lateral e Janela (as Ações `casca.*`).
fn grupos_da_casca(fixa: AbaFixa, t: &Textos, paineis: &[String]) -> Vec<Grupo> {
    use crate::casca::ids;
    use crate::comandos_comuns as c;
    let medias = |id: &str, chave: &str, acoes: &[&str]| {
        acoes
            .iter()
            .fold(Grupo::novo(id, t.t(chave), &[]), |g, a| g.media(*a))
    };
    match fixa {
        AbaFixa::Arquivo => Vec::new(),
        AbaFixa::Inicio => vec![
            Grupo::novo("edicao", t.t("casca-grupo-edicao"), &[])
                .grande(c::COLAR)
                .media(c::RECORTAR)
                .media(c::COPIAR)
                .icone("colar"),
        ],
        AbaFixa::Inserir => vec![
            Grupo::novo(
                "simbolos",
                t.t("casca-grupo-simbolos"),
                &[c::INSERIR_SIMBOLO],
            )
            .icone("simbolo-unicode"),
        ],
        AbaFixa::Exibir => {
            let mut grupos = Vec::new();
            if !paineis.is_empty() {
                let ids: Vec<String> = paineis.iter().map(|p| ids::painel(p)).collect();
                let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
                grupos
                    .push(medias("paineis", "casca-grupo-paineis", &refs).icone("painel-direito"));
            }
            grupos.push(
                medias(
                    "ribbon",
                    "casca-grupo-ribbon",
                    &[
                        ids::RIBBON_CLASSICO,
                        ids::RIBBON_SIMPLES,
                        ids::RIBBON_RECOLHER,
                    ],
                )
                .icone("ribbon-classico"),
            );
            grupos.push(
                medias(
                    "menu",
                    "casca-grupo-menu",
                    &[ids::MENU_PLANO, ids::MENU_ACORDEAO, ids::MENU_SUBMENUS],
                )
                .icone("menu-plano"),
            );
            grupos.push(
                medias(
                    "janela",
                    "casca-grupo-janela",
                    &[
                        ids::TELA_CHEIA,
                        ids::MODO_FOCO,
                        ids::DENSIDADE_COMPACTA,
                        ids::MAPA_DE_ATALHOS,
                    ],
                )
                .icone("tela-cheia"),
            );
            grupos
        }
    }
}

/// Monta as abas do quadro (§7.6): as fixas Início, Inserir e Exibir primeiro, com os grupos da
/// casca e os que o app contribuiu (abas do app com o id de uma fixa se fundem a ela), depois as
/// abas específicas do app e, por fim, as contextuais. A vista Arquivo não é uma aba com corpo
/// (ver [`Guia::Arquivo`]): o app não contribui grupos para ela.
///
/// Na fusão, um grupo do app com o id de um grupo da casca o substitui no lugar. Os grupos da
/// casca vêm antes dos do app em Início e depois deles em Inserir e Exibir.
pub(crate) fn montar_abas(do_app: Vec<Aba>, t: &Textos, paineis: &[String]) -> Vec<Aba> {
    let mut saida: Vec<Aba> = Vec::new();
    for fixa in [AbaFixa::Inicio, AbaFixa::Inserir, AbaFixa::Exibir] {
        let casca = grupos_da_casca(fixa, t, paineis);
        let mut do_app_grupos: Vec<Grupo> = Vec::new();
        for aba in do_app.iter().filter(|a| a.id == fixa.id()) {
            do_app_grupos.extend(aba.grupos.iter().cloned());
        }
        let mut grupos: Vec<Grupo> = casca;
        let casca_primeiro = fixa == AbaFixa::Inicio;
        let mut novos: Vec<Grupo> = Vec::new();
        for g in do_app_grupos {
            match grupos.iter().position(|c| c.id == g.id) {
                Some(i) => grupos[i] = g,
                None => novos.push(g),
            }
        }
        if casca_primeiro {
            grupos.extend(novos);
        } else {
            // Os do app vão antes dos da casca que sobraram.
            let mut todos = novos;
            todos.extend(grupos);
            grupos = todos;
        }
        saida.push(Aba {
            id: fixa.id().to_owned(),
            rotulo: t.t(fixa.chave_de_texto()),
            keytip: fixa.keytip().to_owned(),
            contextual: false,
            visivel: true,
            grupos,
        });
    }
    saida.extend(do_app.iter().filter(|a| !a.e_fixa()).cloned());
    saida
}

/// Modo do Ribbon.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModoRibbon {
    /// Grupos com botão grande e rótulos de grupo.
    #[default]
    Classico,
    /// Uma linha só; o que não cabe vai para o menu "⋯".
    Simples,
    /// Só as abas; o corpo abre por cima ao clicar numa aba e fecha ao executar.
    Recolhido,
}

/// Quantos quadros o pedido de abrir um grupo recolhido espera o grupo ficar recolhido.
const QUADROS_DO_PEDIDO_DE_GRUPO: u8 = 6;

/// Estado do Ribbon que persiste entre quadros.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EstadoRibbon {
    pub modo: ModoRibbon,
    /// Modo a que o Ctrl+F1 volta ao expandir.
    pub modo_expandido: ModoRibbon,
    /// Aba ativa (id do app); `None` até a primeira escolha.
    pub aba_ativa: Option<String>,
    /// No modo recolhido: o corpo está aberto por cima.
    pub corpo_aberto: bool,
    /// A vista Arquivo (§7.4) está aberta.
    pub bastidores_abertos: bool,
    /// Grupo recolhido cujo painel está aberto, como `"<aba>/<grupo>"`.
    pub grupo_aberto: Option<String>,
    /// Pedido de abrir o painel de um grupo recolhido (`"<aba>/<grupo>"`) e quadros restantes
    /// para o grupo aparecer recolhido; o corpo o resolve quando mede os degraus.
    pub grupo_pedido: Option<(String, u8)>,
    /// A última aba fixa que a pessoa escolheu: para onde a Ribbon volta quando a contextual
    /// ativa some.
    pub ultima_fixa: Option<String>,
    /// O controle a que o foco volta quando a vista Arquivo fecha.
    pub origem_foco: Option<egui::Id>,
    /// A vista Arquivo estava aberta no quadro anterior (para detectar abrir e fechar).
    pub(crate) arquivo_visto_aberto: bool,
}

impl EstadoRibbon {
    /// Ctrl+F1: recolhe ou volta ao último modo expandido.
    pub fn alternar_recolhido(&mut self) {
        if self.modo == ModoRibbon::Recolhido {
            self.modo = self.modo_expandido_ou_padrao();
        } else {
            self.modo_expandido = self.modo;
            self.modo = ModoRibbon::Recolhido;
        }
        self.corpo_aberto = false;
        self.grupo_aberto = None;
    }

    fn modo_expandido_ou_padrao(&self) -> ModoRibbon {
        match self.modo_expandido {
            ModoRibbon::Recolhido => ModoRibbon::Classico,
            outro => outro,
        }
    }

    pub fn definir_modo(&mut self, modo: ModoRibbon) {
        if modo != ModoRibbon::Recolhido {
            self.modo_expandido = modo;
        }
        self.modo = modo;
        self.corpo_aberto = false;
        self.grupo_aberto = None;
    }

    /// Escolhe uma aba (pelo usuário ou por pedido). Uma fixa vira também a "última fixa".
    pub fn selecionar_aba(&mut self, id: &str) {
        if e_fixa(id) {
            self.ultima_fixa = Some(id.to_owned());
        }
        self.aba_ativa = Some(id.to_owned());
    }

    /// Torna a aba a ativa sem abrir o corpo (o `Pedido::AbrirAba`). `ABA_ARQUIVO` abre a vista
    /// Arquivo.
    pub fn abrir_aba(&mut self, id: &str) {
        if id == ABA_ARQUIVO {
            self.clicar_guia(&Guia::Arquivo, false);
        } else {
            self.bastidores_abertos = false;
            self.selecionar_aba(id);
        }
    }

    /// Pede o painel de um grupo recolhido (o `Pedido::AbrirGrupoRecolhido`): ativa a aba, abre o
    /// corpo no modo recolhido e deixa o pedido valer por alguns quadros, até o Ribbon medir os
    /// grupos e o grupo aparecer recolhido.
    pub fn pedir_grupo_recolhido(&mut self, aba: &str, grupo: &str) {
        self.abrir_aba(aba);
        if self.modo == ModoRibbon::Recolhido {
            self.corpo_aberto = true;
        }
        self.grupo_aberto = None;
        self.grupo_pedido = Some((format!("{aba}/{grupo}"), QUADROS_DO_PEDIDO_DE_GRUPO));
    }

    /// Clique numa guia. Arquivo abre a vista Arquivo (o foco volta à guia ao fechar). Duplo
    /// clique numa aba alterna o recolhido (Office). No modo recolhido, o clique abre ou fecha o
    /// corpo por cima.
    pub fn clicar_guia(&mut self, guia: &Guia, duplo: bool) {
        self.grupo_aberto = None;
        match guia {
            Guia::Arquivo => {
                if !self.bastidores_abertos {
                    self.origem_foco = Some(id_da_guia(ABA_ARQUIVO));
                }
                self.bastidores_abertos = true;
                self.corpo_aberto = false;
            }
            Guia::Aba(id) => {
                self.bastidores_abertos = false;
                if duplo {
                    self.selecionar_aba(id);
                    self.alternar_recolhido();
                    return;
                }
                if self.modo == ModoRibbon::Recolhido {
                    let mesma = self.aba_ativa.as_deref() == Some(id.as_str());
                    self.corpo_aberto = !(mesma && self.corpo_aberto);
                }
                self.selecionar_aba(id);
            }
        }
    }

    /// Depois de executar uma Ação: no modo recolhido o corpo fecha.
    pub fn apos_executar(&mut self) {
        self.grupo_aberto = None;
        if self.modo == ModoRibbon::Recolhido {
            self.corpo_aberto = false;
        }
    }

    /// Mostra o corpo da aba ativa neste quadro?
    pub fn mostra_corpo(&self) -> bool {
        !self.bastidores_abertos && (self.modo != ModoRibbon::Recolhido || self.corpo_aberto)
    }

    /// A aba ativa entre as visíveis. Se a escolhida sumiu (a contextual cujo contexto acabou),
    /// a última aba fixa escolhida; sem ela, a primeira.
    pub fn aba_efetiva<'a>(&self, guias: &'a [Guia]) -> Option<&'a str> {
        let abas = || {
            guias.iter().filter_map(|g| match g {
                Guia::Aba(id) => Some(id.as_str()),
                Guia::Arquivo => None,
            })
        };
        let achar = |alvo: Option<&str>| abas().find(|id| Some(*id) == alvo);
        achar(self.aba_ativa.as_deref())
            .or_else(|| achar(self.ultima_fixa.as_deref()))
            .or_else(|| abas().next())
    }

    /// Passa a aba ativa que sumiu para a efetiva, para a contextual que voltar depois não
    /// reassumir sozinha: só a escolha explícita a ativa. Não mexe no foco.
    pub fn normalizar(&mut self, guias: &[Guia]) {
        let efetiva = self.aba_efetiva(guias).map(str::to_owned);
        if self.aba_ativa.is_some() && self.aba_ativa != efetiva {
            self.aba_ativa = efetiva;
        }
    }
}

// --- Modo simples: o que cabe na linha ---

/// Resultado do corte da linha única do modo simples.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Corte {
    /// Quantos grupos (do começo) ficam visíveis na linha.
    pub visiveis: usize,
    /// Índices dos grupos que vão para o menu "⋯", na ordem original.
    pub excedentes: Vec<usize>,
}

/// Decide quais grupos cabem em `disponivel` pontos. `larguras` são as dos grupos, `folga` o
/// espaço entre eles e `largura_mais` a do botão "⋯". Se tudo cabe, não há "⋯"; senão os grupos
/// saem da direita para a esquerda até sobrar espaço para o "⋯".
pub fn cortar(larguras: &[f32], folga: f32, disponivel: f32, largura_mais: f32) -> Corte {
    let total = |n: usize| -> f32 {
        larguras[..n].iter().sum::<f32>() + folga * n.saturating_sub(1) as f32
    };
    let n = larguras.len();
    if total(n) <= disponivel {
        return Corte {
            visiveis: n,
            excedentes: Vec::new(),
        };
    }
    let orcamento = disponivel - largura_mais - folga;
    let visiveis = (0..=n).rev().find(|&c| total(c) <= orcamento).unwrap_or(0);
    Corte {
        visiveis,
        excedentes: (visiveis..n).collect(),
    }
}

// --- KeyTips ---

/// Em que nível dos KeyTips o usuário está.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum NivelKeyTip {
    #[default]
    Desligado,
    /// Letras sobre as guias (e sobre a Barra de Acesso Rápido, com números).
    Guias,
    /// Letras sobre as Ações da aba.
    Acoes(String),
}

/// Entrada da máquina dos KeyTips.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntradaKeyTip {
    /// Alt apertado e solto sozinho.
    ToqueAlt,
    Esc,
    Letra(char),
}

/// O que a interface faz em resposta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResultadoKeyTip {
    Nada,
    /// Torna a aba a ativa (e abre o corpo, se recolhido).
    AbrirAba(String),
    AbrirBastidores,
    Executar(IdAcao),
}

/// Máquina dos KeyTips (Office): Alt → letra da guia → letras da Ação; Esc sobe um nível. As
/// letras são as da Ação, nunca geradas pela posição. Na Barra de Acesso Rápido valem os
/// números 1 a 9, no nível das guias.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeyTips {
    nivel: NivelKeyTip,
    digitado: String,
}

impl KeyTips {
    pub fn nivel(&self) -> &NivelKeyTip {
        &self.nivel
    }

    pub fn ativo(&self) -> bool {
        self.nivel != NivelKeyTip::Desligado
    }

    pub fn digitado(&self) -> &str {
        &self.digitado
    }

    pub fn fechar(&mut self) {
        self.nivel = NivelKeyTip::Desligado;
        self.digitado.clear();
    }

    /// Processa uma entrada. `abas` dá as abas do app (para as letras e as Ações), `guias` as
    /// visíveis, `acesso_rapido` as Ações da barra e `acoes` a lista (uma Ação desabilitada não
    /// dispara e o que foi digitado é descartado).
    pub fn tratar(
        &mut self,
        entrada: EntradaKeyTip,
        abas: &[Aba],
        guias: &[Guia],
        acesso_rapido: &[IdAcao],
        acoes: &ListaDeAcoes,
    ) -> ResultadoKeyTip {
        match (entrada, self.nivel.clone()) {
            (EntradaKeyTip::ToqueAlt, NivelKeyTip::Desligado) => {
                self.nivel = NivelKeyTip::Guias;
                self.digitado.clear();
                ResultadoKeyTip::Nada
            }
            (EntradaKeyTip::ToqueAlt, _) => {
                self.fechar();
                ResultadoKeyTip::Nada
            }
            (EntradaKeyTip::Esc, NivelKeyTip::Desligado) => ResultadoKeyTip::Nada,
            (EntradaKeyTip::Esc, NivelKeyTip::Guias) => {
                self.fechar();
                ResultadoKeyTip::Nada
            }
            (EntradaKeyTip::Esc, NivelKeyTip::Acoes(_)) => {
                if self.digitado.is_empty() {
                    self.nivel = NivelKeyTip::Guias;
                }
                self.digitado.clear();
                ResultadoKeyTip::Nada
            }
            (EntradaKeyTip::Letra(_), NivelKeyTip::Desligado) => ResultadoKeyTip::Nada,
            (EntradaKeyTip::Letra(c), NivelKeyTip::Guias) => {
                if let Some(d) = c.to_digit(10)
                    && d >= 1
                    && let Some(id) = acesso_rapido.get(d as usize - 1)
                {
                    self.fechar();
                    return if acoes.esta_habilitada(id) {
                        ResultadoKeyTip::Executar(id.clone())
                    } else {
                        ResultadoKeyTip::Nada
                    };
                }
                self.digitado.push(c.to_ascii_uppercase());
                let letra_da = |g: &Guia| -> String {
                    match g {
                        Guia::Arquivo => KEYTIP_ARQUIVO.to_owned(),
                        Guia::Aba(id) => abas
                            .iter()
                            .find(|a| &a.id == id)
                            .map(|a| a.keytip.clone())
                            .unwrap_or_default(),
                    }
                };
                if let Some(guia) = guias
                    .iter()
                    .find(|g| !letra_da(g).is_empty() && letra_da(g) == self.digitado)
                {
                    self.digitado.clear();
                    return match guia {
                        Guia::Arquivo => {
                            self.fechar();
                            ResultadoKeyTip::AbrirBastidores
                        }
                        Guia::Aba(id) => {
                            self.nivel = NivelKeyTip::Acoes(id.clone());
                            ResultadoKeyTip::AbrirAba(id.clone())
                        }
                    };
                }
                if !guias
                    .iter()
                    .any(|g| letra_da(g).starts_with(&self.digitado))
                {
                    self.digitado.clear();
                }
                ResultadoKeyTip::Nada
            }
            (EntradaKeyTip::Letra(c), NivelKeyTip::Acoes(aba_id)) => {
                self.digitado.push(c.to_ascii_uppercase());
                let Some(aba) = abas.iter().find(|a| a.id == aba_id) else {
                    self.fechar();
                    return ResultadoKeyTip::Nada;
                };
                let letras = |id: &str| acoes.get(id).map(|a| a.keytip.clone()).unwrap_or_default();
                if let Some(id) = aba
                    .acoes()
                    .find(|id| !letras(id).is_empty() && letras(id) == self.digitado)
                {
                    self.digitado.clear();
                    if acoes.esta_habilitada(id) {
                        self.fechar();
                        return ResultadoKeyTip::Executar(id.to_owned());
                    }
                    return ResultadoKeyTip::Nada;
                }
                if !aba
                    .acoes()
                    .any(|id| !letras(id).is_empty() && letras(id).starts_with(&self.digitado))
                {
                    self.digitado.clear();
                }
                ResultadoKeyTip::Nada
            }
        }
    }
}

// --- Tamanhos declarados e redução progressiva (modo clássico) ---

/// Tamanho que o app declara para uma Ação dentro de um Grupo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TamanhoAcao {
    /// Ícone de 32 com o rótulo embaixo, em bloco de 2 linhas.
    Grande,
    /// Ícone de 16 com o rótulo ao lado.
    Medio,
    /// Só o ícone de 16; o rótulo fica na dica.
    Pequeno,
}

/// O último degrau da redução: o grupo vira um botão que abre um painel.
pub const DEGRAU_RECOLHIDO: u8 = 3;

impl TamanhoAcao {
    /// O tamanho desta Ação num degrau da redução: 0 declarado; 1 Grandes viram Médios; 2 tudo
    /// vira Pequeno. (O degrau 3 recolhe o grupo e não desenha Ações.)
    pub fn no_degrau(self, degrau: u8) -> Self {
        match (self, degrau) {
            (t, 0) => t,
            (TamanhoAcao::Grande, 1) => TamanhoAcao::Medio,
            (t, 1) => t,
            _ => TamanhoAcao::Pequeno,
        }
    }

    /// Uma Ação sem ícone resolvível nunca vira "só ícone": o Pequeno (declarado ou vindo da
    /// redução) fica Médio, que mostra o rótulo.
    pub fn com_icone(self, tem_icone: bool) -> Self {
        if self == TamanhoAcao::Pequeno && !tem_icone {
            TamanhoAcao::Medio
        } else {
            self
        }
    }
}

/// Uma coluna do corpo do grupo: uma Ação Grande sozinha, ou até 3 Médias ou 3 Pequenas
/// empilhadas. `indices` são posições em `Grupo::acoes`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Coluna {
    pub tamanho: TamanhoAcao,
    pub indices: Vec<usize>,
}

/// Quantas Ações Médias ou Pequenas cabem empilhadas numa coluna.
pub const LINHAS_POR_COLUNA: usize = 3;

/// Reparte as Ações, na ordem, em colunas: Grande é uma coluna só; Médias e Pequenas vizinhas
/// do mesmo tamanho se empilham de 3 em 3 (os Pequenos, lado a lado, formam linhas de vários
/// ícones).
pub fn colunas(tamanhos: &[TamanhoAcao]) -> Vec<Coluna> {
    let mut saida: Vec<Coluna> = Vec::new();
    for (i, &t) in tamanhos.iter().enumerate() {
        if t != TamanhoAcao::Grande
            && let Some(ultima) = saida.last_mut()
            && ultima.tamanho == t
            && ultima.indices.len() < LINHAS_POR_COLUNA
        {
            ultima.indices.push(i);
            continue;
        }
        saida.push(Coluna {
            tamanho: t,
            indices: vec![i],
        });
    }
    saida
}

/// Escolhe o degrau de cada grupo para o corpo caber em `disponivel` pontos. `larguras[g][d]` é
/// a largura do grupo `g` no degrau `d` (0 declarado, 1 Grandes viram Médios, 2 tudo Pequeno,
/// 3 recolhido) e `folga` o espaço entre grupos. Reduz um grupo por vez: o de menor prioridade
/// (maior número vale mais); no empate, o menos reduzido até ali e, persistindo o empate, o mais
/// à direita. Um passo salta os degraus que não estreitam o grupo; um grupo que não fica mais
/// estreito não é mexido. Para quando cabe ou quando nada mais reduz.
pub fn reduzir(larguras: &[[f32; 4]], prioridades: &[i32], folga: f32, disponivel: f32) -> Vec<u8> {
    let n = larguras.len();
    let mut degraus = vec![0u8; n];
    let total = |d: &[u8]| -> f32 {
        let soma: f32 = d
            .iter()
            .enumerate()
            .map(|(i, &g)| larguras[i][g as usize])
            .sum();
        soma + folga * n.saturating_sub(1) as f32
    };
    let prioridade = |i: usize| prioridades.get(i).copied().unwrap_or(0);
    while total(&degraus) > disponivel {
        let proximo = |i: usize| -> Option<u8> {
            let atual = larguras[i][degraus[i] as usize];
            (degraus[i] + 1..=DEGRAU_RECOLHIDO).find(|&j| larguras[i][j as usize] < atual)
        };
        let escolha = (0..n)
            .filter_map(|i| proximo(i).map(|j| (i, j)))
            .min_by_key(|&(i, _)| (prioridade(i), degraus[i], std::cmp::Reverse(i)));
        match escolha {
            Some((i, j)) => degraus[i] = j,
            None => break,
        }
    }
    degraus
}

/// Onde quebrar um rótulo de botão Grande em 2 linhas: devolve quantas palavras ficam na 1ª
/// linha. `palavras` são as larguras das palavras, `espaco` a do espaço, `extra_segunda` o que
/// a 2ª linha já carrega (a seta do menu) e `cabe_em_uma` a largura até a qual o rótulo inteiro
/// fica numa linha só. Senão escolhe o corte que deixa as linhas mais equilibradas (no empate,
/// a 1ª linha mais longa).
pub fn ponto_de_quebra(
    palavras: &[f32],
    espaco: f32,
    extra_segunda: f32,
    cabe_em_uma: f32,
) -> usize {
    let n = palavras.len();
    let linha = |a: usize, b: usize| -> f32 {
        if a >= b {
            0.0
        } else {
            palavras[a..b].iter().sum::<f32>() + espaco * (b - a - 1) as f32
        }
    };
    if n <= 1 || linha(0, n) <= cabe_em_uma {
        return n;
    }
    let mut melhor = n;
    let mut pior_linha = f32::INFINITY;
    for k in (1..n).rev() {
        let largura = linha(0, k).max(linha(k, n) + extra_segunda);
        if largura < pior_linha {
            pior_linha = largura;
            melhor = k;
        }
    }
    melhor
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn grupo_pode_ter_controle_do_app() {
        let g = Grupo::novo("instrumento", "Instrumento", &[]).com_controle("app.seletor");
        assert_eq!(g.controle.as_deref(), Some("app.seletor"));
        assert!(g.acoes.is_empty());
        assert_eq!(Grupo::novo("x", "X", &["a"]).controle, None);
    }
    use crate::acoes::Acao;

    fn acoes() -> ListaDeAcoes {
        ListaDeAcoes::nova(vec![
            Acao::nova("doc", "Documento").keytip("D"),
            Acao::nova("descartar", "Descartar").keytip("X"),
            Acao::nova("duvida", "Em dúvida").keytip("UD"),
            Acao::nova("enviar", "Enviar")
                .keytip("E")
                .desabilitada("fatia 3"),
            Acao::nova("abrir", "Abrir original").keytip("O"),
        ])
        .unwrap()
    }

    fn abas() -> Vec<Aba> {
        vec![
            Aba::nova("inicio", "Início", "C"),
            Aba::nova("triagem", "Triagem", "T")
                .grupo(Grupo::novo("t", "Triagem", &["doc", "descartar", "duvida"]))
                .grupo(Grupo::novo("l", "Lotes", &["enviar"])),
            Aba::nova("achado", "Achado", "H")
                .contextual(false)
                .grupo(Grupo::novo("a", "Achado", &["abrir"])),
        ]
    }

    #[test]
    fn abas_contextuais_aparecem_so_quando_o_app_diz_e_depois_das_normais() {
        let mut abas = abas();
        let guias = guias_visiveis(&abas, true);
        assert_eq!(
            guias,
            vec![
                Guia::Arquivo,
                Guia::Aba("inicio".into()),
                Guia::Aba("triagem".into())
            ]
        );
        abas[2].visivel = true;
        abas.swap(0, 2);
        let guias = guias_visiveis(&abas, false);
        assert_eq!(guias.last(), Some(&Guia::Aba("achado".into())));
    }

    #[test]
    fn validacao_pega_acao_inexistente_e_keytip_ambiguo() {
        let lista = acoes();
        assert_eq!(validar_abas(&abas(), &lista), Ok(()));
        let ruim = vec![Aba::nova("x", "X", "Y").grupo(Grupo::novo("g", "G", &["nao-existe"]))];
        assert!(matches!(
            validar_abas(&ruim, &lista),
            Err(ErroAbas::AcaoInexistente { .. })
        ));
        let lista2 = ListaDeAcoes::nova(vec![
            Acao::nova("a", "A").keytip("D"),
            Acao::nova("b", "B").keytip("DS"),
        ])
        .unwrap();
        let ambigua = vec![Aba::nova("x", "X", "Y").grupo(Grupo::novo("g", "G", &["a", "b"]))];
        assert!(matches!(
            validar_abas(&ambigua, &lista2),
            Err(ErroAbas::KeyTipDeAcaoAmbiguo { .. })
        ));
        let repetida = vec![Aba::nova("x", "X", "A")];
        assert!(matches!(
            validar_abas(&repetida, &lista),
            Err(ErroAbas::KeyTipRepetido(_))
        )); // As letras das abas fixas são reservadas…
        for letra in ["I", "N", "X"] {
            assert!(matches!(
                validar_abas(&[Aba::nova("x", "X", letra)], &lista),
                Err(ErroAbas::KeyTipRepetido(_))
            ));
        }
        // …mas a aba do app que se funde à fixa (mesmo id) pode repetir a letra dela.
        assert_eq!(
            validar_abas(&[Aba::nova(ABA_INICIO, "Início", KEYTIP_INICIO)], &lista),
            Ok(())
        );
    }

    #[test]
    fn ctrl_f1_recolhe_e_volta_ao_modo_anterior() {
        let mut e = EstadoRibbon::default();
        e.definir_modo(ModoRibbon::Simples);
        e.alternar_recolhido();
        assert_eq!(e.modo, ModoRibbon::Recolhido);
        assert!(!e.mostra_corpo());
        e.alternar_recolhido();
        assert_eq!(e.modo, ModoRibbon::Simples);
        assert!(e.mostra_corpo());
    }

    #[test]
    fn recolhido_abre_o_corpo_por_cima_e_fecha_ao_executar() {
        let mut e = EstadoRibbon::default();
        e.alternar_recolhido();
        let t = Guia::Aba("triagem".into());
        e.clicar_guia(&t, false);
        assert!(e.mostra_corpo());
        e.apos_executar();
        assert!(!e.mostra_corpo());
        e.clicar_guia(&t, false);
        e.clicar_guia(&t, false);
        assert!(!e.mostra_corpo(), "segundo clique na mesma aba fecha");
        e.clicar_guia(&t, true);
        assert_eq!(e.modo, ModoRibbon::Classico, "duplo clique expande");
    }

    #[test]
    fn arquivo_abre_os_bastidores_e_aba_que_sumiu_cai_na_primeira() {
        let mut e = EstadoRibbon::default();
        e.clicar_guia(&Guia::Arquivo, false);
        assert!(e.bastidores_abertos && !e.mostra_corpo());
        e.clicar_guia(&Guia::Aba("achado".into()), false);
        assert!(!e.bastidores_abertos);
        let guias = guias_visiveis(&abas(), true);
        assert_eq!(e.aba_efetiva(&guias), Some("inicio"));
    }

    #[test]
    fn modo_simples_corta_da_direita_para_a_esquerda() {
        assert!(
            cortar(&[50.0, 50.0], 10.0, 200.0, 20.0)
                .excedentes
                .is_empty()
        );
        let c = cortar(&[50.0, 50.0, 50.0], 10.0, 150.0, 20.0);
        assert_eq!(c.visiveis, 2);
        assert_eq!(c.excedentes, vec![2]);
        let c = cortar(&[50.0, 50.0, 50.0], 10.0, 100.0, 30.0);
        assert_eq!(c.visiveis, 1);
    }

    #[test]
    fn keytips_alt_aba_e_acao() {
        let (abas, lista) = (abas(), acoes());
        let guias = guias_visiveis(&abas, true);
        let mut k = KeyTips::default();
        let t = |k: &mut KeyTips, e| k.tratar(e, &abas, &guias, &[], &lista);
        assert_eq!(t(&mut k, EntradaKeyTip::Letra('t')), ResultadoKeyTip::Nada);
        assert_eq!(t(&mut k, EntradaKeyTip::ToqueAlt), ResultadoKeyTip::Nada);
        assert_eq!(k.nivel(), &NivelKeyTip::Guias);
        assert_eq!(
            t(&mut k, EntradaKeyTip::Letra('t')),
            ResultadoKeyTip::AbrirAba("triagem".into())
        );
        assert_eq!(
            t(&mut k, EntradaKeyTip::Letra('x')),
            ResultadoKeyTip::Executar("descartar".into())
        );
        assert!(!k.ativo());
    }

    #[test]
    fn keytips_de_duas_letras_desabilitada_esc_e_arquivo() {
        let (abas, lista) = (abas(), acoes());
        let guias = guias_visiveis(&abas, true);
        let mut k = KeyTips::default();
        let t = |k: &mut KeyTips, e| k.tratar(e, &abas, &guias, &[], &lista);
        t(&mut k, EntradaKeyTip::ToqueAlt);
        t(&mut k, EntradaKeyTip::Letra('T'));
        assert_eq!(t(&mut k, EntradaKeyTip::Letra('U')), ResultadoKeyTip::Nada);
        assert_eq!(k.digitado(), "U");
        assert_eq!(
            t(&mut k, EntradaKeyTip::Letra('D')),
            ResultadoKeyTip::Executar("duvida".into())
        );
        t(&mut k, EntradaKeyTip::ToqueAlt);
        t(&mut k, EntradaKeyTip::Letra('T'));
        assert_eq!(
            t(&mut k, EntradaKeyTip::Letra('E')),
            ResultadoKeyTip::Nada,
            "desabilitada não dispara"
        );
        assert!(k.ativo());
        t(&mut k, EntradaKeyTip::Esc);
        assert_eq!(k.nivel(), &NivelKeyTip::Guias);
        assert_eq!(
            t(&mut k, EntradaKeyTip::Letra('a')),
            ResultadoKeyTip::AbrirBastidores
        );
        assert!(!k.ativo());
    }

    #[test]
    fn keytips_numeros_da_barra_de_acesso_rapido() {
        let (abas, lista) = (abas(), acoes());
        let guias = guias_visiveis(&abas, true);
        let rapido = vec!["doc".to_owned(), "enviar".to_owned()];
        let mut k = KeyTips::default();
        k.tratar(EntradaKeyTip::ToqueAlt, &abas, &guias, &rapido, &lista);
        assert_eq!(
            k.tratar(EntradaKeyTip::Letra('1'), &abas, &guias, &rapido, &lista),
            ResultadoKeyTip::Executar("doc".into())
        );
        k.tratar(EntradaKeyTip::ToqueAlt, &abas, &guias, &rapido, &lista);
        assert_eq!(
            k.tratar(EntradaKeyTip::Letra('2'), &abas, &guias, &rapido, &lista),
            ResultadoKeyTip::Nada
        );
    }

    // --- Tamanhos e redução ---

    #[test]
    fn grupo_novo_mantem_o_padrao_e_os_builders_declaram_tamanhos() {
        use TamanhoAcao::*;
        let g = Grupo::novo("g", "G", &["a", "b", "c"]);
        assert_eq!(g.tamanhos, vec![Grande, Medio, Medio]);
        let g = Grupo::novo("g", "G", &[])
            .grande("a")
            .pequena("b")
            .media("c")
            .icone("x")
            .prioridade(2);
        assert_eq!(g.acoes, vec!["a", "b", "c"]);
        assert_eq!(g.tamanhos, vec![Grande, Pequeno, Medio]);
        assert_eq!((g.icone.as_deref(), g.prioridade), (Some("x"), 2));
        // Ação acrescentada direto em `acoes`: o que falta segue o padrão.
        let mut g = Grupo::novo("g", "G", &["a"]);
        g.acoes.push("b".into());
        assert_eq!(g.tamanho_da(1), Medio);
        assert_eq!(g.pequena("c").tamanhos, vec![Grande, Medio, Pequeno]);
    }

    #[test]
    fn lancador_fica_fora_das_acoes_e_da_reducao() {
        let g = Grupo::novo("g", "G", &["a", "b"]).lancador("g.opcoes");
        assert_eq!(g.lancador.as_deref(), Some("g.opcoes"));
        assert_eq!(g.acoes, vec!["a", "b"]);
        assert_eq!(g.tamanhos.len(), 2);
        // A aba o referencia (KeyTip e validação), mas depois das Ações dos grupos.
        let aba = Aba::nova("x", "X", "X").grupo(g);
        assert_eq!(aba.acoes().collect::<Vec<_>>(), vec!["a", "b", "g.opcoes"]);
        // Sem lançador, nada muda.
        assert_eq!(Grupo::novo("g", "G", &["a"]).lancador, None);
    }

    #[test]
    fn validar_exige_que_o_lancador_exista() {
        let lista = ListaDeAcoes::nova(vec![
            crate::acoes::Acao::nova("a", "A"),
            crate::acoes::Acao::nova("g.opcoes", "Opções").keytip("O"),
        ])
        .unwrap();
        let ok = Aba::nova("x", "X", "Y").grupo(Grupo::novo("g", "G", &["a"]).lancador("g.opcoes"));
        assert!(validar_abas(&[ok], &lista).is_ok());
        let ruim = Aba::nova("x", "X", "Y").grupo(Grupo::novo("g", "G", &["a"]).lancador("nao"));
        assert!(matches!(
            validar_abas(&[ruim], &lista),
            Err(ErroAbas::AcaoInexistente { .. })
        ));
    }

    #[test]
    fn degraus_de_tamanho() {
        use TamanhoAcao::*;
        assert_eq!(Grande.no_degrau(0), Grande);
        assert_eq!(Grande.no_degrau(1), Medio);
        assert_eq!(Medio.no_degrau(1), Medio);
        assert_eq!(Medio.no_degrau(2), Pequeno);
        assert_eq!(Grande.no_degrau(2), Pequeno);
        assert_eq!(Pequeno.no_degrau(1), Pequeno);
        // Sem ícone, o Pequeno não existe: fica Médio e o rótulo continua à vista.
        assert_eq!(Grande.no_degrau(2).com_icone(false), Medio);
        assert_eq!(Pequeno.com_icone(false), Medio);
        assert_eq!(Pequeno.com_icone(true), Pequeno);
        assert_eq!(Grande.com_icone(false), Grande);
    }

    #[test]
    fn colunas_empilham_de_tres_em_tres() {
        use TamanhoAcao::*;
        let c = colunas(&[Grande, Medio, Medio, Medio, Medio, Grande, Pequeno, Pequeno]);
        let forma: Vec<(TamanhoAcao, Vec<usize>)> =
            c.into_iter().map(|c| (c.tamanho, c.indices)).collect();
        assert_eq!(
            forma,
            vec![
                (Grande, vec![0]),
                (Medio, vec![1, 2, 3]),
                (Medio, vec![4]),
                (Grande, vec![5]),
                (Pequeno, vec![6, 7]),
            ]
        );
        assert!(colunas(&[]).is_empty());
    }

    // Grupo largo no degrau 0, 80% no 1, 60% no 2 e 30% recolhido.
    fn grupo_de(l: f32) -> [f32; 4] {
        [l, l * 0.8, l * 0.6, l * 0.3]
    }

    #[test]
    fn reduzir_cabe_tudo() {
        let l = [grupo_de(100.0), grupo_de(100.0)];
        assert_eq!(reduzir(&l, &[0, 0], 10.0, 210.0), vec![0, 0]);
    }

    #[test]
    fn reduzir_so_o_da_direita() {
        let l = [grupo_de(100.0), grupo_de(100.0), grupo_de(100.0)];
        // Total 320; faltam 10: o último (mais à direita) desce um degrau.
        assert_eq!(reduzir(&l, &[0, 0, 0], 10.0, 310.0), vec![0, 0, 1]);
    }

    #[test]
    fn reduzir_prioridade_vence_posicao() {
        let l = [grupo_de(100.0), grupo_de(100.0)];
        // O da direita vale mais: reduz o da esquerda.
        assert_eq!(reduzir(&l, &[0, 5], 10.0, 200.0), vec![1, 0]);
    }

    #[test]
    fn reduzir_empate_reparte_antes_de_aprofundar() {
        let l = [grupo_de(100.0), grupo_de(100.0)];
        // Cada um desce ao degrau 1 antes de o da direita descer ao 2.
        assert_eq!(reduzir(&l, &[0, 0], 10.0, 180.0), vec![1, 1]);
        assert_eq!(reduzir(&l, &[0, 0], 10.0, 160.0), vec![1, 2]);
    }

    #[test]
    fn reduzir_tudo_recolhido_e_largura_zero() {
        let l = [grupo_de(100.0), grupo_de(100.0), grupo_de(100.0)];
        assert_eq!(reduzir(&l, &[0, 0, 0], 10.0, 0.0), vec![3, 3, 3]);
        assert_eq!(reduzir(&l, &[0, 0, 0], 10.0, 100.0), vec![3, 3, 3]);
        assert!(reduzir(&[], &[], 10.0, 0.0).is_empty());
    }

    #[test]
    fn reduzir_salta_degrau_que_nao_estreita_e_ignora_o_que_nao_ganha() {
        // Sem Grandes, o degrau 1 não estreita: o passo salta para o 2.
        let sem_grandes = [60.0, 60.0, 30.0, 20.0];
        assert_eq!(reduzir(&[sem_grandes], &[0], 0.0, 40.0), vec![2]);
        // Recolher não ganha nada num grupo já mais estreito que o botão: fica como está.
        let minusculo = [24.0, 24.0, 24.0, 60.0];
        assert_eq!(reduzir(&[minusculo], &[0], 0.0, 10.0), vec![0]);
    }

    #[test]
    fn quebra_de_rotulo_equilibra_as_linhas() {
        // "Expiração das Notificações": 60 + 20 + 80 de palavras; espaço 4.
        assert_eq!(ponto_de_quebra(&[60.0, 20.0, 80.0], 4.0, 0.0, 50.0), 2);
        // Uma palavra só fica na 1ª linha.
        assert_eq!(ponto_de_quebra(&[70.0], 4.0, 0.0, 50.0), 1);
        // O que cabe numa linha não quebra.
        assert_eq!(ponto_de_quebra(&[20.0, 20.0], 4.0, 0.0, 50.0), 2);
        // A seta do menu pesa na 2ª linha: empurra uma palavra para a 1ª.
        assert_eq!(ponto_de_quebra(&[40.0, 40.0, 40.0], 4.0, 0.0, 50.0), 2);
        assert_eq!(ponto_de_quebra(&[40.0, 40.0, 40.0], 4.0, 30.0, 50.0), 2);
        assert_eq!(ponto_de_quebra(&[40.0, 40.0], 4.0, 30.0, 50.0), 1);
    }
}
