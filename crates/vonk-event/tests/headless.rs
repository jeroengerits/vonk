#[path = "../examples/headless.rs"]
pub mod example;

use example::support::headless::*;
use vonk_event::{CommitError, PublishError, PublishReason, ReadError, prelude::*};

fn hit(damage: u16) -> CollisionStarted {
    CollisionStarted {
        target: TARGET,
        damage,
    }
}

#[test]
fn two_hits_one_death_across_render_schedules() -> Result<()> {
    for schedule in [&[1, 1, 1][..], &[3], &[0, 2, 0, 1, 0]] {
        let mut game = Game::new(TARGET)?;
        let mut hits = [(120, 12), (121, 25), (122, 8)].into_iter();
        let mut audio = Vec::new();
        let mut hud = Vec::new();
        let mut deaths = 0;
        for &ticks in schedule {
            for (tick, damage) in hits.by_ref().take(ticks) {
                let sounds = game.tick(tick, hit(damage))?;
                audio.push((tick, sounds, game.hp));
            }
            let (changes, effects) = game.present()?;
            hud.extend(changes);
            deaths += effects;
        }
        assert_eq!(audio, [(120, 1, 18), (121, 1, 0), (122, 0, 0)]);
        assert_eq!(hud, [18, 0]);
        assert_eq!(game.displayed_hp, 0);
        assert_eq!(deaths, 1);
        assert_eq!(game.present()?, (vec![], 0));
        assert_eq!(game.bus.read(&mut game.audio)?.count(), 0);
    }
    Ok(())
}

#[test]
fn death_scores_once_then_defers_loot_and_removal_to_end_of_tick() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    let mut scores = game.bus.subscribe::<ScoreChanged>(Start::Now)?;
    let mut loot = game.bus.subscribe::<LootDropped>(Start::Now)?;
    let mut removals = game.bus.subscribe::<EntityRemoved>(Start::Now)?;
    game.tick(120, hit(12))?;
    assert!(!game.removed);
    game.tick(121, hit(25))?;
    game.tick(122, hit(8))?;
    assert_eq!(game.score, 1);
    assert!(game.removed);
    assert_eq!(
        game.bus
            .read(&mut scores)?
            .map(|r| (r.step, r.event.0))
            .collect::<Vec<_>>(),
        [(Step::new(121, 30), 1)]
    );
    let expected = [(Step::new(121, 40), TARGET)];
    assert_eq!(
        game.bus
            .read(&mut loot)?
            .map(|r| (r.step, r.event.0))
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        game.bus
            .read(&mut removals)?
            .map(|r| (r.step, r.event.0))
            .collect::<Vec<_>>(),
        expected
    );
    Ok(())
}

#[test]
fn replacement_rejects_old_readers_and_stale_contacts() -> Result<()> {
    let mut old = Game::new(TARGET)?;
    old.tick(120, hit(30))?;
    old.present()?;
    let mut stale_hud = old.hud;
    let mut stale_vfx = old.vfx;
    let replacement = Entity {
        generation: 2,
        ..TARGET
    };
    let mut game = Game::new(replacement)?;
    assert_eq!(
        game.bus.read(&mut stale_hud).err(),
        Some(ReadError::WrongBus)
    );
    assert_eq!(
        game.bus.read(&mut stale_vfx).err(),
        Some(ReadError::WrongBus)
    );
    assert_eq!(game.displayed_hp, game.hp);
    assert_eq!(game.tick(121, hit(30))?, 0);
    assert_eq!(game.hp, 30);
    assert_eq!(game.present()?, (vec![], 0));
    assert_eq!(
        game.tick(
            122,
            CollisionStarted {
                target: replacement,
                damage: 5
            }
        )?,
        1
    );
    assert_eq!(game.present()?, (vec![25], 0));
    Ok(())
}

