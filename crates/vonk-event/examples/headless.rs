#[path = "../tests/support/mod.rs"]
pub mod support;

use support::headless::*;
use vonk_event::ReadError;

pub struct Trace {
    pub audio: Vec<(u64, usize, u16)>,
    pub frame_a: (Vec<u16>, usize),
    pub frame_b: (Vec<u16>, usize),
    pub reloaded_hp: u16,
}

/// Collects audio and presentation observations across ticks and a world reload.
///
/// # Errors
/// Propagates failures to initialize, simulate or present either world.
///
/// # Panics
/// Panics if the replacement accepts an old subscription or damages a reused entity.
pub fn run() -> Result<Trace> {
    let mut game = Game::new(TARGET)?;
    let mut audio = Vec::new();
    for (tick, damage) in [(120, 12), (121, 25), (122, 8)] {
        let hits = game.tick(
            tick,
            CollisionStarted {
                target: TARGET,
                damage,
            },
        )?;
        audio.push((tick, hits, game.hp));
    }
    let frame_a = game.present()?;
    let frame_b = game.present()?;

    let mut old_hud = game.hud;
    let mut replacement = Game::new(Entity {
        generation: 2,
        ..TARGET
    })?;
    assert_eq!(
        replacement.bus.read(&mut old_hud).err(),
        Some(ReadError::WrongBus)
    );
    let stale = CollisionStarted {
        target: TARGET,
        damage: 30,
    };
    assert_eq!(replacement.tick(123, stale)?, 0);
    replacement.present()?;
    Ok(Trace {
        audio,
        frame_a,
        frame_b,
        reloaded_hp: replacement.displayed_hp,
    })
}

/// Checks the headless trace and prints the observations for each frame.
///
/// # Errors
/// Propagates errors from [`run`].
///
/// # Panics
/// Panics if world isolation, audio delivery, presentation or restored health
/// differs from the expected trace.
pub fn main() -> Result<()> {
    let trace = run()?;
    assert_eq!(trace.audio, [(120, 1, 18), (121, 1, 0), (122, 0, 0)]);
    assert_eq!(trace.frame_a, (vec![18, 0], 1));
    assert_eq!(trace.frame_b, (vec![], 0));
    assert_eq!(trace.reloaded_hp, 30);
    for (tick, hits, hp) in trace.audio {
        println!("tick {tick}: HP {hp}, audio hits {hits}");
    }
    for (frame, (hud, deaths)) in [("A", trace.frame_a), ("B", trace.frame_b)] {
        println!("frame {frame}: HUD {hud:?}, death effects {deaths}");
    }
    println!(
        "scene reload: HUD {} HP after stale contact",
        trace.reloaded_hp
    );
    Ok(())
}
