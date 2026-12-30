use vonk_particle::*;

#[test]
fn world_emission_uses_the_replay_schedule_and_rejects_invalid_geometry() {
    let e = WorldEmitter {
        rate: 37,
        lifetime: 17,
        ..Default::default()
    };
    let screen = Emitter {
        rate: e.rate,
        lifetime: e.lifetime,
        ..Default::default()
    };
    for t in [0, 1, 16, 17, u64::MAX, 1] {
        assert_eq!(e.frame(t), screen.frame(t));
    }
    for invalid in [
        WorldEmitter {
            origin: [0., 0., f32::NAN],
            ..e
        },
        WorldEmitter {
            velocity: [f32::MAX; 3],
            ..e
        },
        WorldEmitter {
            spread: [-1.; 3],
            ..e
        },
        WorldEmitter {
            size: [0., f32::INFINITY],
            ..e
        },
        WorldEmitter { max_pixels: 0, ..e },
        WorldEmitter { lifetime: 0, ..e },
    ] {
        assert!(invalid.frame(1).is_none());
    }
}

#[test]
fn emitter_limits_and_fractional_births() {
    let e = Emitter {
        rate: 1,
        lifetime: 1,
        ..Emitter::default()
    };
    assert_eq!(e.frame(58).unwrap().count, 0);
    assert_eq!(e.frame(59).unwrap().count, 1);
    assert_eq!(e.frame(60).unwrap().count, 0);
    for bad in [
        Emitter {
            rate: u16::MAX,
            lifetime: 61,
            ..e
        },
        Emitter {
            size: [1025, 0],
            ..e
        },
        Emitter {
            velocity: [i16::MIN, 0],
            ..e
        },
        Emitter {
            spread: [u16::MAX, 0],
            ..e
        },
        Emitter {
            origin: [i32::MIN, 0],
            ..e
        },
    ] {
        assert!(bad.frame(59).is_none());
    }
}

#[test]
fn emission_is_independent_of_sampling_order() {
    let mut e = Emitter {
        rate: 30,
        lifetime: 4,
        origin: [3, 8],
        velocity: [2, -1],
        size: [4, 2],
        color: [[240, 0, 0, 255], [0, 200, 0, 255]],
        ..Emitter::default()
    };
    assert_eq!(e.frame(0).unwrap().count, 0);
    let at = |t| e.frame(t).unwrap().count;
    assert_eq!([at(1), at(4), at(5), at(6)], [1, 2, 2, 2]);
    assert_eq!(
        e.sample(3, 0).unwrap(),
        Sample {
            position: [7, 6],
            size: 3,
            color: [120, 100, 0, 255]
        }
    );
    assert_eq!(e.sample(5, 0), e.sample(3, 0));
    assert_eq!(e.sample(3, 2), None);
    e.rate = 150;
    e.spread = [8, 7];
    let snapshot = |e: &Emitter, t| {
        (0..e.frame(t).unwrap().count)
            .map(|i| e.sample(t, i).unwrap())
            .collect::<Vec<_>>()
    };
    let before = snapshot(&e, 41);
    assert_eq!(before.len(), 10);
    assert_eq!(snapshot(&e, u64::MAX).len(), 10);
    assert_eq!(snapshot(&e, 41), before);
    e.seed = 99;
    assert_ne!(snapshot(&e, 41), before);
    e.rate = 0;
    assert_eq!(e.frame(100).unwrap().count, 0);
    e.lifetime = 0;
    assert!(e.frame(0).is_none());
}
#[test]
fn particles_expire_and_repeat_at_exact_boundaries() {
    let p = Particle {
        origin: [1, 5],
        velocity: [2, -1],
        lifetime: 3,
    };
    assert_eq!(p.position(2), Some([5, 3]));
    assert_eq!(p.position(3), None);
    assert_eq!(p.repeating(2, 1), Some([1, 5]));
    assert_eq!(Particle { lifetime: 0, ..p }.repeating(1, 1), None);
}
