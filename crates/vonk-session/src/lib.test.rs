use vonk_session::{Session, Simulation};
struct Digits;
impl Simulation for Digits {
    type Game = u64;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = 42;
    const SCHEMA: u64 = 12;
    const COMMANDS: u8 = 2;
    fn start(seed: u64) -> u64 {
        seed
    }
    fn encode(c: &u8) -> u8 {
        *c
    }
    fn decode(c: u8) -> Option<u8> {
        Some(c)
    }
    fn tick(game: &mut u64, commands: &[u8]) {
        *game *= 10;
        for &c in commands {
            *game = *game * 10 + u64::from(c);
        }
    }
}
#[test]
fn playback_retains_order_and_empty_ticks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("run");
    let mut run = Session::<Digits>::new(3).unwrap();
    run.tick(&[]).unwrap();
    run.tick(&[1, 2]).unwrap();
    assert!(run.tick(&[0; 3]).is_err());
    run.save(&path).unwrap();
    let resumed = Session::<Digits>::load(&path).unwrap();
    let mut playback = resumed.replay().unwrap();
    assert_eq!(playback.progress(), (0, 2));
    assert!(playback.step());
    assert_eq!(*playback.game(), 30);
    assert!(playback.step());
    assert!(!playback.step());
    assert_eq!(*resumed.game(), 30012);
    assert_eq!(playback.game(), resumed.game());
    playback.rewind();
    assert_eq!(playback.pending(), Some([].as_slice()));
    assert!(playback.step());
    assert_eq!(playback.pending(), Some([1, 2].as_slice()));
    assert_eq!(playback.recording().0, 3);
}
