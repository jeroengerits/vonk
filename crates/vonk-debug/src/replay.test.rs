use vonk_debug::*;
use vonk_session::Session;
#[path = "../tests/support/counter.rs"]
mod counter;
use counter::Counter;

#[test]
fn inspection_preserves_recording_and_stops_at_the_first_bad_digest() {
    let session = counter::recording();
    let mut playback = session.replay().unwrap();
    let mut digests: Vec<u64> = (8..=39).collect();
    assert!(diagnostics(&playback, &digests[..31]).is_none());
    let bytes = diagnostics(&playback, &digests).unwrap();
    assert_eq!(&bytes[..4], b"VDG1");
    assert_eq!(bytes.len(), 56 + 32 * 8);
    for (i, chunk) in bytes[56..].as_chunks::<8>().0.iter().enumerate() {
        assert_eq!(u64::from_le_bytes(*chunk), 8 + i as u64);
    }
    playback.step();
    assert_eq!(playback.progress(), (1, 32));
    let mut view = Inspector::new(playback, Some(&bytes), |v| *v);
    assert!(view.comparing());
    assert_eq!(view.progress(), (0, 32));
    assert_eq!(*view.game(), 7);
    view.seek(32);
    view.advance(16);
    assert_eq!(view.progress(), (16, 32));
    assert_eq!(*view.game(), 23);
    assert!(view.mismatch().is_none());
    view.cancel();
    view.advance(16);
    assert_eq!(view.progress(), (16, 32));
    view.seek(32);
    view.seek(8);
    assert_eq!(view.progress(), (0, 32));
    view.advance(16);
    assert_eq!((view.progress(), *view.game()), ((8, 32), 15));
    view.seek(usize::MAX);
    view.advance(40);
    assert_eq!((view.progress(), *view.game()), ((32, 32), 39));

    digests[11] = 88;
    let wrong = diagnostics(&session.replay().unwrap(), &digests).unwrap();
    let mut stopped = Inspector::new(session.replay().unwrap(), Some(&wrong), |v| *v);
    stopped.seek(32);
    stopped.advance(16);
    assert_eq!(
        stopped.mismatch(),
        Some(&Mismatch {
            tick: 12,
            commands: vec![12],
            expected: 88,
            actual: 19
        })
    );
    stopped.advance(16);
    assert_eq!(stopped.progress(), (12, 32));
    stopped.seek(11);
    assert!(stopped.mismatch().is_none());
    stopped.advance(16);
    assert_eq!(*stopped.game(), 18);
    assert_eq!(*session.game(), 39);
    let mut other = Session::<Counter>::new(7).unwrap();
    for i in 1..=32 {
        other.tick(&[if i == 12 { 99 } else { i }]).unwrap();
    }
    assert!(!Inspector::new(other.replay().unwrap(), Some(&bytes), |v| *v).comparing());
}

#[test]
fn first_difference_and_bounded_seek() {
    let mut s = Session::<Counter>::new(0).unwrap();
    let mut digests = vec![];
    for i in 1..=16 {
        s.tick(&[i]).unwrap();
        digests.push(*s.game());
    }
    let bytes = diagnostics(&s.replay().unwrap(), &digests).unwrap();
    let mut inspector = Inspector::new(s.replay().unwrap(), Some(&bytes), |v| *v);
    inspector.seek(16);
    inspector.advance(4);
    inspector.cancel();
    inspector.advance(4);
    assert_eq!(inspector.progress(), (4, 16));
    inspector.seek(2);
    inspector.advance(2);
    assert_eq!(*inspector.game(), 2);
    inspector.seek(16);
    inspector.advance(20);
    assert_eq!(inspector.progress(), (16, 16));
    assert!(inspector.mismatch().is_none());
    let mut i = Inspector::new(s.replay().unwrap(), Some(&bytes), |v| {
        if *v == 12 { 88 } else { *v }
    });
    i.seek(16);
    i.advance(20);
    assert_eq!(
        i.mismatch(),
        Some(&Mismatch {
            tick: 12,
            commands: vec![12],
            expected: 12,
            actual: 88
        })
    );
    assert_eq!(*s.game(), 16);
    for unavailable in [None, Some(&bytes[..bytes.len() - 1])] {
        assert!(!Inspector::new(s.replay().unwrap(), unavailable, |v| *v).comparing());
    }
    let mut other = Session::<Counter>::new(1).unwrap();
    for i in 1..=16 {
        other.tick(&[i]).unwrap();
    }
    assert!(!Inspector::new(other.replay().unwrap(), Some(&bytes), |v| *v).comparing());
}
