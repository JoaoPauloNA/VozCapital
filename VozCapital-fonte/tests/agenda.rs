use vozcapital::*;
#[test]
fn calendario() {
    let list=agenda("BEGIN:VCALENDAR\r\nBEGIN:VEVENT\r\nSUMMARY:Plano\\, duas\r\n partes\r\nDTSTART:20261229T140000Z\r\nURL:https://example.invalid\r\nEND:VEVENT\r\nEND:VCALENDAR").unwrap();
    assert_eq!(list[0].title, "Plano, duaspartes");
    assert_eq!(list[0].utc, 1798552800);
    assert!(agenda("BEGIN:VEVENT\nDTSTART;TZID=Lugar/Falso:20261229T100000\nEND:VEVENT").is_err());
}
#[test]
fn preservar() {
    let mut db = Data::default();
    db.add("texto completo".into(), vec![]).unwrap();
    let e = &mut db.entries[0];
    e.source = "Reunião".into();
    e.turns = "Pessoa 1: trecho".into();
    assert_eq!(e.raw, "texto completo");
}
#[test]
fn seletor_e_descarte() {
    let mut c = Canvas::blank(200, 150).unwrap();
    c.begin(0.5, 0.5, [123, 52, 12, 255], 10);
    let cropped = c.region([0.25, 0.25], [0.75, 0.75]).unwrap();
    assert_eq!(cropped.size(), [100, 76]);
    assert!(c.region([0., 0.], [0., 0.]).is_err());
    assert_eq!(c.size(), [200, 150]);
}
#[test]
fn agenda_do_exemplo() {
    let eventos=agenda("BEGIN:VEVENT\nSUMMARY:Planejamento da escola\nDTSTART:20270107T130000Z\nEND:VEVENT\nBEGIN:VEVENT\nDTSTART:20270111T140000Z\nSUMMARY:Próxima etapa\nEND:VEVENT").unwrap();
    assert_eq!(eventos.len(), 2);
    assert_eq!(eventos[0].title, "Planejamento da escola");
}
