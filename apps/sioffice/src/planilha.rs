//! Grade do SiPlanilhas: digitação e fórmulas pelo motor do GridCraft.
use eframe::egui;
use gridcraft_calc::Calc;
use gridcraft_core::{CellRef, Value};
use gridcraft_model::{Cell, Formula, Workbook};
use si_i18n::Comando;

use crate::arquivo;

pub const COLUNAS: usize = 8;
pub const LINHAS: usize = 20;

#[derive(Default)]
pub struct Planilha {
    celulas: Vec<String>,
    /// Mantém o modelo carregado; a UI ainda expõe apenas a primeira aba e 8×20 células.
    livro: Option<Workbook>,
    foco: Option<usize>,
    caminho: String,
    aviso: String,
}

/// Converte a escrita brasileira para a do motor: nomes, `;` e vírgula decimal.
fn traduzir(formula: &str) -> String {
    let mut saida = String::new();
    // Partes pares ficam fora de aspas; textos entre aspas não mudam.
    for (i, parte) in formula.split('"').enumerate() {
        if i > 0 {
            saida.push('"');
        }
        if i % 2 == 1 {
            saida.push_str(parte);
            continue;
        }
        let mut p = parte.to_uppercase().replace(',', ".").replace(';', ",");
        for (pt, en) in [
            ("SOMA(", "SUM("),
            ("MÉDIA(", "AVERAGE("),
            ("MÁXIMO(", "MAX("),
            ("MÍNIMO(", "MIN("),
            ("SE(", "IF("),
        ] {
            p = p.replace(pt, en);
        }
        saida.push_str(&p);
    }
    saida
}

/// Caminho inverso de `traduzir`: escrita do motor para a brasileira.
fn para_portugues(formula: &str) -> String {
    let mut saida = String::from("=");
    for (i, parte) in formula.trim_start_matches('=').split('"').enumerate() {
        if i > 0 {
            saida.push('"');
        }
        if i % 2 == 1 {
            saida.push_str(parte);
            continue;
        }
        let mut p = parte.replace(',', ";").replace('.', ",");
        for (en, pt) in [
            ("SUM(", "SOMA("),
            ("AVERAGE(", "MÉDIA("),
            ("MAX(", "MÁXIMO("),
            ("MIN(", "MÍNIMO("),
            ("IF(", "SE("),
        ] {
            p = p.replace(en, pt);
        }
        saida.push_str(&p);
    }
    saida
}

/// Lê a primeira aba. Devolve a grade e quantas células ficaram de fora.
fn ler(bytes: &[u8]) -> Result<(Workbook, Vec<String>, usize), String> {
    let (livro, _) =
        gridcraft_xlsx::read_xlsx(bytes).map_err(|e| format!("Arquivo inválido: {e}"))?;
    let folha = livro.sheets.first().ok_or("O arquivo não tem abas.")?;
    let mut grade = vec![String::new(); COLUNAS * LINHAS];
    let mut fora = 0;
    for (onde, celula) in folha.cells.iter() {
        let (l, c) = (onde.row as usize, onde.col as usize);
        if l >= LINHAS || c >= COLUNAS {
            fora += 1;
            continue;
        }
        grade[l * COLUNAS + c] = match (&celula.formula, &celula.value) {
            (Some(f), _) => para_portugues(&f.text),
            (None, Value::Number(n)) => n.to_string().replace('.', ","),
            (None, Value::Text(s)) => s.to_string(),
            (None, Value::Bool(v)) => if *v { "VERDADEIRO" } else { "FALSO" }.into(),
            _ => String::new(),
        };
    }
    Ok((livro, grade, fora))
}

/// Lê número no formato brasileiro: `1.234,50`.
fn numero(texto: &str) -> Option<f64> {
    texto.trim().replace('.', "").replace(',', ".").parse().ok()
}

