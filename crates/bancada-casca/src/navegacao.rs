//! Navegação relacional: a `Rota` opaca do app, o histórico Voltar/Avançar, a trilha, os
//! painéis flutuantes e o painel de navegação à esquerda. Tudo puro, testável sem janela.

use crate::acoes::IdAcao;
use std::fmt;

/// Endereço de uma página do app, opaco para a casca (`"fornecedor:energia"`). O app decide o
/// formato; a casca só guarda, compara e devolve.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Rota(String);

impl Rota {
    pub fn nova(texto: impl Into<String>) -> Self {
        Self(texto.into())
    }

    pub fn como_texto(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Rota {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for Rota {
    fn from(texto: &str) -> Self {
        Self::nova(texto)
    }
}

impl From<String> for Rota {
    fn from(texto: String) -> Self {
        Self(texto)
    }
}

/// Histórico de um lugar (o centro ou um painel flutuante): a rota atual, o passado e o futuro.
/// Navegar depois de voltar descarta o futuro, como num navegador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Historico {
    atual: Rota,
    passado: Vec<Rota>,
    futuro: Vec<Rota>,
}

/// Quantas rotas o passado guarda (as mais antigas saem).
pub const LIMITE_DO_HISTORICO: usize = 200;

impl Historico {
    pub fn novo(inicial: Rota) -> Self {
        Self {
            atual: inicial,
            passado: Vec::new(),
            futuro: Vec::new(),
        }
    }

    pub fn atual(&self) -> &Rota {
        &self.atual
    }

    /// Vai para `rota`. Navegar para a própria rota atual não cria entrada. Devolve se mudou.
    pub fn navegar(&mut self, rota: Rota) -> bool {
        if rota == self.atual {
            return false;
        }
        let anterior = std::mem::replace(&mut self.atual, rota);
        self.passado.push(anterior);
        if self.passado.len() > LIMITE_DO_HISTORICO {
            self.passado.remove(0);
        }
        self.futuro.clear();
        true
    }

    pub fn pode_voltar(&self) -> bool {
        !self.passado.is_empty()
    }

    pub fn pode_avancar(&self) -> bool {
        !self.futuro.is_empty()
    }

    pub fn voltar(&mut self) -> bool {
        let Some(anterior) = self.passado.pop() else {
            return false;
        };
        let atual = std::mem::replace(&mut self.atual, anterior);
        self.futuro.push(atual);
        true
    }

    pub fn avancar(&mut self) -> bool {
        let Some(proxima) = self.futuro.pop() else {
            return false;
        };
        let atual = std::mem::replace(&mut self.atual, proxima);
        self.passado.push(atual);
        true
    }

    /// O passado, do mais antigo ao mais recente (para o menu do botão Voltar).
    pub fn passado(&self) -> &[Rota] {
        &self.passado
    }

    /// O futuro, do mais distante ao mais próximo.
    pub fn futuro(&self) -> &[Rota] {
        &self.futuro
    }
}

/// Um elo da trilha ("Fornecedores › Energia Exemplo"). Sem rota, o elo não é clicável.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Elo {
    pub rotulo: String,
    pub rota: Option<Rota>,
}

impl Elo {
    pub fn link(rotulo: impl Into<String>, rota: impl Into<Rota>) -> Self {
        Self {
            rotulo: rotulo.into(),
            rota: Some(rota.into()),
        }
    }

    pub fn texto(rotulo: impl Into<String>) -> Self {
        Self {
            rotulo: rotulo.into(),
            rota: None,
        }
    }
}

/// Onde uma página é desenhada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Local {
    Centro,
    /// Um painel flutuante, pelo id.
    Flutuante(u64),
}

/// Um painel flutuante: uma página aberta com Ctrl+clique, com o próprio histórico. Pode ser
/// destacado em janela do sistema (viewport do egui).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PainelFlutuante {
    pub id: u64,
    pub historico: Historico,
    pub destacado: bool,
}

/// Os painéis flutuantes abertos, na ordem em que foram abertos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Flutuantes {
    paineis: Vec<PainelFlutuante>,
    proximo_id: u64,
}

impl Flutuantes {
    /// Abre um painel novo com a rota e devolve o id. Vários podem mostrar a mesma rota (para
    /// comparar duas versões lado a lado o usuário pode querer isso).
    pub fn abrir(&mut self, rota: Rota) -> u64 {
        self.proximo_id += 1;
        let id = self.proximo_id;
        self.paineis.push(PainelFlutuante {
            id,
            historico: Historico::novo(rota),
            destacado: false,
        });
        id
    }

    pub fn fechar(&mut self, id: u64) -> bool {
        let antes = self.paineis.len();
        self.paineis.retain(|p| p.id != id);
        self.paineis.len() != antes
    }

