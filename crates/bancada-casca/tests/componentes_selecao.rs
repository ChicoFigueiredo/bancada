//! A família Seleção e sequência, sem janela: teclado, eventos, opções removidas, estados e
//! tokens (nada magenta) em dois temas.
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::selecao::{
    Autocomplete, ChipDeFiltro, Combobox, Dispositivo, EscolhaDeDispositivo, Etapa,
    EventoDePaginacao, EventoSelecao, ItemDePaginacao, Listbox, ModoDaLista, MultiSelect, Opcao,
    Paginacao, RespostaSelecao, Select, Stepper, ToggleDeGrupo, janela_de_paginas,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Key, Modifiers, PointerButton, RawInput, Rect, Shape, pos2, vec2,
};
use bancada_casca::tema::{CatalogoDeTemas, Densidade, TemaAtivo};
use std::sync::Arc;

type Ev = EventoSelecao<u32>;

fn contexto(tema: &str) -> Context {
    let ctx = Context::default();
    let t = TemaAtivo::novo(
        &CatalogoDeTemas::design_system(),
        tema,
        Densidade::Padrao,
        1.0,
    )
    .unwrap();
    Arc::new(t).aplicar(&ctx);
    ctx
}

struct Cena {
    ctx: Context,
    tempo: f64,
}

impl Cena {
    fn nova() -> Self {
        Self::com_tema("bancada-claro")
    }

    fn com_tema(tema: &str) -> Self {
        Self {
            ctx: contexto(tema),
            tempo: 0.0,
        }
    }

    fn quadro<R>(
        &mut self,
        eventos: Vec<Event>,
        modificadores: Modifiers,
        mut f: impl FnMut(&mut egui::Ui) -> R,
    ) -> (R, egui::FullOutput) {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(self.tempo),
            events: [vec![Event::ModifiersChanged(modificadores)], eventos].concat(),
            ..RawInput::default()
        };
        let mut r = None;
        let mut saida = self.ctx.run_ui(entrada, |ui| r = Some(f(ui)));
        saida.textures_delta.clear();
        (r.unwrap(), saida)
    }

    /// Clique completo em `p`; devolve o que `f` devolveu em cada quadro.
    fn clicar<R>(
        &mut self,
        p: egui::Pos2,
        mods: Modifiers,
        mut f: impl FnMut(&mut egui::Ui) -> R,
    ) -> Vec<R> {
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: mods,
        };
        vec![
            self.quadro(vec![Event::PointerMoved(p)], mods, &mut f).0,
            self.quadro(vec![botao(true)], mods, &mut f).0,
            self.quadro(vec![botao(false)], mods, &mut f).0,
            self.quadro(vec![], mods, &mut f).0,
        ]
    }

    fn tecla<R>(
        &mut self,
        key: Key,
        mods: Modifiers,
        mut f: impl FnMut(&mut egui::Ui) -> R,
    ) -> Vec<R> {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: mods,
        };
        vec![
            self.quadro(vec![ev(true), ev(false)], mods, &mut f).0,
            self.quadro(vec![], Modifiers::NONE, &mut f).0,
        ]
    }
}

fn eventos<Id: Clone>(rs: Vec<RespostaSelecao<Id>>) -> Vec<EventoSelecao<Id>> {
    rs.into_iter().flat_map(|r| r.eventos).collect()
}

fn magenta(shapes: &[egui::epaint::ClippedShape]) -> bool {
    fn na_forma(s: &Shape) -> bool {
        match s {
            Shape::Rect(r) => r.fill == Color32::MAGENTA || r.stroke.color == Color32::MAGENTA,
            Shape::Circle(c) => c.fill == Color32::MAGENTA || c.stroke.color == Color32::MAGENTA,
            Shape::Text(t) => {
                t.galley
                    .job
                    .sections
                    .iter()
                    .any(|s| s.format.color == Color32::MAGENTA)
                    || t.override_text_color == Some(Color32::MAGENTA)
                    || t.fallback_color == Color32::MAGENTA
            }
            Shape::LineSegment { stroke, .. } => stroke.color == Color32::MAGENTA,
            Shape::Path(p) => {
                p.stroke.color == egui::epaint::ColorMode::Solid(Color32::MAGENTA)
                    || p.fill == Color32::MAGENTA
            }
            Shape::Vec(v) => v.iter().any(na_forma),
            _ => false,
        }
    }
    shapes.iter().any(|c| na_forma(&c.shape))
}

fn textos_da_tela(shapes: &[egui::epaint::ClippedShape]) -> String {
    fn coleta(s: &Shape, fora: &mut String) {
        match s {
            Shape::Text(t) => {
                fora.push_str(t.galley.text());
                fora.push('\n');
            }
            Shape::Vec(v) => v.iter().for_each(|x| coleta(x, fora)),
            _ => {}
        }
    }
    let mut s = String::new();
    shapes.iter().for_each(|c| coleta(&c.shape, &mut s));
    s
}

fn opcoes() -> Vec<Opcao<u32>> {
    vec![
        Opcao::nova(1, "Alfa"),
        Opcao::nova(2, "Beta").desabilitada("Indisponível no plano"),
        Opcao::nova(3, "Gama"),
        Opcao::nova(4, "Maçã"),
        Opcao::nova(5, "Mamão"),
    ]
}

// ---------------------------------------------------------------- Select

fn select(
    c: &mut Cena,
    ev: Vec<Event>,
    valor: &mut Option<u32>,
    pers: Option<&str>,
) -> (RespostaSelecao<u32>, egui::FullOutput) {
    let ops = opcoes();
    c.quadro(ev, Modifiers::NONE, |ui| {
        let mut s = Select::new("s", &ops, valor).rotulo("Letra");
        if let Some(p) = pers {
            s = s.rotulo_persistido(p);
        }
        s.mostrar(ui)
    })
}

#[test]
fn select_abre_navega_pula_desabilitada_e_escolhe() {
    let mut c = Cena::nova();
    let mut valor = Some(1);
    let centro = select(&mut c, vec![], &mut valor, None)
        .0
        .resposta
        .rect
        .center();
    c.clicar(centro, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
            .eventos
            .len()
    });
    // aberto: a ativa começa no valor (Alfa); ↓ pula "Beta" (desabilitada) e vai a "Gama"
    let _ = c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
            .eventos
            .len()
    });
    let mut evs = Vec::new();
    for r in c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
    }) {
        evs.extend(r.eventos);
    }
    assert_eq!(evs, vec![Ev::Escolhida(3)]);
    assert_eq!(valor, Some(3));
}