/// Monta a pasta de trabalho do GridCraft a partir da grade, já calculada.
fn montar(celulas: &[String]) -> Workbook {
    let mut livro = Workbook::new();
    if let Some(folha) = livro.sheet_mut(0) {
        for (i, texto) in celulas.iter().enumerate() {
            if texto.starts_with('=') {
                let celula = Cell {
                    formula: Some(Formula::new(&traduzir(texto)).into()),
                    ..Default::default()
                };
                folha.set_cell(ponto(i), celula);
            } else if let Some(n) = numero(texto) {
                folha.set_value(ponto(i), Value::Number(n));
            } else if !texto.is_empty() {
                folha.set_value(ponto(i), Value::Text(texto.as_str().into()));
            }
        }
    }
    Calc::new().recalc_all(&mut livro);
    livro
}

/// Recalcula uma cópia antes de exportar, inclusive para workbooks carregados.
fn exportar(livro: &Workbook) -> Result<Vec<u8>, String> {
    let mut recalculado = livro.clone();
    Calc::new().recalc_all(&mut recalculado);
    gridcraft_xlsx::write_xlsx(&recalculado).map_err(|e| format!("Não foi possível gerar: {e}"))
}

/// Atualiza apenas o conteúdo editado, preservando o estilo existente da célula.
fn editar_celula(livro: &mut Workbook, i: usize, texto: &str) {
    if let Some(folha) = livro.sheet_mut(0) {
        if texto.starts_with('=') {
            folha.set_cell(
                ponto(i),
                Cell {
                    formula: Some(Formula::new(&traduzir(texto)).into()),
                    ..Default::default()
                },
            );
        } else if let Some(n) = numero(texto) {
            folha.set_value(ponto(i), Value::Number(n));
        } else if texto.is_empty() {
            folha.remove_cell(ponto(i));
        } else {
            folha.set_value(ponto(i), Value::Text(texto.into()));
        }
    }
}

fn ponto(i: usize) -> CellRef {
    CellRef::new((i / COLUNAS) as u32, (i % COLUNAS) as u32)
}

fn gerar(celulas: &[String]) -> Result<Vec<u8>, String> {
    exportar(&montar(celulas))
}

fn gerar_livro(livro: Option<&Workbook>, celulas: &[String]) -> Result<Vec<u8>, String> {
    if let Some(livro) = livro {
        exportar(livro)
    } else {
        gerar(celulas)
    }
}

fn calcular(celulas: &[String]) -> Vec<String> {
    let mut livro = montar(celulas);
    let folha = livro.sheet_mut(0);
    celulas
        .iter()
        .enumerate()
        .map(|(i, texto)| {
            if !texto.starts_with('=') {
                return texto.clone();
            }
            match folha.as_ref().map(|f| f.value(ponto(i))) {
                Some(Value::Number(n)) => format!("{n:.2}").replace('.', ","),
                Some(Value::Text(s)) => s.to_string(),
                Some(Value::Bool(v)) => if v { "VERDADEIRO" } else { "FALSO" }.into(),
                _ => "#ERRO".into(),
            }
        })
        .collect()
}

