//! Tela inicial do SiOffice.
use eframe::egui::{self, Color32, RichText};
use si_i18n::Aba;
use si_theme::{Cor, Modo, Modulo, paleta};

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
    fn inicio(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                if let Some(modulo) = inicio::mostrar(ui) {
                    self.aberto = Some(modulo);
                }
            });
    }

    fn editor(&mut self, ui: &mut egui::Ui, modulo: Modulo) {
        let branco = cor(paleta::BRANCO);
        let modo = if modulo == Modulo::Pdf {
            Modo::Escuro
        } else {
            Modo::Claro
        };
        si_ui::aplicar_tema(ui.ctx(), modulo, modo);
        let barra = egui::Frame::new()
            .fill(cor(modulo.destaque()))
            .inner_margin(8);
        egui::Panel::top("titulo").frame(barra).show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Início").clicked() {
                    self.aberto = None;
                }
                let titulo = format!("Sem título - {}", modulo.nome());
                ui.label(RichText::new(titulo).strong().color(branco));
            });
        });
        egui::Panel::top("faixa").show(ui, |ui| {
            let (abas, comandos): (&[&str], &[&str]) = match modulo {
                Modulo::Planilhas => (
                    &[
                        Aba::Arquivo.texto(),
                        Aba::Inicio.texto(),
                        Aba::Inserir.texto(),
                        Aba::Formulas.texto(),
                        Aba::Dados.texto(),
                        Aba::Revisao.texto(),
                        Aba::Exibir.texto(),
                    ],
                    &["Colar", "Copiar", "Mesclar", "Moeda (R$)", "AutoSoma"],
                ),
                Modulo::Apresentacao => (
                    &[
                        Aba::Arquivo.texto(),
                        Aba::Inicio.texto(),
                        Aba::Inserir.texto(),
                        Aba::Design.texto(),
                        Aba::Transicoes.texto(),
                        Aba::Exibir.texto(),
                    ],
                    &["Colar", "Novo Slide", "Layout", "Organizar"],
                ),
                Modulo::Pdf => (
                    &[
                        Aba::Arquivo.texto(),
                        "Editar",
                        Aba::Exibir.texto(),
                        Aba::Objetos.texto(),
                        Aba::Comentarios.texto(),
                        Aba::Ferramentas.texto(),
                    ],
                    &["Abrir", "Salvar", "Editar Texto", "Marca-texto", "Assinar"],
                ),
                _ => (
                    &[
                        Aba::Arquivo.texto(),
                        Aba::Inicio.texto(),
                        Aba::Inserir.texto(),
                        Aba::Layout.texto(),
                        Aba::Referencias.texto(),
                        Aba::Revisao.texto(),
                        Aba::Exibir.texto(),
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
        egui::CentralPanel::default().show(ui, |ui| match modulo {
            Modulo::Planilhas => self.planilha.mostrar(ui),
            Modulo::Texto => self.texto.mostrar(ui),
            Modulo::Apresentacao => self.apresentacao.mostrar(ui),
            Modulo::Pdf => self.pdf.mostrar(ui),
            Modulo::Shell => {}
        });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        match self.aberto {
            Some(modulo) => self.editor(ui, modulo),
            None => self.inicio(ui),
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

    #[test]
    fn shell_compoe_abas_com_rotulos_do_catalogo() {
        let abas = [
            Aba::Arquivo,
            Aba::Inicio,
            Aba::Inserir,
            Aba::Layout,
            Aba::Referencias,
            Aba::Exibir,
        ];
        assert!(
            abas.iter()
                .all(|aba| !aba.chave().is_empty() && !aba.texto().is_empty())
        );
        assert_ne!(Aba::Arquivo.chave(), Aba::Arquivo.texto());
    }
}
