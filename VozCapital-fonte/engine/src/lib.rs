use candle_core::{Device, IndexOp, Tensor};
use candle_transformers::models::whisper::{self as w, model::Whisper};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::{
    path::Path,
    sync::{Arc, Mutex},
};
use tokenizers::Tokenizer;

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Default)]
struct Input {
    samples: Vec<f32>,
    level: f32,
    failed: bool,
    paused: bool,
}
impl Input {
    fn push(&mut self, data: &[f32]) {
        if self.paused {
            return;
        }
        self.level = data.iter().fold(0f32, |peak, v| peak.max(v.abs())).min(1.);
        self.samples.extend_from_slice(data);
    }
}
pub struct Recorder {
    stream: cpal::Stream,
    input: Arc<Mutex<Input>>,
    channels: usize,
    rate: u32,
}

pub fn devices() -> Result<Vec<String>, String> {
    Ok(cpal::default_host()
        .input_devices()
        .map_err(error)?
        .filter_map(|d| d.description().ok().map(|desc| desc.name().to_owned()))
        .collect())
}

impl Recorder {
    pub fn start() -> Result<Self, String> {
        Self::start_for("")
    }
    pub fn start_for(name: &str) -> Result<Self, String> {
        let host = cpal::default_host();
        let device = if name.is_empty() {
            host.default_input_device()
        } else {
            host.input_devices()
                .map_err(error)?
                .find(|d| d.description().is_ok_and(|desc| desc.name() == name))
        }
        .ok_or("Microfone indisponível")?;
        let config = device.default_input_config().map_err(error)?;
        Self::open(device, config)
    }
    fn open(device: cpal::Device, config: cpal::SupportedStreamConfig) -> Result<Self, String> {
        let channels = config.channels() as usize;
        let rate = config.sample_rate();
        let input = Arc::new(Mutex::new(Input::default()));
        fn build<T: cpal::SizedSample>(
            device: &cpal::Device,
            config: cpal::StreamConfig,
            sink: Arc<Mutex<Input>>,
        ) -> Result<cpal::Stream, String>
        where
            f32: cpal::FromSample<T>,
        {
            use cpal::Sample;
            let errors = sink.clone();
            device
                .build_input_stream(
                    config,
                    move |data: &[T], _| {
                        if let Ok(mut buffer) = sink.lock() {
                            if buffer.paused {
                                return;
                            }
                            let mut packet = [0f32; 1024];
                            for block in data.chunks(packet.len()) {
                                for (dest, src) in packet.iter_mut().zip(block) {
                                    *dest = f32::from_sample(*src)
                                }
                                buffer.push(&packet[..block.len()]);
                            }
                        }
                    },
                    move |_| {
                        if let Ok(mut buffer) = errors.lock() {
                            buffer.failed = true
                        }
                    },
                    None,
                )
                .map_err(error)
        }
        use cpal::SampleFormat::*;
        let stream = match config.sample_format() {
            F32 => build::<f32>(&device, config.into(), input.clone()),
            I16 => build::<i16>(&device, config.into(), input.clone()),
            I32 => build::<i32>(&device, config.into(), input.clone()),
            U16 => build::<u16>(&device, config.into(), input.clone()),
            F64 => build::<f64>(&device, config.into(), input.clone()),
            _ => return Err("Formato de entrada não suportado".into()),
        }?;
        stream.play().map_err(error)?;
        Ok(Self {
            stream,
            input,
            channels,
            rate,
        })
    }
    pub fn pause(&self, paused: bool) {
        if let Ok(mut input) = self.input.lock() {
            input.paused = paused;
            input.level = 0.;
        }
    }
    pub fn snapshot(&self) -> Result<Vec<f32>, String> {
        let data = self.input.lock().map_err(error)?.samples.clone();
        normalize(&data, self.channels, self.rate)
    }
    pub fn level(&self) -> f32 {
        self.input.lock().map(|i| i.level).unwrap_or_default()
    }
    pub fn stop(self) -> Result<Vec<f32>, String> {
        drop(self.stream);
        let buffer = self.input.lock().map_err(error)?;
        if buffer.failed {
            return Err("Falha na captura do microfone".into());
        }
        normalize(&buffer.samples, self.channels, self.rate)
    }
}

