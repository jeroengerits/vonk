use vonk_core::{
    ecs::World,
    prefab::Registry,
    replication::{Authority, ReplicaWorld},
};

#[path = "../examples/replication.rs"]
mod demo;

#[test]
fn deltas_preserve_float_bits_and_reject_divergent_baselines() {
    let mut r = Registry::default();
    r.register::<[f64; 2]>("velocity").unwrap();
    r.register::<String>("label").unwrap();
    let mut w = World::default();
    let mut host = Authority::default();
    let a = w.spawn().unwrap();
    let id = host.track(&w, a).unwrap();
    w.insert(a, "ship".repeat(200)).unwrap();
    let mut other = ReplicaWorld::default();
    other
        .apply(1, &host.encode(&w, &r, 1).unwrap(), &r, 1)
        .unwrap();
    let mut m = ReplicaWorld::default();
    for (tick, x) in [
        (1, 0.0f64),
        (2, -0.0),
        (3, 0.12345678901234568),
        (4, 1.2345678901234567),
    ] {
        w.insert(a, [x, 1.0]).unwrap();
        let bytes = host.encode_update(tick, &w, &r, 1).unwrap();
        if tick == 2 {
            assert!(other.apply(2, &bytes, &r, 1).is_err());
            assert_eq!(other.tick(), 1);
        }
        m.apply(tick, &bytes, &r, 1).unwrap();
        assert_eq!(
            m.world().get::<[f64; 2]>(m.entity(id).unwrap()).unwrap()[0].to_bits(),
            x.to_bits()
        );
    }
}

#[test]
fn component_deltas_converge_after_loss_reordering_and_keyframe_recovery() {
    let mut r = Registry::default();
    r.register::<u32>("hp").unwrap();
    r.register::<String>("label").unwrap();
    r.register::<Option<u8>>("optional").unwrap();
    let mut w = World::default();
    let mut host = Authority::default();
    let a = w.spawn().unwrap();
    let label = "unchanged".repeat(200);
    w.insert(a, label.clone()).unwrap();
    w.insert(a, 10u32).unwrap();
    let id = host.track(&w, a).unwrap();
    let mut live = ReplicaWorld::default();
    let mut lost = ReplicaWorld::default();
    let full = host.encode_update(1, &w, &r, 7).unwrap();
    assert_eq!(full, host.encode(&w, &r, 7).unwrap());
    for m in [&mut live, &mut lost] {
        m.apply(1, &full, &r, 7).unwrap();
    }
    let old = lost.entity(id).unwrap();
    w.insert(a, 12u32).unwrap();
    w.insert(a, None::<u8>).unwrap();
    let delta = host.encode_update(2, &w, &r, 7).unwrap();
    assert!(delta.len() < full.len() / 4);
    assert!(!delta.windows(9).any(|s| s == b"unchanged"));
    for i in 0..delta.len() {
        assert!(live.apply(2, &delta[..i], &r, 7).is_err());
    }
    let mut bad = delta.clone();
    bad[36] ^= 1;
    assert!(live.apply(2, &bad, &r, 7).is_err());
    bad = delta.clone();
    *bad.last_mut().unwrap() ^= 1;
    assert!(live.apply(2, &bad, &r, 7).is_err());
    assert!(live.apply(3, &delta, &r, 7).is_err());
    assert!(live.apply(2, &delta, &r, 8).is_err());
    assert_eq!(live.tick(), 1);
    live.apply(2, &delta, &r, 7).unwrap();
    let local = live.entity(id).unwrap();
    assert_eq!(live.world().get::<Option<u8>>(local), Some(&None));
    assert_eq!(live.world().get::<u32>(local), Some(&12));
    assert!(live.apply(2, &delta, &r, 7).is_err());
    w.remove::<u32>(a).unwrap();
    let b = w.spawn().unwrap();
    let other = host.track(&w, b).unwrap();
    let third = host.encode_update(3, &w, &r, 7).unwrap();
    let mut invalid_removal = third.clone();
    let offset = 56 + u32::from_be_bytes(third[48..52].try_into().unwrap()) as usize;
    invalid_removal[offset..offset + 4].copy_from_slice(&u32::MAX.to_be_bytes());
    assert!(live.apply(3, &invalid_removal, &r, 7).is_err());
    assert_eq!(live.entity(id), Some(local));
    assert_eq!(live.world().get::<u32>(local), Some(&12));
    live.apply(3, &third, &r, 7).unwrap();
    assert!(live.entity(other).is_some());
    assert_eq!(live.world().get::<u32>(live.entity(id).unwrap()), None);
    assert_eq!(
        lost.apply(3, &third, &r, 7).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    assert_eq!(lost.entity(id), Some(old));
    assert_eq!(lost.world().get::<u32>(old), Some(&10));
    w.despawn(b).unwrap();
    let c = w.spawn().unwrap();
    let new = host.track(&w, c).unwrap();
    w.insert(c, 99u32).unwrap();
    let mut joined = ReplicaWorld::default();
    for tick in 4..=17 {
        let packet = host.encode_update(tick, &w, &r, 7).unwrap();
        live.apply(tick, &packet, &r, 7).unwrap();
        assert!(live.entity(other).is_none());
        assert!(live.entity(new).is_some());
        for m in [&mut lost, &mut joined] {
            let result = m.apply(tick, &packet, &r, 7);
            if tick < 17 {
                assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::WouldBlock);
            } else {
                result.unwrap();
            }
        }
    }
    for m in [&mut live, &mut lost, &mut joined] {
        assert_eq!(m.tick(), 17);
        assert!(m.apply(2, &delta, &r, 7).is_err());
        assert_eq!(m.world().get::<String>(m.entity(id).unwrap()), Some(&label));
        assert_eq!(
            m.world().get::<Option<u8>>(m.entity(id).unwrap()),
            Some(&None)
        );
        assert_eq!(m.world().get::<u32>(m.entity(id).unwrap()), None);
        assert!(m.entity(other).is_none());
        assert_eq!(m.world().get::<u32>(m.entity(new).unwrap()), Some(&99));
    }
    assert!(host.encode_update(17, &w, &r, 7).is_err());
    assert_eq!(
        host.encode_update(18, &w, &r, 8).unwrap(),
        host.encode(&w, &r, 8).unwrap()
    );
}

