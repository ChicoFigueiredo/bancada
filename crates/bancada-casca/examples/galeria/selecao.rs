//! Página da galeria: família `selecao` (select, combobox, multi-select, autocomplete, listbox,
//! chip de filtro, toggle de grupo, escolha de dispositivo, stepper e paginação).

use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::selecao::{
    Autocomplete, ChipDeFiltro, Combobox, Dispositivo, EscolhaDeDispositivo, Etapa, EventoDoChip,
    EventoSelecao, Listbox, ModoDaLista, MultiSelect, Opcao, Paginacao, Select, Stepper,
    ToggleDeGrupo,
};
use bancada_casca::egui;

const E_CAMPO: &[Estado] = &[
    Estado::Padrao,
    Estado::Hover,
    Estado::FocoVisivel,
    Estado::Selecionado,
    Estado::Desabilitado,
    Estado::SomenteLeitura,
    Estado::Vazio,
    Estado::Aviso,
    Estado::Erro,
];

const TECLADO_POPUP: &str = "Tab/Shift+Tab focam o campo; Enter, Espaço, ↑ ou ↓ abrem (a linha ativa começa no valor atual); ↑/↓/Home/End/PgUp/PgDn movem a linha ativa pulando as desabilitadas; Enter ou Espaço aceitam; Esc fecha e o foco fica no campo; digitar busca pelo início do rótulo com o debounce do Design System; clique fora fecha. Foco inicial: no campo; ao fechar, volta a ele.";

