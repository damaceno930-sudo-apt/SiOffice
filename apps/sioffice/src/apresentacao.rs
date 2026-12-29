//! SiApresentação: slides com título e tópicos, lidos e gravados em `.pptx` pelo DeckCraft.
use std::fs;
use std::sync::Arc;

use deckcraft_model::text::TextBody;
use deckcraft_model::{LayoutType, Presentation, ShapeKind, defaults};
use eframe::egui;
use si_i18n::Comando;

use crate::arquivo;

#[derive(Default)]
pub struct Apresentacao {
    slides: Vec<(String, String)>,
    modelo: Option<Presentation>,
    atual: usize,
    caminho: String,
    aviso: String,
}

fn novo_modelo() -> Result<Presentation, String> {
    Ok(defaults::blank_presentation(
        defaults::WIDE,
        Default::default(),
        false,
    ))
}

fn adicionar_slide(p: &mut Presentation, titulo: &str, corpo: &str) -> Result<(), String> {
    let layout = defaults::layout_of_kind(p, LayoutType::TitleAndContent)
        .ok_or("Layout de slide não encontrado.")?;
    let mut slide = defaults::new_slide(p, layout).ok_or("Slides demais.")?;
    for (forma, texto) in slide.shapes.iter_mut().zip([titulo, corpo]) {
        forma.text = Some(TextBody::from_text(texto));
    }
    p.slides.push(Arc::new(slide));
    Ok(())
}

fn modelo_novo(slides: &[(String, String)]) -> Result<Presentation, String> {
    let mut p = novo_modelo()?;
    for (titulo, corpo) in slides {
        adicionar_slide(&mut p, titulo, corpo)?;
    }
    Ok(p)
}

fn atualizar_textos(p: &mut Presentation, slides: &[(String, String)]) -> Result<(), String> {
    if p.slides.len() > slides.len() {
        return Err("A apresentação aberta tem mais slides do que a edição atual.".into());
    }
    for (slide, (titulo, corpo)) in p.slides.iter_mut().zip(slides) {
        let slide = Arc::make_mut(slide);
        for (forma, texto) in slide.shapes.iter_mut().zip([titulo, corpo]) {
            forma.text = Some(TextBody::from_text(texto));
        }
    }
    for (titulo, corpo) in slides.iter().skip(p.slides.len()) {
        adicionar_slide(p, titulo, corpo)?;
    }
    Ok(())
}

#[cfg(test)]
fn gerar(slides: &[(String, String)]) -> Result<Vec<u8>, String> {
    let p = modelo_novo(slides)?;
    deckcraft_pptx::export(&p).map_err(|e| format!("Não foi possível gerar: {e}"))
}

fn abrir(bytes: &[u8]) -> Result<(Presentation, Vec<(String, String)>), String> {
    let p = deckcraft_pptx::import(bytes).map_err(|e| format!("Arquivo inválido: {e}"))?;
    let slides = p
        .slides
        .iter()
        .map(|slide| {
            let textos: Vec<String> = slide
                .shapes
                .iter()
                .flat_map(|shape| match (&shape.kind, &shape.text) {
                    (ShapeKind::Table(table), _) => {
                        let linhas = table
                            .rows
                            .iter()
                            .map(|linha| {
                                linha
                                    .cells
                                    .iter()
                                    .map(|celula| celula.text.text())
                                    .collect::<Vec<_>>()
                                    .join(" | ")
                            })
                            .collect::<Vec<_>>();
                        vec![String::new(), linhas.join("\n")]
                    }
                    (_, Some(texto)) => vec![TextBody::text(texto)],
                    (_, None) => Vec::new(),
                })
                .collect();
            let mut textos = textos.into_iter();
            let titulo = textos.next().unwrap_or_default();
            let corpo = textos.collect::<Vec<_>>().join("\n");
            (titulo, corpo)
        })
        .collect();
    Ok((p, slides))
}

impl Apresentacao {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        if self.slides.is_empty() {
            self.slides.push(Default::default());
        }
        if ui
            .button(format!(
                "{} o arquivo indicado",
                Comando::ArquivoAbrir.texto()
            ))
            .clicked()
        {
            let lido = fs::read(&self.caminho)
                .map_err(|e| format!("Não foi possível ler: {e}"))
                .and_then(|bytes| abrir(&bytes));
            match lido {
                Ok((_modelo, slides)) if slides.is_empty() => {
                    self.aviso = "A apresentação não tem slides.".into()
                }
                Ok((modelo, slides)) => {
                    self.modelo = Some(modelo);
                    self.slides = slides;
                    self.atual = 0;
                    self.aviso = "Apresentação aberta.".into();
                }
                Err(e) => self.aviso = e,
            }
        }
        if arquivo::barra(ui, &mut self.caminho, "C:\\pasta\\nome.pptx") {
            let r = (|| {
                let mut modelo = self.modelo.clone().unwrap_or(modelo_novo(&self.slides)?);
                atualizar_textos(&mut modelo, &self.slides)?;
                let bytes = deckcraft_pptx::export(&modelo)
                    .map_err(|e| format!("Não foi possível gerar: {e}"))?;
                let resultado = arquivo::criar(&self.caminho, "pptx", &bytes);
                if resultado.is_ok() {
                    self.modelo = Some(modelo);
                }
                resultado
            })();
            self.aviso = r.err().unwrap_or_else(|| "Apresentação salva.".into());
        }
        ui.label(&self.aviso);
        ui.horizontal_wrapped(|ui| {
            for i in 0..self.slides.len() {
                ui.selectable_value(&mut self.atual, i, format!("Slide {}", i + 1));
            }
            if ui.button(Comando::ApresentacaoNovoSlide.texto()).clicked() {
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
        let (modelo, reabertos) = super::abrir(&bytes).unwrap();
        assert_eq!(reabertos, slides);
        assert_eq!(modelo.slides.len(), 1);
    }

    #[test]
    fn edicao_textual_reutiliza_modelo_importado() {
        let slides = [("Original".to_string(), "Corpo".to_string())];
        let bytes = super::gerar(&slides).unwrap();
        let (mut modelo, _) = super::abrir(&bytes).unwrap();
        let editado = [("Editado".to_string(), "Corpo".to_string())];
        super::atualizar_textos(&mut modelo, &editado).unwrap();
        let reaberto = super::abrir(&deckcraft_pptx::export(&modelo).unwrap())
            .unwrap()
            .1;
        assert_eq!(reaberto, editado);
    }

    #[test]
    fn reabre_tabela_do_genoffice_com_texto_das_celulas() {
        let caminho = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/agentes/fase-2-3/evidencias/p0-opcao-b/2026-12-28-genoffice/outputs/output.pptx"
        );
        let bytes = std::fs::read(caminho).expect("output PPTX GenOffice persistido");
        let (mut modelo, slides) = super::abrir(&bytes).unwrap();
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[0].0, "Relatório Sintético");
        assert!(slides[0].1.contains("Conteúdo editado pelo GenOffice"));
        assert!(slides[1].1.contains("Item"));
        assert!(slides[1].1.contains("Valor"));
        assert!(slides[1].1.contains("A | 10"));
        assert!(slides[1].1.contains("B | 5"));
        super::atualizar_textos(&mut modelo, &slides).unwrap();
        let (_reexportado, reabertos) =
            super::abrir(&deckcraft_pptx::export(&modelo).unwrap()).unwrap();
        assert!(reabertos[1].1.contains("Item"));
        assert!(reabertos[1].1.contains("B | 5"));
    }
}
