//! Optional PulseAudio (including pipewire-pulse) default sink monitor.
//! The library, mainloop, connection and stream live on the same thread.
use super::Input;
use std::{
    ffi::{c_char, c_int, c_void},
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc, Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
type Handle = *mut c_void;
#[repr(C)]
struct Spec {
    format: c_int,
    rate: u32,
    channels: u8,
}

pub struct Monitor {
    pub input: Arc<Mutex<Input>>,
    quit: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}
impl Monitor {
    pub fn start() -> Result<Self, String> {
        let input = Arc::new(Mutex::new(Input::default()));
        let quit = Arc::new(AtomicBool::new(false));
        let (sender, receiver) = mpsc::sync_channel(1);
        let sink = input.clone();
        let stop = quit.clone();
        let worker = thread::Builder::new()
            .name("monitor-local".into())
            .spawn(move || {
                if capture(&sink, &stop, &sender).is_err() {
                    if let Ok(mut state) = sink.lock() {
                        state.failed = true;
                    }
                }
            })
            .map_err(super::error)?;
        let monitor = Self {
            input,
            quit,
            worker: Some(worker),
        };
        receiver
            .recv()
            .map_err(|_| "Monitor de saída indisponível. Verifique o PulseAudio ou PipeWire.")?;
        Ok(monitor)
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        self.quit.store(true, Ordering::Release);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn capture(
    input: &Mutex<Input>,
    quit: &AtomicBool,
    ready: &mpsc::SyncSender<()>,
) -> Result<(), ()> {
    // Constrain capture to the local user's socket even if PULSE_SERVER
    // points to a remote host. A missing local server is an explicit error.
    let runtime = std::env::var("XDG_RUNTIME_DIR").map_err(|_| ())?;
    if !std::path::Path::new(&runtime).is_absolute() || runtime.chars().any(char::is_whitespace) {
        return Err(());
    }
    let socket = std::ffi::CString::new(format!("unix:{runtime}/pulse/native")).map_err(|_| ())?;
    // Signatures follow the stable PulseAudio C ABI. Poll the local event loop
    // in nonblocking mode so dropping the recording can join even during silence.
    unsafe {
        let library = libloading::Library::new("libpulse.so.0").map_err(|_| ())?;
        macro_rules! api{
 ($name:ident,($($arg:ty),*) -> $out:ty)=>{
 let $name=*library.get::<unsafe extern "C" fn($($arg),*)->$out>(stringify!($name).as_bytes()).map_err(|_|())?;
 }
 }
        api!(pa_mainloop_new,()->Handle);
        api!(pa_mainloop_free,(Handle)->());
        api!(pa_mainloop_get_api,(Handle)->Handle);
        api!(pa_mainloop_iterate,(Handle,c_int,*mut c_int)->c_int);
        api!(pa_context_new,(Handle,*const c_char)->Handle);
        api!(pa_context_connect,(Handle,*const c_char,u32,Handle)->c_int);
        api!(pa_context_get_state,(Handle)->c_int);
        api!(pa_context_unref,(Handle)->());
        api!(pa_stream_new,(Handle,*const c_char,*const Spec,Handle)->Handle);
        api!(pa_stream_connect_record,(Handle,*const c_char,Handle,u32)->c_int);
        api!(pa_stream_get_state,(Handle)->c_int);
        api!(pa_stream_peek,(Handle,*mut *const c_void,*mut usize)->c_int);
        api!(pa_stream_drop,(Handle)->c_int);
        api!(pa_stream_disconnect,(Handle)->c_int);
        api!(pa_stream_unref,(Handle)->());
        api!(pa_context_disconnect,(Handle)->());
        let null = std::ptr::null_mut();
        let main = pa_mainloop_new();
        if main.is_null() {
            return Err(());
        }
        let mut context = null;
        let mut stream = null;
        let result = (|| {
            let step = || {
                if pa_mainloop_iterate(main, 0, std::ptr::null_mut()) < 0 {
                    return Err(());
                }
                thread::sleep(Duration::from_millis(5));
                Ok(())
            };
            let began = Instant::now();
            context = pa_context_new(pa_mainloop_get_api(main), c"VozCapital".as_ptr());
            if context.is_null() || pa_context_connect(context, socket.as_ptr(), 1, null) < 0 {
                return Err(());
            }
            while pa_context_get_state(context) != 4 {
                if pa_context_get_state(context) >= 5 || began.elapsed() > Duration::from_secs(5) {
                    return Err(());
                }
                step()?;
            }
            // PA_SAMPLE_FLOAT32LE, mono. Request the monitor explicitly, never the default mic.
            let spec = Spec {
                format: 5,
                rate: 16000,
                channels: 1,
            };
            stream = pa_stream_new(context, c"VozCapital · sistema".as_ptr(), &spec, null);
            if stream.is_null()
                || pa_stream_connect_record(stream, c"@DEFAULT_MONITOR@".as_ptr(), null, 0) < 0
            {
                return Err(());
            }
            while pa_stream_get_state(stream) != 2 {
                if pa_stream_get_state(stream) >= 3 || began.elapsed() > Duration::from_secs(5) {
                    return Err(());
                }
                step()?;
            }
            ready.send(()).map_err(|_| ())?;
            while !quit.load(Ordering::Acquire) {
                step()?;
                if pa_stream_get_state(stream) != 2 {
                    return Err(());
                }
                let mut bytes = std::ptr::null();
                let mut size = 0usize;
                if pa_stream_peek(stream, &mut bytes, &mut size) < 0 {
                    return Err(());
                }
                if size == 0 {
                    continue;
                }
                if size % 4 != 0 || size > 16 * 1024 * 1024 {
                    return Err(());
                }
                let mut state = input.lock().map_err(|_| ())?;
                if !state.paused {
                    if bytes.is_null() {
                        state.samples.extend(std::iter::repeat_n(0., size / 4));
                    } else {
                        let raw = std::slice::from_raw_parts(bytes.cast::<u8>(), size);
                        let samples: Vec<_> = raw
                            .chunks_exact(4)
                            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
                            .collect();
                        state.push(&samples);
                    }
                }
                drop(state);
                if pa_stream_drop(stream) < 0 {
                    return Err(());
                }
            }
            Ok(())
        })();
        if !stream.is_null() {
            pa_stream_disconnect(stream);
            pa_stream_unref(stream);
        }
        if !context.is_null() {
            pa_context_disconnect(context);
            pa_context_unref(context);
        }
        pa_mainloop_free(main);
        result
    }
}