const A11Y_COMBO: &str = "widget_info ComboBox com o rótulo persistente (sempre visível, nunca só placeholder) e o valor atual como texto; a opção removida sai como \"rótulo (removida)\". Opções desabilitadas levam o motivo na dica. Rótulos, marca \"removida\", \"Nenhum resultado\" e \"Carregando…\" vêm do chamador (TextosSelecao).";

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Select",
        api: "componentes::selecao::Select",
        proposito: "Escolher uma opção de uma lista fechada, em popup.",
        quando_usar: "De 4 a ~15 opções conhecidas, quando o espaço é curto. Menos de 4: use rádio/segmentado; muitas ou buscáveis: use o combobox.",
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
            "menu-bg",
            "option-hover",
            "option-selected",
            "option-active-outline",
            "color-warning",
        ],
        variantes: &[
            "padrão",
            "limpável",
            "com ícone nas opções",
            "opção desabilitada com motivo",
            "valor removido (rótulo persistido)",
        ],
        estados: E_CAMPO,
        teclado: TECLADO_POPUP,
        acessibilidade: A11Y_COMBO,
        exemplo: "let r = Select::new(\"cor\", &opcoes, &mut app.cor_id).rotulo(\"Cor\").rotulo_persistido(&app.cor_rotulo).mostrar(ui);\nfor e in r.eventos { if let EventoSelecao::Removida(id) = e { avisar(id); } }",
    },
    Ficha {
        nome: "Combobox editável",
        api: "componentes::selecao::Combobox",
        proposito: "Campo em que se digita para filtrar as opções; Enter aceita; aceita valor livre quando permitido.",
        quando_usar: "Listas longas ou conhecidas pelo nome. Para texto sem lista, use o campo simples; para sugestões vindas de busca remota, use o autocomplete.",
        tokens: &[
            "field-bg",
            "field-border",
            "field-border-focus",
            "field-fg",
            "field-placeholder",
            "menu-bg",
            "option-hover",
            "option-selected",
            "option-active-outline",
        ],
        variantes: &["só opções", "valor livre", "limpável", "valor removido"],
        estados: E_CAMPO,
        teclado: "Digitar abre e filtra (sem acento nem caixa; os que começam pelo texto vêm antes); ↑/↓ movem a ativa; Enter aceita a ativa (sem ativa e com valor livre, o texto); Esc fecha e, de novo, desfaz a edição; sair do campo confirma o exato, o livre ou restaura o rótulo.",
        acessibilidade: A11Y_COMBO,
        exemplo: "Combobox::new(\"pais\", &paises, &mut app.texto, &mut app.pais_id).valor_livre(true).mostrar(ui);",
    },
    Ficha {
        nome: "Multi-select",
        api: "componentes::selecao::MultiSelect",
        proposito: "Escolher várias opções, com os valores como chips removíveis.",
        quando_usar: "Etiquetas, destinatários, filtros múltiplos. Poucas opções fixas: use caixas de seleção.",
        tokens: &[
            "field-bg",
            "field-border",
            "chip-bg",
            "chip-border",
            "chip-selected-bg",
            "check-bg",
            "check-on-bg",
            "check-on-fg",
            "menu-bg",
            "option-hover",
            "color-warning",
        ],
        variantes: &[
            "chips",
            "excesso (+N)",
            "chip de opção removida",
            "opção desabilitada",
        ],
        estados: E_CAMPO,
        teclado: "Enter/Espaço/↑/↓ abrem; ↑/↓/Home/End movem a ativa; Espaço ou Enter marcam/desmarcam sem fechar; Backspace remove o último chip; Esc fecha. Clique no × do chip remove.",
        acessibilidade: A11Y_COMBO,
        exemplo: "MultiSelect::new(\"tags\", &tags, &mut app.tags_ids).rotulos_persistidos(&app.tags_rotulos).mostrar(ui);",
    },
    Ficha {
        nome: "Autocomplete",
        api: "componentes::selecao::Autocomplete",
        proposito: "Campo de texto que mostra as sugestões que o app entrega, com estado carregando.",
        quando_usar: "Sugestões vindas de busca (rede, índice). O componente só avisa quando o texto parou de mudar; quem busca é o app.",
        tokens: &[
            "field-bg",
            "field-border",
            "field-fg",
            "menu-bg",
            "option-hover",
            "option-active-outline",
            "color-text-secondary",
        ],
        variantes: &[
            "sugestões",
            "carregando",
            "sem resultados",
            "mínimo de caracteres",
        ],
        estados: &[
            Estado::Padrao,
            Estado::FocoVisivel,
            Estado::Carregando,
            Estado::Vazio,
            Estado::Desabilitado,
            Estado::Erro,
        ],
        teclado: "Digitar reinicia o debounce (interacao.busca_debounce_ms) e emite Consultar uma vez; ↓ abre; ↑/↓ movem a ativa; Enter aceita a ativa; Esc fecha. Sem foco inicial próprio.",
        acessibilidade: "widget_info ComboBox com o rótulo e o texto atual; a linha \"Carregando…\" é texto, além do indicador giratório. Textos vêm do chamador.",
        exemplo: "let r = Autocomplete::new(\"cidade\", &app.sugestoes, &mut app.texto).carregando(app.buscando).mostrar(ui);\nfor e in r.eventos { if let EventoSelecao::Consultar(q) = e { app.buscar(q); } }",
    },
    Ficha {
        nome: "Listbox",
        api: "componentes::selecao::Listbox",
        proposito: "Lista inline de seleção simples ou múltipla.",
        quando_usar: "Quando a lista deve estar sempre à vista (painéis, seletores laterais). Para ações sobre itens, use tabela ou menu.",
        tokens: &[
            "field-bg",
            "field-border",
            "field-border-focus",
            "option-hover",
            "option-selected",
            "option-active-outline",
            "check-bg",
            "check-on-bg",
        ],
        variantes: &[
            "simples",
            "múltipla",
            "vazia",
            "opção desabilitada",
            "selecionado removido",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
            Estado::Vazio,
        ],
        teclado: "Foco único na lista. ↑/↓/Home/End/PgUp/PgDn movem e selecionam; múltipla: Shift+movimento estende desde a âncora, Ctrl+↑/↓ movem sem selecionar, Espaço alterna, Ctrl+A seleciona tudo; Enter ativa; digitar busca pelo início do rótulo (debounce do Design System). Mouse: clique, Ctrl+clique, Shift+clique, duplo clique ativa.",
        acessibilidade: "widget_info RadioGroup com o rótulo e os selecionados; cada linha tem selecionado e habilitado. Selecionado não depende só de cor (fundo + marca ou caixa).",
        exemplo: "Listbox::new(\"itens\", &opcoes, &mut app.sel).modo(ModoDaLista::Multipla).linhas_visiveis(6).mostrar(ui);",
    },
    Ficha {
        nome: "Chip de filtro",
        api: "componentes::selecao::ChipDeFiltro",
        proposito: "Filtro alternável (e opcionalmente removível) numa faixa de filtros.",
        quando_usar: "Filtros rápidos e visíveis. Para escolher entre muitos valores use o multi-select.",
        tokens: &[
            "chip-bg",
            "chip-selected-bg",
            "chip-border",
            "button-selected-border",
            "field-fg",
        ],
        variantes: &[
            "alternável",
            "removível",
            "com ícone",
            "desabilitado com motivo",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Tab foca; Enter/Espaço alternam; Delete ou Backspace removem (se removível). Selecionado = fundo, borda mais grossa e marca ✓.",
        acessibilidade: "widget_info Checkbox com o rótulo e o estado; o atalho de remover fica na dica. Rótulo do chamador.",
        exemplo: "if let Some(EventoDoChip::Removeu) = ChipDeFiltro::new(\"abertos\", \"Abertos\", &mut f.abertos).removivel(true).mostrar(ui).evento { f.remover(); }",
    },
    Ficha {
        nome: "Toggle de grupo",
        api: "componentes::selecao::ToggleDeGrupo",
        proposito: "Grupo de botões de alternância múltipla (negrito, itálico, dias da semana).",
        quando_usar: "Opções independentes e poucas, que se ligam e desligam. Para uma só entre várias, use o segmentado.",
        tokens: &[
            "button-secondary-bg",
            "button-secondary-border",
            "button-selected-bg",
            "button-selected-border",
            "button-quiet-hover",
            "button-fg",
        ],
        variantes: &["livre", "mínimo um", "com ícone", "valor removido"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
        ],
        teclado: "Tab percorre os botões; ←/→ movem o foco entre os habilitados; Enter/Espaço alternam.",
        acessibilidade: "Cada botão é Button com selecionado; o grupo tem nome. Ligado = fundo e borda dupla, não só cor.",
        exemplo: "ToggleDeGrupo::new(\"estilo\", &estilos, &mut app.ligados).rotulo(\"Estilo\").minimo_um(true).mostrar(ui);",
    },
    Ficha {
        nome: "Escolha de dispositivo",
        api: "componentes::selecao::EscolhaDeDispositivo",
        proposito: "Escolher um dispositivo (áudio, câmera, impressora) mostrando qual é o atual e quais estão indisponíveis.",
        quando_usar: "Listas curtas de dispositivos com estado. Para listas de itens sem estado use o select.",
        tokens: &[
            "tile-bg",
            "option-hover",
            "option-selected",
            "check-border",
            "check-on-bg",
            "button-selected-border",
            "color-success",
            "color-warning",
        ],
        variantes: &[
            "disponível",
            "atual",
            "indisponível com motivo",
            "removido (desconectado)",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
            Estado::Vazio,
        ],
        teclado: "Tab entra; ↑/↓ movem a escolha entre os disponíveis; Enter/Espaço escolhem. Indisponível não recebe foco e mostra o motivo na dica.",
        acessibilidade: "widget_info RadioButton com \"nome, atual\" ou \"nome, indisponível\"; as marcas são texto (e ✓ no atual), nunca só cor. \"Atual\" (em uso) é distinto de \"escolhido\".",
        exemplo: "EscolhaDeDispositivo::new(\"saida\", &dispositivos, &mut app.saida_id).rotulo(\"Saída de áudio\").mostrar(ui);",
    },
    Ficha {
        nome: "Stepper",
        api: "componentes::selecao::Stepper",
        proposito: "Mostrar o progresso de um assistente em etapas.",
        quando_usar: "Fluxos lineares de 3 a 7 etapas. Para navegação livre use abas.",
        tokens: &[
            "steps-done",
            "steps-current",
            "steps-todo",
            "field-border-error",
            "color-text-primary",
            "color-text-secondary",
        ],
        variantes: &["horizontal", "vertical", "com descrição", "com erro"],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Erro,
            Estado::Sucesso,
        ],
        teclado: "Só as etapas anteriores à atual são clicáveis (voltar); Tab as percorre, ←/→ (↑/↓ na vertical) movem, Enter/Espaço voltam. Avançar é do botão do app, que valida.",
        acessibilidade: "Cada etapa é Button com \"Etapa i de n: nome, concluída|etapa atual|pendente|com erro\"; ✓ e ! acompanham a cor. Etapa futura explica na dica por que não é clicável.",
        exemplo: "if let (_, Some(i)) = Stepper::new(\"assistente\", &etapas, app.etapa).mostrar(ui) { app.etapa = i; }",
    },
    Ficha {
        nome: "Paginação",
        api: "componentes::selecao::Paginacao",
        proposito: "Navegar por páginas de resultados e escolher o tamanho da página.",
        quando_usar: "Listas grandes sem rolagem infinita. Poucas páginas: considere rolagem.",
        tokens: &[
            "button-secondary-bg",
            "button-secondary-border",
            "button-selected-bg",
            "button-selected-border",
            "button-quiet-hover",
            "button-disabled-fg",
            "field-bg",
        ],
        variantes: &[
            "números com reticências",
            "com resumo",
            "sem seletor de tamanho",
            "desabilitada (carregando)",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Hover,
            Estado::FocoVisivel,
            Estado::Selecionado,
            Estado::Desabilitado,
            Estado::Vazio,
        ],
        teclado: "Tab percorre anterior, números, próxima e o tamanho; ←/→ movem o foco entre os botões habilitados; Enter/Espaço ativam. Anterior/Próxima desabilitam nas pontas.",
        acessibilidade: "Botões com rótulo (\"Página 3\"), a atual como selecionada; o resumo é texto do chamador. Página fora do intervalo é corrigida e avisada.",
        exemplo: "let (_, ev) = Paginacao::new(\"lista\", total, &mut app.pagina, &mut app.tamanho).resumo(&resumo).mostrar(ui);",
    },
];

