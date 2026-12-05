//! A família `midia` sem janela: teclado, eventos atômicos, estados e tokens (nada magenta) em
//! `bancada-claro` e `alto-contraste-escuro`.
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::midia::{
    BuffersPorVista, Camada, CelulaNotebook, ColunaGrade, ConfigCanvas, ConfigMoldura, ConfigRegua,
    ConfigScrubber, ConfigTransporte, EstadoCanvas, EstadoCelula, EstadoGrade, EstadoTransporte,
    EventoAlternador, EventoCamada, EventoCanvas, EventoCelula, EventoGrade, EventoRegua,
    EventoScrubber, EventoToolbarCanvas, EventoTransporte, FaseDoGesto, GradeEditavel, Marcador,
    Representacao, RotulosCamadas, RotulosCelula, RotulosGrade, RotulosRegua, RotulosToolbarCanvas,
    RotulosTransporte, Vista, Vista2D, alternador_de_representacao, canvas,
    controles_de_transporte, editar_celula, focar_celula, formatar_tempo, id_entrada_celula,
    lista_de_camadas, regua_de_zoom, scrubber, toolbar_do_canvas,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Id, Key, Modifiers, MouseWheelUnit, PointerButton, Pos2,
    RawInput, Rect, Shape, TouchPhase, pos2, vec2,
};
use bancada_casca::tema::{CatalogoDeTemas, Densidade, TemaAtivo};
use std::sync::Arc;

const NADA: Modifiers = Modifiers::NONE;
const SHIFT: Modifiers = Modifiers::SHIFT;
const ALT: Modifiers = Modifiers::ALT;
/// Ctrl como o egui-winit o entrega fora do macOS: `ctrl` e `command` juntos.
const CTRL: Modifiers = Modifiers {
    ctrl: true,
    command: true,
    ..Modifiers::NONE
};

/// Um contexto com o tema aplicado e um relógio.
struct Cena {
    ctx: Context,
    tempo: f64,
}

impl Cena {
    fn nova(tema: &str) -> Self {
        let ctx = Context::default();
        let t = TemaAtivo::novo(
            &CatalogoDeTemas::design_system(),
            tema,
            Densidade::Padrao,
            1.0,
        )
        .unwrap();
        Arc::new(t).aplicar(&ctx);
        Self { ctx, tempo: 0.0 }
    }

    fn quadro(
        &mut self,
        eventos: Vec<Event>,
        f: &mut dyn FnMut(&mut egui::Ui),
    ) -> Vec<egui::epaint::ClippedShape> {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(900.0, 700.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let mut saida = self.ctx.run_ui(entrada, |ui| f(ui));
        saida.textures_delta.clear();
        saida.shapes
    }

    fn tecla(&mut self, key: Key, mods: Modifiers, f: &mut dyn FnMut(&mut egui::Ui)) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: mods,
        };
        self.quadro(vec![ev(true)], f);
        self.quadro(vec![ev(false)], f);
    }

    fn botao(&mut self, pos: Pos2, pressionado: bool, f: &mut dyn FnMut(&mut egui::Ui)) {
        self.quadro(
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed: pressionado,
                    modifiers: NADA,
                },
            ],
            f,
        );
    }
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
                matches!(p.stroke.color, egui::epaint::ColorMode::Solid(c) if c == Color32::MAGENTA)
                    || p.fill == Color32::MAGENTA
            }
            Shape::Vec(v) => v.iter().any(na_forma),
            _ => false,
        }
    }
    shapes.iter().any(|c| na_forma(&c.shape))
}

fn textos(shapes: &[egui::epaint::ClippedShape]) -> String {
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

// ---------------------------------------------------------------------------------------------
// Notebook
// ---------------------------------------------------------------------------------------------

struct Notebook {
    cena: Cena,
    texto: String,
    estado: EstadoCelula,
    saida: Option<String>,
    eventos: Vec<EventoCelula>,
}

impl Notebook {
    fn novo() -> Self {
        let mut n = Self {
            cena: Cena::nova("bancada-claro"),
            texto: "x = 1".to_owned(),
            estado: EstadoCelula::Ociosa,
            saida: None,
            eventos: vec![],
        };
        n.quadro(vec![]);
        n
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let (texto, estado, saida) = (&mut self.texto, self.estado, self.saida.clone());
        let eventos = &mut self.eventos;
        self.cena.quadro(ev, &mut |ui| {
            let r = CelulaNotebook::new("c1", texto, RotulosCelula::PT_BR)
                .numero(Some(3))
                .estado(estado)
                .saida(saida.as_deref())
                .show(ui);
            eventos.extend(r.evento);
        })
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }

    fn pega(&mut self) -> Vec<EventoCelula> {
        std::mem::take(&mut self.eventos)
    }
}

#[test]
fn notebook_modo_comando_enter_edita_e_shift_enter_executa_e_avanca() {
    let mut n = Notebook::novo();
    focar_celula(&n.cena.ctx, "c1");
    n.quadro(vec![]);
    n.tecla(Key::Enter, SHIFT);
    assert_eq!(n.pega(), vec![EventoCelula::Executar { avancar: true }]);
    n.tecla(Key::Enter, CTRL);
    assert_eq!(n.pega(), vec![EventoCelula::Executar { avancar: false }]);
    // Enter entra na edição; o texto não ganhou quebra de linha.
    n.tecla(Key::Enter, NADA);
    assert!(n.pega().contains(&EventoCelula::EntrouNaEdicao));
    assert_eq!(n.texto, "x = 1");
}

#[test]
fn notebook_edicao_digita_executa_sem_quebrar_linha_e_esc_sai() {
    let mut n = Notebook::novo();
    editar_celula(&n.cena.ctx, "c1");
    n.quadro(vec![]);
    n.pega();
    n.quadro(vec![Event::Text("+2".to_owned())]);
    n.quadro(vec![]);
    assert!(n.pega().contains(&EventoCelula::Editada));
    assert!(n.texto.ends_with("+2"), "texto: {:?}", n.texto);
    n.tecla(Key::Enter, SHIFT);
    assert_eq!(n.pega(), vec![EventoCelula::Executar { avancar: true }]);
    n.tecla(Key::Enter, CTRL);
    assert_eq!(n.pega(), vec![EventoCelula::Executar { avancar: false }]);
    assert!(
        !n.texto.contains('\n'),
        "Shift/Ctrl+Enter não inserem linha"
    );
    n.tecla(Key::Escape, NADA);
    assert_eq!(n.pega(), vec![EventoCelula::SairDaEdicao]);
    // De volta ao comando: Enter edita de novo (a margem tem o foco).
    n.tecla(Key::Enter, NADA);
    assert!(n.pega().contains(&EventoCelula::EntrouNaEdicao));
}

#[test]
fn notebook_estados_dizem_a_palavra_alem_da_cor() {
    let mut n = Notebook::novo();
    for (estado, palavra) in [
        (EstadoCelula::Ociosa, "ociosa"),
        (EstadoCelula::Executando, "executando"),
        (EstadoCelula::Ok, "concluída"),
        (EstadoCelula::Erro, "erro"),
    ] {
        n.estado = estado;
        n.saida = (estado == EstadoCelula::Erro).then(|| "divisão por zero".to_owned());
        n.quadro(vec![]);
        let formas = n.quadro(vec![]);
        let t = textos(&formas);
        assert!(t.contains(palavra), "{estado:?}: {t}");
        assert!(
            t.contains("[3]") || estado == EstadoCelula::Executando,
            "{t}"
        );
        if estado == EstadoCelula::Erro {
            assert!(t.contains("divisão por zero"));
        }
    }
}

#[test]
fn notebook_estado_desatualizada_diz_a_palavra_e_desenha_a_saida() {
    let mut n = Notebook::novo();
    n.estado = EstadoCelula::Desatualizada;
    n.saida = Some("x = 4".to_owned());
    n.quadro(vec![]);
    let formas = n.quadro(vec![]);
    let t = textos(&formas);
    assert!(t.contains("desatualizada"), "{t}");
    assert!(t.contains("[3]") && t.contains("x = 4"), "{t}");
    assert!(!magenta(&formas));
}

#[test]
fn notebook_moldura_chama_os_corpos_e_desenha_como_a_celula() {
    let mut cena = Cena::nova("bancada-claro");
    let (mut entrada, mut saida) = (0, 0);
    let mut formas = Vec::new();
    for estado in [
        EstadoCelula::Ociosa,
        EstadoCelula::Executando,
        EstadoCelula::Ok,
        EstadoCelula::Erro,
        EstadoCelula::Desatualizada,
    ] {
        let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
            .numero(Some(7))
            .estado(estado);
        for _ in 0..2 {
            formas = cena.quadro(vec![], &mut |ui| {
                CelulaNotebook::moldura(
                    ui,
                    "m1",
                    &cfg,
                    |ui| {
                        entrada += 1;
                        Some(ui.label("editor do app"))
                    },
                    Some(|ui: &mut egui::Ui| {
                        saida += 1;
                        ui.label("passos do app");
                    }),
                );
            });
        }
        let t = textos(&formas);
        assert!(
            t.contains("editor do app") && t.contains("passos do app"),
            "{t}"
        );
        assert!(
            t.contains("[7]") || estado == EstadoCelula::Executando,
            "{t}"
        );
        assert!(!magenta(&formas), "{estado:?}");
    }
    assert_eq!(entrada, 10);
    assert_eq!(saida, 10);
    // Sem saída: o corpo de saída não existe.
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR);
    let formas = cena.quadro(vec![], &mut |ui| {
        CelulaNotebook::moldura_sem_saida(ui, "m2", &cfg, |ui| Some(ui.label("só entrada")));
    });
    assert!(!textos(&formas).contains("passos do app"));
}

