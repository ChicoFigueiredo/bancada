//! A Galeria do Bancada: o catálogo vivo do Design System, hospedado na própria casca.
//! `cargo run -p bancada-casca --example galeria` (veja `docs/galeria.md`).
//!
//! Uma rota por família de componentes (cada uma com a demonstração ao lado das fichas), as
//! páginas transversais (cenas lado a lado, tokens, ícones, contraste, foco) e uma busca que
//! atravessa todas as fichas. Os eixos (família, esquema, Densidade, Escala, contraste, efeito
//! sólido, idioma, foco, estado e perfil) ficam na aba "Galeria" do Ribbon.

mod acoes;
mod cartao;
mod casca_e_janela;
mod dados;
mod eixos;
mod entrada;
mod feedback;
mod ficha;
mod midia;
mod navegacao;
mod padroes;
mod selecao;
mod transversais;

use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::egui::{self, RichText};
use bancada_casca::tema::Densidade;
use bancada_casca::{
    Aba, Acao, AppCasca, Casca, ConfigCasca, Elo, Grupo, GrupoNavegacao, ItemNavegacao, Local,
    PainelDock, Rota, SegmentoStatus, abrir,
};
use cartao::{Entrada, cartao, casa, duas_colunas};
use eixos::{Eixos, Vigente};
use ficha::{Estado, Ficha};

/// Uma família de componentes na galeria.
struct Familia {
    id: &'static str,
    titulo: &'static str,
    icone: &'static str,
    fichas: &'static [Ficha],
}

const FAMILIAS: [Familia; 9] = [
    Familia {
        id: "acoes",
        titulo: "Ações",
        icone: "iniciar",
        fichas: acoes::FICHAS,
    },
    Familia {
        id: "entrada",
        titulo: "Entrada",
        icone: "editar",
        fichas: entrada::FICHAS,
    },
    Familia {
        id: "selecao",
        titulo: "Seleção",
        icone: "selecao-multipla",
        fichas: selecao::FICHAS,
    },
    Familia {
        id: "navegacao",
        titulo: "Navegação",
        icone: "menu",
        fichas: navegacao::FICHAS,
    },
    Familia {
        id: "dados",
        titulo: "Dados",
        icone: "tabela",
        fichas: dados::FICHAS,
    },
    Familia {
        id: "feedback",
        titulo: "Feedback",
        icone: "notificacao",
        fichas: feedback::FICHAS,
    },
    Familia {
        id: "midia",
        titulo: "Mídia",
        icone: "imagem",
        fichas: midia::FICHAS,
    },
    Familia {
        id: "casca-e-janela",
        titulo: "Casca e janela",
        icone: "janela",
        fichas: casca_e_janela::FICHAS,
    },
    Familia {
        id: "padroes",
        titulo: "Padrões completos",
        icone: "app",
        fichas: padroes::FICHAS,
    },
];

/// As páginas transversais: rota, título e ícone.
const TRANSVERSAIS: [(&str, &str, &str); 5] = [
    ("t:cenas", "Cenas lado a lado", "tema"),
    ("t:tokens", "Inspetor de tokens", "paleta"),
    ("t:icones", "Catálogo de ícones", "estrela"),
    ("t:contraste", "Relatório de contraste", "acessibilidade"),
    ("t:foco", "Contrato de foco", "foco"),
];

fn rota_da_familia(id: &str) -> String {
    format!("familia:{id}")
}

/// As fichas de todas as famílias, na ordem do menu.
fn indice() -> Vec<Entrada> {
    FAMILIAS
        .iter()
        .flat_map(|f| {
            f.fichas.iter().map(|ficha| Entrada {
                familia_id: f.id,
                familia: f.titulo,
                ficha,
            })
        })
        .collect()
}