/// Mix channels and integrate each output interval over the source samples.
pub fn normalize(samples: &[f32], channels: usize, rate: u32) -> Result<Vec<f32>, String> {
    if samples.is_empty()
        || channels == 0
        || !(8000..=384000).contains(&rate)
        || samples.len() % channels != 0
        || samples.iter().any(|s| !s.is_finite())
    {
        return Err("Áudio vazio ou inválido".into());
    }
    let mono: Vec<_> = samples
        .chunks_exact(channels)
        .map(|s| s.iter().sum::<f32>() / channels as f32)
        .collect();
    let step = rate as f64 / 16000.;
    let len = (mono.len() as f64 / step).floor() as usize;
    Ok((0..len)
        .map(|i| {
            let start = i as f64 * step;
            let end = (i + 1) as f64 * step;
            let mut sum = 0.;
            for j in start.floor() as usize..(end.ceil() as usize).min(mono.len()) {
                let width = end.min((j + 1) as f64) - start.max(j as f64);
                sum += mono[j] * width as f32;
            }
            sum / step as f32
        })
        .collect())
}

pub fn read_audio(file: &Path) -> Result<Vec<f32>, String> {
    #[cfg(not(target_os = "macos"))]
    if !file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
    {
        return portable_audio(file);
    }
    #[cfg(target_os = "macos")]
    if !file
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("wav"))
    {
        let folder = std::env::temp_dir().join(format!(
            "voz-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(error)?
                .as_nanos()
        ));
        use std::os::unix::fs::DirBuilderExt;
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&folder)
            .map_err(error)?;
        let out = folder.join("audio.wav");
        let result = std::process::Command::new("/usr/bin/afconvert")
            .arg(file.canonicalize().map_err(error)?)
            .arg(&out)
            .args(["-f", "WAVE", "-d", "LEI16@16000", "-c", "1"])
            .output()
            .map_err(error)
            .and_then(|o| {
                if o.status.success() {
                    read_audio(&out)
                } else {
                    Err("Formato inválido ou sem áudio".into())
                }
            });
        let _ = std::fs::remove_file(out);
        let _ = std::fs::remove_dir(folder);
        return result;
    }
    let mut reader = hound::WavReader::open(file).map_err(error)?;
    let spec = reader.spec();
    let samples = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<Vec<_>, _>>(),
        hound::SampleFormat::Int => {
            let scale = 2f32.powi(spec.bits_per_sample as i32 - 1);
            reader
                .samples::<i32>()
                .map(|s| s.map(|x| x as f32 / scale))
                .collect()
        }
    }
    .map_err(error)?;
    normalize(&samples, spec.channels as usize, spec.sample_rate)
}

// Slaney triangular filters, normalized by the width of each band.
fn filters(bands: usize) -> Vec<f32> {
    let hz = |i: usize| {
        let mel = i as f64 * (15. + 27. * 8f64.ln() / 6.4f64.ln()) / (bands + 1) as f64;
        if mel <= 15. {
            mel * 1000. / 15.
        } else {
            1000. * (6.4f64.ln() * (mel - 15.) / 27.).exp()
        }
    };
    let mut weights = Vec::new();
    for i in 0..bands {
        let (a, b, c) = (hz(i), hz(i + 1), hz(i + 2));
        for j in 0..=200 {
            let f = j as f64 * 40.;
            weights
                .push((((f - a) / (b - a)).min((c - f) / (c - b)).max(0.) * 2. / (c - a)) as f32);
        }
    }
    weights
}