#[test]
fn notebook_moldura_modo_edicao_pelo_id_da_entrada() {
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = "a".to_owned();
    let mut eventos = Vec::new();
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR);
    editar_celula(&cena.ctx, "m1");
    for ev in [vec![], vec![], vec![Event::Text("b".into())], vec![]] {
        cena.quadro(ev, &mut |ui| {
            let r = CelulaNotebook::moldura_sem_saida(ui, "m1", &cfg, |ui| {
                Some(ui.add(egui::TextEdit::singleline(&mut texto).id(id_entrada_celula("m1"))))
            });
            eventos.extend(r.evento);
        });
    }
    assert_eq!(texto, "ab");
    assert!(eventos.contains(&EventoCelula::Editada), "{eventos:?}");
}

#[test]
fn notebook_seleciona_ao_clicar_na_margem() {
    let mut n = Notebook::novo();
    n.quadro(vec![]);
    let margem = pos2(20.0, 20.0);
    n.quadro(vec![Event::PointerMoved(margem)]);
    for pressed in [true, false] {
        n.quadro(vec![Event::PointerButton {
            pos: margem,
            button: PointerButton::Primary,
            pressed,
            modifiers: NADA,
        }]);
    }
    assert!(n.pega().contains(&EventoCelula::Selecionada));
}

// ---------------------------------------------------------------------------------------------
// Alternador de representação
// ---------------------------------------------------------------------------------------------

struct Alternador {
    cena: Cena,
    buffers: BuffersPorVista<String>,
    eventos: Vec<EventoAlternador>,
    atual: usize,
    raiz: Id,
}

impl Alternador {
    fn quadro(&mut self, ev: Vec<Event>) {
        let (buffers, eventos, atual, raiz) = (
            &mut self.buffers,
            &mut self.eventos,
            &mut self.atual,
            &mut self.raiz,
        );
        self.cena.quadro(ev, &mut |ui| {
            *raiz = ui.id();
            let op = [
                Representacao::nova("Fórmula"),
                Representacao::nova("Gráfico").desabilitada("Sem eixos definidos"),
                Representacao::nova("Tabela"),
            ];
            let r = alternador_de_representacao(ui, "alt", atual, &op, "Representação");
            if let Some(EventoAlternador::Mudou { para, .. }) = r.evento {
                buffers.selecionar(para);
            }
            eventos.extend(r.evento);
        });
    }

    fn tecla(&mut self, k: Key) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: NADA,
            }]);
        }
    }
}

#[test]
fn alternador_setas_trocam_pulam_desabilitadas_e_nao_perdem_buffers() {
    let mut a = Alternador {
        cena: Cena::nova("bancada-claro"),
        buffers: BuffersPorVista::novo(vec![
            "x^2".to_owned(),
            "gráfico".to_owned(),
            "tabela".to_owned(),
        ]),
        eventos: vec![],
        atual: 0,
        raiz: Id::NULL,
    };
    a.quadro(vec![]);
    let id = a.raiz.with("alt");
    a.cena.ctx.memory_mut(|m| m.request_focus(id));
    a.quadro(vec![]);
    a.tecla(Key::ArrowRight);
    assert_eq!(
        a.eventos,
        vec![EventoAlternador::Mudou { de: 0, para: 2 }],
        "pula a desabilitada"
    );
    a.tecla(Key::Home);
    assert_eq!(a.buffers.atual(), 0);
    a.tecla(Key::End);
    assert_eq!(a.buffers.atual(), 2);
    a.tecla(Key::ArrowRight);
    assert_eq!(a.eventos.len(), 3, "no fim não há evento");
    // O buffer da vista de fórmula continua lá.
    assert_eq!(a.buffers.de(0).unwrap(), "x^2");
    a.buffers.selecionar(0);
    assert_eq!(a.buffers.buffer().unwrap(), "x^2");
    assert!(!a.buffers.selecionar(9));
}

// ---------------------------------------------------------------------------------------------
// Grade editável
// ---------------------------------------------------------------------------------------------

struct Planilha {
    cena: Cena,
    estado: EstadoGrade,
    dados: Vec<Vec<String>>,
    eventos: Vec<EventoGrade>,
}

fn id_da_grade() -> Id {
    Id::new(("bancada-midia-grade", "g"))
}

impl Planilha {
    fn nova() -> Self {
        let mut p = Self {
            cena: Cena::nova("bancada-claro"),
            estado: EstadoGrade::default(),
            dados: vec![
                vec!["Mercado".into(), "120,50".into(), "calc".into()],
                vec!["Aluguel".into(), "900,00".into(), "calc".into()],
                vec!["Luz".into(), "88,10".into(), "calc".into()],
            ],
            eventos: vec![],
        };
        p.quadro(vec![]);
        p.cena.ctx.memory_mut(|m| m.request_focus(id_da_grade()));
        p.quadro(vec![]);
        p
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let dados = self.dados.clone();
        let (estado, eventos) = (&mut self.estado, &mut self.eventos);
        self.cena.quadro(ev, &mut |ui| {
            let colunas = [
                ColunaGrade::nova("Descrição"),
                ColunaGrade::nova("Valor").numerica(),
                ColunaGrade::nova("Calculada").somente_leitura(),
            ];
            let r = GradeEditavel::new("g", &colunas, dados.len(), RotulosGrade::PT_BR)
                .altura_maxima(300.0)
                .show(ui, estado, &|l, c| dados[l][c].clone(), &|_, _| None);
            eventos.extend(r.evento);
        })
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }

    fn pega(&mut self) -> Vec<EventoGrade> {
        std::mem::take(&mut self.eventos)
    }
}

#[test]
fn grade_setas_e_tab_movem_e_nao_passam_dos_limites() {
    let mut p = Planilha::nova();
    p.tecla(Key::ArrowDown, NADA);
    assert_eq!(p.estado.ativa, (1, 0));
    p.tecla(Key::ArrowRight, NADA);
    assert_eq!(p.estado.ativa, (1, 1));
    p.tecla(Key::Tab, NADA);
    assert_eq!(p.estado.ativa, (1, 2));
    p.tecla(Key::Tab, NADA);
    assert_eq!(p.estado.ativa, (2, 0), "Tab no fim da linha desce");
    p.tecla(Key::Tab, SHIFT);
    assert_eq!(p.estado.ativa, (1, 2));
    p.tecla(Key::ArrowUp, NADA);
    p.tecla(Key::ArrowUp, NADA);
    p.tecla(Key::ArrowUp, NADA);
    assert_eq!(p.estado.ativa.0, 0);
    p.tecla(Key::End, NADA);
    assert_eq!(p.estado.ativa.1, 2);
    p.tecla(Key::Home, CTRL);
    assert_eq!(p.estado.ativa, (0, 0));
    assert!(
        p.pega()
            .iter()
            .all(|e| matches!(e, EventoGrade::Selecionou { .. }))
    );
}

#[test]
fn grade_f2_edita_enter_confirma_e_desce_esc_cancela() {
    let mut p = Planilha::nova();
    p.tecla(Key::ArrowRight, NADA);
    p.pega();
    p.tecla(Key::F2, NADA);
    assert_eq!(
        p.pega(),
        vec![EventoGrade::IniciouEdicao {
            linha: 0,
            coluna: 1
        }]
    );
    assert_eq!(p.estado.edicao.as_deref(), Some("120,50"));
    // Sem texto novo, Enter confirma com o texto atual e desce.
    p.tecla(Key::Enter, NADA);
    let ev = p.pega();
    assert_eq!(
        ev,
        vec![EventoGrade::Confirmou {
            linha: 0,
            coluna: 1,
            texto: "120,50".into()
        }]
    );
    assert_eq!(p.estado.ativa, (1, 1));
    assert!(!p.estado.editando());
    // Esc cancela e não muda a célula.
    p.tecla(Key::Enter, NADA);
    p.pega();
    p.estado.edicao = Some("999".into());
    p.tecla(Key::Escape, NADA);
    assert_eq!(
        p.pega(),
        vec![EventoGrade::Cancelou {
            linha: 1,
            coluna: 1
        }]
    );
    assert!(!p.estado.editando());
    assert_eq!(p.estado.ativa, (1, 1));
}

#[test]
fn grade_digitar_comeca_edicao_tab_confirma_e_vai_a_direita() {
    let mut p = Planilha::nova();
    p.quadro(vec![Event::Text("7".into())]);
    let ev = p.pega();
    assert!(
        ev.contains(&EventoGrade::IniciouEdicao {
            linha: 0,
            coluna: 0
        }),
        "{ev:?}"
    );
    assert_eq!(p.estado.edicao.as_deref(), Some("7"));
    p.quadro(vec![Event::Text("8".into())]);
    p.quadro(vec![]);
    p.tecla(Key::Tab, NADA);
    let ev = p.pega();
    assert_eq!(
        ev,
        vec![EventoGrade::Confirmou {
            linha: 0,
            coluna: 0,
            texto: "78".into()
        }],
        "{ev:?}"
    );
    assert_eq!(p.estado.ativa, (0, 1));
}

#[test]
fn grade_validacao_do_app_reabre_a_edicao_com_a_mensagem() {
    let mut p = Planilha::nova();
    p.tecla(Key::ArrowRight, NADA);
    p.pega();
    p.tecla(Key::F2, NADA);
    p.estado.edicao = Some("abc".into());
    p.tecla(Key::Enter, NADA);
    let Some(EventoGrade::Confirmou {
        linha,
        coluna,
        texto,
    }) = p.pega().pop()
    else {
        panic!("sem Confirmou");
    };
    p.estado.rejeitar(linha, coluna, &texto, "Valor inválido");
    p.quadro(vec![]);
    let formas = p.quadro(vec![]);
    assert!(p.estado.editando());
    assert_eq!(p.estado.ativa, (0, 1));
    assert_eq!(p.estado.edicao.as_deref(), Some("abc"));
    assert!(textos(&formas).contains("Valor inválido"));
}

