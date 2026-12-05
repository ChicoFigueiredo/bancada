//! Os componentes de entrada, sem janela: digitação, teclado, eventos, estados e tokens (nada
//! magenta).
#![allow(clippy::unwrap_used)]

use bancada_casca::componentes::entrada::{
    Campo, Data, Hora, Limites, PedidoDeCaminho, TipoCaminho, Triestado, aplicar_mascara, busca,
    caixa_triestado, campo_caminho, campo_numero, deslizante_com_passo, desmascarar, formatar_hex,
    formatar_numero, grupo_radio, interruptor, intervalo_com_passo, ler_hex, ler_numero,
    mascara_completa, seletor_de_cor,
};
use bancada_casca::egui::{
    self, Color32, Context, Event, Id, Key, Modifiers, RawInput, Rect, Shape, pos2, vec2,
};
use bancada_casca::tema::{CatalogoDeTemas, Densidade, TemaAtivo};
use std::sync::Arc;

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

    fn quadro<F: FnMut(&mut egui::Ui)>(
        &mut self,
        eventos: Vec<Event>,
        mut f: F,
    ) -> egui::FullOutput {
        self.tempo += 0.1;
        let entrada = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(800.0, 600.0))),
            time: Some(self.tempo),
            events: eventos,
            ..RawInput::default()
        };
        let mut saida = self.ctx.run_ui(entrada, |ui| f(ui));
        saida.textures_delta.clear();
        saida
    }

    fn quadros<F: FnMut(&mut egui::Ui)>(&mut self, n: usize, mut f: F) {
        for _ in 0..n {
            self.quadro(vec![], &mut f);
        }
    }

    fn foco(&mut self, id: Id) {
        self.ctx.memory_mut(|m| m.request_focus(id));
    }

    fn tecla<F: FnMut(&mut egui::Ui)>(&mut self, key: Key, mods: Modifiers, mut f: F) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: Some(key),
            pressed,
            repeat: false,
            modifiers: mods,
        };
        self.quadro(vec![ev(true)], &mut f);
        self.quadro(vec![ev(false)], &mut f);
    }

    fn digitar<F: FnMut(&mut egui::Ui)>(&mut self, texto: &str, mut f: F) {
        self.quadro(vec![Event::Text(texto.to_owned())], &mut f);
        self.quadro(vec![], &mut f);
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
                p.stroke.color == egui::epaint::ColorMode::Solid(Color32::MAGENTA)
                    || p.fill == Color32::MAGENTA
            }
            Shape::Vec(v) => v.iter().any(na_forma),
            _ => false,
        }
    }
    shapes.iter().any(|c| na_forma(&c.shape))
}

fn id_texto(id: &str) -> Id {
    Id::new(id).with("texto")
}

// ---------- funções puras ----------

#[test]
fn mascara_formata_insere_literais_e_corta() {
    let cpf = "###.###.###-##";
    assert_eq!(aplicar_mascara("12345678901", cpf), "123.456.789-01");
    assert_eq!(aplicar_mascara("123456789012345", cpf), "123.456.789-01");
    assert_eq!(aplicar_mascara("1234", cpf), "123.4");
    assert_eq!(
        aplicar_mascara("123.", cpf),
        "123",
        "o literal final some: Backspace funciona"
    );
    assert_eq!(
        aplicar_mascara("a1b2", cpf),
        "12",
        "letras não entram num espaço de dígito"
    );
    assert_eq!(aplicar_mascara("", cpf), "");
    assert_eq!(
        aplicar_mascara("11987654321", "(##) #####-####"),
        "(11) 98765-4321"
    );
    assert_eq!(desmascarar("123.456.789-01", cpf), "12345678901");
    assert!(mascara_completa("123.456.789-01", cpf));
    assert!(!mascara_completa("123.456", cpf));
}

