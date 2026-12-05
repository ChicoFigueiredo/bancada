//! Página da galeria: "Padrões completos". Quatro cenas com dados fictícios dos apps piloto,
//! em egui estilizado com `EstiloDs` (sem cor literal). Quando os componentes novos das outras
//! famílias estiverem prontos, as cenas podem trocá-los por eles.

use crate::ficha::{Estado, Ficha};
use bancada_casca::componentes::entrada::deslizante;
use bancada_casca::componentes::estilo::EstiloDs;
use bancada_casca::egui::{self, Align, Layout, RichText};

pub const FICHAS: &[Ficha] = &[
    Ficha {
        nome: "Seu Bolso Feliz: lançamentos com ações em lote e inspetor",
        api: "padroes (cena); egui::Grid + EstiloDs",
        proposito: "Revisar muitos lançamentos de uma vez e inspecionar um deles sem sair da lista.",
        quando_usar: "Listas longas em que o trabalho é decidir item a item ou em bloco. Para um item só, vá direto ao detalhe.",
        tokens: &[
            "table-row-selected",
            "color-success-subtle",
            "color-warning-subtle",
            "color-danger-subtle",
            "color-border-visual",
        ],
        variantes: &[
            "Sem seleção",
            "Seleção parcial com barra de lote",
            "Todos selecionados",
            "Lista vazia",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Selecionado,
            Estado::Vazio,
            Estado::Aviso,
            Estado::Erro,
        ],
        teclado: "Tab entra na lista; Espaço marca a linha; Ctrl+A marca todas; a barra de lote só aceita Ações habilitadas.",
        acessibilidade: "A barra de lote anuncia a contagem; o status da linha é uma palavra, não só uma cor; valores negativos levam sinal.",
        exemplo: "ui.checkbox(&mut linha.marcada, &linha.descricao);",
    },
    Ficha {
        nome: "math-derive: notebook com revisão e prévia",
        api: "padroes (cena); egui::TextEdit + EstiloDs",
        proposito: "Ler e revisar um notebook célula a célula, com a fonte à esquerda e a prévia renderizada à direita.",
        quando_usar: "Documentos em células com revisão. Para texto corrido, use um editor de página inteira.",
        tokens: &[
            "color-surface-2",
            "color-selection-active",
            "color-success",
            "color-warning",
            "color-border-functional",
        ],
        variantes: &[
            "Célula pendente",
            "Aprovada",
            "Com comentário",
            "Erro de sintaxe na fonte",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Selecionado,
            Estado::Sucesso,
            Estado::Aviso,
            Estado::Erro,
        ],
        teclado: "Ctrl+↑ e Ctrl+↓ trocam de célula; Ctrl+Enter aprova; Tab sai do editor para os botões de revisão.",
        acessibilidade: "A prévia é texto selecionável; o estado de revisão aparece por palavra e ícone, não só por cor.",
        exemplo: "ui.add(egui::TextEdit::multiline(&mut celula.fonte).code_editor());",
    },
    Ficha {
        nome: "Piano-Tutor: sessão de estudo com transporte e progresso",
        api: "padroes (cena); egui::ProgressBar + EstiloDs",
        proposito: "Conduzir uma sessão de estudo: tocar, pausar, repetir um trecho e ver o progresso do dia.",
        quando_usar: "Sessões guiadas com tempo. Para exercícios soltos, uma lista de tarefas basta.",
        tokens: &[
            "color-action-primary-bg",
            "color-action-primary-fg",
            "color-surface-2",
            "color-success",
        ],
        variantes: &["Parado", "Tocando", "Repetindo trecho", "Sessão concluída"],
        estados: &[
            Estado::Padrao,
            Estado::Pressionado,
            Estado::Selecionado,
            Estado::Sucesso,
            Estado::Desabilitado,
        ],
        teclado: "Espaço alterna tocar e pausar; ← e → trocam de compasso; R liga a repetição.",
        acessibilidade: "Progresso tem valor numérico em texto; o botão de transporte muda de rótulo, não só de ícone.",
        exemplo: "ui.add(egui::ProgressBar::new(feitos as f32 / total as f32).text(\"3 de 5\"));",
    },
    Ficha {
        nome: "Chess-Studio: importação de PGN e configurações",
        api: "padroes (cena); egui + EstiloDs",
        proposito: "Um assistente de três passos para importar partidas, ao lado de configurações e perfil.",
        quando_usar: "Fluxos com passos e verificação antes de gravar. Para uma escolha só, use um diálogo simples.",
        tokens: &[
            "color-surface-2",
            "color-info-subtle",
            "color-warning-subtle",
            "color-action-primary-bg",
        ],
        variantes: &[
            "Passo 1: origem",
            "Passo 2: revisão",
            "Passo 3: confirmação",
            "PGN inválido",
        ],
        estados: &[
            Estado::Padrao,
            Estado::Desabilitado,
            Estado::Aviso,
            Estado::Erro,
            Estado::Sucesso,
        ],
        teclado: "Enter avança quando o passo é válido; Esc cancela o assistente; Tab percorre as opções.",
        acessibilidade: "O passo atual e o total são lidos em texto (\"Passo 2 de 3\"); o erro de PGN diz quantas partidas foram lidas.",
        exemplo: "if ui.add_enabled(valido, egui::Button::new(\"Avançar\")).clicked() { passo += 1; }",
    },
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Status {
    Pendente,
    Aprovado,
    Duvida,
}

struct Lancamento {
    data: &'static str,
    descricao: &'static str,
    categoria: &'static str,
    centavos: i64,
    status: Status,
    marcado: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Revisao {
    Pendente,
    Aprovada,
    Comentada,
}

struct Celula {
    titulo: &'static str,
    fonte: String,
    previa: &'static str,
    revisao: Revisao,
    comentario: String,
}

struct Passo {
    nome: &'static str,
    feito: bool,
}

pub struct Demo {
    cena: usize,
    lancamentos: Vec<Lancamento>,
    detalhe: usize,
    celulas: Vec<Celula>,
    celula: usize,
    tocando: bool,
    compasso: f32,
    andamento: f32,
    repetir: bool,
    passos: Vec<Passo>,
    pgn: String,
    etapa: usize,
    ignorar_duplicadas: bool,
    pasta: usize,
    jogador: String,
    elo: i32,
    som: bool,
}

impl Default for Demo {
    fn default() -> Self {
        let l = |data, descricao, categoria, centavos, status| Lancamento {
            data,
            descricao,
            categoria,
            centavos,
            status,
            marcado: false,
        };
        let c = |titulo, fonte: &str, previa| Celula {
            titulo,
            fonte: fonte.to_owned(),
            previa,
            revisao: Revisao::Pendente,
            comentario: String::new(),
        };
        let p = |nome| Passo { nome, feito: false };
        Self {
            cena: 0,
            lancamentos: vec![
                l("02/12", "Mercado Exemplo", "Alimentação", -18732, Status::Pendente),
                l("03/12", "Energia Exemplo", "Moradia", -24590, Status::Aprovado),
                l("05/12", "Salário Exemplo", "Receitas", 520000, Status::Aprovado),
                l("07/12", "Cartão Exemplo", "Cartão", -93015, Status::Duvida),
                l("09/12", "Farmácia Exemplo", "Saúde", -4290, Status::Pendente),
            ],
            detalhe: 0,
            celulas: vec![
                c("Derivada do produto", "d/dx [x^2 * sin(x)]", "2x·sin x + x²·cos x"),
                c("Regra da cadeia", "d/dx [exp(3x)]", "3·e^(3x)"),
                c("Limite", "lim x->0 sin(x)/x", "1"),
            ],
            celula: 0,
            tocando: false,
            compasso: 0.0,
            andamento: 80.0,
            repetir: false,
            passos: vec![p("Escala de Dó maior"), p("Arpejos"), p("Invenção a duas vozes"), p("Leitura à primeira vista"), p("Repertório")],
            pgn: "[Event \"Torneio Exemplo\"]\n[White \"Ana\"]\n[Black \"Bia\"]\n1. e4 e5 2. Nf3 Nc6 *\n\n[Event \"Treino\"]\n[White \"Bia\"]\n[Black \"Ana\"]\n1. d4 d5 *\n".to_owned(),
            etapa: 0,
            ignorar_duplicadas: true,
            pasta: 0,
            jogador: "Ana Exemplo".to_owned(),
            elo: 1450,
            som: true,
        }
    }
}

fn dinheiro(centavos: i64) -> String {
    let sinal = if centavos < 0 { "-" } else { "+" };
    let v = centavos.abs();
    format!("{sinal}R$ {},{:02}", v / 100, v % 100)
}

/// Um selo: texto sobre o fundo suave do tom. A palavra carrega o significado; a cor reforça.
fn selo(ui: &mut egui::Ui, e: &EstiloDs, texto: &str, fg: &str, bg: &str) {
    egui::Frame::new()
        .fill(e.cor(bg))
        .stroke(egui::Stroke::new(e.medidas.borda, e.cor(fg)))
        .corner_radius(e.raio(1))
        .inner_margin(egui::Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(
                RichText::new(texto)
                    .font(e.fonte_auxiliar())
                    .color(e.cor(fg)),
            );
        });
}

fn painel(ui: &mut egui::Ui, e: &EstiloDs, corpo: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(e.cor("color-surface-2"))
        .stroke(egui::Stroke::new(
            e.medidas.borda,
            e.cor("color-border-visual"),
        ))
        .corner_radius(e.raio(2))
        .inner_margin(egui::Margin::same(e.medidas.inset.round() as i8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            corpo(ui);
        });
}

fn titulo(ui: &mut egui::Ui, e: &EstiloDs, t: &str) {
    ui.label(RichText::new(t).font(e.fonte_titulo()).strong());
}

impl Demo {
    /// Desenha as demonstrações dos componentes da família.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            for (i, f) in FICHAS.iter().enumerate() {
                let nome = f.nome.split(':').next().unwrap_or(f.nome);
                ui.selectable_value(&mut self.cena, i, nome);
            }
        });
        ui.label(RichText::new(FICHAS[self.cena].proposito).weak());
        ui.add_space(8.0);
        let e = EstiloDs::do_contexto(ui.ctx());
        match self.cena {
            0 => self.seu_bolso_feliz(ui, &e),
            1 => self.math_derive(ui, &e),
            2 => self.piano_tutor(ui, &e),
            _ => self.chess_studio(ui, &e),
        }
    }

    fn seu_bolso_feliz(&mut self, ui: &mut egui::Ui, e: &EstiloDs) {
        let marcados = self.lancamentos.iter().filter(|l| l.marcado).count();
        painel(ui, e, |ui| {
            titulo(ui, e, "Lançamentos de dezembro");
            ui.horizontal(|ui| {
                let todos = marcados == self.lancamentos.len();
                let mut t = todos;
                if ui.checkbox(&mut t, "Marcar todos").changed() {
                    for l in &mut self.lancamentos {
                        l.marcado = t;
                    }
                }
                if marcados > 0 {
                    ui.label(RichText::new(format!("{marcados} selecionado(s)")).strong());
                    if ui.button("Aprovar").clicked() {
                        for l in self.lancamentos.iter_mut().filter(|l| l.marcado) {
                            l.status = Status::Aprovado;
                            l.marcado = false;
                        }
                    }
                    if ui.button("Marcar como dúvida").clicked() {
                        for l in self.lancamentos.iter_mut().filter(|l| l.marcado) {
                            l.status = Status::Duvida;
                        }
                    }
                    ui.add_enabled(false, egui::Button::new("Excluir"))
                        .on_disabled_hover_text("Excluir em lote chega com a lixeira (fatia 3)");
                } else {
                    ui.label(RichText::new("Marque linhas para agir em lote.").weak());
                }
            });
            ui.separator();
            egui::Grid::new("sbf-grade")
                .striped(true)
                .num_columns(6)
                .show(ui, |ui| {
                    for h in ["", "Data", "Descrição", "Categoria", "Valor", "Status"] {
                        ui.label(RichText::new(h).strong());
                    }
                    ui.end_row();
                    for (i, l) in self.lancamentos.iter_mut().enumerate() {
                        ui.checkbox(&mut l.marcado, "")
                            .on_hover_text("Marcar linha");
                        ui.label(l.data);
                        if ui
                            .selectable_label(self.detalhe == i, l.descricao)
                            .clicked()
                        {
                            self.detalhe = i;
                        }
                        ui.label(l.categoria);
                        let cor = e.cor(if l.centavos < 0 {
                            "color-text-primary"
                        } else {
                            "color-success"
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(
                                RichText::new(dinheiro(l.centavos))
                                    .font(e.fonte_mono())
                                    .color(cor),
                            );
                        });
                        match l.status {
                            Status::Pendente => {
                                selo(ui, e, "Pendente", "color-warning", "color-warning-subtle")
                            }
                            Status::Aprovado => {
                                selo(ui, e, "Aprovado", "color-success", "color-success-subtle")
                            }
                            Status::Duvida => {
                                selo(ui, e, "Dúvida", "color-danger", "color-danger-subtle")
                            }
                        }
                        ui.end_row();
                    }
                });
        });
        ui.add_space(8.0);
        if let Some(l) = self.lancamentos.get(self.detalhe) {
            painel(ui, e, |ui| {
                titulo(ui, e, "Inspetor");
                egui::Grid::new("sbf-inspetor")
                    .num_columns(2)
                    .show(ui, |ui| {
                        for (k, v) in [
                            ("Descrição", l.descricao.to_owned()),
                            ("Data", l.data.to_owned()),
                            ("Categoria", l.categoria.to_owned()),
                            ("Valor", dinheiro(l.centavos)),
                            ("Origem", "Extrato importado em 01/12".to_owned()),
                        ] {
                            ui.label(RichText::new(k).color(e.cor("color-text-secondary")));
                            ui.label(v);
                            ui.end_row();
                        }
                    });
            });
        }
    }

    fn math_derive(&mut self, ui: &mut egui::Ui, e: &EstiloDs) {
        let aprovadas = self
            .celulas
            .iter()
            .filter(|c| c.revisao == Revisao::Aprovada)
            .count();
        painel(ui, e, |ui| {
            titulo(ui, e, "Notebook: Cálculo I");
            ui.label(format!(
                "{aprovadas} de {} células aprovadas.",
                self.celulas.len()
            ));
            ui.horizontal_wrapped(|ui| {
                for (i, c) in self.celulas.iter().enumerate() {
                    ui.selectable_value(&mut self.celula, i, c.titulo);
                }
            });
        });
        ui.add_space(8.0);
        let Some(c) = self.celulas.get_mut(self.celula) else {
            return;
        };
        ui.columns(2, |col| {
            painel(&mut col[0], e, |ui| {
                ui.label(RichText::new("Fonte").strong());
                ui.add(
                    egui::TextEdit::multiline(&mut c.fonte)
                        .code_editor()
                        .desired_rows(4)
                        .desired_width(f32::INFINITY),
                );
            });
            painel(&mut col[1], e, |ui| {
                ui.label(RichText::new("Prévia").strong());
                ui.label(
                    RichText::new(format!("{} = {}", c.fonte, c.previa)).font(e.fonte_corpo()),
                );
            });
        });
        ui.add_space(8.0);
        painel(ui, e, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Revisão").strong());
                match c.revisao {
                    Revisao::Pendente => {
                        selo(ui, e, "Pendente", "color-warning", "color-warning-subtle")
                    }
                    Revisao::Aprovada => {
                        selo(ui, e, "Aprovada", "color-success", "color-success-subtle")
                    }
                    Revisao::Comentada => {
                        selo(ui, e, "Com comentário", "color-info", "color-info-subtle")
                    }
                }
            });
            ui.add(
                egui::TextEdit::singleline(&mut c.comentario)
                    .hint_text("Comentário da revisão")
                    .desired_width(f32::INFINITY),
            );
            ui.horizontal(|ui| {
                if ui.button("Aprovar").clicked() {
                    c.revisao = Revisao::Aprovada;
                }
                if ui
                    .add_enabled(!c.comentario.is_empty(), egui::Button::new("Comentar"))
                    .on_disabled_hover_text("Escreva um comentário para enviá-lo")
                    .clicked()
                {
                    c.revisao = Revisao::Comentada;
                }
                if ui.button("Reabrir").clicked() {
                    c.revisao = Revisao::Pendente;
                }
            });
        });
    }

    fn piano_tutor(&mut self, ui: &mut egui::Ui, e: &EstiloDs) {
        const COMPASSOS: f32 = 32.0;
        if self.tocando {
            let dt = ui.input(|i| i.stable_dt);
            self.compasso += dt * self.andamento / 60.0 / 4.0;
            if self.compasso >= COMPASSOS {
                self.compasso = if self.repetir { 0.0 } else { COMPASSOS };
                self.tocando = self.repetir;
            }
            ui.ctx().request_repaint();
        }
        painel(ui, e, |ui| {
            titulo(ui, e, "Invenção nº 1 em Dó maior");
            ui.add(
                egui::ProgressBar::new(self.compasso / COMPASSOS).text(format!(
                    "Compasso {:.0} de {COMPASSOS:.0}",
                    self.compasso.floor() + 1.0
                )),
            );
            ui.horizontal(|ui| {
                if ui.button("Início").clicked() {
                    self.compasso = 0.0;
                }
                if ui.button("Compasso anterior").clicked() {
                    self.compasso = (self.compasso - 1.0).max(0.0);
                }
                let rotulo = if self.tocando { "Pausar" } else { "Tocar" };
                if ui
                    .add(
                        egui::Button::new(rotulo)
                            .fill(e.cor("color-action-primary-bg"))
                            .stroke(egui::Stroke::NONE),
                    )
                    .clicked()
                {
                    self.tocando = !self.tocando;
                }
                if ui.button("Próximo compasso").clicked() {
                    self.compasso = (self.compasso + 1.0).min(COMPASSOS);
                }
                ui.checkbox(&mut self.repetir, "Repetir");
            });
            ui.horizontal(|ui| {
                ui.label("Andamento");
                let mut bpm = f64::from(self.andamento);
                deslizante(ui, &mut bpm, 40.0..=160.0);
                self.andamento = bpm as f32;
                ui.label(format!("{:.0} bpm", self.andamento));
            });
        });
        ui.add_space(8.0);
        painel(ui, e, |ui| {
            titulo(ui, e, "Estudo de hoje");
            let feitos = self.passos.iter().filter(|p| p.feito).count();
            ui.add(
                egui::ProgressBar::new(feitos as f32 / self.passos.len() as f32)
                    .text(format!("{feitos} de {}", self.passos.len())),
            );
            for p in &mut self.passos {
                ui.checkbox(&mut p.feito, p.nome);
            }
            if feitos == self.passos.len() {
                ui.label(
                    RichText::new("Sessão concluída.")
                        .color(e.cor("color-success"))
                        .strong(),
                );
            }
        });
    }

    fn chess_studio(&mut self, ui: &mut egui::Ui, e: &EstiloDs) {
        let partidas = self.pgn.matches("[Event ").count();
        let valido = partidas > 0;
        painel(ui, e, |ui| {
            titulo(ui, e, "Importar partidas (PGN)");
            ui.label(format!("Passo {} de 3", self.etapa + 1));
            match self.etapa {
                0 => {
                    ui.label("Cole o PGN ou escolha um arquivo.");
                    ui.add(
                        egui::TextEdit::multiline(&mut self.pgn)
                            .code_editor()
                            .desired_rows(6)
                            .desired_width(f32::INFINITY),
                    );
                    if !valido {
                        selo(
                            ui,
                            e,
                            "Nenhuma partida reconhecida",
                            "color-danger",
                            "color-danger-subtle",
                        );
                    }
                }
                1 => {
                    selo(
                        ui,
                        e,
                        &format!("{partidas} partida(s) reconhecida(s)"),
                        "color-info",
                        "color-info-subtle",
                    );
                    for linha in self
                        .pgn
                        .lines()
                        .filter(|l| l.starts_with("[White") || l.starts_with("[Black"))
                    {
                        ui.label(RichText::new(linha).font(e.fonte_mono()));
                    }
                }
                _ => {
                    ui.checkbox(
                        &mut self.ignorar_duplicadas,
                        "Ignorar partidas já importadas",
                    );
                    egui::ComboBox::from_label("Pasta")
                        .selected_text(["Torneios", "Treinos", "Aberturas"][self.pasta])
                        .show_ui(ui, |ui| {
                            for (i, n) in ["Torneios", "Treinos", "Aberturas"].iter().enumerate() {
                                ui.selectable_value(&mut self.pasta, i, *n);
                            }
                        });
                }
            }
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(self.etapa > 0, egui::Button::new("Voltar"))
                    .clicked()
                {
                    self.etapa -= 1;
                }
                let ultimo = self.etapa == 2;
                if ui
                    .add_enabled(
                        valido,
                        egui::Button::new(if ultimo { "Importar" } else { "Avançar" }),
                    )
                    .on_disabled_hover_text("Cole um PGN com pelo menos uma partida")
                    .clicked()
                {
                    self.etapa = if ultimo { 0 } else { self.etapa + 1 };
                }
            });
        });
        ui.add_space(8.0);
        painel(ui, e, |ui| {
            titulo(ui, e, "Perfil e configurações");
            egui::Grid::new("chess-perfil")
                .num_columns(2)
                .show(ui, |ui| {
                    ui.label("Jogador");
                    ui.text_edit_singleline(&mut self.jogador);
                    ui.end_row();
                    ui.label("Classificação");
                    ui.add(egui::DragValue::new(&mut self.elo).range(100..=3200));
                    ui.end_row();
                    ui.label("Sons");
                    ui.checkbox(&mut self.som, "Sons de lance");
                    ui.end_row();
                });
        });
    }
}
