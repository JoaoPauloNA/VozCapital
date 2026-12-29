use std::{path::PathBuf, sync::atomic::AtomicBool, time::Instant};
#[test]
fn preview_before_end() {
    let dir = std::env::var_os("VOZ_MODEL")
        .map(PathBuf::from)
        .unwrap_or("../../VozCapital.app/Contents/Resources/model".into());
    let audio = voz_engine::read_audio("../../Exemplo.wav".as_ref()).unwrap();
    let cancel = AtomicBool::new(false);
    assert!(audio.len() > 48000);
    for end in [48000, audio.len()] {
        let start = Instant::now();
        let text =
            voz_engine::transcribe_cancelable(&dir, &audio[..end], "pt", "", &cancel).unwrap();
        println!("{end} amostras em {:?}: {text}", start.elapsed());
        assert!(text.to_lowercase().contains("hoje"));
        if end == audio.len() {
            assert!(text.to_lowercase().contains("cidade"))
        }
    }
}
