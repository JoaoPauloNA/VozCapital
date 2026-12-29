use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};
pub const MODES: [&str; 6] = [
    "Original",
    "Mensagem",
    "E-mail",
    "Nota",
    "Super",
    "Personalizado",
];
#[derive(Debug, Default, PartialEq, Copy, Clone)]
pub enum Phase {
    #[default]
    Idle,
    Listening,
    Processing,
}
impl Phase {
    pub fn confirm_cancel(self, secs: u64) -> bool {
        self == Self::Listening && secs >= 30
    }
    pub fn toggle(&mut self) -> Self {
        *self = match self {
            Self::Idle => Self::Listening,
            _ => Self::Processing,
        };
        *self
    }
    pub fn cancel(&mut self) {
        *self = Self::Idle;
    }
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Entry {
    #[serde(default)]
    pub appointment: String,
    #[serde(default)]
    pub labeled: String,
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub drawing: Vec<u8>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub turns: String,
    pub time: String,
    pub text: String,
    pub raw: String,
    pub mode: String,
    pub lang: String,
    pub seconds: f32,
    pub source: String,
    pub id: i64,
    samples: Vec<i16>,
}
impl Entry {
    pub fn audio_is_empty(&self) -> bool {
        self.samples.is_empty()
    }
    pub fn audio(&self) -> Vec<f32> {
        self.samples.iter().map(|v| *v as f32 / 32767.).collect()
    }
    pub fn wav(&self) -> Vec<u8> {
        let size = self.samples.len() as u32 * 2;
        let mut out = b"RIFF".to_vec();
        out.extend((size + 36).to_le_bytes());
        out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\0\x7d\0\0\x02\0\x10\0data");
        out.extend(size.to_le_bytes());
        for s in &self.samples {
            out.extend(s.to_le_bytes())
        }
        out
    }
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Data {
    pub appointments: Vec<Appointment>,
    pub context: Context,
    pub entries: Vec<Entry>,
    pub words: String,
    pub replace: String,
    pub lang: String,
    pub mode: String,
    pub template: String,
    pub paste: bool,
    pub keep: bool,
    pub sound: bool,
    pub dark: bool,
    pub hotkey: usize,
    pub key_migrated: bool,
    pub compatible: bool,
    pub history: bool,
    pub input: String,
    pub hold: bool,
    pub mini: bool,
    pub meeting: bool,
    pub limit: usize,
}
impl Default for Data {
    fn default() -> Self {
        Self {
            appointments: vec![],
            entries: vec![],
            context: Context::default(),
            words: String::new(),
            replace: String::new(),
            lang: "pt".into(),
            mode: "Original".into(),
            template: "{texto}".into(),
            paste: true,
            keep: true,
            sound: false,
            dark: true,
            hotkey: if cfg!(target_os = "macos") { 3 } else { 0 },
            key_migrated: false,
            compatible: false,
            history: true,
            input: String::new(),
            hold: false,
            mini: false,
            meeting: false,
            limit: 0,
        }
    }
}
impl Data {
    pub fn format(&self, input: &str) -> String {
        let mut result = input.to_owned();
        for rule in self.replace.lines() {
            if let Some((a, b)) = rule.split_once("=>") {
                if !a.trim().is_empty() {
                    result = result.replace(a.trim(), b.trim());
                }
            }
        }
        let t = result.trim();
        match self.mode.as_str() {
            "Nota" => format!("• {}", t.replace(". ", ".\n• ")),
            "Mensagem" => t.trim_end_matches('.').to_owned(),
            "E-mail" => format!("Olá,\n\n{t}\n\nAtenciosamente,"),
            "Super" => t
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace(" ,", ",")
                .replace(" .", "."),
            "Personalizado" if !self.template.contains("{texto}") => {
                format!("{}\n{}", self.template, t)
            }
            "Personalizado" => self.template.replace("{texto}", t),
            _ => result,
        }
    }
    pub fn add(&mut self, raw: String, input: Vec<f32>) -> Result<(), String> {
        if raw.trim().is_empty() {
            return Err("Nenhuma fala reconhecida.".into());
        }
        let now = chrono::Local::now();
        self.entries.insert(
            0,
            Entry {
                title: String::new(),
                drawing: Vec::new(),
                notes: String::new(),
                summary: String::new(),
                appointment: String::new(),
                labeled: String::new(),
                turns: String::new(),
                time: now.format("%d/%m/%Y • %H:%M").to_string(),
                id: now.timestamp_micros(),
                text: self.format(&raw),
                raw,
                mode: self.mode.clone(),
                lang: self.lang.clone(),
                seconds: input.len() as f32 / 16000.,
                source: "Microfone".into(),
                samples: if self.keep {
                    input
                        .iter()
                        .map(|v| (v.clamp(-1., 1.) * 32767.) as i16)
                        .collect()
                } else {
                    vec![]
                },
            },
        );
        Ok(())
    }
    pub fn find<'a>(&'a self, q: &str) -> impl Iterator<Item = &'a Entry> {
        let query = q.to_lowercase();
        self.entries.iter().filter(move |e| {
            e.appointment.to_lowercase().contains(&query)
                || e.title.to_lowercase().contains(&query)
                || e.notes.to_lowercase().contains(&query)
                || e.summary.to_lowercase().contains(&query)
                || e.turns.to_lowercase().contains(&query)
                || e.text.to_lowercase().contains(&query)
                || e.mode.to_lowercase().contains(&query)
        })
    }
    pub fn export(&self) -> String {
        self.entries
            .iter()
            .map(|e| {
                if !e.is_meeting() {
                    format!("{} · {}\n{}\n", e.time, e.mode, e.text)
                } else {
                    format!(
                        "{} · Reunião\n{}\n{}\n{}\n",
                        if e.title.is_empty() {
                            e.time.clone()
                        } else {
                            format!("{} • {}", e.title, e.time)
                        },
                        e.summary,
                        e.notes,
                        e.turns
                    )
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
    pub fn load(dir: &Path) -> Result<Self, String> {
        match fs::read(dir.join("dados.json")) {
            Ok(buf) => serde_json::from_slice(&buf).map_err(|e| e.to_string()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.to_string()),
        }
    }
    pub fn save(&self, dir: &Path) -> Result<(), String> {
        fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!("{}.tmp", std::process::id()));
        let mut opts = fs::OpenOptions::new();
        #[cfg(unix)]
        {
            #[cfg(unix)]
            use std::os::unix::fs::OpenOptionsExt;
            opts.mode(0o600);
        }
        let mut file = opts
            .create(true)
            .write(true)
            .truncate(true)
            .open(&tmp)
            .map_err(|e| e.to_string())?;
        let mut writer = std::io::BufWriter::new(&mut file);
        serde_json::to_writer(&mut writer, self).map_err(|e| e.to_string())?;
        writer.flush().map_err(|e| e.to_string())?;
        fs::rename(tmp, dir.join("dados.json")).map_err(|e| e.to_string())
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Context {
    pub speakers: bool,
    pub rules: String,
    pub order: Vec<String>,
    pub english: bool,
    pub ai: bool,
    pub prompt: String,
    pub tone: String,
    pub meeting_template: String,
    pub live: bool,
    pub restore: bool,
    pub delay: u64,
}
impl Context {
    pub fn normalize_modes(&mut self) {
        let mut active = std::collections::HashSet::new();
        self.order
            .retain(|v| MODES.contains(&v.as_str()) && active.insert(v.clone()));
        for m in MODES {
            if !active.contains(m) {
                self.order.push(m.into())
            }
        }
    }
    pub fn mode_for(&self, app: &str, default: &str) -> String {
        self.rules
            .lines()
            .filter_map(|line| line.split_once("=>"))
            .find(|(k, v)| !app.is_empty() && k.trim() == app && MODES.contains(&v.trim()))
            .map_or(default, |(_, v)| v.trim())
            .to_owned()
    }
    pub fn language(&self, l: &str) -> String {
        if self.english {
            format!("translate:{l}")
        } else {
            l.into()
        }
    }
}
pub fn turns(a: &str, b: &str, mic: &str, system: &str) -> String {
    [(a, mic), (b, system)]
        .into_iter()
        .filter(|(_, t)| !t.trim().is_empty())
        .map(|(name, text)| format!("{name}: {}", text.trim()))
        .collect::<Vec<_>>()
        .join("\n")
}
pub fn rewritten(original: &str, output: &str) -> bool {
    !output.trim().is_empty() && !output.split_whitespace().eq(original.split_whitespace())
}

impl Data {
    pub fn fixture_session(&mut self, meeting: bool) -> Self {
        let entries = std::mem::take(&mut self.entries);
        let original = self.clone();
        self.entries = entries;
        self.meeting = meeting;
        self.context.live = true;
        self.history = true;
        self.paste = false;
        self.mode = self
            .context
            .mode_for("org.vozcapital.SyntheticEditor", &self.mode);
        original
    }
    pub fn restore_session(&mut self, mut original: Self) {
        original.entries = std::mem::take(&mut self.entries);
        *self = original;
    }
}

pub mod canvas;
pub use canvas::Canvas;

impl Entry {
    // Keep the input and the previous manual summary together while local
    // generation runs so a late response cannot overwrite intervening edits.
    pub fn meeting_snapshot(&self) -> (String, String, String) {
        (self.turns.clone(), self.notes.clone(), self.summary.clone())
    }
    pub fn accept_summary(
        &mut self,
        request: &(String, String, String),
        reply: &str,
    ) -> Result<(), String> {
        if (&self.turns, &self.notes, &self.summary) != (&request.0, &request.1, &request.2) {
            return Err(
                "A reunião mudou durante o processamento. O texto atual foi mantido.".into(),
            );
        }
        if !rewritten(&request.0, reply) {
            return Err("Nenhum resumo novo. Mantive o texto atual.".into());
        }
        self.summary = reply.trim().to_owned();
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Capture {
    #[default]
    Dictation,
    Meeting(bool),
}
impl Capture {
    pub fn begin(meeting: bool, allow: &mut bool) -> Self {
        let consent = std::mem::take(allow);
        if meeting {
            Self::Meeting(consent)
        } else {
            Self::Dictation
        }
    }
    pub fn source(self) -> &'static str {
        match self {
            Self::Meeting(_) => "Reunião",
            Self::Dictation => "Microfone",
        }
    }
}
impl Entry {
    pub fn is_meeting(&self) -> bool {
        self.source == "Reunião" || !self.turns.trim().is_empty()
    }
}

impl Entry {
    pub fn rename_speaker(&mut self, old: &str, new: &str) -> Result<(), String> {
        let clean = new.trim();
        if clean.is_empty() || clean.contains([':', '\n', '\r']) {
            return Err("Informe um nome sem dois-pontos ou quebras de linha.".into());
        }
        let name = old.trim();
        if clean.contains(['[', ']']) || !self.turns.lines().any(|l| speaker(l) == Some(name)) {
            return Err("Fonte ausente ou nome inválido.".into());
        }
        self.turns = self
            .turns
            .split_inclusive('\n')
            .map(|line| {
                if speaker(line) == Some(name) {
                    format!("{clean}{}", &line[name.len()..])
                } else {
                    line.into()
                }
            })
            .collect();
        self.text = self.turns.clone();
        Ok(())
    }
}

mod agenda;
pub use agenda::*;

pub fn speaker(line: &str) -> Option<&str> {
    let (head, _) = line
        .split_once("]:")
        .and_then(|(p, _)| p.rsplit_once(" ["))
        .or_else(|| line.split_once(':'))?;
    Some(head)
}
pub fn references(raw: &str, turns: &str) -> String {
    if turns.trim().is_empty() || turns.trim() == raw.trim() {
        raw.to_owned()
    } else {
        format!("{turns}\n\nTexto integral por fonte\n{raw}")
    }
}
pub fn join_turns(first: &str, second: &str) -> Result<String, String> {
    let parse = |line: &str| -> Option<(String, String, String, String)> {
        let (head, t) = line.split_once("]:")?;
        let (who, time) = head.rsplit_once(" [")?;
        let (a, b) = time.split_once('–')?;
        Some((who.into(), a.into(), b.into(), t.trim().into()))
    };
    match (parse(first), parse(second)) {
        (Some((who, a, _, ta)), Some((other, _, b, tb))) if who == other => {
            Ok(format!("{who} [{a}–{b}]: {ta} {tb}"))
        }
        (None, None) if !second.contains(':') => Ok(format!("{first} {}", second.trim())),
        _ => Err("Agrupe os dois turnos na mesma pessoa e fonte antes de unir.".into()),
    }
}
