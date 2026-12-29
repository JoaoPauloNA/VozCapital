#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duas_fontes() {
        let raw =
            "Microfone: Ana aprovou 20 cadeiras.\nSistema: Bruno entrega na sexta-feira às nove.";
        let result = resumo(raw, "Foram aprovadas 20 cadeiras para terça-feira.");
        assert!(result.contains("Bruno entrega na sexta-feira às nove."));
        assert!(result.contains("Ana aprovou 20 cadeiras."));
        assert!(!result.contains("terça-feira"));
    }
}

/// Use model output only to rank verbatim passages. Generated facts never
/// enter the meeting record. Only the transcript is eligible for extraction.
pub fn resumo(original: &str, gerado: &str) -> String {
    // Preserve decimal and thousands separators in the source text.
    let bytes = original.as_bytes();
    let mut at = 0;
    let passages: Vec<_> = original
        .split_inclusive(|c: char| {
            let index = at;
            at += c.len_utf8();
            match c {
                '.' => {
                    !(index > 0
                        && bytes[index - 1].is_ascii_digit()
                        && bytes.get(at).is_some_and(u8::is_ascii_digit))
                }
                '!' | '?' | '\n' => true,
                _ => false,
            }
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect();
    let keywords: std::collections::HashSet<_> = gerado
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() > 3)
        .map(str::to_lowercase)
        .collect();
    let mut ranked: Vec<_> = passages
        .iter()
        .enumerate()
        .map(|(i, s)| {
            let score = s
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| keywords.contains(&w.to_lowercase()))
                .count();
            (i, score)
        })
        .collect();
    ranked.sort_by_key(|v| std::cmp::Reverse(v.1));
    // Compare only the spoken content. Keep distinct named or timed turns,
    // preferring the timestamped representation over its whole-channel copy.
    let mut source = "";
    let mut stamp = "";
    let mut attributed = Vec::new();
    for &line in &passages {
        let mut body = line;
        if line == "Texto integral por fonte" && original.contains("\n\nTexto integral por fonte\n")
        {
            attributed.push(("", "", ""));
            continue;
        }
        if let Some((head, rest)) = line.split_once(": ") {
            if let Some((who, time)) = head
                .rsplit_once(" [")
                .filter(|(_, t)| t.ends_with(']') && t.contains('–'))
            {
                source = who;
                stamp = time;
                body = rest;
            } else if matches!(head, "Microfone" | "Sistema")
                || head.split_whitespace().count() == 1 && !head.contains(char::is_numeric)
            {
                source = head;
                stamp = "";
                body = rest;
            }
        }
        attributed.push((source, stamp, body.trim()));
    }
    let mut chosen: Vec<usize> = Vec::new();
    for (index, _) in ranked {
        let (who, when, body) = attributed[index];
        if body.is_empty() {
            continue;
        }
        let compatible = |name: &str| {
            who == name
                || who.is_empty()
                || name.is_empty()
                || name.split(" • ").next() == Some(who)
        };
        if when.is_empty()
            && attributed.iter().any(|&(name, time, content)| {
                !time.is_empty() && compatible(name) && content == body
            })
        {
            continue;
        }
        if chosen.iter().any(|&i| attributed[i] == attributed[index]) {
            continue;
        }
        chosen.push(index);
        if chosen.len() == 3 {
            break;
        }
    }
    chosen.sort_unstable();
    let mut text = String::from("Resumo extrativo\n");
    for i in chosen {
        text.push_str(&format!("• {}\n", passages[i]));
    }
    text.push_str("\nReferências literais por fonte\n");
    text.push_str(original.trim());
    text
}

#[test]
fn somente_fonte_literal() {
    let raw = "Sistema: A entrega custa R$ 1.243,75 e vence em 15/07/2027.";
    let result = resumo(raw, "Notas privadas omitidas. Vence em 20/07/2027.");
    assert!(result.ends_with(raw));
    assert!(!result.contains("Notas privadas"));
    assert!(!result.contains("20/07/2027"));
}

#[test]
fn valores_intactos_no_resumo() {
    for valor in ["R$ 1.243,75", "1.234.567,89", "US$ 20.75"] {
        let fonte = format!("Sistema: A entrega custa {valor} e vence em 15/07/2027.");
        let resultado = resumo(&fonte, &format!("A entrega custa {valor}."));
        assert_eq!(
            resultado.lines().nth(1),
            Some(format!("• {fonte}").as_str())
        );
    }
}

#[cfg(test)]
mod regressao_37 {
    use super::*;
    #[test]
    fn duas_fontes_e_uma() {
        let a="A reunião de planejamento será amanhã às 9 horas, a equipe aprovou a compra de 20 cadeiras para a escola.";
        let b="Eu vou enviar o orçamento para a diretoria até sexta-feira, a entrega das cadeiras está prevista para a segunda-feira.";
        let c = "Hoje vamos discutir o orçamento de março.";
        let d = "O relatório está na mesa e precisa de revisão.";
        let e = "Confirmo que a entrega ficou marcada para amanhã.";
        for (raw,phrase,count) in [
            (format!("Microfone • Pessoa 1 [00:00–00:07]: {a}\nSistema • Pessoa 1 [00:00–00:07]: {b}\n\nTexto integral por fonte\nMicrofone: {a}\nSistema: {b}"),b,2),
            (format!("Microfone • Pessoa 1 [00:00–00:02]: {c}\nMicrofone • Pessoa 1 [00:03–00:06]: {d}\nMicrofone • Pessoa 1 [00:07–00:10]: {e}\n\nTexto integral por fonte\nMicrofone: {c} {d} {e}"),d,3)
        ]{
            let out=resumo(&raw,phrase);
            let (topics,refs)=out.split_once("\nReferências literais por fonte\n").unwrap();
            assert_eq!(refs,raw);
            assert_eq!(topics.matches(phrase).count(),1);
            assert_eq!(topics.matches("• ").count()-topics.matches("• Pessoa").count(),count);
        }
    }
    #[test]
    fn preservar_diferencas() {
        for pair in [
            ("Ana: Custa 20.", "Bruno: Custa 20."),
            ("Ana: Custa 20.", "Ana: Custa 21."),
            ("Ana [00:01–00:02]: Sim.", "Ana [00:03–00:04]: Sim."),
            ("Ana: Entrega às 10:30.", "Ana: Entrega às 10:31."),
        ] {
            let out = resumo(&format!("{}\n{}", pair.0, pair.1), "");
            assert_eq!(out.lines().filter(|s| s.starts_with("• ")).count(), 2);
        }
    }
}