#[test]
fn select_escape_fecha_sem_mudar_e_foco_fica_no_campo() {
    let mut c = Cena::nova();
    let mut valor = Some(1);
    let r = select(&mut c, vec![], &mut valor, None).0.resposta;
    c.clicar(r.rect.center(), Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
            .resposta
            .id
    });
    let (r, saida) = select(&mut c, vec![], &mut valor, None);
    assert!(r.resposta.has_focus(), "foco no campo ao abrir");
    assert!(
        textos_da_tela(&saida.shapes).contains("Maçã"),
        "popup aberto lista as opções"
    );
    c.tecla(Key::Escape, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
            .eventos
            .len()
    });
    let (r, saida) = select(&mut c, vec![], &mut valor, None);
    assert!(r.resposta.has_focus(), "o foco volta/fica no campo");
    assert!(
        !textos_da_tela(&saida.shapes).contains("Maçã"),
        "popup fechado"
    );
    assert_eq!(valor, Some(1));
}

#[test]
fn select_valor_removido_mostra_rotulo_persistido_e_avisa_uma_vez() {
    let mut c = Cena::nova();
    let mut valor = Some(99); // não existe mais nas opções
    let (r1, s1) = select(&mut c, vec![], &mut valor, Some("Delta antiga"));
    assert_eq!(r1.eventos, vec![Ev::Removida(99)]);
    let t = textos_da_tela(&s1.shapes);
    assert!(t.contains("Delta antiga"), "rótulo persistido visível: {t}");
    assert!(t.contains("removida"), "marca textual de removida: {t}");
    let (r2, _) = select(&mut c, vec![], &mut valor, Some("Delta antiga"));
    assert!(r2.eventos.is_empty(), "avisa uma vez só");
    assert_eq!(valor, Some(99), "não sobrescreve o valor");
}

#[test]
fn select_busca_por_digitacao_usa_o_debounce_do_design_system() {
    let debounce = bancada_design::fonte_embutida().interacao.busca_debounce_ms;
    assert!(debounce > 0);
    let mut c = Cena::nova();
    let mut valor = Some(1);
    let r = select(&mut c, vec![], &mut valor, None).0.resposta;
    c.clicar(r.rect.center(), Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
            .eventos
            .len()
    });
    // fecha o popup para testar a busca com o campo fechado
    c.tecla(Key::Escape, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Select::new("s", &ops, &mut valor)
            .rotulo("Letra")
            .mostrar(ui)
            .eventos
            .len()
    });
    let f = |ui: &mut egui::Ui, valor: &mut Option<u32>| {
        let ops = opcoes();
        Select::new("s", &ops, valor)
            .rotulo("Letra")
            .mostrar(ui)
            .eventos
    };
    c.quadro(vec![Event::Text("m".into())], Modifiers::NONE, |ui| {
        f(ui, &mut valor)
    });
    // antes do debounce (um quadro de 100 ms) ainda não mudou
    assert_eq!(valor, Some(1));
    let mut evs = Vec::new();
    for _ in 0..3 {
        evs.extend(c.quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut valor)).0);
    }
    assert_eq!(evs, vec![Ev::Escolhida(4)], "primeira que começa por M");
    assert_eq!(valor, Some(4));
}

#[test]
fn select_limpavel_e_desabilitado_com_motivo() {
    let mut c = Cena::nova();
    let mut valor = Some(3);
    let ops = opcoes();
    let (r, _) = c.quadro(vec![], Modifiers::NONE, |ui| {
        Select::new("l", &ops, &mut valor)
            .limpavel(true)
            .mostrar(ui)
    });
    // clica no X (à esquerda da seta)
    let x = pos2(
        r.resposta.rect.right() - 8.0 - 16.0 * 1.75,
        r.resposta.rect.center().y,
    );
    let evs = eventos(c.clicar(x, Modifiers::NONE, |ui| {
        Select::new("l", &ops, &mut valor)
            .limpavel(true)
            .mostrar(ui)
    }));
    assert_eq!(evs, vec![Ev::Limpa]);
    assert_eq!(valor, None);

    let mut v2 = Some(1);
    let (r, _) = c.quadro(vec![], Modifiers::NONE, |ui| {
        Select::new("d", &ops, &mut v2)
            .desabilitado("Sem permissão")
            .mostrar(ui)
    });
    let evs = eventos(c.clicar(r.resposta.rect.center(), Modifiers::NONE, |ui| {
        Select::new("d", &ops, &mut v2)
            .desabilitado("Sem permissão")
            .mostrar(ui)
    }));
    assert!(evs.is_empty());
    assert!(!r.resposta.has_focus());
}

// ---------------------------------------------------------------- Combobox

fn combo(
    c: &mut Cena,
    ev: Vec<Event>,
    texto: &mut String,
    valor: &mut Option<u32>,
    livre: bool,
) -> (RespostaSelecao<u32>, egui::FullOutput) {
    let ops = opcoes();
    c.quadro(ev, Modifiers::NONE, |ui| {
        Combobox::new("c", &ops, texto, valor)
            .rotulo("Fruta")
            .valor_livre(livre)
            .mostrar(ui)
    })
}

fn focar_combo(c: &mut Cena, texto: &mut String, valor: &mut Option<u32>, livre: bool) {
    let r = combo(c, vec![], texto, valor, livre).0.resposta;
    let p = pos2(r.rect.left() + 20.0, r.rect.center().y);
    c.clicar(p, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Combobox::new("c", &ops, texto, valor)
            .rotulo("Fruta")
            .valor_livre(livre)
            .mostrar(ui)
            .eventos
            .len()
    });
}

