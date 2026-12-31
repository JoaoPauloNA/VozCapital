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

    fn CGEventCreateKeyboardEvent(source: Handle, key: u16, down: bool) -> Handle;
    fn CGEventSetFlags(event: Handle, flags: u64);
    fn CGEventPostToPid(pid: i32, event: Handle);
    fn CFRelease(obj: Handle);
}
static ACTION: Mutex<std::collections::VecDeque<(usize, Option<i32>)>> =
    Mutex::new(std::collections::VecDeque::new());
static APP: std::sync::OnceLock<eframe::egui::Context> = std::sync::OnceLock::new();
pub fn watch(ctx: &eframe::egui::Context) {
    let _ = APP.set(ctx.clone());
}
fn notify(n: usize) {
    // Resolve the application before the UI's next repaint can change focus.
    let origin = (n==1).then(front);
    ACTION.lock().unwrap().push_back((n,origin));
    if let Some(ctx) = APP.get() {
        ctx.request_repaint_of(eframe::egui::ViewportId::ROOT);
    }
}
pub fn action_with_origin() -> (usize,Option<i32>) {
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
    if pid <= 0 || pid == std::process::id() as i32 || target_access(pid).is_err() {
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
        if pid <= 0 || front() != pid || target_access(pid).is_err() {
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

// Check the specific grant before accessing the focused field.
#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightPostEventAccess() -> bool;
    fn CGEventSourceFlagsState(state: i32) -> u64;
    fn CGEventKeyboardSetUnicodeString(event: Handle, count: usize, text: *const u16);
}

// Preflight only. No access request or global event tap.
pub fn posting_allowed() -> bool {
    unsafe { CGPreflightPostEventAccess() }
}

pub fn target_access(pid: i32) -> Result<(), String> {
    let app = bundle(pid);
    if app.is_empty() {
        return Err("Destino sem identificador. Use Copiar.".into());
    }
    if crate::permission::status(&app)? {
        Ok(())
    } else if app=="com.openai.codex" {
        Err("Codex sem acesso confirmado. Após Autorizar, confira Solicitações recentes em Ignorar Proteção do Sistema e dos Apps.".into())
    } else {
        Err("Acessibilidade pendente para o editor escolhido. Confira Ajustes e use Copiar.".into())
    }
}
mod dictation {
    use super::*;
    use crate::live::{Dictation, Field};
    #[repr(C)]
    #[derive(Clone, Copy, PartialEq, Eq)]
    struct Range {
        start: isize,
        len: isize,
    }
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateApplication(pid: i32) -> Handle;
        static kCFBooleanTrue: Handle;
        static kCFBooleanFalse: Handle;
        fn CFBooleanGetTypeID()->usize;
        fn CFBooleanGetValue(value:Handle)->u8;
        fn AXUIElementGetPid(el:Handle,pid:*mut i32)->i32;
        fn AXUIElementCopyAttributeValue(el: Handle, k: id, out: *mut Handle) -> i32;
        fn AXUIElementCopyParameterizedAttributeValue(
            el: Handle,
            k: id,
            arg: Handle,
            out: *mut Handle,
        ) -> i32;
        fn AXUIElementCopyParameterizedAttributeNames(el:Handle,out:*mut Handle)->i32;
        fn CFAttributedStringGetTypeID()->usize;
        fn CFAttributedStringGetString(attr:Handle)->Handle;
        fn CFArrayGetCount(a:Handle)->isize;
        fn CFArrayGetValueAtIndex(a:Handle,index:isize)->Handle;
        fn AXUIElementIsAttributeSettable(el: Handle, k: id, res: *mut u8) -> i32;
        fn AXUIElementSetAttributeValue(el: Handle, k: id, arg: Handle) -> i32;
        fn AXUIElementSetMessagingTimeout(el: Handle, seconds: f32) -> i32;
        fn AXValueCreate(kind: u32, p: *const c_void) -> Handle;
        fn AXValueGetValue(obj: Handle, kind: u32, p: *mut c_void) -> u8;
        fn AXValueGetTypeID() -> usize;
        fn AXUIElementGetTypeID() -> usize;
        fn CFGetTypeID(obj: Handle) -> usize;
        fn CFStringGetTypeID() -> usize;
        fn CFNumberGetTypeID() -> usize;
        fn CFNumberGetValue(n: Handle, ty: i32, out: *mut c_void) -> u8;
        fn CFEqual(a: Handle, b: Handle) -> u8;
    }
    struct Owned(Handle);
    impl Drop for Owned {
        fn drop(&mut self) {
            unsafe { CFRelease(self.0) }
        }
    }
    const INCOMPAT: &str = "Campo incompatível com edição ao vivo. Use o histórico para copiar.";
    fn own(p: Handle) -> Result<Owned, String> {
        if p.is_null() {
            Err(INCOMPAT.into())
        } else {
            Ok(Owned(p))
        }
    }
    unsafe fn name(t: &str) -> id {
        NSString::alloc(nil).init_str(t)
    }
    struct Electron(i32,Owned);
    type TreeLease=crate::electron::Lease<Electron>;
    impl crate::electron::Tree for Electron{
        type Element=Owned;
        fn same_target(&self)->bool{
            front()==self.0 && bundle(self.0)=="com.openai.codex" && target_access(self.0).is_ok()
        }
        fn focused(&self)->Option<Owned>{self.1.get("AXFocusedUIElement").ok()}
        fn enabled(&self)->Option<bool>{
            let flag=self.1.get("AXManualAccessibility").ok()?;
            unsafe {
                if CFGetTypeID(flag.0)!=CFBooleanGetTypeID(){return None;}
                Some(CFBooleanGetValue(flag.0)!=0)
            }
        }
        fn set(&self,on:bool)->bool{
            if bundle(self.0)!="com.openai.codex" || target_access(self.0).is_err() || (on && front()!=self.0){return false}
            let value=unsafe{if on{kCFBooleanTrue}else{kCFBooleanFalse}};
            !value.is_null() && self.1.put("AXManualAccessibility",value).is_ok()
        }
    }
    fn focused_field(app:&Owned,pid:i32)->Result<(Owned,Option<TreeLease>),String>{
        if let Ok(field)=app.get("AXFocusedUIElement"){return Ok((field,None))}
        if bundle(pid)!="com.openai.codex"{return Err("Foco AX indisponível. Clique no editor.".into())}
        let second=unsafe{own(AXUIElementCreateApplication(pid))?};
        unsafe{AXUIElementSetMessagingTimeout(second.0,0.18);}
        crate::electron::acquire(Electron(pid,second))
    }
    impl Owned {
        fn belongs_to(&self,pid:i32)->bool{
            let mut actual=0;
            unsafe{AXUIElementGetPid(self.0,&mut actual)==0 && actual==pid}
        }
        fn get(&self, k: &str) -> Result<Self, String> {
            unsafe {
                let key = name(k);
                let mut v = null_mut();
                let err = AXUIElementCopyAttributeValue(self.0, key, &mut v);
                let _: () = msg_send![key, release];
                if err != 0 {
                    return Err(INCOMPAT.into());
                }
                own(v)
            }
        }
        fn as_text(&self) -> Result<String, String> {
            unsafe {
                if CFGetTypeID(self.0) != CFStringGetTypeID() {
                    return Err(INCOMPAT.into());
                }
                Ok(rust_string(self.0 as id))
            }
        }
        fn count(&self) -> Result<usize, String> {
            unsafe {
                let value = self.get("AXNumberOfCharacters")?;
                let mut n: i64 = 0;
                if CFGetTypeID(value.0) != CFNumberGetTypeID()
                    || CFNumberGetValue(value.0, 4, (&mut n as *mut i64).cast()) == 0
                    || n < 0
                {
                    return Err(INCOMPAT.into());
                }
                Ok(n as usize)
            }
        }
        fn selection(&self) -> Result<Range, String> {
            unsafe {
                let v = self.get("AXSelectedTextRange")?;
                let mut range = Range { start: 0, len: 0 };
                if CFGetTypeID(v.0) != AXValueGetTypeID()
                    || AXValueGetValue(v.0, 4, (&mut range as *mut Range).cast()) == 0
                    || range.start < 0
                    || range.len < 0
                {
                    return Err(INCOMPAT.into());
                }
                Ok(range)
            }
        }
        fn read(&self, range: Range) -> Result<String, String> {
            unsafe {
                if range.len == 0 {
                    return Ok(String::new());
                }
                let arg = own(AXValueCreate(4, (&range as *const Range).cast()))?;
                // AXAttributedStringForRange is also bounded. Never request
                // AXValue as a read fallback or infer text from a placeholder.
                for method in ["AXStringForRange","AXAttributedStringForRange"]{
                    let key=name(method);
                    let mut result=null_mut();
                    let err=AXUIElementCopyParameterizedAttributeValue(self.0,key,arg.0,&mut result);
                    let _: ()=msg_send![key,release];
                    if err!=0{continue}
                    let value=own(result)?;
                    let raw=if CFGetTypeID(value.0)==CFAttributedStringGetTypeID(){
                        CFAttributedStringGetString(value.0)
                    }else{value.0};
                    if raw.is_null() || CFGetTypeID(raw)!=CFStringGetTypeID(){return Err(INCOMPAT.into())}
                    let text=rust_string(raw as id);
                    if text.encode_utf16().count()!=range.len as usize{return Err(INCOMPAT.into())}
                    return Ok(text);
                }
                Err("Leitura do intervalo não suportada. Ditado somente na prévia.".into())
            }
        }
        fn supports_range(&self)->bool {
            unsafe{
                let mut names=null_mut();
                if AXUIElementCopyParameterizedAttributeNames(self.0,&mut names)!=0{return false}
                let Ok(list)=own(names)else{return false};
                ["AXStringForRange","AXAttributedStringForRange"].iter().any(|method|{
                    let key=name(method);
                    let ok=(0..CFArrayGetCount(list.0)).any(|i|CFEqual(CFArrayGetValueAtIndex(list.0,i),key.cast())!=0);
                    let _:()=msg_send![key,release];
                    ok
                })
            }
        }
        fn writable(&self, k: &str) -> bool {
            unsafe {
                let key = name(k);
                let mut yes = 0;
                let ok = AXUIElementIsAttributeSettable(self.0, key, &mut yes);
                let _: () = msg_send![key, release];
                ok == 0 && yes != 0
            }
        }
        fn put(&self, k: &str, v: Handle) -> Result<(), String> {
            unsafe {
                let key = name(k);
                let status = AXUIElementSetAttributeValue(self.0, key, v);
                let _: () = msg_send![key, release];
                if status != 0 {
                    return Err(INCOMPAT.into());
                }
                Ok(())
            }
        }
        fn subrole(&self) -> Result<String, String> {
            unsafe {
                let key = name("AXSubrole");
                let mut v = null_mut();
                let err = AXUIElementCopyAttributeValue(self.0, key, &mut v);
                let _: () = msg_send![key, release];
                match err {
                    0 => own(v)?.as_text(),
                    -25205 | -25212 => Ok(String::new()),
                    _ => Err(INCOMPAT.into()),
                }
            }
        }
        fn editable(&self) -> bool {
            let Ok(role) = self.get("AXRole").and_then(|v| v.as_text()) else {
                return false;
            };
            if !matches!(
                role.as_str(),
                "AXTextField" | "AXTextArea" | "AXComboBox" | "AXWebArea"
            ) {
                return false;
            }
            let Ok(sub) = self.subrole() else {
                return false;
            };
            !sub.to_ascii_lowercase().contains("secure")
                && !sub.to_ascii_lowercase().contains("password")
                && role != "AXWebArea"
        }
    }
    struct Destination {
        pid: i32,
        app: Owned,
        field: Owned,
        window: Owned,
        expected: String,
        native_at: Option<usize>,
        direct: bool,
        other: usize,
        left: String,
        right: String,
    }
    impl Destination {
        fn focused(&self) -> bool {
            unsafe {
                front() == self.pid
                    && target_access(self.pid).is_ok()
                    && self.field.belongs_to(self.pid)
                    && self.window.belongs_to(self.pid)
                    && self
                        .app
                        .get("AXFocusedUIElement")
                        .is_ok_and(|e| CFEqual(e.0, self.field.0) != 0)
                    && self
                        .app
                        .get("AXFocusedWindow")
                        .is_ok_and(|w| CFEqual(w.0, self.window.0) != 0)
                    && self.field.editable()
            }
        }
        fn matches(&self, at: usize, old: &str) -> bool {
            let n = old.encode_utf16().count();
            let l = self.left.encode_utf16().count();
            let r = self.right.encode_utf16().count();
            self.focused()
                && self.field.count() == Ok(self.other + n)
                && self
                    .field
                    .read(Range {
                        start: (at - l) as isize,
                        len: (l + n + r) as isize,
                    })
                    .is_ok_and(|v| v == format!("{}{}{}", self.left, old, self.right))
        }
    }
    impl Field for Destination {
        fn failure_stage(&self, at:usize, old:&str, initial:bool)->&'static str{
            if front()!=self.pid{return "Aplicativo de origem saiu do primeiro plano."}
            if target_access(self.pid).is_err(){return "A autorização do aplicativo de origem mudou."}
            let Ok(window)=self.app.get("AXFocusedWindow")else{return "Janela em foco não confirmada."};
            if unsafe{CFEqual(window.0,self.window.0)==0}{return "Janela de origem mudou."}
            let Ok(field)=self.app.get("AXFocusedUIElement")else{return "Editor em foco não informado pelo aplicativo."};
            if unsafe{CFEqual(field.0,self.field.0)==0}{return "Identidade do editor mudou. Clique novamente no campo."}
            if !self.focused(){return "Editor sem confirmação de segurança."}
            let Ok(selection)=self.field.selection()else{return "Seleção AX deixou de estar disponível."};
            let len=old.encode_utf16().count();
            let want=if initial{Range{start:at as isize,len:len as isize}}else{Range{start:(at+len) as isize,len:0}};
            if selection!=want{return "Cursor ou seleção mudou. Inserção suspensa."}
            match self.field.count(){
                Err(_)=>"O editor parou de informar o tamanho do texto.",
                Ok(n) if n!=self.other+len=>"A contagem de caracteres mudou.",
                _=>"O editor não confirmou a leitura do trecho protegido."
            }
        }
        fn may_settle(&self,at:usize,old:&str,new:&str)->bool{
            if !self.focused(){return false}
            let before=old.encode_utf16().count();
            let after=new.encode_utf16().count();
            let Ok(cursor)=self.field.selection()else{return false};
            let Ok(count)=self.field.count()else{return false};
            // A delayed AX publication can expose the old selection, or the
            // insertion cursor. A different range or owner is never adopted.
            let cursor_ok=cursor==Range{start:at as isize,len:before as isize}
                || cursor==Range{start:(at+before) as isize,len:0}
                || cursor==Range{start:(at+after) as isize,len:0};
            cursor_ok && (count==self.other+before || count==self.other+after) && self.focused()
        }
        fn direct(&self) -> bool {
            self.direct
        }
        fn owns_value(&self)->bool{
            self.native_at.is_none() && !self.direct && self.other==0 && bundle(self.pid)=="com.openai.codex"
        }
        fn unicode(&mut self, delta: &str) -> bool {
            if let Some(at)=self.native_at {
                // A native block appends at a caret. It never changes an AX
                // selection or attempts to erase a previously posted event.
                if !self.post_block(at,delta) { return false }
                self.expected.push_str(delta);
                return true
            }
            // Only this session owns the complete, initially empty plain field.
            if self.direct || self.other != 0 || !self.focused() {
                return false;
            }
            let Ok(range) = self.field.selection() else {
                return false;
            };
            if range.len != 0 || range.start < 0 || self.field.count() != Ok(range.start as usize) {
                return false;
            }
            let Ok(old) = self.field.read(Range {
                start: 0,
                len: range.start,
            }) else {
                return false;
            };
            if old != self.expected {
                return false;
            }
            let text = if self.owns_value(){delta.to_owned()}else{format!("{old}{delta}")};
            unsafe {
                let value = name(&text);
                let result = self.focused()
                    && self.field.selection() == Ok(range)
                    && self.field.count() == Ok(range.start as usize)
                    && self.field.read(Range {
                        start: 0,
                        len: range.start,
                    }) == Ok(old)
                    && self.focused()
                    && self.field.put("AXValue", value.cast()).is_ok();
                let _: () = msg_send![value, release];
                if result {
                    self.expected = text;
                }
                result
            }
        }
        fn check(&self, at: usize, old: &str, initial: bool) -> bool {
            let len = old.encode_utf16().count() as isize;
            let want = if initial {
                Range {
                    start: at as isize,
                    len,
                }
            } else {
                Range {
                    start: at as isize + len,
                    len: 0,
                }
            };
            self.focused() && self.field.selection() == Ok(want) && self.matches(at, old)
        }
        fn replace(&mut self, at: usize, old: &str, text: &str) -> Result<(), String> {
            unsafe {
                let range = Range {
                    start: at as isize,
                    len: old.encode_utf16().count() as isize,
                };
                let before = self.field.selection()?;
                if !self.focused() || !self.matches(at, old) {
                    return Err(INCOMPAT.into());
                }
                let select = |r: Range| -> Result<(), String> {
                    let arg = own(AXValueCreate(4, (&r as *const Range).cast()))?;
                    if !self.focused() {
                        return Err(INCOMPAT.into());
                    }
                    self.field.put("AXSelectedTextRange", arg.0)
                };
                if before != range {
                    select(range)?
                }
                if self.field.selection() != Ok(range) || !self.focused() || !self.matches(at, old)
                {
                    return Err(INCOMPAT.into());
                }
                let value = name(text);
                let result = if self.focused() {
                    self.field.put("AXSelectedText", value.cast())
                } else {
                    Err(INCOMPAT.into())
                };
                let _: () = msg_send![value, release];
                if result.is_err()
                    && self.focused()
                    && self.field.selection() == Ok(range)
                    && self.matches(at, old)
                {
                    let _ = select(before);
                }
                result
            }
        }
    }
    impl Destination {
        fn post_block(&self, at:usize, block:&str)->bool {
            let text:Vec<u16>=block.encode_utf16().collect();
            if text.is_empty() || text.len()>16 || self.native_at!=Some(at) {
                return false
            }
            unsafe {
                // Prepare both halves before the last check. Use a printable
                // physical key (A), never Return, Tab, a modifier or a shortcut.
                let Ok(down)=own(CGEventCreateKeyboardEvent(null_mut(),0,true)) else{return false};
                let Ok(up)=own(CGEventCreateKeyboardEvent(null_mut(),0,false)) else{return false};
                CGEventSetFlags(down.0,0);
                CGEventSetFlags(up.0,0);
                CGEventKeyboardSetUnicodeString(down.0,text.len(),text.as_ptr());
                let cursor=at+self.expected.encode_utf16().count();
                let gate=crate::native_text::Gate {
                    enabled:self.native_at.is_some(),
                    codex:bundle(self.pid)=="com.openai.codex"
                        && self.field.get("AXRole").and_then(|r|r.as_text()).as_deref()==Ok("AXTextArea"),
                    permission:posting_allowed() && target_access(self.pid).is_ok(),
                    unchanged:self.check(at,&self.expected,false),
                    focused:self.focused(),
                    selection:match self.field.selection(){
                        Ok(r) if r.start==cursor as isize=>r.len,
                        _=>return false,
                    },
                    modifiers:CGEventSourceFlagsState(0) | CGEventSourceFlagsState(1),
                };
                if !gate.allows() || front()!=self.pid {return false}
                // macOS targets a PID, not a control. Focus can still race
                // delivery. Never repeat an uncertain pair or switch routes.
                CGEventPostToPid(self.pid,down.0);
                CGEventPostToPid(self.pid,up.0);
                true
            }
        }
    }
    pub struct Session {
        d: Dictation,
        _tree:Option<TreeLease>,
        field: Destination,
        previous: String,
        before: String,
        native: bool,
        chunks: crate::native_text::Chunks,

    }
    impl Session {
        pub fn open(pid:i32,compatible:bool)->Result<Self,String>{
            Self::open_checked(pid,compatible,false,false)
        }
        pub fn empty_only(pid:i32)->Result<Self,String>{
            Self::open_checked(pid,false,true,false)
        }
        pub fn empty_only_with_mode(pid:i32, compatible:bool)->Result<Self,String>{
            Self::open_checked(pid,compatible,true,false)
        }
        pub fn open_dictation(pid:i32, compatible:bool, opt_in:bool)->Result<Self,String>{
            Self::open_checked(pid, compatible, false, opt_in)
        }
        fn open_checked(pid: i32, compatible: bool, empty:bool, opt_in:bool) -> Result<Self, String> {
            unsafe {
                if pid <= 0 || pid == std::process::id() as i32 || front() != pid {
                    return Err("Foque o campo de destino antes de ditar.".into());
                }
                target_access(pid)?;
                let app = own(AXUIElementCreateApplication(pid))?;
                AXUIElementSetMessagingTimeout(app.0, 0.18);
                let (field,tree)=focused_field(&app,pid)?;
                if front()!=pid || target_access(pid).is_err(){return Err("O campo perdeu foco ou autorização.".into());}
                if CFGetTypeID(field.0) != AXUIElementGetTypeID() || !field.belongs_to(pid) || !field.editable() {
                    return Err(INCOMPAT.into());
                }
                if empty && field.get("AXRole").and_then(|v|v.as_text()).as_deref()!=Ok("AXTextArea"){
                    return Err("Teste requer uma caixa de texto comum.".into());
                }
                let window = app.get("AXFocusedWindow").map_err(|_|"Janela ativa indisponível.".to_string())?;
                if !window.belongs_to(pid){return Err("Janela fora do destino.".into())}
                // The AXValue may contain an actual draft. Never ask for that
                // attribute or infer emptiness from a placeholder or the caret.
                let count=field.count().map_err(|_|"O tamanho AX está ausente. Não foi possível confirmar o conteúdo. Use a prévia.".to_string())?;
                let range=field.selection().map_err(|_|"Seleção AX indisponível. Clique na caixa de mensagem.".to_string())?;
                let at=usize::try_from(range.start).map_err(|_|"Cursor inválido.")?;
                let len=usize::try_from(range.len).map_err(|_|"Seleção inválida.")?;
                if empty && count != 0 {
                    let kind = if count == 1 {
                        "1 unidade UTF-16 pode ser texto, marcador ou quebra. Vazio não comprovado."
                    } else {
                        "Conteúdo ou marcador presente. Vazio não comprovado."
                    };
                    return Err(format!("{kind} AX contagem={count}, cursor={at}, seleção={len}."));
                }
                if empty && (at!=0 || len!=0){return Err(format!("Contagem zero com cursor={at} e seleção={len}. Posição inicial não confirmada."))}
                if len>4096 || at.checked_add(len).is_none_or(|sum|sum>count){return Err("Cursor ou seleção incompatível com o tamanho AX.".into())}
                if !field.supports_range(){return Err("Sem leitura por intervalo AX. Inserção indisponível; use a prévia local.".into())}
                let selected =
                    field.writable("AXSelectedTextRange") && field.writable("AXSelectedText");
                let codex_empty=count==0 && bundle(pid)=="com.openai.codex" && field.get("AXRole").and_then(|r|r.as_text()).is_ok_and(|r|matches!(r.as_str(),"AXTextArea"|"AXTextField"));
                // Choose exactly one route before writing. An accepted AX event
                // without readback must never cause a second mutation.
                let native = opt_in && !empty && bundle(pid)=="com.openai.codex";
                if native {
                    if len != 0 {return Err("Retire a seleção antes de usar digitação Unicode.".into());}
                    if field.get("AXRole").and_then(|r|r.as_text()).as_deref()!=Ok("AXTextArea") {
                        return Err("Digitação Unicode exige uma caixa de texto comum do Codex.".into());
                    }
                    if !posting_allowed(){return Err("Postagem não autorizada. Use a prévia local.".into());}
                }
                let direct = !native && selected && !(codex_empty && at == 0 && len == 0
                    && field.writable("AXValue"));
                if !native && !direct && count!=0{
                    return Err("Campo com texto ou marcador sem seleção gravável. Não substituí o conteúdo.".into());
                }
                if !native && !direct && (!(compatible||codex_empty) || count != 0 || !field.writable("AXValue")) {
                    return Err("Sem escrita direta. Ative Compatibilidade em Ditado e use um campo vazio com AXValue gravável.".into());
                }
                if front()!=pid || target_access(pid).is_err()
                    || !app.get("AXFocusedUIElement").is_ok_and(|v|CFEqual(v.0,field.0)!=0)
                    || !app.get("AXFocusedWindow").is_ok_and(|v|CFEqual(v.0,window.0)!=0)
                    || !field.editable() || field.count()!=Ok(count) || field.selection()!=Ok(range){
                    return Err("O destino mudou durante a captura. Pare e tente novamente.".into())
                }
                let previous = field.read(range)?;
                let l = at.min(16);
                let r = (count - at - len).min(16);
                let left = field.read(Range {
                    start: (at - l) as isize,
                    len: l as isize,
                })?;
                let right = field.read(Range {
                    start: (at + len) as isize,
                    len: r as isize,
                })?;
                let field = Destination {
                    pid,
                    app,
                    field,
                    window,
                    expected: String::new(),
                    native_at:native.then_some(at),
                    direct,
                    other: count - len,
                    left,
                    right,
                };
                let d = Dictation::new(at, previous.clone());
                if !field.check(at, &previous, true) {
                    return Err(field.failure_stage(at,&previous,true).into());
                }
                Ok(Self { d, _tree:tree, field, previous, before:String::new(), native, chunks:Default::default() })
            }
        }
        pub fn clear_probe(mut self)->Result<(),String>{
            self.test_empty()?;
            self.d.patch(&mut self.field,"")?;self.wait_for_probe()
        }
        pub fn test_empty(&self) -> Result<(), String> {
            if self.field.other == 0 && self.previous.is_empty() {
                Ok(())
            } else {
                Err("Teste requer campo vazio.".into())
            }
        }
        pub fn status(&self) -> &'static str {
            if !self.d.active() {
                return "Inserção suspensa • confira a prévia";
            }
            if self.native {return "Unicode • prévia local, apenas ditado final no campo"}
            if self.d.pending(){return "Escrita enviada • aguardando confirmação AX"}
            if self.d.modified(){
                return "Prévia confirmada no campo";
            }
            if self.field.direct {
                "AXSelectedText • aguardando prévia"
            } else {
                "AXValue • aguardando prévia"
            }
        }
        fn metadata(&self) -> String {
            if !self.field.focused() { return "destino alterado".into(); }
            let count = self.field.field.count().map(|n| n.to_string()).unwrap_or_else(|_| "?".into());
            let selection = self.field.field.selection()
                .map(|r| format!("{},{}",r.start,r.len)).unwrap_or_else(|_| "?".into());
            format!("n={count} seleção={selection}")
        }
        fn begin_write(&mut self) {
            if self.d.active() && !self.pending() {
                self.before = self.metadata();
            }
        }
        pub fn native(&self)->bool { self.native }
        pub fn preview(&mut self, text: &str) -> Result<(), String> {
            if self.native { return Err("Modo Unicode aceita somente o resultado final.".into()) }
            self.begin_write();
            self.d.preview(&mut self.field, text)
        }
        // Only for command-line diagnostics, never called by an egui frame.
        pub fn wait_for_probe(&mut self)->Result<(),String>{
            while self.pending(){
                std::thread::sleep(std::time::Duration::from_millis(16));
                if !self.tick(){return Err(self.failure().into())}
            }
            Ok(())
        }
        pub fn pending(&self)->bool { self.d.active() && (self.d.pending() || self.chunks.more()) }
        pub fn failure(&self) -> String {
            if front()!=self.field.pid {return "Aplicativo em foco mudou. Inserção suspensa.".into()}
            if target_access(self.field.pid).is_err(){return "Destino sem autorização confirmada.".into()}
            if !self.field.focused(){return "Campo, janela ou proteção mudou. Inserção suspensa.".into()}
            let method=if self.native {"Unicode PID"}else if self.field.direct {"AXSelectedText"} else {"AXValue"};
            let after=self.metadata();
            let status=if self.native {
                "Envio Unicode interrompido. Confira foco, cursor, modificadores e autorização de postagem."
            } else if self.before==after {
                "Metadados inalterados. Escrita sem confirmação."
            } else {
                "Cursor, contagem ou trecho sem confirmação."
            };
            format!("{status} {method} antes [{}] depois [{after}]. Confira o campo. Sem repetição.", self.before)
        }
        pub fn tick(&mut self) -> bool {
            if self.native && self.d.active() && !self.d.pending() && !self.chunks.more() {
                let Some(at)=self.field.native_at else {return false};
                if !self.field.check(at,&self.field.expected,false) {
                    self.d.invalidate();
                    return false
                }
            }
            if self.native && self.d.active() && !self.d.pending() && self.chunks.more() {
                self.begin_write();
                // Consume before dispatch. No retry, no fallback to AX or clipboard.
                let block = format!("{}{}", self.field.expected, self.chunks.consume().unwrap());
                if self.d.patch(&mut self.field,&block).is_err() {
                    self.d.invalidate();
                    return false
                }
            }
            if self.d.pending(){return self.d.settle(&self.field)}
            if self.d.active() && !self.field.focused() {
                self.d.invalidate();
            }
            self.d.active()
        }
        pub fn patch(&mut self, text: &str) -> Result<(), String> {
            if self.native {
                if self.pending() || !self.d.active() || !self.field.expected.is_empty() {
                    return Err("Envio suspenso. Revise o campo e o resultado em Ditado.".into());
                }
                self.chunks=crate::native_text::Chunks::new(text)?;
                return Ok(())
            }
            self.begin_write();
            self.d.patch(&mut self.field, text)
        }
        pub fn cancel(mut self) -> Result<(), String> {
            if self.native {return Ok(())}
            if !self.field.direct && self.d.modified() {
                return Err(
                    "Prévia mantida para proteger o campo compatível. Revise manualmente.".into(),
                );
            }
            if self.d.modified() {
                self.d.patch(&mut self.field, &self.previous)?;
            }
            Ok(())
        }
    }
}
pub use dictation::Session;