#[test]
fn failed_capture_can_retry_and_skipped_server_ticks_force_full_recovery() {
    let mut r = Registry::default();
    r.register::<String>("label").unwrap();
    let mut w = World::default();
    let mut host = Authority::default();
    let a = w.spawn().unwrap();
    host.track(&w, a).unwrap();
    w.insert(a, String::from("first")).unwrap();
    assert!(host.encode_update(0, &w, &r, 1).is_err());
    let full = host.encode_update(1, &w, &r, 1).unwrap();
    w.insert(a, "x".repeat(vonk_core::multiplayer::WORLD_LIMIT))
        .unwrap();
    assert!(host.encode_update(2, &w, &r, 1).is_err());
    w.insert(a, String::from("first")).unwrap();
    let retry = host.encode_update(2, &w, &r, 1).unwrap();
    assert_eq!(retry.len(), 40);
    assert_eq!(host.encode_update(4, &w, &r, 1).unwrap(), full);
}

#[test]
fn dedicated_server_and_two_clients_converge_after_reconnect() {
    demo::main().unwrap();
}

#[test]
fn full_images_replace_components_and_retire_reused_slots() {
    let mut r = Registry::default();
    r.register::<u32>("hp").unwrap();
    r.register::<String>("name").unwrap();
    let mut w = World::default();
    let mut host = Authority::default();
    let mut mirror = ReplicaWorld::default();
    let a = w.spawn().unwrap();
    w.insert(a, 10u32).unwrap();
    w.insert(a, 91u64).unwrap();
    let id = host.track(&w, a).unwrap();
    assert_eq!(id, host.track(&w, a).unwrap());
    let first = host.encode(&w, &r, 7).unwrap();
    assert_eq!(first, host.encode(&w, &r, 7).unwrap());
    mirror.apply(1, &first, &r, 7).unwrap();
    let local = mirror.entity(id).unwrap();
    assert_eq!(mirror.world().get::<u32>(local), Some(&10));
    assert_eq!(mirror.world().get::<u64>(local), None);
    w.remove::<u32>(a).unwrap();
    w.insert(a, String::from("gate")).unwrap();
    mirror
        .apply(3, &host.encode(&w, &r, 7).unwrap(), &r, 7)
        .unwrap();
    let local = mirror.entity(id).unwrap();
    assert_eq!(mirror.world().get::<u32>(local), None);
    assert_eq!(mirror.world().get::<String>(local).unwrap(), "gate");
    w.despawn(a).unwrap();
    assert!(host.track(&w, a).is_err());
    let b = w.spawn().unwrap();
    assert_eq!(a.parts().0, b.parts().0);
    let next = host.track(&w, b).unwrap();
    assert!(next > id);
    mirror
        .apply(4, &host.encode(&w, &r, 7).unwrap(), &r, 7)
        .unwrap();
    assert!(mirror.entity(id).is_none());
    assert!(mirror.entity(next).is_some());
    assert!(mirror.apply(5, &first, &r, 7).is_err());
}

#[test]
fn invalid_or_stale_image_cannot_partly_replace_live_entities() {
    let mut w = World::default();
    let mut r = Registry::default();
    r.register::<u32>("hp").unwrap();
    let mut host = Authority::default();
    let mut client = ReplicaWorld::default();
    let a = w.spawn().unwrap();
    let id = host.track(&w, a).unwrap();
    let b = w.spawn().unwrap();
    w.insert(b, 10u32).unwrap();
    host.track(&w, b).unwrap();
    let bytes = host.encode(&w, &r, 9).unwrap();
    client.apply(4, &bytes, &r, 9).unwrap();
    let local = client.entity(id).unwrap();
    for i in 0..bytes.len() {
        assert!(client.apply(5, &bytes[..i], &r, 9).is_err());
    }
    let mut trailing = bytes.clone();
    trailing.push(0);
    assert!(client.apply(5, &trailing, &r, 9).is_err());
    assert!(client.apply(5, &bytes, &Registry::default(), 9).is_err());
    assert!(client.apply(5, &bytes, &r, 10).is_err());
    assert!(client.apply(4, &bytes, &r, 9).is_err());
    let mut duplicate = bytes.clone();
    let second = 36 + u32::from_be_bytes(bytes[32..36].try_into().unwrap()) as usize;
    duplicate[second..second + 8].copy_from_slice(&id.to_be_bytes());
    assert!(client.apply(5, &duplicate, &r, 9).is_err());
    assert_eq!(client.tick(), 4);
    assert_eq!(client.entity(id), Some(local));
    assert!(client.world().contains(local));
    w.despawn(a).unwrap();
    w.despawn(b).unwrap();
    client
        .apply(6, &host.encode(&w, &r, 9).unwrap(), &r, 9)
        .unwrap();
    assert!(client.entity(id).is_none());
    assert!(client.apply(7, &bytes, &r, 9).is_err());
}