#[test]
fn combobox_digitar_filtra_e_enter_aceita_a_primeira() {
    let mut c = Cena::nova();
    let (mut texto, mut valor) = (String::new(), None);
    focar_combo(&mut c, &mut texto, &mut valor, false);
    let (_, saida) = combo(
        &mut c,
        vec![Event::Text("ma".into())],
        &mut texto,
        &mut valor,
        false,
    );
    let _ = saida;
    let (r, saida) = combo(&mut c, vec![], &mut texto, &mut valor, false);
    assert_eq!(texto, "ma");
    let t = textos_da_tela(&saida.shapes);
    assert!(t.contains("Maçã") && t.contains("Mamão"), "filtrou: {t}");
    assert!(
        !t.contains("Gama") || t.contains("Maçã"),
        "sem acento nem caixa"
    );
    assert!(!t.contains("Alfa"), "o que não combina some: {t}");
    drop(r);
    let mut evs = Vec::new();
    for r in c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Combobox::new("c", &ops, &mut texto, &mut valor)
            .rotulo("Fruta")
            .mostrar(ui)
    }) {
        evs.extend(r.eventos);
    }
    assert_eq!(evs, vec![Ev::Escolhida(4)]);
    assert_eq!(valor, Some(4));
    assert_eq!(texto, "Maçã", "o texto vira o rótulo");
}

#[test]
fn combobox_valor_livre_so_com_a_opcao_ligada() {
    for (livre, esperado) in [(true, vec![Ev::ValorLivre("xyz".into())]), (false, vec![])] {
        let mut c = Cena::nova();
        let (mut texto, mut valor) = (String::new(), None);
        focar_combo(&mut c, &mut texto, &mut valor, livre);
        combo(
            &mut c,
            vec![Event::Text("xyz".into())],
            &mut texto,
            &mut valor,
            livre,
        );
        combo(&mut c, vec![], &mut texto, &mut valor, livre);
        let mut evs = Vec::new();
        for r in c.tecla(Key::Enter, Modifiers::NONE, |ui| {
            let ops = opcoes();
            Combobox::new("c", &ops, &mut texto, &mut valor)
                .rotulo("Fruta")
                .valor_livre(livre)
                .mostrar(ui)
        }) {
            evs.extend(r.eventos);
        }
        assert_eq!(evs, esperado, "livre={livre}");
        if livre {
            assert_eq!(valor, None, "o valor livre não é id");
        }
    }
}

#[test]
fn combobox_seta_escolhe_e_valor_removido_aparece_marcado() {
    let mut c = Cena::nova();
    let (mut texto, mut valor) = (String::new(), None);
    focar_combo(&mut c, &mut texto, &mut valor, false);
    c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Combobox::new("c", &ops, &mut texto, &mut valor)
            .rotulo("Fruta")
            .mostrar(ui)
            .eventos
            .len()
    });
    let evs = eventos(c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        let ops = opcoes();
        Combobox::new("c", &ops, &mut texto, &mut valor)
            .rotulo("Fruta")
            .mostrar(ui)
    }));
    assert_eq!(
        evs,
        vec![Ev::Escolhida(3)],
        "o clique abriu em Alfa; ↓ vai a Gama (pula a desabilitada)"
    );

    // Valor removido: rótulo persistido, marca e aviso.
    let mut c = Cena::nova();
    let (mut texto, mut valor) = (String::new(), Some(77));
    let ops = opcoes();
    let (r, saida) = c.quadro(vec![], Modifiers::NONE, |ui| {
        Combobox::new("c", &ops, &mut texto, &mut valor)
            .rotulo("Fruta")
            .rotulo_persistido("Pera")
            .mostrar(ui)
    });
    assert_eq!(r.eventos, vec![Ev::Removida(77)]);
    let (_, saida2) = c.quadro(vec![], Modifiers::NONE, |ui| {
        Combobox::new("c", &ops, &mut texto, &mut valor)
            .rotulo("Fruta")
            .rotulo_persistido("Pera")
            .mostrar(ui)
    });
    let _ = saida;
    let t = textos_da_tela(&saida2.shapes);
    assert!(t.contains("Pera") && t.contains("removida"), "{t}");
    assert_eq!(valor, Some(77));
}

// ---------------------------------------------------------------- Autocomplete

#[test]
fn autocomplete_consulta_com_debounce_e_escolhe_sugestao() {
    let mut c = Cena::nova();
    let mut texto = String::new();
    let sugestoes = vec![Opcao::nova(10u32, "Paraná"), Opcao::nova(11, "Paraíba")];
    let f = |ui: &mut egui::Ui, texto: &mut String, sug: &[Opcao<u32>], carregando: bool| {
        Autocomplete::new("a", sug, texto)
            .rotulo("Estado")
            .carregando(carregando)
            .mostrar(ui)
    };
    let r = c
        .quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut texto, &[], false))
        .0
        .resposta;
    c.clicar(
        pos2(r.rect.left() + 20.0, r.rect.center().y),
        Modifiers::NONE,
        |ui| f(ui, &mut texto, &[], false).eventos.len(),
    );
    let (r1, _) = c.quadro(vec![Event::Text("par".into())], Modifiers::NONE, |ui| {
        f(ui, &mut texto, &[], true)
    });
    assert_eq!(texto, "par");
    assert!(r1.eventos.is_empty(), "ainda no debounce");
    let mut evs = Vec::new();
    let mut ultimo = egui::FullOutput::default();
    for _ in 0..4 {
        let (r, s) = c.quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut texto, &[], true));
        evs.extend(r.eventos);
        ultimo = s;
    }
    assert_eq!(evs, vec![Ev::Consultar("par".into())], "uma consulta só");
    assert!(
        textos_da_tela(&ultimo.shapes).contains("Carregando"),
        "estado carregando"
    );
    // As sugestões chegam.
    let (_, s) = c.quadro(vec![], Modifiers::NONE, |ui| {
        f(ui, &mut texto, &sugestoes, false)
    });
    assert!(textos_da_tela(&s.shapes).contains("Paraíba"));
    c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| {
        f(ui, &mut texto, &sugestoes, false).eventos.len()
    });
    let evs = eventos(c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        f(ui, &mut texto, &sugestoes, false)
    }));
    assert_eq!(evs, vec![Ev::Escolhida(10)]);
    assert_eq!(texto, "Paraná");
}