// An unattached NSTextView exercises AppKit's text storage, cursor and selection.
// No NSWorkspace, AX trust request, pasteboard, keyboard event or microphone.
pub fn synthetic_editor(wav: &std::path::Path, model: &std::path::Path) -> Result<(), String> {
    use crate::live::{Dictation, Field};
    use cocoa::foundation::NSRange;
    struct Local {
        id: id,
        focused: bool,
    }
    impl Drop for Local {
        fn drop(&mut self) {
            unsafe {
                let _: () = msg_send![self.id, release];
            }
        }
    }
    impl Local {
        fn read(&self) -> String {
            unsafe { rust_string(msg_send![self.id, string]) }
        }
        fn select(&self, at: usize, n: usize) {
            unsafe {
                let _: () = msg_send![self.id,setSelectedRange:NSRange::new(at as _,n as _)];
            }
        }
        fn set(&self, t: &str) {
            unsafe {
                let s = NSString::alloc(nil).init_str(t);
                let _: () = msg_send![self.id,setString:s];
                let _: () = msg_send![s, release];
            }
        }
    }
    impl Field for Local {
        fn check(&self, at: usize, old: &str, initial: bool) -> bool {
            unsafe {
                let r: NSRange = msg_send![self.id, selectedRange];
                let count = old.encode_utf16().count();
                self.focused
                    && r.location as usize == if initial { at } else { at + count }
                    && r.length as usize == if initial { count } else { 0 }
                    && self
                        .read()
                        .encode_utf16()
                        .skip(at)
                        .take(count)
                        .eq(old.encode_utf16())
            }
        }
        fn replace(&mut self, at: usize, old: &str, text: &str) -> Result<(), String> {
            unsafe {
                let value = NSString::alloc(nil).init_str(text);
                let range = NSRange::new(at as _, old.encode_utf16().count() as _);
                let _: () = msg_send![self.id,insertText:value replacementRange:range];
                let _: () = msg_send![value, release];
                Ok(())
            }
        }
    }
    unsafe {
        let _pool: id = msg_send![class!(NSAutoreleasePool), new];
        let _: id = msg_send![class!(NSApplication), sharedApplication];
        let view: id = msg_send![class!(NSTextView), new];
        assert!(view != nil);
        let mut f = Local {
            id: view,
            focused: true,
        };
        let audio = voz_engine::read_audio(wav)?;
        let p = voz_engine::transcribe(model, &audio[..audio.len().min(16_000 * 3)], "pt", "")?;
        let t = voz_engine::transcribe(model, &audio, "pt", "")?;
        assert!(t.to_lowercase().contains("cidade") && !p.is_empty());
        let reset = |f: &mut Local| {
            f.focused = true;
            f.set("ABClegenda\nFim");
            f.select(3, 7);
            Dictation::new(3, "legenda".into())
        };
        let mut d = reset(&mut f);
        d.patch(&mut f, &p)?;
        assert_eq!(f.read(), format!("ABC{p}\nFim"));
        println!("Prévia real: {p}");
        d.patch(&mut f, &t)?;
        d.patch(&mut f, &t)?;
        assert_eq!(f.read(), format!("ABC{t}\nFim"));
        println!("Final: {t}");
        d.patch(&mut f, "legenda")?;
        assert_eq!(f.read(), "ABClegenda\nFim");
        let mut d = reset(&mut f);
        d.patch(&mut f, "Olá 🌐\nNovo")?;
        f.focused = false;
        assert!(d.patch(&mut f, "outra").is_err());
        assert_eq!(f.read(), "ABCOlá 🌐\nNovo\nFim");
        let mut d = reset(&mut f);
        d.patch(&mut f, "teste")?;
        f.select(2, 0);
        assert!(d.patch(&mut f, "outra").is_err());
        assert_eq!(f.read(), "ABCteste\nFim");
        let mut d = reset(&mut f);
        d.patch(&mut f, "teste")?;
        f.set("ABCtexto\nFim");
        f.select(8, 0);
        assert!(d.patch(&mut f, "outra").is_err());
        assert_eq!(f.read(), "ABCtexto\nFim");
        println!("NSTextView próprio: revisão, seleção, foco simulado, edição, cursor, multilinha e cancelamento passaram.");
    }
    Ok(())
}
