//! Os eixos da galeria: o que o usuário varia na aba "Galeria" do Ribbon. Tema, Densidade e
//! Escala vivem na casca (a galeria só PEDE a troca, `pedidos::pedir`) e são lidos de volta do
//! `Context`; os demais (efeito sólido, idioma, foco sempre visível, estado forçado, perfil)
//! são da própria galeria.

use crate::ficha::Estado;
use bancada_casca::bancada_design::{Esquema, id_do_tema};
use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::egui::{self, Align, Layout};
use bancada_casca::tema::Base;
use bancada_casca::{Densidade, Pedido, TemaAtivo, pedir};

/// As cinco famílias do Design System: id e nome.
pub const FAMILIAS: [(&str, &str); 5] = [
    ("bancada", "Bancada"),
    ("bruma", "Bruma"),
    ("oficina", "Oficina"),
    ("estudio", "Estúdio"),
    ("alto-contraste", "Alto contraste"),
];

/// A família que responde ao eixo de contraste AAA.
pub const FAMILIA_AAA: &str = "alto-contraste";

/// Um perfil: o conjunto de preferências que um dos apps piloto usaria. Sugestão da galeria,
/// não a configuração real dos apps.
pub struct Perfil {
    pub nome: &'static str,
    pub nota: &'static str,
    pub tema: &'static str,
    pub densidade: Densidade,
    pub escala: f32,
}

/// Os quatro apps piloto.
pub const PERFIS: [Perfil; 4] = [
    Perfil {
        nome: "Seu Bolso Feliz",
        nota: "Finanças: tabelas densas, claro, Densidade padrão.",
        tema: "bancada-claro",
        densidade: Densidade::Padrao,
        escala: 1.0,
    },
    Perfil {
        nome: "math-derive",
        nota: "Leitura longa de notebooks: Estúdio escuro, confortável, Escala 110%.",
        tema: "estudio-escuro",
        densidade: Densidade::Confortavel,
        escala: 1.1,
    },
    Perfil {
        nome: "Piano-Tutor",
        nota: "Estudo ao instrumento, longe da tela: Bruma, confortável, Escala 115%.",
        tema: "bruma-claro",
        densidade: Densidade::Confortavel,
        escala: 1.15,
    },
    Perfil {
        nome: "Chess-Studio",
        nota: "Painéis e listas de lances: Oficina escuro, Densidade compacta.",
        tema: "oficina-escuro",
        densidade: Densidade::Compacta,
        escala: 1.0,
    },
];

const ESCALAS: [f32; 6] = [0.85, 1.0, 1.1, 1.25, 1.5, 2.0];

/// Os estados que a galeria sabe forçar e os que só descreve.
pub fn nome_do_estado(e: Estado) -> &'static str {
    match e {
        Estado::Padrao => "Padrão",
        Estado::Hover => "Hover",
        Estado::Pressionado => "Pressionado",
        Estado::FocoVisivel => "Foco visível",
        Estado::Selecionado => "Selecionado",
        Estado::Desabilitado => "Desabilitado",
        Estado::SomenteLeitura => "Somente leitura",
        Estado::Carregando => "Carregando",
        Estado::Vazio => "Vazio",
        Estado::Sucesso => "Sucesso",
        Estado::Aviso => "Aviso",
        Estado::Erro => "Erro",
    }
}

/// O Tema, a Densidade e a Escala em vigor, lidos do `Context` (a casca é a fonte da verdade).
#[derive(Debug, Clone, PartialEq)]
pub struct Vigente {
    pub id: String,
    pub familia: String,
    pub esquema: Esquema,
    pub densidade: Densidade,
    pub escala: f32,
}

impl Vigente {
    /// Lê do `Context`; antes do primeiro quadro, o tema padrão.
    pub fn do_contexto(ctx: &egui::Context) -> Self {
        match TemaAtivo::do_contexto(ctx) {
            Some(t) => Self {
                id: t.tema.id.clone(),
                familia: t.tema.familia.clone(),
                esquema: if t.tema.base == Base::Clara {
                    Esquema::Claro
                } else {
                    Esquema::Escuro
                },
                densidade: t.densidade,
                escala: t.escala,
            },
            None => Self {
                id: "bancada-claro".into(),
                familia: "bancada".into(),
                esquema: Esquema::Claro,
                densidade: Densidade::Padrao,
                escala: 1.0,
            },
        }
    }
}

/// Quanto o idioma altera a direção do layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Idioma {
    /// Português do Brasil, da esquerda para a direita.
    #[default]
    PtBr,
    /// Direção invertida simulada (ver `docs/galeria.md` sobre o limite do egui).
    RtlSimulado,
}