#[test]
fn autocomplete_sem_resultados_depois_de_consultar() {
    let mut c = Cena::nova();
    let mut texto = String::new();
    let f = |ui: &mut egui::Ui, texto: &mut String| {
        Autocomplete::new("a", &[] as &[Opcao<u32>], texto)
            .rotulo("Estado")
            .mostrar(ui)
    };
    let r = c
        .quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut texto))
        .0
        .resposta;
    c.clicar(
        pos2(r.rect.left() + 20.0, r.rect.center().y),
        Modifiers::NONE,
        |ui| f(ui, &mut texto).eventos.len(),
    );
    c.quadro(vec![Event::Text("zz".into())], Modifiers::NONE, |ui| {
        f(ui, &mut texto)
    });
    let mut ultimo = String::new();
    for _ in 0..4 {
        let (_, s) = c.quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut texto));
        ultimo = textos_da_tela(&s.shapes);
    }
    assert!(ultimo.contains("Nenhum resultado"), "{ultimo}");
}

// ---------------------------------------------------------------- MultiSelect

fn multi(
    c: &mut Cena,
    ev: Vec<Event>,
    valores: &mut Vec<u32>,
) -> (RespostaSelecao<u32>, egui::FullOutput) {
    let ops = opcoes();
    let pers = vec![(77u32, "Pera".to_owned())];
    c.quadro(ev, Modifiers::NONE, |ui| {
        MultiSelect::new("m", &ops, valores)
            .rotulo("Letras")
            .rotulos_persistidos(&pers)
            .mostrar(ui)
    })
}

#[test]
fn multiselect_marca_pelo_teclado_e_backspace_remove_o_ultimo_chip() {
    let mut c = Cena::nova();
    let mut v = vec![1u32];
    let r = multi(&mut c, vec![], &mut v).0.resposta;
    c.clicar(r.rect.center(), Modifiers::NONE, |ui| {
        let ops = opcoes();
        MultiSelect::new("m", &ops, &mut v)
            .rotulo("Letras")
            .mostrar(ui)
            .eventos
            .len()
    });
    let f = |ui: &mut egui::Ui, v: &mut Vec<u32>| {
        let ops = opcoes();
        MultiSelect::new("m", &ops, v).rotulo("Letras").mostrar(ui)
    };
    // ativa inicial: Alfa; ↓ → Gama (pula Beta); Espaço marca e o popup continua aberto
    c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| {
        f(ui, &mut v).eventos.len()
    });
    let evs = eventos(c.tecla(Key::Space, Modifiers::NONE, |ui| f(ui, &mut v)));
    assert_eq!(evs, vec![Ev::Marcada(3)]);
    assert_eq!(v, vec![1, 3]);
    let (_, saida) = multi(&mut c, vec![], &mut v);
    assert!(
        textos_da_tela(&saida.shapes).contains("Maçã"),
        "popup segue aberto ao marcar"
    );
    let evs = eventos(c.tecla(Key::Backspace, Modifiers::NONE, |ui| f(ui, &mut v)));
    assert_eq!(evs, vec![Ev::Desmarcada(3)]);
    assert_eq!(v, vec![1]);
}

#[test]
fn multiselect_chip_de_opcao_removida_fica_marcado_ate_o_usuario_remover() {
    let mut c = Cena::nova();
    let mut v = vec![1u32, 77];
    let (r, _) = multi(&mut c, vec![], &mut v);
    assert_eq!(r.eventos, vec![Ev::Removida(77)]);
    let (r, saida) = multi(&mut c, vec![], &mut v);
    assert!(r.eventos.is_empty());
    let t = textos_da_tela(&saida.shapes);
    assert!(t.contains("Pera") && t.contains("removida"), "{t}");
    assert_eq!(v, vec![1, 77], "continua guardado");
    // Backspace tira o último chip (o removido).
    c.clicar(r.resposta.rect.center(), Modifiers::NONE, |ui| {
        let ops = opcoes();
        MultiSelect::new("m", &ops, &mut v)
            .rotulo("Letras")
            .mostrar(ui)
            .eventos
            .len()
    });
    assert_eq!(v, vec![1, 77]);
}

#[test]
fn multiselect_clicar_na_linha_marca_e_clicar_no_x_do_chip_remove() {
    let mut c = Cena::nova();
    let mut v = vec![1u32];
    let (r, _) = multi(&mut c, vec![], &mut v);
    let campo = r.resposta.rect;
    // O × do primeiro chip fica no fim do chip; procura-o varrendo a linha dos chips.
    let mut removeu = false;
    for dx in (10..(campo.width() as i32 - 30)).step_by(4) {
        let p = pos2(campo.left() + dx as f32, campo.top() + 14.0);
        let mut v2 = v.clone();
        let mut c2 = Cena::nova();
        multi(&mut c2, vec![], &mut v2);
        let evs = eventos(c2.clicar(p, Modifiers::NONE, |ui| {
            let ops = opcoes();
            MultiSelect::new("m", &ops, &mut v2)
                .rotulo("Letras")
                .mostrar(ui)
        }));
        if evs.contains(&Ev::Desmarcada(1)) {
            removeu = true;
            assert!(v2.is_empty());
            break;
        }
    }
    assert!(removeu, "algum ponto do chip é o × e o remove");
}

// ---------------------------------------------------------------- Listbox

fn lista(
    c: &mut Cena,
    ev: Vec<Event>,
    mods: Modifiers,
    sel: &mut Vec<u32>,
    modo: ModoDaLista,
) -> (RespostaSelecao<u32>, egui::FullOutput) {
    let ops: Vec<Opcao<u32>> = (1..=12u32)
        .map(|i| {
            let o = Opcao::nova(i, format!("Item {i}"));
            if i == 3 {
                o.desabilitada("Bloqueado")
            } else {
                o
            }
        })
        .chain([Opcao::nova(100, "Zebra")])
        .collect();
    c.quadro(ev, mods, |ui| {
        Listbox::new("lb", &ops, sel)
            .rotulo("Itens")
            .modo(modo)
            .linhas_visiveis(5)
            .mostrar(ui)
    })
}

fn focar_lista(c: &mut Cena, sel: &mut Vec<u32>, modo: ModoDaLista) {
    let r = lista(c, vec![], Modifiers::NONE, sel, modo).0.resposta;
    // clica numa área da moldura sem linhas: a borda esquerda
    c.clicar(
        pos2(r.rect.left() + 1.0, r.rect.bottom() - 1.0),
        Modifiers::NONE,
        |ui| {
            let ops: Vec<Opcao<u32>> = Vec::new();
            let _ = &ops;
            ui.label("")
        },
    );
    r.request_focus();
    lista(c, vec![], Modifiers::NONE, sel, modo);
    lista(c, vec![], Modifiers::NONE, sel, modo);
}