struct Galeria {
    acoes: acoes::Demo,
    entrada: entrada::Demo,
    selecao: selecao::Demo,
    navegacao: navegacao::Demo,
    dados: dados::Demo,
    feedback: feedback::Demo,
    midia: midia::Demo,
    casca_e_janela: casca_e_janela::Demo,
    padroes: padroes::Demo,
    transversais: transversais::Transversais,
    eixos: Eixos,
    busca: String,
}

impl Galeria {
    fn nova() -> Self {
        Self {
            acoes: acoes::Demo::default(),
            entrada: entrada::Demo::default(),
            selecao: selecao::Demo::default(),
            navegacao: navegacao::Demo::default(),
            dados: dados::Demo::default(),
            feedback: feedback::Demo::default(),
            midia: midia::Demo::default(),
            casca_e_janela: casca_e_janela::Demo::default(),
            padroes: padroes::Demo::default(),
            transversais: transversais::Transversais::default(),
            eixos: Eixos::default(),
            busca: String::new(),
        }
    }

    fn demo(&mut self, id: &str, ui: &mut egui::Ui) {
        match id {
            "acoes" => self.acoes.ui(ui),
            "entrada" => self.entrada.ui(ui),
            "selecao" => self.selecao.ui(ui),
            "navegacao" => self.navegacao.ui(ui),
            "dados" => self.dados.ui(ui),
            "feedback" => self.feedback.ui(ui),
            "midia" => self.midia.ui(ui),
            "casca-e-janela" => self.casca_e_janela.ui(ui),
            "padroes" => self.padroes.ui(ui),
            _ => {}
        }
    }

    fn pagina_da_familia(&mut self, ui: &mut egui::Ui, id: &str) {
        let Some(familia) = FAMILIAS.iter().find(|f| f.id == id) else {
            ui.label("Família desconhecida.");
            return;
        };
        let rtl = self.eixos.rtl();
        let desabilitado = self.eixos.estado == Estado::Desabilitado;
        ui.heading(familia.titulo);
        // RTL simulado: só o espelhamento dos painéis. `Layout` com direção invertida derruba o
        // `egui::Grid` (panic "Grid not yet available for right-to-left layouts"), então as
        // demonstrações continuam com o layout normal por dentro.
        let demo_ui = |this: &mut Self, ui: &mut egui::Ui| {
            ui.add_enabled_ui(!desabilitado, |ui| this.demo(id, ui));
        };
        duas_colunas(
            ui,
            0.6,
            rtl,
            |ui| demo_ui(self, ui),
            |ui| {
                for (i, f) in familia.fichas.iter().enumerate() {
                    egui::CollapsingHeader::new(f.nome)
                        .id_salt(("ficha", id, i))
                        .default_open(i == 0)
                        .show(ui, |ui| cartao(ui, f));
                }
                if familia.fichas.is_empty() {
                    ui.label("Esta família ainda não tem fichas.");
                }
            },
        );
    }

    fn pagina_de_busca(&mut self, ui: &mut egui::Ui) {
        ui.heading("Busca");
        ui.horizontal(|ui| {
            ui.label("Procurar por nome, API, token, variante ou estado:");
            ui.add(egui::TextEdit::singleline(&mut self.busca).desired_width(260.0));
            if ui.button("Limpar").clicked() {
                self.busca.clear();
            }
        });
        let achados: Vec<Entrada> = indice()
            .into_iter()
            .filter(|e| casa(&e.palheiro(), &self.busca))
            .collect();
        ui.label(format!("{} ficha(s).", achados.len()));
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for e in &achados {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(e.familia).weak());
                        if ui.link("Abrir a família").clicked() {
                            abrir(ui.ctx(), rota_da_familia(e.familia_id));
                        }
                    });
                    cartao(ui, e.ficha);
                    ui.add_space(8.0);
                }
            });
    }

    fn pagina_inicial(&self, ui: &mut egui::Ui) {
        ui.heading("Galeria do Bancada");
        ui.label(
            "O catálogo vivo do Design System: cada família de componentes ao lado das fichas, \
             mais as páginas transversais. Os eixos (família, esquema, Densidade, Escala, \
             contraste, efeito sólido, idioma, foco, estado forçado e perfil) ficam na aba \
             \"Galeria\" do Ribbon. A busca fica no alto do menu lateral.",
        );
        ui.add_space(8.0);
        let total: usize = FAMILIAS.iter().map(|f| f.fichas.len()).sum();
        ui.label(format!("{total} fichas em {} famílias.", FAMILIAS.len()));
        for f in &FAMILIAS {
            ui.horizontal(|ui| {
                if ui.link(f.titulo).clicked() {
                    abrir(ui.ctx(), rota_da_familia(f.id));
                }
                ui.label(RichText::new(format!("{} ficha(s)", f.fichas.len())).weak());
            });
        }
    }
}

