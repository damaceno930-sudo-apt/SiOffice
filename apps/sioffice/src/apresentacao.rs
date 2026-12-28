//! SiApresentação: slides com título e tópicos, gravados em `.pptx` pelo DeckCraft.
use std::sync::Arc;

use deckcraft_model::text::TextBody;
use deckcraft_model::{LayoutType, defaults};
use eframe::egui;

use crate::arquivo;

#[derive(Default)]
pub struct Apresentacao {
    slides: Vec<(String, String)>,
    atual: usize,
    caminho: String,
    aviso: String,
}

fn gerar(slides: &[(String, String)]) -> Result<Vec<u8>, String> {
    let mut p = defaults::blank_presentation(defaults::WIDE, Default::default(), false);
    let layout = defaults::layout_of_kind(&p, LayoutType::TitleAndContent)
        .ok_or("Layout de slide não encontrado.")?;
    for (titulo, corpo) in slides {
        let mut slide = defaults::new_slide(&mut p, layout).ok_or("Slides demais.")?;
        for (forma, texto) in slide.shapes.iter_mut().zip([titulo, corpo]) {
            forma.text = Some(TextBody::from_text(texto));
        }
        p.slides.push(Arc::new(slide));
    }
    deckcraft_pptx::export(&p).map_err(|e| format!("Não foi possível gerar: {e}"))
}

impl Apresentacao {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        if self.slides.is_empty() {
            self.slides.push(Default::default());
        }
        if arquivo::barra(ui, &mut self.caminho, "C:\\pasta\\nome.pptx") {
            let r = gerar(&self.slides).and_then(|b| arquivo::criar(&self.caminho, "pptx", &b));
            self.aviso = r.err().unwrap_or_else(|| "Apresentação salva.".into());
        }
        ui.label(&self.aviso);
        ui.horizontal_wrapped(|ui| {
            for i in 0..self.slides.len() {
                ui.selectable_value(&mut self.atual, i, format!("Slide {}", i + 1));
            }
            if ui.button("Novo slide").clicked() {
                self.slides.push(Default::default());
                self.atual = self.slides.len() - 1;
            }
        });
        let (titulo, corpo) = &mut self.slides[self.atual];
        let campo = egui::TextEdit::singleline(titulo).hint_text("Título do slide");
        ui.add(campo.desired_width(760.0).font(egui::TextStyle::Heading));
        let campo = egui::TextEdit::multiline(corpo).hint_text("Um tópico por linha");
        ui.add(campo.desired_width(760.0).desired_rows(16));
    }
}

#[cfg(test)]
mod testes {
    #[test]
    fn gera_pptx() {
        let slides = [("Obra".to_string(), "Drywall\nPiso".to_string())];
        assert!(super::gerar(&slides).unwrap().starts_with(b"PK"));
    }
}
