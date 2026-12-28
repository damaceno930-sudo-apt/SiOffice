//! Formatação pt-BR do SiOffice.

/// Formata um valor em centavos como moeda: `1245000` vira `R$ 12.450,00`.
pub fn formatar_moeda(centavos: i64) -> String {
    let abs = centavos.unsigned_abs();
    let inteiro = (abs / 100).to_string();
    let mut agrupado = String::new();
    for (i, c) in inteiro.chars().enumerate() {
        if i > 0 && (inteiro.len() - i).is_multiple_of(3) {
            agrupado.push('.');
        }
        agrupado.push(c);
    }
    let sinal = if centavos < 0 { "-" } else { "" };
    format!("{sinal}R$ {agrupado},{:02}", abs % 100)
}

#[cfg(test)]
mod testes {
    use super::formatar_moeda;

    #[test]
    fn moeda_brasileira() {
        assert_eq!(formatar_moeda(1_245_000), "R$ 12.450,00");
        assert_eq!(formatar_moeda(5), "R$ 0,05");
        assert_eq!(formatar_moeda(-100_000_000), "-R$ 1.000.000,00");
    }
}
