use vonk_core::{config, event, id, serialization, time};

#[cfg(all(feature = "collection", feature = "string"))]
#[test]
fn utilities_are_available_through_the_engine() {
    use vonk_core::{collection::prelude::*, string::to_snake_case};
    let counts = ["Level One", "level one"]
        .into_iter()
        .count_by(|s| to_snake_case(s));
    assert_eq!(counts["level_one"], 2);
}

#[test]
fn game_imports_work_through_the_engine() {
    fn schema<S: config::Settings>() {}
    schema::<session::Rules>();
    let mut ids = id::IdGenerator::<()>::default();
    let mut clock = time::Clock::default();
    let step = event::Step::new(clock.advance(120).unwrap(), 30);
    let mut out = serialization::Encoder::new(16);
    out.u64(ids.issue().unwrap().get()).unwrap();
    out.u64(step.tick).unwrap();
    assert_eq!(
        out.finish(),
        [1, 0, 0, 0, 0, 0, 0, 0, 120, 0, 0, 0, 0, 0, 0, 0]
    );
}

#[path = "../examples/replay/session.rs"]
mod session;

use session::{Recording, State, play, restore};

#[test]
fn replay_and_snapshot_suffix_match_live_at_every_boundary() {
    let game = Recording::demo();
    let live = play(&game, None, 4, true).unwrap();
    assert_eq!(live.state.remaining, 0);
    assert_eq!(live.state.depletions, 1);
    assert_eq!(live.state.alarms, 1);
    assert_eq!(live.effects, 3);
    assert_eq!(
        live.trace.iter().map(|t| t.step.tick).collect::<Vec<_>>(),
        [120, 121, 121, 123]
    );
    let first = play(&game, None, 1, true).unwrap();
    assert_eq!(first.state.remaining, 18);
    let snapshot = game.snapshot(&first.state).unwrap();
    let bytes = game.encode().unwrap();
    let saved = Recording::decode(&bytes).unwrap();
    assert_eq!(saved.encode().unwrap(), bytes);
    for target in 1..=4 {
        let full = play(&saved, None, target, false).unwrap();
        let suffix = play(&saved, Some(&snapshot), target, false).unwrap();
        assert_eq!(full.state, suffix.state);
        assert_eq!(full.trace[1..], suffix.trace);
        assert_eq!(full.effects + suffix.effects, 0);
        if target == 4 {
            assert_eq!(live.state, full.state);
            assert_eq!(live.trace, full.trace);
        }
    }
}

#[test]
fn bad_checksums_prefixes_and_targets_preserve_the_active_world() {
    let mut game = Recording::demo();
    let mut active = play(&game, None, 1, true).unwrap().state;
    let original = active.clone();
    let snap = game.snapshot(&active).unwrap();
    let mut bytes = game.encode().unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 1;
    assert!(restore(&mut active, &bytes, &snap, 4).is_err());
    bytes[last] ^= 1;
    assert!(restore(&mut active, &bytes, &snap, 0).is_err());
    assert!(restore(&mut active, &bytes, &snap, 5).is_err());
    for i in 0..snap.len() {
        let mut bad = snap.clone();
        bad[i] ^= 1;
        assert!(restore(&mut active, &bytes, &bad, 4).is_err());
    }
    game.costs[0] = Some(10);
    assert!(restore(&mut active, &game.encode().unwrap(), &snap, 4).is_err());
    assert_eq!(active, original);
    restore(&mut active, &bytes, &snap, 4).unwrap();
    assert_eq!(active.remaining, 0);
}

