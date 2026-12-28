//! SiPDF: cria um PDF novo a partir do texto digitado, pelo PdfCraft.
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

impl Pdf {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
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
    fn gera_pdf_com_acentos() {
        assert!(
            super::gerar("Orçamento da obra")
                .unwrap()
                .starts_with(b"%PDF")
        );
    }
}
