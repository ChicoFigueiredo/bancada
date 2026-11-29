//! Folha de contato do conjunto-base de ícones: todos os nomes em 16 e 32 px, nos temas claro e
//! escuro. `cargo run -p bancada-casca --example icones`.
//!
//! Para conferência visual: `BANCADA_CAPTURA=/caminho/folha.ppm` grava a captura e fecha;
//! `BANCADA_TEMA=escuro` escolhe o tema (padrão: claro).

use bancada_casca::icones::nomes_base;
use bancada_casca::{FamiliaDeIcones, eframe, egui};
use egui::{Color32, FontId, RichText};

struct Folha {
    icones: FamiliaDeIcones,
    escuro: bool,
    captura: Option<String>,
    quadros: u32,
}

impl eframe::App for Folha {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        if self.quadros == 0 {
            for ins in self.icones.insercoes() {
                ctx.add_font(ins);
            }
            ctx.set_visuals(if self.escuro {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
        }
        let pronta = self.icones.pronta(&ctx);
        let (fundo, tinta, suave) = if self.escuro {
            (
                Color32::from_rgb(0x1e, 0x20, 0x24),
                Color32::from_rgb(0xe6, 0xe8, 0xec),
                Color32::from_rgb(0x8a, 0x90, 0x9a),
            )
        } else {
            (
                Color32::from_rgb(0xfa, 0xfa, 0xf8),
                Color32::from_rgb(0x22, 0x25, 0x2b),
                Color32::from_rgb(0x70, 0x76, 0x80),
            )
        };
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(fundo).inner_margin(12.0))
            .show(ui, |ui| {
                if !pronta {
                    return;
                }
                let nomes = nomes_base();
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    for nome in &nomes {
                        let Some((g, fam)) = self.icones.glifo_e_familia(nome) else {
                            continue;
                        };
                        ui.allocate_ui(egui::vec2(104.0, 78.0), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.horizontal(|ui| {
                                    ui.add_space(24.0);
                                    ui.label(
                                        RichText::new(g)
                                            .font(FontId::new(32.0, fam.clone()))
                                            .color(tinta),
                                    );
                                    ui.add_space(8.0);
                                    ui.label(
                                        RichText::new(g).font(FontId::new(16.0, fam)).color(tinta),
                                    );
                                });
                                ui.label(RichText::new(*nome).size(11.0).color(suave));
                            });
                        });
                    }
                });
            });
        self.quadros += 1;
        let Some(caminho) = self.captura.clone() else {
            return;
        };
        if self.quadros == 12 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let imagem = ctx.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Screenshot { image, .. } => Some(image.clone()),
                _ => None,
            })
        });
        if let Some(img) = imagem {
            let mut ppm = format!("P6\n{} {}\n255\n", img.size[0], img.size[1]).into_bytes();
            for p in &img.pixels {
                ppm.extend_from_slice(&[p.r(), p.g(), p.b()]);
            }
            if let Err(erro) = std::fs::write(caminho, ppm) {
                eprintln!("não gravei a captura: {erro}");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        ctx.request_repaint();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 900.0]),
        ..Default::default()
    };
    let escuro = std::env::var("BANCADA_TEMA").is_ok_and(|t| t == "escuro");
    let captura = std::env::var("BANCADA_CAPTURA").ok();
    eframe::run_native(
        "Ícones-base da bancada",
        opcoes,
        Box::new(move |_cc| {
            Ok(Box::new(Folha {
                icones: FamiliaDeIcones::base(),
                escuro,
                captura,
                quadros: 0,
            }))
        }),
    )?;
    Ok(())
}
