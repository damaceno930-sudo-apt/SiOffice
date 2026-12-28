//! Tema do SiOffice: paleta oficial (guia v3), módulos, modos claro/escuro
//! e cálculo de contraste WCAG 2.1. Sem dependências externas.

/// Cor sRGB de 8 bits por canal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cor {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Cor {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Texto no formato `#RRGGBB`, em maiúsculas.
    pub fn hex(&self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }

    /// Lê `#RRGGBB` ou `RRGGBB`. Retorna `None` se o formato for inválido.
    pub fn de_hex(texto: &str) -> Option<Self> {
        let t = texto.strip_prefix('#').unwrap_or(texto);
        if t.len() != 6 || !t.is_ascii() {
            return None;
        }
        let canal = |i: usize| u8::from_str_radix(&t[i..i + 2], 16).ok();
        Some(Self::rgb(canal(0)?, canal(2)?, canal(4)?))
    }

    /// Luminância relativa, conforme WCAG 2.1.
    pub fn luminancia(&self) -> f64 {
        fn linear(canal: u8) -> f64 {
            let c = f64::from(canal) / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * linear(self.r) + 0.7152 * linear(self.g) + 0.0722 * linear(self.b)
    }
}

/// Paleta oficial (guia de cores v3, 27/12/2026).
pub mod paleta {
    use super::Cor;

    pub const BRANCO: Cor = Cor::rgb(255, 255, 255);
    pub const AZUL_CORPORATIVO: Cor = Cor::rgb(30, 58, 95); // #1E3A5F
    pub const AZUL_SITEXTO: Cor = Cor::rgb(30, 64, 175); // #1E40AF
    pub const VERDE_SIPLANILHAS: Cor = Cor::rgb(4, 120, 87); // #047857
    pub const TERRACOTA_SIAPRESENTACAO: Cor = Cor::rgb(194, 65, 12); // #C2410C
    pub const VINHO_SIPDF: Cor = Cor::rgb(153, 27, 27); // #991B1B
    pub const NEUTRO_INTERFACE: Cor = Cor::rgb(244, 246, 249); // #F4F6F9
    pub const GRAFITE_TECNICO: Cor = Cor::rgb(30, 36, 43); // #1E242B
}

