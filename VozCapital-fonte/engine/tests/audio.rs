use voz_engine::*;
#[test]
fn capture_contract() {
    let _: fn() -> Result<Recorder, String> = Recorder::start;
    let _: fn(Recorder) -> Result<Vec<f32>, String> = Recorder::stop;
    let _: fn(&Recorder) -> f32 = Recorder::level;
    let mono = normalize(&[0.5, 0., 0., 0., 0.5, 0., 0., 0.], 2, 32000).unwrap();
    assert_eq!(mono.len(), 2);
    assert!(mono.iter().all(|v| *v > 0. && *v <= 0.25));
}
#[test]
fn rejects_invalid() {
    assert!(normalize(&[], 1, 16000).is_err());
    assert!(normalize(&[f32::NAN], 1, 16000).is_err());
    assert!(read_audio(std::path::Path::new("Cargo.toml")).is_err());
}
#[test]
fn portuguese() {
    let dir = std::env::var("VOZ_MODEL")
        .unwrap_or("../../VozCapital.app/Contents/Resources/model".into());
    let file = std::env::var("VOZ_TEST").unwrap_or("../../Exemplo.wav".into());
    let audio = read_audio(file.as_ref()).unwrap();
    assert!(audio.len() > 32000);
    let text = transcribe(dir.as_ref(), &audio, "pt", "")
        .unwrap()
        .to_lowercase();
    println!("{text}");
    assert!(text.contains("hoje") && text.contains("cidade"), "{text}");
}

#[test]
fn auto_language_and_silence() {
    let dir = std::env::var("VOZ_MODEL")
        .unwrap_or("../../VozCapital.app/Contents/Resources/model".into());
    let file = std::env::var("VOZ_TEST").unwrap_or("../../Exemplo.wav".into());
    let audio = read_audio(file.as_ref()).unwrap();
    let text = transcribe(dir.as_ref(), &audio, "auto", "")
        .unwrap()
        .to_lowercase();
    assert!(text.contains("hoje") && text.contains("cidade"), "{text}");
    assert!(transcribe(dir.as_ref(), &[0.; 16000], "pt", "").is_err());
}
#[test]
fn cancel_running() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let flag = AtomicBool::new(false);
    let audio = read_audio("../../Exemplo.wav".as_ref()).unwrap().repeat(50);
    let model = std::env::var("VOZ_MODEL")
        .unwrap_or("../../VozCapital.app/Contents/Resources/model".into());
    std::thread::scope(|scope| {
        let task = scope.spawn(|| transcribe_cancelable(model.as_ref(), &audio, "pt", "", &flag));
        std::thread::sleep(std::time::Duration::from_millis(350));
        flag.store(true, Ordering::Release);
        let now = std::time::Instant::now();
        assert_eq!(task.join().unwrap().unwrap_err(), "Cancelado");
        assert!(now.elapsed().as_secs_f64() < 3.);
    });
}
#[test]
fn formats() {
    for ext in ["aiff", "mp3", "m4a", "mp4"] {
        let audio =
            read_audio(std::path::Path::new(&format!("tests/fixtures/test.{ext}"))).unwrap();
        assert!((64000..85000).contains(&audio.len()));
        assert!(audio.iter().any(|x| x.abs() > 0.05));
    }
    let _: fn() -> Result<Vec<String>, String> = devices;
    assert!(Recorder::start_for("inexistente-qa").is_err());
}
#[test]
fn portable_codecs() {
    for ext in ["mp3", "aiff", "m4a", "mp4"] {
        let audio =
            voz_engine::portable_audio(std::path::Path::new(&format!("tests/fixtures/test.{ext}")))
                .unwrap();
        assert!((64000..85000).contains(&audio.len()));
        assert!(audio.iter().any(|v| v.abs() > 0.05));
    }
}
