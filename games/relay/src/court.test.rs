include!("court.rs");

#[test]
fn paddle_edge_redirects_and_accelerates_only_once() {
    let mut game = Court {
        wait: 0,
        ball: [61 * U, 229 * U],
        velocity: [-4 * U, 0],
        ..Court::default()
    };
    assert_eq!(game.tick([0, 0]), Hit::Paddle);
    assert!(game.velocity[0] > 4 * U && game.velocity[1] < 0);
    assert_eq!(game.tick([0, 0]), Hit::None);
}

#[test]
fn miss_scores_once_and_resets_serve() {
    let mut game = Court {
        wait: 0,
        ball: [61 * U, 100 * U],
        velocity: [-4 * U, 0],
        ..Court::default()
    };
    for _ in 0..30 {
        game.tick([0, 0]);
    }
    assert_eq!(game.score, [0, 1]);
    assert!(game.wait > 0);
}

#[test]
fn replay_restores_every_simulation_field() {
    let mut game = Court::default();
    let mut tape = Tape::new(1, 5);
    for i in 0..1300 {
        if game.score.contains(&tape.goal) {
            break;
        }
        let input = [if i % 90 < 45 { 1 } else { -1 }, game.cpu(1)];
        tape.push(input);
        game.tick(input);
    }
    let saved = Tape::decode(&tape.bytes()).unwrap();
    assert_eq!(saved.restore(), game);
    assert!(Tape::decode(b"bad").is_none());
}
