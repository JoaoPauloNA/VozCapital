use vozcapital::*;
#[test]
fn regras() {
    let d: Data =
        serde_json::from_str(r#"{"context":{"rules":"com.teste => Nota","english":true}}"#)
            .unwrap();
    assert_eq!(d.context.mode_for("com.teste", "Original"), "Nota");
    assert_eq!(d.context.mode_for("outro", "Original"), "Original");
    assert_eq!(d.context.language("pt"), "translate:pt");
    let old: Data = serde_json::from_str("{}").unwrap();
    assert_eq!(old.context.language("pt"), "pt");
}
#[test]
fn reuniao() {
    let turns = turns("Aqui", "Lá", "uma frase", "outra frase");
    assert_eq!(turns, "Aqui: uma frase\nLá: outra frase");
    assert_eq!(turns.as_str().lines().count(), 2);
}
#[test]
fn reuniao_busca_e_exportacao() {
    let mut d = Data::default();
    d.add("original".into(), vec![]).unwrap();
    let e = &mut d.entries[0];
    e.notes = "Caderno sintético".into();
    e.summary = "Decisão sintética".into();
    e.turns = "Local: prazo".into();
    for palavra in ["Caderno", "Decisão", "prazo"] {
        assert_eq!(d.find(palavra).count(), 1);
        assert!(d.export().contains(palavra));
    }
}
#[test]
fn contexto_legado() {
    let mut d = Data::default();
    d.add("registro antigo".into(), vec![0.; 16]).unwrap();
    let mut s = serde_json::to_value(&d).unwrap();
    s.as_object_mut().unwrap().remove("context");
    let e = s["entries"][0].as_object_mut().unwrap();
    for field in ["notes", "turns", "summary"] {
        e.remove(field);
    }
    let prior: Data = serde_json::from_value(s).unwrap();
    assert_eq!(prior.entries[0].text, "registro antigo");
    assert!(prior.entries[0].summary.is_empty());
}
#[test]
fn recusa_eco_e_vazio() {
    assert!(!rewritten("Texto original", " Texto original\n"));
    assert!(!rewritten("Texto original", "  "));
    assert!(rewritten("Texto original", "Resumo novo"));
}
#[test]
fn modos_ordenados_sem_duplicacao() {
    let mut c = Context::default();
    c.order = vec!["Nota".into(), "Nota".into(), "X".into()];
    c.normalize_modes();
    assert_eq!(c.order[0], "Nota");
    assert_eq!(c.order.len(), MODES.len());
    assert!(MODES.iter().all(|m| c.order.iter().any(|item| item == m)));
}

#[test]
fn modo_isolado_nao_altera_preferencias() {
    let mut d = Data::default();
    d.context.rules = "org.vozcapital.SyntheticEditor => Nota".into();
    let state = serde_json::to_vec(&d).unwrap();
    let initial = d.fixture_session(true);
    assert_eq!(d.mode, "Nota");
    assert!(d.meeting && d.context.live && !d.paste);
    let mut db = Data::default();
    db.context = initial.context.clone();
    // The app saves test results with the original configuration.
    d.restore_session(initial);
    assert_eq!(serde_json::to_vec(&d).unwrap(), state);
}
