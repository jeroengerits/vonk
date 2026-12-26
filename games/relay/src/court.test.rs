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
fn legacy_commands_keep_their_axis_order_and_header() {
    let bytes = b"NR01\x03\x05\x00\x02\x04\x06\x08";
    let mut tape = Tape::decode(bytes).unwrap();
    for pair in [[-1, -1], [1, -1], [0, 0], [-1, 1], [1, 1]] {
        assert_eq!(tape.frames.step().map(Tape::movement), Some(pair));
    }
    assert_eq!(tape.frames.step(), None);
    assert_eq!(tape.bytes(), bytes);
    for invalid in [
        b"NR01\x03\x05".as_slice(),
        b"NR01\x03\x05\x09",
        b"NR01\x04\x05\x00",
        b"NR01\x03\x04\x00",
    ] {
        assert!(Tape::decode(invalid).is_none());
    }
}

#[test]
fn rejects_commands_after_match_point() {
    let mut court = Court::default();
    let mut tape = Tape::new(0, 3);
    for _ in 0..10000 {
        tape.push([-1, 1]);
        court.tick([-1, 1]);
        if court.score.contains(&3) {
            assert!(Tape::decode(&tape.bytes()).is_some());
            tape.push([0, 0]);
            assert!(Tape::decode(&tape.bytes()).is_none());
            return;
        }
    }
    panic!("expected a winner");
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