/// Estado das demonstrações da família.
pub struct Demo {
    cor: Option<String>,
    cor_removida: Option<String>,
    cor_limpavel: Option<String>,
    cor_vazia: Option<String>,
    texto_pais: String,
    pais: Option<String>,
    texto_livre: String,
    pais_livre: Option<String>,
    tags: Vec<String>,
    muitas_tags: Vec<String>,
    consulta: String,
    sugestoes: Vec<Opcao<String>>,
    buscando_ate: Option<f64>,
    consulta_pendente: Option<String>,
    simples: Vec<String>,
    multipla: Vec<String>,
    filtros: [bool; 3],
    chip_visivel: bool,
    estilos: Vec<String>,
    saida: Option<String>,
    saida_removida: Option<String>,
    etapa: usize,
    etapa_com_erro: bool,
    pagina: usize,
    tamanho: usize,
    pagina_pequena: usize,
    tamanho_pequeno: usize,
    ultimo_evento: String,
}

impl Default for Demo {
    fn default() -> Self {
        Self {
            cor: Some("c-0002".into()),
            cor_removida: Some("c-9999".into()),
            cor_limpavel: Some("c-0003".into()),
            cor_vazia: None,
            texto_pais: String::new(),
            pais: None,
            texto_livre: String::new(),
            pais_livre: None,
            tags: vec!["t-1".into(), "t-removida".into()],
            muitas_tags: (1..=9).map(|i| format!("t-{i}")).collect(),
            consulta: String::new(),
            sugestoes: Vec::new(),
            buscando_ate: None,
            consulta_pendente: None,
            simples: vec!["i-03".into()],
            multipla: vec!["i-02".into(), "i-04".into()],
            filtros: [true, false, false],
            chip_visivel: true,
            estilos: vec!["negrito".into()],
            saida: Some("alto-falantes".into()),
            saida_removida: Some("usb-antigo".into()),
            etapa: 1,
            etapa_com_erro: false,
            pagina: 3,
            tamanho: 25,
            pagina_pequena: 1,
            tamanho_pequeno: 10,
            ultimo_evento: String::new(),
        }
    }
}