/// O estado dos eixos que são da galeria.
pub struct Eixos {
    /// "Efeito sólido": sem sombra nem translucidez no cromo da galeria.
    pub solido: bool,
    pub idioma: Idioma,
    /// Modo de acessibilidade: o anel de foco é desenhado sempre que há um widget focado.
    pub foco_sempre: bool,
    /// Estado forçado (só `Padrao` e `Desabilitado` são impostos; os outros ficam nas fichas).
    pub estado: Estado,
    pub perfil: Option<usize>,
    solido_aplicado: bool,
    /// A última família que não é a de alto contraste (a que o contraste AA devolve).
    familia_aa: String,
}

impl Default for Eixos {
    fn default() -> Self {
        Self {
            solido: false,
            idioma: Idioma::PtBr,
            foco_sempre: false,
            estado: Estado::Padrao,
            perfil: None,
            solido_aplicado: false,
            familia_aa: "bancada".into(),
        }
    }
}

impl Eixos {
    /// O layout está espelhado?
    pub fn rtl(&self) -> bool {
        self.idioma == Idioma::RtlSimulado
    }

    /// Sem sombra: o eixo ligado, ou a família que decide por contorno.
    pub fn sem_sombra(&self, e: &EstiloDs) -> bool {
        self.solido || !e.elevacao()
    }

    /// Chamado uma vez por quadro: lembra a família AA e impõe o efeito sólido ao egui (sombras
    /// de janela e popup). Ao desligar, pede o Tema de novo para a casca reaplicar o estilo.
    pub fn por_quadro(&mut self, ctx: &egui::Context, v: &Vigente) {
        if v.familia != FAMILIA_AAA {
            self.familia_aa.clone_from(&v.familia);
        }
        if self.solido {
            ctx.all_styles_mut(|s| {
                s.visuals.popup_shadow = egui::Shadow::NONE;
                s.visuals.window_shadow = egui::Shadow::NONE;
            });
        } else if self.solido_aplicado {
            pedir(ctx, Pedido::Tema(v.id.clone()));
        }
        self.solido_aplicado = self.solido;
    }