    pub fn get(&self, id: u64) -> Option<&PainelFlutuante> {
        self.paineis.iter().find(|p| p.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut PainelFlutuante> {
        self.paineis.iter_mut().find(|p| p.id == id)
    }

    /// Destaca em janela do sistema, ou devolve para dentro da janela principal.
    pub fn destacar(&mut self, id: u64, destacado: bool) -> bool {
        match self.get_mut(id) {
            Some(p) => {
                p.destacado = destacado;
                true
            }
            None => false,
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = &PainelFlutuante> {
        self.paineis.iter()
    }

    pub fn ids(&self) -> Vec<u64> {
        self.paineis.iter().map(|p| p.id).collect()
    }

    pub fn len(&self) -> usize {
        self.paineis.len()
    }

    pub fn is_empty(&self) -> bool {
        self.paineis.is_empty()
    }
}

/// Quantos níveis de itens o menu lateral aceita, contando o item de topo (grupo > item >
/// filho > neto > bisneto). O que passar disso não aparece e vira erro na barra de status.
pub const PROFUNDIDADE_MAXIMA: usize = 4;

/// Como o menu lateral se apresenta. O app escolhe o padrão em `ConfigCasca::estilo_menu`; o
/// usuário troca pelas Ações `casca.menu.*`.
#[derive(
    Debug, Clone, Copy, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(rename_all = "snake_case")]
pub enum EstiloMenu {
    /// Tudo à mostra, grupo sobre grupo; só recolhe o grupo que pediu `recolhivel()`.
    #[default]
    Plano,
    /// Grupos e itens com filhos abrem e fecham no lugar.
    Acordeao,
    /// Tocar num item com filhos troca o painel pela lista dos filhos, com "‹ pai" para voltar.
    Submenus,
}

/// Item desabilitado do painel de navegação: selo curto ("fatia 2") e motivo na dica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Indisponivel {
    pub selo: String,
    pub motivo: String,
}

/// Um item do painel de navegação à esquerda.
///
/// Um item pode ter `filhos` (até [`PROFUNDIDADE_MAXIMA`] níveis contando ele). Com filhos, a
/// rota própria é opcional: o item criado por [`ItemNavegacao::novo`] abre a própria página e
/// também abre/entra nos filhos; o criado por [`ItemNavegacao::pasta`] só agrupa (clicar só
/// abre ou fecha) e não é destino da Paleta nem fica "ativo".
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemNavegacao {
    /// A rota da página do item. Numa `pasta` é vazia e não vale (use [`Self::rota_propria`]).
    pub rota: Rota,
    pub rotulo: String,
    pub icone: String,
    pub contagem: Option<u64>,
    pub indisponivel: Option<Indisponivel>,
    /// Recuo legado: 0 = item do grupo, 1 = subitem ("Descartados" sob "Documentos"). Fora do
    /// estilo Plano o subitem vira filho do item anterior; prefira [`Self::filhos`].
    pub nivel: u8,
    /// Os itens de dentro deste.
    pub filhos: Vec<ItemNavegacao>,
    /// Item sem página própria: só abre e fecha os filhos.
    pub pasta: bool,
    /// Id estável para lembrar aberto/fechado. Sem ele vale a rota (ou o rótulo, na pasta).
    pub id: Option<String>,
    /// Id de um trecho que o app desenha com o item aberto (Acordeão e Plano: logo abaixo da
    /// linha do item; Submenus: no alto do painel enquanto se está dentro do item). Chega em
    /// `AppCasca::desenhar_topo_do_grupo`.
    pub topo: Option<String>,
    /// Bolinha de estado (por exemplo "alterado") com o Tom e a dica.
    pub marca: Option<(crate::app::Tom, String)>,
    /// Ação do fim da linha (fechar), que aparece com o ponteiro ou o foco no item e executa a
    /// Ação com este id (ela precisa estar na lista de Ações do app).
    pub acao_final: Option<(String, IdAcao)>,
    /// Rótulo em fonte monoespaçada (linhas de célula, nomes de arquivo).
    pub monoespacado: bool,
}

impl ItemNavegacao {
    pub fn novo(rota: impl Into<Rota>, rotulo: impl Into<String>, icone: &str) -> Self {
        Self {
            rota: rota.into(),
            rotulo: rotulo.into(),
            icone: icone.to_owned(),
            contagem: None,
            indisponivel: None,
            nivel: 0,
            filhos: Vec::new(),
            pasta: false,
            id: None,
            topo: None,
            marca: None,
            acao_final: None,
            monoespacado: false,
        }
    }

    /// Item sem página própria, só para agrupar `filhos`.
    pub fn pasta(rotulo: impl Into<String>, icone: &str) -> Self {
        let mut item = Self::novo(Rota::nova(""), rotulo, icone);
        item.pasta = true;
        item
    }

    /// Subitem, recuado sob o item anterior.
    pub fn subitem(mut self) -> Self {
        self.nivel = 1;
        self
    }

    /// Os itens de dentro deste (substitui os que já tinha).
    pub fn filhos(mut self, filhos: Vec<ItemNavegacao>) -> Self {
        self.filhos = filhos;
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// O app desenha um trecho próprio (`AppCasca::desenhar_topo_do_grupo`, com este `id`) com o
    /// item aberto: no Acordeão e no Plano, logo abaixo da linha do item, antes dos filhos; nos
    /// Submenus, no alto do painel (abaixo de "‹ pai") em qualquer nível de dentro do item.
    pub fn com_topo(mut self, id: impl Into<String>) -> Self {
        self.topo = Some(id.into());
        self
    }

    pub fn contagem(mut self, n: u64) -> Self {
        self.contagem = Some(n);
        self
    }

    /// Bolinha de estado ("alterado") com o `tom` e a `dica`; a cor nunca é o único sinal, então
    /// a dica diz o que a bolinha quer dizer (e vai ao nome acessível da linha).
    pub fn marca(mut self, tom: crate::app::Tom, dica: impl Into<String>) -> Self {
        self.marca = Some((tom, dica.into()));
        self
    }

    /// Ação do fim da linha, mostrada com o ponteiro ou o foco no item (por exemplo `"fechar"`
    /// para fechar um documento aberto). O clique executa a Ação `id`, que precisa estar na
    /// lista de Ações do app, e não abre a rota do item.
    pub fn acao_final(mut self, icone: &str, id: impl Into<IdAcao>) -> Self {
        self.acao_final = Some((icone.to_owned(), id.into()));
        self
    }

    /// Rótulo em fonte monoespaçada (linhas de célula).
    pub fn monoespacado(mut self) -> Self {
        self.monoespacado = true;
        self
    }

    pub fn indisponivel(mut self, selo: impl Into<String>, motivo: impl Into<String>) -> Self {
        self.indisponivel = Some(Indisponivel {
            selo: selo.into(),
            motivo: motivo.into(),
        });
        self
    }

    /// A rota da página do item, ou `None` numa pasta.
    pub fn rota_propria(&self) -> Option<&Rota> {
        (!self.pasta).then_some(&self.rota)
    }

    /// Quantos níveis há daqui para baixo, contando este (sem filhos = 1).
    pub fn profundidade(&self) -> usize {
        1 + self
            .filhos
            .iter()
            .map(ItemNavegacao::profundidade)
            .max()
            .unwrap_or(0)
    }

    /// O contador mostrado quando o item está fechado: o próprio, ou a soma dos filhos.
    pub fn contagem_fechado(&self) -> Option<u64> {
        self.contagem.or_else(|| soma_contagens(&self.filhos))
    }

    fn chave_propria(&self) -> &str {
        match (&self.id, self.pasta) {
            (Some(id), _) => id,
            (None, false) => self.rota.como_texto(),
            (None, true) => &self.rotulo,
        }
    }
}

/// Um grupo do painel de navegação ("Dinheiro", "Inventário").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrupoNavegacao {
    pub rotulo: String,
    /// Selo ao lado do nome do grupo ("fatia 1").
    pub selo: Option<String>,
    pub itens: Vec<ItemNavegacao>,
    /// Id estável para lembrar aberto/fechado. Sem ele vale o rótulo.
    pub id: Option<String>,
    /// O usuário pode recolher o grupo (opt-in: grupo comum nunca recolhe no estilo Plano,
    /// que fica como era; no estilo Acordeão todos os grupos recolhem).
    pub recolhivel: bool,
    /// Começa recolhido (vale para quem ainda não abriu nem fechou o grupo).
    pub recolhido_por_padrao: bool,
    /// Id de um trecho que o app desenha logo abaixo do cabeçalho do grupo aberto (por exemplo
    /// um seletor de Curso). Chega em `AppCasca::desenhar_topo_do_grupo`.
    pub topo: Option<String>,
}

impl GrupoNavegacao {
    pub fn novo(rotulo: impl Into<String>, itens: Vec<ItemNavegacao>) -> Self {
        Self {
            rotulo: rotulo.into(),
            selo: None,
            itens,
            id: None,
            recolhivel: false,
            recolhido_por_padrao: false,
            topo: None,
        }
    }

    /// O app desenha um trecho próprio (`AppCasca::desenhar_topo_do_grupo`, com este `id`)
    /// logo abaixo do cabeçalho, com o grupo aberto. Nos Submenus, o trecho continua no alto
    /// do painel enquanto o usuário está dentro de um item deste grupo.
    pub fn com_topo(mut self, id: impl Into<String>) -> Self {
        self.topo = Some(id.into());
        self
    }

    pub fn selo(mut self, selo: impl Into<String>) -> Self {
        self.selo = Some(selo.into());
        self
    }

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// O usuário pode recolher o grupo; recolhido, o cabeçalho mostra a soma dos contadores.
    pub fn recolhivel(mut self) -> Self {
        self.recolhivel = true;
        self
    }

    /// Recolhível e fechado até o usuário abrir.
    pub fn recolhido_por_padrao(mut self) -> Self {
        self.recolhivel = true;
        self.recolhido_por_padrao = true;
        self
    }

    /// A chave com que o estado aberto/fechado do grupo é lembrado.
    pub fn chave(&self) -> &str {
        self.id.as_deref().unwrap_or(&self.rotulo)
    }

    /// A soma dos contadores dos itens do grupo, filhos inclusive.
    pub fn soma_contagens(&self) -> Option<u64> {
        soma_contagens(&self.itens)
    }
}

/// Soma os contadores dos itens e de todos os descendentes; `None` se nenhum tem contador.
pub fn soma_contagens(itens: &[ItemNavegacao]) -> Option<u64> {
    itens.iter().fold(None, |acc, i| {
        let aqui = i.contagem;
        let abaixo = soma_contagens(&i.filhos);
        match (acc, aqui, abaixo) {
            (None, None, None) => None,
            (acc, a, b) => Some(acc.unwrap_or(0) + a.unwrap_or(0) + b.unwrap_or(0)),
        }
    })
}

/// A chave de um item para lembrar aberto/fechado: a do pai (ou do grupo) e a dele.
pub fn chave_do_item(pai: &str, item: &ItemNavegacao) -> String {
    format!("{pai}>{}", item.chave_propria())
}

/// Dobra os subitens legados (`.subitem()`) sob o item anterior e corta o que passa de
/// [`PROFUNDIDADE_MAXIMA`] níveis. O estilo Plano desenha o resultado com o mesmo recuo de
/// antes; um subitem sem item anterior fica no topo, ainda recuado.
pub fn normalizar(grupos: &[GrupoNavegacao]) -> Vec<GrupoNavegacao> {
    grupos
        .iter()
        .map(|g| {
            let mut g = g.clone();
            g.itens = dobrar_subitens(std::mem::take(&mut g.itens));
            for item in &mut g.itens {
                podar(item, 1);
            }
            g
        })
        .collect()
}

fn dobrar_subitens(itens: Vec<ItemNavegacao>) -> Vec<ItemNavegacao> {
    let mut saida: Vec<ItemNavegacao> = Vec::new();
    for mut item in itens {
        if item.nivel >= 1
            && let Some(pai) = saida.last_mut()
            && pai.nivel == 0
        {
            item.nivel = 0;
            pai.filhos.push(item);
        } else {
            saida.push(item);
        }
    }
    saida
}

fn podar(item: &mut ItemNavegacao, nivel: usize) {
    if nivel >= PROFUNDIDADE_MAXIMA {
        item.filhos.clear();
    }
    for f in &mut item.filhos {
        podar(f, nivel + 1);
    }
}

/// Os problemas da navegação do app (hoje: níveis demais), em texto para a barra de status.
pub fn validar(grupos: &[GrupoNavegacao]) -> Vec<String> {
    let mut erros = Vec::new();
    for g in grupos {
        let itens = dobrar_subitens(g.itens.clone());
        for item in &itens {
            if item.profundidade() > PROFUNDIDADE_MAXIMA {
                erros.push(format!(
                    "navegação “{}”: o item “{}” passa de {PROFUNDIDADE_MAXIMA} níveis; o que fica abaixo do quarto não aparece",
                    g.rotulo, item.rotulo
                ));
            }
        }
    }
    erros
}

/// Os itens com página própria, na ordem do menu (pai antes dos filhos): é o que a Paleta
/// oferece. Pastas não entram.
pub fn itens_com_rota(grupos: &[GrupoNavegacao]) -> Vec<&ItemNavegacao> {
    fn juntar<'a>(itens: &'a [ItemNavegacao], saida: &mut Vec<&'a ItemNavegacao>) {
        for i in itens {
            if !i.pasta {
                saida.push(i);
            }
            juntar(&i.filhos, saida);
        }
    }
    let mut saida = Vec::new();
    for g in grupos {
        juntar(&g.itens, &mut saida);
    }
    saida
}

/// Onde está o item ativo: a chave do grupo e as chaves (de [`chave_do_item`]) do item de
/// topo até o ativo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CaminhoAtivo {
    pub grupo: String,
    pub itens: Vec<String>,
}