#[test]
fn grade_somente_leitura_nao_edita_e_delete_limpa() {
    let mut p = Planilha::nova();
    p.tecla(Key::End, NADA);
    p.pega();
    p.tecla(Key::F2, NADA);
    p.quadro(vec![Event::Text("x".into())]);
    assert!(!p.estado.editando());
    assert!(
        p.pega()
            .iter()
            .all(|e| !matches!(e, EventoGrade::IniciouEdicao { .. }))
    );
    p.tecla(Key::Home, NADA);
    p.pega();
    p.tecla(Key::Delete, NADA);
    assert_eq!(
        p.pega(),
        vec![EventoGrade::Limpou {
            linha: 0,
            coluna: 0
        }]
    );
}

#[test]
fn grade_vazia_diz_o_que_fazer() {
    let mut cena = Cena::nova("bancada-claro");
    let mut estado = EstadoGrade::default();
    let colunas = [ColunaGrade::nova("A")];
    let formas = cena.quadro(vec![], &mut |ui| {
        GradeEditavel::new("v", &colunas, 0, RotulosGrade::PT_BR).show(
            ui,
            &mut estado,
            &|_, _| String::new(),
            &|_, _| None,
        );
    });
    assert!(textos(&formas).contains("Nenhuma linha"));
}

// ---------------------------------------------------------------------------------------------
// Régua de zoom/pan
// ---------------------------------------------------------------------------------------------

struct Regua {
    cena: Cena,
    vista: Vista,
    eventos: Vec<EventoRegua>,
    rect: Rect,
    raiz: Id,
}

impl Regua {
    fn nova() -> Self {
        let mut r = Self {
            cena: Cena::nova("bancada-claro"),
            vista: Vista::default(),
            eventos: vec![],
            rect: Rect::NOTHING,
            raiz: Id::NULL,
        };
        r.quadro(vec![]);
        r
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let (vista, eventos, rect, raiz) = (
            &mut self.vista,
            &mut self.eventos,
            &mut self.rect,
            &mut self.raiz,
        );
        self.cena.quadro(ev, &mut |ui| {
            *raiz = ui.id();
            let cfg = ConfigRegua {
                base: 40.0,
                unidade: "s",
                ..ConfigRegua::default()
            };
            let r = regua_de_zoom(ui, "r", vista, &cfg, &RotulosRegua::PT_BR);
            *rect = r.resposta.rect;
            eventos.extend(r.evento);
        })
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }
}

#[test]
fn regua_teclado_zoom_pan_e_cem_por_cento() {
    let mut r = Regua::nova();
    let id = r.raiz.with("r");
    r.cena.ctx.memory_mut(|m| m.request_focus(id));
    r.quadro(vec![]);
    r.tecla(Key::Plus, NADA);
    assert!((r.vista.zoom - 1.25).abs() < 1e-4, "{:?}", r.vista);
    assert!(
        matches!(r.eventos.last(), Some(EventoRegua::Concluido { antes, depois })
        if antes.zoom == 1.0 && (depois.zoom - 1.25).abs() < 1e-4)
    );
    r.tecla(Key::Minus, NADA);
    r.tecla(Key::Minus, NADA);
    assert!(r.vista.zoom < 1.0);
    r.tecla(Key::Num0, NADA);
    assert!((r.vista.zoom - 1.0).abs() < 1e-4);
    let antes = r.vista.deslocamento;
    r.tecla(Key::ArrowRight, NADA);
    assert!(r.vista.deslocamento > antes);
    r.tecla(Key::Home, NADA);
    assert_eq!(r.vista.deslocamento, 0.0);
}

#[test]
fn regua_arraste_faz_pan_com_um_unico_passo_de_desfazer() {
    let mut r = Regua::nova();
    let c = r.rect.center();
    r.quadro(vec![Event::PointerMoved(c)]);
    r.quadro(vec![Event::PointerButton {
        pos: c,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: NADA,
    }]);
    for k in 1..=4 {
        r.quadro(vec![Event::PointerMoved(c - vec2(20.0 * k as f32, 0.0))]);
    }
    // 80 pt para a esquerda a 40 pt/s: o conteúdo anda 2 s.
    assert!((r.vista.deslocamento - 2.0).abs() < 0.2, "{:?}", r.vista);
    r.quadro(vec![Event::PointerButton {
        pos: c - vec2(80.0, 0.0),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: NADA,
    }]);
    r.quadro(vec![]);
    let concluidos: Vec<_> = r
        .eventos
        .iter()
        .filter(|e| matches!(e, EventoRegua::Concluido { .. }))
        .collect();
    assert_eq!(concluidos.len(), 1, "{:?}", r.eventos);
    let EventoRegua::Concluido { antes, depois } = concluidos[0] else {
        unreachable!()
    };
    assert_eq!(antes.deslocamento, 0.0);
    assert!((depois.deslocamento - r.vista.deslocamento).abs() < 1e-4);
    assert!(
        r.eventos
            .iter()
            .any(|e| matches!(e, EventoRegua::Alterando { .. }))
    );
}

#[test]
fn regua_ctrl_roda_da_zoom_ancorado_no_ponteiro() {
    let mut r = Regua::nova();
    let p = r.rect.left_center() + vec2(100.0, 0.0);
    let sob_antes = r.vista.para_unidade(p.x - r.rect.left(), 40.0);
    r.quadro(vec![Event::PointerMoved(p)]);
    r.quadro(vec![Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta: vec2(0.0, 60.0),
        phase: TouchPhase::Move,
        modifiers: CTRL,
    }]);
    for _ in 0..40 {
        r.quadro(vec![]);
    }
    assert!(r.vista.zoom > 1.0, "{:?}", r.vista);
    let sob_depois = r.vista.para_unidade(p.x - r.rect.left(), 40.0);
    assert!(
        (sob_antes - sob_depois).abs() < 0.05,
        "{sob_antes} {sob_depois}"
    );
    let concluidos = r
        .eventos
        .iter()
        .filter(|e| matches!(e, EventoRegua::Concluido { .. }))
        .count();
    assert_eq!(
        concluidos, 1,
        "o gesto da roda vira um passo só: {:?}",
        r.eventos
    );
}

#[test]
fn regua_zoom_independe_da_escala_da_ui() {
    let mut r = Regua::nova();
    let id = r.raiz.with("r");
    r.cena.ctx.memory_mut(|m| m.request_focus(id));
    r.quadro(vec![]);
    r.tecla(Key::Plus, NADA);
    let v = r.vista;
    let n = r.eventos.len();
    r.cena.ctx.set_zoom_factor(1.5);
    for _ in 0..3 {
        r.quadro(vec![]);
    }
    assert_eq!(r.vista, v, "a escala da UI não toca na vista");
    assert_eq!(r.eventos.len(), n);
    assert_eq!(
        Vista {
            deslocamento: 0.0,
            zoom: 1.25
        }
        .percentual(),
        125
    );
}

#[test]
fn vista_pura_ancora_e_conversoes() {
    let v = Vista {
        deslocamento: 10.0,
        zoom: 2.0,
    };
    assert_eq!(v.para_tela(10.0, 40.0), 0.0);
    assert_eq!(v.para_unidade(80.0, 40.0), 11.0);
    let z = v.com_zoom_em(80.0, 4.0, 40.0, 0.1, 16.0);
    assert!((z.para_unidade(80.0, 40.0) - 11.0).abs() < 1e-4);
    assert_eq!(v.com_zoom_em(0.0, 100.0, 40.0, 0.1, 16.0).zoom, 16.0);
    let v2 = Vista2D::default().com_horizontal(Vista {
        deslocamento: 3.0,
        zoom: 2.0,
    });
    assert_eq!(
        v2.horizontal(),
        Vista {
            deslocamento: 3.0,
            zoom: 2.0
        }
    );
}

// ---------------------------------------------------------------------------------------------
// Canvas, toolbar e camadas
// ---------------------------------------------------------------------------------------------

struct Tela {
    cena: Cena,
    estado: EstadoCanvas,
    vista: Vista2D,
    cfg: ConfigCanvas,
    eventos: Vec<EventoCanvas>,
    rect: Rect,
    raiz: Id,
}

impl Tela {
    fn nova() -> Self {
        let mut t = Self {
            cena: Cena::nova("bancada-claro"),
            estado: EstadoCanvas {
                cursor: pos2(3.0, 4.0),
                ancora: None,
            },
            vista: Vista2D::default(),
            cfg: ConfigCanvas::default(),
            eventos: vec![],
            rect: Rect::NOTHING,
            raiz: Id::NULL,
        };
        t.quadro(vec![]);
        let id = t.raiz.with("cv");
        t.cena.ctx.memory_mut(|m| m.request_focus(id));
        t.quadro(vec![]);
        t
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let (estado, vista, cfg, eventos, rect, raiz) = (
            &mut self.estado,
            &mut self.vista,
            self.cfg,
            &mut self.eventos,
            &mut self.rect,
            &mut self.raiz,
        );
        self.cena.quadro(ev, &mut |ui| {
            *raiz = ui.id();
            let r = canvas(ui, "cv", estado, vista, &cfg, "Quadro", |_, _| {});
            *rect = r.resposta.rect;
            eventos.extend(r.evento);
        })
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }
}

