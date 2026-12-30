use vonk_session::{Session, Simulation};

pub struct Counter;

impl Simulation for Counter {
    type Game = u64;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = 3;
    const SCHEMA: u64 = 4;

    fn start(seed: u64) -> u64 {
        seed
    }
    fn encode(command: &u8) -> u8 {
        *command
    }
    fn decode(byte: u8) -> Option<u8> {
        Some(byte)
    }
    fn tick(value: &mut u64, commands: &[u8]) {
        *value += commands.len() as u64;
    }
}

pub fn recording() -> Session<Counter> {
    let mut session = Session::<Counter>::new(7).unwrap();
    for i in 1..=32 {
        session.tick(&[i]).unwrap();
    }
    session
}