impl CaminhoAtivo {
    /// A chave do item ativo.
    pub fn ativo(&self) -> Option<&str> {
        self.itens.last().map(String::as_str)
    }

    /// As chaves dos pais do item ativo (do topo para baixo).
    pub fn pais(&self) -> &[String] {
        &self.itens[..self.itens.len().saturating_sub(1)]
    }
}

struct Achado {
    grupo: String,
    chaves: Vec<String>,
    /// Tamanho da rota do item (a prefixo mais longa vence).
    tamanho_da_rota: usize,
}

/// O melhor item para a rota: igualdade exata (o primeiro) ou o de rota prefixo mais longa
/// seguida de `:` ou `/`. Pastas não casam.
fn achar_ativo(grupos: &[GrupoNavegacao], rota: &Rota) -> Option<Achado> {
    let texto = rota.como_texto();
    let mut melhor: Option<Achado> = None;
    // Devolve true ao achar a igualdade exata (para de procurar).
    fn visitar(
        itens: &[ItemNavegacao],
        pai: &str,
        grupo: &str,
        texto: &str,
        trilha: &mut Vec<String>,
        melhor: &mut Option<Achado>,
    ) -> bool {
        for item in itens {
            let chave = chave_do_item(pai, item);
            trilha.push(chave.clone());
            if let Some(rota) = item.rota_propria() {
                let r = rota.como_texto();
                let exato = r == texto;
                let prefixo = texto.len() > r.len()
                    && texto.starts_with(r)
                    && matches!(texto.as_bytes()[r.len()], b':' | b'/');
                if (exato || prefixo)
                    && (exato || melhor.as_ref().is_none_or(|m| m.tamanho_da_rota < r.len()))
                {
                    *melhor = Some(Achado {
                        grupo: grupo.to_owned(),
                        chaves: trilha.clone(),
                        tamanho_da_rota: r.len(),
                    });
                }
                if exato {
                    return true;
                }
            }
            if visitar(&item.filhos, &chave, grupo, texto, trilha, melhor) {
                return true;
            }
            trilha.pop();
        }
        false
    }
    let mut trilha = Vec::new();
    for g in grupos {
        let chave = g.chave().to_owned();
        if visitar(&g.itens, &chave, &chave, texto, &mut trilha, &mut melhor) {
            break;
        }
        trilha.clear();
    }
    melhor
}

