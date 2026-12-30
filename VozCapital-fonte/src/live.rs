// AX and AppKit offsets count UTF-16 code units, not bytes or scalar values.
pub fn choose_key(first: usize, mut register: impl FnMut(usize) -> bool) -> Option<usize> {
    [first, 3, 1, 2].into_iter().enumerate().find_map(|(n, i)| {
        if (n > 0 && i == first) || !register(i) {
            None
        } else {
            Some(i)
        }
    })
}
pub trait Field {
    fn owns_value(&self) -> bool {
        false
    }
    fn direct(&self) -> bool {
        true
    }
    fn unicode(&mut self, _text: &str) -> bool {
        false
    }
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
        if !f.direct() {
            self.lost = true;
            if (self.initial && !self.old.is_empty()) || text.chars().any(char::is_control) {
                return Err(
                    "Use um cursor sem seleção e uma única linha. Confira a prévia.".into(),
                );
            }
            let Some(delta) = (if f.owns_value() {
                Some(text)
            } else {
                text.strip_prefix(&self.old)
            }) else {
                return Err("Revisão incompatível. Confira o trecho antes de copiar.".into());
            };
            if text != self.old && (!f.unicode(delta) || !f.check(self.at, text, false)) {
                return Err("Digitação não confirmada. Confira a prévia.".into());
            }
            self.initial = false;
            self.old = text.into();
            self.lost = false;
            return Ok(());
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
    pub fn preview(&mut self, f: &mut impl Field, text: &str) -> Result<(), String> {
        if f.direct() {
            return self.patch(f, text);
        }
        let stable = text.trim_end_matches(|c: char| c.is_ascii_punctuation() || c.is_whitespace());
        // A punctuation-only hypothesis must not clear an earlier partial or
        // advance the session to "confirmed" before the first insertion.
        if stable.is_empty() {
            return Ok(());
        }
        self.patch(f, stable)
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