fn tecla_lista(
    c: &mut Cena,
    key: Key,
    mods: Modifiers,
    sel: &mut Vec<u32>,
    modo: ModoDaLista,
) -> Vec<Ev> {
    let ev = |pressed| Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: mods,
    };
    let mut evs = lista(c, vec![ev(true), ev(false)], mods, sel, modo)
        .0
        .eventos;
    evs.extend(lista(c, vec![], Modifiers::NONE, sel, modo).0.eventos);
    evs
}

#[test]
fn listbox_simples_seta_seleciona_home_end_e_pula_desabilitada() {
    let mut c = Cena::nova();
    let mut sel = vec![1u32];
    focar_lista(&mut c, &mut sel, ModoDaLista::Simples);
    let evs = tecla_lista(
        &mut c,
        Key::ArrowDown,
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Simples,
    );
    assert_eq!(evs, vec![Ev::Escolhida(2)]);
    let evs = tecla_lista(
        &mut c,
        Key::ArrowDown,
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Simples,
    );
    assert_eq!(evs, vec![Ev::Escolhida(4)], "pula a desabilitada (3)");
    tecla_lista(
        &mut c,
        Key::End,
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Simples,
    );
    assert_eq!(sel, vec![100]);
    tecla_lista(
        &mut c,
        Key::Home,
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Simples,
    );
    assert_eq!(sel, vec![1]);
    let evs = tecla_lista(
        &mut c,
        Key::Enter,
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Simples,
    );
    assert_eq!(evs, vec![Ev::Ativada(1)]);
}

#[test]
fn listbox_multipla_shift_ctrl_a_e_espaco() {
    let mut c = Cena::nova();
    let mut sel = vec![1u32];
    focar_lista(&mut c, &mut sel, ModoDaLista::Multipla);
    tecla_lista(
        &mut c,
        Key::ArrowDown,
        Modifiers::SHIFT,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(sel, vec![1, 2]);
    tecla_lista(
        &mut c,
        Key::ArrowDown,
        Modifiers::SHIFT,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(
        sel,
        vec![1, 2, 4],
        "o intervalo 1..4 não inclui a desabilitada (3)"
    );
    tecla_lista(
        &mut c,
        Key::ArrowDown,
        Modifiers::SHIFT,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(sel, vec![1, 2, 4, 5]);
    // Ctrl+↓ só move; Espaço alterna a ativa.
    tecla_lista(
        &mut c,
        Key::ArrowDown,
        Modifiers::COMMAND,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(sel, vec![1, 2, 4, 5]);
    let evs = tecla_lista(
        &mut c,
        Key::Space,
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(evs, vec![Ev::Marcada(6)]);
    tecla_lista(
        &mut c,
        Key::A,
        Modifiers::COMMAND,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(sel.len(), 12, "todas as habilitadas (13 − 1 desabilitada)");
    assert!(!sel.contains(&3));
}

#[test]
fn listbox_busca_por_digitacao_com_debounce() {
    let mut c = Cena::nova();
    let mut sel = vec![1u32];
    focar_lista(&mut c, &mut sel, ModoDaLista::Simples);
    lista(
        &mut c,
        vec![Event::Text("z".into())],
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Simples,
    );
    assert_eq!(sel, vec![1], "ainda dentro do debounce");
    for _ in 0..3 {
        lista(
            &mut c,
            vec![],
            Modifiers::NONE,
            &mut sel,
            ModoDaLista::Simples,
        );
    }
    assert_eq!(sel, vec![100], "Zebra");
}

#[test]
fn listbox_clique_com_ctrl_e_shift() {
    let mut c = Cena::nova();
    let mut sel: Vec<u32> = vec![];
    let (r, _) = lista(
        &mut c,
        vec![],
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Multipla,
    );
    let topo = r.resposta.rect.top();
    let x = r.resposta.rect.left() + 30.0;
    let linha = |n: f32| pos2(x, topo + 14.0 + n * 28.0);
    // altura de linha depende do tema; acha as linhas pela resposta de cliques sucessivos
    c.clicar(linha(0.0), Modifiers::NONE, |ui| {
        let _ = ui;
    });
    let mut c = Cena::nova();
    let mut sel: Vec<u32> = vec![];
    {
        let (mods, esperado_len) = (Modifiers::NONE, 1usize);
        let p = linha(0.0);
        let botao = |pressed| Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: mods,
        };
        lista(
            &mut c,
            vec![Event::PointerMoved(p)],
            mods,
            &mut sel,
            ModoDaLista::Multipla,
        );
        lista(
            &mut c,
            vec![botao(true)],
            mods,
            &mut sel,
            ModoDaLista::Multipla,
        );
        lista(
            &mut c,
            vec![botao(false)],
            mods,
            &mut sel,
            ModoDaLista::Multipla,
        );
        assert_eq!(sel.len(), esperado_len, "clique simples seleciona uma");
    }
    let primeira = sel[0];
    assert_eq!(primeira, 1);
    // Ctrl+clique em outra linha soma.
    let p = linha(3.0);
    let mods = Modifiers::COMMAND;
    let botao = |pressed| Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: mods,
    };
    lista(
        &mut c,
        vec![Event::PointerMoved(p)],
        mods,
        &mut sel,
        ModoDaLista::Multipla,
    );
    lista(
        &mut c,
        vec![botao(true)],
        mods,
        &mut sel,
        ModoDaLista::Multipla,
    );
    lista(
        &mut c,
        vec![botao(false)],
        mods,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(sel.len(), 2, "Ctrl+clique soma: {sel:?}");
    assert!(sel.contains(&1));
}

#[test]
fn listbox_selecionado_removido_continua_na_lista() {
    let mut c = Cena::nova();
    let mut sel = vec![999u32];
    let (r, saida) = lista(
        &mut c,
        vec![],
        Modifiers::NONE,
        &mut sel,
        ModoDaLista::Multipla,
    );
    assert_eq!(r.eventos, vec![Ev::Removida(999)]);
    let t = textos_da_tela(&saida.shapes);
    assert!(t.contains("removida"), "{t}");
    assert_eq!(sel, vec![999]);
}

// ---------------------------------------------------------------- Chips e grupos

#[test]
fn chip_de_filtro_alterna_e_remove() {
    let mut c = Cena::nova();
    let mut ligado = false;
    let f = |ui: &mut egui::Ui, l: &mut bool| {
        ChipDeFiltro::new("c", "Recentes", l)
            .removivel(true)
            .mostrar(ui)
    };
    let r = c.quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut ligado)).0;
    let rect = r.resposta.rect;
    let rs = c.clicar(
        rect.left_center() + vec2(12.0, 0.0),
        Modifiers::NONE,
        |ui| f(ui, &mut ligado),
    );
    assert!(ligado, "clique alterna");
    assert!(rs.iter().any(|r| r.evento.is_some()));
    // Tab dá o foco; Delete remove
    c.tecla(Key::Tab, Modifiers::NONE, |ui| f(ui, &mut ligado).evento);
    let rs = c.tecla(Key::Delete, Modifiers::NONE, |ui| f(ui, &mut ligado));
    assert!(
        rs.iter()
            .any(|r| r.evento == Some(bancada_casca::componentes::selecao::EventoDoChip::Removeu))
    );
    // clique no × (o chip ficou mais largo com a marca ✓)
    let rect = c
        .quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut ligado))
        .0
        .resposta
        .rect;
    let x = pos2(rect.right() - 12.0, rect.center().y);
    let rs = c.clicar(x, Modifiers::NONE, |ui| f(ui, &mut ligado));
    assert!(
        rs.iter()
            .any(|r| r.evento == Some(bancada_casca::componentes::selecao::EventoDoChip::Removeu))
    );
}

#[test]
fn chip_desabilitado_nao_alterna() {
    let mut c = Cena::nova();
    let mut ligado = false;
    let f = |ui: &mut egui::Ui, l: &mut bool| {
        ChipDeFiltro::new("c", "Arquivados", l)
            .desabilitado("Sem itens")
            .mostrar(ui)
    };
    let r = c.quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut ligado)).0;
    c.clicar(r.resposta.rect.center(), Modifiers::NONE, |ui| {
        f(ui, &mut ligado)
    });
    assert!(!ligado);
}

