use super::error;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
pub struct Playback {
    _stream: cpal::Stream,
    active: Arc<AtomicBool>,
}
impl Playback {
    pub fn start(wav: &[u8]) -> Result<Self, String> {
        let mut reader = hound::WavReader::new(std::io::Cursor::new(wav)).map_err(error)?;
        let spec = reader.spec();
        let samples = reader
            .samples::<i16>()
            .collect::<Result<Vec<_>, _>>()
            .map_err(error)?;
        if spec.channels != 1 || samples.is_empty() {
            return Err("Gravação mono inválida".into());
        }
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("Sem saída de áudio")?;
        let config = device.default_output_config().map_err(error)?;
        let active = Arc::new(AtomicBool::new(true));
        fn build<T: cpal::SizedSample + cpal::FromSample<i16>>(
            device: &cpal::Device,
            cfg: cpal::StreamConfig,
            input: Vec<i16>,
            source_rate: u32,
            flag: Arc<AtomicBool>,
        ) -> Result<cpal::Stream, String> {
            let mut index = 0u64;
            let channels = cfg.channels as usize;
            let rate = cfg.sample_rate as u64;
            let errors = flag.clone();
            device
                .build_output_stream(
                    cfg,
                    move |data: &mut [T], _| {
                        for frame in data.chunks_mut(channels) {
                            let pos = (index * source_rate as u64 / rate) as usize;
                            let value = input.get(pos).copied().unwrap_or_default();
                            if pos >= input.len() {
                                flag.store(false, Ordering::Release);
                            }
                            frame.fill(T::from_sample_(value));
                            index += 1;
                        }
                    },
                    move |_| errors.store(false, Ordering::Release),
                    None,
                )
                .map_err(error)
        }
        use cpal::SampleFormat::*;
        let stream = match config.sample_format() {
            F32 => build::<f32>(
                &device,
                config.into(),
                samples,
                spec.sample_rate,
                active.clone(),
            ),
            I16 => build::<i16>(
                &device,
                config.into(),
                samples,
                spec.sample_rate,
                active.clone(),
            ),
            I32 => build::<i32>(
                &device,
                config.into(),
                samples,
                spec.sample_rate,
                active.clone(),
            ),
            _ => return Err("Formato de saída incompatível".into()),
        }?;
        stream.play().map_err(error)?;
        Ok(Self {
            _stream: stream,
            active,
        })
    }
    pub fn active(&self) -> bool {
        self.active.load(Ordering::Acquire)
    }
}
