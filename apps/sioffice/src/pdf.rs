//! SiPDF: cria e visualiza um PDF novo a partir do texto digitado, pelo PdfCraft.
use std::fs;
use std::sync::Arc;

use eframe::egui;
use pdfcraft_render::{PageRenderer, RenderConfig, RenderRequest, RequestKind};
use si_i18n::Comando;

use crate::arquivo;

#[derive(Default)]
pub struct Pdf {
    texto: String,
    caminho: String,
    aviso: String,
    modelo: Option<ModeloPdf>,
    pagina_atual: usize,
    total_paginas: usize,
    escala: f32,
    textura: Option<egui::TextureHandle>,
}

/// Modelo somente leitura: conserva os bytes de origem e o único motor de renderização.
///
/// O PdfCraft fixado não expõe um parser público de `pdfcraft_cos::Document` para PDFs
/// externos; portanto, os bytes são a representação preservável do documento aberto.
struct ModeloPdf {
    bytes: Arc<Vec<u8>>,
    renderizador: PageRenderer,
    total_paginas: usize,
}

/// Página A4 em pontos, fonte 12.
fn gerar(texto: &str) -> Result<Vec<u8>, String> {
    let doc = pdfcraft_create::from_text("Documento SiPDF", texto, (595.0, 842.0), 12.0)
        .map_err(|e| format!("Não foi possível gerar: {e}"))?;
    pdfcraft_cos::write_full(&doc, &Default::default())
        .map_err(|e| format!("Não foi possível gravar o PDF: {e}"))
}

fn validar(bytes: &[u8]) -> Result<(), String> {
    match pdfcraft_create::source_kind("arquivo.pdf", bytes) {
        Some(pdfcraft_create::SourceKind::Pdf) => Ok(()),
        _ => Err("O arquivo não é um PDF válido.".into()),
    }
}

fn abrir(bytes: &[u8]) -> Result<String, String> {
    validar(bytes).map(|()| format!("PDF aberto para leitura ({} bytes).", bytes.len()))
}

fn carregar_modelo(bytes: Vec<u8>) -> Result<ModeloPdf, String> {
    validar(&bytes)?;
    let bytes = Arc::new(bytes);
    let renderizador = PageRenderer::new(Arc::clone(&bytes), RenderConfig::default());
    let total_paginas = renderizador.page_count();
    if total_paginas == 0 {
        return Err("O PDF não contém páginas para visualizar.".into());
    }
    Ok(ModeloPdf {
        bytes,
        renderizador,
        total_paginas,
    })
}

fn renderizar(
    renderizador: &mut PageRenderer,
    pagina: usize,
    escala: f32,
    ctx: &egui::Context,
) -> Result<egui::TextureHandle, String> {
    let resultado = renderizador.render(RenderRequest {
        page: pagina,
        kind: RequestKind::Pixels,
        scale: escala,
        ..Default::default()
    });
    if let Some(erro) = resultado.error {
        return Err(format!("Não foi possível renderizar a página: {erro}"));
    }
    if resultado.width == 0 || resultado.height == 0 || resultado.rgba.is_empty() {
        return Err("O renderizador retornou uma página vazia.".into());
    }
    let imagem = egui::ColorImage::from_rgba_unmultiplied(
        [resultado.width as usize, resultado.height as usize],
        resultado.rgba.as_ref(),
    );
    Ok(ctx.load_texture("sipdf-pagina", imagem, egui::TextureOptions::LINEAR))
}

impl Pdf {
    fn carregar(&mut self, bytes: Vec<u8>, ctx: &egui::Context) -> Result<String, String> {
        let mut modelo = carregar_modelo(bytes)?;
        let textura = renderizar(&mut modelo.renderizador, 0, self.escala, ctx)?;
        self.total_paginas = modelo.total_paginas;
        self.modelo = Some(modelo);
        self.pagina_atual = 0;
        self.textura = Some(textura);
        Ok(format!(
            "PDF aberto para leitura ({} páginas, {} bytes preservados).",
            self.total_paginas,
            self.modelo.as_ref().map_or(0, |modelo| modelo.bytes.len())
        ))
    }