#[test]
fn numero_pt_br_formata_e_le() {
    assert_eq!(formatar_numero(1234.5, 2), "1234,50");
    assert_eq!(formatar_numero(3.0, 0), "3");
    assert_eq!(formatar_numero(-0.001, 2), "0,00");
    assert_eq!(ler_numero("1.234,5"), Some(1234.5));
    assert_eq!(ler_numero("1234,5"), Some(1234.5));
    assert_eq!(ler_numero("1.234"), Some(1234.0));
    assert_eq!(ler_numero("1.234.567"), Some(1_234_567.0));
    assert_eq!(ler_numero("12.5"), Some(12.5));
    assert_eq!(ler_numero("-3,25"), Some(-3.25));
    assert_eq!(ler_numero(""), None);
    assert_eq!(ler_numero("abc"), None);
    assert_eq!(ler_numero("1,2,3"), None);
    let l = Limites::novo(0.0, 10.0, 0.5, 1);
    assert_eq!(l.ajustar(12.0), 10.0);
    assert_eq!(l.ajustar(-1.0), 0.0);
    assert_eq!(l.ajustar(1.26), 1.3);
    assert_eq!(l.ajustar(f64::NAN), 0.0);
    assert_eq!(l.passo_grande, 5.0);
}

#[test]
fn data_valida_o_calendario() {
    assert!(Data::nova(2024, 2, 29).is_some());
    assert!(Data::nova(2023, 2, 29).is_none());
    assert!(Data::nova(1900, 2, 29).is_none());
    assert!(Data::nova(2000, 2, 29).is_some());
    assert!(Data::nova(2024, 4, 31).is_none());
    assert!(Data::nova(2024, 13, 1).is_none());
    assert!(Data::nova(0, 1, 1).is_none());
    assert_eq!(Data::ler("05/03/2024"), Data::nova(2024, 3, 5));
    assert_eq!(Data::ler("5/3/2024"), None);
    assert_eq!(Data::ler("31/04/2024"), None);
    assert_eq!(Data::nova(2024, 3, 5).unwrap().to_string(), "05/03/2024");
    // 01/01/1970 foi quinta; 29/02/2024 também.
    assert_eq!(Data::nova(1970, 1, 1).unwrap().dia_da_semana(), 4);
    assert_eq!(Data::nova(2024, 2, 29).unwrap().dia_da_semana(), 4);
    assert_eq!(Data::nova(2026, 12, 4).unwrap().dia_da_semana(), 5);
    let d = Data::nova(2024, 1, 31).unwrap();
    assert_eq!(d.somar_meses(1), Data::nova(2024, 2, 29));
    assert_eq!(d.somar_dias(1), Data::nova(2024, 2, 1));
    assert_eq!(d.somar_dias(-31), Data::nova(2023, 12, 31));
    for dias in [-800_000, -1, 0, 1, 19_000, 2_900_000] {
        if let Some(d) = Data::de_dias(dias) {
            assert_eq!(d.dias_desde_1970(), dias);
        }
    }
}

#[test]
fn hora_valida_e_da_a_volta() {
    assert_eq!(Hora::ler("09:30"), Hora::nova(9, 30));
    assert_eq!(Hora::ler("24:00"), None);
    assert_eq!(Hora::ler("12:60"), None);
    assert_eq!(Hora::ler("9:30"), None);
    assert_eq!(
        Hora::nova(23, 50).unwrap().somar_minutos(15),
        Hora::nova(0, 5).unwrap()
    );
    assert_eq!(
        Hora::nova(0, 5).unwrap().somar_minutos(-10),
        Hora::nova(23, 55).unwrap()
    );
    assert_eq!(Hora::nova(9, 5).unwrap().to_string(), "09:05");
}

#[test]
fn hex_vai_e_volta() {
    assert_eq!(formatar_hex([255, 128, 0, 255]), "#FF8000");
    assert_eq!(formatar_hex([1, 2, 3, 4]), "#01020304");
    assert_eq!(ler_hex("#f80"), Some([255, 136, 0, 255]));
    assert_eq!(ler_hex("ff8000"), Some([255, 128, 0, 255]));
    assert_eq!(ler_hex("#FF800080"), Some([255, 128, 0, 128]));
    assert_eq!(ler_hex("#12"), None);
    assert_eq!(ler_hex("#gg0000"), None);
}

#[test]
fn triestado_alterna_e_resume() {
    assert_eq!(Triestado::Desmarcado.proximo(), Triestado::Marcado);
    assert_eq!(Triestado::Marcado.proximo(), Triestado::Desmarcado);
    assert_eq!(Triestado::Indeterminado.proximo(), Triestado::Marcado);
    assert_eq!(
        Triestado::de_filhos(&[true, false]),
        Triestado::Indeterminado
    );
    assert_eq!(Triestado::de_filhos(&[true, true]), Triestado::Marcado);
    assert_eq!(Triestado::de_filhos(&[false, false]), Triestado::Desmarcado);
}

