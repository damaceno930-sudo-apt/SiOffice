//! Componentes de interface do SiOffice sobre egui.

use egui::{Color32, Context, Visuals};
use si_theme::{Cor, Modo, Modulo, Tema};

fn converter(cor: Cor) -> Color32 {
    Color32::from_rgb(cor.r, cor.g, cor.b)
}

/// Monta os `Visuals` do egui a partir do tema do módulo.
pub fn visuais(modulo: Modulo, modo: Modo) -> Visuals {
    let tema = Tema::para(modulo, modo);
    let mut v = match modo {
        Modo::Claro => Visuals::light(),
        Modo::Escuro => Visuals::dark(),
    };
    v.panel_fill = converter(tema.fundo);
    v.window_fill = converter(tema.superficie);
    v.override_text_color = Some(converter(tema.texto));
    v.hyperlink_color = converter(tema.destaque);
    v.selection.bg_fill = converter(tema.destaque);
    v
}

/// Aplica o tema do módulo ao contexto do egui.
pub fn aplicar_tema(ctx: &Context, modulo: Modulo, modo: Modo) {
    ctx.set_visuals(visuais(modulo, modo));
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn destaque_vira_selecao() {
        let v = visuais(Modulo::Planilhas, Modo::Claro);
        assert_eq!(v.selection.bg_fill, Color32::from_rgb(4, 120, 87));
        assert_eq!(v.panel_fill, Color32::from_rgb(244, 246, 249));
    }

    #[test]
    fn pdf_escuro_usa_grafite() {
        let v = visuais(Modulo::Pdf, Modo::Escuro);
        assert_eq!(v.panel_fill, Color32::from_rgb(30, 36, 43));
    }
}
