//! SiApresentação: slides com título e tópicos, lidos e gravados em `.pptx` pelo DeckCraft.
use std::fs;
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

fn abrir(bytes: &[u8]) -> Result<Vec<(String, String)>, String> {
    let p = deckcraft_pptx::import(bytes).map_err(|e| format!("Arquivo inválido: {e}"))?;
    let slides = p
        .slides
        .iter()
        .map(|slide| {
            let textos: Vec<String> = slide
                .shapes
                .iter()
                .filter_map(|shape| shape.text.as_ref().map(TextBody::text))
                .filter(|texto| !texto.is_empty())
                .collect();
            let mut textos = textos.into_iter();
            let titulo = textos.next().unwrap_or_default();
            let corpo = textos.collect::<Vec<_>>().join("\n");
            (titulo, corpo)
        })
        .collect();
    Ok(slides)
}

impl Apresentacao {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        if self.slides.is_empty() {
            self.slides.push(Default::default());
        }
        if ui.button("Abrir o arquivo indicado").clicked() {
            let lido = fs::read(&self.caminho)
                .map_err(|e| format!("Não foi possível ler: {e}"))
                .and_then(|bytes| abrir(&bytes));
            match lido {
                Ok(slides) if slides.is_empty() => {
                    self.aviso = "A apresentação não tem slides.".into()
                }
                Ok(slides) => {
                    self.slides = slides;
                    self.atual = 0;
                    self.aviso = "Apresentação aberta.".into();
                }
                Err(e) => self.aviso = e,
            }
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
    fn salva_e_reabre_pptx() {
        let slides = [("Obra".to_string(), "Drywall\nPiso".to_string())];
        let bytes = super::gerar(&slides).unwrap();
        assert!(bytes.starts_with(b"PK"));
        assert_eq!(super::abrir(&bytes).unwrap(), slides);
    }
}