// ---------- campos de texto ----------

#[test]
fn campo_simples_recebe_digitacao_e_limpa() {
    let mut c = Cena::nova("bancada-claro");
    let mut texto = String::from("ab");
    let desenha = |ui: &mut egui::Ui, t: &mut String| {
        Campo::novo("Nome").id("n1").limpavel(true).simples(ui, t);
    };
    c.quadros(2, |ui| desenha(ui, &mut texto));
    c.foco(id_texto("n1"));
    c.quadros(2, |ui| desenha(ui, &mut texto));
    c.digitar("cd", |ui| desenha(ui, &mut texto));
    assert_eq!(texto, "abcd");
}

#[test]
fn somente_leitura_nao_edita() {
    let mut c = Cena::nova("bancada-claro");
    let mut texto = String::from("fixo");
    let desenha = |ui: &mut egui::Ui, t: &mut String| {
        Campo::novo("Id")
            .id("ro")
            .somente_leitura(true)
            .simples(ui, t);
    };
    c.quadros(2, |ui| desenha(ui, &mut texto));
    c.foco(id_texto("ro"));
    c.quadros(2, |ui| desenha(ui, &mut texto));
    c.digitar("x", |ui| desenha(ui, &mut texto));
    c.tecla(Key::Backspace, Modifiers::NONE, |ui| {
        desenha(ui, &mut texto)
    });
    assert_eq!(texto, "fixo");
}

#[test]
fn busca_escape_limpa_e_escape_vazio_nao_mexe() {
    let mut c = Cena::nova("bancada-claro");
    let mut termo = String::from("abc");
    let mut mudou = false;
    let id = {
        // O id do TextEdit da busca vem do id automático; descobre-o pelo foco.
        let mut r_id = None;
        c.quadro(vec![], |ui| {
            r_id = Some(busca(ui, &mut termo, "Buscar").id);
        });
        r_id.unwrap()
    };
    c.foco(id);
    c.quadros(2, |ui| {
        busca(ui, &mut termo, "Buscar");
    });
    c.digitar("d", |ui| {
        busca(ui, &mut termo, "Buscar");
    });
    assert_eq!(termo, "abcd");
    c.tecla(Key::Escape, Modifiers::NONE, |ui| {
        mudou |= busca(ui, &mut termo, "Buscar").changed();
    });
    assert_eq!(termo, "");
    assert!(mudou, "limpar com Escape marca changed()");
}

#[test]
fn campo_mascarado_insere_pontuacao() {
    let mut c = Cena::nova("bancada-claro");
    let mut cpf = String::new();
    let desenha = |ui: &mut egui::Ui, t: &mut String| {
        Campo::novo("CPF")
            .id("cpf")
            .mascarado(ui, t, "###.###.###-##");
    };
    c.quadros(2, |ui| desenha(ui, &mut cpf));
    c.foco(id_texto("cpf"));
    c.quadros(2, |ui| desenha(ui, &mut cpf));
    c.digitar("12345678901", |ui| desenha(ui, &mut cpf));
    assert_eq!(cpf, "123.456.789-01");
    c.digitar("99", |ui| desenha(ui, &mut cpf));
    assert_eq!(cpf, "123.456.789-01", "não passa do tamanho da máscara");
}

// ---------- número ----------

fn numero(c: &mut Cena, v: &mut f64, lim: Limites, eventos: Vec<Event>) {
    c.quadro(eventos, |ui| {
        Campo::novo("Qtd").id("num").numero(ui, v, lim);
    });
}

