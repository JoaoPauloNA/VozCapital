// AppKit objects and Carbon callbacks are confined to the application's main thread.
use cocoa::{
    base::{id, nil, YES},
    foundation::NSString,
};
use objc::{
    class,
    declare::ClassDecl,
    msg_send,
    runtime::{Object, Sel},
    sel, sel_impl,
};
use std::{ffi::c_void, ptr::null_mut, sync::Mutex};
type Handle = *mut c_void;
#[repr(C)]
#[derive(Clone, Copy)]
struct KeyId {
    sig: u32,
    id: u32,
}
#[repr(C)]
struct Spec {
    class: u32,
    kind: u32,
}
#[link(name = "Carbon", kind = "framework")]
extern "C" {
    fn RegisterEventHotKey(
        code: u32,
        flags: u32,
        id: KeyId,
        target: Handle,
        options: u32,
        result: *mut Handle,
    ) -> i32;
    fn UnregisterEventHotKey(key: Handle) -> i32;
    fn GetApplicationEventTarget() -> Handle;
    fn InstallEventHandler(
        target: Handle,
        callback: extern "C" fn(Handle, Handle, Handle) -> i32,
        count: u32,
        spec: *const Spec,
        user: Handle,
        result: *mut Handle,
    ) -> i32;
    fn GetEventKind(event: Handle) -> u32;
    fn GetEventParameter(
        event: Handle,
        name: u32,
        ty: u32,
        actual: *mut u32,
        size: u32,
        out: *mut u32,
        data: *mut KeyId,
    ) -> i32;
}
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
    fn CGEventCreateKeyboardEvent(source: Handle, key: u16, down: bool) -> Handle;
    fn CGEventSetFlags(event: Handle, flags: u64);
    fn CGEventPostToPid(pid: i32, event: Handle);
    fn CFRelease(obj: Handle);
}
static ACTION: Mutex<std::collections::VecDeque<usize>> =
    Mutex::new(std::collections::VecDeque::new());