fn cores() -> Vec<Opcao<String>> {
    vec![
        Opcao::nova("c-0001".to_owned(), "Vermelho").com_icone("●"),
        Opcao::nova("c-0002".to_owned(), "Verde").com_icone("●"),
        Opcao::nova("c-0003".to_owned(), "Azul").com_icone("●"),
        Opcao::nova("c-0004".to_owned(), "Roxo (indisponível neste tema)")
            .desabilitada("Exige o tema Estúdio"),
        Opcao::nova(
            "c-0005".to_owned(),
            "Uma cor com um nome tão comprido que não cabe no campo e precisa de reticências",
        )
        .com_icone("●"),
    ]
}

fn paises() -> Vec<Opcao<String>> {
    [
        "Alemanha",
        "Argentina",
        "Austrália",
        "Bélgica",
        "Brasil",
        "Canadá",
        "Chile",
        "China",
        "Colômbia",
        "Espanha",
        "França",
        "Índia",
        "Itália",
        "Japão",
        "México",
        "Portugal",
        "Uruguai",
    ]
    .iter()
    .enumerate()
    .map(|(i, n)| Opcao::nova(format!("p-{i:03}"), *n))
    .collect()
}

fn tags() -> Vec<Opcao<String>> {
    (1..=12)
        .map(|i| Opcao::nova(format!("t-{i}"), format!("Etiqueta {i}")))
        .collect()
}

