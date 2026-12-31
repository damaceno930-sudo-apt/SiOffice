//! Componentes de interface do SiOffice sobre egui.
//!
//! Este crate contém somente composição visual e contratos leves de UI. Motores,
//! persistência, tradução e despacho efetivo de comandos pertencem às camadas
//! que compõem a aplicação.

use egui::{Color32, Context, FontId, Stroke, TextStyle, Ui, Visuals};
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
    let preenchimento_painel = if matches!((modulo, modo), (Modulo::Pdf, Modo::Escuro)) {
        tema.canvas
    } else {
        tema.fundo
    };
    v.panel_fill = converter(preenchimento_painel);
    v.window_fill = converter(tema.superficie);
    v.override_text_color = Some(converter(tema.texto));
    v.hyperlink_color = converter(tema.destaque);
    v.selection.bg_fill = converter(tema.destaque);
    v.selection.stroke = Stroke::new(1.0, converter(tema.texto_sobre_destaque));
    v.window_stroke = Stroke::new(1.0, converter(tema.borda));
    v.faint_bg_color = converter(tema.separador);
    v.extreme_bg_color = converter(tema.painel);
    v.text_edit_bg_color = Some(converter(tema.superficie));
    v.warn_fg_color = converter(tema.aviso);
    v.error_fg_color = converter(tema.erro);
    v.disabled_alpha = 0.55;

    let raio = egui::CornerRadius::same(tema_raio_controle(&tema));
    let borda = Stroke::new(1.0, converter(tema.borda));
    let foco = Stroke::new(si_theme::dimensoes::LARGURA_FOCO, converter(tema.foco));
    let texto = Stroke::new(1.0, converter(tema.texto));
    let hover = converter(tema.superficie_hover);
    let pressionado = converter(tema.superficie_pressionada);

    for estado in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        estado.corner_radius = raio;
        estado.bg_stroke = borda;
        estado.fg_stroke = texto;
    }
    v.widgets.inactive.bg_fill = converter(tema.superficie);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.hovered.bg_fill = hover;
    v.widgets.hovered.weak_bg_fill = hover;
    v.widgets.active.bg_stroke = foco;
    v.widgets.active.bg_fill = pressionado;
    v.widgets.active.weak_bg_fill = pressionado;
    v.widgets.open.bg_fill = pressionado;
    v.widgets.open.weak_bg_fill = pressionado;
    v.widgets.noninteractive.bg_fill = converter(tema.superficie);
    v.widgets.noninteractive.bg_stroke = borda;
    v.widgets.noninteractive.fg_stroke = texto;
    v
}

fn tema_raio_controle(_tema: &Tema) -> u8 {
    si_theme::dimensoes::RAIO_CONTROLE as u8
}

/// Monta o estilo completo do egui a partir dos tokens semânticos do tema.
///
/// O estilo governa somente o chrome e os controles do SiOffice. A área de
/// conteúdo dos motores continua sendo desenhada pelos adaptadores próprios.
pub fn estilo(modulo: Modulo, modo: Modo) -> egui::Style {
    let tema = Tema::para(modulo, modo);
    let mut estilo = egui::Style {
        visuals: visuais(modulo, modo),
        ..Default::default()
    };
    estilo.spacing.item_spacing =
        egui::vec2(si_theme::dimensoes::ESPACO_2, si_theme::dimensoes::ESPACO_2);
    estilo.spacing.window_margin = egui::Margin::same(si_theme::dimensoes::ESPACO_3 as i8);
    estilo.spacing.button_padding =
        egui::vec2(si_theme::dimensoes::ESPACO_2, si_theme::dimensoes::ESPACO_1);
    estilo.spacing.interact_size = egui::vec2(
        si_theme::dimensoes::ALTURA_RIBBON,
        si_theme::dimensoes::ALTURA_RIBBON,
    );
    estilo.text_styles.insert(
        TextStyle::Small,
        FontId::proportional(tema.tipografia.pequeno as f32),
    );
    estilo.text_styles.insert(
        TextStyle::Body,
        FontId::proportional(tema.tipografia.corpo as f32),
    );
    estilo.text_styles.insert(
        TextStyle::Button,
        FontId::proportional(tema.tipografia.rotulo as f32),
    );
    estilo.text_styles.insert(
        TextStyle::Heading,
        FontId::proportional(tema.tipografia.titulo as f32),
    );
    estilo
}

/// Aplica o tema do módulo ao contexto do egui.
pub fn aplicar_tema(ctx: &Context, modulo: Modulo, modo: Modo) {
    let tema_egui = egui::Theme::from_dark_mode(matches!(modo, Modo::Escuro));
    ctx.set_style_of(tema_egui, estilo(modulo, modo));
}

/// Identificador estável compartilhado por ribbon, menu, atalho e automação.
///
/// O texto do identificador não é exibido ao usuário e deve ser definido pelo
/// compositor da aplicação, que também é responsável por seu despacho.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CommandId(pub &'static str);

/// Estado honesto da capacidade de um recurso para a operação atual.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capacidade {
    /// A operação pode ser oferecida pela interface.
    Suportado,
    /// Existe apenas uma fatia comprovada; não habilita o botão por padrão.
    Parcial,
    /// A operação não está disponível.
    NaoSuportado,
}

impl Capacidade {
    /// Indica se o estado autoriza ativação visual por padrão.
    pub const fn permite_ativacao(self) -> bool {
        matches!(self, Self::Suportado)
    }
}

/// Um comando visual. O rótulo deve vir do catálogo de tradução do chamador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BotaoComando {
    pub id: CommandId,
    pub rotulo: &'static str,
    pub capacidade: Capacidade,
    /// Permite que o compositor aplique uma condição adicional, como seleção.
    pub habilitado: bool,
}

