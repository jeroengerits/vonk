use emberfall2::{Command, Game, Outcome};
use std::{io, path::Path};
use vonk_core::{score, session};

pub(super) struct Rules;
pub(super) type Session = session::Session<Rules>;

impl session::Simulation for Rules {
    type Game = Game;
    type Command = Command;
    type Outcome = Outcome;
    const GAME: u64 = u64::from_le_bytes(*b"EMBERFL2");
    const SCHEMA: u64 = u64::from_le_bytes(*b"EFINPUT2");
    const RATE: u32 = 60;
    const COMMANDS: u8 = 64;
    const TICKS: usize = 2 * 3600 * Self::RATE as usize;
    fn start(seed: u64) -> Game {
        Game::new(seed)
    }
    fn finished(game: &Game) -> bool {
        game.is_over()
    }
    fn tick(game: &mut Game, commands: &[Command]) -> Outcome {
        game.tick(commands)
    }
    fn encode(command: &Command) -> u8 {
        match command {
            Command::Left => 1,
            Command::Right => 2,
            Command::Rotate => 3,
            Command::SoftDrop => 4,
            Command::Drop => 5,
            Command::Frost => 7,
            Command::Vent => 8,
        }
    }
    fn decode(code: u8) -> Option<Command> {
        match code {
            1 => Some(Command::Left),
            2 => Some(Command::Right),
            3 => Some(Command::Rotate),
            4 => Some(Command::SoftDrop),
            5 => Some(Command::Drop),
            7 => Some(Command::Frost),
            8 => Some(Command::Vent),
            _ => None,
        }
    }
}

const BEST: [u8; 4] = *b"EF2B";
pub(super) fn load_best(path: &Path) -> io::Result<u64> {
    Ok(score::load(path, BEST)?.unwrap_or(0))
}
pub(super) fn save_best(path: &Path, value: u64) -> io::Result<()> {
    score::record(path, BEST, score::Order::Highest, value)
}