fn itens() -> Vec<Opcao<String>> {
    (1..=20)
        .map(|i| {
            let o = Opcao::nova(format!("i-{i:02}"), format!("Item {i:02}"));
            if i == 5 {
                o.desabilitada("Bloqueado pela política")
            } else {
                o
            }
        })
        .collect()
}

fn estilos() -> Vec<Opcao<String>> {
    vec![
        Opcao::nova("negrito".to_owned(), "N"),
        Opcao::nova("italico".to_owned(), "I"),
        Opcao::nova("sublinhado".to_owned(), "S"),
        Opcao::nova("tachado".to_owned(), "T").desabilitada("Indisponível neste campo"),
    ]
}

fn dispositivos() -> Vec<Dispositivo<String>> {
    vec![
        Dispositivo::novo(
            "alto-falantes".to_owned(),
            "Alto-falantes (integrados)",
            "🔊",
        )
        .atual(),
        Dispositivo::novo("bluetooth".to_owned(), "Fone Bluetooth", "🎧")
            .indisponivel("Desconectado: ligue o fone"),
        Dispositivo::novo(
            "hdmi".to_owned(),
            "Monitor HDMI com um nome bem longo que não cabe",
            "🖥",
        ),
    ]
}

fn sugestoes_para(q: &str) -> Vec<Opcao<String>> {
    let q = q.to_lowercase();
    [
        "Curitiba",
        "Campinas",
        "Campo Grande",
        "Cuiabá",
        "Florianópolis",
        "Fortaleza",
        "Goiânia",
        "Manaus",
        "Porto Alegre",
        "Recife",
        "Salvador",
        "São Paulo",
    ]
    .iter()
    .filter(|c| c.to_lowercase().contains(&q))
    .map(|c| Opcao::nova(format!("cid-{c}"), *c))
    .collect()
}

