//! Página da galeria: família `entrada` (campos, números, datas, escolhas, faixas e cor).

use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::entrada::{
    Campo, Data, Hora, Limites, PedidoDeCaminho, TipoCaminho, Triestado, aplicar_mascara, busca,
    caixa_triestado, campo_caminho, campo_mascarado, campo_numero, deslizante, desmascarar,
    grupo_radio, interruptor, intervalo, seletor_de_cor,
};
use bancada_casca::componentes::seletor_unicode::{
    ConfigSeletor, abrir_seletor_unicode, inserir_no_campo, inserir_no_campo_por_id,
    seletor_unicode,
};
use bancada_casca::componentes::{
    botao_de_simbolos, botao_de_simbolos_em, largura_do_botao_de_simbolos,
};
use bancada_casca::egui;

const TEXTO_LONGO: &str = "Um texto bem mais comprido do que a largura do campo, para mostrar o \
    comportamento de overflow: o campo rola horizontalmente e o cursor segue a digitação.";

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Campo de texto (simples, multilinha, senha)",
        api: "componentes::entrada::Campo::{simples, multilinha, senha}",
        proposito: "Digitar texto livre com rótulo sempre visível, ajuda e erro junto do campo.",
        quando_usar: "Qualquer texto curto ou longo; não para valores com formato (use máscara, número ou data).",
        tokens: &[
            "field-bg",
            "field-bg-readonly",
            "field-border",
            "field-border-focus",
            "field-border-error",
            "field-fg",
            "field-placeholder",
            "field-label",
            "field-help",
        ],
        variantes: &[
            "simples",
            "multilinha",
            "senha com Mostrar/Ocultar",
            "limpável",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Desabilitado,
            Estado::SomenteLeitura,
            Estado::Vazio,
            Estado::Erro,
        ],
        teclado: "Tab entra e sai; Ctrl+C/X/V e seleção do egui; Enter quebra linha no multilinha; os botões internos recebem Tab e Espaço/Enter.",
        acessibilidade: "O rótulo nomeia o campo (labelled_by); o erro aparece em texto, não só em cor; textos fixos substituíveis (TextosDoCampo).",
        exemplo: "Campo::novo(\"E-mail\").ajuda(\"Usado nos avisos\").erro(erro).simples(ui, &mut email);",
    },
    Ficha {
        nome: "Busca",
        api: "componentes::entrada::busca",
        proposito: "Filtrar uma lista ou localizar algo digitando.",
        quando_usar: "Filtro e busca incremental; para escolher entre opções fixas use select ou combobox.",
        tokens: &[
            "field-bg",
            "field-border",
            "field-border-focus",
            "field-placeholder",
            "field-fg",
        ],
        variantes: &["com lupa e botão limpar"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Vazio,
            Estado::Desabilitado,
        ],
        teclado: "Escape limpa o texto (com o campo vazio, segue o foco normal); o botão × limpa e devolve o foco.",
        acessibilidade: "O placeholder descreve a busca; o botão limpar tem nome acessível.",
        exemplo: "if busca(ui, &mut termo, \"Buscar componentes\").changed() { filtrar(&termo); }",
    },
    Ficha {
        nome: "Campo mascarado",
        api: "componentes::entrada::{campo_mascarado, Campo::mascarado}",
        proposito: "Digitar valor de formato fixo (CPF, telefone, CEP) sem digitar a pontuação.",
        quando_usar: "Formatos de comprimento fixo; para números use o campo numérico.",
        tokens: &["field-bg", "field-border", "field-border-error"],
        variantes: &["###.###.###-##", "(##) #####-####", "#####-###"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Erro,
            Estado::SomenteLeitura,
        ],
        teclado: "Digitar insere a pontuação; Backspace apaga o que se vê; incompleto, ao sair, mostra erro.",
        acessibilidade: "O texto formatado é o valor; desmascarar devolve só os dígitos.",
        exemplo: "campo_mascarado(ui, &mut cpf, \"###.###.###-##\");",
    },
    Ficha {
        nome: "Número com stepper",
        api: "componentes::entrada::{campo_numero, Limites}",
        proposito: "Editar número no locale pt-BR (vírgula decimal) com faixa, passo e botões −/+.",
        quando_usar: "Quantidades e medidas com limites; para escolha aproximada use o slider.",
        tokens: &[
            "field-bg",
            "field-border",
            "button-quiet-hover",
            "field-border-error",
        ],
        variantes: &["inteiro", "decimal com casas", "somente leitura"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Desabilitado,
            Estado::SomenteLeitura,
            Estado::Erro,
        ],
        teclado: "↑/↓ somam o passo; Shift+↑/↓ ou PageUp/PageDown o passo grande; Escape desfaz o rascunho; Enter confirma.",
        acessibilidade: "O valor é exposto como valor numérico; −/+ têm nome acessível; fora da faixa é ajustado ao sair.",
        exemplo: "campo_numero(ui, &mut preco, Limites::novo(0.0, 1000.0, 0.5, 2));",
    },
    Ficha {
        nome: "Data e hora",
        api: "componentes::entrada::{campo_data, campo_hora, Data, Hora}",
        proposito: "Digitar data (dd/mm/aaaa) e hora (hh:mm) validadas, com calendário em popover.",
        quando_usar: "Datas de calendário; para intervalos longos o app compõe dois campos.",
        tokens: &[
            "field-bg",
            "field-border",
            "check-on-bg",
            "check-on-fg",
            "color-popup",
        ],
        variantes: &["data com calendário", "hora", "vazio = sem valor"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Erro,
            Estado::SomenteLeitura,
            Estado::Vazio,
            Estado::Selecionado,
        ],
        teclado: "Máscara insere / e :; hora: ↑/↓ ±1 min (Shift ±15); calendário: setas, PageUp/PageDown (mês), Shift+PageUp/PageDown (ano), Home/End, Enter escolhe, Escape fecha.",
        acessibilidade: "Datas inexistentes (31/04, 29/02 em ano comum) dão erro; meses e dias vêm de TextosDeCalendario.",
        exemplo: "Campo::novo(\"Entrega\").data(ui, &mut data);",
    },
    Ficha {
        nome: "Arquivo e pasta",
        api: "componentes::entrada::{campo_caminho, TipoCaminho, PedidoDeCaminho}",
        proposito: "Mostrar e escolher um caminho: texto + botão Procurar…, que devolve um pedido ao app.",
        quando_usar: "Entrada de caminho; o app abre o diálogo pela plataforma (o componente não abre).",
        tokens: &[
            "field-bg",
            "field-border",
            "button-secondary-bg",
            "button-secondary-border",
        ],
        variantes: &["arquivo", "pasta"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Vazio,
            Estado::SomenteLeitura,
            Estado::Desabilitado,
        ],
        teclado: "Tab entre texto e botão; Enter/Espaço no botão pede o diálogo.",
        acessibilidade: "O botão tem nome \"Procurar…\" (substituível); o retorno do diálogo é gravado pelo app no mesmo String.",
        exemplo: "if let Some(p) = campo_caminho(ui, &mut caminho, TipoCaminho::Pasta) { app.abrir_dialogo(p); }",
    },
    Ficha {
        nome: "Checkbox triestado",
        api: "componentes::entrada::{caixa_triestado, Triestado}",
        proposito: "Marcar, desmarcar ou mostrar seleção parcial (a caixa de \"selecionar tudo\").",
        quando_usar: "Opções independentes que esperam confirmação; para efeito imediato use o switch.",
        tokens: &["check-bg", "check-border", "check-on-bg", "check-on-fg"],
        variantes: &["marcada", "desmarcada", "indeterminada"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Espaço e Enter alternam; indeterminada vira marcada.",
        acessibilidade: "Exposta como checkbox com rótulo; o sinal é traço e marca, não só cor.",
        exemplo: "caixa_triestado(ui, &mut todos, \"Selecionar tudo\");",
    },
    Ficha {
        nome: "Radio",
        api: "componentes::entrada::grupo_radio",
        proposito: "Escolher exatamente uma opção entre poucas, todas visíveis.",
        quando_usar: "Até cerca de cinco opções; mais que isso, use select.",
        tokens: &["check-bg", "check-border", "check-on-bg"],
        variantes: &["vertical", "horizontal (no layout do chamador)"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Tab entra no item escolhido; setas movem foco e escolha, dando a volta.",
        acessibilidade: "Cada item é radio com estado selecionado.",
        exemplo: "grupo_radio(ui, &mut densidade, &[\"Compacta\", \"Padrão\", \"Ampla\"]);",
    },
    Ficha {
        nome: "Switch",
        api: "componentes::entrada::interruptor",
        proposito: "Ligar ou desligar algo com efeito imediato.",
        quando_usar: "Preferências aplicadas na hora; para formulário com confirmação use checkbox.",
        tokens: &["switch-track", "switch-track-on", "switch-thumb"],
        variantes: &["com rótulo"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Espaço e Enter alternam.",
        acessibilidade: "Exposto como alternância com rótulo; posição do polegar acompanha o estado.",
        exemplo: "interruptor(ui, &mut notificacoes, \"Receber avisos\");",
    },
    Ficha {
        nome: "Slider e range",
        api: "componentes::entrada::{deslizante, intervalo}",
        proposito: "Escolher valor (ou faixa de dois valores) por arrasto, sem precisão numérica.",
        quando_usar: "Ajustes contínuos; para precisão combine com o campo numérico.",
        tokens: &[
            "slider-track",
            "slider-fill",
            "slider-thumb",
            "slider-thumb-border",
        ],
        variantes: &["um polegar", "dois polegares", "com passo"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Desabilitado,
        ],
        teclado: "Setas ±passo; Shift/PageUp/PageDown ×10; Home/End nos extremos; no range os polegares não se cruzam.",
        acessibilidade: "Cada polegar é um slider com valor e nome (Mínimo/Máximo).",
        exemplo: "deslizante(ui, &mut volume, 0.0..=100.0);",
    },
    Ficha {
        nome: "Seletor de cor",
        api: "componentes::entrada::seletor_de_cor",
        proposito: "Escolher uma cor RGBA por seletor visual ou valor hex.",
        quando_usar: "Personalização de cor; para paletas fixas use select ou chips.",
        tokens: &["field-bg", "field-border", "color-popup"],
        variantes: &["opaca", "com opacidade"],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Erro,
            Estado::SomenteLeitura,
        ],
        teclado: "Enter/Espaço abre o popover; no campo hex digita-se #RGB, #RRGGBB ou #RRGGBBAA; Escape fecha.",
        acessibilidade: "A amostra tem nome com o valor hex; a cor nunca é a única informação (o hex é texto).",
        exemplo: "seletor_de_cor(ui, &mut cor);",
    },
    Ficha {
        nome: "Campo com validação",
        api: "componentes::entrada::Campo",
        proposito: "Mostrar o erro junto do campo, em texto, com a borda de erro.",
        quando_usar: "Validação do app; o componente valida só o formato do tipo (número, data, hex).",
        tokens: &["field-border-error", "field-help", "field-label"],
        variantes: &["ajuda", "erro", "ajuda + erro (erro vence)"],
        estados: &[Estado::Padrao, Estado::Erro, Estado::Sucesso],
        teclado: "Igual ao campo de texto; o erro some quando o app passa None.",
        acessibilidade: "O erro é texto sob o campo, não só cor; o rótulo continua visível.",
        exemplo: "Campo::novo(\"CPF\").erro(erro.as_deref()).simples(ui, &mut cpf);",
    },
];

/// Estado das demonstrações.
pub struct Demo {
    simples: String,
    longo: String,
    multi: String,
    senha: String,
    senha_visivel: bool,
    termo: String,
    cpf: String,
    telefone: String,
    cep: String,
    inteiro: f64,
    preco: f64,
    angulo: f64,
    data: Option<Data>,
    hora: Option<Hora>,
    data_invalida: Option<Data>,
    arquivo: String,
    pasta: String,
    pedido: Option<PedidoDeCaminho>,
    todos: Triestado,
    itens: [bool; 3],
    radio: usize,
    radio_h: usize,
    ligado: bool,
    deslizante: f64,
    faixa: (f64, f64),
    cor: [u8; 4],
    cor_translucida: [u8; 4],
    email: String,
    cpf_validado: String,
    simbolos: String,
    simbolos_avulso: String,
}

/// O id do campo de texto da demonstração do seletor de símbolos.
const ID_CAMPO_SIMBOLOS: &str = "g-simbolos";

/// A Ação `inserir.simbolo` (atalho Ctrl/Cmd+Shift+Espaço ou Ribbon) foi executada: guarda o
/// pedido para a demonstração, que sabe qual é o campo de texto.
pub fn pedir_seletor(ctx: &egui::Context) {
    let quadro = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("g-pedido-simbolo"), quadro));
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            simples: "Texto de exemplo".into(),
            longo: TEXTO_LONGO.into(),
            multi: "Primeira linha\nSegunda linha".into(),
            senha: "segredo".into(),
            senha_visivel: false,
            termo: String::new(),
            cpf: "123.456.789".into(),
            telefone: String::new(),
            cep: "01310-100".into(),
            inteiro: 3.0,
            preco: 1234.5,
            angulo: 45.0,
            data: Data::nova(2024, 2, 29),
            hora: Hora::nova(9, 30),
            data_invalida: None,
            arquivo: String::new(),
            pasta: "/home/usuario/Documentos".into(),
            pedido: None,
            todos: Triestado::Indeterminado,
            itens: [true, false, true],
            radio: 1,
            radio_h: 0,
            ligado: true,
            deslizante: 40.0,
            faixa: (20.0, 70.0),
            cor: [0x1f, 0x6f, 0xeb, 0xff],
            cor_translucida: [0xe5, 0x3e, 0x3e, 0x80],
            email: "pessoa@".into(),
            cpf_validado: "123.456.789-00".into(),
            simbolos: "x = ".into(),
            simbolos_avulso: "y = ".into(),
        }
    }
}