pub fn transcribe(dir: &Path, audio: &[f32], lang: &str, prompt: &str) -> Result<String, String> {
    transcribe_cancelable(
        dir,
        audio,
        lang,
        prompt,
        &std::sync::atomic::AtomicBool::new(false),
    )
}
pub fn transcribe_cancelable(
    dir: &Path,
    audio: &[f32],
    lang: &str,
    prompt: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<String, String> {
    if audio.len() < 1600 || audio.iter().any(|s| !s.is_finite()) {
        return Err("Áudio insuficiente".into());
    }
    infer(dir, audio, lang, prompt, cancel).map_err(error)
}

fn infer(
    dir: &Path,
    audio: &[f32],
    lang: &str,
    prompt: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
    let check = || {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            Err("Cancelado")
        } else {
            Ok(())
        }
    };
    check()?;
    let device = &Device::Cpu;
    let cfg: w::Config = serde_json::from_slice(&std::fs::read(dir.join("config.json"))?)?;
    let tokenizer = Tokenizer::from_file(dir.join("tokenizer.json"))?;
    let token = |name: &str| {
        tokenizer
            .token_to_id(name)
            .ok_or_else(|| format!("Token inválido: {name}"))
    };
    let end = token(w::EOT_TOKEN)?;
    let translate = lang.starts_with("translate:");
    let lang = lang.strip_prefix("translate:").unwrap_or(lang);
    let mut prefix = Vec::new();
    if !prompt.trim().is_empty() {
        prefix.push(token("<|startofprev|>")?);
        prefix.extend(
            tokenizer
                .encode(format!(" {}", prompt.trim()), false)?
                .get_ids()
                .iter()
                .copied()
                .filter(|id| *id < end)
                .take(128),
        );
    }
    prefix.push(token(w::SOT_TOKEN)?);
    if !matches!(lang, "" | "auto") {
        prefix.push(token(&format!("<|{lang}|>"))?)
    }
    check()?;
    let weights = candle_nn::VarBuilder::from_buffered_safetensors(
        std::fs::read(dir.join("model.safetensors"))?,
        w::DTYPE,
        device,
    )?;
    check()?;
    let mut model = Whisper::load(&weights, cfg.clone())?;
    let bank = filters(cfg.num_mel_bins);
    let mut parts = Vec::new();
    for chunk in audio.chunks(w::N_SAMPLES) {
        check()?;
        if chunk.len() < 1600 || chunk.iter().all(|x| x.abs() < 0.001) {
            continue;
        }
        let mut pcm = chunk.to_vec();
        pcm.resize(w::N_SAMPLES, 0.);
        let mel = w::audio::pcm_to_mel(&cfg, &pcm, &bank);
        let mel = Tensor::from_vec(mel, (1, cfg.num_mel_bins, pcm.len() / 160 + 1500), device)?
            .narrow(2, 0, w::N_FRAMES)?
            .contiguous()?;
        model.reset_kv_cache();
        check()?;
        let features = model.encoder.forward(&mel, true)?;
        let mut ids = prefix.clone();
        if matches!(lang, "" | "auto") {
            let input = Tensor::new(&[[token(w::SOT_TOKEN)?]], device)?;
            let hidden = model.decoder.forward(&input, &features, true)?;
            let scores = model
                .decoder
                .final_linear(&hidden)?
                .i((0, 0))?
                .to_vec1::<f32>()?;
            let language = (50259..50358)
                .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
                .ok_or("Idioma ausente")?;
            ids.push(language as u32);
        }
        ids.extend([
            token(if translate {
                w::TRANSLATE_TOKEN
            } else {
                w::TRANSCRIBE_TOKEN
            })?,
            token(w::NO_TIMESTAMPS_TOKEN)?,
        ]);
        let start = ids.len();
        for step in 0..224 {
            check()?;
            let input = Tensor::new(ids.as_slice(), device)?.unsqueeze(0)?;
            let hidden = model.decoder.forward(&input, &features, step == 0)?;
            let last = hidden.narrow(1, ids.len() - 1, 1)?;
            let mut scores = model
                .decoder
                .final_linear(&last)?
                .i((0, 0))?
                .to_vec1::<f32>()?;
            for &id in &cfg.suppress_tokens {
                scores[id as usize] = f32::NEG_INFINITY
            }
            if step == 0 {
                scores[220] = f32::NEG_INFINITY
            }
            let next = (0..=end as usize)
                .max_by(|&a, &b| scores[a].total_cmp(&scores[b]))
                .ok_or("Sem texto")? as u32;
            if next == end {
                break;
            }
            ids.push(next);
        }
        parts.push(tokenizer.decode(&ids[start..], true)?.trim().to_owned());
    }
    check()?;
    let result = parts.join(" ");
    if result.trim().is_empty() {
        return Err("Nenhuma fala detectada".into());
    }
    Ok(result)
}