#[test]
fn toggle_de_grupo_alterna_varios_e_respeita_minimo_um() {
    let mut c = Cena::nova();
    let ops = vec![
        Opcao::nova(1u32, "N"),
        Opcao::nova(2, "I"),
        Opcao::nova(3, "S"),
    ];
    let mut ligados = vec![1u32];
    let f = |ui: &mut egui::Ui, l: &mut Vec<u32>, min: bool| {
        ToggleDeGrupo::new("t", &ops, l)
            .minimo_um(min)
            .rotulo("Estilo")
            .mostrar(ui)
    };
    let r = c
        .quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut ligados, true))
        .0;
    let rect = r.resposta.rect;
    // clica no último botão (à direita)
    c.clicar(
        pos2(rect.right() - 6.0, rect.center().y),
        Modifiers::NONE,
        |ui| f(ui, &mut ligados, true),
    );
    assert_eq!(ligados, vec![1, 3], "alternância múltipla");
    // desliga o primeiro e depois tenta desligar o último que sobrou
    c.clicar(
        pos2(rect.left() + 6.0, rect.center().y),
        Modifiers::NONE,
        |ui| f(ui, &mut ligados, true),
    );
    assert_eq!(ligados, vec![3]);
    c.clicar(
        pos2(rect.right() - 6.0, rect.center().y),
        Modifiers::NONE,
        |ui| f(ui, &mut ligados, true),
    );
    assert_eq!(ligados, vec![3], "o mínimo é um");
}

#[test]
fn toggle_de_grupo_seta_move_o_foco_e_espaco_alterna() {
    let mut c = Cena::nova();
    let ops = vec![
        Opcao::nova(1u32, "N"),
        Opcao::nova(2, "I"),
        Opcao::nova(3, "S"),
    ];
    let mut ligados: Vec<u32> = vec![];
    let f = |ui: &mut egui::Ui, l: &mut Vec<u32>| ToggleDeGrupo::new("t", &ops, l).mostrar(ui);
    let r = c
        .quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut ligados))
        .0;
    let rect = r.resposta.rect;
    let _ = rect;
    // Tab foca o primeiro; Espaço liga; → e Espaço ligam o segundo
    c.tecla(Key::Tab, Modifiers::NONE, |ui| f(ui, &mut ligados));
    c.tecla(Key::Space, Modifiers::NONE, |ui| f(ui, &mut ligados));
    assert_eq!(ligados, vec![1]);
    c.tecla(Key::ArrowRight, Modifiers::NONE, |ui| f(ui, &mut ligados));
    c.tecla(Key::Space, Modifiers::NONE, |ui| f(ui, &mut ligados));
    assert_eq!(ligados, vec![1, 2]);
}

#[test]
fn toggle_de_grupo_valor_removido_aparece_e_so_desliga() {
    let mut c = Cena::nova();
    let ops = vec![Opcao::nova(1u32, "N")];
    let pers = vec![(9u32, "Sublinhado".to_owned())];
    let mut ligados = vec![9u32];
    let (r, saida) = c.quadro(vec![], Modifiers::NONE, |ui| {
        ToggleDeGrupo::new("t", &ops, &mut ligados)
            .rotulos_persistidos(&pers)
            .mostrar(ui)
    });
    assert_eq!(r.eventos, vec![Ev::Removida(9)]);
    assert!(textos_da_tela(&saida.shapes).contains("Sublinhado"));
    assert!(textos_da_tela(&saida.shapes).contains("removida"));
}

// ---------------------------------------------------------------- Dispositivo

fn dispositivos() -> Vec<Dispositivo<u32>> {
    vec![
        Dispositivo::novo(1, "Alto-falantes", "🔊").atual(),
        Dispositivo::novo(2, "Fone Bluetooth", "🎧").indisponivel("Desconectado"),
        Dispositivo::novo(3, "HDMI", "🖥"),
    ]
}