#[test]
fn canvas_teclado_encaixa_na_grade_e_arrasta_por_enter() {
    let mut t = Tela::nova();
    t.tecla(Key::ArrowRight, NADA);
    assert_eq!(
        t.estado.cursor,
        pos2(10.0, 0.0),
        "encaixa: (3,4)+(10,0) vai à grade"
    );
    t.tecla(Key::ArrowDown, SHIFT);
    assert_eq!(t.estado.cursor, pos2(10.0, 100.0));
    t.eventos.clear();
    t.tecla(Key::Enter, NADA);
    assert_eq!(t.estado.ancora, Some(pos2(10.0, 100.0)));
    t.tecla(Key::ArrowRight, NADA);
    t.tecla(Key::ArrowRight, NADA);
    t.tecla(Key::Enter, NADA);
    assert_eq!(
        t.eventos.last(),
        Some(&EventoCanvas::Arrasto {
            de: pos2(10.0, 100.0),
            para: pos2(30.0, 100.0),
            fase: FaseDoGesto::Concluido
        })
    );
    assert!(t.estado.ancora.is_none());
    // Sem encaixe, o passo continua o mesmo mas parte de onde está.
    t.cfg.encaixe = false;
    t.estado.cursor = pos2(3.0, 4.0);
    t.tecla(Key::ArrowRight, NADA);
    assert_eq!(t.estado.cursor, pos2(13.0, 4.0));
}

#[test]
fn canvas_esc_cancela_o_arraste_e_espaco_aponta() {
    let mut t = Tela::nova();
    t.tecla(Key::Enter, NADA);
    t.tecla(Key::ArrowRight, NADA);
    t.eventos.clear();
    t.tecla(Key::Escape, NADA);
    assert_eq!(t.eventos, vec![EventoCanvas::Cancelou]);
    assert!(t.estado.ancora.is_none());
    t.eventos.clear();
    t.tecla(Key::Space, NADA);
    assert!(matches!(
        t.eventos.as_slice(),
        [EventoCanvas::Apontou { .. }]
    ));
}

#[test]
fn canvas_clique_e_arraste_do_mouse_saem_encaixados() {
    let mut t = Tela::nova();
    // 2 pt por unidade: (53, 47) pt do canto é (26,5; 23,5) -> encaixa em (30, 20).
    let o = t.rect.min;
    let p = o + vec2(53.0, 47.0);
    t.eventos.clear();
    t.cena.botao(p, true, &mut |_| {});
    t.quadro(vec![Event::PointerMoved(p)]);
    t.quadro(vec![Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: NADA,
    }]);
    t.quadro(vec![Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: NADA,
    }]);
    assert!(
        t.eventos.contains(&EventoCanvas::Apontou {
            ponto: pos2(30.0, 20.0)
        }),
        "{:?}",
        t.eventos
    );
    t.eventos.clear();
    let q = o + vec2(153.0, 107.0);
    t.quadro(vec![Event::PointerMoved(p)]);
    t.quadro(vec![Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed: true,
        modifiers: NADA,
    }]);
    for k in 1..=5 {
        t.quadro(vec![Event::PointerMoved(p + (q - p) * (k as f32 / 5.0))]);
    }
    t.quadro(vec![Event::PointerButton {
        pos: q,
        button: PointerButton::Primary,
        pressed: false,
        modifiers: NADA,
    }]);
    let fim = t.eventos.iter().rev().find(|e| {
        matches!(
            e,
            EventoCanvas::Arrasto {
                fase: FaseDoGesto::Concluido,
                ..
            }
        )
    });
    let Some(EventoCanvas::Arrasto { de, para, .. }) = fim else {
        panic!("sem Concluido: {:?}", t.eventos);
    };
    assert_eq!(*de, pos2(30.0, 20.0));
    assert_eq!(*para, pos2(80.0, 50.0));
}

#[test]
fn canvas_zoom_por_teclado_fica_nos_limites_e_nao_mexe_na_escala_da_ui() {
    let mut t = Tela::nova();
    for _ in 0..30 {
        t.tecla(Key::Plus, NADA);
    }
    assert_eq!(t.vista.zoom, t.cfg.zoom_max);
    t.tecla(Key::Num0, NADA);
    assert_eq!(t.vista.zoom, 1.0);
    assert!(t.eventos.iter().any(|e| matches!(
        e,
        EventoCanvas::Vista {
            fase: FaseDoGesto::Concluido,
            ..
        }
    )));
}

#[test]
fn canvas_transformacao_ida_e_volta() {
    use bancada_casca::componentes::midia::Transformacao;
    let t = Transformacao {
        origem: pos2(100.0, 50.0),
        vista: Vista2D {
            deslocamento: vec2(5.0, -3.0),
            zoom: 2.0,
        },
        base: 4.0,
    };
    let p = pos2(12.0, 7.0);
    let volta = t.para_modelo(t.para_tela(p));
    assert!((volta - p).length() < 1e-4);
    let cfg = ConfigCanvas {
        passo: 5.0,
        ..ConfigCanvas::default()
    };
    assert_eq!(cfg.encaixar(pos2(7.4, 2.4)), pos2(5.0, 0.0));
}

#[test]
fn toolbar_liga_e_desliga_grade_e_encaixe() {
    let mut cena = Cena::nova("bancada-claro");
    let mut cfg = ConfigCanvas::default();
    let mut ev = Vec::new();
    let mut f = |ui: &mut egui::Ui| {
        let r = toolbar_do_canvas(ui, "tb", &mut cfg, &RotulosToolbarCanvas::PT_BR);
        ev.extend(r.evento);
    };
    cena.quadro(vec![], &mut f);
    // Tab foca o primeiro (grade); Enter alterna; Tab foca o segundo.
    cena.tecla(Key::Tab, NADA, &mut f);
    cena.tecla(Key::Enter, NADA, &mut f);
    cena.tecla(Key::Tab, NADA, &mut f);
    cena.tecla(Key::Space, NADA, &mut f);
    assert_eq!(
        ev,
        vec![
            EventoToolbarCanvas::Grade(false),
            EventoToolbarCanvas::Encaixe(false)
        ]
    );
    assert!(!cfg.grade && !cfg.encaixe);
}

struct Camadas {
    cena: Cena,
    lista: Vec<Camada>,
    ativa: usize,
    eventos: Vec<EventoCamada>,
    raiz: Id,
}

impl Camadas {
    fn nova() -> Self {
        let mut c = Self {
            cena: Cena::nova("bancada-claro"),
            lista: vec![
                Camada::nova(1, "Fundo"),
                Camada::nova(2, "Notas"),
                Camada::nova(3, "Anotações"),
            ],
            ativa: 0,
            eventos: vec![],
            raiz: Id::NULL,
        };
        c.quadro(vec![]);
        c
    }

    fn linha(&self, i: usize) -> Id {
        self.raiz.with("cam").with(("linha", self.lista[i].id))
    }

    fn quadro(&mut self, ev: Vec<Event>) {
        let (lista, ativa, eventos, raiz) =
            (&self.lista, self.ativa, &mut self.eventos, &mut self.raiz);
        self.cena.quadro(ev, &mut |ui| {
            *raiz = ui.id();
            let r = lista_de_camadas(ui, "cam", lista, ativa, &RotulosCamadas::PT_BR);
            eventos.extend(r.evento);
        });
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }

    fn foca(&mut self, i: usize) {
        let id = self.linha(i);
        self.cena.ctx.memory_mut(|m| m.request_focus(id));
        self.quadro(vec![]);
    }
}

#[test]
fn camadas_setas_ativam_alt_setas_reordenam_espaco_alterna() {
    let mut c = Camadas::nova();
    c.foca(1);
    c.tecla(Key::ArrowDown, NADA);
    assert_eq!(c.eventos, vec![EventoCamada::Ativou { indice: 2 }]);
    c.eventos.clear();
    // O foco acompanhou: a próxima seta parte da camada 2 (a última, sem destino).
    c.tecla(Key::ArrowDown, NADA);
    assert!(c.eventos.is_empty());
    c.tecla(Key::ArrowUp, NADA);
    assert_eq!(c.eventos, vec![EventoCamada::Ativou { indice: 1 }]);
    c.eventos.clear();
    c.tecla(Key::ArrowUp, ALT);
    assert_eq!(c.eventos, vec![EventoCamada::Reordenou { de: 1, para: 0 }]);
    c.eventos.clear();
    c.tecla(Key::Space, NADA);
    assert_eq!(
        c.eventos,
        vec![EventoCamada::Visibilidade {
            indice: 1,
            visivel: false
        }]
    );
}

#[test]
fn camadas_f2_renomeia_enter_confirma_esc_cancela() {
    let mut c = Camadas::nova();
    c.foca(1);
    c.tecla(Key::F2, NADA);
    c.quadro(vec![]);
    c.quadro(vec![Event::Key {
        key: Key::A,
        physical_key: Some(Key::A),
        pressed: true,
        repeat: false,
        modifiers: CTRL,
    }]);
    c.quadro(vec![Event::Text("Partitura".into())]);
    c.quadro(vec![]);
    c.tecla(Key::Enter, NADA);
    let Some(EventoCamada::Renomeou {
        indice,
        antes,
        nome,
    }) = c.eventos.last().cloned()
    else {
        panic!("{:?}", c.eventos);
    };
    assert_eq!(
        (indice, antes.as_str(), nome.as_str()),
        (1, "Notas", "Partitura")
    );
    c.eventos.clear();
    c.foca(2);
    c.tecla(Key::F2, NADA);
    c.quadro(vec![Event::Text("zzz".into())]);
    c.tecla(Key::Escape, NADA);
    assert!(c.eventos.is_empty(), "Esc não renomeia: {:?}", c.eventos);
}

// ---------------------------------------------------------------------------------------------
// Transporte e scrubber
// ---------------------------------------------------------------------------------------------

struct Transporte {
    cena: Cena,
    estado: EstadoTransporte,
    cfg: ConfigTransporte<'static>,
    eventos: Vec<EventoTransporte>,
}

impl Transporte {
    fn novo() -> Self {
        let mut t = Self {
            cena: Cena::nova("bancada-claro"),
            estado: EstadoTransporte {
                posicao: 12.5,
                ..EstadoTransporte::default()
            },
            cfg: ConfigTransporte::default(),
            eventos: vec![],
        };
        t.quadro(vec![]);
        t
    }