#[cfg(target_os = "macos")]
mod native_system {
    use super::*;
    use screencapturekit::prelude::*;
    pub struct SystemRecorder {
        stream: SCStream,
        input: Arc<Mutex<Input>>,
    }
    impl SystemRecorder {
        pub fn level(&self) -> f32 {
            self.input.lock().map(|state| state.level).unwrap_or(0.)
        }
        pub fn start() -> Result<Self, String> {
            let content = SCShareableContent::get().map_err(error)?;
            let display = content
                .displays()
                .into_iter()
                .next()
                .ok_or("Nenhum monitor disponível")?;
            let filter = SCContentFilter::create()
                .with_display(&display)
                .with_excluding_windows(&[])
                .build()
                .map_err(error)?;
            let config = SCStreamConfiguration::new()
                .with_width(2)
                .with_height(2)
                .with_captures_audio(true)
                .with_sample_rate(48000)
                .with_channel_count(1)
                .with_excludes_current_process_audio(true);
            let mut stream = SCStream::new(&filter, &config).map_err(error)?;
            let input = Arc::new(Mutex::new(Input::default()));
            let sink = input.clone();
            stream
                .add_output_handler(
                    move |sample: CMSampleBuffer, _: SCStreamOutputType| {
                        if let Ok(mut state) = sink.lock() {
                            if state.paused {
                                return;
                            }
                            if let Ok(list) = sample.audio_buffer_list() {
                                if let Some(buffer) = list.buffer(0) {
                                    state.push(
                                        &buffer
                                            .data()
                                            .chunks_exact(4)
                                            .map(|b| f32::from_ne_bytes([b[0], b[1], b[2], b[3]]))
                                            .collect::<Vec<_>>(),
                                    );
                                }
                            } else {
                                state.failed = true
                            }
                        }
                    },
                    SCStreamOutputType::Audio,
                )
                .map_err(error)?;
            stream.start_capture().map_err(error)?;
            Ok(Self { stream, input })
        }
        pub fn pause(&self, paused: bool) {
            if let Ok(mut state) = self.input.lock() {
                state.paused = paused
            }
        }
        pub fn snapshot(&self) -> Result<Vec<f32>, String> {
            let state = self.input.lock().map_err(error)?;
            if state.failed {
                return Err("Erro ao obter áudio do sistema".into());
            }
            normalize(&state.samples, 1, 48000)
        }
        pub fn stop(self) -> Result<Vec<f32>, String> {
            self.stream.stop_capture().map_err(error)?;
            self.snapshot()
        }
    }
    impl Drop for SystemRecorder {
        fn drop(&mut self) {
            let _ = self.stream.stop_capture();
        }
    }
}
#[cfg(target_os = "macos")]
pub use native_system::SystemRecorder;
#[cfg(windows)]
pub struct SystemRecorder(Recorder);
#[cfg(windows)]
impl SystemRecorder {
    pub fn level(&self) -> f32 {
        self.0.level()
    }
    pub fn start() -> Result<Self, String> {
        #[cfg(windows)]
        {
            let device = cpal::default_host()
                .default_output_device()
                .ok_or("Saída WASAPI indisponível")?;
            let config = device.default_output_config().map_err(error)?;
            Recorder::open(device, config).map(Self)
        }
    }
    pub fn pause(&self, value: bool) {
        self.0.pause(value)
    }
    pub fn snapshot(&self) -> Result<Vec<f32>, String> {
        self.0.snapshot()
    }
    pub fn stop(self) -> Result<Vec<f32>, String> {
        self.0.stop()
    }
}