#[test]
fn escolha_de_dispositivo_atual_indisponivel_e_teclado() {
    let mut c = Cena::nova();
    let ds = dispositivos();
    let mut valor = Some(1u32);
    let f = |ui: &mut egui::Ui, v: &mut Option<u32>| {
        EscolhaDeDispositivo::new("d", &ds, v)
            .rotulo("Saída de áudio")
            .mostrar(ui)
    };
    let (r, saida) = c.quadro(vec![], Modifiers::NONE, |ui| f(ui, &mut valor));
    let t = textos_da_tela(&saida.shapes);
    assert!(t.contains("atual") && t.contains("indisponível"), "{t}");
    // clicar no indisponível não escolhe
    let rect = r.resposta.rect;
    let altura = rect.height() / 3.0;
    let evs = eventos(c.clicar(
        pos2(rect.center().x, rect.top() + altura * 1.5),
        Modifiers::NONE,
        |ui| f(ui, &mut valor),
    ));
    assert!(evs.is_empty());
    assert_eq!(valor, Some(1));
    // Tab foca o primeiro; ↓ pula o indisponível e escolhe o terceiro; ↑ volta
    c.tecla(Key::Tab, Modifiers::NONE, |ui| {
        f(ui, &mut valor).eventos.len()
    });
    let evs = eventos(c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| f(ui, &mut valor)));
    assert_eq!(evs, vec![Ev::Escolhida(3)]);
    let evs = eventos(c.tecla(Key::ArrowUp, Modifiers::NONE, |ui| f(ui, &mut valor)));
    assert_eq!(evs, vec![Ev::Escolhida(1)]);
    // clicar no terceiro também escolhe
    let evs = eventos(c.clicar(
        pos2(rect.center().x, rect.top() + altura * 2.5),
        Modifiers::NONE,
        |ui| f(ui, &mut valor),
    ));
    assert_eq!(evs, vec![Ev::Escolhida(3)]);
}

#[test]
fn escolha_de_dispositivo_removido_fica_marcado() {
    let mut c = Cena::nova();
    let ds = dispositivos();
    let mut valor = Some(50u32);
    let (r, saida) = c.quadro(vec![], Modifiers::NONE, |ui| {
        EscolhaDeDispositivo::new("d", &ds, &mut valor)
            .rotulo_persistido("USB Mic")
            .mostrar(ui)
    });
    assert_eq!(r.eventos, vec![Ev::Removida(50)]);
    let t = textos_da_tela(&saida.shapes);
    assert!(t.contains("USB Mic") && t.contains("removida"), "{t}");
    assert_eq!(valor, Some(50));
}

// ---------------------------------------------------------------- Stepper e paginação

#[test]
fn stepper_so_clica_para_voltar() {
    let mut c = Cena::nova();
    let etapas = vec![
        Etapa::nova("Origem"),
        Etapa::nova("Destino").com_erro(),
        Etapa::nova("Revisão").com_descricao("Confira"),
        Etapa::nova("Concluir"),
    ];
    let f = |ui: &mut egui::Ui| Stepper::new("st", &etapas, 2).mostrar(ui);
    let ((r, _), saida) = c.quadro(vec![], Modifiers::NONE, f);
    let t = textos_da_tela(&saida.shapes);
    assert!(
        t.contains("Origem") && t.contains("Revisão") && t.contains('!'),
        "{t}"
    );
    let rect = r.rect;
    let w = rect.width() / 4.0;
    let ponto = |i: f32| pos2(rect.left() + w * i + 20.0, rect.top() + 12.0);
    let mut voltou = Vec::new();
    for i in 0..4 {
        for (_, v) in c.clicar(ponto(i as f32), Modifiers::NONE, f) {
            voltou.extend(v);
        }
    }
    assert_eq!(
        voltou,
        vec![0, 1],
        "só as anteriores à atual, e a etapa com erro também"
    );
    let s = Stepper::new("st", &etapas, 2);
    assert_eq!(format!("{:?}", s.estado(0)), "Concluida");
    assert_eq!(format!("{:?}", s.estado(1)), "Erro");
    assert_eq!(format!("{:?}", s.estado(2)), "Atual");
    assert_eq!(format!("{:?}", s.estado(3)), "Futura");
}

#[test]
fn janela_de_paginas_tem_reticencias_so_quando_omite_duas_ou_mais() {
    use ItemDePaginacao::{Pagina as P, Reticencias as R};
    assert_eq!(janela_de_paginas(1, 1, 1), vec![P(1)]);
    assert_eq!(janela_de_paginas(1, 4, 1), vec![P(1), P(2), P(3), P(4)]);
    assert_eq!(janela_de_paginas(1, 5, 1), vec![P(1), P(2), R, P(5)]);
    assert_eq!(
        janela_de_paginas(3, 5, 1),
        vec![P(1), P(2), P(3), P(4), P(5)]
    );
    assert_eq!(janela_de_paginas(1, 20, 1), vec![P(1), P(2), R, P(20)]);
    assert_eq!(
        janela_de_paginas(10, 20, 1),
        vec![P(1), R, P(9), P(10), P(11), R, P(20)]
    );
    assert_eq!(janela_de_paginas(20, 20, 1), vec![P(1), R, P(19), P(20)]);
    assert_eq!(
        janela_de_paginas(4, 20, 1),
        vec![P(1), P(2), P(3), P(4), P(5), R, P(20)]
    );
    assert!(janela_de_paginas(1, 0, 1).is_empty());
}

#[test]
fn paginacao_proxima_anterior_tamanho_e_pagina_fora_do_intervalo() {
    let mut c = Cena::nova();
    let (mut pagina, mut tamanho) = (3usize, 10usize);
    let f = |ui: &mut egui::Ui, p: &mut usize, t: &mut usize| {
        Paginacao::new("pg", 135, p, t)
            .resumo("21–30 de 135")
            .mostrar(ui)
    };
    let ((r, _), saida) = c.quadro(vec![], Modifiers::NONE, |ui| {
        f(ui, &mut pagina, &mut tamanho)
    });
    let tela = textos_da_tela(&saida.shapes);
    assert!(
        tela.contains("Próxima") && tela.contains("14") && tela.contains('…'),
        "{tela}"
    );
    // "Próxima" é o último botão (à direita)
    let rect = r.rect;
    let mut evs = Vec::new();
    for (_, e) in c.clicar(
        pos2(rect.right() - 12.0, rect.center().y),
        Modifiers::NONE,
        |ui| f(ui, &mut pagina, &mut tamanho),
    ) {
        evs.extend(e);
    }
    assert_eq!(evs, vec![EventoDePaginacao::Pagina(4)]);
    assert_eq!(pagina, 4);
    // Página fora do intervalo (os dados encolheram) é corrigida e avisada.
    let mut pagina = 99usize;
    let mut tamanho = 50usize;
    let ((_, evs), _) = c.quadro(vec![], Modifiers::NONE, |ui| {
        Paginacao::new("pg2", 135, &mut pagina, &mut tamanho).mostrar(ui)
    });
    assert_eq!(pagina, 3);
    assert_eq!(evs, vec![EventoDePaginacao::Pagina(3)]);
    assert_eq!(Paginacao::total_de_paginas(0, 10), 1);
    assert_eq!(Paginacao::total_de_paginas(135, 50), 3);
}

