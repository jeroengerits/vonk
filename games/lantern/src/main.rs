//! Lantern: recover the key and escape before the mine guardian catches you.
#![forbid(unsafe_code)]
use std::{
    io::{self, BufRead},
    path::Path,
};
use vonk_core::{
    animation::{Mode, frame},
    board, pathfinding,
    runtime::{self, Application, Result},
    score,
    session::{Session, Simulation},
    storage,
};

const MAP: [[u8; 11]; 7] = [
    *b"###########",
    *b"#...#....E#",
    *b"#.#.#.###.#",
    *b"#.#..K#...#",
    *b"#.#####.#.#",
    *b"#.......#.#",
    *b"###########",
];
const BEST: [u8; 4] = *b"LNTM";
type Cell = (usize, usize);

#[derive(Debug, Eq, PartialEq)]
struct Mine {
    player: Cell,
    guard: Cell,
    key: bool,
    turns: u64,
}
impl Mine {
    fn escaped(&self) -> bool {
        self.key && self.player == (9, 1)
    }
    fn draw(&self) {
        let mut grid = MAP;
        if self.key {
            grid[3][5] = b'.';
        }
        grid[self.guard.1][self.guard.0] = b'G';
        grid[self.player.1][self.player.0] = b'@';
        for row in grid {
            println!("{}", String::from_utf8_lossy(&row));
        }
        let light = if frame(self.turns, 1, 2, Mode::Repeat) == 0 {
            "*"
        } else {
            "+"
        };
        println!(
            "{light} Turn {} | Key: {} | Guardian moves {}",
            self.turns,
            self.key,
            if self.turns % 2 == 1 {
                "next"
            } else {
                "in two turns"
            }
        );
    }
}

struct Rules;
impl Simulation for Rules {
    type Game = Mine;
    type Command = u8;
    type Outcome = ();
    const GAME: u64 = u64::from_le_bytes(*b"LANTERN1");
    const SCHEMA: u64 = u64::from_le_bytes(*b"LNMOVES1");
    const RATE: u32 = 1;
    const COMMANDS: u8 = 1;
    const TICKS: usize = 4096;
    fn start(_: u64) -> Mine {
        Mine {
            player: (1, 1),
            guard: (1, 5),
            key: false,
            turns: 0,
        }
    }
    fn encode(command: &u8) -> u8 {
        *command
    }
    fn decode(code: u8) -> Option<u8> {
        b"wasd.".contains(&code).then_some(code)
    }
    fn finished(m: &Mine) -> bool {
        m.escaped() || m.guard == m.player
    }
    fn tick(m: &mut Mine, commands: &[u8]) {
        let (x, y) = m.player;
        let dest = match commands.first() {
            Some(b'w') => (x, y - 1),
            Some(b's') => (x, y + 1),
            Some(b'a') => (x - 1, y),
            Some(b'd') => (x + 1, y),
            _ => m.player,
        };
        if board::neighbors(m.player, MAP[0].len(), MAP.len()).any(|p| p == dest)
            && MAP[dest.1][dest.0] != b'#'
        {
            m.player = dest;
        }
        m.key |= m.player == (5, 3);
        m.turns += 1;
        if !Self::finished(m)
            && m.turns.is_multiple_of(2)
            && let Some(step) =
                pathfinding::next_step(&MAP, m.guard, m.player, |tile| *tile != b'#')
        {
            m.guard = step;
        }
    }
}

struct Run {
    #[cfg(feature = "debug-tools")]
    digests: Vec<u64>,
    session: Session<Rules>,
    action: u8,
}
impl Application for Run {
    fn update(&mut self, _: u64) -> Result<()> {
        self.session.tick(&[self.action])?;
        #[cfg(feature = "debug-tools")]
        self.digests.push(digest(self.session.game()));
        Ok(())
    }
}

#[cfg(feature = "debug-tools")]
fn digest(m: &Mine) -> u64 {
    u64::from_le_bytes([
        m.player.0 as u8,
        m.player.1 as u8,
        m.guard.0 as u8,
        m.guard.1 as u8,
        u8::from(m.key),
        m.turns as u8,
        (m.turns >> 8) as u8,
        0,
    ])
}

