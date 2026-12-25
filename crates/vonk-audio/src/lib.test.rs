use vonk_audio::{Cue, Mixer, SAMPLE_RATE};

#[test]
fn custom_voices_validate_and_stop_at_the_last_sample() {
    let mut m = Mixer::new(1);
    assert!(!m.sweep(12, f32::NAN, 50., 0.));
    assert!(m.sweep(12, 120., 50., 0.));
    let mut out = [0.; 16];
    m.render(&mut out);
    assert_eq!(out[12..], [0.; 4]);
    let mut tone = vonk_audio::Tone::new(440., 20).unwrap();
    assert!(tone.mix(&mut out));
    assert!(!tone.mix(&mut out));
    assert!(out.iter().any(|v| *v != 0.));
}

fn render(cues: &[Cue], count: usize) -> Vec<f32> {
    let mut mixer = Mixer::new(cues.len());
    for &cue in cues {
        assert!(mixer.play(cue));
    }
    let mut output = vec![f32::NAN; count];
    mixer.render(&mut output);
    output
}

#[test]
fn idle_and_zero_capacity_mixers_overwrite_only_the_requested_slice() {
    for capacity in [0, 1] {
        let mut mixer = Mixer::new(capacity);
        let mut samples = [1.0; 5];
        mixer.render(&mut samples[1..4]);
        assert_eq!(samples, [1.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(mixer.play(Cue::Lock), capacity == 1);
    }
}

#[test]
fn distinct_effects_release_the_voice_at_their_exact_duration() {
    assert_eq!(SAMPLE_RATE, 48_000);
    let mut starts = Vec::new();
    for (cue, samples) in [
        (Cue::Lock, 2880),
        (Cue::Clear, 6720),
        (Cue::GameOver, 14400),
    ] {
        let mut mixer = Mixer::new(1);
        assert!(mixer.play(cue));
        let mut output = vec![f32::NAN; samples - 1];
        mixer.render(&mut output);
        assert!(output.iter().any(|sample| sample.abs() > 0.01));
        assert!(!mixer.play(cue));
        mixer.render(&mut [0.0]);
        assert!(mixer.play(cue));
        assert_eq!(render(&[cue], samples + 8)[samples..], [0.0; 8]);
        starts.push(output[..128].to_vec());
    }
    assert_ne!(starts[0], starts[1]);
    assert_ne!(starts[1], starts[2]);
    assert_ne!(starts[0], starts[2]);
}

#[test]
fn overlapping_voices_survive_empty_and_irregular_buffers() {
    let cues = [Cue::Lock, Cue::Clear, Cue::GameOver];
    let expected = render(&cues, 16_000);
    let mut mixer = Mixer::new(3);
    for cue in cues {
        assert!(mixer.play(cue));
    }
    let mut actual = vec![f32::NAN; expected.len()];
    for chunk in actual.chunks_mut(137) {
        mixer.render(&mut []);
        mixer.render(chunk);
    }
    assert!(actual.iter().all(|s| (-1.0..=1.0).contains(s)));
    assert_eq!(actual, expected);
}

#[test]
fn voices_add_before_peak_limiting() {
    let lock = render(&[Cue::Lock], 512);
    let clear = render(&[Cue::Clear], 512);
    let mixed = render(&[Cue::Lock, Cue::Clear], 512);
    for ((a, b), sample) in lock.iter().zip(clear).zip(mixed) {
        assert_eq!(sample, (a + b).clamp(-1.0, 1.0));
    }
    let peaks = render(&[Cue::Lock; 32], 4096);
    assert!(peaks.iter().all(|s| (-1.0..=1.0).contains(s)));
    assert!(peaks.contains(&1.0));
    assert!(peaks.contains(&-1.0));
}

#[test]
fn rejecting_an_excess_voice_preserves_playback_position() {
    let mut mixer = Mixer::new(1);
    assert!(mixer.play(Cue::Clear));
    mixer.render(&mut [0.0; 32]);
    assert!(!mixer.play(Cue::GameOver));
    let mut next = [0.0; 64];
    mixer.render(&mut next);
    assert_eq!(next, render(&[Cue::Clear], 96)[32..]);
}

#[test]
fn invalid_volume_leaves_previous_gain_intact() {
    let mut mixer = Mixer::new(1);
    assert!(mixer.set_volume(0.5));
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.01, 1.01] {
        assert!(!mixer.set_volume(invalid));
    }
    assert!(mixer.play(Cue::Lock));
    let mut output = [0.0; 512];
    mixer.render(&mut output);
    for (sample, full) in output.into_iter().zip(render(&[Cue::Lock], 512)) {
        assert_eq!(sample, full * 0.5);
    }
}

#[test]
fn mute_advances_playback_and_clear_releases_all_voices_without_changing_gain() {
    let mut mixer = Mixer::new(2);
    assert!(mixer.play(Cue::Clear));
    assert!(mixer.set_volume(0.0));
    let mut output = [1.0; 64];
    mixer.render(&mut output);
    assert_eq!(output, [0.0; 64]);
    assert!(mixer.set_volume(1.0));
    mixer.render(&mut output);
    assert_eq!(output, render(&[Cue::Clear], 128)[64..]);
    assert!(mixer.play(Cue::GameOver));
    assert!(mixer.set_volume(0.5));
    mixer.clear();
    mixer.render(&mut output);
    assert_eq!(output, [0.0; 64]);
    assert!(mixer.play(Cue::Lock));
    assert!(mixer.play(Cue::Lock));
    mixer.render(&mut output);
    assert_eq!(output.as_slice(), render(&[Cue::Lock], 64));
}