fn secao(ui: &mut egui::Ui, i: usize) {
    ui.add_space(12.0);
    ui.heading(FICHAS[i].nome);
    ui.separator();
}

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.texto(ui);
        self.busca_e_mascara(ui);
        self.numeros_e_datas(ui);
        self.caminhos(ui);
        self.escolhas(ui);
        self.faixas_e_cor(ui);
        self.validacao(ui);
        self.simbolos(ui);
    }

    /// Campo de texto com o seletor de símbolos: o botão Ω (`Campo::com_simbolos`) e o atalho da
    /// Ação `inserir.simbolo` abrem o seletor; a escolha entra no cursor do campo.
    fn simbolos(&mut self, ui: &mut egui::Ui) {
        ui.add_space(12.0);
        ui.heading("Seletor de símbolos (inserir.simbolo)");
        ui.separator();
        let ctx = ui.ctx().clone();
        let origem = Campo::id_do_texto(ID_CAMPO_SIMBOLOS);
        let campo = Campo::novo("Expressão")
            .id(ID_CAMPO_SIMBOLOS)
            .largura(300.0)
            .com_simbolos()
            .simples(ui, &mut self.simbolos);
        ui.label("O botão Ω (sempre visível, na borda do campo) e Ctrl/Cmd+Shift+Espaço abrem o seletor; a escolha entra no cursor.");
        let pedido = ctx
            .data_mut(|d| d.remove_temp::<u64>(egui::Id::new("g-pedido-simbolo")))
            .is_some_and(|n| ctx.cumulative_pass_nr().saturating_sub(n) <= 2);
        if pedido && campo.has_focus() {
            abrir_seletor_unicode(&ctx, campo.rect, origem, ConfigSeletor::math());
        }
        if let Some(escolha) = seletor_unicode(&ctx)
            && escolha.origem == origem
        {
            inserir_no_campo(ui, &campo, &mut self.simbolos, &escolha.texto);
        }
        self.simbolos_avulso(ui);
    }

    /// O botão Ω avulso, para um `TextEdit` do app (fora do `Campo`): ao lado do campo
    /// (`botao_de_simbolos`) e sobre a borda direita da moldura do app (`botao_de_simbolos_em`).
    fn simbolos_avulso(&mut self, ui: &mut egui::Ui) {
        ui.add_space(8.0);
        ui.label("Botão avulso, ao lado de um TextEdit comum:");
        let ao_lado = egui::Id::new("g-simbolos-ao-lado");
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.simbolos_avulso).id(ao_lado));
            botao_de_simbolos(ui, ao_lado);
        });
        ui.label("E sobre a borda direita da moldura do app (o texto perde a largura do botão):");
        let na_borda = egui::Id::new("g-simbolos-na-borda");
        let reserva = largura_do_botao_de_simbolos(ui);
        let moldura = egui::Frame::new()
            .stroke(ui.visuals().widgets.inactive.bg_stroke)
            .corner_radius(4.0)
            .inner_margin(4.0)
            .show(ui, |ui| {
                ui.set_width(300.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.simbolos_avulso)
                        .id(na_borda)
                        .frame(egui::Frame::NONE)
                        .desired_width(300.0 - reserva),
                );
            });
        botao_de_simbolos_em(ui, moldura.response.rect, na_borda);
        if let Some(escolha) = seletor_unicode(ui.ctx())
            && (escolha.origem == ao_lado || escolha.origem == na_borda)
        {
            inserir_no_campo_por_id(
                ui.ctx(),
                escolha.origem,
                &mut self.simbolos_avulso,
                &escolha.texto,
            );
        }
    }

    fn texto(&mut self, ui: &mut egui::Ui) {
        secao(ui, 0);
        // Colunas de campos que passam para a linha de baixo quando a largura não comporta todas.
        let quebra = egui::Layout::left_to_right(egui::Align::Min).with_main_wrap(true);
        ui.with_layout(quebra, |ui| {
            ui.vertical(|ui| {
                Campo::novo("Nome")
                    .placeholder("Como aparece nos documentos")
                    .ajuda("Até 60 caracteres")
                    .limpavel(true)
                    .largura(260.0)
                    .id("g-simples")
                    .simples(ui, &mut self.simples);
                Campo::novo("Texto longo")
                    .largura(260.0)
                    .id("g-longo")
                    .simples(ui, &mut self.longo);
                Campo::novo("Vazio")
                    .placeholder("Digite algo")
                    .largura(260.0)
                    .id("g-vazio")
                    .simples(ui, &mut String::new());
            });
            ui.vertical(|ui| {
                Campo::novo("Senha").largura(260.0).id("g-senha").senha(
                    ui,
                    &mut self.senha,
                    &mut self.senha_visivel,
                );
                Campo::novo("Somente leitura")
                    .somente_leitura(true)
                    .largura(260.0)
                    .id("g-leitura")
                    .simples(ui, &mut "Selecionável e copiável".to_owned());
                ui.add_enabled_ui(false, |ui| {
                    Campo::novo("Desabilitado (motivo: requer plano Pro)")
                        .largura(260.0)
                        .id("g-desab")
                        .simples(ui, &mut "Indisponível".to_owned());
                });
            });
            Campo::novo("Multilinha")
                .linhas(5)
                .largura(300.0)
                .id("g-multi")
                .multilinha(ui, &mut self.multi);
        });
    }

    fn busca_e_mascara(&mut self, ui: &mut egui::Ui) {
        secao(ui, 1);
        ui.horizontal(|ui| {
            busca(ui, &mut self.termo, "Buscar componentes");
            ui.label(format!("Termo: \"{}\" (Escape limpa)", self.termo));
        });
        secao(ui, 2);
        ui.horizontal_top(|ui| {
            Campo::novo("CPF")
                .placeholder("000.000.000-00")
                .ajuda("Incompleto, ao sair, mostra erro")
                .largura(200.0)
                .id("g-cpf")
                .mascarado(ui, &mut self.cpf, "###.###.###-##");
            Campo::novo("Telefone")
                .placeholder("(00) 00000-0000")
                .largura(200.0)
                .id("g-tel")
                .mascarado(ui, &mut self.telefone, "(##) #####-####");
            Campo::novo("CEP")
                .somente_leitura(true)
                .largura(140.0)
                .id("g-cep")
                .mascarado(ui, &mut self.cep, "#####-###");
        });
        ui.label(format!(
            "Dígitos do CPF: {}  (exemplo de aplicar_mascara: {})",
            desmascarar(&self.cpf, "###.###.###-##"),
            aplicar_mascara("01310100", "#####-###")
        ));
        ui.add_space(0.0);
        let _ = campo_mascarado;
    }

    fn numeros_e_datas(&mut self, ui: &mut egui::Ui) {
        secao(ui, 3);
        ui.horizontal_top(|ui| {
            Campo::novo("Quantidade").largura(180.0).id("g-qtd").numero(
                ui,
                &mut self.inteiro,
                Limites::novo(0.0, 10.0, 1.0, 0),
            );
            Campo::novo("Preço (R$)")
                .ajuda("Vírgula decimal; aceita 1.234,50")
                .largura(200.0)
                .id("g-preco")
                .numero(ui, &mut self.preco, Limites::novo(0.0, 100_000.0, 0.5, 2));
            Campo::novo("Ângulo")
                .somente_leitura(true)
                .largura(140.0)
                .id("g-angulo")
                .numero(ui, &mut self.angulo, Limites::novo(0.0, 360.0, 1.0, 0));
            let _ = campo_numero;
        });
        ui.label(format!(
            "Valores: {} | {:.2} | {}   (↑/↓ passo; Shift ×10)",
            self.inteiro, self.preco, self.angulo
        ));
        secao(ui, 4);
        ui.horizontal_top(|ui| {
            Campo::novo("Data de entrega")
                .placeholder("dd/mm/aaaa")
                .largura(200.0)
                .id("g-data")
                .data(ui, &mut self.data);
            Campo::novo("Hora")
                .placeholder("hh:mm")
                .largura(120.0)
                .id("g-hora")
                .hora(ui, &mut self.hora);
            Campo::novo("Data (vazia)")
                .ajuda("Vazio = sem data")
                .largura(200.0)
                .id("g-data-vazia")
                .data(ui, &mut self.data_invalida);
            Campo::novo("Data (leitura)")
                .somente_leitura(true)
                .largura(160.0)
                .id("g-data-leitura")
                .data(ui, &mut Data::nova(2026, 12, 4));
        });
        ui.label(format!(
            "Data: {}  Hora: {}",
            self.data.map_or("—".into(), |d| d.to_string()),
            self.hora.map_or("—".into(), |h| h.to_string())
        ));
    }

    fn caminhos(&mut self, ui: &mut egui::Ui) {
        secao(ui, 5);
        let mut pedido = None;
        pedido = pedido.or(Campo::novo("Arquivo de entrada")
            .placeholder("Nenhum arquivo escolhido")
            .largura(420.0)
            .id("g-arquivo")
            .caminho(ui, &mut self.arquivo, TipoCaminho::Arquivo));
        pedido = pedido.or(Campo::novo("Pasta de saída")
            .ajuda("O app abre o diálogo pela plataforma")
            .largura(420.0)
            .id("g-pasta")
            .caminho(ui, &mut self.pasta, TipoCaminho::Pasta));
        let _ = campo_caminho;
        if pedido.is_some() {
            self.pedido = pedido;
        }
        match &self.pedido {
            Some(p) => ui.label(format!(
                "Pedido: {:?} (atual: \"{}\") — a galeria não abre diálogo",
                p.tipo, p.atual
            )),
            None => ui.label("Clique em Procurar… para ver o pedido devolvido."),
        };
    }

    fn escolhas(&mut self, ui: &mut egui::Ui) {
        secao(ui, 6);
        self.todos = Triestado::de_filhos(&self.itens);
        if caixa_triestado(ui, &mut self.todos, "Selecionar tudo").changed() {
            self.itens = [self.todos == Triestado::Marcado; 3];
        }
        ui.indent("filhos", |ui| {
            for (i, nome) in ["Texto", "Número", "Data"].iter().enumerate() {
                let mut t = Triestado::from(self.itens[i]);
                if caixa_triestado(ui, &mut t, nome).changed() {
                    self.itens[i] = t == Triestado::Marcado;
                }
            }
        });
        ui.add_enabled_ui(false, |ui| {
            caixa_triestado(
                ui,
                &mut Triestado::Marcado,
                "Desabilitada (somente o plano Pro)",
            );
        });
        secao(ui, 7);
        grupo_radio(ui, &mut self.radio, &["Compacta", "Padrão", "Ampla"]);
        ui.horizontal(|ui| {
            grupo_radio(ui, &mut self.radio_h, &["Claro", "Escuro", "Sistema"]);
        });
        secao(ui, 8);
        interruptor(ui, &mut self.ligado, "Receber avisos por e-mail");
        ui.add_enabled_ui(false, |ui| {
            interruptor(ui, &mut true, "Sincronização (desabilitada: sem conexão)");
        });
    }

    fn faixas_e_cor(&mut self, ui: &mut egui::Ui) {
        secao(ui, 9);
        deslizante(ui, &mut self.deslizante, 0.0..=100.0);
        ui.label(format!("Valor: {:.0}", self.deslizante));
        intervalo(ui, &mut self.faixa, 0.0..=100.0);
        ui.label(format!("Faixa: {:.0} a {:.0}", self.faixa.0, self.faixa.1));
        secao(ui, 10);
        ui.horizontal_top(|ui| {
            Campo::novo("Cor de destaque")
                .id("g-cor")
                .cor(ui, &mut self.cor);
            Campo::novo("Cor com opacidade")
                .id("g-cor2")
                .cor(ui, &mut self.cor_translucida);
            Campo::novo("Cor (leitura)")
                .somente_leitura(true)
                .id("g-cor3")
                .cor(ui, &mut self.cor.clone());
            let _ = seletor_de_cor;
        });
    }

    fn validacao(&mut self, ui: &mut egui::Ui) {
        secao(ui, 11);
        let erro_email = (!self.email.contains('@') || self.email.ends_with('@'))
            .then_some("Informe um e-mail completo, como nome@dominio.com");
        let erro_cpf = (self.cpf_validado != "529.982.247-25")
            .then_some("CPF inválido (tente 529.982.247-25)");
        ui.horizontal_top(|ui| {
            Campo::novo("E-mail")
                .ajuda("Usado só para avisos de conta")
                .erro(erro_email)
                .largura(300.0)
                .id("g-email")
                .simples(ui, &mut self.email);
            Campo::novo("CPF validado")
                .erro(erro_cpf)
                .largura(220.0)
                .id("g-cpfv")
                .mascarado(ui, &mut self.cpf_validado, "###.###.###-##");
        });
    }
}
