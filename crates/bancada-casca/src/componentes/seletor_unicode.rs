//! Seletor flutuante de caracteres Unicode e emojis (spec 7.1).
//!
//! Um balão (`egui::Area` em `Order::Foreground`) ancorado num retângulo (cursor, campo ou
//! botão): busca com foco inicial, abas por categoria, grade virtualizada navegável por setas,
//! painel de detalhe. O catálogo, a busca e a memória vêm de `bancada-unicode`; aqui só há
//! interface.
//!
//! # Uso
//!
//! ```ignore
//! // Ao disparar o comando `inserir.simbolo` (atalho, menu ou botão), o alvo é o campo que
//! // tem o foco do teclado agora (`foco_do_teclado`), não um "campo ativo" guardado pelo app:
//! let origem = foco_do_teclado(ctx).unwrap_or(campo.id);
//! abrir_seletor_unicode(ctx, campo.rect, origem, ConfigSeletor::math());
//! // A cada quadro, depois de desenhar o app:
//! if let Some(escolha) = seletor_unicode(ctx) {
//!     if escolha.origem == campo.id {
//!         inserir_no_campo(ui, &campo, &mut texto, &escolha.texto);
//!     }
//! }
//! ```
//!
//! Um campo que o app só conhece pelo id (grade, cabeçalho, diálogo) recebe a escolha com
//! [`inserir_como_digitado`]: o texto entra no quadro seguinte como se fosse digitado, e só se o
//! campo ainda tiver o foco. [`InsercaoUnicode::foco_na_abertura`] diz quem tinha o foco quando o
//! seletor abriu.
//!
//! Para texto editado fora do quadro (células de caderno, buffers do app) há versões puras:
//! [`inserir_no_texto`], [`inserir_na_selecao`] e [`inserir_em_intervalo`]. Os tipos de
//! `bancada-unicode` que a API usa são reexportados aqui e em `bancada_casca::bancada_unicode`.
//! [`definir_busca_do_seletor`] preenche a busca por código.
//!
//! O botão Ω fixo dentro do campo (`Campo::com_simbolos`, `CelulaNotebook::com_simbolos`,
//! `ConfigMoldura::com_simbolos`) abre este seletor com `origem` = id do `TextEdit`; a escolha
//! volta por aqui e entra com [`inserir_no_campo_por_id`].
//!
//! # Teclado
//!
//! O foco abre na busca e a seleção do campo de origem fica intacta. `Tab` e `Shift+Tab`
//! circulam, nesta ordem, por busca, abas, grade e detalhe. Na busca e na grade, as setas movem o
//! item realçado (`Home`/`End`/`PageUp`/`PageDown` também); nas abas, as setas esquerda e direita
//! trocam de aba; no detalhe, `Espaço` marca ou desmarca o favorito. `Enter` insere o item
//! realçado, fecha e devolve o foco ao campo. `Escape` fecha e devolve o foco ao campo (a
//! seleção original continua no estado do `TextEdit`). Enquanto uma composição IME está ativa, o
//! seletor não toma `Enter` nem `Escape`: eles são do editor de método de entrada.
//!
//! # Atalho padrão proposto
//!
//! **Ctrl+Shift+Espaço** no Windows e no Linux, **Cmd+Shift+Espaço** no macOS (em egui,
//! [`ATALHO_PADRAO`]: `Modifiers::COMMAND | SHIFT` + `Key::Space`). O comando é
//! [`ID_COMANDO_INSERIR_SIMBOLO`] e o atalho precisa ser configurável pela Ação.
//!
//! Foram avaliadas as combinações abaixo, pelas documentações dos hosts (nenhuma foi exercitada
//! num host real nesta rodada: a validação nos três sistemas e no navegador continua pendente,
//! como pede o aceite de integração):
//!
//! | Combinação | Por que não |
//! |---|---|
//! | Win+. e Win+; | Abrem o painel de emojis do Windows (o que a spec manda evitar). |
//! | Fn/Globo+E | Abre o Visualizador de Caracteres do macOS. |
//! | Ctrl+Cmd+Espaço | Reservado pelo macOS para o mesmo painel. |
//! | Ctrl+Shift+U | No Linux, GTK e IBus usam para digitar o ponto de código em hexa; no Edge é "Ler em voz alta". |
//! | Ctrl+. | Atalho de emoji do IBus em versões antigas; "correção rápida" em editores. |
//! | Ctrl+Alt+letra | Em teclados com AltGr (pt-PT, de, es) Ctrl+Alt é AltGr e digita caracteres. |
//! | Cmd+Shift+U | Livre na maioria dos apps do macOS (só o Finder usa, para Utilitários), mas diverge das outras plataformas. |
//!
//! Ctrl/Cmd+Shift+Espaço não é atalho de sistema no Windows, no macOS, no GNOME nem no KDE, e
//! navegadores não o reservam; usa o modificador primário de cada plataforma, e a tecla Espaço
//! independe de layout (ABNT2, US, AZERTY). Riscos conhecidos para validar: alternadores de
//! método de entrada (IME) que usem Ctrl+Shift+Espaço, e hosts de terminal.
//!
//! # Cores
//!
//! Só da paleta do Tema (`TemaAtivo::paleta_do_contexto`), com os `Visuals` do egui como reserva
//! fora da casca.
//!
//! # Memória
//!
//! Recentes, favoritos e frequência ficam num `Memoria` do `Context` (nunca a consulta), gravada
//! conforme `ConfigSeletor::historico`. O app a guarda onde quiser com
//! [`memoria_do_seletor`] e [`definir_memoria_do_seletor`], e a limpa com
//! [`limpar_memoria_do_seletor`].

use crate::tema::{Paleta, TemaAtivo};
use bancada_unicode::{buscar_em, itens_da_aba};
use egui::text::{CCursor, CCursorRange};
use egui::{
    Align2, Area, Color32, Context, CornerRadius, Event, EventFilter, FontFamily, FontId, Frame,
    Id, ImeEvent, Key, KeyboardShortcut, Margin, Modifiers, Order, Rect, Response, ScrollArea,
    Sense, Stroke, StrokeKind, TextEdit, Ui, WidgetInfo, WidgetType, pos2, vec2,
};
use std::sync::{Arc, Mutex, MutexGuard};

/// Os tipos de `bancada-unicode` que a API pública do seletor usa, para o app depender só da
/// casca.
pub use bancada_unicode::{Apresentacao, ItemApp, PoliticaHistorico, Provedor, eh_grafema_unico};
pub use bancada_unicode::{Categoria, ConfigSeletor, Destino, Fonte, Indice, Item, Memoria};

/// O id do comando "Inserir símbolo ou emoji", para a Ribbon, o menu e o atalho.
pub const ID_COMANDO_INSERIR_SIMBOLO: &str = "inserir.simbolo";

/// O atalho padrão proposto: Ctrl+Shift+Espaço (Windows e Linux) e Cmd+Shift+Espaço (macOS).
pub const ATALHO_PADRAO: KeyboardShortcut =
    KeyboardShortcut::new(Modifiers::COMMAND.plus(Modifiers::SHIFT), Key::Space);

/// O atalho padrão como texto (`Ctrl+Shift+Espaço` ou `Cmd+Shift+Espaço`).
#[must_use]
pub fn texto_do_atalho_padrao(macos: bool) -> &'static str {
    if macos {
        "Cmd+Shift+Espaço"
    } else {
        "Ctrl+Shift+Espaço"
    }
}

/// Consome o atalho padrão, se foi apertado neste quadro. O app chama antes de desenhar os
/// campos e então abre o seletor com [`abrir_seletor_unicode`].
///
/// Com a casca, isto normalmente não é preciso: a Ação `inserir.simbolo` já leva este atalho e
/// a casca o consome e chama `AppCasca::ao_inserir_simbolo` (uma vez só). Quem consome por conta
/// própria, antes da casca, impede a Ação de disparar; os dois caminhos nunca disparam juntos.
#[must_use]
pub fn consumir_atalho_padrao(ctx: &Context) -> bool {
    ctx.input_mut(|i| i.consume_shortcut(&ATALHO_PADRAO))
}

/// A escolha do usuário, devolvida uma vez por [`seletor_unicode`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InsercaoUnicode {
    /// O texto a inserir, com seletores de apresentação e ZWJ intactos (um grafema).
    pub texto: String,
    /// O id do widget de origem (o `TextEdit` que tinha o foco ao abrir).
    pub origem: Id,
    /// O item escolhido: Unicode, ou do app (neste caso o editor decide a forma da inserção).
    pub item: Arc<Item>,
    /// Para onde o campo disse que a escolha vai.
    pub destino: Destino,
    /// A seleção do campo (em caracteres) na abertura, se havia.
    pub selecao_original: Option<(usize, usize)>,
    /// Quem tinha o foco do teclado quando o seletor abriu (é quem o recebe de volta ao
    /// fechar). Pode diferir de [`Self::origem`]: um app que abre o seletor por comando (atalho,
    /// Ribbon, Paleta) e escolhe a `origem` pelo próprio estado ("célula ativa") pode apontar para
    /// um campo enquanto o usuário digitava em outro. Inserir em `origem` nesse caso põe o texto
    /// numa caixa e o cursor em outra; compare os dois, ou use [`foco_do_teclado`] para escolher
    /// a `origem` antes de abrir.
    pub foco_na_abertura: Option<Id>,
}