impl Demo {
    /// Desenha as demonstrações dos componentes da família, cada uma sob um cabeçalho com o nome da ficha.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        self.selects(ui);
        self.combos(ui);
        self.multi(ui);
        self.autocomplete(ui);
        self.listas(ui);
        self.chips_e_grupos(ui);
        self.dispositivos(ui);
        self.sequencia(ui);
        if !self.ultimo_evento.is_empty() {
            ui.separator();
            ui.label(format!("Último evento: {}", self.ultimo_evento));
        }
    }

    fn anotar<Id: std::fmt::Debug>(&mut self, origem: &str, eventos: &[EventoSelecao<Id>]) {
        if let Some(e) = eventos.last() {
            self.ultimo_evento = format!("{origem}: {e:?}");
        }
    }

    fn selects(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[0].nome);
        let opcoes = cores();
        ui.horizontal_wrapped(|ui| {
            let r = Select::new("sel-cor", &opcoes, &mut self.cor)
                .rotulo("Cor")
                .ajuda("Escolha uma cor")
                .mostrar(ui);
            self.anotar("select", &r.eventos);
            let r = Select::new("sel-removida", &opcoes, &mut self.cor_removida)
                .rotulo("Cor (valor removido)")
                .rotulo_persistido("Magenta antiga")
                .ajuda("O valor guardado não existe mais; nada é sobrescrito")
                .mostrar(ui);
            self.anotar("select removida", &r.eventos);
            let r = Select::new("sel-limpavel", &opcoes, &mut self.cor_limpavel)
                .rotulo("Cor (limpável)")
                .limpavel(true)
                .mostrar(ui);
            self.anotar("select limpável", &r.eventos);
        });
        ui.horizontal_wrapped(|ui| {
            Select::new("sel-vazio", &opcoes, &mut self.cor_vazia)
                .rotulo("Vazio, com texto reserva")
                .placeholder("Nenhuma cor escolhida")
                .mostrar(ui);
            let mut v = self.cor.clone();
            Select::new("sel-erro", &opcoes, &mut v)
                .rotulo("Com erro")
                .erro("Esta cor não pode ser usada aqui")
                .mostrar(ui);
            let mut v = self.cor.clone();
            Select::new("sel-desab", &opcoes, &mut v)
                .rotulo("Desabilitado")
                .desabilitado("Você não tem permissão para trocar a cor")
                .mostrar(ui);
            let mut v = self.cor.clone();
            Select::new("sel-leitura", &opcoes, &mut v)
                .rotulo("Somente leitura")
                .somente_leitura(true)
                .mostrar(ui);
            let sem: Vec<Opcao<String>> = Vec::new();
            let mut v: Option<String> = None;
            Select::new("sel-sem", &sem, &mut v)
                .rotulo("Sem opções")
                .mostrar(ui);
        });
        ui.add_space(12.0);
    }

    fn combos(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[1].nome);
        let ps = paises();
        ui.horizontal_wrapped(|ui| {
            let r = Combobox::new("cb-pais", &ps, &mut self.texto_pais, &mut self.pais)
                .rotulo("País")
                .ajuda("Digite para filtrar; Enter aceita")
                .limpavel(true)
                .mostrar(ui);
            self.anotar("combobox", &r.eventos);
            let r = Combobox::new("cb-livre", &ps, &mut self.texto_livre, &mut self.pais_livre)
                .rotulo("País (aceita valor livre)")
                .valor_livre(true)
                .ajuda("Enter sem escolher uma opção usa o texto")
                .mostrar(ui);
            self.anotar("combobox livre", &r.eventos);
        });
        ui.label(format!(
            "id escolhido: {:?}  ·  texto: «{}»",
            self.pais, self.texto_pais
        ));
        ui.add_space(12.0);
    }

    fn multi(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[2].nome);
        let ts = tags();
        let pers = vec![("t-removida".to_owned(), "Etiqueta apagada".to_owned())];
        ui.horizontal_wrapped(|ui| {
            let r = MultiSelect::new("ms-tags", &ts, &mut self.tags)
                .rotulo("Etiquetas")
                .rotulos_persistidos(&pers)
                .ajuda("Há uma etiqueta removida: o chip fica em aviso")
                .mostrar(ui);
            self.anotar("multi-select", &r.eventos);
            let r = MultiSelect::new("ms-muitas", &ts, &mut self.muitas_tags)
                .rotulo("Muitas etiquetas (excesso vira +N)")
                .largura(260.0)
                .mostrar(ui);
            self.anotar("multi-select", &r.eventos);
            let mut vazio: Vec<String> = Vec::new();
            MultiSelect::new("ms-vazio", &ts, &mut vazio)
                .rotulo("Vazio")
                .placeholder("Nenhuma etiqueta")
                .mostrar(ui);
            let mut v = self.tags.clone();
            MultiSelect::new("ms-desab", &ts, &mut v)
                .rotulo("Desabilitado")
                .desabilitado("Somente administradores")
                .mostrar(ui);
        });
        ui.add_space(12.0);
    }

    fn autocomplete(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[3].nome);
        let agora = ui.input(|i| i.time);
        let carregando = self.buscando_ate.is_some_and(|t| agora < t);
        if let (Some(t), false) = (self.buscando_ate, carregando) {
            let _ = t;
            self.buscando_ate = None;
            if let Some(q) = self.consulta_pendente.take() {
                self.sugestoes = sugestoes_para(&q);
            }
        } else if carregando {
            ui.ctx().request_repaint();
        }
        let r = Autocomplete::new("ac-cidade", &self.sugestoes, &mut self.consulta)
            .rotulo("Cidade")
            .ajuda("Simula uma busca remota de 1 s")
            .minimo_de_caracteres(2)
            .carregando(carregando)
            .mostrar(ui);
        for e in &r.eventos {
            if let EventoSelecao::Consultar(q) = e {
                self.buscando_ate = Some(agora + 1.0);
                self.consulta_pendente = Some(q.clone());
                self.sugestoes.clear();
            }
        }
        self.anotar("autocomplete", &r.eventos);
        ui.add_space(12.0);
    }

    fn listas(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[4].nome);
        let its = itens();
        ui.horizontal_wrapped(|ui| {
            let r = Listbox::new("lb-simples", &its, &mut self.simples)
                .rotulo("Simples")
                .linhas_visiveis(6)
                .largura(200.0)
                .mostrar(ui);
            self.anotar("listbox", &r.eventos);
            let pers = vec![("i-removido".to_owned(), "Item apagado".to_owned())];
            if !self.multipla.contains(&"i-removido".to_owned()) && self.multipla.len() == 2 {
                self.multipla.push("i-removido".to_owned());
            }
            let r = Listbox::new("lb-multipla", &its, &mut self.multipla)
                .rotulo("Múltipla (Shift, Ctrl, Ctrl+A)")
                .modo(ModoDaLista::Multipla)
                .rotulos_persistidos(&pers)
                .linhas_visiveis(6)
                .largura(220.0)
                .mostrar(ui);
            self.anotar("listbox", &r.eventos);
            let vazia: Vec<Opcao<String>> = Vec::new();
            let mut v: Vec<String> = Vec::new();
            Listbox::new("lb-vazia", &vazia, &mut v)
                .rotulo("Vazia")
                .linhas_visiveis(3)
                .largura(160.0)
                .mostrar(ui);
        });
        ui.add_space(12.0);
    }

    fn chips_e_grupos(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[5].nome);
        ui.horizontal_wrapped(|ui| {
            let nomes = ["Abertos", "Atribuídos a mim", "Arquivados"];
            for (i, n) in nomes.iter().enumerate() {
                let r = ChipDeFiltro::new(("chip", i), n, &mut self.filtros[i]).mostrar(ui);
                if r.resposta.changed() {
                    self.ultimo_evento = format!("chip {n}: {}", self.filtros[i]);
                }
            }
            if self.chip_visivel {
                let mut ligado = true;
                let r = ChipDeFiltro::new("chip-rem", "Removível", &mut ligado)
                    .removivel(true)
                    .icone("★")
                    .mostrar(ui);
                if r.evento == Some(EventoDoChip::Removeu) {
                    self.chip_visivel = false;
                }
            } else if ui.button("Restaurar chip removido").clicked() {
                self.chip_visivel = true;
            }
            let mut d = false;
            ChipDeFiltro::new("chip-desab", "Sem itens", &mut d)
                .desabilitado("Nenhum item neste filtro")
                .mostrar(ui);
        });
        ui.add_space(12.0);
        ui.heading(FICHAS[6].nome);
        let es = estilos();
        ui.horizontal_wrapped(|ui| {
            let r = ToggleDeGrupo::new("tg", &es, &mut self.estilos)
                .rotulo("Estilo")
                .mostrar(ui);
            self.anotar("toggle", &r.eventos);
            let mut um = self.estilos.clone();
            ToggleDeGrupo::new("tg-min", &es, &mut um)
                .rotulo("Mínimo um")
                .minimo_um(true)
                .mostrar(ui);
            let mut des = self.estilos.clone();
            ToggleDeGrupo::new("tg-des", &es, &mut des)
                .rotulo("Desabilitado")
                .desabilitado("Somente leitura neste documento")
                .mostrar(ui);
        });
        ui.add_space(12.0);
    }

    fn dispositivos(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[7].nome);
        let ds = dispositivos();
        ui.horizontal_wrapped(|ui| {
            ui.vertical(|ui| {
                let r = EscolhaDeDispositivo::new("dev", &ds, &mut self.saida)
                    .rotulo("Saída de áudio")
                    .mostrar(ui);
                self.anotar("dispositivo", &r.eventos);
            });
            ui.vertical(|ui| {
                ui.label("Dispositivo guardado que sumiu:");
                EscolhaDeDispositivo::new("dev-removido", &ds, &mut self.saida_removida)
                    .rotulo_persistido("Microfone USB")
                    .rotulo("Saída")
                    .mostrar(ui);
            });
            ui.vertical(|ui| {
                ui.label("Sem dispositivos:");
                let vazio: Vec<Dispositivo<String>> = Vec::new();
                let mut v: Option<String> = None;
                EscolhaDeDispositivo::new("dev-vazio", &vazio, &mut v)
                    .rotulo("Nenhum")
                    .mostrar(ui);
                ui.weak("Nenhum dispositivo encontrado");
            });
        });
        ui.add_space(12.0);
    }

    fn sequencia(&mut self, ui: &mut egui::Ui) {
        ui.heading(FICHAS[8].nome);
        let mut etapas = vec![
            Etapa::nova("Origem"),
            Etapa::nova("Destino").com_descricao("Onde salvar"),
            Etapa::nova("Revisão"),
            Etapa::nova("Concluir com um nome de etapa muito comprido"),
        ];
        if self.etapa_com_erro {
            etapas[0] = Etapa::nova("Origem")
                .com_erro()
                .com_descricao("Arquivo ausente");
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.etapa > 0, egui::Button::new("Anterior"))
                .clicked()
            {
                self.etapa -= 1;
            }
            if ui
                .add_enabled(self.etapa + 1 < etapas.len(), egui::Button::new("Próximo"))
                .clicked()
            {
                self.etapa += 1;
            }
            ui.checkbox(&mut self.etapa_com_erro, "Etapa 1 com erro");
        });
        let (_, voltar) = Stepper::new("st-h", &etapas, self.etapa).mostrar(ui);
        if let Some(i) = voltar {
            self.etapa = i;
            self.ultimo_evento = format!("stepper: voltar para a etapa {}", i + 1);
        }
        ui.add_space(6.0);
        ui.scope(|ui| {
            ui.set_max_width(260.0);
            if let (_, Some(i)) = Stepper::new("st-v", &etapas, self.etapa)
                .vertical()
                .mostrar(ui)
            {
                self.etapa = i;
            }
        });
        ui.add_space(12.0);

        ui.heading(FICHAS[9].nome);
        let resumo = format!(
            "{}–{} de 487",
            (self.pagina - 1) * self.tamanho + 1,
            (self.pagina * self.tamanho).min(487)
        );
        let (_, ev) = Paginacao::new("pg", 487, &mut self.pagina, &mut self.tamanho)
            .resumo(&resumo)
            .mostrar(ui);
        if let Some(e) = ev.last() {
            self.ultimo_evento = format!("paginação: {e:?}");
        }
        ui.add_space(6.0);
        Paginacao::new(
            "pg-poucas",
            18,
            &mut self.pagina_pequena,
            &mut self.tamanho_pequeno,
        )
        .tamanhos(&[])
        .resumo("Sem seletor de tamanho")
        .mostrar(ui);
        let (mut p, mut t) = (2usize, 10usize);
        Paginacao::new("pg-desab", 300, &mut p, &mut t)
            .desabilitado("Carregando a lista")
            .mostrar(ui);
        ui.add_space(12.0);
    }
}