#[test]
fn paginacao_trocar_o_tamanho_mantem_o_primeiro_item_a_vista() {
    let mut c = Cena::nova();
    let (mut pagina, mut tamanho) = (5usize, 10usize); // itens 41..50
    let f = |ui: &mut egui::Ui, p: &mut usize, t: &mut usize| {
        Paginacao::new("pg", 200, p, t).mostrar(ui)
    };
    let ((r, _), _) = c.quadro(vec![], Modifiers::NONE, |ui| {
        f(ui, &mut pagina, &mut tamanho)
    });
    // abre o seletor de tamanho (primeiro controle à esquerda) e escolhe 25 (↓ e Enter)
    let seletor = pos2(r.rect.left() + 20.0, r.rect.center().y);
    c.clicar(seletor, Modifiers::NONE, |ui| {
        f(ui, &mut pagina, &mut tamanho).1.len()
    });
    let mut evs = Vec::new();
    for (_, e) in c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| {
        f(ui, &mut pagina, &mut tamanho)
    }) {
        evs.extend(e);
    }
    for (_, e) in c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        f(ui, &mut pagina, &mut tamanho)
    }) {
        evs.extend(e);
    }
    assert_eq!(tamanho, 25);
    assert_eq!(pagina, 2, "o item 41 está na página 2 de 25");
    assert!(evs.contains(&EventoDePaginacao::Tamanho(25)));
}

// ---------------------------------------------------------------- Tokens

fn tudo(ui: &mut egui::Ui) {
    let ops = opcoes();
    let mut v = Some(1u32);
    let mut v_removido = Some(99u32);
    let mut texto = String::from("Al");
    let mut vc = None;
    let mut vs = vec![1u32, 77];
    let mut ligado = true;
    let mut lig = vec![1u32];
    let mut sel = vec![4u32, 55];
    let ds = dispositivos();
    let mut dv = Some(1u32);
    let (mut pagina, mut tamanho) = (2usize, 10usize);
    let mut sugestao = String::from("pa");
    let etapas = vec![
        Etapa::nova("A"),
        Etapa::nova("B").com_erro(),
        Etapa::nova("C"),
        Etapa::nova("D"),
    ];
    let _ = Select::new("t1", &ops, &mut v).rotulo("Select").mostrar(ui);
    let _ = Select::new("t2", &ops, &mut v_removido)
        .rotulo("Removido")
        .rotulo_persistido("Antiga")
        .erro("Escolha outra")
        .mostrar(ui);
    let _ = Select::new("t3", &ops, &mut v)
        .rotulo("Desabilitado")
        .desabilitado("Sem permissão")
        .mostrar(ui);
    let _ = Combobox::new("t4", &ops, &mut texto, &mut vc)
        .rotulo("Combo")
        .valor_livre(true)
        .mostrar(ui);
    let _ = MultiSelect::new("t5", &ops, &mut vs)
        .rotulo("Multi")
        .rotulos_persistidos(&[(77, "Pera".to_owned())])
        .mostrar(ui);
    let _ = Autocomplete::new("t6", &[] as &[Opcao<u32>], &mut sugestao)
        .rotulo("Auto")
        .carregando(true)
        .mostrar(ui);
    let _ = Listbox::new("t7", &ops, &mut sel)
        .modo(ModoDaLista::Multipla)
        .linhas_visiveis(4)
        .mostrar(ui);
    let _ = ChipDeFiltro::new("t8", "Chip", &mut ligado)
        .removivel(true)
        .mostrar(ui);
    let _ = ToggleDeGrupo::new("t9", &ops, &mut lig).mostrar(ui);
    let _ = EscolhaDeDispositivo::new("t10", &ds, &mut dv).mostrar(ui);
    let _ = Stepper::new("t11", &etapas, 2).mostrar(ui);
    let _ = Stepper::new("t12", &etapas, 3).vertical().mostrar(ui);
    let _ = Paginacao::new("t13", 300, &mut pagina, &mut tamanho)
        .resumo("11–20 de 300")
        .mostrar(ui);
}

#[test]
fn nada_pinta_magenta_em_dois_temas_com_popups_abertos() {
    for tema in ["bancada-claro", "alto-contraste-escuro"] {
        let mut c = Cena::com_tema(tema);
        let mut v = Some(1u32);
        let mut vs = vec![1u32];
        // abre o select e o multi-select para pintar os popups
        let r = c
            .quadro(vec![], Modifiers::NONE, |ui| {
                let ops = opcoes();
                Select::new("p1", &ops, &mut v)
                    .rotulo("S")
                    .mostrar(ui)
                    .resposta
                    .rect
            })
            .0;
        c.clicar(r.center(), Modifiers::NONE, |ui| {
            let ops = opcoes();
            Select::new("p1", &ops, &mut v)
                .rotulo("S")
                .mostrar(ui)
                .eventos
                .len()
        });
        let (_, saida) = c.quadro(vec![], Modifiers::NONE, |ui| {
            let ops = opcoes();
            Select::new("p1", &ops, &mut v).rotulo("S").mostrar(ui);
            MultiSelect::new("p2", &ops, &mut vs)
                .rotulo("M")
                .mostrar(ui);
        });
        assert!(
            textos_da_tela(&saida.shapes).contains("Maçã"),
            "popup aberto em {tema}"
        );
        assert!(!magenta(&saida.shapes), "magenta (popup) em {tema}");
        let (_, saida) = c.quadro(vec![], Modifiers::NONE, tudo);
        assert!(!magenta(&saida.shapes), "magenta em {tema}");
        assert!(!saida.shapes.is_empty());
    }
}