#[cfg(feature = "debug-tools")]
fn inspect(path: &Path, keys: &str) -> Result<()> {
    let session = Session::<Rules>::load(path)?;
    let bytes = storage::read(&path.with_extension("vdg"), 56 + 8 * Rules::TICKS as u64)
        .ok()
        .flatten();
    let mut view = vonk_core::debug::Inspector::new(session.replay()?, bytes.as_deref(), digest);
    if !view.comparing() {
        println!("Comparison unavailable");
    }
    for key in keys.bytes() {
        let (tick, total) = view.progress();
        match key {
            b'>' => view.seek(tick + 1),
            b'<' => view.seek(tick.saturating_sub(1)),
            b'e' => view.seek(total),
            b'c' => view.cancel(),
            b'.' => {}
            _ => continue,
        }
        view.advance(32);
        println!("Tick {}/{}", view.progress().0, total);
        view.game().draw();
        if let Some(diff) = view.mismatch() {
            println!("Replay diverged: {diff:?}");
            break;
        }
    }
    Ok(())
}

fn replay(path: &Path) -> Result<()> {
    let session = Session::<Rules>::load(path)?;
    let mut playback = session.replay()?;
    while playback.step() {
        playback.game().draw();
    }
    if playback.game() != session.game() {
        return Err("replay diverged".into());
    }
    println!("Replay matched: {} turns", session.game().turns);
    Ok(())
}

fn main() -> Result<()> {
    let dir = storage::directory(
        &concat!(env!("CARGO_PKG_NAME"), "_HOME").to_ascii_uppercase(),
        concat!(".", env!("CARGO_PKG_NAME")),
    )?;
    let save = dir.join("mine.vonkreplay");
    #[cfg(feature = "debug-tools")]
    if let Some(keys) = std::env::args()
        .nth(1)
        .and_then(|s| s.strip_prefix("--inspect=").map(String::from))
    {
        return inspect(&save, &keys);
    }
    let best = dir.join("best.bin");
    let mut run = Run {
        #[cfg(feature = "debug-tools")]
        digests: vec![],
        session: Session::new(0)?,
        action: b'.',
    };
    println!(
        "{} | @ Find K and reach E. Avoid G. Walls cost a turn.",
        env!("CARGO_PKG_NAME").to_ascii_uppercase()
    );
    println!("WASD move | . wait | P save | L load | R replay save | Q quit");
    if let Some(n) = score::load(&best, BEST)? {
        println!("Best: {n}");
    }
    run.session.game().draw();
    for line in io::stdin().lock().lines() {
        for key in line?.bytes().map(|b| b.to_ascii_lowercase()) {
            match key {
                b'q' => return Ok(()),
                b'p' => {
                    run.session.save(&save)?;
                    #[cfg(feature = "debug-tools")]
                    if let Some(bytes) =
                        vonk_core::debug::diagnostics(&run.session.replay()?, &run.digests)
                        && let Err(e) =
                            storage::update(&save.with_extension("vdg"), || Ok(Some(bytes)))
                    {
                        eprintln!("Diagnostics unavailable: {e}");
                    }
                    println!("Saved");
                    continue;
                }
                b'l' => match Session::load(&save) {
                    Ok(loaded) => {
                        run.session = loaded;
                        #[cfg(feature = "debug-tools")]
                        {
                            let mut p = run.session.replay()?;
                            run.digests.clear();
                            while p.step() {
                                run.digests.push(digest(p.game()));
                            }
                        }
                    }
                    Err(e) => {
                        println!("Cannot load: {e}");
                        continue;
                    }
                },
                b'r' => {
                    if let Err(e) = replay(&save) {
                        println!("Cannot replay: {e}");
                    }
                    continue;
                }
                _ if Rules::decode(key).is_some() => {
                    run.action = key;
                    runtime::advance(&mut run, [], 0)?;
                }
                _ => continue,
            }
            let mine = run.session.game();
            mine.draw();
            if mine.escaped() {
                score::record(&best, BEST, score::Order::Lowest, mine.turns)?;
                println!("Escaped in {} turns", mine.turns);
                return Ok(());
            }
            if mine.player == mine.guard {
                println!("Caught on turn {}", mine.turns);
                return Ok(());
            }
        }
    }
    Ok(())
}