#[test]
fn catch_up_assigns_both_edges_once_in_admission_order() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    let mut inputs = game.bus.subscribe::<InputEdge>(Start::Now)?;
    game.inputs
        .extend([InputEdge::FirePressed, InputEdge::FireReleased]);
    game.advance_frame(1, &[])?;
    assert_eq!(game.bus.read(&mut inputs)?.count(), 0);
    game.advance_frame(2, &[(120, hit(12)), (121, hit(25)), (122, hit(8))])?;
    assert_eq!(
        game.bus
            .read(&mut inputs)?
            .map(|r| (r.step, *r.event))
            .collect::<Vec<_>>(),
        [
            (Step::new(120, 10), InputEdge::FirePressed),
            (Step::new(120, 10), InputEdge::FireReleased),
        ]
    );
    assert!(game.inputs.is_empty());
    Ok(())
}

#[test]
fn paused_frames_process_ui_without_advancing_simulation() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    let mut ui = game.ui.subscribe::<PauseChanged>(Start::Now)?;
    let mut inputs = game.bus.subscribe::<InputEdge>(Start::Now)?;
    let ticks = [(120, hit(12)), (121, hit(25)), (122, hit(8))];
    game.ui.try_publish(PauseChanged(true))?;
    game.inputs.push(InputEdge::JumpPressed);
    assert!(game.advance_frame(1, &ticks)?.is_empty());
    game.inputs.push(InputEdge::JumpReleased);
    assert!(game.advance_frame(2, &ticks)?.is_empty());
    assert_eq!(game.hp, 30);
    assert_eq!(game.bus.read(&mut inputs)?.count(), 0);
    assert_eq!(game.present()?, (vec![], 0));
    game.ui.try_publish(PauseChanged(false))?;
    assert_eq!(game.advance_frame(3, &ticks)?, [1, 1, 0]);
    assert_eq!(game.present()?, (vec![18, 0], 1));
    assert_eq!(
        game.bus
            .read(&mut inputs)?
            .map(|r| *r.event)
            .collect::<Vec<_>>(),
        [InputEdge::JumpPressed, InputEdge::JumpReleased]
    );
    assert_eq!(
        game.ui
            .read(&mut ui)?
            .map(|r| (r.step.tick, r.event.0))
            .collect::<Vec<_>>(),
        [(1, true), (3, false)]
    );
    Ok(())
}

#[test]
fn full_death_channel_retries_same_contact_without_republishing_input() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    game.tick(120, hit(12))?;
    let mut contacts = game.bus.subscribe::<CollisionStarted>(Start::Now)?;
    let mut inputs = game.bus.subscribe::<InputEdge>(Start::Now)?;
    let mut deaths = game.bus.subscribe::<EntityDied>(Start::Now)?;
    game.inputs.push(InputEdge::FirePressed);
    game.begin_tick(121, hit(25))?;
    let other = Entity { slot: 8, ..TARGET };
    game.bus.try_publish(EntityDied(other))?;
    let err = game
        .finish_tick()
        .unwrap_err()
        .downcast::<PublishError<EntityDied>>()?;
    assert_eq!(err.reason, PublishReason::Full);
    assert_eq!(err.event.0, TARGET);
    assert_eq!((game.hp, game.score, game.removed), (18, 0, false));
    assert_eq!(game.bus.remaining_pending::<DamageApplied>()?, 1);
    assert_eq!(game.bus.remaining_pending::<ScoreChanged>()?, 1);
    assert_eq!(game.bus.remaining_pending::<EntityDied>()?, 0);
    assert!(game.begin_tick(122, hit(1)).is_err());
    game.bus.commit(Step::new(121, 25))?;
    assert_eq!(game.bus.read(&mut game.audio)?.count(), 0);
    assert_eq!(game.finish_tick()?, 1);
    assert_eq!((game.hp, game.score, game.removed), (0, 1, true));
    assert!(game.finish_tick().is_err());
    assert_eq!(
        game.bus
            .read(&mut inputs)?
            .map(|r| (r.step, *r.event))
            .collect::<Vec<_>>(),
        [(Step::new(121, 10), InputEdge::FirePressed)]
    );
    assert_eq!(
        game.bus
            .read(&mut contacts)?
            .map(|r| (r.step, r.event.damage))
            .collect::<Vec<_>>(),
        [(Step::new(121, 20), 25)]
    );
    assert_eq!(
        game.bus
            .read(&mut deaths)?
            .map(|r| (r.step, r.event.0))
            .collect::<Vec<_>>(),
        [(Step::new(121, 25), other), (Step::new(121, 30), TARGET)]
    );
    assert_eq!(game.present()?.0, [18, 0]);
    Ok(())
}

