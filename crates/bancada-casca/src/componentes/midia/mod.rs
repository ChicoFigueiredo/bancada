//! Inventário §6 do Design System — família `midia` ("Edição e mídia"), pensada para os apps
//! piloto: o notebook matemático (Math Derive), a partitura com transporte de áudio/MIDI
//! (Piano-Tutor), o tabuleiro e a análise (Chess-Studio) e as finanças (Seu-Bolso-Feliz).
//!
//! Componentes (todos imediatos: o app é dono do estado, o componente desenha e devolve um
//! evento **atômico**, que o app empilha no desfazer):
//!
//! - [`CelulaNotebook`] — gabarito de célula de notebook (gutter com número/estado, entrada
//!   mono, saída, ações ao hover/foco; Shift+Enter, Ctrl+Enter, Esc).
//! - [`alternador_de_representacao`] — "Fórmula | Gráfico | Tabela", grupo segmentado compacto;
//!   [`BuffersPorVista`] guarda o buffer de cada vista.
//! - [`GradeEditavel`] — planilha simples (Enter/F2 edita, Tab/setas movem, Esc cancela).
//! - [`regua_de_zoom`] — régua horizontal com marcas, zoom por Ctrl+roda e controle −/+/100 %,
//!   pan por arraste; o estado é [`Vista`].
//! - [`canvas`], [`toolbar_do_canvas`] e [`lista_de_camadas`] — área de desenho com grade,
//!   encaixe, edição por teclado e a lista de camadas (visível, bloqueada, renomear, reordenar).
//! - [`controles_de_transporte`] e [`scrubber`] — tocar/pausar, parar, gravar, voltar ao início,
//!   loop, andamento (BPM) e tempo `mm:ss.cc`; posição, marcadores e região de loop.
//!
//! Tokens: semânticos (`color-canvas`, `color-surface-*`, `color-control-*`,
//! `color-selection-active`, `color-focus`, `color-text-*`, `color-border-*`) e os de componente
//! que existem (`cell-*`, `ruler-*`, `transport-*`, `scrubber-buffer`, `table-*`, `segmented-*`,
//! `field-*`, `button-*`). Nenhuma cor literal.

mod alternador;
mod canvas;
mod comum;
mod grade;
mod notebook;
mod regua;
mod transporte;

pub use alternador::{
    BuffersPorVista, EventoAlternador, Representacao, alternador_de_representacao,
};
pub use canvas::{
    Camada, ConfigCanvas, EstadoCanvas, EventoCamada, EventoCanvas, EventoToolbarCanvas,
    RotulosCamadas, RotulosToolbarCanvas, Transformacao, canvas, lista_de_camadas,
    toolbar_do_canvas,
};
pub use comum::{FaseDoGesto, Glifo, RespostaMidia};
pub use grade::{
    AlinhamentoColuna, ColunaGrade, EstadoGrade, EventoGrade, GradeEditavel, RotulosGrade,
};
pub use notebook::{
    CelulaNotebook, ConfigMoldura, EstadoCelula, EventoCelula, RotulosCelula, cor_da_saida,
    editar_celula, focar_celula, id_entrada_celula, inserir_na_celula, largura_da_margem_celula,
    largura_da_margem_com, pintar_fundo_celula, pintar_margem_celula, pintar_margem_celula_com,
    reservar_fundo_celula,
};
pub use regua::{
    ConfigRegua, EventoRegua, RotulosRegua, Vista, Vista2D, regua_de_zoom,
    regua_de_zoom_com_rotulos,
};
pub use transporte::{
    ConfigScrubber, ConfigTransporte, EstadoTransporte, EventoScrubber, EventoTransporte, Marcador,
    RotulosTransporte, controles_de_transporte, formatar_tempo, scrubber,
};
