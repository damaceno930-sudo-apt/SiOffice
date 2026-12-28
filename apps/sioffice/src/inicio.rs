//! Tela inicial, com as medidas do protótipo `sioffice_inicio_v2.html`.
use eframe::egui::{self, Align2, FontFamily, FontId, Pos2, Rect, Stroke, pos2, vec2};
use si_theme::{Cor, Modulo, inicio};

use crate::cor;

macro_rules! png {
    ($nome:literal) => {
        egui::include_image!(concat!("../assets/", $nome, ".png"))
    };
}

/// Registra as fontes do protótipo (Inter e Plus Jakarta Sans).
pub fn instalar_fontes(ctx: &egui::Context) {
    let mut fontes = egui::FontDefinitions::default();
    for (nome, dados) in [
        ("inter", &include_bytes!("../assets/fontes/inter.ttf")[..]),
        (
            "titulo",
            &include_bytes!("../assets/fontes/jakarta.ttf")[..],
        ),
    ] {
        let fonte = egui::FontData::from_static(dados).into();
        fontes.font_data.insert(nome.into(), fonte);
    }
    let padrao = fontes.families.entry(FontFamily::Proportional).or_default();
    padrao.insert(0, "inter".into());
    let mut titulo = padrao.clone();
    titulo.insert(0, "titulo".into());
    fontes
        .families
        .insert(FontFamily::Name("titulo".into()), titulo);
    ctx.set_fonts(fontes);
}

fn escrever(p: &egui::Painter, em: Pos2, texto: &str, tam: f32, c: Cor) {
    p.text(
        em,
        Align2::LEFT_CENTER,
        texto,
        FontId::proportional(tam),
        cor(c),
    );
}

fn titulo(p: &egui::Painter, em: Pos2, texto: &str, tam: f32) {
    let fonte = FontId::new(tam, FontFamily::Name("titulo".into()));
    p.text(em, Align2::LEFT_CENTER, texto, fonte, cor(inicio::BRANCO));
}

fn imagem(ui: &egui::Ui, fonte: egui::ImageSource<'_>, area: Rect) {
    egui::Image::new(fonte).paint_at(ui, area);
}

/// Desenha a tela e devolve o módulo escolhido.
pub fn mostrar(ui: &mut egui::Ui) -> Option<Modulo> {
    let tela = ui.max_rect();
    let o = tela.min;
    let p = ui.painter().clone();
    p.rect_filled(tela, 0.0, cor(inicio::FUNDO));
    let lateral = Rect::from_min_size(o, vec2(248.0, tela.height()));
    p.rect_filled(lateral, 0.0, cor(inicio::LATERAL));
    p.vline(
        lateral.right(),
        tela.y_range(),
        Stroke::new(1.0_f32, cor(inicio::LINHA)),
    );

    imagem(
        ui,
        png!("marca"),
        Rect::from_min_size(o + vec2(20.0, 22.0), vec2(34.0, 34.0)),
    );
    titulo(&p, o + vec2(65.0, 31.0), "SI Office", 16.0);
    escrever(
        &p,
        o + vec2(65.0, 49.0),
        "Sistema Integrado",
        11.5,
        inicio::APAGADO,
    );

    let rodape = tela.height() - 138.0;
    let itens = [
        ("Início", 80.0, png!("nav0")),
        ("Abrir arquivo local", 122.0, png!("nav1")),
        ("Modelos", 164.0, png!("nav2")),
        ("Agente IA", rodape, png!("nav3")),
        ("Configurações", rodape + 42.0, png!("nav4")),
        ("Sobre", rodape + 84.0, png!("nav5")),
    ];
    for (i, (nome, y, icone)) in itens.into_iter().enumerate() {
        let area = Rect::from_min_size(o + vec2(14.0, y), vec2(219.0, 38.0));
        if i == 0 {
            p.rect_filled(area, 8.0, cor(inicio::SELECAO));
        } else {
            ui.interact(area, ui.scope_id().with(nome), egui::Sense::hover())
                .on_hover_text("Ainda não implementado");
        }
        let marca =
            Rect::from_center_size(pos2(area.left() + 20.0, area.center().y), vec2(17.0, 17.0));
        imagem(ui, icone, marca);
        escrever(
            &p,
            area.left_center() + vec2(40.0, 0.0),
            nome,
            13.5,
            inicio::TEXTO,
        );
    }
    escrever(&p, o + vec2(26.0, 241.0), "Nuvens", 13.0, inicio::APAGADO);

    let mais = Rect::from_min_size(o + vec2(197.0, 229.0), vec2(24.0, 24.0));
    let borda_mais = Stroke::new(1.0_f32, cor(inicio::BORDA));
    p.rect(
        mais,
        6.0,
        cor(inicio::LINHA),
        borda_mais,
        egui::StrokeKind::Inside,
    );
    let fonte_mais = FontId::proportional(16.0);
    p.text(
        mais.center(),
        Align2::CENTER_CENTER,
        "+",
        fonte_mais,
        cor(inicio::TEXTO),
    );
    let traco = Stroke::new(1.0_f32, cor(inicio::LATERAL));
    p.hline(248.0 + o.x..=tela.right(), o.y + 36.0, traco);

    // Quatro cartões de criação.
    let x = o.x + 296.0;
    let largura = ((tela.right() - 48.0 - x - 72.0) / 4.0).max(150.0);
    let cartoes = [
        (Modulo::Texto, "Texto", png!("cartao0")),
        (Modulo::Planilhas, "Planilha", png!("cartao1")),
        (Modulo::Apresentacao, "Apresentação", png!("cartao2")),
        (Modulo::Pdf, "PDF", png!("cartao3")),
    ];
    let mut escolhido = None;
    for (i, (modulo, nome, desenho)) in cartoes.into_iter().enumerate() {
        let canto = pos2(x + i as f32 * (largura + 24.0), o.y + 72.0);
        let area = Rect::from_min_size(canto, vec2(largura, 193.0));
        let r = ui.interact(area, ui.scope_id().with(nome), egui::Sense::click());
        let fundo = if r.hovered() {
            inicio::LINHA
        } else {
            inicio::LATERAL
        };
        let borda = Stroke::new(1.0_f32, cor(inicio::BORDA));
        p.rect(area, 12.0, cor(fundo), borda, egui::StrokeKind::Inside);
        let arte =
            Rect::from_center_size(pos2(area.center().x, canto.y + 85.0), vec2(156.0, 128.0));
        imagem(ui, desenho, arte);
        let fonte = FontId::proportional(14.0);
        let base = pos2(area.center().x, canto.y + 164.0);
        p.text(base, Align2::CENTER_CENTER, nome, fonte, cor(inicio::TEXTO));
        if r.clicked() {
            escolhido = Some(modulo);
        }
    }

    titulo(&p, pos2(x, o.y + 318.0), "Arquivos recentes", 20.0);
    let direita = tela.right() - 60.0;
    escrever(
        &p,
        pos2(x + 12.0, o.y + 355.0),
        "Nome do arquivo",
        13.0,
        inicio::APAGADO,
    );
    p.text(
        pos2(direita, o.y + 355.0),
        Align2::RIGHT_CENTER,
        "Última abertura",
        FontId::proportional(13.0),
        cor(inicio::APAGADO),
    );
    let linha = Stroke::new(1.0_f32, cor(inicio::LINHA));
    p.hline(x..=direita + 12.0, o.y + 372.0, linha);
    escrever(
        &p,
        pos2(x + 12.0, o.y + 396.0),
        "Nenhum arquivo recente.",
        13.5,
        inicio::APAGADO,
    );
    escolhido
}
