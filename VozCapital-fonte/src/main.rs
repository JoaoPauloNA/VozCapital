#![allow(deprecated, unexpected_cfgs)]
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
mod ancoras;
mod cli;
mod draw;
#[cfg(target_os = "macos")]
mod delivery;
#[cfg(target_os = "macos")]
mod native_text;
#[cfg(target_os = "macos")]
use delivery::{Outcome, Sample, Step};
#[cfg(target_os = "macos")]
mod live;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
mod permission;
#[cfg(target_os="macos")]
mod codex_probe;
#[cfg(target_os="macos")]
mod electron;
#[cfg(target_os = "macos")]
fn codex_panel(ui: &mut egui::Ui) -> bool {
    const ID: &str = "com.openai.codex";
    let key = egui::Id::new("codex-trust");
    let cached = ui
        .ctx()
        .data(|d| d.get_temp::<(Instant, Result<bool, String>)>(key));
    let mut state = match cached {
        Some((t, v)) if t.elapsed() < Duration::from_secs(2) => v,
        _ => {
            let v = permission::status(ID);
            ui.ctx()
                .data_mut(|d| d.insert_temp(key, (Instant::now(), v.clone())));
            v
        }
    };
    ui.horizontal_wrapped(|ui| {
        if !matches!(state, Ok(true)) && ui.button("Autorizar ChatGPT / Codex").clicked() {
            state = permission::request(ID);
            ui.ctx()
                .data_mut(|d| d.insert_temp(key, (Instant::now(), state.clone())));
        }
        ui.label(match &state {
            Ok(true) => "Codex • autorização confirmada. Confira a inserção na caixa de mensagem.",
            Ok(false) => "Apenas a prévia local está disponível para o Codex. O macOS ainda não confirmou o acesso desta cópia.",
            Err(e) => e.as_str(),
        });
    });
    if !matches!(state,Ok(true)) {
        ui.label("Após Autorizar, abra Privacidade e Segurança → Ignorar Proteção do Sistema e dos Apps → Adicionar (+) → Solicitações recentes → VozCapital.");
        ui.label("Em Escolher apps, selecione somente ChatGPT / Codex. Volte à mesma cópia do VozCapital para conferir.");
    }
    matches!(state, Ok(true))
}

#[cfg(target_os = "macos")]
fn privacy_settings(ui:&mut egui::Ui){
    // Only use the root of the privacy pane. There is no verified public
    // fragment for the OS-specific application selection sheet.
    if ui.button("Abrir Privacidade e Segurança").clicked(){
        let _=Command::new("open")
            .arg("x-apple.systempreferences:com.apple.settings.PrivacySecurity.extension")
            .spawn();
    }
}

#[cfg(not(target_os = "macos"))]
#[path = "platform.rs"]
mod mac;
mod studio;
use eframe::egui::{self, Color32, RichText, Vec2};
use std::{
    path::PathBuf,
    process::Command,
    sync::mpsc,
    time::{Duration, Instant},
};
use voz_engine::{read_audio, transcribe, Recorder};
use vozcapital::*;