    fn renderizar_pagina(&mut self, ctx: &egui::Context) {
        let Some(modelo) = self.modelo.as_mut() else {
            return;
        };
        self.textura = match renderizar(
            &mut modelo.renderizador,
            self.pagina_atual,
            self.escala,
            ctx,
        ) {
            Ok(textura) => Some(textura),
            Err(erro) => {
                self.aviso = erro;
                None
            }
        };
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if ui
            .button(format!(
                "{} o arquivo indicado",
                Comando::ArquivoAbrir.texto()
            ))
            .clicked()
        {
            self.aviso = match fs::read(&self.caminho)
                .map_err(|e| format!("Não foi possível ler: {e}"))
                .and_then(|bytes| {
                    let aviso = abrir(&bytes)?;
                    self.carregar(bytes, &ctx)?;
                    Ok(aviso)
                }) {
                Ok(aviso) => aviso,
                Err(e) => e,
            };
        }
        if arquivo::barra(ui, &mut self.caminho, "C:\\pasta\\nome.pdf") {
            let r = gerar(&self.texto).and_then(|b| arquivo::criar(&self.caminho, "pdf", &b));
            self.aviso = r.err().unwrap_or_else(|| "PDF criado.".into());
        }
        ui.label(&self.aviso);
        if self.total_paginas > 0 {
            ui.horizontal(|ui| {
                let anterior =
                    ui.add_enabled(self.pagina_atual > 0, egui::Button::new("Página anterior"));
                if anterior.clicked() {
                    self.pagina_atual -= 1;
                    self.renderizar_pagina(&ctx);
                }
                let proxima = ui.add_enabled(
                    self.pagina_atual + 1 < self.total_paginas,
                    egui::Button::new("Próxima página"),
                );
                if proxima.clicked() {
                    self.pagina_atual += 1;
                    self.renderizar_pagina(&ctx);
                }
                ui.label(format!(
                    "Página {} de {}",
                    self.pagina_atual + 1,
                    self.total_paginas
                ));
            });
            if let Some(textura) = &self.textura {
                let disponivel = ui.available_size();
                let tamanho = textura.size_vec2();
                let fator = (disponivel.x / tamanho.x)
                    .min(disponivel.y / tamanho.y)
                    .min(1.0);
                ui.image((textura.id(), tamanho * fator.max(0.1)));
            }
        }
        egui::ScrollArea::vertical().show(ui, |ui| {
            let folha = egui::TextEdit::multiline(&mut self.texto).margin(32);
            ui.add(folha.desired_width(640.0).desired_rows(24));
        });
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Arc;

    use pdfcraft_render::{PageRenderer, RenderConfig, RenderRequest, RequestKind};

    #[test]
    fn gera_e_abre_pdf_com_acentos() {
        let bytes = super::gerar("Orçamento da obra").unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(super::abrir(&bytes).unwrap().contains("PDF aberto"));
    }

    #[test]
    fn rejeita_bytes_que_apenas_parecem_pdf() {
        let bytes = b"%PDF-1.7\nentrada truncada";
        assert!(super::validar(bytes).is_ok());
        assert!(super::carregar_modelo(bytes.to_vec()).is_err());
    }

    #[test]
    fn modelo_preserva_bytes_e_reutiliza_renderizador() {
        let bytes = super::gerar("Modelo preservado").unwrap();
        let modelo = super::carregar_modelo(bytes.clone()).unwrap();
        assert_eq!(modelo.bytes.as_slice(), bytes.as_slice());
        assert!(modelo.total_paginas > 0);
    }

    #[test]
    fn gera_e_renderiza_primeira_pagina() {
        let bytes = super::gerar("Página renderizada").unwrap();
        let mut renderizador = PageRenderer::new(Arc::new(bytes), RenderConfig::default());
        assert!(renderizador.page_count() > 0);
        let pagina = renderizador.render(RenderRequest {
            page: 0,
            kind: RequestKind::Pixels,
            scale: 1.0,
            ..Default::default()
        });
        assert!(
            pagina.error.is_none(),
            "erro de renderização: {:?}",
            pagina.error
        );
        assert!(pagina.width > 0);
        assert!(pagina.height > 0);
        assert!(!pagina.rgba.is_empty());
    }
}
