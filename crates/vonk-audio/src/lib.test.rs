use vonk_audio::{Cue, Mixer, SAMPLE_RATE, Tone};

#[test]
fn tone_adds_to_existing_samples_and_stops_inside_the_second_block() {
    for hz in [0., -1., 24_000., f32::NAN, f32::INFINITY] {
        assert!(Tone::new(hz, 480).is_none());
    }
    assert!(Tone::new(440., 0).is_none());
    let mut reference = Tone::new(440., 480).unwrap();
    let mut signal = [0.; 480];
    assert!(reference.mix(&mut signal[..479]));
    assert!(!reference.mix(&mut signal[479..]));
    assert_eq!(signal[0], 0.);
    assert!((signal[64] + 0.071_371_764).abs() < 1e-6);
    assert!(signal[479] > 0.);

    for base in [0.98, -0.98] {
        let mut tone = Tone::new(440., 480).unwrap();
        let mut prefix = [0.; 64];
        assert!(tone.mix(&mut prefix));
        assert_eq!(prefix, signal[..64]);
        let mut block = [base; 480];
        assert!(!tone.mix(&mut block));
        for (&sample, &value) in block.iter().zip(&signal[64..]) {
            assert_eq!(sample, (base + value).clamp(-1., 1.));
        }
        assert!(block.contains(&base.signum()));
        assert_eq!(block[416..], [base; 64]);
        let mut idle = [0.25; 4];
        assert!(!tone.mix(&mut idle));
        assert_eq!(idle, [0.25; 4]);
    }
}

#[test]
fn falling_sweep_distinguishes_pitch_from_noise_and_releases_at_480() {
    let mut mixer = Mixer::new(2);
    assert!(mixer.sweep(480, 1000., 0., 0.125));
    let mut output = [f32::NAN; 481];
    mixer.render(&mut output);
    assert_eq!(output[0], 0.);
    assert!((output[240] + 0.145_430_28).abs() < 1e-6);
    assert!(output[479].is_finite() && output[479] != 0.);
    assert_eq!(output[480], 0.);
    assert!(mixer.play(Cue::Rise));
    assert!(mixer.play(Cue::Impact));

    let mut clean = Mixer::new(2);
    assert!(clean.sweep(480, 1000., 0., 0.));
    let mut pure = [0.; 481];
    clean.render(&mut pure);
    assert!((pure[240] + 0.1375).abs() < 1e-6);
    assert!((output[240] - pure[240]).abs() < 0.015625);
}

#[test]
fn half_gain_overlap_releases_only_the_finished_impact() {
    let mut mixer = Mixer::new(2);
    let mut idle = [1.; 8];
    mixer.render(&mut idle);
    assert_eq!(idle, [0.; 8]);
    assert!(mixer.play(Cue::Rise));
    assert!(mixer.play(Cue::Impact));
    assert!(!mixer.play(Cue::Rumble));
    let mut prefix = [0.; 2701];
    mixer.render(&mut prefix);
    let rise = render(&[Cue::Rise], 3181);
    let impact = render(&[Cue::Impact], 3181);
    for (i, &sample) in prefix.iter().enumerate() {
        assert_eq!(sample, (rise[i] + impact[i]).clamp(-1., 1.));
    }
    assert!(mixer.set_volume(0.5));
    assert!(!mixer.set_volume(1.01));
    let mut block = [f32::NAN; 482];
    mixer.render(&mut block[1..481]);
    assert!(block[0].is_nan() && block[481].is_nan());
    for (i, &sample) in (2701..3181).zip(&block[1..481]) {
        assert_eq!(sample, 0.5 * (rise[i] + impact[i]));
    }
    assert_eq!(block[180], 0.5 * rise[2880]);
    assert!(mixer.play(Cue::Impact));
    assert!(!mixer.play(Cue::Rumble));
}

#[test]
fn clearing_two_active_voices_keeps_half_gain_for_the_next_cue() {
    let mut mixer = Mixer::new(2);
    assert!(mixer.play(Cue::Rise));
    assert!(mixer.play(Cue::Impact));
    mixer.render(&mut [0.; 2701]);
    assert!(mixer.set_volume(0.5));
    mixer.clear();
    let mut block = [f32::NAN; 482];
    mixer.render(&mut block);
    assert_eq!(block, [0.; 482]);
    assert!(mixer.play(Cue::Rise));
    mixer.render(&mut block);
    for (sample, full) in block.into_iter().zip(render(&[Cue::Rise], 482)) {
        assert_eq!(sample, 0.5 * full);
    }
    assert!(mixer.play(Cue::Impact));
}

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
        assert_eq!(mixer.play(Cue::Impact), capacity == 1);
    }
}

#[test]
fn distinct_effects_release_the_voice_at_their_exact_duration() {
    assert_eq!(SAMPLE_RATE, 48_000);
    let mut starts = Vec::new();
    for (cue, samples) in [(Cue::Impact, 2880), (Cue::Rise, 6720), (Cue::Rumble, 14400)] {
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
    let cues = [Cue::Impact, Cue::Rise, Cue::Rumble];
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
    let impact = render(&[Cue::Impact], 512);
    let rise = render(&[Cue::Rise], 512);
    let mixed = render(&[Cue::Impact, Cue::Rise], 512);
    for ((a, b), sample) in impact.iter().zip(rise).zip(mixed) {
        assert_eq!(sample, (a + b).clamp(-1.0, 1.0));
    }
    let peaks = render(&[Cue::Impact; 32], 4096);
    assert!(peaks.iter().all(|s| (-1.0..=1.0).contains(s)));
    assert!(peaks.contains(&1.0));
    assert!(peaks.contains(&-1.0));
}

#[test]
fn rejecting_an_excess_voice_preserves_playback_position() {
    let mut mixer = Mixer::new(1);
    assert!(mixer.play(Cue::Rise));
    mixer.render(&mut [0.0; 32]);
    assert!(!mixer.play(Cue::Rumble));
    let mut next = [0.0; 64];
    mixer.render(&mut next);
    assert_eq!(next, render(&[Cue::Rise], 96)[32..]);
}

#[test]
fn invalid_volume_leaves_previous_gain_intact() {
    let mut mixer = Mixer::new(1);
    assert!(mixer.set_volume(0.5));
    for invalid in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -0.01, 1.01] {
        assert!(!mixer.set_volume(invalid));
    }
    assert!(mixer.play(Cue::Impact));
    let mut output = [0.0; 512];
    mixer.render(&mut output);
    for (sample, full) in output.into_iter().zip(render(&[Cue::Impact], 512)) {
        assert_eq!(sample, full * 0.5);
    }
}

#[test]
fn mute_advances_playback_and_clear_releases_all_voices_without_changing_gain() {
    let mut mixer = Mixer::new(2);
    assert!(mixer.play(Cue::Rise));
    assert!(mixer.set_volume(0.0));
    let mut output = [1.0; 64];
    mixer.render(&mut output);
    assert_eq!(output, [0.0; 64]);
    assert!(mixer.set_volume(1.0));
    mixer.render(&mut output);
    assert_eq!(output, render(&[Cue::Rise], 128)[64..]);
    assert!(mixer.play(Cue::Rumble));
    assert!(mixer.set_volume(0.5));
    mixer.clear();
    mixer.render(&mut output);
    assert_eq!(output, [0.0; 64]);
    assert!(mixer.play(Cue::Impact));
    assert!(mixer.play(Cue::Impact));
    mixer.render(&mut output);
    assert_eq!(output.as_slice(), render(&[Cue::Impact], 64));
}
