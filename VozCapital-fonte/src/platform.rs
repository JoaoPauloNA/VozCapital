//! Windows and X11 services. A missing foreground identity disables injection.
use eframe::egui;
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicU32, Ordering},
        OnceLock,
    },
    time::{Duration, Instant},
};
static CTX: OnceLock<egui::Context> = OnceLock::new();
static ACTIVE: AtomicU32 = AtomicU32::new(0);
pub fn watch(ctx: &egui::Context) {
    let _ = CTX.set(ctx.clone());
    GlobalHotKeyEvent::set_event_handler(Some(|ev: GlobalHotKeyEvent| {
        if ev.id() == ACTIVE.load(Ordering::Acquire) {
            if let Some(ctx) = CTX.get() {
                ctx.request_repaint_after(Duration::from_millis(8));
            }
            EVENTS
                .lock()
                .unwrap()
                .push_back(if ev.state() == HotKeyState::Pressed {
                    1
                } else {
                    11
                });
        }
    }));
}
static EVENTS: std::sync::Mutex<std::collections::VecDeque<usize>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());
pub fn action() -> usize {
    EVENTS.lock().unwrap().pop_front().unwrap_or(0)
}
pub const KEYS: [&str; 4] = [
    "Alt + Espaço",
    "Ctrl + Alt + Espaço",
    "Ctrl + Shift + D",
    "Ctrl + Shift + R",
];
pub struct Menu {
    manager: Option<GlobalHotKeyManager>,
    hot: Option<HotKey>,
}
impl Menu {
    pub unsafe fn new() -> (Self, String) {
        let manager = GlobalHotKeyManager::new().ok();
        (
            Self { manager, hot: None },
            "Menu de bandeja indisponível. Use a janela principal.".into(),
        )
    }
    pub fn key(&mut self, n: usize) -> Result<(), String> {
        let mgr = self
            .manager
            .as_ref()
            .ok_or("Atalho global indisponível. Use o botão de ditado.")?;
        let (mods, key) = match n {
            0 => (Modifiers::ALT, Code::Space),
            1 => (Modifiers::ALT | Modifiers::CONTROL, Code::Space),
            2 => (Modifiers::CONTROL | Modifiers::SHIFT, Code::KeyD),
            3 => (Modifiers::CONTROL | Modifiers::SHIFT, Code::KeyR),
            _ => return Err("Atalho inválido".into()),
        };
        let next = HotKey::new(Some(mods), key);
        if self.hot == Some(next) {
            return Ok(());
        }
        mgr.register(next)
            .map_err(|_| "Atalho indisponível. Selecione outra combinação ou use o botão.")?;
        if let Some(old) = self.hot {
            let _ = mgr.unregister(old);
        }
        self.hot = Some(next);
        ACTIVE.store(next.id(), Ordering::Release);
        Ok(())
    }
    pub fn label(&self, _label: &str) {}
}
impl Drop for Menu {
    fn drop(&mut self) {
        if let (Some(manager), Some(key)) = (&self.manager, self.hot) {
            let _ = manager.unregister(key);
        }
    }
}
pub fn show() {
    if let Some(ctx) = CTX.get() {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    }
}
pub fn register_documents() {}
pub fn prepare_documents() {}
pub fn pending_file() -> Option<std::path::PathBuf> {
    None
}

#[cfg(windows)]
pub fn front() -> i32 {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, GetWindowThreadProcessId,
    };
    let mut id = 0;
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), &mut id);
    }
    if id == std::process::id() {
        0
    } else {
        id as i32
    }
}