    fn quadro(&mut self, ev: Vec<Event>) -> Vec<egui::epaint::ClippedShape> {
        let (estado, cfg, eventos) = (&mut self.estado, self.cfg, &mut self.eventos);
        self.cena.quadro(ev, &mut |ui| {
            let r = controles_de_transporte(ui, "tr", estado, &cfg, &RotulosTransporte::PT_BR);
            eventos.extend(r.evento);
        })
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }

    /// Tab até o `n`-ésimo controle (0 = voltar ao início).
    fn tab(&mut self, n: usize) {
        for _ in 0..=n {
            self.tecla(Key::Tab, NADA);
        }
    }
}

#[test]
fn transporte_botoes_por_teclado_e_estado() {
    let mut t = Transporte::novo();
    t.tab(1); // tocar
    t.tecla(Key::Enter, NADA);
    assert_eq!(
        t.eventos,
        vec![EventoTransporte::Reproducao { tocando: true }]
    );
    assert!(t.estado.reproduzindo);
    t.tecla(Key::Enter, NADA);
    assert!(!t.estado.reproduzindo, "o mesmo botão pausa");
    t.eventos.clear();
    t.tecla(Key::Tab, NADA); // parar
    t.tecla(Key::Enter, NADA);
    assert_eq!(t.eventos, vec![EventoTransporte::Parou]);
    assert_eq!(t.estado.posicao, 0.0);
    t.eventos.clear();
    t.tecla(Key::Tab, NADA); // gravar
    t.tecla(Key::Enter, NADA);
    assert_eq!(
        t.eventos,
        vec![EventoTransporte::Gravacao { gravando: true }]
    );
    t.eventos.clear();
    t.tecla(Key::Tab, NADA); // loop
    t.tecla(Key::Space, NADA);
    assert_eq!(t.eventos, vec![EventoTransporte::Loop { ativo: true }]);
}

#[test]
fn transporte_voltar_ao_inicio_mantem_a_reproducao() {
    let mut t = Transporte::novo();
    t.estado.reproduzindo = true;
    t.tab(0);
    t.tecla(Key::Enter, NADA);
    assert_eq!(t.eventos, vec![EventoTransporte::VoltouAoInicio]);
    assert_eq!(t.estado.posicao, 0.0);
    assert!(t.estado.reproduzindo);
}

#[test]
fn transporte_gravar_desabilitado_diz_o_motivo_e_nao_dispara() {
    let mut t = Transporte::novo();
    t.cfg.gravar_indisponivel = Some("Sem microfone");
    t.tab(3);
    t.tecla(Key::Enter, NADA);
    assert!(t.eventos.is_empty());
    assert!(!t.estado.gravando);
    t.cfg.com_gravacao = false;
    t.quadro(vec![]);
}

#[test]
fn transporte_andamento_stepper_por_setas_e_limites() {
    let mut t = Transporte::novo();
    t.tab(6); // valor do BPM (início, tocar, parar, gravar, loop, tempo, −, valor)
    t.tab(0);
    // O foco está no valor depois de sete Tab; a sétima parada é o mostrador do tempo.
    let mut tentativas = 0;
    while t.estado.bpm == 120 && tentativas < 6 {
        t.tecla(Key::ArrowUp, NADA);
        tentativas += 1;
        if t.estado.bpm == 120 {
            t.tecla(Key::Tab, NADA);
        }
    }
    assert_eq!(t.estado.bpm, 121, "{:?}", t.eventos);
    assert_eq!(
        t.eventos.last(),
        Some(&EventoTransporte::Andamento {
            antes: 120,
            depois: 121
        })
    );
    t.tecla(Key::ArrowUp, SHIFT);
    assert_eq!(t.estado.bpm, 131);
    t.tecla(Key::End, NADA);
    assert_eq!(t.estado.bpm, 300);
    t.tecla(Key::Home, NADA);
    assert_eq!(t.estado.bpm, 20);
    t.tecla(Key::ArrowDown, NADA);
    assert_eq!(t.estado.bpm, 20, "não passa do mínimo");
}

#[test]
fn tempo_em_mm_ss_cc() {
    assert_eq!(formatar_tempo(0.0), "00:00.00");
    assert_eq!(formatar_tempo(83.456), "01:23.45");
    assert_eq!(formatar_tempo(3599.999), "59:59.99");
    assert_eq!(formatar_tempo(6000.0), "100:00.00");
    assert_eq!(formatar_tempo(-3.0), "00:00.00");
    assert_eq!(formatar_tempo(f64::NAN), "00:00.00");
    assert_eq!(formatar_tempo(0.29), "00:00.29");
}

struct Barra {
    cena: Cena,
    posicao: f64,
    regiao: Option<(f64, f64)>,
    eventos: Vec<EventoScrubber>,
    rect: Rect,
    raiz: Id,
}

const MARCADORES: [Marcador<'static>; 3] = [
    Marcador {
        tempo: 10.0,
        rotulo: "Intro",
    },
    Marcador {
        tempo: 30.0,
        rotulo: "Tema",
    },
    Marcador {
        tempo: 45.0,
        rotulo: "Coda",
    },
];

impl Barra {
    fn nova() -> Self {
        let mut b = Self {
            cena: Cena::nova("bancada-claro"),
            posicao: 20.0,
            regiao: None,
            eventos: vec![],
            rect: Rect::NOTHING,
            raiz: Id::NULL,
        };
        b.quadro(vec![]);
        let id = b.raiz.with("sc");
        b.cena.ctx.memory_mut(|m| m.request_focus(id));
        b.quadro(vec![]);
        b
    }

    fn quadro(&mut self, ev: Vec<Event>) {
        let (pos, reg, eventos, rect, raiz) = (
            &mut self.posicao,
            &mut self.regiao,
            &mut self.eventos,
            &mut self.rect,
            &mut self.raiz,
        );
        self.cena.quadro(ev, &mut |ui| {
            *raiz = ui.id();
            let cfg = ConfigScrubber {
                duracao: 60.0,
                marcadores: &MARCADORES,
                carregado: Some(40.0),
                ..ConfigScrubber::default()
            };
            let r = scrubber(ui, "sc", pos, reg, &cfg, &RotulosTransporte::PT_BR);
            *rect = r.resposta.rect;
            eventos.extend(r.evento);
        });
    }

    fn tecla(&mut self, k: Key, m: Modifiers) {
        for pressed in [true, false] {
            self.quadro(vec![Event::Key {
                key: k,
                physical_key: Some(k),
                pressed,
                repeat: false,
                modifiers: m,
            }]);
        }
    }
}

#[test]
fn scrubber_setas_um_segundo_shift_dez_e_limites() {
    let mut b = Barra::nova();
    b.tecla(Key::ArrowRight, NADA);
    assert_eq!(b.posicao, 21.0);
    b.tecla(Key::ArrowLeft, SHIFT);
    assert_eq!(b.posicao, 11.0);
    assert_eq!(
        b.eventos.last(),
        Some(&EventoScrubber::Posicao {
            antes: 21.0,
            depois: 11.0,
            fase: FaseDoGesto::Concluido
        })
    );
    b.tecla(Key::ArrowLeft, SHIFT);
    b.tecla(Key::ArrowLeft, SHIFT);
    assert_eq!(b.posicao, 0.0, "não passa do início");
    b.tecla(Key::End, NADA);
    assert_eq!(b.posicao, 60.0);
    b.tecla(Key::ArrowRight, SHIFT);
    assert_eq!(b.posicao, 60.0);
    b.tecla(Key::Home, NADA);
    assert_eq!(b.posicao, 0.0);
}

#[test]
fn scrubber_marcadores_e_regiao_de_loop_por_teclado() {
    let mut b = Barra::nova();
    b.tecla(Key::PageDown, NADA);
    assert_eq!(b.posicao, 30.0);
    b.tecla(Key::PageDown, NADA);
    assert_eq!(b.posicao, 45.0);
    b.tecla(Key::PageDown, NADA);
    assert_eq!(b.posicao, 45.0, "sem marcador adiante");
    b.tecla(Key::PageUp, NADA);
    assert_eq!(b.posicao, 30.0);
    b.tecla(Key::OpenBracket, NADA);
    assert_eq!(b.regiao, Some((30.0, 60.0)));
    b.tecla(Key::PageDown, NADA);
    b.tecla(Key::CloseBracket, NADA);
    assert_eq!(b.regiao, Some((30.0, 45.0)));
    assert!(matches!(
        b.eventos.last(),
        Some(EventoScrubber::Regiao {
            antes: Some((30.0, 60.0)),
            depois: Some((30.0, 45.0)),
            fase: FaseDoGesto::Concluido
        })
    ));
    b.tecla(Key::Delete, NADA);
    assert_eq!(b.regiao, None);
}