fn resource(key: &str, name: &str) -> PathBuf {
    if let Some(dir) = std::env::var_os(key) {
        return PathBuf::from(dir);
    }
    let exe = std::env::current_exe().expect("Executável não localizado");
    let parent = exe.parent().unwrap();
    if cfg!(target_os = "macos") {
        return parent.join("../Resources").join(name);
    }
    let local = parent.join(name);
    if local.is_dir() {
        return local;
    }
    parent
        .join("../VozCapital.app/Contents/Resources")
        .join(name)
}
fn model() -> PathBuf {
    resource("VOZ_MODEL", "model")
}
fn folder() -> PathBuf {
    std::env::var_os("VOZ_DATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            #[cfg(target_os = "windows")]
            let base = std::env::var_os("LOCALAPPDATA")
                .or_else(|| std::env::var_os("APPDATA"))
                .map(PathBuf::from);
            #[cfg(target_os = "linux")]
            let base = std::env::var_os("XDG_DATA_HOME")
                .map(PathBuf::from)
                .or_else(|| {
                    std::env::var_os("HOME").map(|v| PathBuf::from(v).join(".local/share"))
                });
            #[cfg(target_os = "macos")]
            let base = std::env::var_os("HOME")
                .map(|v| PathBuf::from(v).join("Library/Application Support"));
            base.expect("Defina VOZ_DATA para o diretório de dados")
                .join("VozCapital")
        })
}
fn main() -> eframe::Result {
    #[cfg(target_os="macos")]
    if codex_probe::dispatch(){return Ok(())}
    #[cfg(target_os = "macos")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|x| x == "--self-test-field")
    {
        let file = std::env::args_os()
            .nth(2)
            .expect("Forneça o WAV sintético.");
        if let Err(error) = mac::synthetic_editor(std::path::Path::new(&file), &model()) {
            eprintln!("{error}");
            std::process::exit(1)
        }
        return Ok(());
    }
    if let Some(result) = cli::dispatch() {
        return result;
    }
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.first().is_some_and(|a| a == "--check") {
        for f in ["config.json", "model.safetensors", "tokenizer.json"] {
            assert!(model().join(f).is_file())
        }
        println!("VozCapital · modelo local disponível");
        return Ok(());
    }
    if args.first().is_some_and(|a| a == "--transcribe") {
        let Some(path) = args.get(1) else {
            eprintln!("Informe um arquivo WAV.");
            std::process::exit(2)
        };
        let result =
            read_audio(std::path::Path::new(path)).and_then(|a| transcribe(&model(), &a, "pt", ""));
        match result {
            Ok(t) => println!("{t}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1)
            }
        }
        return Ok(());
    }
    mac::prepare_documents();
    let _guard = cli::lock_data().unwrap_or_else(|err| {
        eprintln!("{err}");
        std::process::exit(2)
    });
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([975., 710.])
            .with_min_inner_size([790., 555.]),
        ..Default::default()
    };
    eframe::run_native(
        "VozCapital",
        options,
        Box::new(move |cc| {
            let mut app = App::new(cc);
            if args.first().is_some_and(|a| a == "--fixture")
                && std::env::var_os("VOZ_DATA").is_some()
            {
                if let Some(path) = args.get(1) {
                    let a = read_audio(std::path::Path::new(path));
                    let image = args
                        .get(2)
                        .filter(|p| draw::picture(std::path::Path::new(p)));
                    let b = args
                        .get(2)
                        .filter(|_| image.is_none())
                        .map(|p| read_audio(std::path::Path::new(p)))
                        .unwrap_or(Ok(vec![]));
                    match (a, b) {
                        (Ok(a), Ok(b)) => {
                            app.studio.preferences = Some(app.db.fixture_session(!b.is_empty()));
                            app.studio.synthetic = Some((a, b));
                            if args
                                .get(3)
                                .is_some_and(|p| p.to_string_lossy().ends_with(".ics"))
                            {
                                app.db.meeting = true;
                                app.db.context.speakers = true;
                            }
                            app.phase = Phase::Listening;
                            app.target = 0;
                            app.studio.application = "org.vozcapital.SyntheticEditor".into();
                            app.page = if app.db.meeting { 6 } else { 0 };
                            if let Some(ics) = args
                                .get(3)
                                .filter(|f| f.to_string_lossy().ends_with(".ics"))
                            {
                                if let Ok(t) = std::fs::read_to_string(ics) {
                                    if let Ok(rows) = agenda(&t) {
                                        app.studio.selected = rows.first().cloned();
                                        app.db.appointments = rows;
                                    }
                                }
                            }
                            if let Some(p) = image {
                                match app.board.import(std::path::Path::new(p)) {
                                    Ok(()) => {
                                        app.board.wait_for_text();
                                        app.page = 7;
                                    }
                                    Err(error) => {
                                        app.studio.synthetic = None;
                                        app.phase.cancel();
                                        app.notice = error;
                                    }
                                }
                            }
                        }
                        _ => app.notice = "Falha no áudio sintético.".into(),
                    }
                }
            } else if let Some(path) = args.first().filter(|p| std::path::Path::new(p).is_file()) {
                app.open_media(std::path::Path::new(path));
            } else if args.first().is_some_and(|a| a == "--import") {
                if let Some(path) = args.get(1) {
                    app.open_media(std::path::Path::new(path));
                }
            }
            Ok(Box::new(app))
        }),
    )
}
const ACCENT: Color32 = Color32::from_rgb(80, 210, 185);
const INK: Color32 = Color32::from_rgb(10, 38, 37);
const PAGES: [&str; 10] = [
    "Início",
    "Ditado",
    "Histórico",
    "Vocabulário",
    "Modos",
    "Ajustes",
    "Reuniões",
    "Desenho",
    "Visual",
    "Privacidade",
];
const LANGS: [(&str, &str); 10] = [
    ("pt", "Português"),
    ("auto", "Automático"),
    ("en", "Inglês"),
    ("es", "Espanhol"),
    ("fr", "Francês"),
    ("de", "Alemão"),
    ("it", "Italiano"),
    ("ja", "Japonês"),
    ("zh", "Chinês"),
    ("ru", "Russo"),
];
fn primary(ui: &mut egui::Ui, t: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(t).color(INK).strong())
            .fill(ACCENT)
            .min_size(Vec2::new(95., 32.))
            .rounding(8.),
    )
    .clicked()
}
fn metadata(ui: &mut egui::Ui, text: impl Into<RichText>) {
    let color = if ui.visuals().dark_mode {
        Color32::from_rgb(181, 196, 215)
    } else {
        Color32::from_rgb(64, 75, 90)
    };
    ui.label(text.into().color(color));
}
fn card(ui: &egui::Ui) -> egui::Frame {
    egui::Frame::none()
        .fill(ui.visuals().faint_bg_color)
        .rounding(12.)
        .inner_margin(15.)
}
fn save_file(name: &str, content: &[u8]) -> String {
    match rfd::FileDialog::new().set_file_name(name).save_file() {
        Some(p) => match std::fs::write(p, content) {
            Ok(()) => "Exportado.".into(),
            Err(e) => e.to_string(),
        },
        None => String::new(),
    }
}
fn open_path(p: &std::path::Path) {
    let tool = if cfg!(target_os = "windows") {
        "explorer.exe"
    } else if cfg!(target_os = "linux") {
        "xdg-open"
    } else {
        "open"
    };
    let _ = Command::new(tool).arg(p).spawn();
}
#[cfg(not(target_os = "macos"))]
fn sound(_: &str) {}
#[cfg(target_os = "macos")]
fn sound(name: &str) {
    let _ = Command::new("/usr/bin/afplay")
        .arg(format!("/System/Library/Sounds/{name}.aiff"))
        .spawn();
}
struct Job {
    appointment: Option<Appointment>,
    cancel: Arc<AtomicBool>,
    rx: mpsc::Receiver<Result<(Vec<f32>, studio::Output), String>>,
    target: i32,
    source: String,
    settings: Data,
}
struct App {
    #[cfg(target_os = "macos")]
    destination: Option<mac::Session>,
    live_error: String,
    countdown: Option<Instant>,
    field_test: bool,
    key_active: bool,
    #[cfg(target_os = "macos")]
    sample: Option<(Instant, mac::Session, Sample)>,
    #[cfg(target_os = "macos")]
    delivery: delivery::Delivery,
    #[cfg(target_os="macos")]
    native_opt_in: bool,
    capture: Capture,
    settings_menu: bool,
    return_page: usize,
    board: draw::Board,
    studio: studio::Studio,
    db: Data,
    menu: mac::Menu,
    notice: String,
    page: usize,
    phase: Phase,
    rec: Option<Recorder>,
    start: Instant,
    target: i32,
    job: Option<Job>,
    query: String,
    expanded: Option<i64>,
    dirty: bool,
    inputs: Vec<String>,
    locked: bool,
    confirm: Option<i64>,
    playing: Option<(i64, mac::Playback)>,
    visible: bool,
    chooser: bool,
    last_label: String,
    discard: bool,
}
impl App {
    fn new(cc: &eframe::CreationContext) -> Self {
        #[allow(unused_mut)]
        let mut fonts = egui::FontDefinitions::default();
        #[cfg(target_os = "macos")]
        if let Ok(bytes) = std::fs::read("/System/Library/Fonts/Supplemental/Arial Unicode.ttf") {
            fonts
                .font_data
                .insert("extra".into(), egui::FontData::from_owned(bytes));
            fonts
                .families
                .get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .push("extra".into());
        }
        mac::watch(&cc.egui_ctx);
        mac::register_documents();
        cc.egui_ctx.set_fonts(fonts);
        let (mut menu, mut notice) = unsafe { mac::Menu::new() };
        let mut locked = false;
        let mut db = Data::load(&folder()).unwrap_or_else(|e| {
            locked = true;
            notice = format!("Erro ao abrir histórico. Gravação em disco suspensa. {e}");
            Data::default()
        });
        if db.context.delay == 0 {
            db.context.delay = 650;
        }
        db.context.normalize_modes();
        db.hotkey = db.hotkey.min(mac::KEYS.len() - 1);
        let mut key_active = true;
        #[cfg(target_os = "macos")]
        {
            let requested = db.hotkey;
            let migrate = !db.key_migrated && requested == 0;
            let first = if migrate { 3 } else { requested };
            if let Some(i) = live::choose_key(first, |i| menu.key(i).is_ok()) {
                if first != i || migrate {
                    notice = format!(
                        "{} Atalho ativo {}. Altere em Ajustes › Ditado.",
                        if first != i {
                            "Atalho ocupado."
                        } else {
                            "Atalho migrado para evitar conflito com o Mini."
                        },
                        mac::KEYS[i]
                    );
                }
                db.hotkey = i;
                if !db.key_migrated || requested != i {
                    db.key_migrated = true;
                    if !locked {
                        if let Err(e) = db.save(&folder()) {
                            notice = format!("Falha ao salvar atalho. {e}");
                        }
                    }
                }
            } else {
                key_active = false;
                notice = format!(
                    "Atalho {} indisponível. Use o botão ou escolha outro em Ajustes.",
                    mac::KEYS[requested]
                );
            }
        }
        #[cfg(not(target_os = "macos"))]
        if let Err(e) = menu.key(db.hotkey) {
            key_active = false;
            notice = e;
        }
        Self {
            db,
            menu,
            notice,
            page: 0,
            capture: Capture::default(),
            settings_menu: false,
            return_page: 0,
            phase: Phase::Idle,
            rec: None,
            start: Instant::now(),
            target: 0,
            job: None,
            #[cfg(target_os = "macos")]
            destination: None,
            live_error: String::new(),
            countdown: None,
            field_test: false,
            key_active,
            #[cfg(target_os = "macos")]
            sample: None,
            #[cfg(target_os="macos")]
            delivery: delivery::Delivery::default(),
            #[cfg(target_os="macos")]
            native_opt_in: false,
            query: String::new(),
            expanded: None,
            dirty: false,
            inputs: vec![],
            locked,
            confirm: None,
            playing: None,
            visible: true,
            chooser: false,
            last_label: String::new(),
            discard: false,
            studio: Default::default(),
            board: Default::default(),
        }
    }
    fn save(&mut self) {
        if self.phase == Phase::Idle {
            if let Some(initial) = self.studio.preferences.take() {
                self.db.restore_session(initial);
            }
        }
        if self.dirty && !self.locked && self.studio.preferences.is_none() {
            if let Err(e) = self.db.save(&folder()) {
                self.notice = format!("Falha ao salvar localmente. {e}");
            } else {
                self.dirty = false;
            }
        }
    }
    #[cfg(target_os = "macos")]
    fn recover_final(&mut self, outcome: Outcome, reason: &str) {
        if let Some(text) = self.delivery.resolve(outcome) {
            self.studio.preview = text;
            let storage = if self.locked || !self.db.history {
                "Resultado somente em memória em Ditado. Copie antes de iniciar de novo ou sair."
            } else {
                "Resultado disponível em Ditado."
            };
            self.notice = format!("{reason} {storage} Confira o campo antes de copiar.");
            self.visible = true;
            self.page = 1;
        }
    }
    fn request_cancel(&mut self) {
        #[cfg(target_os = "macos")]
        if self.delivery.waiting() {
            self.destination = None;
            self.recover_final(Outcome::Canceled, "Confirmação cancelada.");
            return;
        }
        if self.countdown.take().is_some() {
            self.notice = "Início cancelado.".into();
            return;
        }
        if self.chooser {
            self.chooser = false;
        } else if self.phase.confirm_cancel(self.start.elapsed().as_secs()) {
            self.discard = !self.discard;
        } else {
            self.cancel();
        }
    }
    fn awaiting_final(&self) -> bool {
        #[cfg(target_os = "macos")]
        { self.delivery.waiting() }
        #[cfg(not(target_os = "macos"))]
        { false }
    }
    fn destination_reset(&mut self) {
        #[cfg(target_os = "macos")]
        {
            self.destination = None;
        }
    }
    fn revert_live(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some(session) = self.destination.take() {
            if let Err(e) = session.cancel() {
                self.live_error = e
            }
        }
    }
    fn cancel(&mut self) {
        #[cfg(target_os="macos")]
        if self.delivery.waiting() {
            self.request_cancel();
            return;
        }
        self.countdown = None;
        self.revert_live();
        self.board.cancel();
        self.discard = false;
        self.stop_preview();
        if self.phase != Phase::Idle {
            self.studio.notes.clear();
        }
        self.studio.system = None;
        self.studio.system_audio.clear();
        self.studio.synthetic = None;
        self.studio.paused = false;
        self.rec = None;
        if let Some(job) = &self.job {
            job.cancel.store(true, Ordering::Release);
            self.notice = "Cancelando…".into();
            self.chooser = false;
            return;
        }
        self.phase.cancel();
        self.notice = if self.live_error.is_empty() {
            "Cancelado.".into()
        } else {
            self.live_error.clone()
        };
        self.chooser = false;
    }
    fn toggle(&mut self) {
        self.toggle_from(None)
    }
    fn toggle_from(&mut self, origin:Option<i32>) {
        #[cfg(target_os="macos")]
        if (self.delivery.waiting() || self.sample.is_some()) && self.phase==Phase::Idle{
            self.notice="Confira a confirmação do último trecho antes de iniciar.".into();
            return;
        }
        if self.studio.summary_task.is_some() {
            self.notice = "Aguarde ou cancele a geração do resumo em Reuniões.".into();
            return;
        }
        if self.job.is_some() {
            return;
        }
        self.discard = false;
        match self.phase.toggle() {
            Phase::Listening => {
                self.live_error.clear();
                self.destination_reset();
                self.stop_playing();
                self.target = if self.db.meeting || self.board.is_waiting() {
                    0
                } else {
                    origin.unwrap_or_else(mac::front)
                };
                #[cfg(target_os = "macos")]
                if self.target == std::process::id() as i32 && self.db.paste {
                    self.target = 0;
                    self.live_error="Escolha o campo em outro aplicativo antes de usar o atalho. Resultado no VozCapital.".into();
                }
                #[cfg(target_os = "macos")]
                if self.target > 0 && self.target != std::process::id() as i32 && self.db.paste {
                    match mac::Session::open_dictation(self.target, self.db.compatible, self.native_opt_in && self.studio.synthetic.is_none() && self.studio.preferences.is_none()) {
                        Ok(v) => self.destination = Some(v),
                        Err(e) => self.live_error = e,
                    }
                }
                self.studio.application =
                    if self.target <= 0 || self.db.context.rules.trim().is_empty() {
                        String::new()
                    } else {
                        mac::bundle(self.target)
                    };
                self.studio.paused = false;
                self.capture = Capture::begin(
                    !self.board.is_waiting() && self.db.meeting,
                    &mut self.studio.capture_system,
                );
                if self.capture == Capture::Meeting(true) {
                    match voz_engine::SystemRecorder::start() {
                        Ok(r) => self.studio.system = Some(r),
                        Err(e) => {
                            self.notice = e;
                            self.phase.cancel();
                            self.destination_reset();
                            self.visible = true;
                            return;
                        }
                    }
                }
                match Recorder::start_for(&self.db.input) {
                    Ok(r) => {
                        self.rec = Some(r);
                        self.start = Instant::now();
                        self.notice.clear();
                        if self.db.sound {
                            sound("Tink");
                        }
                    }
                    Err(e) => {
                        self.phase.cancel();
                        self.studio.system = None;
                        self.destination_reset();
                        self.notice=format!("Microfone indisponível. Confira Privacidade e Segurança › Microfone. {e}");
                        self.visible = true;
                    }
                }
            }
            Phase::Processing => {
                self.stop_preview();
                if let Some((a, b)) = self.studio.synthetic.take() {
                    let b_meeting = self.db.meeting;
                    self.studio.system_audio = b;
                    self.process(
                        Ok(a),
                        if b_meeting { "Reunião" } else { "Microfone" }.into(),
                        0,
                    );
                    return;
                }
                if let Some(r) = self.rec.take() {
                    if let Some(other) = self.studio.system.take() {
                        match other.stop() {
                            Ok(a) => self.studio.system_audio = a,
                            Err(e) => {
                                self.notice = e;
                                self.phase.cancel();
                                return;
                            }
                        }
                    }
                    if self.db.sound {
                        sound("Pop");
                    }
                    self.process(r.stop(), self.capture.source().into(), self.target);
                }
            }
            _ => (),
        }
    }
    fn process(&mut self, audio: Result<Vec<f32>, String>, source: String, target: i32) {
        if target == 0 {
            self.live_error.clear();
        }
        if self.studio.summary_task.is_some() {
            self.notice = "Aguarde o resumo antes de processar outro áudio.".into();
            return;
        }
        let Ok(samples) = audio else {
            self.board.cancel();
            self.notice = audio.unwrap_err();
            self.phase.cancel();
            self.revert_live();
            self.visible = true;
            return;
        };
        let (tx, rx) = mpsc::channel();
        let lang = self.db.context.language(&self.db.lang);
        let words = self.db.words.clone();
        let mut settings = Data::default();
        let meeting = source == "Reunião";
        let context = self.db.context.clone();
        let system = std::mem::take(&mut self.studio.system_audio);
        if meeting {
            settings.mode = "Nota".into();
        } else {
            settings.mode = if target > 0 {
                context.mode_for(&self.studio.application, &self.db.mode)
            } else {
                self.db.mode.clone()
            };
        }
        settings.template = self.db.template.clone();
        settings.replace = self.db.replace.clone();
        settings.lang = lang.clone();
        settings.keep = self.db.keep;
        let source = if meeting { "Reunião".into() } else { source };
        self.phase = Phase::Processing;
        self.notice.clear();
        let cancel = Arc::new(AtomicBool::new(false));
        self.job = Some(Job {
            appointment: if meeting {
                self.studio.selected.clone()
            } else {
                None
            },
            cancel: cancel.clone(),
            rx,
            target,
            source,
            settings,
        });
        std::thread::spawn(move || {
            let result =
                studio::infer(&samples, &system, &lang, &words, &context, meeting, &cancel)
                    .map(|text| (samples, text));
            let _ = tx.send(result);
        });
    }
    fn import(&mut self) {
        if self.phase != Phase::Idle {
            return;
        }
        if let Some(file) = rfd::FileDialog::new()
            .set_title("Transcrever áudio")
            .add_filter(
                "Áudio e vídeo",
                &[
                    "wav", "wave", "mp3", "m4a", "mp4", "mov", "aac", "aiff", "caf",
                ],
            )
            .pick_file()
        {
            self.process(read_audio(&file), "Arquivo".into(), 0);
        }
    }
    fn receive(&mut self) {
        #[cfg(target_os="macos")]
        if self.destination.as_ref().is_some_and(|d|d.pending()) && self.job.as_ref().is_some_and(|j|!j.cancel.load(Ordering::Acquire)){
            return;
        }
        let Some(job) = self.job.as_mut() else { return };
        if job.cancel.load(Ordering::Acquire) {
            if !matches!(job.rx.try_recv(), Err(mpsc::TryRecvError::Empty)) {
                self.job = None;
                self.board.cancel();
                self.phase.cancel();
                self.notice = if self.live_error.is_empty() {
                    "Cancelado.".into()
                } else {
                    self.live_error.clone()
                };
            }
            return;
        }
        let mut output = studio::Output::default();
        let result = match job.rx.try_recv() {
            Err(mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("O processamento foi interrompido.".into()),
            Ok(res) => res.and_then(|(audio, text)| {
                output = text;
                job.settings.add(output.original.clone(), audio)
            }),
        };
        self.phase.cancel();
        if let Err(e) = result {
            self.revert_live();
            self.board.cancel();
            self.notice = format!("{e} {}", self.live_error);
            self.visible = true;
        } else {
            let mut entry = job.settings.entries.remove(0);
            entry.source = if job.source == "Reunião" {
                "Reunião".into()
            } else {
                job.source.clone()
            };
            if entry.source == "Reunião" {
                if let Some(v) = &job.appointment {
                    entry.title = v.title.clone();
                    entry.appointment = v.display();
                    self.studio.selected = None;
                }
                entry.labeled = output.labeled.clone();
                entry.turns = if entry.labeled.is_empty() {
                    entry.raw.clone()
                } else {
                    entry.labeled.clone()
                };
                entry.summary = output.formatted.clone();
                entry.notes = std::mem::take(&mut self.studio.notes);
                entry.text = entry.turns.clone();
            } else if !output.formatted.is_empty() {
                entry.text = job.settings.format(&output.formatted);
            }
            let draw = self.board.is_waiting();
            if draw {
                if let Err(e) = self.board.receive(&mut entry) {
                    self.notice = e;
                }
                entry.source = "Desenho".into();
            }
            let insertion = job.target > 0 && job.target != std::process::id() as i32;
            let mut delivered = false;
            #[cfg(target_os = "macos")]
            let live_result = self.destination.take().map(|mut s| {
                if self.db.paste {
                    let result=s.patch(&entry.text);
                    if result.is_ok() && s.pending(){self.destination=Some(s)}
                    result
                } else {
                    s.cancel()
                        .and_then(|_| Err("Inserção desativada.".to_string()))
                }
            });
            #[cfg(not(target_os = "macos"))]
            let live_result: Option<Result<(), String>> = None;
            let protected = live_result.is_some() || !self.live_error.is_empty();
            self.notice = if let Some(r) = live_result {
                match r {
                    Ok(()) => {
                        #[cfg(target_os="macos")]
                        {
                            delivered = self.delivery.sent(&entry.text, self.destination.is_some());
                            if delivered {
                                "Ditado concluído no campo de origem.".into()
                            } else {
                                "Resultado pronto • aguardando retorno do editor.".into()
                            }
                        }
                        #[cfg(not(target_os="macos"))]
                        {
                            delivered = true;
                            "Ditado concluído no campo de origem.".into()
                        }
                    }
                    Err(err) => err,
                }
            } else if !self.live_error.is_empty() {
                self.live_error.clone()
            } else if insertion && self.db.paste && self.db.context.restore {
                match mac::Restore::schedule(job.target, &entry.text, self.db.context.delay) {
                    Ok(v) => {
                        self.studio.clipboard = Some(v);
                        delivered = true;
                        "Colagem enviada. Restauração protegida.".into()
                    }
                    Err(e) => e,
                }
            } else if insertion && self.db.paste && mac::copy(&entry.text) {
                if mac::paste(job.target) {
                    delivered = true;
                    "Comando de colar enviado. Texto copiado.".into()
                } else {
                    "Texto copiado. Confira o foco e use Colar. Para colar automaticamente, confira a Acessibilidade.".into()
                }
            } else {
                "Transcrição pronta.".into()
            };
            if !output.warning.is_empty() {
                self.notice.push(' ');
                self.notice.push_str(&output.warning);
            }
            #[cfg(target_os="macos")]
            let awaiting = self.delivery.waiting();
            #[cfg(not(target_os="macos"))]
            let awaiting = false;
            if !self.db.history || self.locked {
                if draw {
                    self.notice
                        .push_str(" Legenda disponível em Desenho. Exporte para guardar.");
                }
                if !delivered && !awaiting
                    && (protected
                        || !self.db.paste
                        || self.db.context.restore
                        || self.studio.preferences.is_some())
                {
                    self.studio.preview = entry.text.clone();
                    self.notice.push_str(" Resultado somente em memória em Ditado. Copie antes de iniciar de novo ou sair.");
                }
                if !delivered && !awaiting
                    && !protected
                    && self.db.paste
                    && self.studio.preferences.is_none()
                    && !self.db.context.restore
                    && mac::copy(&entry.text)
                {
                    self.notice.push_str(" Texto copiado.");
                }
            } else {
                self.expanded = Some(entry.id);
                self.db.entries.insert(0, entry);
                if self.db.limit > 0 && self.db.entries.len() > self.db.limit {
                    self.notice
                        .push_str(" Limite excedido. Confirme a limpeza em Ajustes.");
                }
                self.dirty = true;
                self.query.clear();
            }
            if !delivered && !awaiting {
                self.page = if protected && !self.db.history {
                    1
                } else if draw {
                    7
                } else if !output.original.is_empty() && job.source == "Reunião" {
                    6
                } else {
                    0
                };
                self.visible = true;
            }
        }
        self.job = None;
    }
    fn stop_playing(&mut self) {
        self.playing = None;
    }
    fn play(&mut self, n: usize) {
        let id = self.db.entries[n].id;
        let stop = self.playing.as_ref().is_some_and(|p| p.0 == id);
        self.stop_playing();
        if stop {
            return;
        }
        match mac::Playback::start(&self.db.entries[n].wav()) {
            Ok(c) => self.playing = Some((id, c)),
            Err(e) => self.notice = e.to_string(),
        }
    }
    fn history(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Ditados");
            ui.add_space(8.);
            ui.add(
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text("Buscar texto ou modo")
                    .desired_width(190.),
            );
            if ui.button("Importar mídia").clicked() {
                self.import()
            }
            if ui.button("Exportar tudo").clicked() {
                self.notice = save_file("Ditados.txt", self.db.export().as_bytes())
            }
        });
        ui.add_space(6.);
        let mut date = String::new();
        let mut action = None;
        let mut found = false;
        for e in self.db.find(&self.query) {
            found = true;
            let day = e.time.split(' ').next().unwrap_or("");
            if date != day {
                date = day.into();
                let today = chrono::Local::now().format("%d/%m/%Y").to_string();
                metadata(ui, if today == day { "Hoje" } else { day });
            }
            let open = self.expanded == Some(e.id);
            card(ui).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                let t = if open || e.text.chars().count() <= 145 {
                    e.text.clone()
                } else {
                    format!("{}…", e.text.chars().take(145).collect::<String>())
                };
                let res = ui
                    .add(egui::Label::new(RichText::new(t).size(17.)).sense(egui::Sense::click()));
                if res.clicked() {
                    self.expanded = if open { None } else { Some(e.id) }
                }
                ui.horizontal(|ui| {
                    glyph(ui, if e.source == "Arquivo" { 2 } else { 1 });
                    ui.label(RichText::new(&e.source).size(13.));
                    metadata(
                        ui,
                        format!("{}    ·    {}    ·    {:.1} s", e.mode, e.time, e.seconds),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .small_button(if open { "Fechar" } else { "Detalhes" })
                            .clicked()
                        {
                            self.expanded = if open { None } else { Some(e.id) }
                        }
                        if ui.small_button("Copiar").clicked() {
                            self.notice = if mac::copy(&e.text) {
                                "Texto copiado.".into()
                            } else {
                                "Falha ao copiar.".into()
                            }
                        }
                    });
                });
                if open {
                    ui.separator();
                    ui.label(format!(
                        "{}    ·    {}    ·    {} palavras",
                        e.source,
                        e.lang,
                        e.text.split_whitespace().count()
                    ));
                    if !e.drawing.is_empty() {
                        ui.horizontal(|ui| {
                            if ui.button("Abrir desenho").clicked() {
                                action = Some((e.id, 4));
                            }
                            if ui.button("Exportar PNG").clicked() {
                                self.notice = save_file("Anotação.png", &e.drawing);
                            }
                            if ui
                                .add(
                                    egui::Button::new("Arrastar imagem ↗")
                                        .sense(egui::Sense::click_and_drag()),
                                )
                                .drag_started()
                            {
                                if let Err(err) = mac::drag_png(&e.drawing, &e.text) {
                                    self.notice = err
                                }
                            }
                        });
                    }
                    if e.raw != e.text {
                        ui.collapsing("Transcrição original", |ui| {
                            ui.label(&e.raw);
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        if !e.audio_is_empty() {
                            if ui
                                .button(if self.playing.as_ref().is_some_and(|p| p.0 == e.id) {
                                    "Parar áudio"
                                } else {
                                    "Ouvir"
                                })
                                .clicked()
                            {
                                action = Some((e.id, 1))
                            }
                            if ui.button("Reprocessar").clicked() {
                                action = Some((e.id, 2))
                            }
                            if ui.button("Salvar WAV").clicked() {
                                self.notice = save_file("Ditado.wav", &e.wav())
                            }
                        }
                        if ui.button("Salvar TXT").clicked() {
                            self.notice = save_file("Ditado.txt", e.text.as_bytes())
                        }
                        if ui.button("Excluir").clicked() {
                            self.confirm = Some(e.id)
                        }
                    });
                    if self.confirm == Some(e.id) {
                        ui.horizontal(|ui| {
                            ui.label("Excluir este ditado e seu áudio?");
                            if ui.button("Sim, excluir").clicked() {
                                action = Some((e.id, 3))
                            }
                            if ui.button("Voltar").clicked() {
                                self.confirm = None
                            }
                        });
                    }
                }
            });
        }
        if !found {
            ui.add_space(28.);
            ui.vertical_centered(|ui| {
                if self.query.is_empty() {
                    ui.heading("Seu primeiro ditado");
                    ui.label("Use o atalho em qualquer editor ou importe um arquivo WAV.");
                } else {
                    ui.label("Nenhum ditado encontrado.");
                }
            });
        }
        if let Some((id, cmd)) = action {
            let n = self.db.entries.iter().position(|e| e.id == id).unwrap();
            match cmd {
                1 if self.phase == Phase::Idle => self.play(n),
                2 if self.phase == Phase::Idle => {
                    self.process(Ok(self.db.entries[n].audio()), "Reprocessamento".into(), 0)
                }
                4 if self.phase == Phase::Idle => {
                    let e = &self.db.entries[n];
                    match Canvas::import(&e.drawing) {
                        Ok(c) => {
                            self.board.reset(c, Some((e.id, e.text.clone())));
                            self.page = 7;
                        }
                        Err(err) => self.notice = err,
                    }
                }
                3 => {
                    self.stop_playing();
                    self.db.entries.remove(n);
                    self.dirty = true;
                    self.confirm = None;
                }
                _ => self.notice = "Aguarde o ditado atual.".into(),
            }
        }
    }
    fn mode(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_id_salt("mode")
            .selected_text(&self.db.mode)
            .show_ui(ui, |ui| {
                for mode in MODES {
                    self.dirty |= ui
                        .selectable_value(&mut self.db.mode, mode.into(), mode)
                        .changed();
                }
            });
    }
    fn language(&mut self, ui: &mut egui::Ui) {
        egui::ComboBox::from_id_salt("lang")
            .selected_text(
                LANGS
                    .iter()
                    .find(|l| l.0 == self.db.lang)
                    .map_or("Automático", |l| l.1),
            )
            .show_ui(ui, |ui| {
                for (code, name) in LANGS {
                    self.dirty |= ui
                        .selectable_value(&mut self.db.lang, code.into(), name)
                        .changed();
                }
            });
    }
    fn dashboard(&mut self, ui: &mut egui::Ui) {
        #[cfg(target_os = "macos")]
        if self.db.paste && !self.db.meeting {
            if !codex_panel(ui) {
                privacy_settings(ui);
            }
            {
                metadata(
                    ui,
                    "O acesso é verificado no campo escolhido após quatro segundos.",
                );
                if self.phase == Phase::Idle
                    && self.countdown.is_none()
                    && self.sample.is_none() && !self.delivery.waiting()
                    && ui
                        .button("Testar sem microfone • escreve ‘Teste local.’ em 4 s")
                        .clicked()
                {
                    self.field_test = true;
                    self.countdown = Some(Instant::now() + Duration::from_secs(4));
                }
                if self.sample.is_some() {
                    ui.label("Teste em andamento • mantenha o cursor no campo.");
                }
            }
        }
        if !self.studio.preview.is_empty() {
            ui.label(&self.studio.preview);
            if ui.button("Copiar prévia").clicked() {
                mac::copy(&self.studio.preview);
            }
        }
        card(ui).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.columns(3, |cols| {
                cols[0].label(RichText::new("Atalho global").color(if self.db.dark {
                    ACCENT
                } else {
                    INK
                }));
                cols[0].strong(if self.key_active {
                    mac::KEYS[self.db.hotkey]
                } else {
                    "Sem atalho"
                });
                metadata(&mut cols[1], "Microfone");
                cols[1].strong(if self.db.input.is_empty() {
                    "Padrão do sistema"
                } else {
                    &self.db.input
                });
                let words: usize = self
                    .db
                    .entries
                    .iter()
                    .map(|e| e.text.split_whitespace().count())
                    .sum();
                let seconds: f32 = self.db.entries.iter().map(|e| e.seconds).sum();
                metadata(&mut cols[2], "Histórico local");
                cols[2].strong(format!(
                    "{} palavras  ·  {:.0} ppm",
                    words,
                    words as f32 * 60. / seconds.max(1.)
                ));
            });
            ui.add_space(7.);
            ui.horizontal(|ui| {
                if primary(
                    ui,
                    match self.phase {
                        Phase::Idle if self.countdown.is_some() => "Cancelar início",
                        Phase::Idle => "Iniciar ditado",
                        Phase::Listening => "Parar",
                        _ => "Transcrevendo…",
                    },
                ) {
                    if cfg!(target_os = "macos")
                        && self.phase == Phase::Idle
                        && self.db.paste
                        && !self.db.meeting
                    {
                        if self.countdown.is_some() {
                            self.countdown = None;
                        } else {
                            self.field_test = false;
                            self.countdown = Some(Instant::now() + Duration::from_secs(4));
                        }
                    } else {
                        self.toggle()
                    }
                }
                self.mode(ui);
                self.language(ui);
                if self.phase != Phase::Idle && ui.button("Cancelar").clicked() {
                    self.request_cancel()
                }
            });
        });
        ui.add_space(8.);
        if self.page == 1 {
            #[cfg(target_os="macos")]
            ui.label("No Codex ou ChatGPT, deixe o cursor no campo de mensagem e use o atalho. Pelo botão, escolha o campo em quatro segundos. Sem suporte, use Copiar no histórico.");
            ui.heading("Whisper Base");
            ui.label("Processamento local • 16 kHz • multilíngue");
            ui.label("Para inserir diretamente, posicione o cursor no editor e use o atalho de ditado. Pressione novamente para concluir.");
            if primary(ui, "Importar áudio WAV") {
                self.import()
            }
            ui.separator();
            if let Some(e) = self.db.entries.first() {
                ui.label(&e.text);
                if ui.button("Copiar").clicked() {
                    mac::copy(&e.text);
                }
            }
        } else {
            self.history(ui)
        }
    }
    fn content(&mut self, ui: &mut egui::Ui) {
        match self.page {
            8 => {
                ui.heading("Aparência");
                self.dirty |= ui.checkbox(&mut self.db.dark, "Tema escuro").changed();
                self.dirty |= ui
                    .checkbox(&mut self.db.mini, "Gravador compacto")
                    .changed();
            }
            9 => {
                ui.heading("Dados neste aparelho");
                self.dirty |= ui
                    .checkbox(&mut self.db.history, "Manter histórico local")
                    .changed();
                self.dirty |= ui
                    .checkbox(&mut self.db.keep, "Guardar áudio dos próximos registros")
                    .changed();
                ui.label("As gravações salvas ficam na pasta local de dados.");
                if ui.button("Mostrar pasta").clicked() {
                    open_path(&folder());
                }
            }
            7 => self.draw_page(ui),
            6 => self.studio_page(ui),
            0 | 1 => self.dashboard(ui),
            2 => self.history(ui),
            3 => {
                ui.heading("Palavras e nomes");
                ui.label("Indique grafias para orientar o reconhecimento. Separe por vírgulas.");
                self.dirty |= ui
                    .add(
                        egui::TextEdit::multiline(&mut self.db.words)
                            .desired_width(f32::INFINITY)
                            .desired_rows(6),
                    )
                    .changed();
                ui.heading("Substituições");
                ui.label("Uma regra por linha. A substituição distingue maiúsculas de minúsculas.");
                self.dirty |= ui
                    .add(
                        egui::TextEdit::multiline(&mut self.db.replace)
                            .hint_text("voz capital => VozCapital")
                            .desired_width(f32::INFINITY)
                            .desired_rows(8),
                    )
                    .changed();
            }
            4 => {
                ui.label("Ativar modo por ordem • ⌘ ⇧ 1–6 no Mac ou Ctrl Shift 1–6 no PC, com a janela ativa.");
                self.contextual(ui);
                ui.label("Escolha como formatar o próximo ditado.   ⌥ ⇧ K");
                ui.add(
                    egui::TextEdit::singleline(&mut self.studio.search).hint_text("Buscar modos"),
                );
                let explanations = [
                    "Preserva a transcrição.",
                    "Retira o ponto final.",
                    "Adiciona saudação e despedida.",
                    "Cria tópicos por frase.",
                    "Ajusta espaços e pontuação.",
                    "Aplica o modelo abaixo.",
                ];
                for (index, mode) in self.db.context.order.clone().iter().enumerate() {
                    if !mode
                        .to_lowercase()
                        .contains(&self.studio.search.to_lowercase())
                    {
                        continue;
                    }
                    let explanation = explanations[MODES.iter().position(|v| *v == mode).unwrap()];
                    card(ui).show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.horizontal(|ui| {
                            self.dirty |= ui
                                .selectable_value(
                                    &mut self.db.mode,
                                    mode.to_string(),
                                    mode.as_str(),
                                )
                                .changed();
                            metadata(ui, explanation);
                            if index > 0 && ui.small_button("Subir").clicked() {
                                self.db.context.order.swap(index, index - 1);
                                self.dirty = true;
                            }
                            if index + 1 < MODES.len() && ui.small_button("Descer").clicked() {
                                self.db.context.order.swap(index, index + 1);
                                self.dirty = true;
                            }
                        });
                    });
                }
                ui.label("Modelo personalizado • use {texto} para inserir o ditado");
                self.dirty |= ui
                    .add(
                        egui::TextEdit::multiline(&mut self.db.template)
                            .desired_width(f32::INFINITY),
                    )
                    .changed();
            }
            _ => {
                ui.heading("Ditado");
                #[cfg(target_os = "macos")]
                {
                    ui.label("Clique no campo e use o atalho exibido em Ajustes. Pelo botão, volte ao editor em quatro segundos.");
                    self.dirty|=ui.checkbox(&mut self.db.compatible,"Outros editores • usar AXValue em campo vazio. No Codex vazio a compatibilidade é automática.").changed();
                    ui.separator();
                    ui.add_enabled(self.phase == Phase::Idle && !self.delivery.waiting() && self.db.paste,
                        egui::Checkbox::new(&mut self.native_opt_in, "Codex • digitação Unicode do resultado final nesta sessão"));
                    ui.label("Digite apenas com o cursor parado. O macOS entrega ao campo ativo do aplicativo.");
                    ui.label("A troca de foco durante a entrega pode levar texto ao campo errado. Use uma linha, sem seleção. A prévia permanece local. Se parar, confira o campo antes de copiar.");
                    if self.native_opt_in && !mac::posting_allowed() {
                        ui.label("Postagem indisponível com as permissões atuais. Use a prévia local.");
                    }
                    ui.label("Use um campo vazio de texto simples. Revisões divergentes interrompem a escrita. Cancelar mantém o trecho nesse modo.");
                }
                if self.db.context.restore {
                    self.dirty |= ui
                        .add(
                            egui::Slider::new(&mut self.db.context.delay, 150..=5000)
                                .suffix(" ms")
                                .text("Restaurar após"),
                        )
                        .changed();
                }
                #[cfg(not(target_os="macos"))]
                ui.label("Arraste externo e captura do sistema indisponíveis nesta versão. Exporte PNG. No Wayland, use o botão e copie manualmente se os atalhos ou a inserção estiverem bloqueados.");
                self.dirty |= ui
                    .checkbox(
                        &mut self.db.context.restore,
                        "Restaurar cópia anterior de texto simples após colar",
                    )
                    .changed();
                self.dirty |= ui
                    .checkbox(
                        &mut self.db.context.live,
                        "Prévia interna mesmo com inserção desligada",
                    )
                    .changed();
                #[cfg(target_os = "macos")]
                privacy_settings(ui);
                ui.horizontal(|ui| {
                    if ui.button("Listar microfones").clicked() {
                        match voz_engine::devices() {
                            Ok(d) => self.inputs = d,
                            Err(e) => self.notice = e,
                        }
                    }
                    egui::ComboBox::from_id_salt("mic")
                        .selected_text(if self.db.input.is_empty() {
                            "Padrão do sistema"
                        } else {
                            &self.db.input
                        })
                        .show_ui(ui, |ui| {
                            self.dirty |= ui
                                .selectable_value(
                                    &mut self.db.input,
                                    String::new(),
                                    "Padrão do sistema",
                                )
                                .changed();
                            for input in &self.inputs {
                                self.dirty |= ui
                                    .selectable_value(&mut self.db.input, input.clone(), input)
                                    .changed();
                            }
                        });
                });
                self.dirty |= ui
                    .checkbox(&mut self.db.hold, "Manter o atalho pressionado para falar")
                    .changed();
                self.dirty |= ui
                    .checkbox(&mut self.db.mini, "Gravador compacto")
                    .changed();
                self.dirty |= ui
                    .add_enabled(
                        self.phase == Phase::Idle,
                        egui::Checkbox::new(
                            &mut self.db.meeting,
                            "Notas de reunião • microfone, sem colagem",
                        ),
                    )
                    .changed();
                ui.horizontal(|ui| {
                    ui.label("Limite de ditados salvos (0 = sem limite)");
                    self.dirty |= ui
                        .add(egui::DragValue::new(&mut self.db.limit).range(0..=10000))
                        .changed();
                });
                if self.db.limit > 0
                    && self.db.entries.len() > self.db.limit
                    && ui
                        .button("Aplicar limite e apagar os mais antigos…")
                        .clicked()
                {
                    self.confirm = Some(-2)
                }
                if self.confirm == Some(-2)
                    && ui.button("Confirmar exclusão dos excedentes").clicked()
                {
                    if self.db.limit > 0 {
                        self.db.entries.truncate(self.db.limit);
                        self.dirty = true;
                    }
                    self.confirm = None;
                }

                ui.horizontal(|ui| {
                    ui.label("Idioma");
                    self.language(ui);
                    ui.label("Iniciar e parar");
                    egui::ComboBox::from_id_salt("key")
                        .selected_text(mac::KEYS[self.db.hotkey])
                        .show_ui(ui, |ui| {
                            for (i, k) in mac::KEYS.iter().enumerate() {
                                if ui.selectable_label(i == self.db.hotkey, *k).clicked()
                                    && (i != self.db.hotkey || !self.key_active)
                                {
                                    match self.menu.key(i) {
                                        Ok(()) => {
                                            self.db.hotkey = i;
                                            self.key_active = true;
                                            self.db.key_migrated = true;
                                            self.dirty = true;
                                            self.notice.clear();
                                        }
                                        Err(e) => self.notice = e,
                                    }
                                }
                            }
                        });
                });
                self.dirty |= ui
                    .checkbox(
                        &mut self.db.paste,
                        if cfg!(target_os = "macos") {
                            "Inserir ao vivo no campo de origem • atalho ou botão com contagem"
                        } else {
                            "Inserir no editor de origem ao usar o atalho"
                        },
                    )
                    .changed();
                self.dirty |= ui
                    .checkbox(&mut self.db.sound, "Sinal sonoro ao iniciar e parar")
                    .changed();
                self.dirty |= ui.checkbox(&mut self.db.dark, "Tema escuro").changed();
                ui.separator();
                ui.heading("Privacidade");
                #[cfg(not(target_os = "macos"))]
                ui.label(if mac::trusted() {
                    "Integração de teclado disponível. Confira o editor de destino."
                } else {
                    "Integração indisponível nesta sessão. Use o histórico para copiar."
                });
                #[cfg(target_os = "macos")]
                {
                    if !codex_panel(ui){privacy_settings(ui);}
                }
                #[cfg(target_os="macos")]
                ui.horizontal(|ui|{
                    for (title,url) in [("Microfone","Microphone"),("Entrada de som","Sound-Settings.extension")]{if ui.button(title).clicked(){
                        let link=if url.starts_with("Sound"){format!("x-apple.systempreferences:com.apple.{url}")}else{format!("x-apple.systempreferences:com.apple.preference.security?Privacy_{url}")};
                        let _=Command::new("open").arg(link).spawn();
                    }}
                });
                self.dirty |= ui
                    .checkbox(
                        &mut self.db.history,
                        "Salvar próximos ditados neste dispositivo",
                    )
                    .changed();
                if !self.db.history || self.locked {
                    ui.label("Sem histórico, o texto será copiado. Com restauração protegida, mantenha o histórico para recuperar o resultado.");
                }
                self.dirty |= ui
                    .checkbox(
                        &mut self.db.keep,
                        "Guardar áudio com os novos ditados salvos",
                    )
                    .changed();
                if ui.button("Apagar histórico local…").clicked() {
                    self.confirm = Some(-1)
                }
                if self.confirm == Some(-1) {
                    ui.horizontal(|ui| {
                        if ui.button("Excluir todos os textos e áudios").clicked() {
                            self.stop_playing();
                            self.db.entries.clear();
                            self.dirty = true;
                            self.confirm = None;
                        }
                        if ui.button("Cancelar").clicked() {
                            self.confirm = None
                        }
                    });
                }
                ui.separator();
                metadata(
                    ui,
                    "VozCapital   /   0.3.6     •     Whisper Base + Qwen2.5",
                );
            }
        }
    }
    fn overlay(&mut self, ctx: &egui::Context) {
        if self.phase == Phase::Idle && !self.chooser {
            return;
        }
        let width = ctx.input(|i| i.viewport().monitor_size.unwrap_or(Vec2::new(1000., 750.)));
        let size = if self.chooser {
            [360., 240.]
        } else {
            [
                if self.db.mini { 435. } else { 625. },
                if self.studio.preview.is_empty() && self.live_error.is_empty() {
                    96.
                } else {
                    172.
                },
            ]
        };
        let vp = egui::ViewportBuilder::default()
            .with_title("VozCapital · Captura")
            .with_inner_size(size)
            .with_position([(width.x - size[0]) / 2., width.y - size[1] - 107.])
            .with_decorations(false)
            .with_resizable(false)
            .with_active(false)
            .with_always_on_top();
        ctx.show_viewport_immediate(egui::ViewportId::from_hash_of("dictation"), vp, |ctx, _| {
            if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)) {
                self.request_cancel();
                return;
            }
            egui::CentralPanel::default()
                .frame(
                    egui::Frame::none()
                        .fill(Color32::from_rgb(21, 28, 35))
                        .inner_margin(12.),
                )
                .show(ctx, |ui| {
                    *ui.visuals_mut() = egui::Visuals::dark();
                    #[cfg(target_os = "macos")]
                    if !self.chooser && !self.discard {
                        let state = self
                            .destination
                            .as_ref()
                            .map(|d| d.status())
                            .unwrap_or("Sem campo confirmado");
                        ui.small(format!(
                            "{} • {} • {}",
                            if self.phase == Phase::Listening {
                                "Capturando"
                            } else {
                                "Processando"
                            },
                            if self.destination.is_some() && self.live_error.is_empty() {
                                "Destino autorizado"
                            } else {
                                "Destino sem confirmação"
                            },
                            state
                        ));
                    }
                    if !self.live_error.is_empty() && !self.discard && !self.chooser {
                        ui.add(egui::Label::new(&self.live_error).truncate())
                            .on_hover_text(&self.live_error);
                    }
                    if !self.studio.preview.is_empty() && !self.chooser && !self.discard {
                        ui.add(egui::Label::new(&self.studio.preview).truncate())
                            .on_hover_text(&self.studio.preview);
                    }
                    if self.discard {
                        ui.horizontal_centered(|ui| {
                            ui.label("Descartar a gravação com 30 s ou mais?");
                            if ui.button("Continuar").clicked() {
                                self.discard = false
                            }
                            if ui.button("Descartar").clicked() {
                                self.cancel()
                            }
                        });
                    } else if self.chooser {
                        ui.horizontal(|ui| {
                            ui.heading("Modo de ditado");
                            if ui.button("Fechar").clicked() {
                                self.chooser = false
                            }
                        });
                        for (i, m) in self.db.context.order.iter().enumerate() {
                            if ui
                                .selectable_label(self.db.mode == *m, format!("{}   {}", i + 1, m))
                                .clicked()
                                || ui.input(|inp| {
                                    inp.key_pressed(
                                        [
                                            egui::Key::Num1,
                                            egui::Key::Num2,
                                            egui::Key::Num3,
                                            egui::Key::Num4,
                                            egui::Key::Num5,
                                            egui::Key::Num6,
                                        ][i],
                                    )
                                })
                            {
                                self.db.mode = m.to_string();
                                self.chooser = false;
                                self.dirty = true;
                            }
                        }
                    } else {
                        ui.horizontal_centered(|ui| {
                            if self.phase == Phase::Listening
                                && ui
                                    .button(if self.studio.paused {
                                        "Retomar"
                                    } else {
                                        "Pausa"
                                    })
                                    .clicked()
                            {
                                self.pause_session();
                            }
                            if ui.button("Cancelar").clicked() {
                                self.request_cancel();
                                return;
                            }
                            if !self.db.mini && ui.button(&self.db.mode).clicked() {
                                self.chooser = true;
                            }
                            if let Some(r) = &self.rec {
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::new(if self.db.mini { 60. } else { 112. }, 38.),
                                    egui::Sense::hover(),
                                );
                                let level = r.level().clamp(0., 1.).sqrt();
                                let second = self
                                    .studio
                                    .system
                                    .as_ref()
                                    .map(|system| system.level().clamp(0., 1.).sqrt());
                                for i in 0..if self.db.mini { 11 } else { 22 } {
                                    let x = rect.left() + i as f32 * 5. + 2.;
                                    let h = 1.5
                                        + level
                                            * 16.
                                            * (self.start.elapsed().as_secs_f32() * 10.
                                                + i as f32 * 0.7)
                                                .sin()
                                                .abs();
                                    if let Some(sys) = second {
                                        let y = rect.center().y;
                                        let h2 = 1.
                                            + sys
                                                * 7.
                                                * (self.start.elapsed().as_secs_f32() * 8.
                                                    + i as f32 * 0.55)
                                                    .cos()
                                                    .abs();
                                        ui.painter().vline(
                                            x,
                                            y + 9. - h2..=y + 9. + h2,
                                            egui::Stroke::new(
                                                2.7_f32,
                                                Color32::from_rgb(91, 166, 245),
                                            ),
                                        );
                                    }
                                    let (y, h) = if second.is_some() {
                                        (rect.center().y - 9., h * 0.48)
                                    } else {
                                        (rect.center().y, h)
                                    };
                                    ui.painter().vline(
                                        x,
                                        y - h..=y + h,
                                        egui::Stroke::new(2.7_f32, ACCENT),
                                    );
                                }
                                let sec = self.start.elapsed().as_secs();
                                ui.label(format!("{:02}:{:02}", sec / 60, sec % 60));
                                if primary(ui, "Parar") {
                                    self.toggle()
                                }
                            } else {
                                ui.spinner();
                                ui.label("Transcrevendo…");
                            }
                        });
                    }
                });
        });
    }
}
impl Drop for App {
    fn drop(&mut self) {
        self.revert_live();
        if let Some(mut v) = self.studio.clipboard.take() {
            v.finish();
        }
        self.save();
        self.stop_playing();
    }
}
impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        let show = self.visible;
        if let Some(until) = self.countdown {
            let left = until.saturating_duration_since(Instant::now());
            self.notice = format!(
                "Clique no campo do Codex, ChatGPT ou editor em {} s. Esc cancela.",
                left.as_secs() + 1
            );
            #[cfg(target_os = "macos")]
            if self.field_test {
                self.notice = format!(
                    "Teste sem microfone • clique em um campo vazio em {} s. Esc cancela.",
                    left.as_secs() + 1
                );
            }
            if left.is_zero() {
                self.countdown = None;
                if self.phase == Phase::Idle
                    && mac::front() > 0
                    && mac::front() != std::process::id() as i32
                {
                    #[cfg(target_os = "macos")]
                    if self.field_test {
                        self.field_test = false;
                        match mac::Session::empty_only_with_mode(mac::front(), self.db.compatible).and_then(
                            |mut d| {
                                d.test_empty()?;
                                d.preview("Teste")?;
                                Ok(d)
                            },
                        ) {
                            Ok(d) => {
                                self.notice = d.status().into();
                                self.sample = Some((Instant::now(), d, Sample::Preview));
                            }
                            Err(e) => self.notice = e,
                        }
                    } else {
                        self.toggle()
                    }
                    #[cfg(not(target_os = "macos"))]
                    self.toggle()
                } else {
                    self.notice = "Escolha um campo em outro app antes de iniciar.".into()
                }
            }
        }
        #[cfg(target_os = "macos")]
        if let Some((time, mut dest, mut sample)) = self.sample.take() {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.notice = "Teste cancelado. Confira o trecho já enviado.".into();
                return;
            }
            let active = dest.tick();
            let ready = time.elapsed() >= Duration::from_millis(1300);
            let mut step = sample.next(active, dest.pending(), ready);
            if step == Step::Write {
                if let Err(error) = dest.patch("Teste local.") {
                    self.notice = error;
                    return;
                }
                step = sample.next(true, dest.pending(), ready);
            }
            match step {
                Step::Stop => self.notice = dest.failure(),
                Step::Confirmed => self.notice = "Teste concluído e confirmado. Remova o trecho de teste.".into(),
                Step::Wait => {
                    self.notice = dest.status().into();
                    self.sample = Some((time, dest, sample));
                    ctx.request_repaint_after(Duration::from_millis(16));
                }
                Step::Write => unreachable!("a etapa final nunca reescreve"),
            }
            return;
        }
        #[cfg(target_os = "macos")]
        if let Some(destination) = &mut self.destination {
            if self.delivery.waiting() && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                self.request_cancel();
                return;
            }
            let active = destination.tick();
            if !active && self.live_error.is_empty() {
                self.live_error = destination.failure();
            }
            if destination.pending() {
                let _ = self.delivery.resolve(Outcome::Pending);
                ctx.request_repaint_after(Duration::from_millis(16));
            } else if self.phase == Phase::Idle {
                self.destination = None;
                if active && self.live_error.is_empty() {
                    let _ = self.delivery.resolve(Outcome::Confirmed);
                    self.notice = "Ditado confirmado no campo de origem.".into();
                } else {
                    let reason = self.live_error.clone();
                    self.recover_final(Outcome::Rejected, &reason);
                }
            }
        }
        if !matches!(self.page, 5 | 8 | 9) {
            self.settings_menu = false;
        }
        if self.phase == Phase::Idle && !self.awaiting_final() && cli::take_show_request(ctx) {
            self.visible = true;
            mac::show();
            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        }
        if self.countdown.is_none()
            && !self.awaiting_final()
            && self.phase == Phase::Idle
            && self.studio.summary_task.is_none()
        {
            if let Some(path) = mac::pending_file() {
                self.visible = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                self.open_media(&path);
            } else if let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
            {
                self.open_media(&path);
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.request_cancel();
        }
        if self.studio.clipboard.as_ref().is_some_and(|v| v.ready()) {
            if let Some(mut c) = self.studio.clipboard.take() {
                c.finish();
            }
        }
        self.summary_tick();
        if let Some(event) = self
            .db
            .appointments
            .iter_mut()
            .find(|e| e.remind && e.utc <= chrono::Utc::now().timestamp() + 300)
        {
            event.remind = false;
            self.dirty = true;
            if event.utc >= chrono::Utc::now().timestamp() {
                self.notice = format!("Compromisso próximo: {}", event.display());
                self.visible = true;
                self.page = 6;
            }
        }
        for (index, key) in [
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Num4,
            egui::Key::Num5,
            egui::Key::Num6,
        ]
        .iter()
        .enumerate()
        {
            if !ctx.wants_keyboard_input()
                && ctx.input_mut(|i| {
                    i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, *key)
                })
            {
                if let Some(v) = self.db.context.order.get(index) {
                    self.db.mode = v.clone();
                    self.dirty = true;
                    self.notice = format!("Modo selecionado: {v}");
                }
            }
        }
        self.preview_tick();
        if self.studio.synthetic.is_some() && self.start.elapsed() > Duration::from_secs(5) {
            self.toggle();
        }
        self.receive();
        if let Some((_, child)) = &mut self.playing {
            if !child.active() {
                self.stop_playing();
            }
        }

        #[cfg(target_os = "macos")]
        if ctx.input(|i| i.viewport().close_requested()) {
            self.countdown = None;
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.visible = false;
        }
        #[cfg(target_os="macos")]
        let (action,origin)=mac::action_with_origin();
        #[cfg(not(target_os="macos"))]
        let (action,origin)=(mac::action(),None);
        match action {
            18 => self.visible = false,
            1 if !self.db.hold || self.phase == Phase::Idle => self.toggle_from(origin),
            10 => self.toggle(),
            11 if self.db.hold && self.phase == Phase::Listening => self.toggle(),
            tag @ 30..=35 => {
                if let Some(mode) = self.db.context.order.get(tag - 30) {
                    self.db.mode = mode.clone();
                    self.dirty = true;
                    self.notice = format!("Modo ativado: {mode}");
                }
            }
            2 => self.chooser = !self.chooser,
            3 => {
                self.visible = true;
                mac::show();
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            n @ (8 | 12 | 13 | 14 | 15 | 16 | 17) => {
                self.visible = true;
                self.page = match n {
                    12 => 7,
                    13 => 6,
                    14 => 4,
                    15 => {
                        self.settings_menu = true;
                        if self.page < 8 && self.page != 5 {
                            self.return_page = self.page;
                        }
                        self.inputs = voz_engine::devices().unwrap_or_default();
                        5
                    }
                    16 => {
                        if self.phase == Phase::Idle {
                            self.db.meeting = true;
                            self.toggle();
                        }
                        6
                    }
                    17 => 6,
                    _ => 2,
                };
                mac::show();
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            #[cfg(target_os = "macos")]
            9 => {
                let _ = Command::new("open")
                    .arg("x-apple.systempreferences:com.apple.Sound-Settings.extension")
                    .spawn();
            }
            4 => self.import(),
            5 => self.request_cancel(),
            6 => {
                self.visible = true;
                if self.page < 8 && self.page != 5 {
                    self.return_page = self.page;
                }
                self.settings_menu = true;
                self.page = 5;
                mac::show();
                ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
            7 => {
                self.revert_live();
                self.save();
                self.stop_playing();
                std::process::exit(0)
            }
            _ => (),
        }

        let label = match self.phase {
            Phase::Idle => format!("◖ VC  ·  {}", self.db.mode),
            Phase::Listening => "🔴 VC".into(),
            Phase::Processing => "VC  •••".into(),
        };
        if label != self.last_label {
            self.menu.label(&label);
            self.last_label = label;
        }
        ctx.request_repaint_after(Duration::from_millis(if self.phase == Phase::Listening {
            33
        } else {
            120
        }));
        let mut style = egui::Style::default();
        style.visuals = if self.db.dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        if self.db.dark {
            style.visuals.panel_fill = Color32::from_rgb(19, 23, 30);
            style.visuals.faint_bg_color = Color32::from_rgb(35, 41, 51);
            style.visuals.widgets.inactive.weak_bg_fill = Color32::from_rgb(50, 56, 66);
            style.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_rgb(185, 196, 210);
            style.visuals.window_rounding = egui::Rounding::same(9.);
            style.visuals.override_text_color = Some(Color32::from_rgb(229, 233, 239));
            style.visuals.selection.bg_fill = Color32::from_rgb(33, 82, 79);
        }
        style.spacing.item_spacing = Vec2::new(9., 9.);
        style.spacing.button_padding = Vec2::new(9., 6.);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.));
        ctx.set_style(style);
        egui::SidePanel::left("nav")
            .exact_width(208.)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(if self.db.dark {
                        Color32::from_rgb(26, 32, 42)
                    } else {
                        Color32::from_gray(236)
                    })
                    .inner_margin(14.),
            )
            .show(ctx, |ui| {
                ui.add_space(12.);
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(32.), egui::Sense::hover());
                    ui.painter().rect_filled(r, 9., ACCENT);
                    for (i, h) in [4., 8., 11., 6., 3.].iter().enumerate() {
                        ui.painter().vline(
                            r.left() + 8. + i as f32 * 4.,
                            r.center().y - h..=r.center().y + h,
                            egui::Stroke::new(2.4_f32, INK),
                        );
                    }
                    ui.label(RichText::new("VozCapital").strong().size(19.));
                });
                ui.add_space(19.);
                let slide = ctx.animate_bool(egui::Id::new("nav-slide"), self.settings_menu);
                if slide > 0. && slide < 1. {
                    ui.add_space((slide * std::f32::consts::PI).sin() * 8.);
                }

                if self.settings_menu {
                    if ui.button("←   Voltar ao menu").clicked() {
                        self.settings_menu = false;
                        self.page = self.return_page;
                    }
                    ui.separator();
                    for (i, name) in ["Ditado e áudio", "Visual", "Privacidade"]
                        .iter()
                        .enumerate()
                    {
                        if ui
                            .selectable_label(self.page == [5, 8, 9][i], *name)
                            .clicked()
                        {
                            self.page = [5, 8, 9][i];
                        }
                    }
                } else {
                    for i in NAV.into_iter().chain([6, 7]) {
                        if i == 3 {
                            ui.separator();
                        }
                        if nav(ui, i, self.page) {
                            self.page = i;
                            self.notice.clear();
                        }
                    }
                }
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
                    if ui
                        .button(if cfg!(target_os = "macos") {
                            "Encerrar  ⌘ Q"
                        } else {
                            "Encerrar"
                        })
                        .clicked()
                    {
                        self.revert_live();
                        self.save();
                        self.stop_playing();
                        std::process::exit(0)
                    }
                    metadata(ui, "VozCapital  ·  0.3.6");
                    ui.separator();
                    if !self.settings_menu && nav(ui, FOOTER, self.page) {
                        self.settings_menu = true;
                        self.return_page = self.page;
                        self.page = FOOTER;
                        self.notice.clear();
                    }
                    ui.label(RichText::new("●  Tudo local").color(if self.db.dark {
                        ACCENT
                    } else {
                        INK
                    }));
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(24.))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(RichText::new(PAGES[self.page]).size(23.).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        metadata(
                            ui,
                            if self.db.entries.len() == 1 {
                                "1 ditado".into()
                            } else {
                                format!("{} ditados", self.db.entries.len())
                            },
                        );
                    });
                });
                if !self.notice.is_empty() {
                    ui.horizontal_wrapped(|ui| {
                        if ui.small_button("×").clicked() {
                            self.notice.clear();
                        }
                        ui.label(&self.notice);
                    });
                }
                ui.add_space(8.);
                egui::ScrollArea::vertical()
                    .id_salt(self.page)
                    .auto_shrink([false, false])
                    .show(ui, |ui| self.content(ui));
            });
        if self.visible != show {
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.visible));
            #[cfg(target_os = "macos")]
            mac::window_visible(self.visible);
        }
        self.overlay(ctx);
        self.save();
    }
}