#[cfg(target_os = "linux")]
fn focused() -> Option<(i32, String)> {
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt};
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return None;
    }
    let (conn, screen) = x11rb::connect(None).ok()?;
    let atom = |s: &[u8]| conn.intern_atom(true, s).ok()?.reply().ok().map(|r| r.atom);
    let root = conn.setup().roots[screen].root;
    let property = |window, prop, kind: AtomEnum| {
        conn.get_property(false, window, prop, kind, 0, 256)
            .ok()?
            .reply()
            .ok()
    };
    let window = property(root, atom(b"_NET_ACTIVE_WINDOW")?, AtomEnum::WINDOW)?
        .value32()?
        .next()?;
    let pid = property(window, atom(b"_NET_WM_PID")?, AtomEnum::CARDINAL)?
        .value32()?
        .next()?;
    if pid == 0 || pid == std::process::id() {
        return None;
    }
    let class = property(window, AtomEnum::WM_CLASS.into(), AtomEnum::STRING)?;
    let name = class.value.split(|v| *v == 0).nth(1).unwrap_or_default();
    Some((pid as i32, String::from_utf8_lossy(name).to_string()))
}
#[cfg(target_os = "linux")]
pub fn front() -> i32 {
    focused().map_or(0, |v| v.0)
}
pub fn bundle(pid: i32) -> String {
    #[cfg(target_os = "linux")]
    if let Some((id, name)) = focused() {
        if id == pid {
            return name;
        }
    }
    #[cfg(windows)]
    if pid > 0 && pid == front() {
        use windows_sys::Win32::{
            Foundation::CloseHandle,
            System::Threading::{
                OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
            },
        };
        let mut name = [0u16; 1024];
        let mut size = name.len() as u32;
        // Query only the current foreground process, and return the basename.
        unsafe {
            let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid as u32);
            if !handle.is_null() {
                let found = QueryFullProcessImageNameW(handle, 0, name.as_mut_ptr(), &mut size);
                CloseHandle(handle);
                if found != 0 {
                    return String::from_utf16_lossy(&name[..size as usize])
                        .rsplit(char::from(92))
                        .next()
                        .unwrap_or_default()
                        .to_owned();
                }
            }
        }
    }
    let _ = pid;
    String::new()
}
pub fn trusted() -> bool {
    #[cfg(target_os = "linux")]
    if std::env::var_os("WAYLAND_DISPLAY").is_some() {
        return false;
    }
    enigo::Enigo::new(&Default::default()).is_ok()
}
// Keep X11 clipboard ownership alive beyond a single frame.
thread_local! {static BOARD:RefCell<Option<arboard::Clipboard>>=const{RefCell::new(None)};}
fn clipboard<T>(
    op: impl FnOnce(&mut arboard::Clipboard) -> Result<T, arboard::Error>,
) -> Option<T> {
    BOARD.with(|cell| {
        let mut slot = cell.try_borrow_mut().ok()?;
        if slot.is_none() {
            *slot = arboard::Clipboard::new().ok()
        }
        op(slot.as_mut()?).ok()
    })
}
pub fn copy(text: &str) -> bool {
    clipboard(|c| c.set_text(text)).is_some()
}
pub fn paste(pid: i32) -> bool {
    use enigo::{Direction, Enigo, Key, Keyboard};
    if pid <= 0 || pid != front() {
        return false;
    }
    let Ok(mut k) = Enigo::new(&Default::default()) else {
        return false;
    };
    if pid != front() || k.key(Key::Control, Direction::Press).is_err() {
        return false;
    }
    let sent = pid == front() && k.key(Key::Unicode('v'), Direction::Click).is_ok();
    let release = k.key(Key::Control, Direction::Release);
    sent && release.is_ok()
}
pub struct Restore {
    old: Option<String>,
    sent: String,
    due: Instant,
}
impl Restore {
    pub fn schedule(pid: i32, text: &str, delay: u64) -> Result<Self, String> {
        if pid <= 0 || pid != front() {
            return Err("Destino mudou. Use Copiar no histórico.".into());
        }
        if clipboard(|c| c.get().file_list()).is_some_and(|files| !files.is_empty())
            || clipboard(|c| c.get().html()).is_some_and(|html| !html.is_empty())
            || clipboard(|c| c.get_image()).is_some()
        {
            return Err("Área de transferência com conteúdo rico. Use Copiar no histórico.".into());
        }
        let old = clipboard(|c| c.get_text()).ok_or("Área sem texto restaurável. Use Copiar.")?;
        if !copy(text) {
            return Err("Não foi possível copiar.".into());
        }
        let mut r = Self {
            old: Some(old),
            sent: text.into(),
            due: Instant::now() + Duration::from_millis(delay.clamp(150, 5000)),
        };
        if !paste(pid) {
            r.finish();
            return Err("Não foi possível colar. Use Copiar.".into());
        }
        Ok(r)
    }
    pub fn ready(&self) -> bool {
        Instant::now() >= self.due
    }
    pub fn finish(&mut self) {
        if let Some(previous) = self.old.take() {
            if clipboard(|c| c.get_text()).as_ref() == Some(&self.sent) {
                copy(&previous);
            }
        }
    }
}
impl Drop for Restore {
    fn drop(&mut self) {
        self.finish()
    }
}
pub fn drag_png(_png: &[u8], _caption: &str) -> Result<(), String> {
    Err("Arraste nativo indisponível. Exporte o PNG e arraste pelo gerenciador de arquivos.".into())
}
pub struct Playback(voz_engine::Playback);
impl Playback {
    pub fn start(wav: &[u8]) -> Result<Self, String> {
        voz_engine::Playback::start(wav).map(Self)
    }
    pub fn active(&self) -> bool {
        self.0.active()
    }
}