#[test]
fn scrubber_arraste_move_a_posicao_com_um_passo_so() {
    let mut b = Barra::nova();
    let r = b.rect;
    let x = |t: f64| pos2(r.left() + (t / 60.0) as f32 * r.width(), r.center().y);
    b.quadro(vec![Event::PointerMoved(x(20.0))]);
    b.quadro(vec![Event::PointerButton {
        pos: x(20.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: NADA,
    }]);
    for t in [25.0, 30.0, 40.0] {
        b.quadro(vec![Event::PointerMoved(x(t))]);
    }
    assert!((b.posicao - 40.0).abs() < 0.5, "{}", b.posicao);
    b.quadro(vec![Event::PointerButton {
        pos: x(40.0),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: NADA,
    }]);
    b.quadro(vec![]);
    let fins: Vec<_> = b
        .eventos
        .iter()
        .filter(|e| {
            matches!(
                e,
                EventoScrubber::Posicao {
                    fase: FaseDoGesto::Concluido,
                    ..
                }
            )
        })
        .collect();
    assert_eq!(fins.len(), 1, "{:?}", b.eventos);
    let EventoScrubber::Posicao { antes, .. } = fins[0] else {
        unreachable!()
    };
    assert_eq!(*antes, 20.0);
}

#[test]
fn scrubber_shift_arrasto_cria_a_regiao_e_as_alcas_a_ajustam() {
    let mut b = Barra::nova();
    let r = b.rect;
    let x = |t: f64| pos2(r.left() + (t / 60.0) as f32 * r.width(), r.center().y);
    b.quadro(vec![Event::PointerMoved(x(10.0))]);
    b.quadro(vec![Event::ModifiersChanged(SHIFT)]);
    b.quadro(vec![Event::PointerButton {
        pos: x(10.0),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: SHIFT,
    }]);
    for t in [15.0, 20.0] {
        b.quadro(vec![Event::PointerMoved(x(t))]);
    }
    b.quadro(vec![Event::PointerButton {
        pos: x(20.0),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: SHIFT,
    }]);
    b.quadro(vec![Event::ModifiersChanged(NADA)]);
    b.quadro(vec![]);
    let Some((a, f)) = b.regiao else {
        panic!("sem região")
    };
    assert!((a - 10.0).abs() < 0.5 && (f - 20.0).abs() < 0.5, "{a} {f}");
    // Arrastar a alça do fim para 35.
    b.quadro(vec![Event::PointerMoved(x(f))]);
    b.quadro(vec![Event::PointerButton {
        pos: x(f),
        button: PointerButton::Primary,
        pressed: true,
        modifiers: NADA,
    }]);
    b.quadro(vec![Event::PointerMoved(x(35.0))]);
    b.quadro(vec![Event::PointerButton {
        pos: x(35.0),
        button: PointerButton::Primary,
        pressed: false,
        modifiers: NADA,
    }]);
    b.quadro(vec![]);
    let Some((a2, f2)) = b.regiao else { panic!() };
    assert!((a2 - a).abs() < 1e-9, "o início não mexe");
    assert!((f2 - 35.0).abs() < 0.5, "{f2}");
}

// ---------------------------------------------------------------------------------------------
// Tokens: nada magenta
// ---------------------------------------------------------------------------------------------

#[test]
fn nada_pinta_magenta_em_nenhum_tema() {
    for tema in [
        "bancada-claro",
        "alto-contraste-escuro",
        "bruma-escuro",
        "oficina-claro",
        "estudio-escuro",
    ] {
        let mut cena = Cena::nova(tema);
        let mut texto = "f(x) = x^2".to_owned();
        let mut estado_grade = EstadoGrade::default();
        let mut canvas_estado = EstadoCanvas::default();
        let mut vista2 = Vista2D::default();
        let mut vista = Vista::default();
        let mut cfg_canvas = ConfigCanvas::default();
        let mut transp = EstadoTransporte {
            reproduzindo: true,
            gravando: true,
            em_loop: true,
            posicao: 12.0,
            ..Default::default()
        };
        let mut pos = 12.0;
        let mut regiao = Some((5.0, 30.0));
        let mut atual = 1usize;
        let camadas = vec![
            Camada {
                id: 1,
                nome: "Fundo".into(),
                visivel: false,
                bloqueada: true,
            },
            Camada::nova(2, "Notas"),
        ];
        let colunas = [
            ColunaGrade::nova("Descrição"),
            ColunaGrade::nova("Valor").numerica(),
        ];
        let mut f = |ui: &mut egui::Ui| {
            for estado in [
                EstadoCelula::Ociosa,
                EstadoCelula::Executando,
                EstadoCelula::Ok,
                EstadoCelula::Erro,
                EstadoCelula::Desatualizada,
            ] {
                let mut t = texto.clone();
                CelulaNotebook::new(("n", estado as u8), &mut t, RotulosCelula::PT_BR)
                    .numero(Some(1))
                    .estado(estado)
                    .saida(Some("saída"))
                    .show(ui);
                let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
                    .numero(Some(2))
                    .estado(estado);
                CelulaNotebook::moldura(
                    ui,
                    ("m", estado as u8),
                    &cfg,
                    |ui| Some(ui.label("entrada do app")),
                    Some(|ui: &mut egui::Ui| {
                        ui.label("saída do app");
                    }),
                );
            }
            let op = [
                Representacao::nova("Fórmula"),
                Representacao::nova("Gráfico").desabilitada("x"),
            ];
            alternador_de_representacao(ui, "a", &mut atual, &op, "Representação");
            estado_grade.erro = Some((0, 0, "inválido".into()));
            GradeEditavel::new("g", &colunas, 3, RotulosGrade::PT_BR).show(
                ui,
                &mut estado_grade,
                &|l, c| format!("{l}{c}"),
                &|l, _| (l == 1).then(|| "erro".to_owned()),
            );
            regua_de_zoom(
                ui,
                "r",
                &mut vista,
                &ConfigRegua::default(),
                &RotulosRegua::PT_BR,
            );
            toolbar_do_canvas(ui, "tb", &mut cfg_canvas, &RotulosToolbarCanvas::PT_BR);
            canvas(
                ui,
                "cv",
                &mut canvas_estado,
                &mut vista2,
                &ConfigCanvas {
                    altura: 120.0,
                    ..cfg_canvas
                },
                "Quadro",
                |_, _| {},
            );
            lista_de_camadas(ui, "cam", &camadas, 0, &RotulosCamadas::PT_BR);
            let cfg = ConfigTransporte {
                gravar_indisponivel: None,
                ..Default::default()
            };
            controles_de_transporte(ui, "tr", &mut transp, &cfg, &RotulosTransporte::PT_BR);
            scrubber(
                ui,
                "sc",
                &mut pos,
                &mut regiao,
                &ConfigScrubber {
                    carregado: Some(30.0),
                    marcadores: &MARCADORES,
                    ..Default::default()
                },
                &RotulosTransporte::PT_BR,
            );
        };
        let mut formas = Vec::new();
        for _ in 0..3 {
            formas = cena.quadro(vec![], &mut f);
        }
        assert!(!magenta(&formas), "magenta em {tema}");
        assert!(
            textos(&formas).contains("00:12.00"),
            "tempo na tela em {tema}"
        );
        texto.clear();
    }
}

// ---------------------------------------------------------------------------------------------
// Moldura: espaçamento do app, margem medida, saída em largura total, recuo e largura mínima
// ---------------------------------------------------------------------------------------------

/// O que os corpos da moldura viram num quadro.
#[derive(Default)]
struct Medido {
    espaco_entrada: Option<egui::Vec2>,
    espaco_saida: Option<egui::Vec2>,
    entrada: Option<Rect>,
    saida: Option<Rect>,
    celula: Option<Rect>,
}

fn medir_moldura(
    cena: &mut Cena,
    cfg: &ConfigMoldura<'_>,
    preparar: &dyn Fn(&mut egui::Ui),
) -> Medido {
    let mut m = Medido::default();
    for _ in 0..2 {
        cena.quadro(vec![], &mut |ui| {
            preparar(ui);
            let esperado = ui.spacing().item_spacing;
            let r = CelulaNotebook::moldura(
                ui,
                "med",
                cfg,
                |ui| {
                    m.espaco_entrada = Some(ui.spacing().item_spacing);
                    assert_eq!(ui.spacing().item_spacing, esperado);
                    m.entrada = Some(ui.max_rect());
                    Some(ui.label("editor"))
                },
                Some(|ui: &mut egui::Ui| {
                    m.espaco_saida = Some(ui.spacing().item_spacing);
                    m.saida = Some(ui.max_rect());
                    ui.label("saida");
                }),
            );
            m.celula = Some(r.resposta.rect);
        });
    }
    m
}

#[test]
fn moldura_devolve_o_espacamento_do_app_aos_corpos() {
    let mut cena = Cena::nova("bancada-claro");
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR);
    let m = medir_moldura(&mut cena, &cfg, &|ui| {
        ui.spacing_mut().item_spacing = vec2(7.0, 9.0);
    });
    assert_eq!(m.espaco_entrada, Some(vec2(7.0, 9.0)));
    assert_eq!(m.espaco_saida, Some(vec2(7.0, 9.0)));
}

#[test]
fn moldura_margem_cabe_a_maior_palavra_e_nao_muda_com_o_estado() {
    let rotulos = RotulosCelula {
        desatualizada: "desatualizadíssima mesmo",
        ..RotulosCelula::PT_BR
    };
    let mut cena = Cena::nova("bancada-claro");
    let mut esquerdas = Vec::new();
    for estado in [
        EstadoCelula::Ociosa,
        EstadoCelula::Executando,
        EstadoCelula::Ok,
        EstadoCelula::Erro,
        EstadoCelula::Desatualizada,
    ] {
        let cfg = ConfigMoldura::new(rotulos).estado(estado);
        let m = medir_moldura(&mut cena, &cfg, &|_| {});
        esquerdas.push(m.entrada.unwrap().left() - m.celula.unwrap().left());
    }
    assert!(
        esquerdas.iter().all(|l| (l - esquerdas[0]).abs() < 0.01),
        "a margem pula entre estados: {esquerdas:?}"
    );
    // Mais larga que o mínimo antigo (2 × altura do controle = 64).
    assert!(esquerdas[0] > 64.0 + 20.0, "{esquerdas:?}");
}

#[test]
fn moldura_saida_em_largura_total_passa_por_baixo_da_margem() {
    let mut cena = Cena::nova("bancada-claro");
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR);
    let junto = medir_moldura(&mut cena, &cfg, &|_| {});
    let larga = medir_moldura(&mut cena, &cfg.saida_em_largura_total(true), &|_| {});
    let (j, l) = (junto.saida.unwrap(), larga.saida.unwrap());
    assert!(l.left() < j.left() - 20.0, "{l:?} x {j:?}");
    assert!(l.width() > j.width() + 20.0);
    // A saída fica abaixo da entrada nos dois modos.
    assert!(l.top() > larga.entrada.unwrap().top() + 20.0);
    // A entrada não muda de lugar.
    assert!((larga.entrada.unwrap().left() - junto.entrada.unwrap().left()).abs() < 0.01);
}