static APP: std::sync::OnceLock<eframe::egui::Context> = std::sync::OnceLock::new();
pub fn watch(ctx: &eframe::egui::Context) {
    let _ = APP.set(ctx.clone());
}
fn notify(n: usize) {
    ACTION.lock().unwrap().push_back(n);
    if let Some(ctx) = APP.get() {
        ctx.request_repaint_of(eframe::egui::ViewportId::ROOT);
    }
}
pub fn action() -> usize {
    ACTION.lock().unwrap().pop_front().unwrap_or_default()
}
extern "C" fn pressed(_: Handle, event: Handle, _: Handle) -> i32 {
    #[allow(non_snake_case)]
    let mut key = KeyId { sig: 0, id: 0 };
    unsafe {
        let status = GetEventParameter(
            event,
            u32::from_be_bytes(*b"----"),
            u32::from_be_bytes(*b"hkid"),
            null_mut(),
            8,
            null_mut(),
            &mut key,
        );
        if status == 0 && key.sig == u32::from_be_bytes(*b"VozC") {
            #[allow(non_snake_case)]
            let keyReleased = GetEventKind(event) == 6;
            if !keyReleased {
                notify(key.id as usize)
            } else if key.id == 1 {
                notify(11)
            }
            0
        } else {
            -9874
        }
    }
}
extern "C" fn menu_action(_: &Object, _: Sel, sender: id) {
    let tag: usize = unsafe { msg_send![sender, tag] };
    notify(tag);
}
pub const KEYS: [&str; 4] = ["⌥ Espaço", "⌃ ⌥ Espaço", "⌘ ⇧ D", "⌃ ⇧ R"];
pub struct Menu {
    item: id,
    hot: Handle,
}
unsafe fn register(code: u32, mods: u32, n: u32) -> Result<Handle, String> {
    let mut result = null_mut();
    let err = RegisterEventHotKey(
        code,
        mods,
        KeyId {
            sig: u32::from_be_bytes(*b"VozC"),
            id: n,
        },
        GetApplicationEventTarget(),
        0,
        &mut result,
    );
    if err == 0 {
        Ok(result)
    } else {
        Err(format!("Atalho ocupado ou indisponível ({err})."))
    }
}
impl Menu {
    pub unsafe fn new() -> (Self, String) {
        let bar: id = msg_send![class!(NSStatusBar), systemStatusBar];
        let item: id = msg_send![bar,statusItemWithLength:-1.0f64];
        let _: id = msg_send![item, retain];
        let menu: id = msg_send![class!(NSMenu), new];
        let mut cls = ClassDecl::new("VozCapitalActions", class!(NSObject)).unwrap();
        cls.add_method(
            sel!(choose:),
            menu_action as extern "C" fn(&Object, Sel, id),
        );
        let target: id = msg_send![cls.register(), new];
        let app: id = msg_send![class!(NSApplication), sharedApplication];
        let main: id = msg_send![app, mainMenu];
        if main != nil {
            let heading: id = msg_send![main,addItemWithTitle:NSString::alloc(nil).init_str("Janela") action:null_mut::<c_void>() keyEquivalent:NSString::alloc(nil).init_str("")];
            let child: id = msg_send![class!(NSMenu), new];
            let _: () = msg_send![heading,setSubmenu:child];
            let close: id = msg_send![child,addItemWithTitle:NSString::alloc(nil).init_str("Fechar janela") action:sel!(choose:) keyEquivalent:NSString::alloc(nil).init_str("w")];
            let _: () = msg_send![close,setTarget:target];
            let _: () = msg_send![close,setTag:18usize];
        }
        for (index, title) in [
            "Iniciar ou parar",
            "Trocar modo",
            "Abrir VozCapital",
            "Importar áudio",
            "Cancelar",
            "Ajustes",
            "Encerrar",
            "Histórico",
            "Entrada de som do Mac",
            "Desenho",
            "Reuniões",
            "Modos",
            "Escolher microfone…",
            "Iniciar reunião",
            "Retomar janela da reunião",
        ]
        .iter()
        .enumerate()
        {
            let row: id = msg_send![menu,addItemWithTitle:NSString::alloc(nil).init_str(title) action:sel!(choose:) keyEquivalent:NSString::alloc(nil).init_str("")];
            let _: () = msg_send![row,setTarget:target];
            let _: () =
                msg_send![row,setTag:if index==0{10usize}else if index>=9{index+3}else{index+1}];
        }
        let _: () = msg_send![item,setMenu:menu];
        let status = InstallEventHandler(
            GetApplicationEventTarget(),
            pressed,
            2,
            [
                Spec {
                    class: u32::from_be_bytes(*b"keyb"),
                    kind: 5,
                },
                Spec {
                    class: u32::from_be_bytes(*b"keyb"),
                    kind: 6,
                },
            ]
            .as_ptr(),
            null_mut(),
            null_mut(),
        );
        let error = if status != 0 {
            "Falha no registro dos atalhos.".into()
        } else {
            let mut errors = Vec::new();
            if let Err(e) = register(40, 2048 | 512, 2) {
                errors.push(e)
            }
            for (i, code) in [18, 19, 20, 21, 23, 22].into_iter().enumerate() {
                if let Err(e) = register(code, 256 | 512, 30 + i as u32) {
                    errors.push(format!("Modo {}: {}", i + 1, e));
                }
            }
            errors.join("  •  ")
        };
        (
            Self {
                item,
                hot: null_mut(),
            },
            error,
        )
    }
    pub fn key(&mut self, n: usize) -> Result<(), String> {
        unsafe {
            let (key, mods) = [
                (49, 2048),
                (49, 2048 | 4096),
                (2, 256 | 512),
                (15, 4096 | 512),
            ][n];
            let next = register(key, mods, 1)?;
            if !self.hot.is_null() {
                UnregisterEventHotKey(self.hot);
            }
            self.hot = next;
            Ok(())
        }
    }
    pub fn label(&self, label: &str) {
        unsafe {
            let button: id = msg_send![self.item, button];
            let s = NSString::alloc(nil).init_str(label);
            let _: () = msg_send![button,setTitle:s];
            let _: () = msg_send![s, release];
        }
    }
}
pub fn trusted() -> bool {
    unsafe { AXIsProcessTrusted() }
}
pub fn front() -> i32 {
    unsafe {
        let w: id = msg_send![class!(NSWorkspace), sharedWorkspace];
        let app: id = msg_send![w, frontmostApplication];
        msg_send![app, processIdentifier]
    }
}
pub fn copy(text: &str) -> bool {
    unsafe {
        let board: id = msg_send![class!(NSPasteboard), generalPasteboard];
        let _: isize = msg_send![board, clearContents];
        let value = NSString::alloc(nil).init_str(text);
        let ty = NSString::alloc(nil).init_str("public.utf8-plain-text");
        let ok: bool = msg_send![board,setString:value forType:ty];
        let _: () = msg_send![value, release];
        let _: () = msg_send![ty, release];
        ok == YES
    }
}
pub fn paste(pid: i32) -> bool {
    if pid <= 0 || pid == std::process::id() as i32 || !trusted() {
        return false;
    }
    // Never reactivate a previous editor if the user has changed applications.
    if !(front() == pid) {
        return false;
    }
    unsafe {
        let board: id = msg_send![class!(NSPasteboard), generalPasteboard];
        let changes: isize = msg_send![board, changeCount];
        for down in [true, false] {
            if down {
                let current: isize = msg_send![board, changeCount];
                if current != changes || front() != pid {
                    return false;
                }
            }
            let event = CGEventCreateKeyboardEvent(null_mut(), 9, down);
            if event.is_null() {
                return false;
            }
            CGEventSetFlags(event, 1 << 20);
            CGEventPostToPid(pid, event);
            CFRelease(event);
        }
    }
    true
}
pub fn show() {
    unsafe {
        let app: id = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app,activateIgnoringOtherApps:YES];
    }
}