#[test]
fn numero_setas_somam_o_passo_e_shift_o_passo_grande() {
    let mut c = Cena::nova("bancada-claro");
    let lim = Limites::novo(0.0, 25.0, 1.0, 0);
    let mut v = 5.0;
    numero(&mut c, &mut v, lim, vec![]);
    c.foco(id_texto("num"));
    numero(&mut c, &mut v, lim, vec![]);
    numero(&mut c, &mut v, lim, vec![]);
    c.tecla(Key::ArrowUp, Modifiers::NONE, |ui| {
        Campo::novo("Qtd").id("num").numero(ui, &mut v, lim);
    });
    assert_eq!(v, 6.0);
    c.tecla(Key::ArrowUp, Modifiers::SHIFT, |ui| {
        Campo::novo("Qtd").id("num").numero(ui, &mut v, lim);
    });
    assert_eq!(v, 16.0);
    c.tecla(Key::ArrowUp, Modifiers::SHIFT, |ui| {
        Campo::novo("Qtd").id("num").numero(ui, &mut v, lim);
    });
    assert_eq!(v, 25.0, "limitado ao máximo");
    c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| {
        Campo::novo("Qtd").id("num").numero(ui, &mut v, lim);
    });
    assert_eq!(v, 24.0);
}

#[test]
fn numero_digitado_em_pt_br_vira_valor_e_invalido_nao_muda() {
    let mut c = Cena::nova("bancada-claro");
    let lim = Limites::novo(0.0, 1000.0, 0.5, 2);
    let mut v = 1.0;
    let desenha = |ui: &mut egui::Ui, v: &mut f64| {
        Campo::novo("Preço").id("preco").numero(ui, v, lim);
    };
    c.quadros(2, |ui| desenha(ui, &mut v));
    c.foco(id_texto("preco"));
    c.quadros(2, |ui| desenha(ui, &mut v));
    // seleciona tudo e digita por cima
    c.tecla(Key::A, Modifiers::COMMAND, |ui| desenha(ui, &mut v));
    c.digitar("2,75", |ui| desenha(ui, &mut v));
    assert_eq!(v, 2.75);
    c.tecla(Key::A, Modifiers::COMMAND, |ui| desenha(ui, &mut v));
    c.digitar("abc", |ui| desenha(ui, &mut v));
    assert_eq!(v, 2.75, "texto inválido não muda o valor");
    // Escape descarta o rascunho e volta ao valor formatado
    c.tecla(Key::Escape, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 2.75);
}

#[test]
fn numero_stepper_por_teclado_respeita_os_limites() {
    let mut c = Cena::nova("bancada-claro");
    let lim = Limites::novo(0.0, 3.0, 1.0, 0);
    let mut v = 2.0;
    let desenha = |ui: &mut egui::Ui, v: &mut f64| {
        Campo::novo("Qtd").id("st").numero(ui, v, lim);
    };
    c.quadros(2, |ui| desenha(ui, &mut v));
    c.foco(Id::new("st").with("mais"));
    c.quadros(2, |ui| desenha(ui, &mut v));
    c.tecla(Key::Enter, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 3.0);
    c.tecla(Key::Enter, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 3.0, "no máximo o + fica inativo");
    c.foco(Id::new("st").with("menos"));
    c.quadros(2, |ui| desenha(ui, &mut v));
    c.tecla(Key::Space, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 2.0);
    let _ = campo_numero;
}

// ---------- data e hora ----------

#[test]
fn data_digitada_valida_o_calendario() {
    let mut c = Cena::nova("bancada-claro");
    let mut d: Option<Data> = None;
    let desenha = |ui: &mut egui::Ui, d: &mut Option<Data>| {
        Campo::novo("Data").id("data").data(ui, d);
    };
    c.quadros(2, |ui| desenha(ui, &mut d));
    c.foco(id_texto("data"));
    c.quadros(2, |ui| desenha(ui, &mut d));
    c.digitar("29022024", |ui| desenha(ui, &mut d));
    assert_eq!(d, Data::nova(2024, 2, 29));
    // 31/04 não existe: o valor fica como estava.
    c.tecla(Key::A, Modifiers::COMMAND, |ui| desenha(ui, &mut d));
    c.digitar("31042024", |ui| desenha(ui, &mut d));
    assert_eq!(d, Data::nova(2024, 2, 29));
    // Esvaziar o campo zera a data.
    c.tecla(Key::A, Modifiers::COMMAND, |ui| desenha(ui, &mut d));
    c.tecla(Key::Backspace, Modifiers::NONE, |ui| desenha(ui, &mut d));
    assert_eq!(d, None);
}

