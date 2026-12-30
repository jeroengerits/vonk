//! Emberfall rule fixtures driven exclusively by ordered tick inputs.

use emberfall2::{
    Command::{self, Drop, Left, Right, Rotate, SoftDrop},
    Game, Outcome,
};

const IDLE: Outcome = Outcome {
    locked: false,
    cleared: 0,
    game_over: false,
};

#[test]
fn frost_pauses_only_gravity_and_vent_spends_heat_without_scoring() {
    let mut g = Game::new(1);
    let start = g.active();
    g.tick(&[Command::Frost]);
    assert_eq!(g.charge(), 0);
    for _ in 1..240 {
        g.tick(&[]);
    }
    assert_eq!(g.active(), start);
    assert_eq!(g.frost(), 0);
    g.tick(&[Command::Vent]);
    assert_eq!(g.charge(), 0);
    let mut g = Game::new(1);
    for _ in 0..3 {
        g.tick(&[Drop]);
    }
    assert_eq!(g.charge(), 6);
    let board = *g.board();
    let score = g.score();
    g.tick(&[Command::Vent]);
    assert_eq!(g.charge(), 0);
    assert_eq!(&g.board()[1..], &board[..15]);
    assert_eq!(g.score(), score);
    assert_eq!(g.lines(), 0);
}

fn assert_blocked(game: &Game, command: Command) {
    let mut idle = game.clone();
    let mut attempted = game.clone();
    assert_eq!(idle.tick(&[]), IDLE);
    assert_eq!(attempted.tick(&[command]), IDLE);
    assert_eq!(attempted, idle);
}

#[test]
fn spawn_and_projection_are_read_only() {
    let game = Game::new(1);
    let before = game.clone();
    assert_eq!(game.board(), &[[0; 9]; 16]);
    assert_eq!(game.active(), [(4, 0), (5, 0)]);
    assert_eq!(game.landing(), [(4, 15), (5, 15)]);
    assert_eq!(game.preview(), [(0, 0), (1, 0), (0, 1)]);
    assert_eq!((game.score(), game.level(), game.lines()), (0, 1, 0));
    assert!(!game.is_over());
    assert_eq!(game, before);
}

#[test]
fn walls_ceiling_and_floor_reject_out_of_bounds_cells() {
    let mut game = Game::new(1);
    game.tick(&[Left; 4]);
    assert_eq!(game.active(), [(0, 0), (1, 0)]);
    assert_blocked(&game, Left);
    game.tick(&[Right; 7]);
    assert_eq!(game.active(), [(7, 0), (8, 0)]);
    assert_blocked(&game, Right);
    game.tick(&[Rotate, Rotate]);
    assert_eq!(game.active(), [(7, 0), (6, 0)]);
    assert_blocked(&game, Rotate);
    game.tick(&[SoftDrop; 15]);
    game.tick(&[Rotate, Rotate]);
    assert_eq!(game.active(), [(7, 15), (8, 15)]);
    assert_blocked(&game, Rotate);
    assert!(game.tick(&[SoftDrop]).locked);
}

#[test]
fn settled_cells_block_translation_and_rotation() {
    let mut game = Game::new(1);
    game.tick(&[Drop]);
    game.tick(&[SoftDrop, Rotate, Rotate, Left]);
    game.tick(&[SoftDrop; 14]);
    assert_eq!(game.active(), [(3, 15), (2, 15), (3, 14)]);
    assert_blocked(&game, Right);
    assert_blocked(&game, Rotate);
}

#[test]
fn gravity_moves_every_36_ticks_and_soft_drop_restarts_the_interval() {
    let mut game = Game::new(1);
    for _ in 1..36 {
        assert_eq!(game.tick(&[]), IDLE);
    }
    assert_eq!(game.active()[0], (4, 0));
    game.tick(&[]);
    assert_eq!(game.active()[0], (4, 1));
    for _ in 1..36 {
        game.tick(&[]);
    }
    game.tick(&[SoftDrop]);
    assert_eq!(game.active()[0], (4, 2));
    game.tick(&[SoftDrop; 13]);
    for _ in 1..36 {
        assert_eq!(game.tick(&[]), IDLE);
    }
    assert!(game.tick(&[]).locked);
}

#[test]
fn command_order_matters_and_lock_discards_the_remaining_batch() {
    let mut game = Game::new(1);
    let mut soft = game.clone();
    game.tick(&[]);
    game.tick(&[]);
    let outcome = game.tick(&[Left, Drop, Right, Drop]);
    assert_eq!(
        outcome,
        Outcome {
            locked: true,
            ..IDLE
        }
    );
    assert_eq!(game.board()[15], [0, 0, 0, 1, 1, 0, 0, 0, 0]);
    assert_eq!(game.score(), 10);
    assert_eq!(game.active(), [(4, 0), (5, 0), (4, 1)]);
    assert_eq!(game.landing(), [(4, 13), (5, 13), (4, 14)]);
    soft.tick(&[Left]);
    soft.tick(&[SoftDrop; 15]);
    assert_eq!(soft.tick(&[SoftDrop, Right, Drop]), outcome);
    assert_eq!(game, soft);
}