// -- ids ------------------------------------------------------------------------------------

fn id_estado() -> Id {
    Id::new("bancada.seletor_unicode.estado")
}
/// Onde o app-lado vê o id de retorno do foco depois de fechar: `(origem, retorno)`.
fn id_foco_retorno() -> Id {
    Id::new("bancada-seletor-unicode-foco-retorno")
}

/// Onde fica a inserção "como digitada" à espera do próximo quadro: `(campo, texto)`.
fn id_digitar_pendente() -> Id {
    Id::new("bancada.seletor_unicode.digitar_pendente")
}

fn id_memoria() -> Id {
    Id::new("bancada.seletor_unicode.memoria")
}
fn id_area() -> Id {
    Id::new("bancada.seletor_unicode.balao")
}
fn id_busca() -> Id {
    Id::new("bancada.seletor_unicode.busca")
}
fn id_abas() -> Id {
    Id::new("bancada.seletor_unicode.abas")
}
fn id_grade() -> Id {
    Id::new("bancada.seletor_unicode.grade")
}
fn id_detalhe() -> Id {
    Id::new("bancada.seletor_unicode.detalhe")
}

const LARGURA: f32 = 348.0;
const CELULA: f32 = 36.0;
const LINHAS_VISIVEIS: usize = 7;
const RAIO: u8 = 6;

// -- estado ---------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Zona {
    Busca,
    Abas,
    Grade,
    Detalhe,
}

impl Zona {
    const ORDEM: [Zona; 4] = [Zona::Busca, Zona::Abas, Zona::Grade, Zona::Detalhe];

    fn id(self) -> Id {
        match self {
            Zona::Busca => id_busca(),
            Zona::Abas => id_abas(),
            Zona::Grade => id_grade(),
            Zona::Detalhe => id_detalhe(),
        }
    }

    fn deslocada(self, passo: isize) -> Zona {
        let n = Self::ORDEM.len() as isize;
        let atual = Self::ORDEM.iter().position(|z| *z == self).unwrap_or(0) as isize;
        Self::ORDEM[(atual + passo).rem_euclid(n) as usize]
    }
}

#[derive(Debug, Clone)]
struct Linha {
    item: Arc<Item>,
    inserivel: bool,
}

#[derive(Debug)]
struct Estado {
    aberto: bool,
    ancora: Rect,
    origem: Id,
    /// Quem tinha o foco ao abrir (um editor do app com id próprio); `None`: o próprio `origem`.
    foco_retorno: Option<Id>,
    config: ConfigSeletor,
    consulta: String,
    so_aba: bool,
    aba: Categoria,
    zona: Zona,
    selecionado: usize,
    linhas: Vec<Linha>,
    chave: Option<(String, Categoria, bool, u32)>,
    /// Cobertura de glifos usada no último filtro `so_com_glifo`. Guardar o `Arc` (e não só o
    /// ponteiro) impede que o endereço seja reaproveitado: quando as fontes chegam ou mudam,
    /// `fontes::cobertura` devolve outro `Arc` e a lista é refeita.
    cobertura_usada: Option<std::sync::Arc<crate::fontes::Cobertura>>,
    versao_memoria: u32,
    colunas: usize,
    rolar_para_selecao: bool,
    deslocamento: f32,
    foco_pendente: Option<Zona>,
    ime_ativo: bool,
    aviso: Option<String>,
    inserir_pendente: Option<usize>,
    selecao_original: Option<(usize, usize)>,
    carregando_iniciado: bool,
}

type Compartilhado = Arc<Mutex<Estado>>;

fn travar<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

fn estado_do(ctx: &Context) -> Option<Compartilhado> {
    ctx.data(|d| d.get_temp::<Compartilhado>(id_estado()))
}

fn memoria_compartilhada(ctx: &Context) -> Arc<Mutex<Memoria>> {
    if let Some(m) = ctx.data(|d| d.get_temp::<Arc<Mutex<Memoria>>>(id_memoria())) {
        return m;
    }
    let m = Arc::new(Mutex::new(Memoria::nova()));
    ctx.data_mut(|d| d.insert_temp(id_memoria(), Arc::clone(&m)));
    m
}

/// Uma cópia da memória do seletor (recentes, favoritos e frequência), para o app persistir.
#[must_use]
pub fn memoria_do_seletor(ctx: &Context) -> Memoria {
    travar(&memoria_compartilhada(ctx)).clone()
}

/// Substitui a memória do seletor (por exemplo, ao carregar a que o app guardou).
pub fn definir_memoria_do_seletor(ctx: &Context, memoria: Memoria) {
    *travar(&memoria_compartilhada(ctx)) = memoria;
    if let Some(e) = estado_do(ctx) {
        let mut e = travar(&e);
        e.versao_memoria = e.versao_memoria.wrapping_add(1);
    }
}

/// Esquece recentes, favoritos e frequência.
pub fn limpar_memoria_do_seletor(ctx: &Context) {
    travar(&memoria_compartilhada(ctx)).limpar();
    if let Some(e) = estado_do(ctx) {
        let mut e = travar(&e);
        e.versao_memoria = e.versao_memoria.wrapping_add(1);
    }
}

/// Se o seletor está aberto.
#[must_use]
pub fn seletor_unicode_aberto(ctx: &Context) -> bool {
    estado_do(ctx).is_some_and(|e| travar(&e).aberto)
}

/// Abre o seletor ancorado em `ancora` (cursor, campo ou botão), para inserir em `origem` (o id
/// do `TextEdit`). Captura a seleção do campo, se houver, e passa o foco à busca no quadro
/// seguinte. Chamar de novo reabre do início.
pub fn abrir_seletor_unicode(ctx: &Context, ancora: Rect, origem: Id, config: ConfigSeletor) {
    let selecao_original = TextEdit::load_state(ctx, origem)
        .and_then(|s| s.cursor.char_range())
        .map(|r| {
            let [a, b] = r.sorted_cursors();
            (a.index.0, b.index.0)
        });
    let aba = config.aba_a_abrir();
    // Quem tem o foco agora (um editor com id próprio, que não o `origem`) volta a tê-lo ao
    // fechar. Reabrir com o seletor já aberto mantém o retorno da primeira abertura.
    let foco_retorno = ctx
        .memory(|m| m.focused())
        .filter(|f| !Zona::ORDEM.iter().any(|z| z.id() == *f))
        .or_else(|| {
            estado_do(ctx).and_then(|e| {
                let e = travar(&e);
                if e.aberto { e.foco_retorno } else { None }
            })
        });
    ctx.data_mut(|d| d.insert_temp(id_foco_retorno(), (origem, foco_retorno)));
    let estado = Estado {
        aberto: true,
        ancora,
        origem,
        foco_retorno,
        config,
        consulta: String::new(),
        so_aba: false,
        aba,
        zona: Zona::Busca,
        selecionado: 0,
        linhas: Vec::new(),
        chave: None,
        cobertura_usada: None,
        versao_memoria: 0,
        colunas: 8,
        rolar_para_selecao: false,
        deslocamento: 0.0,
        foco_pendente: Some(Zona::Busca),
        ime_ativo: false,
        aviso: None,
        inserir_pendente: None,
        selecao_original,
        carregando_iniciado: false,
    };
    ctx.data_mut(|d| d.insert_temp::<Compartilhado>(id_estado(), Arc::new(Mutex::new(estado))));
    ctx.request_repaint();
}

/// Define o id que recebe o foco quando o seletor aberto fecha (escolha ou `Esc`). Para quem
/// abre o seletor depois de o foco já ter saído do editor (o botão Ω, no aperto do ponteiro).
/// Não faz nada com o seletor fechado ou com `None`.
pub(crate) fn definir_foco_de_retorno(ctx: &Context, id: Option<Id>) {
    let Some(id) = id else { return };
    if let Some(e) = estado_do(ctx) {
        let mut e = travar(&e);
        if e.aberto {
            e.foco_retorno = Some(id);
            let origem = e.origem;
            ctx.data_mut(|d| d.insert_temp(id_foco_retorno(), (origem, Some(id))));
        }
    }
}

/// Como [`abrir_seletor_unicode`], mas já com `busca` digitada no campo de busca (por exemplo,
/// um código como `U+2135` ou um nome). Útil para atalhos que abrem o seletor pré-filtrado, para
/// testes e para capturas de tela.
pub fn abrir_seletor_unicode_com_busca(
    ctx: &Context,
    ancora: Rect,
    origem: Id,
    config: ConfigSeletor,
    busca: &str,
) {
    abrir_seletor_unicode(ctx, ancora, origem, config);
    definir_busca_do_seletor(ctx, busca);
}