    /// Desenha o anel de foco em volta do widget focado (modo de acessibilidade).
    pub fn desenhar_foco_sempre(&self, ctx: &egui::Context) {
        if !self.foco_sempre {
            return;
        }
        let Some(id) = ctx.memory(|m| m.focused()) else {
            return;
        };
        let Some(r) = ctx.read_response(id) else {
            return;
        };
        let e = EstiloDs::do_contexto(ctx);
        let camada = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("galeria-foco"));
        ctx.layer_painter(camada).rect_stroke(
            r.rect
                .expand(e.medidas.afastamento_foco + e.medidas.largura_foco / 2.0),
            e.raio(2),
            e.anel_de_foco(),
            egui::StrokeKind::Middle,
        );
    }

    /// Desenha o controle do Ribbon de id `id`. `compacto`: modo simples (uma linha só).
    pub fn controle(&mut self, ui: &mut egui::Ui, id: &str, compacto: bool) {
        let v = Vigente::do_contexto(ui.ctx());
        let disposicao = if compacto {
            Layout::left_to_right(Align::Center)
        } else {
            Layout::top_down(Align::Min)
        };
        ui.with_layout(disposicao, |ui| match id {
            "eixo-tema" => self.eixo_tema(ui, &v, compacto),
            "eixo-medidas" => eixo_medidas(ui, &v, compacto),
            "eixo-aparencia" => self.eixo_aparencia(ui, &v),
            "eixo-estado" => self.eixo_estado(ui),
            "eixo-perfil" => self.eixo_perfil(ui),
            _ => {}
        });
    }

    fn eixo_tema(&mut self, ui: &mut egui::Ui, v: &Vigente, compacto: bool) {
        let mut familia = v.familia.clone();
        let mut esquema = v.esquema;
        let mut aaa = v.familia == FAMILIA_AAA;
        let nome = FAMILIAS
            .iter()
            .find(|(i, _)| *i == v.familia)
            .map_or("", |(_, n)| *n);
        let linha_1 = |ui: &mut egui::Ui, familia: &mut String, esquema: &mut Esquema| {
            egui::ComboBox::from_id_salt("eixo-familia")
                .selected_text(nome)
                .show_ui(ui, |ui| {
                    for (i, n) in FAMILIAS {
                        ui.selectable_value(familia, i.to_owned(), n);
                    }
                });
            ui.selectable_value(esquema, Esquema::Claro, "Claro");
            ui.selectable_value(esquema, Esquema::Escuro, "Escuro");
        };
        let linha_2 = |ui: &mut egui::Ui, aaa: &mut bool| {
            ui.label("Contraste");
            ui.selectable_value(aaa, false, "AA");
            ui.selectable_value(aaa, true, "AAA")
                .on_hover_text("AAA = a família Alto contraste (texto 7:1)");
        };
        if compacto {
            linha_1(ui, &mut familia, &mut esquema);
            linha_2(ui, &mut aaa);
        } else {
            ui.horizontal(|ui| linha_1(ui, &mut familia, &mut esquema));
            ui.horizontal(|ui| linha_2(ui, &mut aaa));
        }
        if aaa != (v.familia == FAMILIA_AAA) {
            familia = if aaa {
                FAMILIA_AAA.to_owned()
            } else {
                self.familia_aa.clone()
            };
        }
        if familia != v.familia || esquema != v.esquema {
            self.perfil = None;
            pedir(ui.ctx(), Pedido::Tema(id_do_tema(&familia, esquema)));
        }
    }

    fn eixo_aparencia(&mut self, ui: &mut egui::Ui, v: &Vigente) {
        let _ = v;
        ui.checkbox(&mut self.solido, "Efeito sólido")
            .on_hover_text("Sem sombra nem translucidez: ver docs/galeria.md");
        let mut rtl = self.rtl();
        ui.horizontal(|ui| {
            ui.label("Idioma");
            ui.selectable_value(&mut rtl, false, "pt-BR");
            ui.selectable_value(&mut rtl, true, "RTL simulado");
        });
        self.idioma = if rtl {
            Idioma::RtlSimulado
        } else {
            Idioma::PtBr
        };
        ui.checkbox(&mut self.foco_sempre, "Foco sempre visível");
    }

    fn eixo_estado(&mut self, ui: &mut egui::Ui) {
        ui.label("Estado forçado");
        egui::ComboBox::from_id_salt("eixo-estado")
            .selected_text(nome_do_estado(self.estado))
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut self.estado, Estado::Padrao, "Padrão");
                ui.selectable_value(&mut self.estado, Estado::Desabilitado, "Desabilitado");
            })
            .response
            .on_hover_text("Os demais estados aparecem nas demonstrações de cada ficha");
    }

    fn eixo_perfil(&mut self, ui: &mut egui::Ui) {
        let atual = self.perfil.map_or("Nenhum", |i| PERFIS[i].nome);
        egui::ComboBox::from_id_salt("eixo-perfil")
            .selected_text(atual)
            .show_ui(ui, |ui| {
                let mut escolhido = None;
                for (i, p) in PERFIS.iter().enumerate() {
                    if ui
                        .selectable_label(self.perfil == Some(i), p.nome)
                        .on_hover_text(p.nota)
                        .clicked()
                    {
                        escolhido = Some(i);
                    }
                }
                if let Some(i) = escolhido {
                    self.perfil = Some(i);
                    let p = &PERFIS[i];
                    pedir(ui.ctx(), Pedido::Tema(p.tema.to_owned()));
                    pedir(ui.ctx(), Pedido::Densidade(p.densidade));
                    pedir(ui.ctx(), Pedido::Escala(p.escala));
                }
            });
    }
}

fn eixo_medidas(ui: &mut egui::Ui, v: &Vigente, compacto: bool) {
    let nomes = [
        (Densidade::Compacta, "Compacta"),
        (Densidade::Padrao, "Padrão"),
        (Densidade::Confortavel, "Confortável"),
    ];
    let mut densidade = v.densidade;
    let mut escala = v.escala;
    let linha_1 = |ui: &mut egui::Ui, d: &mut Densidade| {
        for (valor, nome) in nomes {
            ui.selectable_value(d, valor, nome);
        }
    };
    let linha_2 = |ui: &mut egui::Ui, e: &mut f32| {
        ui.label("Escala");
        egui::ComboBox::from_id_salt("eixo-escala")
            .selected_text(format!("{:.0}%", *e * 100.0))
            .show_ui(ui, |ui| {
                for s in ESCALAS {
                    ui.selectable_value(e, s, format!("{:.0}%", s * 100.0));
                }
            });
    };
    if compacto {
        linha_1(ui, &mut densidade);
        linha_2(ui, &mut escala);
    } else {
        ui.horizontal(|ui| linha_1(ui, &mut densidade));
        ui.horizontal(|ui| linha_2(ui, &mut escala));
    }
    if densidade != v.densidade {
        pedir(ui.ctx(), Pedido::Densidade(densidade));
    }
    if (escala - v.escala).abs() > 1e-3 {
        pedir(ui.ctx(), Pedido::Escala(escala));
    }
}
