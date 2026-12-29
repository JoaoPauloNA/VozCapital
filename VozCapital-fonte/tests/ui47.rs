#[path = "../src/live.rs"]
mod live;
use live::*;
#[derive(Default)]
struct Web(String);
impl Field for Web {
    fn direct(&self) -> bool {
        false
    }
    fn check(&self, _: usize, old: &str, _: bool) -> bool {
        self.0 == old
    }
    fn replace(&mut self, _: usize, _: &str, _: &str) -> Result<(), String> {
        panic!()
    }
    fn unicode(&mut self, t: &str) -> bool {
        self.0.push_str(t);
        true
    }
}
#[test]
fn web_guard() {
    let mut w = Web::default();
    let mut d = Dictation::new(0, String::new());
    d.preview(&mut w, "Café.").unwrap();
    d.preview(&mut w, "Café com leite.").unwrap();
    assert_eq!(w.0, "Café com leite");
    assert!(d.patch(&mut w, "Café com leite\n").is_err());
}
#[test]
fn keys() {
    assert_eq!(choose_key(3, |i| i == 1), Some(1));
    assert_eq!(choose_key(3, |_| false), None);
    assert_eq!(choose_key(2, |_| true), Some(2));
}