/// Razão de contraste entre duas cores (de 1,0 a 21,0).
pub fn contraste(a: Cor, b: Cor) -> f64 {
    let (la, lb) = (a.luminancia(), b.luminancia());
    let (claro, escuro) = if la >= lb { (la, lb) } else { (lb, la) };
    (claro + 0.05) / (escuro + 0.05)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NivelWcag {
    Reprovado,
    AA,
    AAA,
}

/// Nível WCAG 2.1 para texto normal (AA a partir de 4,5; AAA a partir de 7,0).
pub fn nivel_texto_normal(razao: f64) -> NivelWcag {
    if razao >= 7.0 {
        NivelWcag::AAA
    } else if razao >= 4.5 {
        NivelWcag::AA
    } else {
        NivelWcag::Reprovado
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modulo {
    Shell,
    Texto,
    Planilhas,
    Apresentacao,
    Pdf,
}

impl Modulo {
    pub const TODOS: [Modulo; 5] = [
        Modulo::Shell,
        Modulo::Texto,
        Modulo::Planilhas,
        Modulo::Apresentacao,
        Modulo::Pdf,
    ];

    pub fn nome(&self) -> &'static str {
        match self {
            Modulo::Shell => "SiOffice",
            Modulo::Texto => "SiTexto",
            Modulo::Planilhas => "SiPlanilhas",
            Modulo::Apresentacao => "SiApresentação",
            Modulo::Pdf => "SiPDF",
        }
    }

    /// Cor de destaque do módulo.
    pub fn destaque(&self) -> Cor {
        match self {
            Modulo::Shell => paleta::AZUL_CORPORATIVO,
            Modulo::Texto => paleta::AZUL_SITEXTO,
            Modulo::Planilhas => paleta::VERDE_SIPLANILHAS,
            Modulo::Apresentacao => paleta::TERRACOTA_SIAPRESENTACAO,
            Modulo::Pdf => paleta::VINHO_SIPDF,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modo {
    Claro,
    Escuro,
}

impl Modo {
    /// Modo padrão do módulo: o SiPDF usa o tema escuro (grafite técnico).
    pub fn padrao(modulo: Modulo) -> Self {
        match modulo {
            Modulo::Pdf => Modo::Escuro,
            _ => Modo::Claro,
        }
    }
}

/// Conjunto de cores semânticas de uma tela.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tema {
    pub fundo: Cor,
    pub superficie: Cor,
    pub texto: Cor,
    pub destaque: Cor,
    pub texto_sobre_destaque: Cor,
}

impl Tema {
    pub fn para(modulo: Modulo, modo: Modo) -> Self {
        let destaque = modulo.destaque();
        match modo {
            Modo::Claro => Self {
                fundo: paleta::NEUTRO_INTERFACE,
                superficie: paleta::BRANCO,
                texto: paleta::GRAFITE_TECNICO,
                destaque,
                texto_sobre_destaque: paleta::BRANCO,
            },
            Modo::Escuro => Self {
                fundo: paleta::GRAFITE_TECNICO,
                superficie: paleta::GRAFITE_TECNICO,
                texto: paleta::NEUTRO_INTERFACE,
                destaque,
                texto_sobre_destaque: paleta::BRANCO,
            },
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn hex_ida_e_volta() {
        let c = Cor::de_hex("#1e3a5f").unwrap();
        assert_eq!(c, paleta::AZUL_CORPORATIVO);
        assert_eq!(c.hex(), "#1E3A5F");
        assert_eq!(Cor::de_hex("1E3A5F"), Some(c));
    }

    #[test]
    fn hex_invalido() {
        assert_eq!(Cor::de_hex("#12345"), None);
        assert_eq!(Cor::de_hex("#GGGGGG"), None);
        assert_eq!(Cor::de_hex("#ÁÁÁ"), None);
    }

    #[test]
    fn contraste_extremos() {
        let razao = contraste(paleta::BRANCO, Cor::rgb(0, 0, 0));
        assert!((razao - 21.0).abs() < 1e-9);
        assert!((contraste(paleta::BRANCO, paleta::BRANCO) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn contraste_e_simetrico() {
        let a = contraste(paleta::BRANCO, paleta::VINHO_SIPDF);
        let b = contraste(paleta::VINHO_SIPDF, paleta::BRANCO);
        assert!((a - b).abs() < 1e-12);
    }

    #[test]
    fn valores_do_guia_recalculados() {
        let alvo = [
            (paleta::AZUL_CORPORATIVO, 11.4, NivelWcag::AAA),
            (paleta::AZUL_SITEXTO, 8.6, NivelWcag::AAA),
            (paleta::VERDE_SIPLANILHAS, 5.4, NivelWcag::AA),
            (paleta::TERRACOTA_SIAPRESENTACAO, 5.1, NivelWcag::AA),
            (paleta::VINHO_SIPDF, 8.2, NivelWcag::AAA),
        ];
        for (cor, minimo, nivel) in alvo {
            let razao = contraste(paleta::BRANCO, cor);
            assert!(razao >= minimo, "{} deu {razao}", cor.hex());
            assert_eq!(nivel_texto_normal(razao), nivel, "{}", cor.hex());
        }
    }

    #[test]
    fn todos_os_temas_passam_no_aa() {
        for modulo in Modulo::TODOS {
            for modo in [Modo::Claro, Modo::Escuro] {
                let t = Tema::para(modulo, modo);
                let texto = contraste(t.texto, t.fundo);
                let botao = contraste(t.texto_sobre_destaque, t.destaque);
                assert!(texto >= 7.0, "{modulo:?}/{modo:?} texto {texto}");
                assert!(botao >= 4.5, "{modulo:?}/{modo:?} botão {botao}");
            }
        }
    }

    #[test]
    fn pdf_abre_no_escuro() {
        assert_eq!(Modo::padrao(Modulo::Pdf), Modo::Escuro);
        assert_eq!(Modo::padrao(Modulo::Texto), Modo::Claro);
    }
}

/// Cores da tela inicial escura, tiradas do protótipo v2.
pub mod inicio {
    use super::Cor;

    pub const FUNDO: Cor = Cor::rgb(13, 17, 23);
    pub const LATERAL: Cor = Cor::rgb(22, 27, 34);
    pub const LINHA: Cor = Cor::rgb(33, 38, 45);
    pub const BORDA: Cor = Cor::rgb(45, 51, 59);
    pub const SELECAO: Cor = Cor::rgb(37, 99, 235);
    pub const TEXTO: Cor = Cor::rgb(230, 237, 243);
    pub const APAGADO: Cor = Cor::rgb(139, 148, 158);
    pub const BRANCO: Cor = Cor::rgb(255, 255, 255);
}