#[test]
fn hora_digitada_e_com_setas() {
    let mut c = Cena::nova("bancada-claro");
    let mut h: Option<Hora> = Hora::nova(9, 30);
    let desenha = |ui: &mut egui::Ui, h: &mut Option<Hora>| {
        Campo::novo("Hora").id("hora").hora(ui, h);
    };
    c.quadros(2, |ui| desenha(ui, &mut h));
    c.foco(id_texto("hora"));
    c.quadros(2, |ui| desenha(ui, &mut h));
    c.tecla(Key::ArrowUp, Modifiers::NONE, |ui| desenha(ui, &mut h));
    assert_eq!(h, Hora::nova(9, 31));
    c.tecla(Key::ArrowDown, Modifiers::SHIFT, |ui| desenha(ui, &mut h));
    assert_eq!(h, Hora::nova(9, 16));
    c.tecla(Key::A, Modifiers::COMMAND, |ui| desenha(ui, &mut h));
    c.digitar("2359", |ui| desenha(ui, &mut h));
    assert_eq!(h, Hora::nova(23, 59));
    c.tecla(Key::A, Modifiers::COMMAND, |ui| desenha(ui, &mut h));
    c.digitar("2460", |ui| desenha(ui, &mut h));
    assert_eq!(h, Hora::nova(23, 59), "24:60 não existe");
}

// ---------- caminho ----------

#[test]
fn caminho_devolve_pedido_sem_abrir_dialogo() {
    let mut c = Cena::nova("bancada-claro");
    let mut caminho = String::from("/tmp/a.txt");
    let mut pedido: Option<PedidoDeCaminho> = None;
    let desenha = |ui: &mut egui::Ui, caminho: &mut String, p: &mut Option<PedidoDeCaminho>| {
        *p = p.take().or(Campo::novo("Arquivo").id("arq").caminho(
            ui,
            caminho,
            TipoCaminho::Arquivo,
        ));
    };
    c.quadros(2, |ui| desenha(ui, &mut caminho, &mut pedido));
    assert!(pedido.is_none());
    c.foco(Id::new("arq").with("procurar"));
    c.quadros(2, |ui| desenha(ui, &mut caminho, &mut pedido));
    c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        desenha(ui, &mut caminho, &mut pedido)
    });
    let p = pedido.expect("Enter no botão pede o diálogo");
    assert_eq!(p.tipo, TipoCaminho::Arquivo);
    assert_eq!(p.atual, "/tmp/a.txt");
    assert_eq!(p.campo, Id::new("arq"));
    assert_eq!(caminho, "/tmp/a.txt", "o componente não altera o caminho");
    let _ = campo_caminho;
}

// ---------- escolhas ----------

fn id_do_primeiro(c: &mut Cena, f: impl Fn(&mut egui::Ui) -> egui::Response) -> Id {
    let mut id = None;
    c.quadro(vec![], |ui| id = Some(f(ui).id));
    id.unwrap()
}

#[test]
fn triestado_alterna_com_espaco_e_enter() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Triestado::Indeterminado;
    let mut mudou = 0;
    let id = id_do_primeiro(&mut c, |ui| {
        caixa_triestado(ui, &mut Triestado::Desmarcado, "Todos")
    });
    c.foco(id);
    c.quadros(2, |ui| {
        caixa_triestado(ui, &mut t, "Todos");
    });
    c.tecla(Key::Space, Modifiers::NONE, |ui| {
        mudou += usize::from(caixa_triestado(ui, &mut t, "Todos").changed());
    });
    assert_eq!(t, Triestado::Marcado);
    c.tecla(Key::Enter, Modifiers::NONE, |ui| {
        mudou += usize::from(caixa_triestado(ui, &mut t, "Todos").changed());
    });
    assert_eq!(t, Triestado::Desmarcado);
    assert_eq!(mudou, 2);
}

#[test]
fn desabilitado_nao_alterna() {
    let mut c = Cena::nova("bancada-claro");
    let mut t = Triestado::Desmarcado;
    let mut ligado = false;
    for _ in 0..3 {
        c.quadro(vec![], |ui| {
            ui.add_enabled_ui(false, |ui| {
                caixa_triestado(ui, &mut t, "x");
                interruptor(ui, &mut ligado, "y");
            });
        });
    }
    assert_eq!(t, Triestado::Desmarcado);
    assert!(!ligado);
}

