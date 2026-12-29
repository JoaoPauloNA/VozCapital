#[path = "../src/live.rs"]
mod live;
use live::*;
#[test]
fn revisao_cancelamento_e_protecao() {
    let mut d = Dictation::new(3, "antes".into());
    let mut f = Fake("abcantes!".into(), 3, 5);
    d.patch(&mut f, "Olá 🌎").unwrap();
    d.patch(&mut f, "Olá mundo").unwrap();
    assert_eq!(f.0, "abcOlá mundo!");
    d.patch(&mut f, "antes").unwrap();
    assert_eq!(f.0, "abcantes!");
    f.1 = 1;
    assert!(d.patch(&mut f, "perigo").is_err());
    assert_eq!(f.0, "abcantes!");
}
struct Fake(String, usize, usize);
impl Field for Fake {
    fn check(&self, at: usize, old: &str, initial: bool) -> bool {
        let pos = if initial {
            at
        } else {
            at + old.encode_utf16().count()
        };
        self.1 == pos
            && self.2
                == if initial {
                    old.encode_utf16().count()
                } else {
                    0
                }
            && self.0[at..].starts_with(old)
    }
    fn replace(&mut self, at: usize, old: &str, text: &str) -> Result<(), String> {
        self.0.replace_range(at..at + old.len(), text);
        self.1 = at + text.encode_utf16().count();
        self.2 = 0;
        Ok(())
    }
}
#[test]
fn protege_edicao() {
    let mut d = Dictation::new(3, String::new());
    let mut f = Fake("abc".into(), 3, 0);
    d.patch(&mut f, "um").unwrap();
    f.0 = "abceu".into();
    assert!(d.patch(&mut f, "dois").is_err());
    assert_eq!(f.0, "abceu");
}

#[test]
fn falha_de_foco_nao_rearma() {
    let mut d = Dictation::new(3, String::new());
    let mut field = Fake("abc".into(), 3, 0);
    d.patch(&mut field, "voz").unwrap();
    assert!(d.modified());
    d.invalidate();
    assert!(!d.active());
    assert!(d.patch(&mut field, "mudou").is_err());
    assert_eq!(field.0, "abcvoz");
}
#[test]
fn revisao_longa_preserva_inicio() {
    let mut d = Dictation::new(0, String::new());
    let mut field = Fake(" final".to_string(), 0, 0);
    let prefix = "Texto de mais de vinte segundos com acentos. ".repeat(60);
    let mut text = prefix.clone();
    text.push_str("parcial");
    d.patch(&mut field, &text).unwrap();
    let new = format!("{prefix}concluído");
    d.patch(&mut field, &new).unwrap();
    assert_eq!(field.0, format!("{new} final"));
}
