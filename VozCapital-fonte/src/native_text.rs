// Single-use gate for a short, explicitly requested dictation block.
pub struct Gate {
    pub enabled: bool,
    pub codex: bool,
    pub permission: bool,
    pub focused: bool,
    pub unchanged: bool,
    pub modifiers: u64,
    pub selection: isize,
}

impl Gate {
    pub fn allows(&self) -> bool {
        self.enabled && self.codex && self.permission && self.focused
            && self.unchanged && self.selection == 0 && (self.modifiers & 0xff0000) == 0
    }
}

#[derive(Default)]
pub struct Chunks(std::collections::VecDeque<String>);

impl Chunks {
    pub fn new(text: &str) -> Result<Self, String> {
        // Validate the entire final before scheduling its first character.
        let printable = |c: char| c == ' ' || c == '\'' || c == '"' || c == '\\'
            || (!c.is_whitespace() && c.escape_debug().count() == 1
                && !matches!(c, '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{10ffff}'));
        if text.trim().is_empty() || !text.chars().all(printable) {
            return Err("Use uma linha de texto imprimível. Resultado disponível em Ditado.".into());
        }
        let mut queue=Self::default();
        let mut units=0;
        for c in text.chars() {
            if units==0 || units+c.len_utf16()>16 {
                queue.0.push_back(String::new());
                units=0;
            }
            queue.0.back_mut().unwrap().push(c);
            units+=c.len_utf16();
        }
        Ok(queue)
    }

    pub fn consume(&mut self) -> Option<String> {
        self.0.pop_front()
    }

    pub fn more(&self) -> bool {
        !self.0.is_empty()
    }
}
