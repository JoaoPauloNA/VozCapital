#[test]
fn main() {
    let mut db = vozcapital::Data::default();
    db.add("original".into(), vec![]).unwrap();
    let e = &mut db.entries[0];
    e.source = "Reunião".into();
    e.notes = "NotaSintética".into();
    e.summary = "ResumoSintético".into();
    e.turns.clear();
    e.text = e.turns.clone();
    let output = db.export();
    println!("{output}");
    assert!(output.contains("NotaSintética") && output.contains("ResumoSintético"));
}

#[test]
fn consentimento_por_sessao() {
    let mut allow = true;
    assert_eq!(
        vozcapital::Capture::begin(true, &mut allow),
        vozcapital::Capture::Meeting(true)
    );
    assert!(!allow);
    assert_eq!(
        vozcapital::Capture::begin(true, &mut allow),
        vozcapital::Capture::Meeting(false)
    );
}
#[test]
fn congelar_origem() {
    let mut allow = true;
    let capture = vozcapital::Capture::begin(true, &mut allow);
    assert_eq!(capture.source(), "Reunião");
    assert_eq!(
        vozcapital::Capture::begin(false, &mut allow).source(),
        "Microfone"
    );
}
#[test]
fn titulo_fonte_e_exportacao() {
    let mut db = vozcapital::Data::default();
    db.add("Reunião sintética".into(), vec![]).unwrap();
    let entry = &mut db.entries[0];
    entry.source = "Reunião".into();
    entry.title = "Planejamento semanal".into();
    entry.turns = "Microfone: Bom dia.\nSistema: Bom dia, Microfone aparece no texto.".into();
    entry.rename_speaker("Microfone", "Ana").unwrap();
    assert_eq!(
        entry.turns,
        "Ana: Bom dia.\nSistema: Bom dia, Microfone aparece no texto."
    );
    assert_eq!(entry.text, entry.turns);
    assert!(entry.rename_speaker("Sistema", "").is_err());
    assert_eq!(db.find("semanal").count(), 1);
    assert!(db.export().contains("Planejamento semanal"));
}
