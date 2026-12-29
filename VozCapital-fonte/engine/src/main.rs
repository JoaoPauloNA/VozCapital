fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let model = args.next().ok_or("Informe a pasta do modelo e um WAV")?;
    let file = args.next().ok_or("Informe um WAV")?;
    let audio = voz_engine::read_audio(file.as_ref())?;
    println!(
        "{}",
        voz_engine::transcribe(
            model.as_ref(),
            &audio,
            &args.next().unwrap_or("pt".into()),
            ""
        )?
    );
    Ok(())
}