/// O item da navegação que corresponde à rota atual: igualdade exata, ou o item cuja rota é o
/// prefixo mais longo seguido de `:` ou `/` (a página `fornecedor:energia` acende
/// "Fornecedores" se o app usar `fornecedor` como rota da área). Procura também nos filhos.
pub fn item_ativo<'a>(grupos: &'a [GrupoNavegacao], rota: &Rota) -> Option<&'a ItemNavegacao> {
    let caminho = caminho_ativo(grupos, rota)?;
    let g = grupos.iter().find(|g| g.chave() == caminho.grupo)?;
    let mut itens = &g.itens;
    let mut pai = g.chave().to_owned();
    let mut achado = None;
    for chave in &caminho.itens {
        let item = itens.iter().find(|i| &chave_do_item(&pai, i) == chave)?;
        pai = chave.clone();
        itens = &item.filhos;
        achado = Some(item);
    }
    achado
}

/// Onde o item ativo está na árvore (grupo e chaves do topo até ele).
pub fn caminho_ativo(grupos: &[GrupoNavegacao], rota: &Rota) -> Option<CaminhoAtivo> {
    achar_ativo(grupos, rota).map(|a| CaminhoAtivo {
        grupo: a.grupo,
        itens: a.chaves,
    })
}

/// O item que tem a chave, procurando em todos os grupos.
pub fn item_pela_chave<'a>(grupos: &'a [GrupoNavegacao], chave: &str) -> Option<&'a ItemNavegacao> {
    fn buscar<'a>(itens: &'a [ItemNavegacao], pai: &str, chave: &str) -> Option<&'a ItemNavegacao> {
        for i in itens {
            let c = chave_do_item(pai, i);
            if c == chave {
                return Some(i);
            }
            if chave.starts_with(&c)
                && let Some(achado) = buscar(&i.filhos, &c, chave)
            {
                return Some(achado);
            }
        }
        None
    }
    grupos
        .iter()
        .find_map(|g| buscar(&g.itens, g.chave(), chave))
}

/// O que o menu lateral lembra: quais grupos e itens o usuário abriu ou fechou, e, no estilo
/// Submenus, em que nível está. Puro, sem janela.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoMenu {
    /// Escolhas explícitas (`true` = aberto). O que não consta vale o padrão do grupo/item.
    abertos: std::collections::BTreeMap<String, bool>,
    /// Submenus: as chaves dos itens em que se entrou, do topo para baixo. Vazia = a raiz.
    pilha: Vec<String>,
    /// A rota com que o menu foi sincronizado pela última vez.
    sincronizada: Option<Rota>,
}

impl EstadoMenu {
    pub fn de_preferencias(abertos: &std::collections::BTreeMap<String, bool>) -> Self {
        Self {
            abertos: abertos.clone(),
            ..Self::default()
        }
    }

    /// As escolhas explícitas, para as Preferências.
    pub fn abertos(&self) -> &std::collections::BTreeMap<String, bool> {
        &self.abertos
    }

    /// Está aberto? `padrao` vale enquanto o usuário não escolheu.
    pub fn aberto(&self, chave: &str, padrao: bool) -> bool {
        self.abertos.get(chave).copied().unwrap_or(padrao)
    }

    pub fn definir(&mut self, chave: &str, aberto: bool) {
        self.abertos.insert(chave.to_owned(), aberto);
    }