/// Preenche o campo de busca do seletor aberto com `texto` (substitui o que havia) e volta ao
/// primeiro resultado. Não faz nada se o seletor está fechado; chame depois de
/// [`abrir_seletor_unicode`] ou use [`abrir_seletor_unicode_com_busca`].
pub fn definir_busca_do_seletor(ctx: &Context, texto: &str) {
    if let Some(e) = estado_do(ctx) {
        let mut e = travar(&e);
        if e.aberto {
            e.consulta = texto.to_owned();
            e.selecionado = 0;
            e.rolar_para_selecao = true;
            ctx.request_repaint();
        }
    }
}

/// A busca atual do seletor aberto (vazia se fechado).
#[must_use]
pub fn busca_do_seletor(ctx: &Context) -> String {
    estado_do(ctx).map_or_else(String::new, |e| travar(&e).consulta.clone())
}

/// Fecha o seletor sem inserir e devolve o foco ao campo de origem.
pub fn fechar_seletor_unicode(ctx: &Context) {
    if let Some(e) = estado_do(ctx) {
        let mut e = travar(&e);
        if e.aberto {
            e.aberto = false;
            devolver_ao_campo(ctx, &e);
        }
    }
}

/// Insere `texto` no cursor de um `TextEdit` como uma única edição: troca a seleção (ou insere no
/// cursor, ou no fim se nunca houve cursor), põe o cursor depois do texto e devolve o foco ao
/// campo. O buffer é o mesmo `String` que o `TextEdit` edita.
///
/// A mudança acontece de uma vez, num só quadro, então o desfazer do `TextEdit` a trata como um
/// passo. Devolve `false` se `texto` está vazio.
pub fn inserir_no_campo(ui: &Ui, resposta: &Response, buffer: &mut String, texto: &str) -> bool {
    inserir_no_campo_por_id(ui.ctx(), resposta.id, buffer, texto)
}

/// Como [`inserir_no_campo`], mas pelo id do `TextEdit` (o [`InsercaoUnicode::origem`]), sem a
/// `Response`. Serve a campos que a casca desenha por dentro (a entrada de uma
/// [`CelulaNotebook`](super::midia::CelulaNotebook), o `Campo` do DS), onde o app só tem o id:
/// `inserir_no_campo_por_id(ctx, escolha.origem, &mut texto, &escolha.texto)`.
pub fn inserir_no_campo_por_id(ctx: &Context, id: Id, buffer: &mut String, texto: &str) -> bool {
    if texto.is_empty() {
        return false;
    }
    let mut estado = TextEdit::load_state(ctx, id).unwrap_or_default();
    let total = buffer.chars().count();
    let (ini, fim) = match estado.cursor.char_range() {
        Some(r) => {
            let [a, b] = r.sorted_cursors();
            (a.index.0, b.index.0)
        }
        None => (total, total),
    };
    let novo = inserir_em_intervalo(buffer, ini, fim, texto);
    estado
        .cursor
        .set_char_range(Some(CCursorRange::one(CCursor::new(novo))));
    TextEdit::store_state(ctx, id, estado);
    // Se o seletor foi aberto de um editor com id próprio, o foco volta a ele, não ao `id`.
    let retorno = ctx.data_mut(|d| {
        let guardado = d.get_temp::<(Id, Option<Id>)>(id_foco_retorno());
        match guardado {
            Some((origem, retorno)) if origem == id => {
                d.remove::<(Id, Option<Id>)>(id_foco_retorno());
                retorno
            }
            _ => None,
        }
    });
    ctx.memory_mut(|m| m.request_focus(retorno.unwrap_or(id)));
    ctx.request_repaint();
    true
}

/// O widget com o foco do teclado agora, se não é uma zona do próprio seletor. É o campo em que
/// o usuário está digitando no instante em que um comando (atalho, Ribbon, Paleta) pede o
/// seletor: o app o usa como `origem` de [`abrir_seletor_unicode`] em vez de um "campo ativo"
/// guardado no próprio estado, que pode estar atrasado em relação ao foco.
#[must_use]
pub fn foco_do_teclado(ctx: &Context) -> Option<Id> {
    ctx.memory(|m| m.focused())
        .filter(|f| !Zona::ORDEM.iter().any(|z| z.id() == *f))
}

/// Insere `texto` no `TextEdit` `id` como se o usuário o tivesse digitado: devolve o foco a `id`
/// agora e, no começo do quadro seguinte, entrega `texto` como um `Event::Text` (troca a
/// seleção ou entra no cursor, num só passo de desfazer). Serve a qualquer campo cujo buffer o
/// app não alcança na hora da escolha (campos de grade, cabeçalhos, diálogos): basta saber o id.
///
/// O texto só entra se, no começo do quadro seguinte, o foco ainda estiver em `id`: nunca cai em
/// outra caixa. A casca aplica a pendência sozinha; fora da casca, chame
/// [`aplicar_insercao_como_digitada`] no início de cada quadro, antes de desenhar os campos.
pub fn inserir_como_digitado(ctx: &Context, id: Id, texto: &str) -> bool {
    if texto.is_empty() {
        return false;
    }
    ctx.data_mut(|d| d.insert_temp(id_digitar_pendente(), (id, texto.to_owned())));
    ctx.memory_mut(|m| m.request_focus(id));
    ctx.request_repaint();
    true
}

/// Entrega a inserção pendente de [`inserir_como_digitado`] ao campo, se ele ainda tem o foco;
/// senão, a descarta. Chamar no começo do quadro (a casca já chama). Devolve se entregou.
pub fn aplicar_insercao_como_digitada(ctx: &Context) -> bool {
    let Some((id, texto)) = ctx.data_mut(|d| {
        let p = d.get_temp::<(Id, String)>(id_digitar_pendente());
        d.remove::<(Id, String)>(id_digitar_pendente());
        p
    }) else {
        return false;
    };
    if !ctx.memory(|m| m.has_focus(id)) {
        return false;
    }
    ctx.input_mut(|i| i.events.push(Event::Text(texto)));
    true
}

/// Troca por `insercao` o trecho `[ini, fim)` de `texto`, com os índices em **caracteres**
/// (`char`, como `CCursor` e [`InsercaoUnicode::selecao_original`]; não em bytes). Os índices
/// são limitados ao tamanho do texto e, se vierem invertidos, reordenados. Devolve o novo
/// cursor (em caracteres), logo depois do texto inserido. Pura: serve a texto editado fora do
/// quadro (células de caderno, buffers do app).
pub fn inserir_em_intervalo(texto: &mut String, ini: usize, fim: usize, insercao: &str) -> usize {
    let total = texto.chars().count();
    let (a, b) = (ini.min(fim).min(total), ini.max(fim).min(total));
    let byte = |n: usize| texto.char_indices().nth(n).map_or(texto.len(), |(b, _)| b);
    let (b0, b1) = (byte(a), byte(b));
    texto.replace_range(b0..b1, insercao);
    a + insercao.chars().count()
}

/// Insere `insercao` em `texto` na posição `cursor` (em **caracteres**, não em bytes; passado
/// do fim vale o fim) e avança `cursor` para depois do inserido. Devolve `false`, sem mexer em
/// nada, se `insercao` está vazia.
pub fn inserir_no_texto(texto: &mut String, cursor: &mut usize, insercao: &str) -> bool {
    if insercao.is_empty() {
        return false;
    }
    *cursor = inserir_em_intervalo(texto, *cursor, *cursor, insercao);
    true
}

/// Como [`inserir_no_texto`], mas troca a seleção guardada pelo app (`CCursorRange`, em
/// caracteres) e deixa `selecao` recolhida depois do inserido. Devolve `false`, sem mexer em
/// nada, se `insercao` está vazia.
pub fn inserir_na_selecao(texto: &mut String, selecao: &mut CCursorRange, insercao: &str) -> bool {
    if insercao.is_empty() {
        return false;
    }
    let [a, b] = selecao.sorted_cursors();
    let novo = inserir_em_intervalo(texto, a.index.0, b.index.0, insercao);
    *selecao = CCursorRange::one(CCursor::new(novo));
    true
}

// -- cores ----------------------------------------------------------------------------------

#[derive(Debug, Clone, Copy)]
struct Cores {
    superficie_1: Color32,
    superficie_2: Color32,
    superficie_3: Color32,
    borda_forte: Color32,
    tinta: Color32,
    tinta_suave: Color32,
    destaque: Color32,
    sobre_destaque: Color32,
    destaque_sutil: Color32,
    anel_de_foco: Color32,
    aviso: Color32,
    veu: Color32,
}

