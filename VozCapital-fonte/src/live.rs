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
    fn failure_stage(&self,_at:usize,_old:&str,_initial:bool)->&'static str{"O foco, a seleção ou o texto mudou."}
    fn may_settle(&self, _at: usize, _old: &str, _new: &str) -> bool {false}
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
    pending: Option<(String,std::time::Instant)>,
}
impl Dictation {
    pub fn new(at: usize, old: String) -> Self {
        Self {
            at,
            old,
            initial: true,
            lost: false,
            pending: None,
        }
    }
    pub fn patch(&mut self, f: &mut impl Field, text: &str) -> Result<(), String> {
        if self.pending.is_some(){return Err("Aguarde a confirmação do editor.".into())}
        if self.lost{return Err("Sessão suspensa. Nenhuma nova inserção. Confira o resultado local.".into())}
        if !f.check(self.at,&self.old,self.initial){
            self.lost = true;
            return Err(format!("{} Confira o resultado local.",f.failure_stage(self.at,&self.old,self.initial)));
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
            if text == self.old {self.lost=false;return Ok(())}
            if !f.unicode(delta){return Err("Escrita por AXValue não confirmada. Revise a prévia.".into())}
        }else{
            if self.old==text{return Ok(())}
            self.lost=true;
            f.replace(self.at,&self.old,text)?;
        }
        // A successful AX write can precede publication of the updated
        // cursor and count. Never repeat that write. Poll only on later frames.
        if !f.check(self.at,text,false){
            if !f.may_settle(self.at,&self.old,text){
                return Err("O editor não confirmou foco ou seleção após a escrita. Confira o histórico.".into())
            }
            self.pending=Some((text.to_owned(),std::time::Instant::now()));
            self.lost=false;
            return Ok(())
        }
        self.confirm(text);
        Ok(())
    }
    pub fn pending(&self)->bool{self.pending.is_some()}
    pub fn settle(&mut self, f:&impl Field)->bool{
        let Some((next,started))=self.pending.take() else{return self.active()};
        if self.lost||started.elapsed()>=std::time::Duration::from_millis(360){
            self.invalidate();
            return false
        }
        if f.check(self.at,&next,false){
            self.confirm(&next);
            return true
        }
        if !f.may_settle(self.at,&self.old,&next){
            self.invalidate();
            return false
        }
        self.pending=Some((next,started));
        true
    }
    fn confirm(&mut self,text:&str){
        self.old = text.into();
        self.initial = false;
        self.lost = false;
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