impl Planilha {
    pub fn mostrar(&mut self, ui: &mut egui::Ui) {
        self.celulas.resize(COLUNAS * LINHAS, String::new());
        if ui
            .button(format!(
                "{} o arquivo indicado",
                Comando::ArquivoAbrir.texto()
            ))
            .clicked()
        {
            let lido = std::fs::read(&self.caminho)
                .map_err(|e| format!("Não foi possível ler: {e}"))
                .and_then(|b| ler(&b));
            match lido {
                Ok((livro, grade, fora)) => {
                    self.livro = Some(livro);
                    self.celulas = grade;
                    self.foco = None;
                    self.aviso = format!(
                        "Primeira aba aberta, sem formatação. Células fora da grade: {fora}."
                    );
                }
                Err(e) => self.aviso = e,
            }
        }
        if arquivo::barra(ui, &mut self.caminho, "C:\\pasta\\nome.xlsx") {
            let r = gerar_livro(self.livro.as_ref(), &self.celulas)
                .and_then(|b| arquivo::criar(&self.caminho, "xlsx", &b));
            self.aviso = r.err().unwrap_or_else(|| "Planilha salva.".into());
        }
        ui.label(&self.aviso);
        let resultados = calcular(&self.celulas);
        egui::ScrollArea::both().show(ui, |ui| {
            egui::Grid::new("grade").spacing([2.0, 2.0]).show(ui, |ui| {
                ui.label("");
                for c in 0..COLUNAS {
                    ui.strong(char::from(b'A' + c as u8).to_string());
                }
                ui.end_row();
                for l in 0..LINHAS {
                    ui.strong((l + 1).to_string());
                    for c in 0..COLUNAS {
                        let i = l * COLUNAS + c;
                        // Com foco mostra a fórmula; sem foco, o resultado.
                        let mut visto = if self.foco == Some(i) {
                            self.celulas[i].clone()
                        } else {
                            resultados[i].clone()
                        };
                        let campo = egui::TextEdit::singleline(&mut visto);
                        let resposta = ui.add_sized([95.0, 20.0], campo);
                        if resposta.changed() {
                            self.celulas[i] = visto;
                            if let Some(livro) = self.livro.as_mut() {
                                editar_celula(livro, i, &self.celulas[i]);
                            }
                        }
                        if resposta.has_focus() {
                            self.foco = Some(i);
                        } else if self.foco == Some(i) {
                            self.foco = None;
                        }
                    }
                    ui.end_row();
                }
            });
        });
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn formulas_em_portugues_calculam() {
        let mut c = vec![String::new(); COLUNAS * LINHAS];
        c[0] = "1.000,50".into();
        c[COLUNAS] = "=A1*2".into();
        c[1] = "=SOMA(A1:A2)".into();
        c[2] = "=SE(A1>1,5;\"Sim;não\";0)".into();
        let r = calcular(&c);
        assert_eq!(r[1], "3001,50");
        assert_eq!(r[2], "Sim;não");
    }

    #[test]
    fn xlsx_salvo_guarda_o_resultado() {
        let mut c = vec![String::new(); COLUNAS * LINHAS];
        c[0] = "10".into();
        c[1] = "=SOMA(A1:A2)".into();
        let (livro, _) = gridcraft_xlsx::read_xlsx(&gerar(&c).unwrap()).unwrap();
        let folha = livro.sheets.first().unwrap();
        assert_eq!(folha.value(ponto(1)), Value::Number(10.0));
    }

    #[test]
    fn xlsx_exportado_recalcula_formula_antes_do_round_trip() {
        let mut c = vec![String::new(); COLUNAS * LINHAS];
        c[0] = "10".into();
        c[COLUNAS] = "5".into();
        c[1] = "=SOMA(A1:A2)".into();

        let (livro, _) = gridcraft_xlsx::read_xlsx(&gerar(&c).unwrap()).unwrap();
        assert_eq!(livro.sheet(0).unwrap().value(ponto(1)), Value::Number(15.0));
    }

    #[test]
    fn reabre_o_que_salvou() {
        let mut c = vec![String::new(); COLUNAS * LINHAS];
        c[0] = "1,5".into();
        c[1] = "=SE(A1>1,2;SOMA(A1:A2);0)".into();
        c[2] = "Forro".into();
        let (_, grade, fora) = ler(&gerar(&c).unwrap()).unwrap();
        assert_eq!((grade, fora), (c, 0));
    }

    #[test]
    fn leitura_e_escrita_mantem_o_modelo_gridcraft() {
        let mut c = vec![String::new(); COLUNAS * LINHAS];
        c[0] = "10".into();
        c[1] = "=SOMA(A1:A1)".into();
        let (livro, _, _) = ler(&gerar(&c).unwrap()).unwrap();

        let folha = livro.sheet(0).unwrap();
        assert_eq!(folha.value(ponto(0)), Value::Number(10.0));
        assert_eq!(
            folha.cell(ponto(1)).unwrap().formula.as_ref().unwrap().text,
            "SUM(A1:A1)"
        );

        let bytes = gerar_livro(Some(&livro), &c).unwrap();
        let (reaberto, _, _) = ler(&bytes).unwrap();
        assert_eq!(reaberto.sheets.len(), livro.sheets.len());
        assert_eq!(
            reaberto.sheet(0).unwrap().value(ponto(1)),
            Value::Number(10.0)
        );
    }
}