#[cfg(test)]
mod visual_test;
const NAV: [usize; 5] = [0, 1, 2, 3, 4];
const FOOTER: usize = 5;
const COLORS: [[u8; 3]; 6] = [
    [32, 154, 140],
    [65, 121, 211],
    [116, 91, 201],
    [184, 93, 47],
    [177, 74, 131],
    [91, 109, 139],
];
fn glyph(ui: &mut egui::Ui, i: usize) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(23.), egui::Sense::hover());
    let [r, g, b] = if i == 7 {
        [173, 96, 49]
    } else if i == 6 {
        [43, 117, 139]
    } else {
        COLORS[i]
    };
    let p = ui.painter();
    p.rect_stroke(
        rect,
        6.,
        egui::Stroke::new(1_f32, Color32::from_rgb(r, g, b)),
    );
    let pt = |x: f32, y: f32| rect.center() + Vec2::new(x, y);
    let tint = if ui.visuals().dark_mode {
        Color32::from_rgb(
            r.saturating_add(65),
            g.saturating_add(65),
            b.saturating_add(65),
        )
    } else {
        Color32::from_rgb(r, g, b)
    };
    let stroke = egui::Stroke::new(1.55_f32, tint);
    let line = |a, b, c, d| {
        p.line_segment([pt(a, b), pt(c, d)], stroke);
    };
    match i {
        0 => {
            line(-7., 0., 0., -6.);
            line(0., -6., 7., 0.);
            line(-5., -1., -5., 5.);
            line(5., -1., 5., 5.);
            line(-5., 5., 5., 5.);
        }
        1 => {
            for (x, h) in [(-6., 2.), (-3., 4.), (0., 7.), (3., 4.), (6., 2.)] {
                line(x, -h, x, h)
            }
        }
        2 => {
            p.circle_stroke(rect.center(), 6.5, stroke);
            line(0., -4., 0., 0.);
            line(0., 0., 3., 2.);
        }
        3 => {
            line(-6., 5., -2., -6.);
            line(-2., -6., 2., 5.);
            line(-5., 2., 1., 2.);
            line(5., -2., 5., 5.);
        }
        4 => {
            for (y, x) in [(-5., -2.), (0., 3.), (5., -3.)] {
                line(-7., y, 7., y);
                p.circle_filled(pt(x, y), 2., Color32::WHITE);
            }
        }
        7 => {
            line(-6., 4., 3., -5.);
            line(-3., 7., 6., -2.);
            line(3., -5., 6., -2.);
            line(-6., 4., -7., 7.);
            line(-7., 7., -3., 7.);
            line(1., -3., 4., 0.);
        }
        6 => {
            p.circle_stroke(pt(-2.5, -3.), 2.7, stroke);
            p.circle_stroke(pt(4., -2.), 2., stroke);
            line(-7., 6., -5., 2.);
            line(-5., 2., 0., 2.);
            line(0., 2., 2., 6.);
            line(3., 2., 6., 2.);
            line(6., 2., 7., 5.);
        }
        _ => {
            p.circle_stroke(rect.center(), 3., stroke);
            for n in 0..8 {
                let (y, x) = (n as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                line(5. * x, 5. * y, 7. * x, 7. * y);
            }
        }
    }
}
fn nav(ui: &mut egui::Ui, i: usize, current: usize) -> bool {
    let (r, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 40.), egui::Sense::click());
    if current == i || response.hovered() {
        ui.painter().rect_filled(
            r,
            9.,
            if current == i {
                ui.visuals().selection.bg_fill
            } else {
                ui.visuals().faint_bg_color
            },
        );
    }
    ui.allocate_ui_at_rect(r.shrink2(Vec2::new(9., 0.)), |u| {
        u.horizontal_centered(|u| {
            glyph(u, i);
            u.label(RichText::new(PAGES[i]).size(15.));
        });
    });
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}