// Keep playback in memory even if the app exits while a clip is playing.
pub struct Playback(id);
impl Playback {
    pub fn start(wav: &[u8]) -> Result<Self, String> {
        unsafe {
            let data: id = msg_send![class!(NSData),dataWithBytes:wav.as_ptr() length:wav.len()];
            let sound: id = msg_send![class!(NSSound), alloc];
            let sound: id = msg_send![sound,initWithData:data];
            if sound != nil {
                let audio = Self(sound);
                let started: bool = msg_send![sound, play];
                if started {
                    return Ok(audio);
                }
            }
        }
        Err("Não foi possível reproduzir este áudio.".into())
    }
    pub fn active(&self) -> bool {
        unsafe { msg_send![self.0, isPlaying] }
    }
}
impl Drop for Playback {
    fn drop(&mut self) {
        unsafe {
            let _: () = msg_send![self.0, stop];
            let _: () = msg_send![self.0, release];
        }
    }
}

unsafe fn rust_string(s: id) -> String {
    if s == nil {
        return String::new();
    }
    let ptr: *const std::ffi::c_char = msg_send![s, UTF8String];
    if ptr.is_null() {
        String::new()
    } else {
        std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned()
    }
}
pub fn bundle(pid: i32) -> String {
    unsafe {
        let app: id =
            msg_send![class!(NSRunningApplication),runningApplicationWithProcessIdentifier:pid];
        if app == nil {
            return String::new();
        }
        rust_string(msg_send![app, bundleIdentifier])
    }
}
pub struct Restore {
    previous: Option<String>,
    count: isize,
    due: std::time::Instant,
}
impl Restore {
    pub fn schedule(pid: i32, text: &str, delay: u64) -> Result<Self, String> {
        if pid <= 0 || front() != pid || !trusted() {
            return Err("Confira o foco e a Acessibilidade. Use Copiar no histórico.".into());
        }
        unsafe {
            let board: id = msg_send![class!(NSPasteboard), generalPasteboard];
            let before: isize = msg_send![board, changeCount];
            let items: id = msg_send![board, pasteboardItems];
            let n: usize = msg_send![items, count];
            let previous = if n == 0 {
                None
            } else {
                let item: id = msg_send![items,objectAtIndex:0usize];
                let types: id = msg_send![item, types];
                let count: usize = msg_send![types, count];
                let ty = NSString::alloc(nil).init_str("public.utf8-plain-text");
                let plain: bool = msg_send![types,containsObject:ty];
                let _: () = msg_send![ty, release];
                if n != 1 || count != 1 || !plain {
                    return Err(
                        "Área de transferência complexa preservada. Copie o texto manualmente."
                            .into(),
                    );
                }
                let kind: id = msg_send![types,objectAtIndex:0usize];
                let value: id = msg_send![item,stringForType:kind];
                if value == nil {
                    return Err("Cópia anterior indisponível.".into());
                }
                Some(rust_string(value))
            };
            let current: isize = msg_send![board, changeCount];
            if current != before || front() != pid || !copy(text) {
                return Err("Destino ou cópia alterada.".into());
            }
            let count: isize = msg_send![board, changeCount];
            let mut restore = Self {
                previous,
                count,
                due: std::time::Instant::now()
                    + std::time::Duration::from_millis(delay.clamp(150, 5000)),
            };
            if !paste(pid) {
                restore.finish();
                return Err("Destino alterado. Use o histórico.".into());
            }
            Ok(restore)
        }
    }
    pub fn ready(&self) -> bool {
        std::time::Instant::now() >= self.due
    }
    pub fn finish(&mut self) {
        unsafe {
            let board: id = msg_send![class!(NSPasteboard), generalPasteboard];
            let current: isize = msg_send![board, changeCount];
            if current == self.count {
                if let Some(t) = self.previous.take() {
                    copy(&t);
                } else {
                    let _: isize = msg_send![board, clearContents];
                }
            }
        }
    }
}