impl Cores {
    fn do_contexto(ctx: &Context) -> Self {
        if let Some(p) = TemaAtivo::paleta_do_contexto(ctx) {
            return Self::da_paleta(&p);
        }
        let v = ctx.global_style().visuals.clone();
        Self {
            superficie_1: v.panel_fill,
            superficie_2: v.extreme_bg_color,
            superficie_3: v.widgets.hovered.weak_bg_fill,
            borda_forte: v.widgets.inactive.bg_stroke.color,
            tinta: v.text_color(),
            tinta_suave: v.weak_text_color(),
            destaque: v.selection.bg_fill,
            sobre_destaque: v.selection.stroke.color,
            destaque_sutil: v.selection.bg_fill.gamma_multiply(0.35),
            anel_de_foco: v.selection.stroke.color,
            aviso: v.warn_fg_color,
            veu: v.window_shadow.color,
        }
    }

    fn da_paleta(p: &Paleta) -> Self {
        Self {
            superficie_1: p.superficie_1,
            superficie_2: p.superficie_2,
            superficie_3: p.superficie_3,
            borda_forte: p.borda_forte,
            tinta: p.tinta,
            tinta_suave: p.tinta_suave,
            destaque: p.destaque,
            sobre_destaque: p.sobre_destaque,
            destaque_sutil: p.destaque_sutil,
            anel_de_foco: p.anel_de_foco,
            aviso: p.aviso,
            veu: p.veu,
        }
    }
}

// -- lógica ---------------------------------------------------------------------------------

