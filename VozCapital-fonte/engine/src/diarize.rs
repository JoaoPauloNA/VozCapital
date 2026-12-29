//! Experimental, utterance-level clustering. No embeddings or persistent IDs.
const STEP: usize = 320;
fn rms(frame: &[f32]) -> f32 {
    (frame.iter().map(|x| x * x).sum::<f32>() / frame.len() as f32).sqrt()
}
fn signature(samples: &[f32], gate: f32) -> Option<(f32, f32)> {
    let mut pitches = Vec::new();
    let mut slopes = Vec::new();
    for frame in samples.windows(640).step_by(640) {
        let volume = rms(frame);
        if volume < gate {
            continue;
        }
        // First strong periodic peak avoids selecting a multiple of the period.
        let mut best = 0.50;
        let mut period = 0;
        for lag in 42..=246 {
            let mut energy = 0.;
            let mut product = 0.;
            for (&x, &y) in frame.iter().zip(&frame[lag..]) {
                energy += x * x + y * y;
                product += x * y;
            }
            let score = 2. * product / energy.max(1e-12);
            if score > best {
                best = score;
                period = lag;
            }
            if best > 0.72 && score < best - 0.06 {
                break;
            }
        }
        if period > 0 {
            pitches.push((16000. / period as f32).log2());
            // First difference emphasizes high-frequency energy relative to the full band.
            let power = frame.windows(2).map(|p| (p[1] - p[0]).powi(2)).sum::<f32>();
            slopes.push((power / (640. * volume * volume)).max(1e-8).log2());
        }
    }
    if pitches.len() < 3 {
        return None;
    }
    pitches.sort_by(f32::total_cmp);
    slopes.sort_by(f32::total_cmp);
    Some((pitches[pitches.len() / 2], slopes[slopes.len() / 2]))
}
/// Mono PCM 16 kHz. Output: start sample, exclusive end, session-local group.
/// Silence splits turns; overlapping voices and similar spectra can merge.
pub fn diarize(audio: &[f32]) -> Vec<(usize, usize, usize)> {
    if audio.iter().any(|v| !v.is_finite()) {
        return vec![];
    }
    let mut levels: Vec<_> = audio.chunks(STEP).map(rms).collect();
    if levels.is_empty() {
        return vec![];
    }
    let quantile = levels.len() * 95 / 100;
    let gate = (*levels.select_nth_unstable_by(quantile, f32::total_cmp).1 * 0.055).max(0.001);
    let mut ranges = Vec::new();
    let mut start = None;
    let mut end = 0;
    for (index, frame) in audio.chunks(STEP).enumerate() {
        let pos = index * STEP;
        if rms(frame) > gate {
            start.get_or_insert(pos);
            end = pos + frame.len();
        } else if pos >= end + 7200 {
            if let Some(a) = start.take() {
                ranges.push((a, end));
            }
        }
    }
    if let Some(a) = start {
        ranges.push((a, end));
    }
    let mut offset = 0;
    let mut groups: Vec<(f32, f32)> = Vec::new();
    let mut turns = Vec::new();
    for (a, b) in ranges {
        if b - a < 4000 {
            continue;
        }
        let label = if let Some((pitch, slope)) = signature(&audio[a..b], gate) {
            let closest = groups
                .iter()
                .enumerate()
                .map(|(i, (p, s))| (i, (pitch - p).abs() + 0.09 * (slope - s).abs()))
                .min_by(|x, y| x.1.total_cmp(&y.1));
            match closest {
                Some((id, d)) if d < 0.48 => offset + id + 1,
                _ => {
                    groups.push((pitch, slope));
                    offset + groups.len()
                }
            }
        } else {
            if groups.is_empty() {
                offset = 1;
            }
            turns.last().map_or(1, |t: &(usize, usize, usize)| t.2)
        };
        turns.push((a, b, label));
    }
    turns
}