// Install missing application delegate methods without replacing handlers owned by winit.
static FILES: Mutex<std::collections::VecDeque<std::path::PathBuf>> =
    Mutex::new(std::collections::VecDeque::new());
extern "C" fn open_urls(_: &Object, _: Sel, _: id, urls: id) {
    unsafe {
        let n: usize = msg_send![urls, count];
        for index in 0..n {
            let url: id = msg_send![urls,objectAtIndex:index];
            let file: bool = msg_send![url, isFileURL];
            if file {
                let path = rust_string(msg_send![url, path]);
                if !path.is_empty() {
                    FILES.lock().unwrap().push_back(path.into());
                }
            }
        }
        notify(3);
    }
}
extern "C" fn reopen(_: &Object, _: Sel, _: id, _: bool) -> bool {
    notify(3);
    true
}
#[link(name = "objc")]
extern "C" {
    fn object_getClass(obj: id) -> *mut c_void;
    fn class_addMethod(
        cls: *mut c_void,
        name: Sel,
        imp: *const c_void,
        signature: *const std::ffi::c_char,
    ) -> bool;
}
pub fn register_documents() {
    unsafe {
        let app: id = msg_send![class!(NSApplication), sharedApplication];
        let delegate: id = msg_send![app, delegate];
        if delegate != nil {
            let cls = object_getClass(delegate);
            class_addMethod(
                cls,
                sel!(application:openURLs:),
                open_urls as *const c_void,
                b"v@:@@\0".as_ptr().cast(),
            );
            class_addMethod(
                cls,
                sel!(applicationShouldHandleReopen:hasVisibleWindows:),
                reopen as *const c_void,
                b"B@:@B\0".as_ptr().cast(),
            );
        }
    }
}
pub fn pending_file() -> Option<std::path::PathBuf> {
    FILES.lock().unwrap().pop_front()
}

// AppKit delivers the first Finder request before eframe constructs the first view.
extern "C" fn will_launch(_: &Object, _: Sel, _: id) {
    register_documents()
}
pub fn prepare_documents() {
    unsafe {
        let mut bridge = ClassDecl::new("VozCapitalLaunchObserver", class!(NSObject)).unwrap();
        bridge.add_method(
            sel!(beforeLaunch:),
            will_launch as extern "C" fn(&Object, Sel, id),
        );
        let observer: id = msg_send![bridge.register(), new];
        let center: id = msg_send![class!(NSNotificationCenter), defaultCenter];
        let name = NSString::alloc(nil).init_str("NSApplicationWillFinishLaunchingNotification");
        let _: () = msg_send![center,addObserver:observer selector:sel!(beforeLaunch:) name:name object:nil];
        let _: () = msg_send![name, release];
    }
}