#[test]
fn moldura_tem_recuo_pelo_inset_e_aceita_recuo_zero_e_largura_minima() {
    let mut cena = Cena::nova("bancada-claro");
    let padrao = medir_moldura(
        &mut cena,
        &ConfigMoldura::new(RotulosCelula::PT_BR),
        &|_| {},
    );
    let zero = medir_moldura(
        &mut cena,
        &ConfigMoldura::new(RotulosCelula::PT_BR).recuo(0.0),
        &|_| {},
    );
    let (p, z) = (padrao.entrada.unwrap(), zero.entrada.unwrap());
    let inset = bancada_casca::componentes::EstiloDs::do_contexto(&cena.ctx)
        .medidas
        .inset;
    assert!(inset > 0.0);
    assert!(((p.left() - z.left()) - inset).abs() < 1.0, "{p:?} x {z:?}");
    assert!(((p.top() - z.top()) - inset).abs() < 1.0);
    assert!(((z.right() - p.right()) - inset).abs() < 1.0);

    // Largura mínima: num espaço de 100 pt a célula ainda mede 300.
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR).largura_minima(300.0);
    let m = medir_moldura(&mut cena, &cfg, &|ui| ui.set_max_width(100.0));
    assert!(m.celula.unwrap().width() >= 299.0, "{:?}", m.celula);
}

// ---------------------------------------------------------------------------------------------
// Cabeçalho fora da caixa, sem caixa, largura exata (borda inclusa) e sem atalhos de teclado
// ---------------------------------------------------------------------------------------------

#[test]
fn moldura_com_cabecalho_desenha_acima_e_fora_da_caixa_da_entrada() {
    let mut cena = Cena::nova("bancada-claro");
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR).numero(Some(1));
    let (mut cab, mut entrada, mut chamadas) = (None, None, 0);
    let mut formas = Vec::new();
    for _ in 0..2 {
        chamadas = 0;
        formas = cena.quadro(vec![], &mut |ui| {
            CelulaNotebook::moldura_com_cabecalho(
                ui,
                "cab",
                &cfg,
                |ui| {
                    chamadas += 1;
                    cab = Some(ui.label("Modo de Entrada").rect);
                },
                |ui| {
                    let r = ui.label("editor do app");
                    entrada = Some(r.rect);
                    Some(r)
                },
                None::<fn(&mut egui::Ui)>,
            );
        });
    }
    assert_eq!(chamadas, 1, "o cabeçalho é desenhado uma vez por quadro");
    let (cab, entrada) = (cab.unwrap(), entrada.unwrap());
    // Acima do editor, e não dentro da caixa (o editor tem a margem interna da caixa à esquerda).
    assert!(cab.bottom() <= entrada.top(), "{cab:?} x {entrada:?}");
    assert!(cab.left() < entrada.left(), "{cab:?} x {entrada:?}");
    let t = textos(&formas);
    assert!(
        t.contains("Modo de Entrada") && t.contains("editor do app"),
        "{t}"
    );
    assert!(!magenta(&formas));
}

#[test]
fn moldura_sem_caixa_de_entrada_entrega_a_coluna_inteira_ao_app() {
    let mut cena = Cena::nova("bancada-claro");
    let mut esquerda = [0.0_f32; 2];
    let mut larg = [0.0_f32; 2];
    for (i, sem) in [false, true].into_iter().enumerate() {
        let cfg = ConfigMoldura::new(RotulosCelula::PT_BR).sem_caixa_de_entrada(sem);
        for _ in 0..2 {
            cena.quadro(vec![], &mut |ui| {
                CelulaNotebook::moldura_sem_saida(ui, ("sc", sem), &cfg, |ui| {
                    esquerda[i] = ui.max_rect().left();
                    larg[i] = ui.max_rect().width();
                    Some(ui.label("editor"))
                });
            });
        }
    }
    assert!(esquerda[1] < esquerda[0], "sem a margem e a borda da caixa");
    assert!(larg[1] > larg[0] + 2.0, "{larg:?}");
}

#[test]
fn moldura_nao_passa_da_largura_disponivel_com_borda_e_tudo() {
    let mut cena = Cena::nova("bancada-claro");
    for estado in [
        EstadoCelula::Ociosa,
        EstadoCelula::Ok,
        EstadoCelula::Erro,
        EstadoCelula::Desatualizada,
    ] {
        for (simbolos, largura_total, sem_caixa, cabecalho) in [
            (false, false, false, false),
            (true, false, false, false),
            (false, true, false, false),
            (true, true, false, true),
            (false, false, true, true),
        ] {
            let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
                .estado(estado)
                .com_simbolos(simbolos)
                .saida_em_largura_total(largura_total)
                .sem_caixa_de_entrada(sem_caixa);
            let (mut largura, mut disponivel) = (0.0, 0.0);
            for _ in 0..2 {
                cena.quadro(vec![], &mut |ui| {
                    disponivel = ui.available_width();
                    let corpo = |ui: &mut egui::Ui| {
                        Some(
                            ui.add(
                                egui::TextEdit::singleline(&mut String::new())
                                    .id(id_entrada_celula("w"))
                                    .desired_width(f32::INFINITY),
                            ),
                        )
                    };
                    let saida = Some(|ui: &mut egui::Ui| {
                        ui.label("saída");
                    });
                    let r = if cabecalho {
                        CelulaNotebook::moldura_com_cabecalho(
                            ui,
                            "w",
                            &cfg,
                            |ui| {
                                ui.label("cabeçalho");
                            },
                            corpo,
                            saida,
                        )
                    } else {
                        CelulaNotebook::moldura(ui, "w", &cfg, corpo, saida)
                    };
                    largura = r.resposta.rect.width();
                });
            }
            assert!(
                largura <= disponivel,
                "{estado:?} simbolos={simbolos} total={largura_total} sem_caixa={sem_caixa}: \
                 célula {largura} > disponível {disponivel}"
            );
            assert!(
                (largura - disponivel).abs() < 0.01,
                "a célula ocupa a largura disponível: {largura} x {disponivel}"
            );
        }
    }
}

#[test]
fn celula_show_nao_passa_da_largura_disponivel_e_respeita_a_minima() {
    let mut cena = Cena::nova("bancada-claro");
    for (estado, saida) in [
        (EstadoCelula::Ok, Some("resultado")),
        (EstadoCelula::Erro, Some("falhou")),
        (EstadoCelula::Desatualizada, Some("antigo")),
        (EstadoCelula::Ociosa, None),
    ] {
        let mut texto = String::from("x");
        let (mut largura, mut disponivel) = (0.0, 0.0);
        for _ in 0..2 {
            cena.quadro(vec![], &mut |ui| {
                disponivel = ui.available_width();
                largura = CelulaNotebook::new("s", &mut texto, RotulosCelula::PT_BR)
                    .estado(estado)
                    .saida(saida)
                    .com_simbolos(true)
                    .show(ui)
                    .resposta
                    .rect
                    .width();
            });
        }
        assert!(
            largura <= disponivel,
            "{estado:?}: {largura} > {disponivel}"
        );
    }
    // Largura mínima maior que o espaço: a célula tem exatamente o mínimo.
    let cfg = ConfigMoldura::new(RotulosCelula::PT_BR).largura_minima(2000.0);
    let mut largura = 0.0;
    for _ in 0..2 {
        cena.quadro(vec![], &mut |ui| {
            largura = CelulaNotebook::moldura_sem_saida(ui, "min", &cfg, |ui| Some(ui.label("a")))
                .resposta
                .rect
                .width();
        });
    }
    assert!((largura - 2000.0).abs() < 0.01, "{largura}");
}

#[test]
fn sem_modos_de_teclado_nao_consome_a_tecla_nem_emite_evento() {
    for (comando, mods, tecla) in [
        (true, SHIFT, Key::Enter),
        (true, CTRL, Key::Enter),
        (true, NADA, Key::Enter),
        (false, SHIFT, Key::Enter),
        (false, CTRL, Key::Enter),
        (false, NADA, Key::Escape),
    ] {
        for sem in [false, true] {
            let mut cena = Cena::nova("bancada-claro");
            let cfg = if sem {
                ConfigMoldura::new(RotulosCelula::PT_BR).sem_modos_de_teclado()
            } else {
                ConfigMoldura::new(RotulosCelula::PT_BR)
            };
            let eventos = std::cell::RefCell::new(Vec::new());
            let viu_a_tecla = std::cell::Cell::new(false);
            let mut texto = String::from("a");
            let mut desenho = |ui: &mut egui::Ui| {
                let r = CelulaNotebook::moldura_sem_saida(ui, "k", &cfg, |ui| {
                    Some(
                        ui.add(
                            egui::TextEdit::singleline(&mut texto)
                                .id(id_entrada_celula("k"))
                                .event_filter(egui::EventFilter {
                                    escape: true,
                                    ..egui::EventFilter::default()
                                }),
                        ),
                    )
                });
                eventos.borrow_mut().extend(r.evento);
                // Depois da célula: a tecla ainda está na entrada do quadro?
                if ui.input(|i| i.key_pressed(tecla)) {
                    viu_a_tecla.set(true);
                }
            };
            if comando {
                focar_celula(&cena.ctx, "k");
            } else {
                editar_celula(&cena.ctx, "k");
            }
            for _ in 0..3 {
                cena.quadro(vec![], &mut desenho);
            }
            eventos.borrow_mut().clear();
            viu_a_tecla.set(false);
            cena.tecla(tecla, mods, &mut desenho);
            let (eventos, viu_a_tecla) = (eventos.into_inner(), viu_a_tecla.get());
            let rotulo = format!("comando={comando} {mods:?} {tecla:?} sem={sem}");
            if sem {
                assert!(viu_a_tecla, "a tecla ficou para o app: {rotulo}");
                for e in &eventos {
                    assert!(
                        !matches!(
                            e,
                            EventoCelula::Executar { .. }
                                | EventoCelula::SairDaEdicao
                                | EventoCelula::EntrouNaEdicao
                        ),
                        "evento de atalho com a opção ligada: {e:?} ({rotulo})"
                    );
                }
                // Em modo comando só o foco vale: Enter não leva o foco à entrada.
                if comando {
                    assert!(
                        !cena.ctx.memory(|m| m.has_focus(id_entrada_celula("k"))),
                        "{rotulo}"
                    );
                }
            } else {
                assert!(
                    !viu_a_tecla,
                    "sem a opção a célula consome a tecla: {rotulo}"
                );
                assert!(!eventos.is_empty(), "{rotulo}");
            }
        }
    }
}

