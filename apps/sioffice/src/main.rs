//! Tela inicial do SiOffice.
use eframe::egui::{self, Color32, RichText};
use si_theme::{paleta, Cor, Modulo};

mod apresentacao;
mod arquivo;
mod inicio;
mod pdf;
mod planilha;
mod texto;

fn cor(c: Cor) -> Color32 {
    Color32::from_rgb(c.r, c.g, c.b)
}

const ICONE: &[u8] = include_bytes!("../assets/sioffice.png");

fn ler_icone() -> egui::IconData {
    eframe::icon_data::from_png_bytes(ICONE).expect("ícone embutido inválido")
}

#[derive(Default)]
struct App {
    aberto: Option<Modulo>,
    texto: texto::Texto,
    planilha: planilha::Planilha,
    apresentacao: apresentacao::Apresentacao,
    pdf: pdf::Pdf,
}

impl App {
    fn inicio(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ctx, |ui| {
                if let Some(modulo) = inicio::mostrar(ui) {
                    self.aberto = Some(modulo);
                }
            });
    }

    fn editor(&mut self, ctx: &egui::Context, modulo: Modulo) {
        let branco = cor(paleta::BRANCO);
        let escuro = modulo == Modulo::Pdf;
        ctx.set_visuals(if escuro {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        });
        let barra = egui::Frame::new()
            .fill(cor(modulo.destaque()))
            .inner_margin(8);
        egui::TopBottomPanel::top("titulo")
            .frame(barra)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Início").clicked() {
                        self.aberto = None;
                    }
                    let titulo = format!("Sem título - {}", modulo.nome());
                    ui.label(RichText::new(titulo).strong().color(branco));
                });
            });
        egui::TopBottomPanel::top("faixa").show(ctx, |ui| {
            let (abas, comandos): (&[&str], &[&str]) = match modulo {
                Modulo::Planilhas => (
                    &[
                        "Arquivo",
                        "Início",
                        "Inserir",
                        "Fórmulas",
                        "Dados",
                        "Revisão",
                        "Exibir",
                    ],
                    &["Colar", "Copiar", "Mesclar", "Moeda (R$)", "AutoSoma"],
                ),
                Modulo::Apresentacao => (
                    &[
                        "Arquivo",
                        "Início",
                        "Inserir",
                        "Design",
                        "Transições",
                        "Exibir",
                    ],
                    &["Colar", "Novo Slide", "Layout", "Organizar"],
                ),
                Modulo::Pdf => (
                    &[
                        "Arquivo",
                        "Editar",
                        "Exibir",
                        "Objetos",
                        "Comentários",
                        "Ferramentas",
                    ],
                    &["Abrir", "Salvar", "Editar Texto", "Marca-texto", "Assinar"],
                ),
                _ => (
                    &[
                        "Arquivo",
                        "Início",
                        "Inserir",
                        "Layout",
                        "Referências",
                        "Revisão",
                        "Exibir",
                    ],
                    &[
                        "Colar",
                        "Copiar",
                        "Negrito",
                        "Itálico",
                        "Estilos",
                        "Localizar",
                    ],
                ),
            };
            for (linha, ligado) in [(abas, true), (comandos, false)] {
                ui.horizontal_wrapped(|ui| {
                    for nome in linha {
                        ui.add_enabled(ligado, egui::Button::new(*nome).frame(false));
                        ui.add_space(8.0);
                    }
                });
                ui.separator();
            }
        });
        egui::CentralPanel::default().show(ctx, |ui| match modulo {
            Modulo::Planilhas => self.planilha.mostrar(ui),
            Modulo::Texto => self.texto.mostrar(ui),
            Modulo::Apresentacao => self.apresentacao.mostrar(ui),
            Modulo::Pdf => self.pdf.mostrar(ui),
            Modulo::Shell => {}
        });
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        match self.aberto {
            Some(modulo) => self.editor(ctx, modulo),
            None => {
                ctx.set_visuals(egui::Visuals::dark());
                self.inicio(ctx);
            }
        }
    }
}

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 720.0])
            .with_icon(ler_icone()),
        ..Default::default()
    };
    eframe::run_native(
        "SiOffice",
        opcoes,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            inicio::instalar_fontes(&cc.egui_ctx);
            Ok(Box::new(App::default()))
        }),
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn icone_da_janela_abre_e_e_quadrado() {
        let icone = ler_icone();
        assert_eq!(icone.width, icone.height);
    }
}
