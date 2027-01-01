//! SiTexto: ponte inicial entre a aparência do SiOffice e os crates WordCraft.
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use eframe::egui;
use si_i18n::Comando;
#[cfg(test)]
use wordcraft_doc::{CharProps, Pos};
use wordcraft_doc::{Document, StoryRef};

#[derive(Default)]
pub struct Texto {
    conteudo: String,
    caminho: String,
    aviso: String,
    /// Modelo lido do DOCX; não é substituído pelo texto corrido da UI.
    documento: Option<Document>,
    /// Texto no momento da abertura, usado para distinguir cópia inalterada de edição.
    conteudo_original: Option<String>,
}

fn e_docx(caminho: &str) -> bool {
    Path::new(caminho)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("docx"))
}

fn abrir(caminho: &str) -> Result<Document, String> {
    if !e_docx(caminho) {
        return Err("O SiTexto aceita arquivos .docx nesta etapa.".into());
    }
    let bytes = fs::read(caminho).map_err(|e| format!("Não foi possível ler: {e}"))?;
    wordcraft_docx::read(&bytes).map_err(|e| format!("Arquivo inválido: {e}"))
}

/// Grava uma cópia nova, preservando a estrutura quando o conteúdo não foi alterado.
fn salvar(
    caminho: &str,
    documento: Option<&Document>,
    conteudo: &str,
    conteudo_original: Option<&str>,
) -> Result<(), String> {
    if !e_docx(caminho) {
        return Err("O nome precisa terminar em .docx.".into());
    }
    let modelo = match (documento, conteudo_original) {
        (Some(documento), Some(original)) if original == conteudo => documento,
        _ => &Document::from_text(conteudo),
    };
    let bytes = wordcraft_docx::write(modelo)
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

/// Operação interna mínima para futuras ações de edição; a UI ainda não a habilita.
#[cfg(test)]
fn inserir_texto(documento: &mut Document, posicao: &Pos, texto: &str) -> Result<Pos, String> {
    documento
        .insert_text(posicao, texto, &CharProps::default())
        .map_err(|e| format!("Não foi possível editar: {e}"))
}

impl Texto {
    fn carregar(&mut self, caminho: PathBuf) {
        let texto = caminho.to_string_lossy().into_owned();
        match abrir(&texto) {
            Ok(documento) => {
                self.conteudo = documento.plain_text(StoryRef::Body);
                self.conteudo_original = Some(self.conteudo.clone());
                self.documento = Some(documento);
                self.caminho = texto;
                self.aviso = "Documento aberto pelo leitor WordCraft.".into();
            }
            Err(e) => self.aviso = e,
        }
    }

    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("Arquivo:");
            let campo = egui::TextEdit::singleline(&mut self.caminho);
            ui.add(campo.desired_width(420.0).hint_text("C:\\pasta\\nome.docx"));
            if ui.button(Comando::ArquivoAbrir.texto()).clicked() {
                if let Some(caminho) = rfd::FileDialog::new()
                    .add_filter("Documento Word", &["docx"])
                    .pick_file()
                {
                    self.carregar(caminho);
                }
            }
            if ui.button(Comando::ArquivoSalvarComo.texto()).clicked() {
                let destino = rfd::FileDialog::new()
                    .add_filter("Documento Word", &["docx"])
                    .set_file_name(
                        Path::new(&self.caminho)
                            .file_name()
                            .and_then(|nome| nome.to_str())
                            .unwrap_or("Sem titulo.docx"),
                    )
                    .save_file();
                if let Some(destino) = destino {
                    self.caminho = destino.to_string_lossy().into_owned();
                    self.aviso = match salvar(
                        &self.caminho,
                        self.documento.as_ref(),
                        &self.conteudo,
                        self.conteudo_original.as_deref(),
                    ) {
                        Ok(()) => "Arquivo salvo pelo escritor DOCX do WordCraft.".into(),
                        Err(e) => e,
                    };
                }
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

    fn pasta_temporaria() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "sitexto-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    #[test]
    fn abre_documento_e_preserva_texto_e_estrutura_ao_salvar_copia() {
        let pasta = pasta_temporaria();
        fs::create_dir_all(&pasta).unwrap();
        let origem = pasta.join("origem.docx");
        let copia = pasta.join("copia.docx");
        let mut original = Document::from_text("Orçamento nº 1\nParede & forro <drywall>");
        original
            .para_mut(StoryRef::Body, &wordcraft_doc::Path::top(0))
            .unwrap()
            .runs[0]
            .props
            .bold = Some(true);
        let bytes = wordcraft_docx::write(&original).unwrap();
        fs::write(&origem, bytes).unwrap();

        let aberto = abrir(origem.to_str().unwrap()).unwrap();
        let texto = aberto.plain_text(StoryRef::Body);
        salvar(copia.to_str().unwrap(), Some(&aberto), &texto, Some(&texto)).unwrap();
        let reaberto = abrir(copia.to_str().unwrap()).unwrap();

        assert_eq!(reaberto.plain_text(StoryRef::Body), texto);
        assert_eq!(reaberto.body.len(), aberto.body.len());
        assert_eq!(
            reaberto
                .para(StoryRef::Body, &wordcraft_doc::Path::top(0))
                .unwrap()
                .runs[0]
                .props
                .bold,
            Some(true)
        );
        fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn salvar_copia_mantem_create_new() {
        let pasta = pasta_temporaria();
        fs::create_dir_all(&pasta).unwrap();
        let arquivo = pasta.join("copia.docx");
        let caminho = arquivo.to_str().unwrap();
        let texto = "Orçamento nº 1\nParede & forro <drywall>";
        salvar(caminho, None, texto, None).unwrap();
        assert!(salvar(caminho, None, "outro", None).is_err());
        assert_eq!(abrir(caminho).unwrap().plain_text(StoryRef::Body), texto);
        fs::remove_dir_all(pasta).unwrap();
    }

    #[test]
    fn edicao_interna_minima_usa_pos_e_char_props() {
        let mut documento = Document::from_text("abc");
        let fim = documento.end_of(StoryRef::Body);
        let novo_fim = inserir_texto(&mut documento, &fim, "d").unwrap();
        assert_eq!(documento.plain_text(StoryRef::Body), "abcd");
        assert_eq!(novo_fim.off, fim.off + 1);
    }
}
