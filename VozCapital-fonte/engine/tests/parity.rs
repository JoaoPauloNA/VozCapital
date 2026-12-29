use std::sync::atomic::AtomicBool;
use voz_engine::*;
#[test]
fn translation() {
    let audio = read_audio("../../Exemplo.wav".as_ref()).unwrap();
    let out = transcribe(
        "../../VozCapital.app/Contents/Resources/model".as_ref(),
        &audio,
        "translate:pt",
        "",
    )
    .unwrap();
    println!("{out}");
    assert!(out.to_lowercase().contains("city"));
}
#[test]
fn local_ai() {
    let dir =
        std::env::var("VOZ_LLM").unwrap_or("../../VozCapital.app/Contents/Resources/llm".into());
    let flag = AtomicBool::new(false);
    let output = rewrite(
        dir.as_ref(),
        "A reunião começa às nove. A reunião será em Lisboa.",
        "Resuma em português em uma frase.",
        &flag,
    )
    .unwrap();
    println!("{output}");
    assert!(output.contains("Lisboa") && output.len() > 8);
    flag.store(true, std::sync::atomic::Ordering::Release);
    assert!(rewrite(dir.as_ref(), "teste", "resuma", &flag).is_err());
}
#[test]
fn incremental_and_long() {
    let dir = std::path::Path::new("../../VozCapital.app/Contents/Resources/model");
    let sample = read_audio("../../Exemplo.wav".as_ref()).unwrap();
    let mut frames = Vec::new();
    for block in sample.chunks(16000) {
        frames.extend_from_slice(block);
    }
    let preview = transcribe(dir, &frames, "pt", "").unwrap();
    assert!(preview.to_lowercase().contains("cidade"));
    let mut long = vec![0.; 480000];
    for offset in [0, 160000, 320000] {
        long[offset..offset + frames.len()].copy_from_slice(&frames);
    }
    long.extend_from_slice(&frames);
    let full = transcribe(dir, &long, "pt", "").unwrap();
    println!("{} segundos: {full}", long.len() / 16000);
    assert!(full.to_lowercase().matches("cidade").count() >= 2);
}