impl AppCasca for Galeria {
    fn acoes(&self) -> Vec<Acao> {
        Vec::new()
    }

    fn abas(&self) -> Vec<Aba> {
        vec![
            Aba::nova("galeria", "Galeria", "G")
                .grupo(
                    Grupo::novo("g-tema", "Família e esquema", &[])
                        .com_controle("eixo-tema")
                        .icone("tema"),
                )
                .grupo(
                    Grupo::novo("g-medidas", "Densidade e escala", &[])
                        .com_controle("eixo-medidas")
                        .icone("densidade"),
                )
                .grupo(
                    Grupo::novo("g-aparencia", "Aparência e acessibilidade", &[])
                        .com_controle("eixo-aparencia")
                        .icone("acessibilidade"),
                )
                .grupo(
                    Grupo::novo("g-estado", "Estado", &[])
                        .com_controle("eixo-estado")
                        .icone("propriedades"),
                )
                .grupo(
                    Grupo::novo("g-perfil", "Perfil", &[])
                        .com_controle("eixo-perfil")
                        .icone("usuario"),
                ),
        ]
    }

    fn navegacao(&self) -> Vec<GrupoNavegacao> {
        let familias = FAMILIAS
            .iter()
            .map(|f| {
                ItemNavegacao::novo(rota_da_familia(f.id), f.titulo, f.icone)
                    .contagem(f.fichas.len() as u64)
            })
            .collect();
        let transversais = TRANSVERSAIS
            .iter()
            .map(|(rota, titulo, icone)| ItemNavegacao::novo(*rota, *titulo, icone))
            .collect();
        vec![
            GrupoNavegacao::novo(
                "Galeria",
                vec![
                    ItemNavegacao::novo("inicio", "Início", "inicio"),
                    ItemNavegacao::novo("busca", "Busca", "buscar"),
                ],
            )
            .id("galeria")
            .com_topo("busca"),
            GrupoNavegacao::novo("Famílias", familias)
                .id("familias")
                .recolhivel(),
            GrupoNavegacao::novo("Transversais", transversais)
                .id("transversais")
                .recolhivel(),
        ]
    }

    fn rota_inicial(&self) -> Rota {
        Rota::nova("inicio")
    }

    fn trilha(&self, rota: &Rota) -> Vec<Elo> {
        let r = rota.como_texto();
        let titulo = if r == "inicio" {
            "Início".to_owned()
        } else if r == "busca" {
            "Busca".to_owned()
        } else if let Some(id) = r.strip_prefix("familia:") {
            FAMILIAS
                .iter()
                .find(|f| f.id == id)
                .map_or(r.to_owned(), |f| f.titulo.to_owned())
        } else {
            TRANSVERSAIS
                .iter()
                .find(|(i, _, _)| *i == r)
                .map_or(r.to_owned(), |(_, t, _)| (*t).to_owned())
        };
        if r == "inicio" {
            vec![Elo::texto(titulo)]
        } else {
            vec![
                Elo::link("Galeria do Bancada", "inicio"),
                Elo::texto(titulo),
            ]
        }
    }