#[cfg(target_os = "linux")]
mod monitor;
#[cfg(target_os = "linux")]
pub struct SystemRecorder(monitor::Monitor);
#[cfg(target_os = "linux")]
impl SystemRecorder {
    pub fn start() -> Result<Self, String> {
        monitor::Monitor::start().map(Self)
    }
    pub fn level(&self) -> f32 {
        self.0.input.lock().map(|s| s.level).unwrap_or_default()
    }
    pub fn pause(&self, paused: bool) {
        if let Ok(mut state) = self.0.input.lock() {
            state.paused = paused;
            state.level = 0.;
        }
    }
    pub fn snapshot(&self) -> Result<Vec<f32>, String> {
        let state = self.0.input.lock().map_err(error)?;
        if state.failed {
            return Err("Falha na captura do monitor de saída.".into());
        }
        normalize(&state.samples, 1, 16000)
    }
    pub fn stop(self) -> Result<Vec<f32>, String> {
        self.pause(true);
        self.snapshot()
    }
}
pub fn rewrite(
    dir: &Path,
    text: &str,
    instruction: &str,
    cancel: &std::sync::atomic::AtomicBool,
) -> Result<String, String> {
    use candle_core::quantized::gguf_file;
    use candle_transformers::models::quantized_qwen2::ModelWeights;
    let check = || {
        if cancel.load(std::sync::atomic::Ordering::Acquire) {
            Err("Cancelado".to_string())
        } else {
            Ok(())
        }
    };
    check()?;
    if text.trim().is_empty() {
        return Err("Texto vazio".into());
    }
    let tokenizer = Tokenizer::from_file(dir.join("tokenizer.json")).map_err(error)?;
    let mut file = std::fs::File::open(dir.join("model.gguf")).map_err(error)?;
    let content = gguf_file::Content::read(&mut file).map_err(error)?;
    let mut model = ModelWeights::from_gguf(content, &mut file, &Device::Cpu).map_err(error)?;
    check()?;
    let clean = |s: &str| s.replace("<|", "< |");
    let prompt=format!("<|im_start|>system\n{} Responda somente com o resultado final, sem comentários.<|im_end|>\n<|im_start|>user\n{}<|im_end|>\n<|im_start|>assistant\n",clean(instruction),clean(text));
    let encoded = tokenizer.encode(prompt, false).map_err(error)?;
    let mut input = encoded.get_ids();
    if input.len() > 4096 {
        return Err("Texto excede a janela local. Original preservado.".into());
    }
    let mut pos = 0;
    let mut output = Vec::new();
    for _ in 0..384 {
        check()?;
        let x = Tensor::new(input, &Device::Cpu)
            .and_then(|v| v.unsqueeze(0))
            .map_err(error)?;
        let logits = model.forward(&x, pos).map_err(error)?;
        pos += input.len();
        let id = logits
            .argmax(1)
            .and_then(|v| v.i(0))
            .and_then(|v| v.to_scalar::<u32>())
            .map_err(error)?;
        if matches!(id, 151643 | 151645) {
            let result = tokenizer
                .decode(&output, true)
                .map_err(error)?
                .trim()
                .to_string();
            if result.is_empty() {
                return Err("Resposta vazia".into());
            }
            return Ok(result);
        }
        output.push(id);
        input = &output[output.len() - 1..];
    }
    Err("Resposta incompleta. Original preservado.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_sources_pause_resume() {
        let mut mic = Input::default();
        let mut system = Input::default();
        mic.push(&[0.25; 480]);
        system.push(&[-0.50; 480]);
        for input in [&mut mic, &mut system] {
            input.paused = true;
            input.push(&[0.75; 480]);
            input.paused = false;
            input.push(&[0.; 480]);
            let audio = normalize(&input.samples, 1, 48000).unwrap();
            assert_eq!(audio.len(), 320);
            assert_eq!(&audio[160..], &[0.; 160]);
        }
        assert_eq!(mic.samples[0], 0.25);
        assert_eq!(system.samples[0], -0.50);
    }
}