/// Idiomas escritos da direita para a esquerda: a grade e as abas espelham.
fn locale_rtl(locale: &str) -> bool {
    let lingua = locale
        .split(['-', '_'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(
        lingua.as_str(),
        "ar" | "he" | "iw" | "fa" | "ur" | "yi" | "ps" | "sd" | "ug" | "dv"
    )
}

fn portugues(locale: &str) -> bool {
    locale.to_ascii_lowercase().starts_with("pt")
}

fn t<'a>(locale: &str, pt: &'a str, en: &'a str) -> &'a str {
    if portugues(locale) { pt } else { en }
}

/// Caracteres que não têm glifo próprio por desenho: seletores de variação, junções, a moldura
/// de teclado e as marcas de etiqueta dos emojis compostos. Ficam fora da checagem de cobertura.
fn sem_glifo_proprio(c: char) -> bool {
    matches!(
        c,
        '\u{200C}' | '\u{200D}' | '\u{20E3}' | '\u{FE00}'..='\u{FE0F}'
    ) || ('\u{E0020}'..='\u{E007F}').contains(&c)
        || ('\u{E0100}'..='\u{E01EF}').contains(&c)
}

/// A família em que `texto` inteiro se desenha com glifos: a proporcional, depois a
/// monoespaçada e, por fim, qualquer família nomeada instalada no `Context` (por exemplo uma de
/// emoji do app). `None` se nenhuma cobre todos os caracteres (a célula mostra o código). Os
/// caracteres sem glifo próprio (seletores de variação, junções) não entram na conta. Só vale
/// depois do primeiro quadro (antes disso o egui ainda não tem fontes).
///
/// A grade e o detalhe desenham com a família devolvida, então o filtro de
/// [`ConfigSeletor::so_com_glifo`] e o desenho concordam: o que o filtro deixa passar nunca vira
/// um "chip" com código hexadecimal por falta de glifo.
fn familia_que_desenha(ctx: &Context, texto: &str) -> Option<FontFamily> {
    // Pela `cmap` das fontes, não por `Fonts::has_glyph`: o egui 0.36 diz "sem glifo" para tudo
    // o que a fonte do glifo de substituição (◻, a NotoEmoji) desenha, ou seja, quase todo emoji.
    familia_na_cobertura(&crate::fontes::cobertura(ctx), texto)
}

/// [`familia_que_desenha`] sobre uma cobertura já lida (para filtrar muitos itens de uma vez).
fn familia_na_cobertura(cobertura: &crate::fontes::Cobertura, texto: &str) -> Option<FontFamily> {
    let mut candidatas = vec![FontFamily::Proportional, FontFamily::Monospace];
    candidatas.extend(
        cobertura
            .familias()
            .filter(|fam| !matches!(fam, FontFamily::Proportional | FontFamily::Monospace))
            .cloned(),
    );
    candidatas.into_iter().find(|fam| {
        texto
            .chars()
            .filter(|c| !sem_glifo_proprio(*c))
            .all(|c| cobertura.desenha(fam, c))
    })
}

/// Se alguma fonte carregada no `Context` desenha `texto` inteiro (veja [`familia_que_desenha`]).
#[cfg(test)]
fn alguma_fonte_desenha(ctx: &Context, texto: &str) -> bool {
    familia_que_desenha(ctx, texto).is_some()
}

/// Se o item é um emoji que só se forma com *shaping* (bandeiras por indicadores regionais,
/// sequências com ZWJ, modificadores de tom de pele, keycaps e etiquetas): mais de um código
/// visível, ou ZWJ, moldura de teclado e etiquetas. O egui desenha um glifo por código e não
/// monta ligaduras, então esses itens apareceriam como vários glifos soltos (`🇧`+`🇷`, `👍`+`🏽`).
/// Os seletores de variação (`❤️`) não contam. Só o emoji base (um código visível) fica.
fn emoji_de_sequencia(item: &Item) -> bool {
    if !item.eh_emoji || !item.eh_unicode() {
        return false;
    }
    let visiveis = item
        .texto
        .chars()
        .filter(|c| !sem_glifo_proprio(*c))
        .count();
    visiveis > 1
        || item.texto.chars().any(|c| {
            matches!(c, '\u{200D}' | '\u{20E3}') || ('\u{E0020}'..='\u{E007F}').contains(&c)
        })
}

/// Se algum glifo carregado desenha o item (`tem_glifo` responde pelo texto). Itens do app e
/// invisíveis/combinantes (mostrados por sigla e código) passam sempre; sequências emoji que
/// exigem *shaping* (veja [`emoji_de_sequencia`]) nunca passam.
fn item_desenhavel(item: &Item, tem_glifo: &mut dyn FnMut(&str) -> bool) -> bool {
    if matches!(item.fonte, Fonte::App { .. }) || item.invisivel_ou_combinante {
        return true;
    }
    !emoji_de_sequencia(item) && tem_glifo(&item.texto)
}

fn recarregar(e: &mut Estado, ctx: &Context, indice: &Indice, memoria: &Memoria) {
    let chave = (e.consulta.clone(), e.aba, e.so_aba, e.versao_memoria);
    let cobertura = e.config.so_com_glifo.then(|| crate::fontes::cobertura(ctx));
    let mesma_cobertura = match (&cobertura, &e.cobertura_usada) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    if e.chave.as_ref() == Some(&chave) && mesma_cobertura {
        return;
    }
    let mudou_a_lista = e
        .chave
        .as_ref()
        .is_none_or(|c| c.0 != chave.0 || c.1 != chave.1 || c.2 != chave.2);
    let aceita = e.config.aceita_invisiveis;
    e.linhas = if e.consulta.trim().is_empty() {
        itens_da_aba(indice, &e.config, memoria, e.aba)
            .into_iter()
            .map(|item| Linha {
                inserivel: aceita || !item.invisivel_ou_combinante,
                item,
            })
            .collect()
    } else {
        let filtro = e.so_aba.then_some(e.aba);
        buscar_em(indice, &e.consulta, &e.config, memoria, filtro)
            .into_iter()
            .map(|r| Linha {
                item: r.item,
                inserivel: r.inserivel,
            })
            .collect()
    };
    if let Some(cobertura) = &cobertura {
        e.linhas.retain(|l| {
            item_desenhavel(&l.item, &mut |t| {
                familia_na_cobertura(cobertura, t).is_some()
            })
        });
    }
    e.chave = Some(chave);
    e.cobertura_usada = cobertura;
    if mudou_a_lista {
        e.selecionado = 0;
        e.deslocamento = 0.0;
        e.rolar_para_selecao = true;
    } else {
        e.selecionado = e.selecionado.min(e.linhas.len().saturating_sub(1));
    }
    e.aviso = None;
}

fn mover(e: &mut Estado, delta: isize) {
    if e.linhas.is_empty() {
        return;
    }
    let max = e.linhas.len() as isize - 1;
    let novo = (e.selecionado as isize + delta).clamp(0, max);
    e.selecionado = novo as usize;
    e.rolar_para_selecao = true;
}

/// Devolve o foco ao campo e restaura a seleção que ele tinha ao abrir (o `TextEdit` pode tê-la
/// recolhido ao perder o foco para a busca).
fn devolver_ao_campo(ctx: &Context, e: &Estado) {
    if let Some((a, b)) = e.selecao_original {
        let mut estado = TextEdit::load_state(ctx, e.origem).unwrap_or_default();
        estado
            .cursor
            .set_char_range(Some(CCursorRange::two(CCursor::new(a), CCursor::new(b))));
        TextEdit::store_state(ctx, e.origem, estado);
    }
    ctx.memory_mut(|m| m.request_focus(e.foco_retorno.unwrap_or(e.origem)));
    ctx.request_repaint();
}

fn escolher(ctx: &Context, e: &mut Estado, indice: usize) -> Option<InsercaoUnicode> {
    let linha = e.linhas.get(indice)?.clone();
    if !linha.inserivel {
        e.aviso = Some(
            t(
                &e.config.locale,
                "Este campo não aceita formatos invisíveis nem marcas combinantes.",
                "This field does not accept invisible formats or combining marks.",
            )
            .to_owned(),
        );
        return None;
    }
    travar(&memoria_compartilhada(ctx)).registrar_uso(&linha.item.texto, e.config.historico);
    e.aberto = false;
    devolver_ao_campo(ctx, e);
    Some(InsercaoUnicode {
        texto: linha.item.texto.clone(),
        origem: e.origem,
        item: Arc::clone(&linha.item),
        destino: e.config.destino.clone(),
        selecao_original: e.selecao_original,
        foco_na_abertura: e.foco_retorno,
    })
}

fn alternar_favorito(ctx: &Context, e: &mut Estado) {
    let Some(linha) = e.linhas.get(e.selecionado) else {
        return;
    };
    let texto = linha.item.texto.clone();
    if travar(&memoria_compartilhada(ctx))
        .alternar_favorito(&texto, e.config.historico)
        .is_some()
    {
        e.versao_memoria = e.versao_memoria.wrapping_add(1);
    }
}

fn ir_para_zona(ctx: &Context, e: &mut Estado, zona: Zona) {
    e.zona = zona;
    e.foco_pendente = Some(zona);
    ctx.memory_mut(|m| m.request_focus(zona.id()));
}

fn trocar_aba(e: &mut Estado, delta: isize, rtl: bool) {
    let abas = e.config.abas();
    if abas.is_empty() {
        return;
    }
    let passo = if rtl { -delta } else { delta };
    let atual = abas.iter().position(|a| *a == e.aba).unwrap_or(0) as isize;
    e.aba = abas[(atual + passo).rem_euclid(abas.len() as isize) as usize];
}

/// Teclas do quadro, antes de desenhar os widgets. Devolve `Some(None)` se fechou.
fn tratar_teclas(ctx: &Context, e: &mut Estado, rtl: bool) -> Option<Option<InsercaoUnicode>> {
    for ev in ctx.input(|i| i.events.clone()) {
        if let Event::Ime(ime) = ev {
            match ime {
                ImeEvent::Preedit { text, .. } => e.ime_ativo = !text.is_empty(),
                ImeEvent::Commit(_) => e.ime_ativo = false,
                _ => {}
            }
        }
    }
    // Zona pelo foco real, se for uma das nossas.
    if let Some(f) = ctx.memory(|m| m.focused())
        && let Some(z) = Zona::ORDEM.iter().copied().find(|z| z.id() == f)
    {
        e.zona = z;
    }
    if e.ime_ativo {
        return None;
    }
    let tecla = |ctx: &Context, mods: Modifiers, k: Key| ctx.input_mut(|i| i.consume_key(mods, k));
    if tecla(ctx, Modifiers::NONE, Key::Escape) {
        e.aberto = false;
        devolver_ao_campo(ctx, e);
        return Some(None);
    }
    // Shift+Tab antes: um `Modifiers::NONE` também casaria com Shift+Tab.
    if tecla(ctx, Modifiers::SHIFT, Key::Tab) {
        ir_para_zona(ctx, e, e.zona.deslocada(-1));
    } else if tecla(ctx, Modifiers::NONE, Key::Tab) {
        ir_para_zona(ctx, e, e.zona.deslocada(1));
    }
    if tecla(ctx, Modifiers::NONE, Key::Enter) {
        let i = e.selecionado;
        if let Some(ins) = escolher(ctx, e, i) {
            return Some(Some(ins));
        }
    }
    let cols = isize::try_from(e.colunas.max(1)).unwrap_or(1);
    let (esq, dir) = if rtl { (1, -1) } else { (-1, 1) };
    match e.zona {
        Zona::Busca | Zona::Grade => {
            if tecla(ctx, Modifiers::NONE, Key::ArrowDown) {
                mover(e, cols);
            }
            if tecla(ctx, Modifiers::NONE, Key::ArrowUp) {
                mover(e, -cols);
            }
            if e.zona == Zona::Grade {
                if tecla(ctx, Modifiers::NONE, Key::ArrowRight) {
                    mover(e, dir);
                }
                if tecla(ctx, Modifiers::NONE, Key::ArrowLeft) {
                    mover(e, esq);
                }
                let pagina = cols * LINHAS_VISIVEIS as isize;
                if tecla(ctx, Modifiers::NONE, Key::PageDown) {
                    mover(e, pagina);
                }
                if tecla(ctx, Modifiers::NONE, Key::PageUp) {
                    mover(e, -pagina);
                }
                if tecla(ctx, Modifiers::NONE, Key::Home) {
                    mover(e, isize::MIN / 2);
                }
                if tecla(ctx, Modifiers::NONE, Key::End) {
                    mover(e, isize::MAX / 2);
                }
            }
        }
        Zona::Abas => {
            if tecla(ctx, Modifiers::NONE, Key::ArrowRight) {
                trocar_aba(e, 1, rtl);
            }
            if tecla(ctx, Modifiers::NONE, Key::ArrowLeft) {
                trocar_aba(e, -1, rtl);
            }
            if tecla(ctx, Modifiers::NONE, Key::ArrowDown) {
                ir_para_zona(ctx, e, Zona::Grade);
            }
        }
        Zona::Detalhe => {
            if tecla(ctx, Modifiers::NONE, Key::Space) {
                alternar_favorito(ctx, e);
            }
            if tecla(ctx, Modifiers::NONE, Key::ArrowUp) {
                ir_para_zona(ctx, e, Zona::Grade);
            }
        }
    }
    None
}

// -- desenho --------------------------------------------------------------------------------

/// A tecla da memória temporária do `Context` com o topo da barra de status (a casca grava a
/// cada quadro). Sem ela, o balão usa a janela inteira.
fn id_limite_inferior() -> Id {
    Id::new("bancada.seletor_unicode.limite_inferior")
}

/// Informa o `y` até onde um balão pode descer (o topo da barra de status). A casca chama a
/// cada quadro depois de montar a barra; um app sem a casca não precisa chamar.
pub(crate) fn definir_limite_inferior(ctx: &Context, y: f32) {
    ctx.data_mut(|d| d.insert_temp(id_limite_inferior(), y));
}

/// A área onde o balão cabe: a janela, menos a barra de status embaixo.
fn area_do_balao(ctx: &Context) -> Rect {
    let tela = ctx.content_rect();
    let limite = ctx
        .data(|d| d.get_temp::<f32>(id_limite_inferior()))
        .filter(|y| y.is_finite() && *y > tela.top())
        .map_or(tela.bottom(), |y| y.min(tela.bottom()));
    Rect::from_min_max(tela.min, pos2(tela.right(), limite))
}

fn posicao_do_balao(ctx: &Context, ancora: Rect, altura: f32) -> egui::Pos2 {
    posicao_na_area(area_do_balao(ctx), ancora, altura)
}

/// Abaixo da âncora se couber em `tela`; senão acima dela; senão colado na borda de baixo.
fn posicao_na_area(tela: Rect, ancora: Rect, altura: f32) -> egui::Pos2 {
    let folga = 4.0;
    let abaixo = ancora.left_bottom() + vec2(0.0, folga);
    let mut x = abaixo.x;
    if x + LARGURA + 16.0 > tela.right() {
        x = (tela.right() - LARGURA - 16.0).max(tela.left());
    }
    let y = if abaixo.y + altura > tela.bottom() && ancora.top() - folga - altura >= tela.top() {
        ancora.top() - folga - altura
    } else {
        abaixo.y.min((tela.bottom() - altura).max(tela.top()))
    };
    pos2(x, y)
}

fn anel(ui: &Ui, rect: Rect, cores: &Cores) {
    ui.painter().rect_stroke(
        rect.expand(1.0),
        CornerRadius::same(RAIO),
        Stroke::new(2.0, cores.anel_de_foco),
        StrokeKind::Outside,
    );
}

fn filtro_de_zona(ctx: &Context, id: Id) {
    ctx.memory_mut(|m| {
        m.set_focus_lock_filter(
            id,
            EventFilter {
                tab: true,
                horizontal_arrows: true,
                vertical_arrows: true,
                escape: true,
            },
        );
    });
}

fn desenhar_abas(ui: &mut Ui, e: &mut Estado, cores: &Cores) {
    let locale = e.config.locale.clone();
    let foco = ui.ctx().memory(|m| m.has_focus(id_abas()));
    let resposta = ui
        .horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 2.0);
            for aba in e.config.abas() {
                let rotulo = aba.rotulo(&locale);
                let fonte = FontId::proportional(12.0);
                let galley = ui
                    .painter()
                    .layout_no_wrap(rotulo.to_owned(), fonte, cores.tinta);
                let tam = vec2(galley.size().x + 14.0, 24.0);
                let (rect, r) = ui.allocate_exact_size(tam, Sense::CLICK);
                let ativa = aba == e.aba;
                let fundo = if ativa {
                    cores.destaque_sutil
                } else if r.hovered() {
                    cores.superficie_3
                } else {
                    Color32::TRANSPARENT
                };
                ui.painter().rect_filled(rect, CornerRadius::same(4), fundo);
                let cor = if ativa {
                    cores.tinta
                } else {
                    cores.tinta_suave
                };
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    rotulo,
                    FontId::proportional(12.0),
                    cor,
                );
                if ativa {
                    let base = rect.left_bottom() + vec2(5.0, -1.0);
                    ui.painter().line_segment(
                        [base, pos2(rect.right() - 5.0, base.y)],
                        Stroke::new(2.0, cores.destaque),
                    );
                    if foco {
                        anel(ui, rect, cores);
                    }
                }
                r.widget_info(|| {
                    WidgetInfo::selected(WidgetType::SelectableLabel, true, ativa, rotulo)
                });
                if r.clicked() {
                    e.aba = aba;
                    e.zona = Zona::Abas;
                    ui.ctx().memory_mut(|m| m.request_focus(id_abas()));
                }
            }
        })
        .response;
    let r = ui.interact(resposta.rect, id_abas(), Sense::focusable_noninteractive());
    r.widget_info(|| {
        WidgetInfo::labeled(
            WidgetType::RadioGroup,
            true,
            t(&locale, "Categorias", "Categories"),
        )
    });
    filtro_de_zona(ui.ctx(), id_abas());
}

