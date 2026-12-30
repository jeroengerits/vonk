use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::mpsc,
    thread,
    time::Duration,
};
use vonk_session::multiplayer::{Client, Server};

fn server() -> Server {
    Server::bind("127.0.0.1:0".parse().unwrap()).unwrap()
}
fn motion(_: u64, mut p: [i32; 3], v: [i8; 3]) -> [i32; 3] {
    for (x, d) in p.iter_mut().zip(v) {
        *x += i32::from(d);
    }
    p
}
fn run(test: impl FnOnce(SocketAddr)) {
    let mut host = server();
    let addr = host.local_addr().unwrap();
    let (tx, rx) = mpsc::channel::<()>();
    thread::scope(|s| {
        s.spawn(move || {
            while let Err(mpsc::RecvTimeoutError::Timeout) =
                rx.recv_timeout(Duration::from_millis(2))
            {
                host.tick(|id, p, v| motion(id, p, v.map(|d| d.clamp(-2, 2))))
                    .unwrap();
            }
        });
        let _shutdown = tx;
        test(addr);
    });
}
fn until(c: &mut Client, ready: impl Fn(&Client) -> bool) {
    for _ in 0..100 {
        c.receive(motion).unwrap();
        if ready(c) {
            return;
        }
    }
    panic!("last snapshot: {:?}", c.snapshot());
}
fn pair(addr: SocketAddr) -> (Client, Client) {
    let mut a = Client::connect(addr).unwrap();
    let mut b = Client::connect(addr).unwrap();
    until(&mut a, |c| c.snapshot().entities.len() == 2);
    until(&mut b, |c| c.snapshot().entities.len() == 2);
    (a, b)
}

#[test]
fn world_frames_are_bounded_and_rejected_before_roster_commit() {
    let mut host = server();
    let mut client = Client::connect(host.local_addr().unwrap()).unwrap();
    assert!(host.tick_with_world(motion, &vec![0; 1_048_577]).is_err());
    while host
        .tick_with_world(motion, b"first")
        .unwrap()
        .entities
        .is_empty()
    {}
    client
        .receive_with_world(motion, |tick, bytes| {
            assert_eq!(bytes, b"first");
            assert!(tick > 0);
            Ok(())
        })
        .unwrap();
    let previous = client.snapshot().clone();
    host.tick_with_world(motion, b"invalid").unwrap();
    assert!(
        client
            .receive_with_world(motion, |_, _| Err(std::io::ErrorKind::InvalidData.into()))
            .is_err()
    );
    assert_eq!(client.snapshot(), &previous);
}
fn ack(c: &Client, id: u64, seq: u64) -> bool {
    c.snapshot()
        .entities
        .iter()
        .any(|e| e.id == id && e.ack == seq)
}

#[test]
fn correction_replays_unconfirmed_commands_and_interpolates_remote_entities() {
    run(|addr| {
        let (mut a, mut b) = pair(addr);
        assert_ne!(a.id(), b.id());
        a.send([7, 0, 0], motion).unwrap();
        a.send([1, 0, 0], motion).unwrap();
        assert_eq!(a.predicted(), [8, 0, 0]);
        until(&mut a, |c| ack(c, c.id(), 1));
        until(&mut b, |c| ack(c, a.id(), 1));
        assert_eq!(a.predicted(), [3, 0, 0]);
        assert_eq!(b.interpolate(a.id(), 0.5), Some([1., 0., 0.]));
        assert_eq!(b.interpolate(a.id(), 1.1), None);
        until(&mut a, |c| ack(c, c.id(), 2));
        until(&mut b, |c| ack(c, a.id(), 2));
        assert_eq!(a.predicted(), [3, 0, 0]);
        assert_eq!(a.snapshot(), b.snapshot());
    });
}

#[test]
fn lost_ack_and_pending_tail_recover_once_after_reconnect() {
    run(|addr| {
        let (mut a, mut b) = pair(addr);
        let id = a.id();
        a.send([2, 0, 0], motion).unwrap();
        until(&mut b, |c| ack(c, id, 1));
        a.disconnect();
        until(&mut b, |c| c.snapshot().entities.len() == 1);
        assert_eq!(b.interpolate(id, 1.), None);
        a.reconnect().unwrap();
        a.receive(motion).unwrap();
        assert_eq!(a.id(), id);
        assert_eq!(a.predicted(), [2, 0, 0]);
        a.send([1, 0, 0], motion).unwrap();
        a.disconnect();
        a.reconnect().unwrap();
        until(&mut a, |c| ack(c, id, 2));
        until(&mut b, |c| ack(c, id, 2));
        assert_eq!(a.predicted(), [3, 0, 0]);
        assert_eq!(a.snapshot().entities, b.snapshot().entities);
    });
}

