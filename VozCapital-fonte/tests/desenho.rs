use vozcapital::*;
#[test]
fn quadro_sintetico_e_traco() {
    let mut canvas = Canvas::blank(300, 180).unwrap();
    let before = canvas.png().unwrap();
    assert_eq!(&before[..8], b"\x89PNG\r\n\x1a\n");
    canvas.begin(0., 0., [250, 80, 60, 255], 4);
    canvas.trace(0.99, 0.99);
    let changed = canvas.png().unwrap();
    assert_ne!(changed, before);
    let copy = Canvas::import(&changed).unwrap();
    assert_eq!(copy.pixels(), canvas.pixels());
    canvas.undo();
    assert_eq!(canvas.png().unwrap(), before);
    assert!(Canvas::import(b"arquivo invalido").is_err());
    assert!(Canvas::blank(1000000, 1000000).is_err());
}
#[test]
fn anexo_migra() {
    let mut d = Data::default();
    d.add("teste do mapa".into(), vec![]).unwrap();
    let mut old = serde_json::to_value(&d).unwrap();
    old["entries"][0].as_object_mut().unwrap().remove("drawing");
    let mut d: Data = serde_json::from_value(old).unwrap();
    assert!(d.entries[0].drawing.is_empty());
    d.entries[0].drawing = Canvas::blank(64, 64).unwrap().png().unwrap();
    let dir = tempfile::tempdir().unwrap();
    d.save(dir.path()).unwrap();
    let loaded = Data::load(dir.path()).unwrap();
    assert_eq!(loaded.entries[0].text, "teste do mapa");
    assert_eq!(loaded.entries[0].drawing, d.entries[0].drawing);
}

#[test]
fn proteger_nova_edicao_durante_resumo() {
    let mut d = Data::default();
    d.add("orçamento".into(), vec![]).unwrap();
    let entry = &mut d.entries[0];
    entry.turns = "Pessoa A: orçamento".into();
    entry.summary = "Resumo manual".into();
    let request = entry.meeting_snapshot();
    entry.notes = "Observação privada".into();
    assert!(entry
        .accept_summary(&request, "Resposta desatualizada")
        .is_err());
    assert_eq!(entry.summary, "Resumo manual");
    let current = entry.meeting_snapshot();
    assert!(entry.accept_summary(&current, "Resumo novo").is_ok());
    assert_eq!(entry.summary, "Resumo novo");
    assert!(entry.accept_summary(&current, "  ").is_err());
    assert_eq!(entry.summary, "Resumo novo");
}