#[test]
fn corrected_prediction_discards_speculative_depletion() {
    let mut game = Recording::demo();
    let first = play(&game, None, 1, true).unwrap();
    let snap = game.snapshot(&first.state).unwrap();
    let prediction = play(&game, Some(&snap), 2, false).unwrap();
    assert_eq!((prediction.state.remaining, prediction.effects), (0, 0));
    game.costs[1] = Some(5);
    game.costs.truncate(2);
    let corrected = play(&game, Some(&snap), 2, true).unwrap();
    assert_eq!(
        (
            corrected.state.remaining,
            corrected.state.depletions,
            corrected.effects
        ),
        (13, 0, 1)
    );
    let confirmed = game.snapshot(&corrected.state).unwrap();
    assert_eq!(play(&game, Some(&confirmed), 2, true).unwrap().effects, 0);
    let saved = Recording::decode(&game.encode().unwrap()).unwrap();
    assert_eq!(saved.costs, [Some(12), Some(5)]);
}

#[test]
fn offline_playback_drains_backlog_and_rejects_clock_overflow() {
    let game = Recording::demo();
    assert_eq!(game.ticks(&[205]).unwrap(), game.ticks(&[10; 20]).unwrap());
    assert!(game.ticks(&[1, u64::MAX]).is_err());
    assert!(game.ticks(&[2560]).is_err());
}

#[test]
fn empty_replay_and_render_cadence_preserve_tick_order() {
    let mut game = Recording::demo();
    assert_eq!(
        game.ticks(&[10, 10, 10, 10]).unwrap(),
        game.ticks(&[7, 33]).unwrap()
    );
    assert_eq!(game.ticks(&[7, 33]).unwrap(), [120, 121, 122, 123]);
    game.costs.clear();
    let saved = Recording::decode(&game.encode().unwrap()).unwrap();
    assert_eq!(
        play(&saved, None, 0, false).unwrap().state,
        State::initial(&saved)
    );
}

#[test]
fn snapshots_carry_the_event_prefix_and_validate_the_last_tick() {
    let game = Recording::demo();
    let mut checksum = game.header().prefix();
    for (offset, batch) in game.batches().enumerate() {
        let bytes = batch.encode();
        let prior = vonk_core::checksum::crc32c(checksum, &(bytes.len() as u64).to_le_bytes());
        checksum = batch.prefix(checksum);
        assert_eq!(checksum, vonk_core::checksum::crc32c(prior, &bytes));
        let state = play(&game, None, offset + 1, true).unwrap().state;
        let snapshot = game.snapshot(&state).unwrap();
        let mut data = serialization::decode(&snapshot, *b"LIFE", 1024)
            .unwrap()
            .payload
            .to_vec();
        assert_eq!(data[17..21], checksum.to_le_bytes());
        assert_eq!(
            play(&game, Some(&snapshot), offset + 1, false)
                .unwrap()
                .state,
            state
        );
        data[9] ^= 1;
        let wrong = serialization::encode(*b"LIFE", 1, &data, 1024).unwrap();
        assert!(play(&game, Some(&wrong), offset + 1, false).is_err());
    }
}

#[test]
fn invalid_final_tick_and_future_rules_are_atomic() {
    let mut game = Recording::demo();
    let mut active = play(&game, None, 1, true).unwrap().state;
    let original = active.clone();
    let snap = game.snapshot(&active).unwrap();
    game.costs = vec![Some(12), Some(5), None, Some(0)];
    let bytes = game.encode().unwrap();
    assert!(restore(&mut active, &bytes, &snap, 4).is_err());
    let mut data = serialization::decode(&bytes, *b"HITS", 1024)
        .unwrap()
        .payload
        .to_vec();
    data[20] = 2;
    assert!(Recording::decode(&serialization::encode(*b"HITS", 1, &data, 1024).unwrap()).is_err());
    assert!(Recording::decode(&serialization::encode(*b"HITS", 2, &data, 1024).unwrap()).is_err());
    assert_eq!(active, original);
    assert!(game.snapshot(&State::initial(&game)).is_err());
}