#[test]
fn interruptor_alterna() {
    let mut c = Cena::nova("bancada-claro");
    let mut ligado = false;
    let id = id_do_primeiro(&mut c, |ui| interruptor(ui, &mut false, "Avisos"));
    c.foco(id);
    c.quadros(2, |ui| {
        interruptor(ui, &mut ligado, "Avisos");
    });
    c.tecla(Key::Space, Modifiers::NONE, |ui| {
        interruptor(ui, &mut ligado, "Avisos");
    });
    assert!(ligado);
}

#[test]
fn radio_setas_movem_escolha_e_dao_a_volta() {
    let mut c = Cena::nova("bancada-claro");
    let opcoes = ["A", "B", "C"];
    let mut sel = 0usize;
    let id = id_do_primeiro(&mut c, |ui| grupo_radio(ui, &mut 0, &opcoes));
    c.foco(id);
    c.quadros(2, |ui| {
        grupo_radio(ui, &mut sel, &opcoes);
    });
    let desenha = |ui: &mut egui::Ui, sel: &mut usize| {
        grupo_radio(ui, sel, &opcoes);
    };
    c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| desenha(ui, &mut sel));
    assert_eq!(sel, 1);
    c.quadros(2, |ui| desenha(ui, &mut sel));
    c.tecla(Key::ArrowDown, Modifiers::NONE, |ui| desenha(ui, &mut sel));
    assert_eq!(sel, 2);
    c.quadros(2, |ui| desenha(ui, &mut sel));
    c.tecla(Key::ArrowRight, Modifiers::NONE, |ui| desenha(ui, &mut sel));
    assert_eq!(sel, 0, "dá a volta");
    c.quadros(2, |ui| desenha(ui, &mut sel));
    c.tecla(Key::ArrowUp, Modifiers::NONE, |ui| desenha(ui, &mut sel));
    assert_eq!(sel, 2, "volta ao fim");
}

// ---------- faixas ----------

#[test]
fn deslizante_teclado_passo_e_extremos() {
    let mut c = Cena::nova("bancada-claro");
    let mut v = 50.0;
    let mut base = None;
    c.quadro(vec![], |ui| {
        base = Some(ui.auto_id_with("bancada-faixa"));
        deslizante_com_passo(ui, &mut 50.0, 0.0..=100.0, 5.0);
    });
    c.foco(base.unwrap().with(0));
    let desenha = |ui: &mut egui::Ui, v: &mut f64| {
        deslizante_com_passo(ui, v, 0.0..=100.0, 5.0);
    };
    c.quadros(2, |ui| desenha(ui, &mut v));
    c.tecla(Key::ArrowRight, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 55.0);
    c.tecla(Key::ArrowLeft, Modifiers::SHIFT, |ui| desenha(ui, &mut v));
    assert_eq!(v, 5.0);
    c.tecla(Key::ArrowLeft, Modifiers::NONE, |ui| desenha(ui, &mut v));
    c.tecla(Key::ArrowLeft, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 0.0, "limitado ao mínimo");
    c.tecla(Key::End, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, 100.0);
}

#[test]
fn intervalo_polegares_nao_se_cruzam() {
    let mut c = Cena::nova("bancada-claro");
    let mut v = (50.0, 52.0);
    let mut base = None;
    c.quadro(vec![], |ui| {
        base = Some(ui.auto_id_with("bancada-faixa"));
        intervalo_com_passo(ui, &mut (50.0, 52.0), 0.0..=100.0, 1.0);
    });
    c.foco(base.unwrap().with(1));
    let desenha = |ui: &mut egui::Ui, v: &mut (f64, f64)| {
        intervalo_com_passo(ui, v, 0.0..=100.0, 1.0);
    };
    c.quadros(2, |ui| desenha(ui, &mut v));
    for _ in 0..5 {
        c.tecla(Key::ArrowLeft, Modifiers::NONE, |ui| desenha(ui, &mut v));
    }
    assert_eq!(v, (50.0, 50.0), "o superior para no inferior");
    c.tecla(Key::Home, Modifiers::NONE, |ui| desenha(ui, &mut v));
    assert_eq!(v, (50.0, 50.0));
    // Valores fora de ordem ou da faixa são arrumados.
    let mut estranho = (80.0, 20.0);
    c.quadro(vec![], |ui| desenha(ui, &mut estranho));
    assert_eq!(estranho, (20.0, 80.0));
}

