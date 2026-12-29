//! Main-thread WebKit fixture. No external application, TCC or pasteboard.
#![allow(unexpected_cfgs, deprecated)]
#[allow(dead_code)]
#[cfg(target_os = "macos")]
#[path = "../src/live.rs"]
mod live;

#[cfg(target_os = "macos")]
#[link(name = "WebKit", kind = "framework")]
extern "C" {}

#[cfg(target_os = "macos")]
mod fixture {
    use super::live::{Dictation, Field};
    use cocoa::{
        base::{id, nil},
        foundation::{NSPoint, NSRect, NSSize, NSString},
    };
    use objc::{class, msg_send, sel, sel_impl};
    use std::time::{Duration, Instant};

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateApplication(pid: i32) -> id;
        fn AXUIElementCopyAttributeValue(el: id, key: id, out: *mut id) -> i32;
        fn AXUIElementGetPid(el: id, pid: *mut i32) -> i32;
        fn AXUIElementSetAttributeValue(el: id, key: id, value: id) -> i32;
        fn AXUIElementIsAttributeSettable(el: id, key: id, flag: *mut u8) -> i32;
        fn CFRelease(el: id);
    }
    struct Editor(id);
    unsafe fn own_field() -> id {
        let pid = std::process::id() as i32;
        let app = AXUIElementCreateApplication(pid);
        if app == nil {
            return nil;
        }
        let mut field = nil;
        let status = AXUIElementCopyAttributeValue(app, ns("AXFocusedUIElement"), &mut field);
        CFRelease(app);
        if status != 0 || field == nil {
            return nil;
        }
        let mut owner = 0;
        if AXUIElementGetPid(field, &mut owner) != 0 || owner != pid {
            CFRelease(field);
            return nil;
        }
        let mut writable = 0;
        if AXUIElementIsAttributeSettable(field, ns("AXValue"), &mut writable) != 0 || writable == 0
        {
            CFRelease(field);
            return nil;
        }
        field
    }

    unsafe fn ns(s: &str) -> id {
        let v = NSString::alloc(nil).init_str(s);
        msg_send![v, autorelease]
    }
    unsafe fn tick() {
        let date: id = msg_send![class!(NSDate),dateWithTimeIntervalSinceNow:0.02f64];
        let run: id = msg_send![class!(NSRunLoop), currentRunLoop];
        let _: () = msg_send![run,runUntilDate:date];
    }
    impl Editor {
        unsafe fn title(&self) -> String {
            let title: id = msg_send![self.0, title];
            if title == nil {
                return String::new();
            }
            let ptr: *const std::ffi::c_char = msg_send![title, UTF8String];
            std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
        unsafe fn wait(&self, want: &str) {
            let start = Instant::now();
            while self.title() != want {
                assert!(
                    start.elapsed() < Duration::from_secs(12),
                    "esperado {want:?}, obtido {:?}",
                    self.title()
                );
                tick();
            }
        }
    }
    impl Field for Editor {
        fn check(&self, _: usize, old: &str, _: bool) -> bool {
            unsafe { self.title() == format!("ok:{old}") }
        }
        fn replace(&mut self, _: usize, _: &str, _: &str) -> Result<(), String> {
            panic!("editor restrito")
        }
        fn direct(&self) -> bool {
            false
        }
        fn unicode(&mut self, text: &str) -> bool {
            unsafe {
                let win: id = msg_send![self.0, window];
                let target: id = msg_send![win, firstResponder];
                if target == nil {
                    return false;
                }
                let descendant: bool = msg_send![target,isDescendantOf:self.0];
                if !descendant {
                    return false;
                }
                let before = self.title();
                let local = own_field();
                if local != nil {
                    let value = format!("{}{}", before.strip_prefix("ok:").unwrap(), text);
                    let status = AXUIElementSetAttributeValue(local, ns("AXValue"), ns(&value));
                    CFRelease(local);
                    println!("AXValue próprio: código {status}");
                    if status == 0 {
                        let _: () = msg_send![self.0,evaluateJavaScript:ns("document.title='ok:'+field.textContent") completionHandler:nil];
                        self.wait(&format!("{before}{text}"));
                        return true;
                    }
                }
                println!(
                    "Ponte exclusiva de ensaio: NSEvent local; AXValue de produção sem comprovação"
                );

                for c in text.chars() {
                    if c.is_control() {
                        return false;
                    }
                    let chars = ns(&c.to_string());
                    let event: id = msg_send![class!(NSEvent),keyEventWithType:10usize location:NSPoint::new(0.,0.) modifierFlags:0usize timestamp:0f64 windowNumber:0isize context:nil characters:chars charactersIgnoringModifiers:chars isARepeat:false keyCode:0u16];
                    let _: () = msg_send![target,keyDown:event];
                }
                self.wait(&format!("{before}{text}"));
                true
            }
        }
    }
    pub fn run() {
        let audio = voz_engine::read_audio("../Exemplo.wav".as_ref()).unwrap();
        let model = std::env::var_os("VOZ_MODEL")
            .map(std::path::PathBuf::from)
            .unwrap_or("../VozCapital.app/Contents/Resources/model".into());
        let preview = voz_engine::transcribe(&model, &audio[..48000], "pt", "").unwrap();
        let final_text = voz_engine::transcribe(&model, &audio, "pt", "").unwrap();
        let prefix = preview.trim_end_matches('.');
        assert!(
            prefix.to_lowercase().contains("hoje")
                && final_text.starts_with(prefix)
                && final_text.len() > prefix.len()
        );
        unsafe {
            let pool: id = msg_send![class!(NSAutoreleasePool), new];
            let app: id = msg_send![class!(NSApplication), sharedApplication];
            let _: bool = msg_send![app,setActivationPolicy:2isize];
            let frame = NSRect::new(NSPoint::new(0., 0.), NSSize::new(600., 240.));
            let win: id = msg_send![class!(NSWindow), alloc];
            let win: id = msg_send![win,initWithContentRect:frame styleMask:0usize backing:2usize defer:false];
            let cfg: id = msg_send![class!(WKWebViewConfiguration), new];
            let ephemeral: id = msg_send![class!(WKWebsiteDataStore), nonPersistentDataStore];
            let _: () = msg_send![cfg,setWebsiteDataStore:ephemeral];
            let web: id = msg_send![class!(WKWebView), alloc];
            let web: id = msg_send![web,initWithFrame:frame configuration:cfg];
            let _: () = msg_send![win,setContentView:web];
            let _: bool = msg_send![win,makeFirstResponder:web];
            let html = ns(
                r#"<meta charset="utf-8"><div id="field" contenteditable="true" oninput="document.title='ok:'+this.textContent"></div><script>field.focus();document.title='ok:'</script>"#,
            );
            let _: id = msg_send![web,loadHTMLString:html baseURL:nil];
            let mut editor = Editor(web);
            editor.wait("ok:");
            let mut session = Dictation::new(0, String::new());
            session.preview(&mut editor, &preview).unwrap();
            println!("Parcial WKWebView: {}", editor.title());
            session.patch(&mut editor, &final_text).unwrap();
            assert_eq!(editor.title(), format!("ok:{final_text}"));
            assert!(session.patch(&mut editor, "Divergente").is_err());
            assert_eq!(editor.title(), format!("ok:{final_text}"));
            println!("Final WKWebView: {}", editor.title());
            let _: () = msg_send![web, release];
            let _: () = msg_send![cfg, release];
            let _: () = msg_send![win, release];
            let _: () = msg_send![pool, drain];
        }
    }
}
fn main() {
    #[cfg(target_os = "macos")]
    fixture::run();
}