/// A família com que a amostra se desenha, ou `None` se vira o código (veja
/// [`familia_que_desenha`]).
fn familia_da_amostra(ui: &Ui, item: &Item, amostra: &str) -> Option<FontFamily> {
    if item.invisivel {
        None
    } else if e_texto_do_app(item) {
        Some(FontFamily::Proportional)
    } else {
        familia_que_desenha(ui.ctx(), amostra)
    }
}

fn desenhar_grade(ui: &mut Ui, e: &mut Estado, cores: &Cores, rtl: bool) {
    let total = e.linhas.len();
    let foco = ui.ctx().memory(|m| m.has_focus(id_grade()));
    let locale = e.config.locale.clone();
    if total == 0 {
        let msg = if e.consulta.trim().is_empty()
            && matches!(e.aba, Categoria::Recentes | Categoria::Favoritos)
        {
            t(
                &locale,
                "Nada aqui ainda. O que você inserir ou favoritar aparece nesta aba.",
                "Nothing here yet. What you insert or favorite shows up in this tab.",
            )
        } else {
            t(&locale, "Nenhum resultado.", "No results.")
        };
        let (rect, r) = ui.allocate_exact_size(
            vec2(LARGURA - 16.0, CELULA * LINHAS_VISIVEIS as f32),
            Sense::focusable_noninteractive(),
        );
        ui.painter().text(
            rect.center(),
            Align2::CENTER_CENTER,
            msg,
            FontId::proportional(13.0),
            cores.tinta_suave,
        );
        ui.interact(rect, id_grade(), Sense::focusable_noninteractive());
        r.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, msg));
        filtro_de_zona(ui.ctx(), id_grade());
        return;
    }
    let altura = CELULA * LINHAS_VISIVEIS as f32;
    let mut area = ScrollArea::vertical()
        .id_salt("bancada.seletor_unicode.rolagem")
        .max_height(altura)
        .min_scrolled_height(altura)
        .auto_shrink([false, false]);
    if e.rolar_para_selecao {
        let cols = e.colunas.max(1);
        let linha = e.selecionado / cols;
        let topo = linha as f32 * CELULA;
        let mut off = e.deslocamento;
        if topo < off {
            off = topo;
        } else if topo + CELULA > off + altura {
            off = topo + CELULA - altura;
        }
        area = area.vertical_scroll_offset(off);
        e.rolar_para_selecao = false;
    }
    let mut clique: Option<(usize, bool)> = None;
    let selecionado = e.selecionado;
    let mut colunas = e.colunas;
    let linhas_ref = &e.linhas;
    let saida = ui.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
        let largura = (ui.available_width() - 12.0).max(CELULA);
        let cols = ((largura / CELULA).floor() as usize).max(1);
        colunas = cols;
        let n_linhas = total.div_ceil(cols);
        area.show_rows(ui, CELULA, n_linhas, |ui, faixa| {
            for linha in faixa {
                let (linha_rect, _) =
                    ui.allocate_exact_size(vec2(cols as f32 * CELULA, CELULA), Sense::hover());
                for col in 0..cols {
                    let idx = linha * cols + col;
                    let Some(l) = linhas_ref.get(idx) else { break };
                    let x = if rtl {
                        linha_rect.right() - (col as f32 + 1.0) * CELULA
                    } else {
                        linha_rect.left() + col as f32 * CELULA
                    };
                    let rect = Rect::from_min_size(pos2(x, linha_rect.top()), vec2(CELULA, CELULA))
                        .shrink(1.0);
                    let r = ui.interact(
                        rect,
                        Id::new(("bancada.seletor_unicode.celula", idx)),
                        Sense::CLICK,
                    );
                    let ativo = idx == selecionado;
                    let fundo = if ativo {
                        if foco {
                            cores.destaque
                        } else {
                            cores.destaque_sutil
                        }
                    } else if r.hovered() {
                        cores.superficie_3
                    } else {
                        cores.superficie_2
                    };
                    ui.painter().rect_filled(rect, CornerRadius::same(4), fundo);
                    let cor = if ativo && foco {
                        cores.sobre_destaque
                    } else {
                        cores.tinta
                    };
                    let amostra = l.item.amostra();
                    let do_app = e_texto_do_app(&l.item);
                    let familia = familia_da_amostra(ui, &l.item, &amostra);
                    if let Some(familia) = familia {
                        let ajustado = texto_ajustado(ui, rect, &amostra, familia, 20.0, 11.0, cor);
                        if ajustado || do_app {
                            r.clone().on_hover_text(format!(
                                "{}\n{}",
                                l.item.texto,
                                l.item.nome_para(&locale)
                            ));
                        }
                    } else {
                        let codigo = if l.item.invisivel {
                            sigla_invisivel(&l.item)
                        } else {
                            format!("{:X}", l.item.codigos.first().copied().unwrap_or(0))
                        };
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            codigo,
                            FontId::monospace(9.0),
                            cor,
                        );
                    }
                    if !l.inserivel {
                        ui.painter().rect_stroke(
                            rect,
                            CornerRadius::same(4),
                            Stroke::new(1.0, cores.borda_forte),
                            StrokeKind::Inside,
                        );
                    }
                    if ativo && foco {
                        anel(ui, rect, cores);
                    }
                    if r.clicked() {
                        clique = Some((idx, false));
                    }
                    if r.double_clicked() {
                        clique = Some((idx, true));
                    }
                }
            }
        })
    });
    e.colunas = colunas;
    e.deslocamento = saida.inner.state.offset.y;
    let rect_grade = saida.inner.inner_rect;
    let r = ui.interact(rect_grade, id_grade(), Sense::focusable_noninteractive());
    let atual = e.linhas.get(e.selecionado).map(|l| l.item.clone());
    r.widget_info(|| {
        let descricao = atual.as_ref().map_or_else(String::new, |it| {
            format!(
                "{}, {}, {}, {} {} {} {}",
                e.aba.rotulo(&locale),
                it.nome_para(&locale),
                codigos_ou_trecho(it),
                t(&locale, "item", "item"),
                e.selecionado + 1,
                t(&locale, "de", "of"),
                total
            )
        });
        WidgetInfo::labeled(WidgetType::Other, true, descricao)
    });
    filtro_de_zona(ui.ctx(), id_grade());
    if let Some((idx, duplo)) = clique {
        e.selecionado = idx;
        e.zona = Zona::Grade;
        ui.ctx().memory_mut(|m| m.request_focus(id_grade()));
        if duplo {
            e.inserir_pendente = Some(idx);
        }
    }
}

/// O trecho de um item do app (mais de um grafema), cortado com reticências a `max` caracteres.
fn trecho(texto: &str, max: usize) -> String {
    if texto.chars().count() <= max {
        return texto.to_owned();
    }
    let mut s: String = texto.chars().take(max.saturating_sub(1)).collect();
    s.push('…');
    s
}

/// O item é um texto do app (por exemplo `sqrt(x)`) e não um único grafema Unicode? Então os
/// códigos Unicode não o descrevem: o detalhe mostra o trecho e o nome.
fn e_texto_do_app(item: &Item) -> bool {
    matches!(item.fonte, Fonte::App { .. }) && !eh_grafema_unico(&item.texto)
}