#[test]
fn v1_fixture_survives_an_event_store_round_trip() -> Result<(), Box<dyn std::error::Error>> {
    use vonk_core::recording::{
        replay::{ReplayReader, ReplayStore},
        snapshot::{Snapshot, SnapshotReader, SnapshotStore},
        store::InMemoryEventStore,
        stream::{Limits, Revision, StreamAppender, StreamId},
    };
    let game = Recording::demo();
    let replay = game.encode()?;
    let s1 = game.snapshot(&play(&game, None, 1, true)?.state)?;
    let hex = |data: &[u8]| data.iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(
        hex(&s1),
        "4c4946450100010028000000010000000000000001780000000000000052fbb28f12000001000000000000007b00000000000000f820187e"
    );
    assert_eq!(
        hex(&replay),
        concat!(
            "4849545301000100d700000001000000000000003500000001000000000000000100000000e1f50501000000000000000000000008000000000000000a0000000000000001000000000000001e04",
            "2700000078000000000000000100000000000000000001000000000000000100000001000000000000000c",
            "27000000790000000000000001000000000000000000010000000000000001000000010000000000000019",
            "270000007a0000000000000001000000000000000000010000000000000001000000010000000000000000",
            "100000007b0000000000000000000000000000008d61f305"
        )
    );
    let id = StreamId(1);
    let limits = Limits::default();
    let mut store = InMemoryEventStore::new(limits);
    store.create_stream(id, game.header())?;
    for (i, batch) in game.batches().enumerate() {
        store.append(id, Revision(i as u64), batch)?;
    }
    let checkpoint = Snapshot::capture(&store, id, Revision(1), 1, s1)?;
    assert_eq!(checkpoint.prefix, 0x8fb2_fb52);
    store.save_snapshot(Snapshot::decode(&checkpoint.encode(), &limits)?)?;
    let saved = store.load_snapshot(id, Revision(1))?;
    store.save_replay(7, id, Revision(4))?;
    let frozen = store.load_replay(7)?;
    let page = frozen.read_range(&store, saved.revision, frozen.target)?;
    assert!(page.next.is_none());
    assert_eq!(page.batches, game.batches().skip(1).collect::<Vec<_>>());
    assert_eq!(frozen.header, game.header());
    let mut image = Vec::new();
    let mut archive = Vec::new();
    vonk_core::recording::snapshot::portable::save_snapshot_to(&store, &saved, &mut image)?;
    vonk_core::recording::replay::portable::save_replay_to(
        &store,
        &frozen,
        Some(&saved),
        &mut archive,
    )?;
    drop(store);

    let checkpoint =
        vonk_core::recording::snapshot::portable::load_snapshot_from(&image[..], limits, |h| {
            *h == saved.branch()
        })?;
    let loaded =
        vonk_core::recording::replay::portable::load_replay_from(&archive[..], limits, |h| {
            *h == game.header() || *h == checkpoint.branch()
        })?;
    assert_eq!(loaded.embedded_snapshot(), Some(&checkpoint));
    assert_eq!(loaded.descriptor(), &frozen);
    assert_eq!(
        frozen
            .read_range(&loaded, checkpoint.revision, frozen.target)?
            .batches,
        page.batches
    );
    let mut active = State::initial(&game);
    restore(&mut active, &replay, &checkpoint.state, 4)?;
    assert_eq!(active, play(&game, None, 4, true)?.state);
    Ok(())
}

#[test]
fn valid_crc_cannot_attach_inconsistent_game_state() {
    let game = Recording::demo();
    let mut state = play(&game, None, 1, true).unwrap().state;
    let s1 = game.snapshot(&state).unwrap();
    let data = serialization::decode(&s1, *b"LIFE", 1024).unwrap().payload;
    for index in [21, 22, 23, 24, 32] {
        let mut edited = data.to_vec();
        edited[index] += 1;
        let wrong = serialization::encode(*b"LIFE", 1, &edited, 1024).unwrap();
        assert!(
            play(&game, Some(&wrong), 4, false).is_err(),
            "accepted payload byte {index}"
        );
    }
    state.remaining = 19;
    assert!(game.snapshot(&state).is_err());
}
