// AX and AppKit offsets count UTF-16 code units, not bytes or scalar values.
pub trait Field {
    fn check(&self, at: usize, old: &str, initial: bool) -> bool;
    fn replace(&mut self, at: usize, old: &str, text: &str) -> Result<(), String>;
}
pub struct Dictation {
    at: usize,
    old: String,
    initial: bool,
    lost: bool,
}
impl Dictation {
    pub fn new(at: usize, old: String) -> Self {
        Self {
            at,
            old,
            initial: true,
            lost: false,
        }
    }
    pub fn patch(&mut self, f: &mut impl Field, text: &str) -> Result<(), String> {
        if self.lost || !f.check(self.at, &self.old, self.initial) {
            self.lost = true;
            return Err(
                "O foco, a seleção ou o texto mudou. Inserção suspensa. Confira o histórico."
                    .into(),
            );
        }
        if self.old == text {
            return Ok(());
        }
        self.lost = true;
        f.replace(self.at, &self.old, text)?;
        if !f.check(self.at, text, false) {
            return Err(
                "O editor não confirmou o trecho inserido. Confira o resultado antes de copiar."
                    .into(),
            );
        }
        self.old = text.into();
        self.initial = false;
        self.lost = false;
        Ok(())
    }
    pub fn active(&self) -> bool {
        !self.lost
    }
    pub fn modified(&self) -> bool {
        !self.initial
    }
    pub fn invalidate(&mut self) {
        self.lost = true;
    }
}