    pub fn alternar(&mut self, chave: &str, padrao: bool) {
        let novo = !self.aberto(chave, padrao);
        self.definir(chave, novo);
    }

    pub fn grupo_aberto(&self, g: &GrupoNavegacao) -> bool {
        self.aberto(g.chave(), !g.recolhido_por_padrao)
    }

    /// Os itens em que se entrou (Submenus).
    pub fn pilha(&self) -> &[String] {
        &self.pilha
    }

    /// Entra nos filhos de um item (Submenus).
    pub fn entrar(&mut self, chave: &str) {
        if self.pilha.last().map(String::as_str) != Some(chave) {
            self.pilha.push(chave.to_owned());
        }
    }

    /// Sobe um nível (Submenus). Devolve se havia para onde subir.
    pub fn voltar(&mut self) -> bool {
        self.pilha.pop().is_some()
    }

    /// Esquece a sincronização (trocou o estilo): o próximo quadro sincroniza de novo.
    pub fn esquecer_sincronia(&mut self) {
        self.sincronizada = None;
    }

    /// Acompanha a rota aberta, uma vez por rota. No Submenus vai ao nível do item (fica onde
    /// está se já está no nível do item ou dentro dele); no Acordeão abre os itens pais, mas
    /// nunca reabre um grupo que o usuário recolheu (o cabeçalho destacado já avisa).
    /// Devolve se sincronizou.
    pub fn sincronizar(
        &mut self,
        estilo: EstiloMenu,
        rota: &Rota,
        caminho: Option<&CaminhoAtivo>,
    ) -> bool {
        if self.sincronizada.as_ref() == Some(rota) {
            return false;
        }
        self.sincronizada = Some(rota.clone());
        let Some(caminho) = caminho else {
            return true;
        };
        match estilo {
            EstiloMenu::Plano => {}
            EstiloMenu::Acordeao => {
                for pai in caminho.pais() {
                    self.definir(pai, true);
                }
            }
            EstiloMenu::Submenus => {
                let pais = caminho.pais();
                let dentro_do_item = self.pilha.len() == caminho.itens.len()
                    && self.pilha.starts_with(&caminho.itens);
                if self.pilha != pais && !dentro_do_item {
                    self.pilha = pais.to_vec();
                }
            }
        }
        true
    }

    /// Descarta da pilha o que não existe mais na navegação do app.
    pub fn podar_pilha(&mut self, grupos: &[GrupoNavegacao]) {
        let validos = self
            .pilha
            .iter()
            .take_while(|c| item_pela_chave(grupos, c).is_some_and(|i| !i.filhos.is_empty()))
            .count();
        self.pilha.truncate(validos);
    }
}

/// Que setinha a linha leva.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seta {
    Nenhuma,
    /// Acordeão fechado ou grupo recolhido.
    Fechado,
    /// Acordeão aberto ou grupo aberto.
    Aberto,
    /// Submenus: toque entra nos filhos.
    Entrar,
}

/// Uma linha do menu lateral, já decidida pelo estilo e pelo estado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Linha<'a> {
    Grupo {
        chave: String,
        grupo: &'a GrupoNavegacao,
        seta: Seta,
        /// Soma dos contadores, só com o grupo recolhido.
        soma: Option<u64>,
        /// Recolhido com a página ativa dentro: cabeçalho destacado.
        contem_ativo: bool,
    },
    Item {
        chave: String,
        item: &'a ItemNavegacao,
        /// Recuo em degraus (Plano e Acordeão).
        profundidade: usize,
        seta: Seta,
        ativo: bool,
        /// Fechado com a página ativa dentro: linha destacada.
        contem_ativo: bool,
        /// O contador mostrado (fechado e sem o próprio: soma dos filhos).
        contagem: Option<u64>,
    },
    /// Submenus: "‹ pai", volta um nível.
    Voltar { rotulo: String },
}

/// As linhas que o menu desenha, na ordem. `grupos` já normalizados.
pub fn linhas<'a>(
    grupos: &'a [GrupoNavegacao],
    estilo: EstiloMenu,
    estado: &EstadoMenu,
    caminho: Option<&CaminhoAtivo>,
) -> Vec<Linha<'a>> {
    let mut saida = Vec::new();
    let pilha = if estilo == EstiloMenu::Submenus {
        estado.pilha()
    } else {
        &[]
    };
    if let Some(topo) = pilha.last()
        && let Some(pai) = item_pela_chave(grupos, topo)
    {
        saida.push(Linha::Voltar {
            rotulo: pai.rotulo.clone(),
        });
        for f in &pai.filhos {
            saida.push(linha_do_item(f, topo, 0, estilo, estado, caminho));
        }
        return saida;
    }
    for g in grupos {
        let recolhe = match estilo {
            EstiloMenu::Acordeao => true,
            EstiloMenu::Plano | EstiloMenu::Submenus => g.recolhivel,
        };
        let aberto = !recolhe || estado.grupo_aberto(g);
        let contem = caminho.is_some_and(|c| c.grupo == g.chave());
        saida.push(Linha::Grupo {
            chave: g.chave().to_owned(),
            grupo: g,
            seta: match (recolhe, aberto) {
                (false, _) => Seta::Nenhuma,
                (true, true) => Seta::Aberto,
                (true, false) => Seta::Fechado,
            },
            soma: (!aberto).then(|| g.soma_contagens()).flatten(),
            contem_ativo: !aberto && contem,
        });
        if aberto {
            for i in &g.itens {
                saida.push(linha_do_item(i, g.chave(), 0, estilo, estado, caminho));
                empilhar_filhos(
                    &mut saida,
                    i,
                    &chave_do_item(g.chave(), i),
                    1,
                    estilo,
                    estado,
                    caminho,
                );
            }
        }
    }
    saida
}

