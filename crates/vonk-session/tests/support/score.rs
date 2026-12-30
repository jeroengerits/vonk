use vonk_session::Simulation;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    Add,
    Double,
}

pub const BATCH: [Command; 2] = [Command::Add, Command::Double];

#[derive(Debug, Eq, PartialEq)]
pub struct Score {
    pub value: u64,
    pub ticks: usize,
}

impl vonk_session::Checkpointed for Score {
    type Image = (u64, usize);
    fn capture(game: &Self) -> Self::Image {
        (game.value, game.ticks)
    }
    fn restore(tick: usize, image: &Self::Image) -> Option<Self> {
        (image.1 == tick).then_some(Self {
            value: image.0,
            ticks: tick,
        })
    }
}

impl Simulation for Score {
    type Game = Self;
    type Command = Command;
    type Outcome = u64;
    const GAME: u64 = 10;
    const SCHEMA: u64 = 12;
    const COMMANDS: u8 = 2;
    const TICKS: usize = 64;

    fn start(seed: u64) -> Self {
        Self {
            value: seed,
            ticks: 0,
        }
    }

    fn encode(command: &Command) -> u8 {
        match command {
            Command::Add => 1,
            Command::Double => 2,
        }
    }

    fn decode(code: u8) -> Option<Command> {
        match code {
            1 => Some(Command::Add),
            2 => Some(Command::Double),
            _ => None,
        }
    }

    fn tick(game: &mut Self, commands: &[Command]) -> u64 {
        for command in commands {
            game.value = match command {
                Command::Add => game.value.wrapping_add(1),
                Command::Double => game.value.wrapping_mul(2),
            };
        }
        game.ticks += 1;
        game.value
    }

    fn finished(game: &Self) -> bool {
        game.ticks >= Self::TICKS
    }
}