#[test]
fn sem_modos_de_teclado_na_celula_pronta_tambem() {
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = String::from("a");
    let (mut eventos, mut viu) = (Vec::new(), false);
    let mut desenho = |ui: &mut egui::Ui| {
        let r = CelulaNotebook::new("p", &mut texto, RotulosCelula::PT_BR)
            .sem_modos_de_teclado()
            .show(ui);
        eventos.extend(r.evento);
        viu |= ui.input(|i| i.key_pressed(Key::Enter));
    };
    focar_celula(&cena.ctx, "p");
    for _ in 0..3 {
        cena.quadro(vec![], &mut desenho);
    }
    cena.tecla(Key::Enter, SHIFT, &mut desenho);
    assert!(viu);
    assert!(
        !eventos
            .iter()
            .any(|e| matches!(e, EventoCelula::Executar { .. })),
        "{eventos:?}"
    );
}

fn largura_da_margem_medida(cena: &mut Cena, cfg: &ConfigMoldura<'_>) -> f32 {
    let mut l = 0.0;
    for _ in 0..2 {
        cena.quadro(vec![], &mut |ui| {
            let e = bancada_casca::componentes::EstiloDs::do_contexto(ui.ctx());
            l = bancada_casca::componentes::midia::largura_da_margem_com(ui, &e, cfg);
        });
    }
    l
}

#[test]
fn margem_fixa_e_respeitada_e_compacta_e_menor_e_estavel() {
    let mut cena = Cena::nova("bancada-claro");
    let base = ConfigMoldura::new(RotulosCelula::PT_BR).numero(Some(3));
    let padrao = largura_da_margem_medida(&mut cena, &base);
    assert!((largura_da_margem_medida(&mut cena, &base.margem(40.0)) - 40.0).abs() < 0.01);
    assert!(
        (largura_da_margem_medida(&mut cena, &base.margem(40.0).margem_compacta(true)) - 40.0)
            .abs()
            < 0.01
    );
    let mut compactas = Vec::new();
    for estado in [
        EstadoCelula::Ociosa,
        EstadoCelula::Executando,
        EstadoCelula::Ok,
        EstadoCelula::Erro,
        EstadoCelula::Desatualizada,
    ] {
        let cfg = base.estado(estado).margem_compacta(true);
        compactas.push(largura_da_margem_medida(&mut cena, &cfg));
    }
    assert!(
        compactas.iter().all(|c| (c - compactas[0]).abs() < 0.01),
        "{compactas:?}"
    );
    assert!(compactas[0] < padrao, "{compactas:?} x {padrao}");
    // A célula usa a largura da margem: a compacta é mais estreita na moldura também.
    let mut esq = [0.0_f32; 2];
    for (i, compacta) in [false, true].into_iter().enumerate() {
        let cfg = base.margem_compacta(compacta);
        for _ in 0..2 {
            cena.quadro(vec![], &mut |ui| {
                CelulaNotebook::moldura_sem_saida(ui, ("mc", compacta), &cfg, |ui| {
                    esq[i] = ui.max_rect().left();
                    Some(ui.label("e"))
                });
            });
        }
    }
    assert!(esq[1] < esq[0], "{esq:?}");
}

#[test]
fn moldura_sem_caixa_de_saida_e_mais_baixa_e_tem_largura_exata() {
    let mut cena = Cena::nova("bancada-claro");
    let mut alt = [0.0_f32; 2];
    let mut larg = [0.0_f32; 2];
    let mut disp = 0.0;
    for (i, sem) in [false, true].into_iter().enumerate() {
        let cfg = ConfigMoldura::new(RotulosCelula::PT_BR)
            .estado(EstadoCelula::Erro)
            .sem_caixa_de_saida(sem);
        for _ in 0..2 {
            cena.quadro(vec![], &mut |ui| {
                disp = ui.available_width();
                let r = CelulaNotebook::moldura(
                    ui,
                    ("sx", sem),
                    &cfg,
                    |ui| Some(ui.label("editor")),
                    Some(|ui: &mut egui::Ui| {
                        for _ in 0..8 {
                            ui.label("saída");
                        }
                    }),
                );
                alt[i] = r.resposta.rect.height();
                larg[i] = r.resposta.rect.width();
            });
        }
    }
    assert!(alt[1] < alt[0] - 4.0, "{alt:?}");
    assert!(
        (larg[0] - disp).abs() < 0.01 && (larg[1] - disp).abs() < 0.01,
        "{larg:?} x {disp}"
    );
}

#[test]
fn tab_nao_foca_a_margem_com_sem_modos_de_teclado() {
    for sem in [false, true] {
        let mut cena = Cena::nova("bancada-claro");
        let cfg = if sem {
            ConfigMoldura::new(RotulosCelula::PT_BR).sem_modos_de_teclado()
        } else {
            ConfigMoldura::new(RotulosCelula::PT_BR)
        };
        let mut texto = String::new();
        let mut desenho = |ui: &mut egui::Ui| {
            CelulaNotebook::moldura_sem_saida(ui, "tab", &cfg, |ui| {
                Some(ui.add(egui::TextEdit::singleline(&mut texto).id(id_entrada_celula("tab"))))
            });
        };
        for _ in 0..2 {
            cena.quadro(vec![], &mut desenho);
        }
        cena.tecla(Key::Tab, NADA, &mut desenho);
        let na_entrada = cena.ctx.memory(|m| m.has_focus(id_entrada_celula("tab")));
        // Sem a opção a margem vem antes da entrada na ordem do Tab.
        assert_eq!(na_entrada, sem, "sem_modos_de_teclado={sem}");
    }
}

// ---------------------------------------------------------------------------------------------
// esmaecer_desatualizada e vao_da_margem
// ---------------------------------------------------------------------------------------------

fn opacidade_da_saida(cena: &mut Cena, cfg: &ConfigMoldura<'_>) -> f32 {
    let mut op = 0.0;
    for _ in 0..2 {
        cena.quadro(vec![], &mut |ui| {
            CelulaNotebook::moldura(
                ui,
                "op",
                cfg,
                |ui| Some(ui.label("editor")),
                Some(|ui: &mut egui::Ui| {
                    op = ui.opacity();
                    ui.label("saida");
                }),
            );
        });
    }
    op
}

#[test]
fn desatualizada_esmaece_por_padrao_e_pode_desligar_com_e_sem_caixa() {
    let mut cena = Cena::nova("bancada-claro");
    for sem_caixa in [false, true] {
        let base = ConfigMoldura::new(RotulosCelula::PT_BR)
            .estado(EstadoCelula::Desatualizada)
            .sem_caixa_de_saida(sem_caixa);
        assert!(base.esmaecer_desatualizada);
        let esmaecida = opacidade_da_saida(&mut cena, &base);
        assert!(
            (esmaecida - 0.6).abs() < 0.01,
            "sem_caixa={sem_caixa}: {esmaecida}"
        );
        let plena = opacidade_da_saida(&mut cena, &base.esmaecer_desatualizada(false));
        assert!((plena - 1.0).abs() < 0.01, "sem_caixa={sem_caixa}: {plena}");
    }
    // Outros estados nunca esmaecem.
    let ok = ConfigMoldura::new(RotulosCelula::PT_BR).estado(EstadoCelula::Ok);
    assert!((opacidade_da_saida(&mut cena, &ok) - 1.0).abs() < 0.01);
}

#[test]
fn celula_notebook_tem_os_mesmos_ajustes_de_esmaecer_e_vao() {
    let mut cena = Cena::nova("bancada-claro");
    let mut texto = String::new();
    // Só precisa compilar e desenhar: o caminho é o mesmo da moldura.
    for _ in 0..2 {
        cena.quadro(vec![], &mut |ui| {
            CelulaNotebook::new("n1", &mut texto, RotulosCelula::PT_BR)
                .estado(EstadoCelula::Desatualizada)
                .saida(Some("x"))
                .esmaecer_desatualizada(false)
                .vao_da_margem(6.0)
                .show(ui);
        });
    }
}

#[test]
fn vao_da_margem_afasta_a_entrada_e_o_padrao_nao_muda() {
    let mut cena = Cena::nova("bancada-claro");
    let base = ConfigMoldura::new(RotulosCelula::PT_BR);
    assert_eq!(base.vao_da_margem, 0.0);
    let zero = medir_moldura(&mut cena, &base, &|_| {}).entrada.unwrap();
    let doze = medir_moldura(&mut cena, &base.vao_da_margem(12.0), &|_| {})
        .entrada
        .unwrap();
    assert!(
        ((doze.left() - zero.left()) - 12.0).abs() < 0.01,
        "{zero:?} x {doze:?}"
    );
    let neg = medir_moldura(&mut cena, &base.vao_da_margem(-5.0), &|_| {})
        .entrada
        .unwrap();
    assert!((neg.left() - zero.left()).abs() < 0.01);
}
