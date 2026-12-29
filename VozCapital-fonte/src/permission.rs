//! Target-scoped Accessibility queries. Never call AX with absent options.
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn denies_unknown_or_unavailable() {
        for name in ["", "*", "com.openai.codex.other", "com.openai.codex "] {
            assert!(evaluate(name, true, std::ptr::null(), |_| panic!(
                "unexpected API call"
            ))
            .is_err());
        }
        assert!(evaluate(TARGET, true, std::ptr::null(), |_| panic!("missing key")).is_err());
    }
    #[test]
    fn only_mock_prompt() {
        let key = target_key();
        if key.is_null() {
            assert!(
                old_system(),
                "chave AX específica indisponível neste sistema"
            );
            return;
        }
        for ask in [false, true] {
            let allowed = evaluate(TARGET, ask, key, |dict| unsafe {
                assert_eq!(CFDictionaryGetCount(dict), if ask { 2 } else { 1 });
                let target = CFDictionaryGetValue(dict, key);
                assert!(!target.is_null());
                assert!(CFEqual(target, make_name(TARGET).unwrap().0) != 0);
                let prompt = CFDictionaryGetValue(dict, kAXTrustedCheckOptionPrompt);
                assert_eq!(
                    prompt,
                    if ask {
                        kCFBooleanTrue
                    } else {
                        std::ptr::null()
                    }
                );
                ask
            })
            .unwrap();
            assert_eq!(allowed, ask);
        }
    }
}

use std::ffi::{c_char, c_void};
type Ref = *const c_void;
const TARGET: &str = "com.openai.codex";
#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrustedWithOptions(dict: Ref) -> u8;
    static kAXTrustedCheckOptionPrompt: Ref;
}
#[link(name = "CoreFoundation", kind = "framework")]
extern "C" {
    fn CFStringCreateWithCString(alloc: Ref, bytes: *const c_char, encoding: u32) -> Ref;
    fn CFDictionaryCreate(
        alloc: Ref,
        keys: *const Ref,
        values: *const Ref,
        count: isize,
        key_callbacks: Ref,
        value_callbacks: Ref,
    ) -> Ref;
    fn CFRelease(value: Ref);
    static kCFBooleanTrue: Ref;
    #[cfg(test)]
    fn CFDictionaryGetCount(dict: Ref) -> isize;
    #[cfg(test)]
    fn CFDictionaryGetValue(dict: Ref, key: Ref) -> Ref;
    #[cfg(test)]
    fn CFEqual(a: Ref, b: Ref) -> u8;
}
extern "C" {
    fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
}
struct Owned(Ref);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) }
    }
}
fn target_key() -> Ref {
    // Darwin RTLD_DEFAULT. This exported variable holds a CFStringRef.
    unsafe {
        let key = dlsym(
            -2isize as *mut c_void,
            c"kAXTrustedCheckOptionTargetBundleIdentifier".as_ptr(),
        );
        if key.is_null() {
            std::ptr::null()
        } else {
            *key.cast::<Ref>()
        }
    }
}
fn make_name(bundle: &str) -> Result<Owned, String> {
    let id = std::ffi::CString::new(bundle).map_err(|_| "Identificador inválido.")?;
    let name = unsafe { CFStringCreateWithCString(std::ptr::null(), id.as_ptr(), 0x08000100) };
    if name.is_null() {
        return Err("Não foi possível identificar o destino.".into());
    }
    Ok(Owned(name))
}
fn evaluate(
    bundle: &str,
    ask: bool,
    key: Ref,
    query: impl FnOnce(Ref) -> bool,
) -> Result<bool, String> {
    if !valid(bundle) || (ask && bundle != TARGET) {
        return Err("Destino sem autorização específica configurada.".into());
    }
    if key.is_null() {
        return Err("Autorização por aplicativo indisponível. Confira os Ajustes de Acessibilidade do macOS.".into());
    }
    let name = make_name(bundle)?;
    let null = std::ptr::null();
    // Borrowed keys and values outlive this synchronous call.
    unsafe {
        let keys = [key, kAXTrustedCheckOptionPrompt];
        let values = [name.0, kCFBooleanTrue];
        let count = if ask { 2 } else { 1 };
        let dict = CFDictionaryCreate(null, keys.as_ptr(), values.as_ptr(), count, null, null);
        if dict.is_null() {
            return Err("Falha ao configurar consulta de autorização.".into());
        }
        let options = Owned(dict);
        Ok(query(options.0))
    }
}

fn valid(bundle: &str) -> bool {
    !bundle.is_empty()
        && bundle.len() <= 255
        && bundle.split('.').all(|part| {
            !part.is_empty() && part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

fn legacy(version: &str) -> bool {
    let mut parts = version.trim().split('.');
    let Some(major) = parts.next().and_then(|s| s.parse::<u32>().ok()) else {
        return false;
    };
    let Some(minor) = parts.next().and_then(|s| s.parse::<u32>().ok()) else {
        return false;
    };
    (10..27).contains(&major) || (major == 27 && minor < 3)
}

fn old_system() -> bool {
    extern "C" {
        fn sysctlbyname(
            name: *const c_char,
            out: *mut c_void,
            len: *mut usize,
            new: *mut c_void,
            size: usize,
        ) -> i32;
    }
    let mut bytes = [0u8; 64];
    let mut len = bytes.len();
    let rc = unsafe {
        sysctlbyname(
            c"kern.osproductversion".as_ptr(),
            bytes.as_mut_ptr().cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    rc == 0
        && bytes
            .get(..len)
            .and_then(|b| std::ffi::CStr::from_bytes_with_nul(b).ok())
            .and_then(|s| s.to_str().ok())
            .is_some_and(legacy)
}

pub fn status(bundle: &str) -> Result<bool, String> {
    let key = target_key();
    if key.is_null() && valid(bundle) && old_system() {
        extern "C" {
            fn AXIsProcessTrusted() -> u8;
        }
        return Ok(unsafe { AXIsProcessTrusted() != 0 });
    }
    evaluate(bundle, false, key, |dict| unsafe {
        AXIsProcessTrustedWithOptions(dict) != 0
    })
}

#[test]
fn destinations_and_versions() {
    assert!(legacy("26.5.1") && legacy("27.2"));
    for v in ["27.3", "27.4.1", "28.0", "", "27", "invalid"] {
        assert!(!legacy(v))
    }
    let key = target_key();
    let other = "org.synthetic.other";
    assert!(evaluate(other, true, key, |_| panic!("unexpected prompt")).is_err());
    assert!(evaluate(other, false, std::ptr::null(), |_| panic!("missing key")).is_err());
    if !key.is_null() {
        assert!(!evaluate(other, false, key, |dict| unsafe {
            assert_eq!(CFDictionaryGetCount(dict), 1);
            assert_eq!(
                CFDictionaryGetValue(dict, kAXTrustedCheckOptionPrompt),
                std::ptr::null()
            );
            assert_ne!(
                CFEqual(CFDictionaryGetValue(dict, key), make_name(other).unwrap().0),
                0
            );
            false
        })
        .unwrap());
    }
}
/// Called only from the dedicated, explicit authorization button.
pub fn request(bundle: &str) -> Result<bool, String> {
    evaluate(bundle, true, target_key(), |dict| unsafe {
        AXIsProcessTrustedWithOptions(dict) != 0
    })
}