impl BotaoComando {
    /// Cria um botão habilitado somente para capacidade comprovadamente suportada.
    pub const fn novo(id: CommandId, rotulo: &'static str, capacidade: Capacidade) -> Self {
        Self {
            id,
            rotulo,
            capacidade,
            habilitado: true,
        }
    }

    /// Retorna se o botão pode receber ativação pelo teclado ou ponteiro.
    pub const fn pode_ativar(self) -> bool {
        self.habilitado && self.capacidade.permite_ativacao()
    }

    /// Desenha o botão e retorna seu ID somente quando ele foi ativado.
    ///
    /// `egui` mantém a navegação por teclado e o indicador de foco conforme os
    /// `Visuals` ativos; este componente não cria uma segunda armadilha de foco.
    pub fn mostrar(self, ui: &mut Ui) -> Option<CommandId> {
        ui.add_enabled(self.pode_ativar(), egui::Button::new(self.rotulo))
            .clicked()
            .then_some(self.id)
    }
}

/// Grupo de comandos de uma aba da ribbon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GrupoRibbon {
    pub rotulo: &'static str,
    pub comandos: &'static [BotaoComando],
}

/// Aba de uma ribbon. Os rótulos são fornecidos pelo catálogo de tradução.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbaRibbon {
    pub id: CommandId,
    pub rotulo: &'static str,
    pub grupos: &'static [GrupoRibbon],
}

/// Desenha abas e os grupos da aba ativa, retornando o comando ativado.
///
/// O índice é corrigido para zero quando a lista está vazia ou quando o valor
/// recebido está fora dela. A função não executa o comando: apenas o devolve
/// ao compositor, mantendo a UI desacoplada dos motores.
pub fn mostrar_ribbon(ui: &mut Ui, abas: &[AbaRibbon], aba_ativa: &mut usize) -> Option<CommandId> {
    if abas.is_empty() {
        *aba_ativa = 0;
        return None;
    }
    if *aba_ativa >= abas.len() {
        *aba_ativa = 0;
    }

    let mut comando = None;
    ui.horizontal(|ui| {
        for (indice, aba) in abas.iter().enumerate() {
            let resposta = ui.selectable_label(*aba_ativa == indice, aba.rotulo);
            if resposta.clicked() {
                *aba_ativa = indice;
            }
        }
    });
    ui.separator();

    for grupo in abas[*aba_ativa].grupos {
        ui.group(|ui| {
            ui.vertical(|ui| {
                ui.label(grupo.rotulo);
                ui.horizontal_wrapped(|ui| {
                    for botao in grupo.comandos {
                        if comando.is_none() {
                            comando = botao.mostrar(ui);
                        } else {
                            let _ = botao.mostrar(ui);
                        }
                    }
                });
            });
        });
    }
    comando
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

    #[test]
    fn estilo_aplica_escala_e_estados_do_tema() {
        let s = estilo(Modulo::Texto, Modo::Claro);
        assert_eq!(s.spacing.item_spacing, egui::vec2(8.0, 8.0));
        assert_eq!(s.spacing.button_padding, egui::vec2(8.0, 4.0));
        assert_eq!(s.spacing.interact_size, egui::vec2(40.0, 40.0));
        assert_eq!(s.text_styles[&TextStyle::Body].size, 14.0);
        assert_eq!(s.text_styles[&TextStyle::Button].size, 13.0);
        assert_eq!(
            s.visuals.widgets.hovered.bg_fill,
            Color32::from_rgb(226, 232, 240)
        );
        assert_eq!(
            s.visuals.widgets.active.bg_fill,
            Color32::from_rgb(203, 213, 225)
        );
        assert_eq!(
            s.visuals.widgets.active.bg_stroke.color,
            Color32::from_rgb(30, 64, 175)
        );
        assert_eq!(s.visuals.widgets.active.bg_stroke.width, 2.0);
        assert_eq!(s.visuals.window_stroke.width, 1.0);
    }

    #[test]
    fn estilo_escuro_preserva_estado_de_foco_e_painel() {
        let s = estilo(Modulo::Pdf, Modo::Escuro);
        assert_eq!(s.visuals.panel_fill, Color32::from_rgb(30, 36, 43));
        assert_eq!(s.visuals.faint_bg_color, Color32::from_rgb(33, 38, 45));
        assert_eq!(
            s.visuals.widgets.hovered.bg_fill,
            Color32::from_rgb(38, 45, 54)
        );
        assert_eq!(
            s.visuals.widgets.active.bg_fill,
            Color32::from_rgb(48, 56, 64)
        );
        assert_eq!(s.visuals.disabled_alpha, 0.55);
    }

    #[test]
    fn somente_suportado_pode_ser_ativado() {
        assert!(Capacidade::Suportado.permite_ativacao());
        assert!(!Capacidade::Parcial.permite_ativacao());
        assert!(!Capacidade::NaoSuportado.permite_ativacao());
    }

    #[test]
    fn condicao_do_compositor_tambem_desabilita() {
        let mut botao =
            BotaoComando::novo(CommandId("texto.negrito"), "Negrito", Capacidade::Suportado);
        assert!(botao.pode_ativar());
        botao.habilitado = false;
        assert!(!botao.pode_ativar());
    }

    #[test]
    fn id_de_comando_e_estavel() {
        assert_eq!(CommandId("arquivo.abrir"), CommandId("arquivo.abrir"));
        assert_ne!(CommandId("arquivo.abrir"), CommandId("arquivo.salvar"));
    }
}
