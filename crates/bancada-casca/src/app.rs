//! O contrato entre a casca e o app: o trait [`AppCasca`] e os tipos que ele devolve.

use crate::acoes::{Acao, IdAcao};
use crate::janela::{Decisao, FechamentoPedido};
use crate::navegacao::{Elo, GrupoNavegacao, Local, Rota};
use crate::notificacoes::Resposta;
use crate::paleta::Destino;
use crate::ribbon::Aba;

/// Tom de um segmento da barra de status. Cor nunca é o único sinal: um segmento de aviso
/// leva ícone ou palavra.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tom {
    #[default]
    Neutro,
    Info,
    Sucesso,
    Aviso,
    Perigo,
}

/// Um segmento da barra de status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SegmentoStatus {
    pub id: String,
    pub texto: String,
    pub icone: String,
    pub tom: Tom,
    pub dica: String,
    /// Clicável: o clique chega em [`AppCasca::ao_clicar_status`].
    pub clicavel: bool,
    /// Fica no lado direito da barra.
    pub a_direita: bool,
}

impl SegmentoStatus {
    pub fn novo(id: impl Into<String>, texto: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            texto: texto.into(),
            icone: String::new(),
            tom: Tom::Neutro,
            dica: String::new(),
            clicavel: false,
            a_direita: false,
        }
    }

    pub fn icone(mut self, nome: impl Into<String>) -> Self {
        self.icone = nome.into();
        self
    }

    pub fn tom(mut self, tom: Tom) -> Self {
        self.tom = tom;
        self
    }

    pub fn dica(mut self, dica: impl Into<String>) -> Self {
        self.dica = dica.into();
        self
    }

    pub fn clicavel(mut self) -> Self {
        self.clicavel = true;
        self
    }

    pub fn a_direita(mut self) -> Self {
        self.a_direita = true;
        self
    }
}

/// Um painel do dock à direita (no SBF: Detalhe, Origens, Texto, Histórico de decisões).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PainelDock {
    pub id: String,
    pub titulo: String,
    pub icone: String,
    /// Visível na primeira abertura.
    pub visivel_por_padrao: bool,
    /// Painéis com a mesma pilha ficam como abas do mesmo grupo; pilhas diferentes ficam
    /// empilhadas de cima para baixo, na ordem do número.
    pub pilha: u8,
}

impl PainelDock {
    pub fn novo(id: impl Into<String>, titulo: impl Into<String>, pilha: u8) -> Self {
        Self {
            id: id.into(),
            titulo: titulo.into(),
            icone: String::new(),
            visivel_por_padrao: true,
            pilha,
        }
    }

    pub fn icone(mut self, nome: impl Into<String>) -> Self {
        self.icone = nome.into();
        self
    }

    pub fn escondido(mut self) -> Self {
        self.visivel_por_padrao = false;
        self
    }
}

/// Uma seção dos bastidores (aba Arquivo), que o app desenha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecaoBastidores {
    pub id: String,
    pub rotulo: String,
    pub icone: String,
}

impl SecaoBastidores {
    pub fn nova(id: impl Into<String>, rotulo: impl Into<String>, icone: &str) -> Self {
        Self {
            id: id.into(),
            rotulo: rotulo.into(),
            icone: icone.to_owned(),
        }
    }
}

/// O app que a casca hospeda. A casca pergunta (Ações, abas, navegação, painéis, status) a cada
/// quadro e avisa (Ação executada, rota aberta). Para pedir algo à casca de dentro do desenho
/// (abrir uma rota, executar uma Ação, trocar o Tema), use as funções de [`crate::pedidos`] e o
/// widget [`crate::link_item`].
pub trait AppCasca {
    /// A lista única de Ações do app, com o estado deste quadro. A casca acrescenta as dela
    /// (ids `casca.*`).
    fn acoes(&self) -> Vec<Acao>;

    /// As abas do Ribbon (normais e contextuais), com os grupos referenciando ids de Ações.
    fn abas(&self) -> Vec<Aba>;

    /// Ações da Barra de Acesso Rápido, na barra de título.
    fn acesso_rapido(&self) -> Vec<IdAcao> {
        Vec::new()
    }

    /// Os grupos do painel de navegação à esquerda.
    fn navegacao(&self) -> Vec<GrupoNavegacao>;

    /// Destinos de navegação a mais para a Paleta (além dos itens da navegação).
    fn destinos(&self) -> Vec<Destino> {
        Vec::new()
    }

    /// A rota aberta no centro quando a janela abre.
    fn rota_inicial(&self) -> Rota;

    /// A trilha da rota ("Fornecedores › Energia Exemplo"). O último elo é a página atual.
    fn trilha(&self, rota: &Rota) -> Vec<Elo>;