fn empilhar_filhos<'a>(
    saida: &mut Vec<Linha<'a>>,
    pai: &'a ItemNavegacao,
    chave_pai: &str,
    profundidade: usize,
    estilo: EstiloMenu,
    estado: &EstadoMenu,
    caminho: Option<&CaminhoAtivo>,
) {
    let mostra = match estilo {
        EstiloMenu::Plano => true,
        EstiloMenu::Acordeao => estado.aberto(chave_pai, false) && pai.indisponivel.is_none(),
        EstiloMenu::Submenus => false,
    };
    if !mostra {
        return;
    }
    for f in &pai.filhos {
        saida.push(linha_do_item(
            f,
            chave_pai,
            profundidade,
            estilo,
            estado,
            caminho,
        ));
        empilhar_filhos(
            saida,
            f,
            &chave_do_item(chave_pai, f),
            profundidade + 1,
            estilo,
            estado,
            caminho,
        );
    }
}

fn linha_do_item<'a>(
    item: &'a ItemNavegacao,
    pai: &str,
    profundidade: usize,
    estilo: EstiloMenu,
    estado: &EstadoMenu,
    caminho: Option<&CaminhoAtivo>,
) -> Linha<'a> {
    let chave = chave_do_item(pai, item);
    let com_filhos = !item.filhos.is_empty();
    let aberto = estilo == EstiloMenu::Acordeao && estado.aberto(&chave, false);
    let seta = match (estilo, com_filhos) {
        (_, false) | (EstiloMenu::Plano, _) => Seta::Nenhuma,
        (EstiloMenu::Acordeao, true) if aberto => Seta::Aberto,
        (EstiloMenu::Acordeao, true) => Seta::Fechado,
        (EstiloMenu::Submenus, true) => Seta::Entrar,
    };
    let ativo = caminho.and_then(CaminhoAtivo::ativo) == Some(chave.as_str());
    let esconde_filhos = com_filhos && estilo != EstiloMenu::Plano && !aberto;
    let contem_ativo = esconde_filhos && caminho.is_some_and(|c| c.pais().contains(&chave));
    Linha::Item {
        contagem: if esconde_filhos {
            item.contagem_fechado()
        } else {
            item.contagem
        },
        chave,
        item,
        profundidade: profundidade + usize::from(item.nivel),
        seta,
        ativo,
        contem_ativo,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn r(t: &str) -> Rota {
        Rota::nova(t)
    }

    #[test]
    fn voltar_e_avancar_refazem_o_caminho() {
        let mut h = Historico::novo(r("inicio"));
        assert!(!h.pode_voltar());
        h.navegar(r("fornecedores"));
        h.navegar(r("fornecedor:energia"));
        assert!(h.voltar());
        assert_eq!(h.atual(), &r("fornecedores"));
        assert!(h.voltar());
        assert_eq!(h.atual(), &r("inicio"));
        assert!(!h.voltar());
        assert!(h.avancar());
        assert!(h.avancar());
        assert_eq!(h.atual(), &r("fornecedor:energia"));
        assert!(!h.avancar());
    }

    #[test]
    fn navegar_depois_de_voltar_descarta_o_futuro() {
        let mut h = Historico::novo(r("a"));
        h.navegar(r("b"));
        h.navegar(r("c"));
        h.voltar();
        assert!(h.pode_avancar());
        h.navegar(r("d"));
        assert!(!h.pode_avancar());
        assert_eq!(h.passado(), &[r("a"), r("b")]);
        h.voltar();
        assert_eq!(h.atual(), &r("b"));
    }

    #[test]
    fn navegar_para_a_mesma_rota_nao_empilha() {
        let mut h = Historico::novo(r("a"));
        assert!(!h.navegar(r("a")));
        assert!(!h.pode_voltar());
    }

    #[test]
    fn historico_tem_limite() {
        let mut h = Historico::novo(r("0"));
        for i in 1..=LIMITE_DO_HISTORICO + 10 {
            h.navegar(r(&i.to_string()));
        }
        assert_eq!(h.passado().len(), LIMITE_DO_HISTORICO);
    }

    #[test]
    fn varios_flutuantes_cada_um_com_a_propria_rota() {
        let mut f = Flutuantes::default();
        let a = f.abrir(r("fornecedor:energia"));
        let b = f.abrir(r("fornecedor:agua"));
        assert_ne!(a, b);
        assert_eq!(f.len(), 2);
        f.get_mut(a).unwrap().historico.navegar(r("registro:7"));
        assert_eq!(f.get(a).unwrap().historico.atual(), &r("registro:7"));
        assert_eq!(f.get(b).unwrap().historico.atual(), &r("fornecedor:agua"));
        assert!(f.destacar(b, true));
        assert!(f.get(b).unwrap().destacado);
        assert!(f.fechar(a));
        assert!(!f.fechar(a));
        assert_eq!(f.ids(), vec![b]);
        let c = f.abrir(r("x"));
        assert!(c > b, "ids não são reaproveitados");
    }

    #[test]
    fn item_ativo_por_igualdade_ou_prefixo() {
        let grupos = vec![GrupoNavegacao::novo(
            "Dinheiro",
            vec![
                ItemNavegacao::novo("fornecedor", "Fornecedores", ""),
                ItemNavegacao::novo("fornecedor:energia:x", "Mais longo", ""),
                ItemNavegacao::novo("ciclo", "Ciclos", ""),
            ],
        )];
        assert_eq!(
            item_ativo(&grupos, &r("ciclo")).map(|i| i.rotulo.as_str()),
            Some("Ciclos")
        );
        assert_eq!(
            item_ativo(&grupos, &r("fornecedor:energia")).map(|i| i.rotulo.as_str()),
            Some("Fornecedores")
        );
        assert!(item_ativo(&grupos, &r("fornecedores")).is_none());
    }

    fn item(rota: &str, rotulo: &str) -> ItemNavegacao {
        ItemNavegacao::novo(rota, rotulo, "")
    }

    /// Dinheiro (recolhível) > Contas(pasta) > [Correntes(3), Poupança(4) > Metas(5)]; Livre.
    fn arvore() -> Vec<GrupoNavegacao> {
        vec![
            GrupoNavegacao::novo(
                "Dinheiro",
                vec![
                    ItemNavegacao::pasta("Contas", "").filhos(vec![
                        item("contas:correntes", "Correntes").contagem(3),
                        item("contas:poupanca", "Poupança")
                            .contagem(4)
                            .filhos(vec![item("contas:metas", "Metas").contagem(5)]),
                    ]),
                    item("livre", "Livre"),
                ],
            )
            .recolhivel(),
            GrupoNavegacao::novo("Outro", vec![item("outro", "Outro item")]),
        ]
    }

    fn rotulos(linhas: &[Linha]) -> Vec<String> {
        linhas
            .iter()
            .map(|l| match l {
                Linha::Grupo { grupo, .. } => format!("# {}", grupo.rotulo),
                Linha::Item {
                    item, profundidade, ..
                } => format!("{}{}", "-".repeat(*profundidade), item.rotulo),
                Linha::Voltar { rotulo } => format!("‹ {rotulo}"),
            })
            .collect()
    }

    #[test]
    fn profundidade_e_validacao() {
        let g = arvore();
        assert_eq!(g[0].itens[0].profundidade(), 3);
        assert_eq!(g[0].itens[1].profundidade(), 1);
        assert!(validar(&g).is_empty());
        let fundo = vec![GrupoNavegacao::novo(
            "G",
            vec![item("a", "A").filhos(vec![item("b", "B").filhos(vec![
                item("c", "C").filhos(vec![item("d", "D").filhos(vec![item("e", "E")])]),
            ])])],
        )];
        assert_eq!(validar(&fundo).len(), 1);
        // O quinto nível é cortado ao desenhar.
        let n = normalizar(&fundo);
        assert_eq!(n[0].itens[0].profundidade(), PROFUNDIDADE_MAXIMA);
    }

    #[test]
    fn subitem_legado_vira_filho_e_o_plano_recua_igual() {
        let legado = vec![GrupoNavegacao::novo(
            "G",
            vec![item("a", "A"), item("a:x", "X").subitem(), item("b", "B")],
        )];
        let n = normalizar(&legado);
        assert_eq!(n[0].itens.len(), 2);
        assert_eq!(n[0].itens[0].filhos.len(), 1);
        let l = linhas(&n, EstiloMenu::Plano, &EstadoMenu::default(), None);
        assert_eq!(rotulos(&l), vec!["# G", "A", "-X", "B"]);
        // Subitem órfão continua recuado.
        let orfao = vec![GrupoNavegacao::novo("G", vec![item("a", "A").subitem()])];
        let orfao = normalizar(&orfao);
        let l = linhas(&orfao, EstiloMenu::Plano, &EstadoMenu::default(), None);
        assert_eq!(rotulos(&l), vec!["# G", "-A"]);
    }

    #[test]
    fn plano_mostra_tudo_e_so_recolhe_o_grupo_que_pediu() {
        let g = arvore();
        let mut e = EstadoMenu::default();
        let l = linhas(&g, EstiloMenu::Plano, &e, None);
        assert_eq!(
            rotulos(&l),
            vec![
                "# Dinheiro",
                "Contas",
                "-Correntes",
                "-Poupança",
                "--Metas",
                "Livre",
                "# Outro",
                "Outro item"
            ]
        );
        e.definir("Dinheiro", false);
        e.definir("Outro", false); // não recolhível no Plano: ignorado
        let l = linhas(&g, EstiloMenu::Plano, &e, None);
        assert_eq!(rotulos(&l), vec!["# Dinheiro", "# Outro", "Outro item"]);
    }

    #[test]
    fn grupo_recolhido_soma_contadores_incluindo_filhos_e_destaca_o_ativo() {
        let g = arvore();
        assert_eq!(g[0].soma_contagens(), Some(12));
        assert_eq!(g[1].soma_contagens(), None);
        let mut e = EstadoMenu::default();
        e.definir("Dinheiro", false);
        let caminho = caminho_ativo(&g, &Rota::nova("contas:metas"));
        let l = linhas(&g, EstiloMenu::Plano, &e, caminho.as_ref());
        match &l[0] {
            Linha::Grupo {
                soma,
                contem_ativo,
                seta,
                ..
            } => {
                assert_eq!(*soma, Some(12));
                assert!(*contem_ativo);
                assert_eq!(*seta, Seta::Fechado);
            }
            outra => panic!("{outra:?}"),
        }
        // Aberto, não soma nem destaca o cabeçalho.
        e.definir("Dinheiro", true);
        let l = linhas(&g, EstiloMenu::Plano, &e, caminho.as_ref());
        assert!(matches!(
            &l[0],
            Linha::Grupo {
                soma: None,
                contem_ativo: false,
                seta: Seta::Aberto,
                ..
            }
        ));
    }

    #[test]
    fn grupo_recolhido_por_padrao_comeca_fechado_ate_o_usuario_abrir() {
        let g = vec![GrupoNavegacao::novo("G", vec![item("a", "A")]).recolhido_por_padrao()];
        let mut e = EstadoMenu::default();
        assert_eq!(
            rotulos(&linhas(&g, EstiloMenu::Plano, &e, None)),
            vec!["# G"]
        );
        e.alternar("G", false);
        assert_eq!(rotulos(&linhas(&g, EstiloMenu::Plano, &e, None)).len(), 2);
    }

    #[test]
    fn acordeao_abre_e_fecha_itens_e_todo_grupo_recolhe() {
        let g = arvore();
        let mut e = EstadoMenu::default();
        let l = linhas(&g, EstiloMenu::Acordeao, &e, None);
        assert_eq!(
            rotulos(&l),
            vec!["# Dinheiro", "Contas", "Livre", "# Outro", "Outro item"]
        );
        // Contas fechada mostra a soma dos filhos (a pasta não tem contador).
        assert!(matches!(
            &l[1],
            Linha::Item {
                contagem: Some(12),
                seta: Seta::Fechado,
                ..
            }
        ));
        let contas = chave_do_item("Dinheiro", &g[0].itens[0]);
        e.definir(&contas, true);
        let l = linhas(&g, EstiloMenu::Acordeao, &e, None);
        assert_eq!(
            rotulos(&l),
            vec![
                "# Dinheiro",
                "Contas",
                "-Correntes",
                "-Poupança",
                "Livre",
                "# Outro",
                "Outro item"
            ]
        );
        e.definir("Outro", false);
        let l = linhas(&g, EstiloMenu::Acordeao, &e, None);
        assert_eq!(l.len(), 6);
    }

    #[test]
    fn acordeao_abre_os_pais_da_rota_mas_nao_reabre_grupo_recolhido() {
        let g = arvore();
        let mut e = EstadoMenu::default();
        e.definir("Dinheiro", false);
        let rota = Rota::nova("contas:metas");
        let caminho = caminho_ativo(&g, &rota);
        assert!(e.sincronizar(EstiloMenu::Acordeao, &rota, caminho.as_ref()));
        assert!(
            !e.grupo_aberto(&g[0]),
            "o grupo continua como o usuário deixou"
        );
        let contas = chave_do_item("Dinheiro", &g[0].itens[0]);
        let poup = chave_do_item(&contas, &g[0].itens[0].filhos[1]);
        assert!(e.aberto(&contas, false));
        assert!(e.aberto(&poup, false));
        // Mesma rota de novo: não mexe (o usuário pode fechar à vontade).
        e.definir(&contas, false);
        assert!(!e.sincronizar(EstiloMenu::Acordeao, &rota, caminho.as_ref()));
        assert!(!e.aberto(&contas, false));
        // Com o grupo aberto, o pai fechado com o ativo dentro fica destacado.
        e.definir("Dinheiro", true);
        let l = linhas(&g, EstiloMenu::Acordeao, &e, caminho.as_ref());
        assert!(matches!(
            &l[1],
            Linha::Item {
                contem_ativo: true,
                ..
            }
        ));
    }

    #[test]
    fn submenus_entra_volta_e_acompanha_a_rota() {
        let g = arvore();
        let mut e = EstadoMenu::default();
        let l = linhas(&g, EstiloMenu::Submenus, &e, None);
        assert_eq!(
            rotulos(&l),
            vec!["# Dinheiro", "Contas", "Livre", "# Outro", "Outro item"]
        );
        assert!(matches!(
            &l[1],
            Linha::Item {
                seta: Seta::Entrar,
                ..
            }
        ));
        let contas = chave_do_item("Dinheiro", &g[0].itens[0]);
        e.entrar(&contas);
        let l = linhas(&g, EstiloMenu::Submenus, &e, None);
        assert_eq!(rotulos(&l), vec!["‹ Contas", "Correntes", "Poupança"]);
        let poup = chave_do_item(&contas, &g[0].itens[0].filhos[1]);
        e.entrar(&poup);
        let l = linhas(&g, EstiloMenu::Submenus, &e, None);
        assert_eq!(rotulos(&l), vec!["‹ Poupança", "Metas"]);
        assert!(e.voltar());
        assert_eq!(e.pilha(), std::slice::from_ref(&contas));
        assert!(e.voltar());
        assert!(!e.voltar());
        // Abrir uma rota funda leva ao nível do item.
        let rota = Rota::nova("contas:metas");
        let caminho = caminho_ativo(&g, &rota);
        e.sincronizar(EstiloMenu::Submenus, &rota, caminho.as_ref());
        assert_eq!(e.pilha(), &[contas.clone(), poup.clone()]);
        // Outra rota, de outro ramo: o menu vai junto.
        let rota = Rota::nova("livre");
        let caminho = caminho_ativo(&g, &rota);
        e.sincronizar(EstiloMenu::Submenus, &rota, caminho.as_ref());
        assert!(e.pilha().is_empty());
    }

    #[test]
    fn submenus_entrar_no_item_ativo_nao_e_desfeito_pela_sincronia() {
        let g = arvore();
        let mut e = EstadoMenu::default();
        let rota = Rota::nova("contas:poupanca");
        let caminho = caminho_ativo(&g, &rota).unwrap();
        // O usuário toca em Poupança: entra e a rota muda no mesmo quadro.
        let poup = caminho.ativo().unwrap().to_owned();
        e.entrar(&chave_do_item("Dinheiro", &g[0].itens[0]));
        e.entrar(&poup);
        e.sincronizar(EstiloMenu::Submenus, &rota, Some(&caminho));
        assert_eq!(e.pilha().last(), Some(&poup));
    }

    #[test]
    fn pilha_obsoleta_e_podada() {
        let g = arvore();
        let mut e = EstadoMenu::default();
        e.entrar("Dinheiro>sumiu");
        e.podar_pilha(&g);
        assert!(e.pilha().is_empty());
    }

    #[test]
    fn item_ativo_acha_filhos_e_ignora_pastas() {
        let g = arvore();
        let achado = item_ativo(&g, &Rota::nova("contas:metas")).unwrap();
        assert_eq!(achado.rotulo, "Metas");
        // Prefixo mais longo entre pai e filho.
        let achado = item_ativo(&g, &Rota::nova("contas:poupanca:2026")).unwrap();
        assert_eq!(achado.rotulo, "Poupança");
        let c = caminho_ativo(&g, &Rota::nova("contas:metas")).unwrap();
        assert_eq!(c.grupo, "Dinheiro");
        assert_eq!(c.itens.len(), 3);
        assert_eq!(c.pais().len(), 2);
        assert!(
            item_ativo(&g, &Rota::nova("")).is_none(),
            "a pasta não casa"
        );
    }

    #[test]
    fn paleta_oferece_filhos_e_nao_pastas() {
        let g = arvore();
        let rotas: Vec<&str> = itens_com_rota(&g)
            .iter()
            .map(|i| i.rota.como_texto())
            .collect();
        assert_eq!(
            rotas,
            vec![
                "contas:correntes",
                "contas:poupanca",
                "contas:metas",
                "livre",
                "outro"
            ]
        );
    }

    #[test]
    fn contador_do_item_fechado() {
        let g = arvore();
        assert_eq!(g[0].itens[0].contagem_fechado(), Some(12));
        assert_eq!(g[0].itens[0].filhos[1].contagem_fechado(), Some(4));
        assert_eq!(item("a", "A").contagem_fechado(), None);
    }

    #[test]
    fn estado_lembra_escolhas_e_vai_e_volta_pelas_preferencias() {
        let mut e = EstadoMenu::default();
        e.definir("G", false);
        let e2 = EstadoMenu::de_preferencias(e.abertos());
        assert!(!e2.aberto("G", true));
        assert!(e2.aberto("outro", true));
    }
}
