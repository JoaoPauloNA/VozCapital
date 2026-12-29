#[test]
fn intervalos_e_referencias() {
    let first = "Microfone • Pessoa 1 [00:00–00:02]: Orçamento de março.";
    let second = "Microfone • Pessoa 2 [00:03–00:06]: Entrega às 17:30.";
    let last = "Microfone • Pessoa 1 [01:07–01:10]: Confirmo amanhã.";
    let mut db = vozcapital::Data::default();
    db.add("original".into(), vec![]).unwrap();
    let e = &mut db.entries[0];
    e.turns = [first, second, last].join("\n");
    assert_eq!(vozcapital::speaker(first), vozcapital::speaker(last));
    let refs = vozcapital::references("Microfone: Orçamento de março.", &e.turns);
    for line in e.turns.lines() {
        assert!(refs.contains(line.split_once("]: ").unwrap().1));
    }
    e.rename_speaker("Microfone • Pessoa 1", "Ana").unwrap();
    assert_eq!(
        e.turns,
        format!(
            "Ana [00:00–00:02]: Orçamento de março.\n{second}\nAna [01:07–01:10]: Confirmo amanhã."
        )
    );
    assert!(vozcapital::join_turns(first, second).is_err());
    let joined = vozcapital::join_turns(first, &second.replace("Pessoa 2", "Pessoa 1")).unwrap();
    assert!(joined.contains("[00:00–00:06]") && joined.contains("Entrega às 17:30."));
}
