use super::*;
use vozcapital::{turns, Context};

pub fn llm() -> PathBuf {
    resource("VOZ_LLM", "llm")
}
pub struct SummaryTask {
    pub id: i64,
    pub before: (String, String, String),
    pub stop: Arc<AtomicBool>,
    pub response: mpsc::Receiver<Result<String, String>>,
}
#[derive(Default)]
pub struct Studio {
    pub selected: Option<Appointment>,
    pub speaker: String,
    pub previous_speaker: String,
    pub summary_task: Option<SummaryTask>,
    pub preferences: Option<Data>,
    pub system: Option<voz_engine::SystemRecorder>,
    pub system_audio: Vec<f32>,
    pub capture_system: bool,
    pub paused: bool,
    pub notes: String,
    pub preview: String,
    pub next: Option<Instant>,
    pub worker: Option<(Arc<AtomicBool>, mpsc::Receiver<Result<String, String>>)>,
    pub application: String,
    pub search: String,

    pub synthetic: Option<(Vec<f32>, Vec<f32>)>,
    pub clipboard: Option<mac::Restore>,
}
#[derive(Default)]
pub struct Output {
    pub labeled: String,
    pub original: String,
    pub formatted: String,
    pub warning: String,
}
pub fn infer(
    samples: &[f32],
    external: &[f32],
    lang: &str,
    words: &str,
    context: &Context,
    meeting: bool,
    cancel: &AtomicBool,
) -> Result<Output, String> {
    let recognize =
        |input: &[f32]| voz_engine::transcribe_cancelable(&model(), input, lang, words, cancel);
    let mic = recognize(samples);
    if cancel.load(Ordering::Acquire) {
        return Err("Cancelado".into());
    }
    let original = if meeting {
        let system = if external.is_empty() {
            String::new()
        } else {
            match recognize(external) {
                Ok(t) => t,
                Err(e) if e.contains("Nenhuma fala") && mic.is_ok() => String::new(),
                Err(e) => return Err(e),
            }
        };
        let local = match mic {
            Ok(t) => t,
            Err(_) if !system.is_empty() => String::new(),
            Err(e) => return Err(e),
        };
        turns("Microfone", "Sistema", &local, &system)
    } else {
        mic?
    };
    let mut out = Output {
        original,
        ..Default::default()
    };
    if meeting && context.speakers {
        let mut labels = Vec::new();
        for (name, input) in [("Microfone", samples), ("Sistema", external)] {
            if input.is_empty() {
                continue;
            }
            let original = out
                .original
                .lines()
                .find(|line| line.starts_with(&format!("{name}:")))
                .unwrap_or_default();
            let mut rendered = Vec::new();
            let mut partial = false;
            for (a, b, n) in voz_engine::diarize(input) {
                if cancel.load(Ordering::Acquire) {
                    return Err("Cancelado".into());
                }
                if let Some(part) = input.get(a..b) {
                    if let Ok(t) = recognize(part).and_then(|v| {
                        if v.trim().is_empty() {
                            Err("Vazio".into())
                        } else {
                            Ok(v)
                        }
                    }) {
                        rendered.push(format!(
                            "{name} • Pessoa {n} [{:02}:{:02}–{:02}:{:02}]: {}",
                            a / 960000,
                            a / 16000 % 60,
                            b / 960000,
                            b / 16000 % 60,
                            t.trim()
                        ));
                    } else {
                        partial = true;
                    }
                } else {
                    partial = true;
                }
            }
            if partial && !rendered.is_empty() && !original.is_empty() {
                rendered.push(original.to_string());
            }
            if rendered.is_empty() {
                if !original.is_empty() {
                    labels.push(original.to_owned())
                }
            } else {
                labels.extend(rendered);
            }
        }
        out.labeled = labels.join("\n");
    }
    if meeting || context.ai {
        let task = if meeting {
            if context.meeting_template.trim().is_empty() {
                "Resuma a reunião em português e liste decisões e próximos passos."
            } else {
                &context.meeting_template
            }
        } else {
            &context.prompt
        };
        let instruction = format!(
            "{}\nTom: {}. Responda somente com o resultado em português.",
            task, context.tone
        );
        let basis = if meeting {
            vozcapital::references(&out.original, &out.labeled)
        } else {
            out.original.clone()
        };
        match voz_engine::rewrite(&llm(), &basis, &instruction, cancel) {
            Ok(t) if meeting => out.formatted = crate::ancoras::resumo(&basis, &t),
            Ok(t) if vozcapital::rewritten(&out.original, &t) => out.formatted = t,
            Ok(_) => out.warning = "O modelo repetiu a entrada. Original preservado.".into(),
            _ => out.warning = "IA local indisponível. Transcrição original preservada.".into(),
        }
    }
    if meeting && out.formatted.is_empty() && !cancel.load(Ordering::Acquire) {
        out.formatted =
            crate::ancoras::resumo(&vozcapital::references(&out.original, &out.labeled), "");
    }
    Ok(out)
}
impl App {
    pub fn pause_session(&mut self) {
        self.studio.paused = !self.studio.paused;
        if let Some(r) = &self.rec {
            r.pause(self.studio.paused)
        }
        if let Some(r) = &self.studio.system {
            r.pause(self.studio.paused)
        }
    }
    pub fn preview_tick(&mut self) {
        if let Some((_, rx)) = &self.studio.worker {
            match rx.try_recv() {
                Ok(Ok(t)) => {
                    #[cfg(target_os = "macos")]
                    if self.phase == Phase::Listening
                        && !self.studio.paused
                        && self.db.paste
                        && !t.trim().is_empty()
                        && self.live_error.is_empty()
                    {
                        if let Some(dest) = &mut self.destination {
                            if !dest.native() && !dest.pending(){if let Err(e) = dest.preview(&t) {
                                self.live_error = e;
                            }}
                        }
                    }
                    self.studio.preview = t;
                }
                Err(mpsc::TryRecvError::Empty) => return,
                _ => (),
            }
            self.studio.worker = None;
        }
        if self.phase != Phase::Listening
            || self.studio.paused
            || !(self.db.context.live
                || (cfg!(target_os = "macos")
                    && self.db.paste
                    && self.target > 0
                    && self.target != std::process::id() as i32))
            || self.studio.next.is_some_and(|t| t > Instant::now())
        {
            return;
        }
        self.studio.next =
            Some(Instant::now() + Duration::from_millis(if self.target > 0 { 1100 } else { 5000 }));
        let audio = if let Some((a, _)) = &self.studio.synthetic {
            a.clone()
        } else if let Some(r) = &self.rec {
            r.snapshot().unwrap_or_default()
        } else {
            return;
        };
        if audio.len() < 16000 {
            return;
        }
        let (tx, rx) = mpsc::channel();
        let token = Arc::new(AtomicBool::new(false));
        let lang = self.db.context.language(&self.db.lang);
        let words = self.db.words.clone();
        let all = cfg!(target_os = "macos")
            && self.target > 0
            && self.target != std::process::id() as i32
            && self.db.paste
            && self.live_error.is_empty();
        self.studio.worker = Some((token.clone(), rx));
        std::thread::spawn(move || {
            let slice = if all {
                &audio[..]
            } else {
                &audio[audio.len().saturating_sub(16_000 * 20)..]
            };
            let _ = tx.send(voz_engine::transcribe_cancelable(
                &model(),
                slice,
                &lang,
                &words,
                &token,
            ));
        });
    }
    pub fn stop_preview(&mut self) {
        if let Some((token, rx)) = self.studio.worker.take() {
            token.store(true, Ordering::Release);
            let _ = rx.recv();
        }
        self.studio.preview.clear();
        self.studio.next = None;
    }
    pub fn summary_tick(&mut self) {
        let Some(run) = &self.studio.summary_task else {
            return;
        };
        let answer = match run.response.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("Geração interrompida.".to_owned()),
            Ok(text) => text,
        };
        self.notice = if run.stop.load(Ordering::Acquire) {
            "Geração cancelada.".into()
        } else if let Some(e) = self.db.entries.iter_mut().find(|e| e.id == run.id) {
            match answer.and_then(|t| {
                e.accept_summary(
                    &run.before,
                    &crate::ancoras::resumo(&vozcapital::references(&e.raw, &run.before.0), &t),
                )
            }) {
                Ok(()) => {
                    self.dirty = true;
                    "Resumo atualizado no Mac.".into()
                }
                Err(err) => err,
            }
        } else {
            "A reunião foi removida.".into()
        };
        self.studio.summary_task = None;
    }
    fn calendar_page(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui
                .add_enabled(
                    self.phase == Phase::Idle,
                    egui::Button::new("Importar agenda ICS…"),
                )
                .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter("Agenda", &["ics"])
                    .pick_file()
                {
                    match std::fs::metadata(&path)
                        .map_err(|e| e.to_string())
                        .and_then(|m| {
                            if m.len() > 2_000_000 {
                                return Err("Arquivo maior que 2 MB.".into());
                            }
                            agenda(&std::fs::read_to_string(path).map_err(|e| e.to_string())?)
                        }) {
                        Ok(mut events) => {
                            events.retain(|e| e.utc >= chrono::Utc::now().timestamp());
                            self.db.appointments = events;
                            self.studio.selected = None;
                            self.dirty = true;
                            self.notice = format!(
                                "{} eventos futuros • lembretes desativados",
                                self.db.appointments.len()
                            );
                        }
                        Err(e) => self.notice = e,
                    }
                }
            }
            if let Some(v) = &self.studio.selected {
                ui.label(v.display());
                if self.phase == Phase::Idle && ui.button("Desvincular").clicked() {
                    self.studio.selected = None;
                }
            }
        });
        if !self.db.appointments.is_empty() {
            ui.collapsing("Próximos compromissos • hora local",|ui|{
                ui.label("Lembrete cinco minutos antes, somente com o app aberto. Sem expansão de recorrências.");
                for event in self.db.appointments.iter_mut().filter(|e|e.utc>=chrono::Utc::now().timestamp()){
                    ui.horizontal_wrapped(|ui|{
                        if ui.add_enabled(self.phase==Phase::Idle,egui::Button::new("Vincular")).clicked(){self.studio.selected=Some(event.clone());}
                        self.dirty|=ui.checkbox(&mut event.remind,"Lembrar").changed();
                        ui.label(event.display());
                    });
                }
                if ui.add_enabled(self.phase==Phase::Idle,egui::Button::new("Remover agenda importada")).clicked(){self.db.appointments.clear();self.studio.selected=None;self.dirty=true;}
            });
        }
    }
    pub fn studio_page(&mut self, ui: &mut egui::Ui) {
        ui.add_enabled_ui(self.phase == Phase::Idle, |ui| {
            ui.horizontal(|ui| {
                if ui.selectable_label(self.db.meeting, "Reunião").clicked() {
                    self.db.meeting = true;
                    self.dirty = true;
                }
                if ui.selectable_label(!self.db.meeting, "Ditado").clicked() {
                    self.db.meeting = false;
                    self.dirty = true;
                }
            })
        });
        if let Some(e) = self
            .db
            .entries
            .iter()
            .find(|e| self.expanded == Some(e.id) && e.is_meeting() && !e.labeled.is_empty())
        {
            card(ui).show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.strong("Turnos estimados");
                    metadata(ui, "Revisar nas reuniões salvas");
                });
                if !e.appointment.is_empty() {
                    ui.strong(&e.appointment);
                }
                if !e.summary.is_empty() {
                    let (summary, _) = e
                        .summary
                        .split_once("Referências literais por fonte")
                        .unwrap_or((&e.summary, ""));
                    ui.label(summary.trim());
                    ui.separator();
                }
                for line in e.turns.lines().take(6) {
                    if let Some((label, speech)) = line.split_once("]:") {
                        ui.horizontal_wrapped(|ui| {
                            let shade = if label.contains("Pessoa 2") {
                                Color32::from_rgb(222, 155, 100)
                            } else if label.starts_with("Sistema") {
                                Color32::from_rgb(119, 182, 230)
                            } else {
                                ACCENT
                            };
                            ui.label(
                                RichText::new(format!("{label}]"))
                                    .color(if self.db.dark { shade } else { INK })
                                    .strong(),
                            );
                            ui.label(speech.trim());
                        });
                    } else {
                        ui.label(line);
                    }
                }
            });
        }
        self.calendar_page(ui);
        self.dirty |= ui
            .add_enabled(
                self.phase == Phase::Idle,
                egui::Checkbox::new(
                    &mut self.db.context.speakers,
                    "Agrupar vozes por turnos • estimativa local",
                ),
            )
            .changed();
        metadata(ui,"Os números de pessoa são estimativas independentes por fonte. Revise as divisões e os nomes.");
        if self.phase == Phase::Idle && ui.button("Importar arquivo de reunião…").clicked() {
            if let Some(path) = rfd::FileDialog::new().pick_file() {
                self.process(read_audio(&path), "Reunião".into(), 0);
            }
        }
        ui.add_enabled(
            self.phase == Phase::Idle && self.db.meeting,
            egui::Checkbox::new(
                &mut self.studio.capture_system,
                "Incluir áudio do sistema nesta sessão",
            ),
        );
        metadata(
            ui,
            if cfg!(target_os = "macos") {
                "O macOS pode solicitar permissão. Obtenha o consentimento dos participantes."
            } else {
                "Requer uma fonte de monitor ou loopback compatível. Obtenha o consentimento dos participantes."
            },
        );
        self.dirty |= ui
            .checkbox(
                &mut self.db.context.live,
                "Mostrar prévia interna mesmo sem inserção",
            )
            .changed();
        ui.horizontal_wrapped(|ui| {
            if self.phase == Phase::Idle {
                if ui.button("Iniciar reunião").clicked() {
                    self.db.meeting = true;
                    self.toggle();
                }
                if ui.button("Importar duas fontes…").clicked() {
                    let pick = |name: &str| rfd::FileDialog::new().set_title(name).pick_file();
                    if let Some(a) = pick("Microfone") {
                        if let Some(b) = pick("Sistema") {
                            match read_audio(&b) {
                                Ok(t) => {
                                    self.studio.system_audio = t;
                                    self.process(read_audio(&a), "Reunião".into(), 0)
                                }
                                Err(e) => self.notice = e,
                            }
                        }
                    }
                }
            } else if self.phase == Phase::Listening {
                if ui
                    .button(if self.studio.paused {
                        "Retomar"
                    } else {
                        "Pausar"
                    })
                    .clicked()
                {
                    self.pause_session();
                }
                if ui.button("Concluir").clicked() {
                    self.toggle()
                }
            }
            if self.phase != Phase::Idle && ui.button("Cancelar").clicked() {
                self.request_cancel()
            }
        });
        if !self.studio.preview.is_empty() {
            card(ui).show(ui, |ui| {
                ui.label(&self.studio.preview);
            });
        }
        if self.phase == Phase::Listening {
            card(ui).show(ui, |ui| {
                if let Some(rec) = &self.rec {
                    ui.label("Microfone");
                    ui.add(
                        egui::ProgressBar::new(rec.level().clamp(0., 1.).sqrt())
                            .fill(ACCENT)
                            .desired_width(ui.available_width()),
                    );
                }
                if let Some(rec) = &self.studio.system {
                    ui.label("Sistema");
                    ui.add(
                        egui::ProgressBar::new(rec.level().clamp(0., 1.).sqrt())
                            .fill(Color32::from_rgb(91, 166, 245))
                            .desired_width(ui.available_width()),
                    );
                }
            });
        }
        ui.horizontal(|ui| {
            ui.heading("Notas da sessão");
            if !self.studio.notes.is_empty() {
                if ui.button("Exportar notas").clicked() {
                    self.notice = save_file("Notas.txt", self.studio.notes.as_bytes());
                }
            }
        });
        ui.add(
            egui::TextEdit::multiline(&mut self.studio.notes)
                .desired_rows(4)
                .desired_width(f32::INFINITY),
        );
        ui.heading("Modelo de resumo");
        ui.horizontal_wrapped(|ui| {
            for (name, prompt) in [
                ("Resumo", "Resuma os temas e decisões da reunião."),
                (
                    "E-mail de acompanhamento",
                    "Escreva um e-mail de acompanhamento com as decisões da reunião.",
                ),
                (
                    "Ações",
                    "Liste somente ações, responsáveis e prazos mencionados.",
                ),
            ] {
                if ui.button(name).clicked() {
                    self.db.context.meeting_template = prompt.into();
                    self.dirty = true;
                }
            }
        });
        self.dirty |= ui
            .text_edit_multiline(&mut self.db.context.meeting_template)
            .changed();
        ui.separator();
        ui.heading("Reuniões salvas");
        ui.add(
            egui::TextEdit::singleline(&mut self.query)
                .hint_text("Buscar nas notas, resumo ou falas"),
        );
        let q = self.query.to_lowercase();
        let mut export = None;
        let mut request = None;
        if let Some(task) = &self.studio.summary_task {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Aplicando o modelo de resumo local…");
                if ui.button("Cancelar resumo").clicked() {
                    task.stop.store(true, Ordering::Release);
                }
            });
        }
        for e in self.db.entries.iter_mut().filter(|e| {
            e.is_meeting()
                && [&e.title, &e.turns, &e.notes, &e.summary, &e.time]
                    .iter()
                    .any(|v| v.to_lowercase().contains(&q))
        }) {
            ui.push_id(e.id, |ui| {
                egui::CollapsingHeader::new(if e.title.trim().is_empty() {
                    e.time.clone()
                } else {
                    format!("{}   ·   {}", e.title, e.time)
                })
                .id_salt("meeting-details")
                .default_open(self.expanded == Some(e.id))
                .show(ui, |ui| {
                    self.dirty |= ui
                        .add(
                            egui::TextEdit::singleline(&mut e.title)
                                .hint_text("Título da reunião")
                                .desired_width(f32::INFINITY),
                        )
                        .changed();
                    ui.horizontal_wrapped(|ui| {
                        egui::ComboBox::from_id_salt("speaker")
                            .selected_text(if self.studio.previous_speaker.is_empty() {
                                "Fonte"
                            } else {
                                &self.studio.previous_speaker
                            })
                            .show_ui(ui, |ui| {
                                for name in e
                                    .turns
                                    .lines()
                                    .filter_map(vozcapital::speaker)
                                    .collect::<std::collections::BTreeSet<_>>()
                                {
                                    ui.selectable_value(
                                        &mut self.studio.previous_speaker,
                                        name.into(),
                                        name,
                                    );
                                }
                            });
                        ui.add(
                            egui::TextEdit::singleline(&mut self.studio.speaker)
                                .hint_text("Nome do participante")
                                .desired_width(155.),
                        );
                        if ui.button("Renomear fonte").clicked() {
                            match e
                                .rename_speaker(&self.studio.previous_speaker, &self.studio.speaker)
                            {
                                Ok(()) => {
                                    self.dirty = true;
                                    self.studio.previous_speaker.clear();
                                    self.studio.speaker.clear();
                                }
                                Err(err) => self.notice = err,
                            }
                        }
                    });
                    if !e.appointment.is_empty() {
                        ui.label(&e.appointment);
                    }
                    ui.collapsing("Texto original por fonte", |ui| {
                        ui.label(&e.raw);
                    });
                    if !e.labeled.is_empty() && ui.button("Recuperar turnos estimados").clicked() {
                        e.turns = e.labeled.clone();
                        self.dirty = true;
                    }
                    if !e.labeled.is_empty() {
                        ui.collapsing("Turnos estimados • agrupar ou corrigir", |ui| {
                            let mut rows: Vec<String> =
                                e.turns.lines().map(str::to_owned).collect();
                            let mut merge = None;
                            for (i, line) in rows.iter_mut().enumerate() {
                                ui.push_id(i, |ui| {
                                    ui.horizontal_wrapped(|ui| {
                                        if let Some((prefix, t)) = line
                                            .split_once(':')
                                            .filter(|(p, _)| p.contains('['))
                                            .and_then(|_| line.split_once("]:"))
                                        {
                                            let prefix = prefix.to_owned();
                                            let mut tx = t.trim().to_owned();
                                            if let Some((person, clock)) = prefix.rsplit_once(" [")
                                            {
                                                let (src, name) = person
                                                    .split_once(" • ")
                                                    .unwrap_or(("", person));
                                                let mut tag = name.to_owned();
                                                ui.label(format!("{src}   [{clock}]"));
                                                let mut changed = ui
                                                    .add(
                                                        egui::TextEdit::singleline(&mut tag)
                                                            .desired_width(110.),
                                                    )
                                                    .changed();
                                                for g in ["1", "2", "3"] {
                                                    if ui.small_button(g).clicked() {
                                                        tag = format!("Pessoa {g}");
                                                        changed = true;
                                                    }
                                                }
                                                let edit =
                                                    ui.text_edit_singleline(&mut tx).changed();
                                                if edit || changed {
                                                    let safe =
                                                        tag.trim().replace([':', '[', ']'], "");
                                                    let label = if safe.is_empty() {
                                                        person.into()
                                                    } else if src.is_empty() {
                                                        safe
                                                    } else {
                                                        format!("{src} • {safe}")
                                                    };
                                                    *line = format!("{label} [{clock}]: {tx}");
                                                }
                                            }
                                        } else {
                                            ui.text_edit_singleline(line);
                                        }
                                        if i > 0 && ui.button("Unir ao anterior").clicked() {
                                            merge = Some(i);
                                        }
                                    });
                                });
                            }
                            if let Some(i) = merge {
                                match vozcapital::join_turns(&rows[i - 1], &rows[i]) {
                                    Ok(row) => {
                                        rows[i - 1] = row;
                                        rows.remove(i);
                                    }
                                    Err(err) => self.notice = err,
                                }
                            }
                            let new = rows.join("\n");
                            if new != e.turns {
                                e.turns = new;
                                self.dirty = true;
                            }
                        });
                    }
                    ui.label("Transcrição por fonte • edite os nomes e o texto");
                    if e.labeled.is_empty() {
                        self.dirty |= ui.text_edit_multiline(&mut e.turns).changed();
                    } else {
                        ui.label(&e.turns);
                    }
                    if e.text != e.turns {
                        e.text = e.turns.clone();
                        self.dirty = true;
                    }
                    if ui.button("Copiar transcrição").clicked() {
                        mac::copy(&e.turns);
                    }
                    ui.label("Notas");
                    self.dirty |= ui.text_edit_multiline(&mut e.notes).changed();
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Resumo");
                        if ui
                            .add_enabled(
                                self.phase == Phase::Idle
                                    && self.studio.summary_task.is_none()
                                    && !self.locked,
                                egui::Button::new("Gerar com o modelo acima"),
                            )
                            .clicked()
                        {
                            request = Some((e.id, e.meeting_snapshot()));
                        }
                        if !e.summary.is_empty() && ui.button("Copiar resumo").clicked() {
                            mac::copy(&e.summary);
                        }
                    });
                    self.dirty |= ui.text_edit_multiline(&mut e.summary).changed();
                    if ui.button("Exportar reunião").clicked() {
                        export = Some(format!(
                            "{}\n\n{}\n\n{}\n\n{}",
                            format!("{}  {}  {}", e.title, e.time, e.appointment),
                            e.summary,
                            e.notes,
                            e.turns
                        ));
                    }
                });
            });
        }
        if let Some((id, before)) = request {
            let source = self
                .db
                .entries
                .iter()
                .find(|e| e.id == id)
                .map(|e| vozcapital::references(&e.raw, &before.0))
                .unwrap_or_else(|| before.0.clone());
            let text = if before.1.trim().is_empty() {
                source.clone()
            } else {
                format!("{}\nNotas: {}", source, before.1)
            };
            let task = match self.db.context.meeting_template.trim() {
                "" => "Resuma as decisões e temas em português.",
                v => v,
            }
            .to_owned();
            let (tx, response) = mpsc::channel();
            let stop = Arc::new(AtomicBool::new(false));
            self.studio.summary_task = Some(SummaryTask {
                id,
                before,
                stop: stop.clone(),
                response,
            });
            std::thread::spawn(move || {
                let _ = tx.send(voz_engine::rewrite(&llm(), &text, &task, &stop));
            });
        }
        if let Some(t) = export {
            self.notice = save_file("Reunião.txt", t.as_bytes())
        }
    }
    pub fn contextual(&mut self, ui: &mut egui::Ui) {
        let c = &mut self.db.context;
        ui.horizontal(|ui| {
            ui.label(
                if llm().join("model.gguf").is_file() && llm().join("tokenizer.json").is_file() {
                    "● Qwen2.5  •  local"
                } else {
                    "Modelo Qwen ausente"
                },
            );
            if ui.button("Ver arquivos do modelo").clicked() {
                open_path(&llm());
            }
        });
        ui.heading("Processamento local");
        self.dirty |= ui
            .checkbox(&mut c.english, "Traduzir para inglês com Whisper")
            .changed();
        self.dirty |= ui
            .checkbox(&mut c.ai, "Reescrever o ditado com Qwen local")
            .changed();
        if c.ai {
            ui.label("Instrução de reescrita");
            ui.horizontal_wrapped(|ui| {
                for (name, task) in [
                    ("Formal", "Reescreva como mensagem profissional e curta."),
                    ("Direto", "Reduza a uma única frase objetiva."),
                    (
                        "Lista",
                        "Organize a fala em tópicos curtos sem acrescentar fatos.",
                    ),
                ] {
                    if ui.button(name).clicked() {
                        c.tone = name.into();
                        c.prompt = task.into();
                        self.dirty = true;
                    }
                }
            });
            self.dirty |= ui.text_edit_multiline(&mut c.prompt).changed();
            ui.label("Tom");
            self.dirty |= ui.text_edit_singleline(&mut c.tone).changed();
        }
        ui.collapsing("Ativação por aplicativo", |ui| {
            ui.label("Uma regra por linha • identificador do app => modo");
            self.dirty |= ui
                .add(
                    egui::TextEdit::multiline(&mut c.rules).hint_text("com.apple.TextEdit => Nota"),
                )
                .changed();
            ui.label(format!("Último destino: {}", self.studio.application));
        });
        ui.separator();
    }
}