#[test]
fn partial_handshake_and_invalid_version_do_not_block_other_clients() {
    run(|addr| {
        let mut slow = TcpStream::connect(addr).unwrap();
        slow.write_all(b"V").unwrap();
        let mut bad = TcpStream::connect(addr).unwrap();
        bad.write_all(&[0; 32]).unwrap();
        let mut a = Client::connect(addr).unwrap();
        a.receive(motion).unwrap();
        assert_eq!(a.snapshot().entities.len(), 1);
    });
}

#[test]
fn pending_window_is_bounded_even_if_the_network_writer_keeps_up() {
    run(|addr| {
        let mut a = Client::connect(addr).unwrap();
        assert!(a.send([1; 3], motion).is_err());
        a.receive(motion).unwrap();
        for _ in 0..64 {
            a.send([1; 3], motion).unwrap();
        }
        assert_eq!(
            a.send([1; 3], motion).unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
        assert_eq!(a.predicted(), [64; 3]);
        until(&mut a, |c| ack(c, c.id(), 64));
        assert_eq!(a.predicted(), [64; 3]);
    });
}

#[test]
fn expired_reservation_cannot_claim_a_fresh_entity() {
    let mut host = server();
    let mut client = Client::connect(host.local_addr().unwrap()).unwrap();
    let mut joined = false;
    for _ in 0..1000 {
        if !host.tick(motion).unwrap().entities.is_empty() {
            joined = true;
            break;
        }
        thread::yield_now();
    }
    assert!(joined);
    client.receive(motion).unwrap();
    let original = client.id();
    client.disconnect();
    let mut absent = 0;
    for _ in 0..2000 {
        if host.tick(motion).unwrap().entities.is_empty() {
            absent += 1;
            if absent > 600 {
                break;
            }
        }
    }
    assert!(absent > 600);
    client.reconnect().unwrap();
    let mut replacement = Client::connect(host.local_addr().unwrap()).unwrap();
    for _ in 0..1000 {
        let frame = host.tick(motion).unwrap();
        assert!(frame.entities.iter().all(|e| e.id != original));
        if !frame.entities.is_empty() {
            break;
        }
        thread::yield_now();
    }
    replacement.receive(motion).unwrap();
    assert_ne!(replacement.id(), original);
    assert_eq!(replacement.snapshot().entities.len(), 1);
    assert_eq!(
        client.receive(motion).unwrap_err().kind(),
        std::io::ErrorKind::UnexpectedEof
    );
}

#[test]
fn resume_resends_only_missing_commands_and_rejects_stale_frames() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut c = Client::connect(listener.local_addr().unwrap()).unwrap();
    let accept = || {
        let (mut socket, _) = listener.accept().unwrap();
        socket
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut hello = [0; 28];
        socket.read_exact(&mut hello).unwrap();
        assert_eq!(&hello[..4], b"VNK1");
        socket
    };
    let frame = |tick: u64, ack: u64, x: i32| {
        let mut bytes = b"VNK1".to_vec();
        bytes.extend(tick.to_be_bytes());
        bytes.extend(5u64.to_be_bytes());
        bytes.extend(1u32.to_be_bytes());
        bytes.extend(5u64.to_be_bytes());
        bytes.extend(ack.to_be_bytes());
        bytes.extend(x.to_be_bytes());
        bytes.extend([0; 8]);
        bytes
    };
    let mut first = accept();
    first.write_all(&frame(1, 0, 0)).unwrap();
    c.receive(motion).unwrap();
    c.send([7, 0, 0], motion).unwrap();
    c.send([-1, 0, 0], motion).unwrap();
    let mut inputs = [0; 32];
    first.read_exact(&mut inputs).unwrap();
    drop(first);
    assert!(c.receive(motion).is_err());
    c.reconnect().unwrap();
    let mut second = accept();
    second.write_all(&frame(6, 1, 2)).unwrap();
    c.receive(motion).unwrap();
    assert_eq!(c.predicted(), [1, 0, 0]);
    let mut retry = [0; 16];
    second.read_exact(&mut retry).unwrap();
    assert_eq!(retry, inputs[16..]);
    second.write_all(&frame(6, 2, 99)).unwrap();
    assert!(c.receive(motion).is_err());
    assert_eq!(c.snapshot().entities[0].position, [2, 0, 0]);
    assert_eq!(c.predicted(), [1, 0, 0]);
}
