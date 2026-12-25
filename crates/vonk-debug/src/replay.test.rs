use vonk_debug::*;
use vonk_session::{Session, Simulation};
struct Counter;
impl Simulation for Counter {
    type Game = u64;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = 3;
    const SCHEMA: u64 = 4;
    fn start(seed: u64) -> u64 {
        seed
    }
    fn encode(c: &u8) -> u8 {
        *c
    }
    fn decode(c: u8) -> Option<u8> {
        Some(c)
    }
    fn tick(g: &mut u64, c: &[u8]) {
        *g += c.len() as u64;
    }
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
