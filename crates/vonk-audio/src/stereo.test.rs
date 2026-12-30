use std::io::Cursor;
use vonk_audio::{Emitter, Listener, Sample, StereoMixer, write_wav};

#[test]
fn playback_reads_incrementally_and_releases_at_exact_end() {
    use std::{
        io::Read,
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
        },
    };
    struct Meter(Cursor<Vec<u8>>, Arc<AtomicUsize>);
    impl Read for Meter {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let n = self.0.read(buf)?;
            self.1.fetch_add(n, Ordering::Relaxed);
            Ok(n)
        }
    }
    let count = Arc::new(AtomicUsize::new(0));
    let mut bytes = vec![];
    write_wav(&mut bytes, &[[0.25; 2]; 1000]).unwrap();
    let mut m = StereoMixer::new(1, 1);
    let id = m
        .stream(Meter(Cursor::new(bytes), count.clone()), 0, None)
        .unwrap();
    assert_eq!(count.load(Ordering::Relaxed), 44);
    m.render(&mut []).unwrap();
    assert_eq!(count.load(Ordering::Relaxed), 44);
    m.render(&mut [[0.; 2]; 10]).unwrap();
    assert!(count.load(Ordering::Relaxed) <= 44 + 12 * 4);
    m.render(&mut [[0.; 2]; 990]).unwrap();
    assert!(!m.stop(id));
    assert_eq!(Arc::strong_count(&count), 1);
}

fn mono() -> Vec<u8> {
    let mut wav=b"RIFF\x2c\0\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\xc0\x5d\0\0\x80\xbb\0\0\x02\0\x10\0data\x08\0\0\0".to_vec();
    for v in [0_i16, 16384, 0, -16384] {
        wav.extend(v.to_le_bytes());
    }
    wav
}

#[test]
fn resampling_stream_and_sample_agree_across_blocks() {
    let sample = Sample::wav(mono().as_slice(), 4).unwrap();
    assert!(Sample::wav(mono().as_slice(), 3).is_err());
    let mut m = StereoMixer::new(1, 1);
    m.play(&sample, 0, None).unwrap();
    assert!(m.play(&sample, 0, None).is_none());
    let mut output = [[9.; 2]; 10];
    m.render(&mut output).unwrap();
    assert_eq!(
        output,
        [0., 0.25, 0.5, 0.25, 0., -0.25, -0.5, -0.5, 0., 0.].map(|x| [x, x])
    );
    m.stream(Cursor::new(mono()), 0, None).unwrap();
    let mut split = [[0.; 2]; 10];
    for part in split.chunks_mut(3) {
        m.render(part).unwrap();
    }
    assert_eq!(output, split);
}

#[test]
fn listener_motion_orientation_and_bus_gain_affect_live_voices() {
    let sample = Sample::new(vec![[0.5; 2]; 8]).unwrap();
    let mut m = StereoMixer::new(1, 2);
    let source = Emitter {
        position: [1., 0., 0.],
        reference: 1.,
    };
    let voice = m.play(&sample, 1, Some(source)).unwrap();
    assert!(m.set_bus(1, 0.5));
    assert!(!m.set_bus(1, f32::NAN));
    let mut frame = [[0.; 2]];
    m.render(&mut frame).unwrap();
    assert_eq!(frame, [[0., 0.25]]);
    assert!(m.set_listener(Listener {
        position: [3., 0., 0.],
        right: [1., 0., 0.]
    }));
    m.render(&mut frame).unwrap();
    assert_eq!(frame, [[0.125, 0.]]);
    assert!(m.set_listener(Listener {
        position: [3., 0., 0.],
        right: [-2., 0., 0.]
    }));
    assert!(!m.set_listener(Listener {
        position: [0.; 3],
        right: [0.; 3]
    }));
    m.render(&mut frame).unwrap();
    assert_eq!(frame, [[0., 0.125]]);
    assert!(m.place(
        voice,
        Some(Emitter {
            position: [3., 0., 0.],
            reference: 1.
        })
    ));
    m.render(&mut frame).unwrap();
    assert!((frame[0][0] - 0.25 * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-6);
    assert_eq!(frame[0][0], frame[0][1]);
    assert!(m.stop(voice));
    m.play(&sample, 0, None).unwrap();
    assert!(!m.stop(voice));
}

#[test]
fn stereo_buses_clip_only_after_summing_and_mute_advances_time() {
    let mut wav = vec![];
    write_wav(&mut wav, &[[0.75, -0.5], [0.25, 0.]]).unwrap();
    let s = Sample::wav(wav.as_slice(), 2).unwrap();
    let mut m = StereoMixer::new(3, 2);
    m.play(&s, 0, None).unwrap();
    m.play(&s, 0, None).unwrap();
    m.stream(Cursor::new(wav), 1, None).unwrap();
    m.set_bus(1, 0.);
    let mut out = [[0.; 2]];
    m.render(&mut out).unwrap();
    assert_eq!(out, [[1., -1.]]);
    m.set_bus(1, 1.);
    m.render(&mut out).unwrap();
    assert_eq!(out, [[0.75, 0.]]);
}

#[test]
fn truncated_stream_releases_only_failed_voice() {
    let mut m = StereoMixer::new(2, 1);
    let s = Sample::new(vec![[0.25; 2]; 12]).unwrap();
    let mut wav = mono();
    wav.pop();
    m.stream(Cursor::new(wav), 0, None).unwrap();
    m.play(&s, 0, None).unwrap();
    let mut out = [[0.; 2]; 8];
    assert!(m.render(&mut out).is_err());
    assert_eq!(out[7], [0.25; 2]);
    assert!(m.play(&s, 0, None).is_some());
}

#[test]
fn riff_bounds_alignment_and_format_are_checked() {
    for (offset, byte) in [(0, 0), (4, 36), (20, 3), (22, 3), (32, 4), (34, 8), (40, 7)] {
        let mut wav = mono();
        wav[offset] = byte;
        assert!(Sample::wav(wav.as_slice(), 4).is_err());
    }
    let mut wav = mono();
    wav.splice(12..12, b"JUNK\x01\0\0\0x\0".iter().copied());
    wav[4] += 10;
    assert!(Sample::wav(wav.as_slice(), 4).is_ok());
    assert!(Sample::new(vec![[f32::NAN, 0.]]).is_none());
}
