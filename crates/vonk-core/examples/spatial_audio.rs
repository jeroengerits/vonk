use std::io::{self, Cursor};
use vonk_core::audio::{
    Cue, Emitter, Listener, Mixer, SAMPLE_RATE, Sample, StereoMixer, write_wav,
};

fn render() -> io::Result<Vec<u8>> {
    let mut synth = Mixer::new(1);
    let mut mono = vec![0.; SAMPLE_RATE as usize * 4];
    for block in mono.chunks_mut(14400) {
        assert!(synth.play(Cue::Rumble));
        synth.render(block);
        synth.clear();
    }
    let mut wav = vec![];
    write_wav(&mut wav, &mono.iter().map(|&s| [s, s]).collect::<Vec<_>>())?;
    let mut click = [0.; 2880];
    assert!(synth.play(Cue::Impact));
    synth.render(&mut click);
    let mut effect = vec![];
    write_wav(&mut effect, &click.map(|v| [v, v]))?;
    let sample = Sample::wav(effect.as_slice(), click.len())?;
    let mut mixer = StereoMixer::new(2, 2);
    assert!(mixer.set_bus(0, 0.8) && mixer.set_bus(1, 0.18));
    let voice = mixer.stream(Cursor::new(wav), 0, None)?;
    let mut frames = vec![[0.; 2]; mono.len()];
    for (i, block) in frames.chunks_mut(480).enumerate() {
        let t = i as f32 / 399.;
        let position = [(2. * t - 1.) * 6., 0., 1.];
        assert!(mixer.place(
            voice,
            Some(Emitter {
                position,
                reference: 1.
            })
        ));
        assert!(mixer.set_listener(Listener {
            position: [0., 0., -0.25 * t],
            ..Listener::default()
        }));
        if i == 200 {
            mixer.play(&sample, 1, None).unwrap();
        }
        mixer.render(block)?;
    }
    let energy = |start: usize| {
        let section = &frames[start..start + 24000];
        [0, 1].map(|c| (section.iter().map(|f| f[c] * f[c]).sum::<f32>() / 24000.).sqrt())
    };
    let [left, near, right] = [0, 84000, 168000].map(energy);
    println!("RMS [L,R] start {left:?}, closest {near:?}, end {right:?}");
    assert!(left[0] > 4. * left[1] && right[1] > 4. * right[0]);
    assert!(near[0] > left[0] && near[1] > right[1]);
    let mut output = vec![];
    write_wav(&mut output, &frames)?;
    Ok(output)
}

fn main() -> io::Result<()> {
    let wav = render()?;
    assert!(wav == render()?);
    if let Some(path) = std::env::args_os().nth(1) {
        std::fs::write(path, &wav)?;
    }
    println!(
        "Two identical renders: 192000 stereo frames, {} bytes",
        wav.len()
    );
    Ok(())
}
