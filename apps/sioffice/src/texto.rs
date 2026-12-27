//! SiTexto: texto simples que abre e grava `.docx` pelo motor do WordCraft.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::Path;

use eframe::egui;
use wordcraft_doc::{Document, StoryRef};

#[derive(Default)]
pub struct Texto {
    conteudo: String,
    caminho: String,
    aviso: String,
}

fn e_docx(caminho: &str) -> bool {
    Path::new(caminho)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("docx"))
}

fn abrir(caminho: &str) -> Result<String, String> {
    if !e_docx(caminho) {
        return Err("Use um arquivo .docx.".into());
    }
    let bytes = fs::read(caminho).map_err(|e| format!("Não foi possível ler: {e}"))?;
    let doc = wordcraft_docx::read(&bytes).map_err(|e| format!("Arquivo inválido: {e}"))?;
    Ok(doc.plain_text(StoryRef::Body))
}

/// Grava um arquivo novo. Nunca sobrescreve, porque a formatação do original se perderia.
fn salvar(caminho: &str, conteudo: &str) -> Result<(), String> {
    if !e_docx(caminho) {
        return Err("O nome precisa terminar em .docx.".into());
    }
    let bytes = wordcraft_docx::write(&Document::from_text(conteudo))
        .map_err(|e| format!("Não foi possível gerar o arquivo: {e}"))?;
    let mut arquivo = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(caminho)
        .map_err(|e| format!("Não foi possível criar (o arquivo já existe?): {e}"))?;
    arquivo
        .write_all(&bytes)
        .and_then(|()| arquivo.sync_all())
        .map_err(|e| format!("Falha ao gravar: {e}"))
}

impl Texto {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Arquivo:");
            let campo = egui::TextEdit::singleline(&mut self.caminho);
            ui.add(campo.desired_width(420.0).hint_text("C:\\pasta\\nome.docx"));
            if ui.button("Abrir").clicked() {
                match abrir(&self.caminho) {
                    Ok(texto) => {
                        self.conteudo = texto;
                        self.aviso = "Aberto como texto simples, sem a formatação.".into();
                    }
                    Err(e) => self.aviso = e,
                }
            }
            if ui.button("Salvar como").clicked() {
                self.aviso = match salvar(&self.caminho, &self.conteudo) {
                    Ok(()) => "Arquivo salvo.".into(),
                    Err(e) => e,
                };
            }
        });
        ui.label(&self.aviso);
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                let folha = egui::TextEdit::multiline(&mut self.conteudo);
                ui.add(folha.desired_width(640.0).desired_rows(24).margin(48));
            });
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn salva_reabre_e_nao_sobrescreve() {
        let pasta = std::env::temp_dir().join(format!("sitexto-{}", std::process::id()));
        fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("ação.docx");
        let caminho = arquivo.to_str().unwrap();
        let texto = "Orçamento nº 1\nParede & forro <drywall>";
        salvar(caminho, texto).unwrap();
        assert_eq!(abrir(caminho).unwrap().trim_end(), texto);
        assert!(salvar(caminho, "outro").is_err());
        assert_eq!(abrir(caminho).unwrap().trim_end(), texto);
        fs::remove_dir_all(pasta).unwrap();
    }
}