// ---------- tokens ----------

#[test]
fn nada_pinta_magenta() {
    for tema in ["bancada-claro", "alto-contraste-escuro"] {
        let mut c = Cena::nova(tema);
        let mut s = String::from("texto");
        let mut senha = String::from("segredo");
        let mut visivel = false;
        let mut cpf = String::from("123.4");
        let mut n = 3.0;
        let mut d = Data::nova(2024, 2, 29);
        let mut h = Hora::nova(9, 30);
        let mut caminho = String::new();
        let mut t = Triestado::Indeterminado;
        let mut sel = 1usize;
        let mut lig = true;
        let mut desl = 40.0;
        let mut faixa = (20.0, 60.0);
        let mut cor = [10, 120, 240, 128];
        for q in 0..6 {
            let saida = c.quadro(vec![], |ui| {
                Campo::novo("Nome")
                    .ajuda("Ajuda")
                    .id("m1")
                    .limpavel(true)
                    .simples(ui, &mut s);
                Campo::novo("Erro")
                    .erro(Some("Algo deu errado"))
                    .id("m2")
                    .simples(ui, &mut s.clone());
                Campo::novo("Leitura")
                    .somente_leitura(true)
                    .id("m3")
                    .simples(ui, &mut s.clone());
                Campo::novo("Multi").id("m4").multilinha(ui, &mut s.clone());
                Campo::novo("Senha")
                    .id("m5")
                    .senha(ui, &mut senha, &mut visivel);
                busca(ui, &mut s.clone(), "Buscar");
                Campo::novo("CPF")
                    .id("m6")
                    .mascarado(ui, &mut cpf, "###.###.###-##");
                Campo::novo("N")
                    .id("m7")
                    .numero(ui, &mut n, Limites::novo(0.0, 9.0, 1.0, 1));
                Campo::novo("D").id("m8").data(ui, &mut d);
                Campo::novo("H").id("m9").hora(ui, &mut h);
                Campo::novo("C")
                    .id("m10")
                    .caminho(ui, &mut caminho, TipoCaminho::Pasta);
                caixa_triestado(ui, &mut t, "Triestado");
                grupo_radio(ui, &mut sel, &["A", "B"]);
                interruptor(ui, &mut lig, "Switch");
                deslizante_com_passo(ui, &mut desl, 0.0..=100.0, 1.0);
                intervalo_com_passo(ui, &mut faixa, 0.0..=100.0, 1.0);
                seletor_de_cor(ui, &mut cor);
                ui.add_enabled_ui(false, |ui| {
                    caixa_triestado(ui, &mut t.clone(), "Desabilitada");
                    interruptor(ui, &mut true, "Off");
                });
            });
            assert!(!magenta(&saida.shapes), "{tema}: magenta no quadro {q}");
        }
    }
}

#[test]
fn calendario_abre_e_nao_pinta_magenta() {
    let mut c = Cena::nova("alto-contraste-escuro");
    let mut d = Data::nova(2024, 2, 29);
    let desenha = |ui: &mut egui::Ui, d: &mut Option<Data>| {
        Campo::novo("Data")
            .id("cal")
            .hoje(Data::nova(2024, 3, 5).unwrap())
            .data(ui, d);
    };
    c.quadros(2, |ui| desenha(ui, &mut d));
    let botao = Id::new("cal").with("cal");
    c.foco(botao);
    c.quadros(2, |ui| desenha(ui, &mut d));
    c.tecla(Key::Enter, Modifiers::NONE, |ui| desenha(ui, &mut d));
    c.quadros(3, |ui| desenha(ui, &mut d));
    // Com o calendário aberto, as setas movem o dia ativo; Enter escolhe.
    c.tecla(Key::ArrowRight, Modifiers::NONE, |ui| desenha(ui, &mut d));
    c.quadros(2, |ui| desenha(ui, &mut d));
    let saida = c.quadro(vec![], |ui| desenha(ui, &mut d));
    assert!(!magenta(&saida.shapes));
    c.tecla(Key::Enter, Modifiers::NONE, |ui| desenha(ui, &mut d));
    c.quadros(2, |ui| desenha(ui, &mut d));
    assert_eq!(
        d,
        Data::nova(2024, 3, 1),
        "a seta direita sai de 29/02 para 01/03"
    );
}