/// Decode the first audio track locally, ignoring video and metadata.
pub fn portable_audio(path: &Path) -> Result<Vec<f32>, String> {
    use symphonia::core::{
        audio::SampleBuffer, codecs::DecoderOptions, errors::Error, io::MediaSourceStream,
        probe::Hint,
    };
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let media = MediaSourceStream::new(
        Box::new(std::fs::File::open(path).map_err(error)?),
        Default::default(),
    );
    let mut format = symphonia::default::get_probe()
        .format(&hint, media, &Default::default(), &Default::default())
        .map_err(error)?
        .format;
    let (id, mut decoder) = format
        .tracks()
        .iter()
        .find_map(|t| {
            symphonia::default::get_codecs()
                .make(&t.codec_params, &DecoderOptions::default())
                .ok()
                .map(|d| (t.id, d))
        })
        .ok_or("Sem faixa de áudio compatível")?;
    let mut samples = Vec::new();
    let mut spec = None;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(e) => return Err(error(e)),
        };
        if packet.track_id() != id {
            continue;
        }
        let decoded = decoder.decode(&packet).map_err(error)?;
        if spec.is_some_and(|s| s != *decoded.spec()) {
            return Err("Formato variável não suportado".into());
        }
        spec = Some(*decoded.spec());
        let mut buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, *decoded.spec());
        buf.copy_interleaved_ref(decoded);
        samples.extend_from_slice(buf.samples());
    }
    let spec = spec.ok_or("Áudio vazio")?;
    normalize(&samples, spec.channels.count(), spec.rate)
}

#[cfg(not(target_os = "macos"))]
mod playback;
#[cfg(not(target_os = "macos"))]
pub use playback::Playback;

mod diarize;
pub use diarize::diarize;

/// Freeze a bounded, local PCM WAV for a single MCP session. Decode the same
/// handle we checked, never re-open the path after initialization.
pub fn freeze_wav(path: &Path) -> Result<Vec<f32>, String> {
    use std::io::Read;
    const LIMIT: u64 = 16 * 1024 * 1024;
    const INVALID: &str = "Informe WAV PCM local válido de até 60 segundos e 16 MiB.";
    let info = std::fs::symlink_metadata(path).map_err(|_| INVALID)?;
    if !info.is_file() || info.len()>LIMIT {return Err(INVALID.into())}
    let file=std::fs::File::open(path).map_err(|_|INVALID)?;
    if !file.metadata().map_err(|_|INVALID)?.is_file(){return Err(INVALID.into())}
    let mut bytes=Vec::new();
    file.take(LIMIT+1).read_to_end(&mut bytes).map_err(|_|INVALID)?;
    if bytes.len() as u64>LIMIT{return Err(INVALID.into())}
    let mut reader=hound::WavReader::new(std::io::Cursor::new(bytes)).map_err(|_|INVALID)?;
    let spec=reader.spec();
    if spec.sample_format!=hound::SampleFormat::Int || !(1..=2).contains(&spec.channels)
      || !(8000..=96000).contains(&spec.sample_rate) || !matches!(spec.bits_per_sample,8|16|24|32)
      || reader.duration()>60*spec.sample_rate || reader.duration()<spec.sample_rate/10 {
        return Err(INVALID.into());
    }
    let scale=2f32.powi(spec.bits_per_sample as i32-1);
    let data=reader.samples::<i32>().map(|x|x.map(|n|n as f32/scale)).collect::<Result<Vec<_>,_>>().map_err(|_|INVALID)?;
    normalize(&data,spec.channels as usize,spec.sample_rate)
}