    fn desenhar_topo_do_grupo(&mut self, ui: &mut egui::Ui, id: &str) {
        if id != "busca" {
            return;
        }
        let r = ui.add(
            egui::TextEdit::singleline(&mut self.busca)
                .hint_text("Buscar componente…")
                .desired_width(f32::INFINITY),
        );
        if r.changed() && !self.busca.is_empty() {
            abrir(ui.ctx(), "busca");
        }
    }

    fn desenhar_pagina(&mut self, ui: &mut egui::Ui, rota: &Rota, _local: Local) {
        let ctx = ui.ctx().clone();
        let v = Vigente::do_contexto(&ctx);
        self.eixos.por_quadro(&ctx, &v);
        let r = rota.como_texto();
        if r == "inicio" {
            self.pagina_inicial(ui);
        } else if r == "busca" {
            self.pagina_de_busca(ui);
        } else if let Some(id) = r.strip_prefix("familia:") {
            self.pagina_da_familia(ui, id);
        } else {
            ui.heading(
                TRANSVERSAIS
                    .iter()
                    .find(|(i, _, _)| *i == r)
                    .map_or("", |(_, t, _)| *t),
            );
            match r {
                "t:cenas" => self.transversais.cenas(ui),
                "t:tokens" => self.transversais.tokens(ui),
                "t:icones" => self.transversais.icones(ui),
                "t:contraste" => self.transversais.contraste(ui),
                "t:foco" => self.transversais.foco(ui),
                _ => {}
            }
        }
        self.eixos.desenhar_foco_sempre(&ctx);
    }

    fn paineis(&self) -> Vec<PainelDock> {
        vec![PainelDock::novo("eixos", "Eixos em vigor", 0).icone("ajustes")]
    }

    fn desenhar_painel(&mut self, ui: &mut egui::Ui, id: &str) {
        if id != "eixos" {
            return;
        }
        let v = Vigente::do_contexto(ui.ctx());
        let e = EstiloDs::do_contexto(ui.ctx());
        ui.label(format!("Tema: {}", v.id));
        ui.label(format!("Densidade: {}", nome_da_densidade(v.densidade)));
        ui.label(format!("Escala: {:.0}%", v.escala * 100.0));
        ui.label(format!(
            "Elevação: {}",
            if self.eixos.sem_sombra(&e) {
                "contorno, sem sombra"
            } else {
                "sombra"
            }
        ));
        ui.label(format!(
            "Direção: {}",
            if self.eixos.rtl() {
                "RTL simulado"
            } else {
                "pt-BR"
            }
        ));
    }

    fn desenhar_controle_ribbon(&mut self, ui: &mut egui::Ui, id: &str, compacto: bool) {
        self.eixos.controle(ui, id, compacto);
    }

    fn status(&self) -> Vec<SegmentoStatus> {
        let total: usize = FAMILIAS.iter().map(|f| f.fichas.len()).sum();
        vec![SegmentoStatus::novo("fichas", format!("{total} fichas")).a_direita()]
    }

    fn ao_executar(&mut self, _ctx: &egui::Context, _id: &str) {}

    fn ao_inserir_simbolo(&mut self, ctx: &egui::Context) {
        entrada::pedir_seletor(ctx);
    }
}

/// O nome em pt-BR da Densidade (o `Debug` da enumeração não tem acento).
fn nome_da_densidade(d: Densidade) -> &'static str {
    match d {
        Densidade::Compacta => "Compacta",
        Densidade::Padrao => "Padrão",
        Densidade::Confortavel => "Confortável",
    }
}

/// `BANCADA_CENA` = `rota` ou `rota|tema` (por exemplo `familia:acoes|bruma-escuro`).
fn preparar_cena(casca: &mut Casca<Galeria>, ctx: &egui::Context, cena: &str) {
    let (rota, tema) = cena.split_once('|').unwrap_or((cena, ""));
    if !tema.is_empty() {
        casca.definir_aparencia(Some(tema), None, None);
    }
    if !rota.is_empty() {
        casca.abrir(ctx, Rota::nova(rota), Local::Centro);
    }
}