/// O que identifica o item na linha do detalhe e na acessibilidade: os códigos Unicode, ou o
/// trecho de texto para itens compostos do app.
fn codigos_ou_trecho(item: &Item) -> String {
    if e_texto_do_app(item) {
        format!("\u{201C}{}\u{201D}", trecho(&item.texto, 24))
    } else {
        item.rotulo_codigos()
    }
}

/// Tamanho da fonte para um texto de largura `natural` (no tamanho `base`) caber em `max`:
/// reduz proporcionalmente, sem passar de `minimo`. Se nem assim cabe, o chamador corta.
fn tamanho_ajustado(natural: f32, max: f32, base: f32, minimo: f32) -> f32 {
    if natural <= max || natural <= 0.0 {
        base
    } else {
        (base * max / natural).clamp(minimo, base)
    }
}

/// Desenha `texto` centrado em `rect`, num tamanho que caiba (de `base` até `minimo`); se ainda
/// não cabe, corta com reticências. Nada sai de `rect`. Devolve `true` se mudou o tamanho ou
/// cortou (a dica deve então mostrar o texto inteiro).
fn texto_ajustado(
    ui: &Ui,
    rect: Rect,
    texto: &str,
    familia: FontFamily,
    base: f32,
    minimo: f32,
    cor: Color32,
) -> bool {
    let max = (rect.width() - 4.0).max(1.0);
    let natural = ui
        .painter()
        .layout_no_wrap(texto.to_owned(), FontId::new(base, familia.clone()), cor)
        .size()
        .x;
    let tamanho = tamanho_ajustado(natural, max, base, minimo);
    let mut job = egui::text::LayoutJob::simple_singleline(
        texto.to_owned(),
        FontId::new(tamanho, familia),
        cor,
    );
    job.wrap = egui::text::TextWrapping {
        max_width: max,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('…'),
    };
    let galley = ui.painter().layout_job(job);
    let pos = rect.center() - galley.size() / 2.0;
    ui.painter().with_clip_rect(rect).galley(pos, galley, cor);
    natural > max
}

fn sigla_invisivel(item: &Item) -> String {
    let c = item.codigos.first().copied().unwrap_or(0);
    format!("{c:04X}")
}

fn desenhar_detalhe(ui: &mut Ui, e: &mut Estado, cores: &Cores, memoria: &Memoria) {
    let locale = e.config.locale.clone();
    let foco = ui.ctx().memory(|m| m.has_focus(id_detalhe()));
    let area = ui.scope(|ui| {
        ui.horizontal(|ui| {
            let Some(linha) = e.linhas.get(e.selecionado).cloned() else {
                ui.label(
                    egui::RichText::new(t(
                        &locale,
                        "Nenhum item selecionado.",
                        "No item selected.",
                    ))
                    .color(cores.tinta_suave),
                );
                return;
            };
            let item = &linha.item;
            let (amostra_rect, _) = ui.allocate_exact_size(vec2(48.0, 48.0), Sense::hover());
            ui.painter()
                .rect_filled(amostra_rect, CornerRadius::same(4), cores.superficie_2);
            let amostra = item.amostra();
            let familia = familia_da_amostra(ui, item, &amostra);
            if item.invisivel {
                ui.painter().text(
                    amostra_rect.center(),
                    Align2::CENTER_CENTER,
                    amostra,
                    FontId::proportional(11.0),
                    cores.tinta,
                );
            } else if let Some(familia) = familia {
                texto_ajustado(ui, amostra_rect, &amostra, familia, 28.0, 11.0, cores.tinta);
            } else {
                ui.painter().text(
                    amostra_rect.center(),
                    Align2::CENTER_CENTER,
                    item.rotulo_codigos(),
                    FontId::monospace(10.0),
                    cores.tinta,
                );
            }
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(item.nome_para(&locale))
                            .strong()
                            .color(cores.tinta),
                    )
                    .truncate(),
                );
                let mut linha2 =
                    format!("{}  ·  {}", codigos_ou_trecho(item), item.rotulo(&locale));
                let ap = item.apresentacao.rotulo(&locale);
                if !ap.is_empty() {
                    linha2.push_str("  ·  ");
                    linha2.push_str(ap);
                }
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(linha2)
                            .size(11.0)
                            .color(cores.tinta_suave),
                    )
                    .truncate(),
                );
                if let Fonte::App { provedor, .. } = &item.fonte {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} {provedor}",
                            t(&locale, "Item do app:", "App item:")
                        ))
                        .size(11.0)
                        .color(cores.tinta_suave),
                    );
                }
                if !linha.inserivel {
                    ui.label(
                        egui::RichText::new(t(
                            &locale,
                            "Invisível ou combinante: este campo não o aceita.",
                            "Invisible or combining: this field does not accept it.",
                        ))
                        .size(11.0)
                        .color(cores.aviso),
                    );
                } else if item.invisivel_ou_combinante {
                    ui.label(
                        egui::RichText::new(t(
                            &locale,
                            "Invisível ou combinante: Enter insere por escolha explícita.",
                            "Invisible or combining: Enter inserts by explicit choice.",
                        ))
                        .size(11.0)
                        .color(cores.tinta_suave),
                    );
                }
                if let Some(aviso) = &e.aviso {
                    ui.label(egui::RichText::new(aviso).size(11.0).color(cores.aviso));
                }
            });
            let favorito = memoria.eh_favorito(&item.texto);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let rotulo = if favorito {
                    t(&locale, "★ Favorito", "★ Favorite")
                } else {
                    t(&locale, "☆ Favorito", "☆ Favorite")
                };
                let r = ui.add(egui::Button::new(rotulo).sense(Sense::CLICK));
                if r.clicked() {
                    alternar_favorito(ui.ctx(), e);
                }
            });
        });
    });
    let r = ui.interact(
        area.response.rect,
        id_detalhe(),
        Sense::focusable_noninteractive(),
    );
    let atual = e.linhas.get(e.selecionado).map(|l| l.item.clone());
    r.widget_info(|| {
        let d = atual.as_ref().map_or_else(String::new, |it| {
            format!(
                "{}: {}, {}, {}",
                t(&locale, "Detalhe", "Details"),
                it.nome_para(&locale),
                codigos_ou_trecho(it),
                it.rotulo(&locale)
            )
        });
        WidgetInfo::labeled(WidgetType::Other, true, d)
    });
    if foco {
        anel(ui, area.response.rect, cores);
    }
    filtro_de_zona(ui.ctx(), id_detalhe());
}

fn desenhar(ui: &mut Ui, e: &mut Estado, cores: &Cores, rtl: bool, memoria: &Memoria) {
    let locale = e.config.locale.clone();
    ui.set_width(LARGURA - 16.0);
    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
    // Busca.
    ui.horizontal(|ui| {
        let largura = ui.available_width() - 74.0;
        let dica = t(
            &locale,
            "Buscar símbolo, emoji ou U+código",
            "Search symbol, emoji or U+code",
        );
        let r = ui.add_sized(
            [largura.max(120.0), 28.0],
            TextEdit::singleline(&mut e.consulta)
                .id(id_busca())
                .hint_text(dica),
        );
        r.widget_info(|| WidgetInfo::labeled(WidgetType::TextEdit, true, dica));
        if e.foco_pendente == Some(Zona::Busca) {
            r.request_focus();
            e.foco_pendente = None;
        }
        filtro_de_zona(ui.ctx(), id_busca());
        let rotulo = t(&locale, "Só esta aba", "This tab only");
        ui.add(egui::Checkbox::new(
            &mut e.so_aba,
            egui::RichText::new(rotulo).size(11.0),
        ))
        .on_hover_text(t(
            &locale,
            "Restringe a busca à aba ativa",
            "Limits search to the active tab",
        ));
    });
    desenhar_abas(ui, e, cores);
    desenhar_grade(ui, e, cores, rtl);
    ui.separator();
    desenhar_detalhe(ui, e, cores, memoria);
}