#[test]
fn full_score_channel_leaves_both_combat_outputs_unstaged() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    game.begin_tick(120, hit(30))?;
    game.bus.try_publish(ScoreChanged(10))?;
    let err = game
        .finish_tick()
        .unwrap_err()
        .downcast::<PublishError<ScoreChanged>>()?;
    assert_eq!(err.reason, PublishReason::Full);
    assert_eq!((game.hp, game.score), (30, 0));
    assert_eq!(game.bus.remaining_pending::<DamageApplied>()?, 1);
    assert_eq!(game.bus.remaining_pending::<EntityDied>()?, 1);
    Ok(())
}

#[test]
fn rejected_tick_keeps_buffered_edges_for_the_next_valid_tick() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    let mut inputs = game.bus.subscribe::<InputEdge>(Start::Now)?;
    game.tick(120, hit(12))?;
    game.inputs.push(InputEdge::FirePressed);
    let err = game.tick(120, hit(25)).unwrap_err();
    assert_eq!(
        err.downcast_ref::<CommitError>(),
        Some(&CommitError::InvalidStep)
    );
    game.tick(121, hit(25))?;
    assert_eq!(
        game.bus
            .read(&mut inputs)?
            .map(|r| (r.step, *r.event))
            .collect::<Vec<_>>(),
        [(Step::new(121, 10), InputEdge::FirePressed)]
    );
    Ok(())
}

#[test]
fn lagged_hud_rebuilds_from_world_and_resumes_at_the_tail() -> Result<()> {
    let mut game = Game::new(TARGET)?;
    for tick in 1..=9 {
        game.tick(tick, hit(1))?;
    }
    assert_eq!(game.present()?, (vec![], 0));
    assert_eq!(game.displayed_hp, 21);
    game.tick(10, hit(1))?;
    assert_eq!(game.present()?, (vec![20], 0));
    Ok(())
}

#[test]
fn public_example_matches_headless_trace() -> Result<()> {
    assert!(
        include_str!("../README.md")
            .contains("cargo run --locked -p vonk-event --example headless")
    );
    struct DamageApplied {
        target: u64,
        hp_after: u16,
    }

    let mut bus = EventBus::new();
    bus.register::<DamageApplied>(ChannelConfig {
        max_pending: 64,
        history: 256,
    })?;
    let mut audio = bus.subscribe::<DamageApplied>(Start::Now)?;
    let mut hud = bus.subscribe::<DamageApplied>(Start::Now)?;
    let mut sounds = Vec::new();
    for (tick, hp_after) in [(120, 18), (121, 0)] {
        bus.try_publish(DamageApplied {
            target: 7,
            hp_after,
        })?;
        assert_eq!(bus.read(&mut audio)?.count(), 0);
        bus.commit(Step::new(tick, 30))?;
        sounds.push((tick, bus.read(&mut audio)?.count(), hp_after));
        assert_eq!(bus.read(&mut audio)?.count(), 0);
    }
    let changes = bus
        .read(&mut hud)?
        .map(|r| (r.event.target, r.event.hp_after))
        .collect::<Vec<_>>();
    assert_eq!(changes, [(7, 18), (7, 0)]);
    let trace = example::run()?;
    sounds.push((122, 0, 0));
    assert_eq!(trace.audio, sounds);
    assert_eq!(
        trace.frame_a,
        (changes.into_iter().map(|(_, hp)| hp).collect(), 1)
    );
    assert_eq!(trace.frame_b, (vec![], 0));
    assert_eq!(trace.reloaded_hp, 30);
    Ok(())
}
