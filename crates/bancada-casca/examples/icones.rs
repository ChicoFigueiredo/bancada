//! Folha de contato do catálogo de ícones: cada nome em 32 px nos quatro traços (r15, r175, q15,
//! q2) lado a lado, e em 16 px no traço 1,5 redondo, nos temas claro e escuro. `cargo run -p bancada-casca --example icones`.
//!
//! Para conferência visual: `BANCADA_CAPTURA=/caminho/folha.ppm` grava a captura e fecha;
//! `BANCADA_TEMA=escuro` escolhe o tema (padrão: claro).

use bancada_casca::icones::nomes_base;
use bancada_casca::{FamiliaDeIcones, eframe, egui};
use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{Color32, FontData, FontFamily, FontId, RichText};

/// Os quatro traços: (família do egui só deste exemplo, rótulo, fonte).
const TRACOS: [(&str, &str, &[u8]); 4] = [
    (
        "traco-r15",
        "1,5 redondo",
        include_bytes!("../assets/icones/bancada-icones-r15.ttf"),
    ),
    (
        "traco-r175",
        "1,75 redondo",
        include_bytes!("../assets/icones/bancada-icones-r175.ttf"),
    ),
    (
        "traco-q15",
        "1,5 reto",
        include_bytes!("../assets/icones/bancada-icones-q15.ttf"),
    ),
    (
        "traco-q2",
        "2 reto",
        include_bytes!("../assets/icones/bancada-icones-q2.ttf"),
    ),
];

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
            for (nome, _, bytes) in TRACOS {
                ctx.add_font(FontInsert::new(
                    nome,
                    FontData::from_static(bytes),
                    vec![InsertFontFamily {
                        family: FontFamily::Name(nome.into()),
                        priority: FontPriority::Highest,
                    }],
                ));
            }
            ctx.set_visuals(if self.escuro {
                egui::Visuals::dark()
            } else {
                egui::Visuals::light()
            });
        }
        let pronta = self.icones.pronta(&ctx)
            && ctx.fonts(|f| {
                TRACOS.iter().all(|(n, _, _)| {
                    f.definitions()
                        .families
                        .contains_key(&FontFamily::Name((*n).into()))
                })
            });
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
                        let Some((g, _)) = self.icones.glifo_e_familia(nome) else {
                            continue;
                        };
                        ui.allocate_ui(egui::vec2(228.0, 78.0), |ui| {
                            ui.vertical_centered(|ui| {
                                ui.horizontal(|ui| {
                                    for (fam, rotulo, _) in TRACOS {
                                        let f = FontFamily::Name(fam.into());
                                        ui.label(
                                            RichText::new(g)
                                                .font(FontId::new(32.0, f))
                                                .color(tinta),
                                        )
                                        .on_hover_text(rotulo);
                                    }
                                    ui.add_space(4.0);
                                    let f16 = FontFamily::Name(TRACOS[0].0.into());
                                    ui.label(
                                        RichText::new(g).font(FontId::new(16.0, f16)).color(tinta),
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
