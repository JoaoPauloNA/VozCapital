use vozcapital::*;
#[test]
fn captura() {
    let mut s = Phase::Idle;
    assert_eq!(s.toggle(), Phase::Listening);
    assert_eq!(s.toggle(), Phase::Processing);
    assert_eq!(s.toggle(), Phase::Processing);
    s.cancel();
    assert_eq!(s,Phase::Idle);
}
#[test]
fn historico(){
    let dir=tempfile::tempdir().unwrap();
    let mut data=Data::default();
    data.mode="Nota".into();
    data.replace="cidade => Cuiabá".into();
    data.words="VozCapital".into();
    data.lang="pt".into();
    let result=data.format("na cidade");
    assert_eq!(result,"• na Cuiabá");
    data.add("na cidade".into(),vec![0.5;16000]).unwrap();
    data.save(dir.path()).unwrap();
    let mut db=Data::load(dir.path()).unwrap();
    assert_eq!(db.words,"VozCapital");
    assert_eq!(db.lang,"pt");
    assert_eq!(db.find("CUIABÁ").count(),1);
    assert_eq!(db.find("outro").count(),0);
    assert!(db.export().contains("na Cuiabá"));
    assert_eq!(db.entries[0].audio().len(),16000);
    db.entries.clear();
    db.save(dir.path()).unwrap();
    assert!(Data::load(dir.path()).unwrap().entries.is_empty());
}
#[test]
fn modos(){
    let mut d=Data::default();
    d.mode="Original".into();
    assert_eq!(d.format("  oi "),"  oi ");
    d.mode="E-mail".into();
    assert!(d.format("texto").contains("Olá"));
    d.mode="Personalizado".into();
    d.template="Oi {texto}!".into();
    assert_eq!(d.format("João"),"Oi João!");
}
#[test]
fn nao_descarta_fala_sem_marcador() {
    let d=Data{mode:"Personalizado".into(),template:"Recado".into(),..Default::default()};
    assert!(d.format("texto ditado").contains("texto ditado"));
}
#[test]
fn gravacao_privada_e_wave(){
    let mut d=Data::default();
    d.keep=false;
    d.add("um".into(),vec![0.;16000]).unwrap();
    assert!(d.entries[0].audio_is_empty());
    d.keep=true;
    d.add("dois".into(),vec![0.25;16000]).unwrap();
    let b=d.entries[0].wav();
    assert_eq!(b.len(),32044);
    assert_eq!(&b[8..12],b"WAVE");
    assert_eq!(&b[24..28],&16000u32.to_le_bytes());
}
#[test]
fn descarte_longo(){
    assert!(!Phase::Listening.confirm_cancel(29));
    assert!(Phase::Listening.confirm_cancel(30));
    assert!(!Phase::Idle.confirm_cancel(120));
}
