use std::{io, sync::mpsc, thread, time::Duration};
use vonk_core::{
    ecs::World,
    multiplayer::{Client, Server},
    prefab::Registry,
    replication::{Authority, ReplicaWorld},
};

const SCHEMA: u64 = 17;

fn registry() -> Registry {
    let mut r = Registry::default();
    r.register::<String>("label").unwrap();
    r.register::<[i32; 3]>("position").unwrap();
    r.register::<Vec<u16>>("inventory").unwrap();
    r.register::<u64>("target").unwrap();
    r.register::<Vec<[i32; 3]>>("patrol").unwrap();
    r
}

fn motion(_: u64, p: [i32; 3], _: [i8; 3]) -> [i32; 3] {
    p
}

fn serve(mut server: Server, stop: &mpsc::Receiver<()>) -> io::Result<Vec<u8>> {
    let r = registry();
    let mut w = World::default();
    let mut authority = Authority::default();
    let drone = w.spawn().map_err(io::Error::other)?;
    let chest = w.spawn().map_err(io::Error::other)?;
    w.insert(drone, "drone".to_owned())
        .map_err(io::Error::other)?;
    w.insert(drone, [1, 2, 3]).map_err(io::Error::other)?;
    w.insert(drone, vec![[1, 2, 3], [7, 8, 9], [3, 2, 1]])
        .map_err(io::Error::other)?;
    w.insert(drone, vec![4u16, 8]).map_err(io::Error::other)?;
    w.insert(chest, "chest".to_owned())
        .map_err(io::Error::other)?;
    let drone_id = authority.track(&w, drone)?;
    let chest_id = authority.track(&w, chest)?;
    w.insert(drone, chest_id).map_err(io::Error::other)?;
    let mut changed = false;
    let mut tick = 0;
    let mut report_change = false;
    loop {
        let bytes = authority.encode_update(tick + 1, &w, &r, SCHEMA)?;
        if tick == 1 || report_change {
            println!(
                "tick {}: {} bytes (full {})",
                tick + 1,
                bytes.len(),
                authority.encode(&w, &r, SCHEMA)?.len()
            );
            report_change = false;
        }
        let mut activate = false;
        tick = server
            .tick_with_world(
                |_, p, input| {
                    activate |= input == [1, 0, 0];
                    p
                },
                &bytes,
            )?
            .tick;
        if activate && !changed {
            w.despawn(chest).map_err(io::Error::other)?;
            let beacon = w.spawn().map_err(io::Error::other)?;
            let id = authority.track(&w, beacon)?;
            assert_eq!(chest.parts().0, beacon.parts().0);
            assert_ne!(chest_id, id);
            w.insert(beacon, "beacon".to_owned())
                .map_err(io::Error::other)?;
            w.insert(beacon, vec![9u16, 12, 15])
                .map_err(io::Error::other)?;
            w.remove::<Vec<u16>>(drone).map_err(io::Error::other)?;
            w.insert(drone, [7, 8, 9]).map_err(io::Error::other)?;
            w.insert(drone, id).map_err(io::Error::other)?;
            println!(
                "authority: updated {drone_id}, despawned {chest_id}, spawned {id} in reused slot"
            );
            changed = true;
            report_change = true;
        }
        match stop.recv_timeout(Duration::from_millis(5)) {
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            _ => return authority.encode(&w, &r, SCHEMA),
        }
    }
}

fn until(
    client: &mut Client,
    mirror: &mut ReplicaWorld,
    r: &Registry,
    target: u64,
) -> io::Result<()> {
    for _ in 0..120 {
        client.receive_with_world(motion, |tick, bytes| {
            match mirror.apply(tick, bytes, r, SCHEMA) {
                Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(()),
                result => result,
            }
        })?;
        if client.snapshot().tick != mirror.tick() {
            continue;
        }
        assert_eq!(client.snapshot().tick, mirror.tick());
        if mirror.entity(target).is_some() {
            return Ok(());
        }
    }
    Err(io::ErrorKind::TimedOut.into())
}

pub fn main() -> io::Result<()> {
    let server = Server::bind(([127, 0, 0, 1], 0).into())?;
    let addr = server.local_addr()?;
    let (tx, rx) = mpsc::channel();
    let host = thread::spawn(move || serve(server, &rx));
    let r = registry();
    let mut a = Client::connect(addr)?;
    let mut b = Client::connect(addr)?;
    let mut first = ReplicaWorld::default();
    let mut second = ReplicaWorld::default();
    until(&mut a, &mut first, &r, 2)?;
    until(&mut b, &mut second, &r, 2)?;
    assert_ne!(a.id(), b.id());
    let player = b.id();
    for mirror in [&first, &second] {
        let drone = mirror.entity(1).unwrap();
        assert_eq!(mirror.world().get::<Vec<[i32; 3]>>(drone).unwrap().len(), 3);
        assert_eq!(mirror.world().get::<u64>(drone), Some(&2));
        assert_eq!(mirror.world().get::<Vec<u16>>(drone), Some(&vec![4, 8]));
    }
    println!("clients {} and {player}: drone 1 targets chest 2", a.id());
    b.disconnect();
    a.send([1, 0, 0], motion)?;
    until(&mut a, &mut first, &r, 3)?;
    assert!(second.entity(2).is_some() && second.entity(3).is_none());
    b.reconnect()?;
    until(&mut b, &mut second, &r, 3)?;
    assert_eq!(b.id(), player);
    drop(tx);
    let image = host
        .join()
        .map_err(|_| io::Error::other("server stopped"))??;
    let mut reference = ReplicaWorld::default();
    reference.apply(1, &image, &r, SCHEMA)?;
    for mirror in [&first, &second] {
        assert!(mirror.entity(2).is_none());
        let drone = mirror.entity(1).unwrap();
        assert_eq!(mirror.world().get::<[i32; 3]>(drone), Some(&[7, 8, 9]));
        assert!(mirror.world().get::<Vec<u16>>(drone).is_none());
        let target = *mirror.world().get::<u64>(drone).unwrap();
        assert_eq!(target, 3);
        assert_eq!(
            mirror
                .world()
                .get::<Vec<u16>>(mirror.entity(target).unwrap()),
            Some(&vec![9, 12, 15])
        );
        for id in [1, 3] {
            assert_eq!(
                r.inspect(mirror.world(), mirror.entity(id).unwrap())
                    .unwrap(),
                r.inspect(reference.world(), reference.entity(id).unwrap())
                    .unwrap()
            );
        }
    }
    println!(
        "client {player} resumed; both clients matched all server components for IDs 1 and 3; ID 2 absent"
    );
    Ok(())
}