fn nova_casca() -> Casca<Galeria> {
    let mut config = ConfigCasca::padrao("Galeria do Bancada");
    config.id_app = Some("bancada-galeria".into());
    Casca::nova(Galeria::nova(), config).expect("os temas do Design System são válidos")
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use bancada_casca::captura::{OpcoesDeCaptura, executar_com_captura};
    match OpcoesDeCaptura::do_ambiente() {
        Some(opcoes) => executar_com_captura(nova_casca(), opcoes, preparar_cena)?,
        None => nova_casca().executar()?,
    }
    Ok(())
}

#[cfg(target_arch = "wasm32")]
fn main() {}

#[cfg(test)]
mod testes {
    use super::*;
    use bancada_casca::egui::{Event, Modifiers, RawInput, Rect, pos2, vec2};
    use bancada_casca::tema::CatalogoDeTemas;

    fn rotas() -> Vec<String> {
        let mut r = vec!["inicio".to_owned(), "busca".to_owned()];
        r.extend(FAMILIAS.iter().map(|f| rota_da_familia(f.id)));
        r.extend(TRANSVERSAIS.iter().map(|(rota, _, _)| (*rota).to_owned()));
        r
    }

    fn quadro(casca: &mut Casca<Galeria>, ctx: &egui::Context, tempo: f64, eventos: Vec<Event>) {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
            time: Some(tempo),
            events: eventos,
            ..Default::default()
        };
        ctx.run_ui(raw, |ui| casca.desenhar(ui))
            .drop_without_applying_deltas();
    }

    #[test]
    fn percorre_todas_as_rotas_nos_dez_temas_sem_panico() {
        let ctx = egui::Context::default();
        let mut casca = nova_casca();
        let temas: Vec<String> = CatalogoDeTemas::design_system()
            .temas()
            .iter()
            .map(|t| t.id.clone())
            .collect();
        assert_eq!(temas.len(), 10);
        let mut t = 0.0;
        for tema in &temas {
            casca.definir_aparencia(Some(tema), None, None);
            for rota in rotas() {
                casca.abrir(&ctx, Rota::nova(rota.clone()), Local::Centro);
                for _ in 0..2 {
                    t += 0.05;
                    quadro(&mut casca, &ctx, t, Vec::new());
                }
            }
        }
        assert_eq!(casca.tema().tema.id, *temas.last().expect("temas"));
    }

    #[test]
    fn eixos_e_busca_nao_quebram() {
        let ctx = egui::Context::default();
        let mut casca = nova_casca();
        casca.app.eixos.solido = true;
        casca.app.eixos.foco_sempre = true;
        casca.app.eixos.idioma = eixos::Idioma::RtlSimulado;
        casca.app.eixos.estado = Estado::Desabilitado;
        casca.app.busca = "botão".into();
        let mut t = 0.0;
        for rota in rotas() {
            casca.abrir(&ctx, Rota::nova(rota), Local::Centro);
            for _ in 0..2 {
                t += 0.05;
                quadro(
                    &mut casca,
                    &ctx,
                    t,
                    vec![Event::ModifiersChanged(Modifiers::NONE)],
                );
            }
        }
        casca.app.eixos.solido = false;
        quadro(&mut casca, &ctx, t + 0.1, Vec::new());
    }

    #[test]
    fn busca_acha_por_nome_api_token_e_estado() {
        let todas = indice();
        for e in &todas {
            assert!(casa(&e.palheiro(), e.ficha.nome), "{}", e.ficha.nome);
        }
        assert!(casa("botão primário", "BOTÃO  primário"));
        assert!(!casa("botão", "zzz"));
    }
}