// Provide PNG bytes lazily to the drag pasteboard without creating a temporary
// document or touching the user's general clipboard.
extern "C" fn allow_copy(_: &Object, _: Sel, _: id, _: isize) -> usize {
    1
}
pub fn drag_png(png: &[u8], caption: &str) -> Result<(), String> {
    use cocoa::foundation::{NSPoint, NSRect, NSSize};
    unsafe {
        let app: id = msg_send![class!(NSApplication), sharedApplication];
        let window: id = msg_send![app, keyWindow];
        if window == nil {
            return Err("Ative a janela para arrastar.".into());
        }
        let view: id = msg_send![window, contentView];
        let position: NSPoint = msg_send![window, mouseLocationOutsideOfEventStream];
        let number: isize = msg_send![window, windowNumber];
        let uptime: id = msg_send![class!(NSProcessInfo), processInfo];
        let time: f64 = msg_send![uptime, systemUptime];
        // Winit may have finished dispatching the original event by this frame.
        // This local event is used only as the drag's anchor, never posted to the system.
        let event: id = msg_send![class!(NSEvent),mouseEventWithType:6usize location:position modifierFlags:0usize timestamp:time windowNumber:number context:nil eventNumber:0isize clickCount:1isize pressure:1f32];
        if event == nil {
            return Err("Arraste indisponível.".into());
        }
        let data: id = msg_send![class!(NSData),dataWithBytes:png.as_ptr() length:png.len()];
        let image: id = msg_send![class!(NSImage), alloc];
        let image: id = msg_send![image,initWithData:data];
        if image == nil {
            return Err("Prévia inválida.".into());
        }
        let size: NSSize = msg_send![image, size];
        let width = 150_f64.min(120. * size.width / size.height.max(1.));
        let h = width * size.height / size.width.max(1.);
        let rect = NSRect::new(
            NSPoint::new(position.x - 12., position.y - h + 12.),
            NSSize::new(width, h),
        );
        let board: id = msg_send![class!(NSPasteboardItem), new];
        let ty = NSString::alloc(nil).init_str("public.png");
        let ok: bool = msg_send![board,setData:data forType:ty];
        let _: () = msg_send![ty, release];
        if !caption.is_empty() {
            let t = NSString::alloc(nil).init_str("public.utf8-plain-text");
            let val = NSString::alloc(nil).init_str(caption);
            let _: bool = msg_send![board,setString:val forType:t];
            let _: () = msg_send![val, release];
            let _: () = msg_send![t, release];
        }
        let drag: id = msg_send![class!(NSDraggingItem), alloc];
        let drag: id = msg_send![drag,initWithPasteboardWriter:board];
        let _: () = msg_send![drag,setDraggingFrame:rect contents:image];
        let objects: id = msg_send![class!(NSArray),arrayWithObject:drag];
        let source = if let Some(cls) = objc::runtime::Class::get("VozCapitalImageSource") {
            cls
        } else {
            let mut cls = ClassDecl::new("VozCapitalImageSource", class!(NSObject)).unwrap();
            cls.add_method(
                sel!(draggingSession:sourceOperationMaskForDraggingContext:),
                allow_copy as extern "C" fn(&Object, Sel, id, isize) -> usize,
            );
            cls.register()
        };
        let sender: id = msg_send![source, new];
        let session: id = if ok {
            msg_send![view,beginDraggingSessionWithItems:objects event:event source:sender]
        } else {
            nil
        };
        let _: () = msg_send![sender, autorelease];
        let _: () = msg_send![drag, release];
        let _: () = msg_send![board, release];
        let _: () = msg_send![image, release];
        if session == nil {
            return Err("Não foi possível iniciar o arraste. Exporte o PNG.".into());
        }
        Ok(())
    }
}

pub fn window_visible(yes: bool) {
    unsafe {
        let app: id = msg_send![class!(NSApplication), sharedApplication];
        let windows: id = msg_send![app, windows];
        let count: usize = msg_send![windows, count];
        for i in 0..count {
            let w: id = msg_send![windows,objectAtIndex:i];
            let name = rust_string(msg_send![w, title]);
            if name == "VozCapital" {
                if yes {
                    let _: () = msg_send![w,makeKeyAndOrderFront:nil];
                } else {
                    let _: () = msg_send![w,orderOut:nil];
                }
            }
        }
    }
}
