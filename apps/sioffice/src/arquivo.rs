//! Gravação segura, comum aos quatro editores.
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use eframe::egui;
use si_i18n::Comando;

/// Grava um arquivo novo com a extensão pedida. Nunca sobrescreve.
pub fn criar(caminho: &str, extensao: &str, bytes: &[u8]) -> Result<(), String> {
    let ok = Path::new(caminho)
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(extensao));
    if !ok {
        return Err(format!("O nome precisa terminar em .{extensao}."));
    }
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(caminho)
        .and_then(|mut a| a.write_all(bytes).and_then(|()| a.sync_all()))
        .map_err(|e| format!("Não foi possível salvar (o arquivo já existe?): {e}"))
}

/// Campo do caminho e botão de salvar. Devolve `true` no clique.
pub fn barra(ui: &mut egui::Ui, caminho: &mut String, exemplo: &str) -> bool {
    ui.horizontal(|ui| {
        ui.label("Arquivo:");
        let campo = egui::TextEdit::singleline(caminho).desired_width(420.0);
        ui.add(campo.hint_text(exemplo));
        ui.button(Comando::ArquivoSalvarComo.texto()).clicked()
    })
    .inner
}