    /// Título curto da rota (janela destacada, cabeçalho do painel flutuante, menu Voltar).
    fn titulo_da_rota(&self, rota: &Rota) -> String {
        self.trilha(rota)
            .last()
            .map(|e| e.rotulo.clone())
            .unwrap_or_else(|| rota.to_string())
    }

    /// Desenha a página da rota no centro ou num painel flutuante.
    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, rota: &Rota, local: Local);

    /// Desenha o topo de um grupo ou de um item do menu lateral (ver [`GrupoNavegacao::com_topo`]
    /// e [`crate::navegacao::ItemNavegacao::com_topo`]), logo abaixo do cabeçalho do grupo aberto ou da linha do item
    /// aberto. Grupo recolhido e item fechado não chamam. Nos Submenus, também é chamado no alto
    /// do painel, abaixo de "‹ pai", enquanto o usuário está dentro do grupo ou do item: primeiro
    /// o do grupo, depois o de cada item da pilha.
    fn desenhar_topo_do_grupo(&mut self, ui: &mut egui::Ui, id: &str) {
        let _ = (ui, id);
    }

    /// O app quer um menu de contexto (botão direito) neste item do menu lateral? Consulta barata,
    /// feita a cada quadro por item: só quando devolve `true` a casca anexa o menu e chama
    /// [`Self::menu_de_contexto_do_item`]. Vale em todos os estilos e níveis; pastas (sem rota
    /// própria) e itens indisponíveis não têm menu. Padrão: `false`.
    fn item_tem_menu_de_contexto(&self, rota: &Rota) -> bool {
        let _ = rota;
        false
    }

    /// Desenha o conteúdo do menu de contexto do item da `rota`, aberto com o botão direito. Só é
    /// chamado se [`Self::item_tem_menu_de_contexto`] devolveu `true` para a mesma rota. Padrão:
    /// não desenha nada.
    fn menu_de_contexto_do_item(&mut self, ui: &mut egui::Ui, rota: &Rota) {
        let _ = (ui, rota);
    }

    /// Desenha controles à direita da trilha, na mesma linha dela (layout da direita para a
    /// esquerda: o primeiro widget fica na ponta). `rota` é a página do lugar e `local` diz se é
    /// o centro ou um painel flutuante.
    fn desenhar_controles_da_trilha(&mut self, ui: &mut egui::Ui, rota: &Rota, local: Local) {
        let _ = (ui, rota, local);
    }

    /// Os painéis do dock.
    fn paineis(&self) -> Vec<PainelDock> {
        Vec::new()
    }

    /// Desenha um painel do dock.
    fn desenhar_painel(&mut self, ui: &mut egui::Ui, id: &str) {
        let _ = (ui, id);
    }

    /// Desenha uma região do app maximizada ([`crate::Pedido::Maximizar`] com um id que não é de
    /// painel do dock): ela ocupa o centro da janela, no lugar da página, da navegação e do
    /// dock. A casca desenha o cabeçalho com o título e o botão Restaurar; o resto é do app.
    fn desenhar_regiao(&mut self, ui: &mut egui::Ui, id: &str) {
        let _ = (ui, id);
    }

    /// Título da região maximizada no cabeçalho (o padrão é o próprio id). Painéis do dock usam
    /// o título de [`PainelDock`].
    fn titulo_da_regiao(&self, id: &str) -> String {
        id.to_owned()
    }

    /// Desenha um controle do app dentro de um grupo do Ribbon (ver
    /// [`crate::ribbon::Grupo::com_controle`]): seletor com busca, campo, deslizante. `compacto`
    /// vem no modo simples (uma linha só); no clássico há três linhas de altura.
    fn desenhar_controle_ribbon(&mut self, ui: &mut egui::Ui, id: &str, compacto: bool) {
        let _ = (ui, id, compacto);
    }

    /// Os segmentos da barra de status.
    fn status(&self) -> Vec<SegmentoStatus> {
        Vec::new()
    }

    /// As seções dos bastidores, listadas na vista Arquivo depois das operações de arquivo
    /// (`arquivo.*`). A aba Arquivo existe sempre (§7.6); sem seções nem operações a casca
    /// oferece só a Aparência.
    fn secoes_bastidores(&self) -> Vec<SecaoBastidores> {
        Vec::new()
    }

    /// Desenha o conteúdo de uma opção da vista Arquivo: uma seção dos bastidores (para a de
    /// Opções, o app pode chamar [`crate::vista::opcoes_de_aparencia`]) ou uma operação de
    /// arquivo declarada como Ação (`arquivo.novo`, `arquivo.salvar`…, ver
    /// [`crate::comandos_comuns::arquivo`]). Numa operação em que o app não desenha nada, a
    /// casca mostra o resumo da Ação e um botão para executá-la.
    fn desenhar_bastidores(&mut self, ui: &mut egui::Ui, id: &str) {
        let _ = (ui, id);
    }

    /// O que o editor ativo aceita agora (§7.5): habilita Recortar, Copiar, Colar, Colar
    /// especial, Desfazer e Refazer (`editar.*`) no Ribbon, na Barra de Acesso Rápido e na
    /// Paleta. O padrão é tudo falso: os comandos ficam desabilitados, cada um com o motivo. As
    /// Ações chegam em [`AppCasca::ao_executar`]; os atalhos de edição não disparam com um
    /// campo de texto em foco.
    fn estado_edicao(&self) -> crate::comandos_comuns::EstadoEdicao {
        crate::comandos_comuns::EstadoEdicao::default()
    }

    /// O editor ativo aceita "Inserir símbolo ou emoji" (`inserir.simbolo`, aba Inserir)?
    fn pode_inserir_simbolo(&self) -> bool {
        true
    }

    /// A Ação `inserir.simbolo` foi executada: abra o seletor de símbolos (ver
    /// `componentes::seletor_unicode`). O padrão a encaminha a [`AppCasca::ao_executar`], onde o
    /// app também pode tratá-la pelo id.
    fn ao_inserir_simbolo(&mut self, ctx: &egui::Context) {
        self.ao_executar(ctx, crate::comandos_comuns::INSERIR_SIMBOLO);
    }

    /// Uma Ação do app foi executada (Ribbon, atalho, KeyTip, Paleta ou Barra de Acesso Rápido).
    /// As Ações `casca.*` a casca trata sozinha e não chegam aqui.
    fn ao_executar(&mut self, ctx: &egui::Context, id: &str);

    /// Uma rota foi aberta (no centro ou num painel flutuante), por qualquer caminho.
    fn ao_abrir_rota(&mut self, ctx: &egui::Context, rota: &Rota, local: Local) {
        let _ = (ctx, rota, local);
    }

    /// As preferências da janela mudaram (Tema, Densidade, Escala, modo do Ribbon, painéis do
    /// dock). O app grava onde quiser e devolve com [`crate::Casca::aplicar_preferencias`].
    fn ao_mudar_preferencias(&mut self, preferencias: &crate::casca::Preferencias) {
        let _ = preferencias;
    }

    /// A rota gravada na sessão anterior ainda existe? Só é perguntado com
    /// `ConfigCasca::restaurar_rota` ligado; `false` abre a `rota_inicial`.
    fn pode_restaurar_rota(&self, rota: &Rota) -> bool {
        let _ = rota;
        true
    }

    /// Um segmento clicável da barra de status foi clicado.
    fn ao_clicar_status(&mut self, ctx: &egui::Context, id: &str) {
        let _ = (ctx, id);
    }

    /// O nome do documento aberto, mostrado na barra de título ao lado do título da página.
    fn documento_aberto(&self) -> Option<String> {
        None
    }

    /// O documento aberto tem alterações não salvas (o indicador de modificação da barra de
    /// título; só aparece com [`AppCasca::documento_aberto`]).
    fn tem_alteracoes(&self) -> bool {
        false
    }

    /// A janela vai fechar (botão Fechar, Alt+F4, menu de sistema, `Cmd+W`). O padrão é
    /// [`FechamentoPedido::Fechar`]. Devolva [`FechamentoPedido::Pendente`] com alterações não
    /// salvas ou operação em curso: a casca cancela o fechamento e mostra Salvar, Descartar e
    /// Cancelar, e a escolha chega em [`AppCasca::ao_decidir_fechamento`].
    fn pode_fechar(&mut self) -> FechamentoPedido {
        FechamentoPedido::Fechar
    }

    /// Texto do diálogo de fechamento no lugar do padrão (por exemplo, "Uma exportação está em
    /// andamento").
    fn mensagem_de_fechamento(&self) -> Option<String> {
        None
    }

    /// O usuário escolheu no diálogo de fechamento. `Salvar`: grave; a casca pede o fechamento
    /// de novo e pergunta [`AppCasca::pode_fechar`] outra vez (um salvamento que ainda não
    /// terminou continua `Pendente` e o diálogo volta). `Descartar`: a casca fecha sem
    /// perguntar de novo. `Cancelar`: nada a fazer, a sessão continua.
    fn ao_decidir_fechamento(&mut self, ctx: &egui::Context, decisao: Decisao) {
        let _ = (ctx, decisao);
    }

    /// Uma Notificação emitida com [`crate::notificar`] teve Resposta: um Botão clicado, foi
    /// Dispensada ou Expirou. As Notificações da própria casca não chegam aqui.
    fn ao_responder_notificacao(&mut self, ctx: &egui::Context, resposta: Resposta) {
        let _ = (ctx, resposta);
    }
}
