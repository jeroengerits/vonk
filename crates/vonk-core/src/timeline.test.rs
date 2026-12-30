use vonk_core::timeline::{Channel, Curve, Keyframe, Marker, Player, Timeline, Track};

fn film() -> Timeline {
    Timeline {
        version: 1,
        duration: 1000,
        tracks: vec![Track {
            channel: Channel::Yaw,
            keys: vec![
                Keyframe {
                    time: 100,
                    value: 0,
                    curve: Curve::Smooth,
                },
                Keyframe {
                    time: 500,
                    value: 64,
                    curve: Curve::Linear,
                },
                Keyframe {
                    time: 700,
                    value: 100,
                    curve: Curve::Hold,
                },
                Keyframe {
                    time: 900,
                    value: 0,
                    curve: Curve::Hold,
                },
            ],
        }],
        markers: [(0, "open"), (500, "cue"), (1000, "close")]
            .map(|(time, s)| Marker {
                time,
                name: s.into(),
            })
            .to_vec(),
    }
}

#[test]
fn endpoint_holds_linear_smooth_and_step_are_stateless() {
    let timeline = film();
    for (time, value) in [
        (0, 0.),
        (200, 10.),
        (500, 64.),
        (600, 82.),
        (899, 100.),
        (900, 0.),
        (1200, 0.),
        (200, 10.),
    ] {
        assert_eq!(timeline.tracks[0].sample(time), Some(value));
    }
}

#[test]
fn playback_markers_cross_seams_once_and_seeks_are_silent() {
    let film = film();
    let mut p = Player::default();
    assert!(p.advance(&film, 900).unwrap().is_empty());
    p.playing = true;
    assert_eq!(p.advance(&film, 500).unwrap(), ["open", "cue"]);
    p.playing = false;
    assert!(p.advance(&film, 700).unwrap().is_empty());
    p.playing = true;
    assert_eq!(p.advance(&film, 900).unwrap(), ["close"]);
    assert!(!p.playing);
    p.seek(&film, 500);
    p.playing = true;
    p.looping = true;
    assert_eq!(
        p.advance(&film, 1500).unwrap(),
        ["close", "open", "cue", "close", "open"]
    );
    assert_eq!(p.time(), 0);
    assert!(p.advance(&film, 0).unwrap().is_empty());
    p.stop();
    assert!(!p.playing);
    p.playing = true;
    assert_eq!(p.advance(&film, 1).unwrap(), ["open"]);
}

#[test]
fn invalid_edits_and_excessive_looping_are_transactional() {
    let mut f = film();
    let bytes = f.encode().unwrap();
    assert_eq!(Timeline::decode(&bytes).unwrap(), f);
    assert!(Timeline::decode(&bytes[..bytes.len() - 1]).is_err());
    let mut p = Player::default();
    p.playing = true;
    p.looping = true;
    assert!(p.advance(&f, u32::MAX).is_err());
    assert_eq!(p.time(), 0);
    f.tracks.push(f.tracks[0].clone());
    assert!(f.validate().is_err());
    f.tracks.pop();
    f.tracks[0].keys[1].time = 100;
    assert!(f.encode().is_err());
    f = film();
    f.tracks[0].channel = Channel::Zoom;
    assert!(f.validate().is_err());
    f = film();
    f.markers.reverse();
    assert!(f.validate().is_err());
}
