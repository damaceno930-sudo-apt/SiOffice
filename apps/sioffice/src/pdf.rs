//! SiPDF: cria um PDF novo a partir do texto digitado, pelo PdfCraft.
use std::fs;

use eframe::egui;

use crate::arquivo;

#[derive(Default)]
pub struct Pdf {
    texto: String,
    caminho: String,
    aviso: String,
}

/// Página A4 em pontos, fonte 12.
fn gerar(texto: &str) -> Result<Vec<u8>, String> {
    let doc = pdfcraft_create::from_text("Documento SiPDF", texto, (595.0, 842.0), 12.0)
        .map_err(|e| format!("Não foi possível gerar: {e}"))?;
    pdfcraft_cos::write_full(&doc, &Default::default())
        .map_err(|e| format!("Não foi possível gravar o PDF: {e}"))
}

fn abrir(bytes: &[u8]) -> Result<String, String> {
    match pdfcraft_create::source_kind("arquivo.pdf", bytes) {
        Some(pdfcraft_create::SourceKind::Pdf) => {
            Ok(format!("PDF aberto para leitura ({} bytes).", bytes.len()))
        }
        _ => Err("O arquivo não é um PDF válido.".into()),
    }
}

impl Pdf {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        if ui.button("Abrir o arquivo indicado").clicked() {
            self.aviso = match fs::read(&self.caminho)
                .map_err(|e| format!("Não foi possível ler: {e}"))
                .and_then(|bytes| abrir(&bytes))
            {
                Ok(aviso) => aviso,
                Err(e) => e,
            };
        }
        if arquivo::barra(ui, &mut self.caminho, "C:\\pasta\\nome.pdf") {
            let r = gerar(&self.texto).and_then(|b| arquivo::criar(&self.caminho, "pdf", &b));
            self.aviso = r.err().unwrap_or_else(|| "PDF criado.".into());
        }
        ui.label(&self.aviso);
        egui::ScrollArea::vertical().show(ui, |ui| {
            let folha = egui::TextEdit::multiline(&mut self.texto).margin(32);
            ui.add(folha.desired_width(640.0).desired_rows(24));
        });
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn gera_e_abre_pdf_com_acentos() {
        let bytes = super::gerar("Orçamento da obra").unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(super::abrir(&bytes).unwrap().contains("PDF aberto"));
    }
}
