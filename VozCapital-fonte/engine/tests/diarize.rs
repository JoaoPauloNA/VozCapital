use voz_engine::diarize;
fn phrase(hz: f32, pattern: &[u32]) -> Vec<f32> {
    let mut audio = vec![];
    for &f in pattern {
        for i in 0..4000 {
            let phase = std::f32::consts::TAU * hz * i as f32 / 16000.;
            let harmonic = (f as f32 / hz).round();
            audio.push(0.2 * phase.sin() + 0.1 * (phase * harmonic).sin());
        }
        audio.extend_from_slice(&[0.; 800]);
    }
    audio
}
#[test]
fn two_sources() {
    for (mid, expected) in [(115., 2), (204., 1)] {
        let mut audio = Vec::new();
        for (pitch, formants) in [
            (210., [620, 1700, 780]),
            (mid, [440, 2300, 630]),
            (215., [510, 830, 1900]),
        ] {
            audio.extend(phrase(pitch, &formants));
            audio.extend_from_slice(&[0.; 16000]);
        }
        let turns = diarize(&audio);
        assert_eq!(
            turns.iter().map(|t| t.2).collect::<Vec<_>>(),
            [1, expected, 1]
        );
        for (i, t) in turns.iter().enumerate() {
            assert!(t.0.abs_diff(i * 30400) < 3200);
            assert!(t.1.abs_diff(i * 30400 + 14400) < 3200);
        }
    }
    assert!(diarize(&[0.; 48000]).is_empty());
}