fn place(game: &mut Game, turns: usize, column: usize) -> u32 {
    let mut commands = vec![SoftDrop; 2];
    commands.extend_from_slice(&[Rotate; 3][..turns]);
    commands.extend(std::iter::repeat_n(
        if column < 4 { Left } else { Right },
        column.abs_diff(4),
    ));
    commands.push(Drop);
    let result = game.tick(&commands);
    assert!(result.locked && !result.game_over);
    result.cleared
}

#[test]
fn adjacent_rows_compact_together_and_earn_heat() {
    let mut game = Game::new(1);
    for (turns, column) in [(3, 3), (3, 5), (0, 1), (3, 4), (3, 1)] {
        assert_eq!(place(&mut game, turns, column), 0);
    }
    assert_eq!(place(&mut game, 0, 7), 1);
    assert_eq!(game.score(), 215);
    assert_eq!(place(&mut game, 2, 4), 0);
    assert_eq!(place(&mut game, 2, 7), 2);
    assert_eq!(game.lines(), 3);
    assert_eq!(game.score(), 540);
    assert_eq!(game.board()[..15], [[0; 9]; 15]);
    assert_eq!(game.board()[15], [0, 5, 0, 4, 4, 4, 6, 6, 0]);
}

#[test]
fn nonadjacent_rows_clear_without_heat_and_keep_the_row_between_them() {
    let mut game = Game::new(1);
    for (turns, column) in [(2, 6), (2, 6), (3, 8), (2, 3), (3, 3), (1, 6)] {
        assert_eq!(place(&mut game, turns, column), 0);
    }
    let middle = game.board()[14];
    assert_eq!(place(&mut game, 1, 0), 2);
    assert_eq!(game.score(), 340);
    assert_eq!(game.board()[15][0], 4);
    assert_eq!(game.board()[15][1..], middle[1..]);
}

#[test]
fn fifth_row_speeds_up_gravity_for_the_next_cluster() {
    let mut game = Game::new(1);
    for (turns, column) in [
        (2, 2),
        (2, 5),
        (0, 7),
        (3, 0),
        (3, 7),
        (1, 4),
        (2, 7),
        (3, 2),
        (3, 1),
        (2, 5),
        (3, 0),
    ] {
        place(&mut game, turns, column);
    }
    assert_eq!((game.lines(), game.level()), (4, 1));
    assert_eq!(place(&mut game, 0, 3), 1);
    assert_eq!((game.lines(), game.level(), game.score()), (5, 2, 730));
    let start = game.active();
    for _ in 1..33 {
        game.tick(&[]);
    }
    assert_eq!(game.active(), start);
    game.tick(&[]);
    assert_eq!(game.active()[0].1, start[0].1 + 1);
    game.tick(&[Drop]);
    assert_eq!(game.score(), 730 + 10 * start.len() as u64);
}

#[test]
fn blocked_spawn_ends_play_without_overwriting_the_stack() {
    let mut game = Game::new(1);
    for _ in 0..6 {
        assert!(!game.tick(&[Drop]).game_over);
    }
    let end = game.tick(&[Drop, Left]);
    assert_eq!(
        end,
        Outcome {
            locked: true,
            cleared: 0,
            game_over: true
        }
    );
    assert!(game.is_over());
    assert_eq!(game.board()[2], [0, 0, 0, 4, 0, 4, 0, 0, 0]);
    assert!(game.active().is_empty() && game.landing().is_empty());
    let frozen = game.clone();
    assert_eq!(
        game.tick(&[Rotate, Drop]),
        Outcome {
            game_over: true,
            ..IDLE
        }
    );
    assert_eq!(game, frozen);
}

#[test]
fn replay_preserves_hidden_timers_and_supply_across_refills() {
    let mut live = Game::new(1);
    let mut replay = Game::new(1);
    live.tick(&[]);
    assert_ne!(live, replay);
    replay.tick(&[]);
    for turn in 0..10 {
        for _ in 0..(turn * 11) {
            assert_eq!(live.tick(&[]), replay.tick(&[]));
        }
        let slide = if turn % 2 == 0 { Left } else { Right };
        let commands = [SoftDrop, Rotate, slide, slide, slide, Drop];
        let preview = live.preview();
        assert_eq!(live.tick(&commands), replay.tick(&commands));
        assert_eq!(live, replay);
        let mut active = live.active();
        let left = active.iter().map(|&(x, _)| x).min().unwrap();
        for (x, _) in &mut active {
            *x -= left;
        }
        assert_eq!(preview, active);
    }
    assert!(!live.is_over());
}
#[test]
fn colors_follow_each_cluster_from_preview_to_lock() {
    for seed in 0..64 {
        let mut game = Game::new(seed);
        let preview = game.preview_cells().collect::<Vec<_>>();
        let projected = game.landing_cells().collect::<Vec<_>>();
        assert_eq!(projected, game.landing());
        let (_, _, kind) = game.active_cells().next().unwrap();
        game.tick(&[Command::Drop]);
        for (x, y) in projected {
            assert_eq!(
                game.board()[y.cast_unsigned() as usize][x.cast_unsigned() as usize],
                kind
            );
        }
        let left = game.active_cells().map(|(x, _, _)| x).min().unwrap();
        assert!(
            game.active_cells()
                .map(|(x, y, k)| (x - left, y, k))
                .eq(preview)
        );
    }
}