/// Desenha o seletor, se aberto, e devolve a escolha uma vez. Chame a cada quadro, depois de
/// desenhar o app (e de [`abrir_seletor_unicode`], se for o caso).
///
/// Devolve `None` se fechado, se nada foi escolhido neste quadro, ou se o usuário fechou com
/// Escape ou clicando fora. O foco volta ao campo de origem ao escolher e ao fechar com Escape.
pub fn seletor_unicode(ctx: &Context) -> Option<InsercaoUnicode> {
    let compartilhado = estado_do(ctx)?;
    let mut guarda = travar(&compartilhado);
    let e: &mut Estado = &mut guarda;
    if !e.aberto {
        return None;
    }
    let cores = Cores::do_contexto(ctx);
    let rtl = locale_rtl(&e.config.locale);

    if !Indice::embutido_pronto() {
        aquecer_em_segundo_plano(e);
        desenhar_carregando(ctx, e, &cores);
        ctx.request_repaint_after(std::time::Duration::from_millis(30));
        return None;
    }
    let indice = Indice::embutido();
    let memoria_arc = memoria_compartilhada(ctx);

    {
        let m = travar(&memoria_arc).clone();
        recarregar(e, ctx, indice, &m);
    }
    if let Some(resultado) = tratar_teclas(ctx, e, rtl) {
        return resultado;
    }
    {
        let m = travar(&memoria_arc).clone();
        recarregar(e, ctx, indice, &m);
    }
    if let Some(z) = e.foco_pendente.take() {
        if z != Zona::Busca {
            ctx.memory_mut(|m| m.request_focus(z.id()));
        } else {
            e.foco_pendente = Some(Zona::Busca);
        }
    }

    let memoria = travar(&memoria_arc).clone();
    let altura_estimada = 28.0 + 56.0 + CELULA * LINHAS_VISIVEIS as f32 + 80.0 + 40.0;
    let pos = posicao_do_balao(ctx, e.ancora, altura_estimada);
    let ancora = e.ancora;
    let moldura = Frame::new()
        .fill(cores.superficie_1)
        .stroke(Stroke::new(1.0, cores.borda_forte))
        .corner_radius(CornerRadius::same(RAIO))
        .inner_margin(Margin::same(8))
        .shadow(egui::epaint::Shadow {
            offset: [0, 4],
            blur: 12,
            spread: 0,
            color: cores.veu,
        });
    let saida = Area::new(id_area())
        .order(Order::Foreground)
        .fixed_pos(pos)
        .constrain_to(area_do_balao(ctx))
        .show(ctx, |ui| {
            moldura.show(ui, |ui| desenhar(ui, e, &cores, rtl, &memoria));
        });

    // Duplo clique numa célula insere.
    if let Some(i) = e.inserir_pendente.take()
        && let Some(ins) = escolher(ctx, e, i)
    {
        return Some(ins);
    }
    // Clique fora fecha (sem tirar o foco de onde o clique o pôs).
    let clique_fora = saida.response.clicked_elsewhere()
        && !ctx
            .input(|i| i.pointer.interact_pos())
            .is_some_and(|p| ancora.contains(p));
    if clique_fora {
        e.aberto = false;
    }
    None
}

fn aquecer_em_segundo_plano(e: &mut Estado) {
    if e.carregando_iniciado {
        return;
    }
    e.carregando_iniciado = true;
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::thread::spawn(Indice::aquecer);
    }
    #[cfg(target_arch = "wasm32")]
    {
        Indice::aquecer();
    }
}

fn desenhar_carregando(ctx: &Context, e: &Estado, cores: &Cores) {
    let pos = posicao_do_balao(ctx, e.ancora, 80.0);
    Area::new(id_area())
        .order(Order::Foreground)
        .fixed_pos(pos)
        .show(ctx, |ui| {
            Frame::new()
                .fill(cores.superficie_1)
                .stroke(Stroke::new(1.0, cores.borda_forte))
                .corner_radius(CornerRadius::same(RAIO))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(t(
                            &e.config.locale,
                            "Carregando o índice de caracteres…",
                            "Loading the character index…",
                        ))
                        .color(cores.tinta_suave),
                    );
                });
        });
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn sequencias_emoji_que_exigem_shaping_sao_reconhecidas() {
        let indice = Indice::embutido();
        let item = |texto: &str| {
            indice
                .por_texto(texto)
                .unwrap_or_else(|| panic!("fora do índice: {texto:?}"))
        };
        for composto in [
            "🇧🇷", // bandeira: dois indicadores regionais
            "👨‍👩‍👧", // ZWJ
            "👍🏽", // modificador de tom de pele
            "1️⃣", // keycap
            "🏴󠁧󠁢󠁥󠁮󠁧󠁿", // tag sequence
        ] {
            assert!(emoji_de_sequencia(&item(composto)), "{composto:?}");
        }
        for simples in ["😀", "❤️", "👍", "🏽", "∮"] {
            assert!(!emoji_de_sequencia(&item(simples)), "{simples:?}");
        }
        let mut sempre = |_: &str| true;
        assert!(!item_desenhavel(&item("🇧🇷"), &mut sempre));
        assert!(item_desenhavel(&item("😀"), &mut sempre));
    }

    #[test]
    fn so_com_glifo_esconde_o_que_nenhuma_fonte_desenha() {
        let ctx = Context::default();
        let mut saida = ctx.run_ui(egui::RawInput::default(), |_| {});
        saida.textures_delta.clear();
        assert!(bancada_unicode::ConfigSeletor::math().so_com_glifo);
        assert!(!bancada_unicode::ConfigSeletor::default().so_com_glifo);
        let mut tem = |t: &str| alguma_fonte_desenha(&ctx, t);
        assert!(
            item_desenhavel(&item_do_app("a"), &mut tem),
            "app passa sempre"
        );
        let mut unicode = item_do_app("α");
        unicode.fonte = Fonte::Unicode;
        assert!(item_desenhavel(&unicode, &mut tem), "grego tem glifo");
        // U+0606 (raiz cúbica árabe-índica) não tem glifo nas fontes padrão do egui.
        let mut sem = item_do_app("\u{0606}");
        sem.fonte = Fonte::Unicode;
        assert!(!alguma_fonte_desenha(&ctx, "\u{0606}"));
        assert!(!item_desenhavel(&sem, &mut tem), "sem glifo some");
        // Seletor de variação e junção não entram na conta.
        let mut emoji = item_do_app("a\u{FE0F}\u{200D}");
        emoji.fonte = Fonte::Unicode;
        assert!(item_desenhavel(&emoji, &mut tem));
    }

    fn tela() -> Rect {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 700.0))
    }

    #[test]
    fn balao_abre_para_cima_quando_nao_cabe_acima_da_barra_de_status() {
        // Janela de 700, barra de status a partir de 676: a âncora em 400 deixaria o balão
        // (altura 300) descer até 704 e cobrir a barra.
        let util = Rect::from_min_max(tela().min, pos2(1000.0, 676.0));
        let ancora = Rect::from_min_size(pos2(100.0, 380.0), vec2(200.0, 20.0));
        let p = posicao_na_area(util, ancora, 300.0);
        assert!(p.y + 300.0 <= util.bottom(), "não passa do limite: {p:?}");
        assert!(p.y < ancora.top(), "abriu para cima da âncora");
        // Sem o limite (janela inteira) ele cabe embaixo.
        let p = posicao_na_area(tela(), ancora, 280.0);
        assert!(p.y > ancora.bottom());
    }

    #[test]
    fn area_do_balao_para_no_topo_da_barra_de_status() {
        let ctx = Context::default();
        let mut saida = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(tela()),
                ..egui::RawInput::default()
            },
            |_| {},
        );
        saida.textures_delta.clear();
        assert!((area_do_balao(&ctx).bottom() - 700.0).abs() < f32::EPSILON);
        definir_limite_inferior(&ctx, 676.0);
        assert!((area_do_balao(&ctx).bottom() - 676.0).abs() < f32::EPSILON);
    }

    fn item_do_app(texto: &str) -> Item {
        let mut it = Item {
            texto: texto.to_owned(),
            codigos: texto.chars().map(u32::from).collect(),
            nome: "Raiz quadrada".to_owned(),
            nome_pt: None,
            nome_en: None,
            categoria: Categoria::Simbolos,
            tambem_em: vec![],
            bloco: String::new(),
            escrita: String::new(),
            grupo: String::new(),
            aliases: vec![],
            palavras_chave: vec![],
            eh_emoji: false,
            apresentacao: Apresentacao::Neutra,
            invisivel_ou_combinante: false,
            invisivel: false,
            combinante: false,
            fonte: Fonte::App {
                provedor: "app".to_owned(),
                id: "x".to_owned(),
            },
        };
        it.texto = texto.to_owned();
        it
    }

    #[test]
    fn fonte_reduz_ate_o_minimo_e_nao_cresce() {
        assert_eq!(tamanho_ajustado(10.0, 32.0, 20.0, 11.0), 20.0);
        assert_eq!(
            tamanho_ajustado(64.0, 32.0, 20.0, 11.0),
            11.0,
            "limitada ao mínimo"
        );
        let t = tamanho_ajustado(40.0, 32.0, 20.0, 11.0);
        assert!((t - 16.0).abs() < 1e-4);
    }

    #[test]
    fn item_composto_do_app_mostra_o_trecho_e_nao_os_codigos() {
        let it = item_do_app("sqrt(x)");
        assert!(e_texto_do_app(&it));
        let r = codigos_ou_trecho(&it);
        assert!(r.contains("sqrt(x)") && !r.contains("U+"), "{r}");
        let longo = item_do_app(&"a".repeat(60));
        assert!(codigos_ou_trecho(&longo).contains('…'));
        // um único caractere do app, ou do Unicode, segue com os códigos
        assert!(!e_texto_do_app(&item_do_app("∑")));
        assert_eq!(codigos_ou_trecho(&item_do_app("∑")), "U+2211");
    }
}
