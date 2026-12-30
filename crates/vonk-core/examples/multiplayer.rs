use std::{io, net::SocketAddr, sync::mpsc, thread, time::Duration};
use vonk_core::multiplayer::{Client, Server};

fn predict(_: u64, p: [i32; 3], input: [i8; 3]) -> [i32; 3] {
    std::array::from_fn(|i| p[i].saturating_add(i32::from(input[i])))
}

fn serve(mut server: Server, stop: &mpsc::Receiver<()>) -> io::Result<()> {
    loop {
        server.tick(|id, p, v| predict(id, p, v.map(|d| d.clamp(-2, 2))))?;
        match stop.recv_timeout(Duration::from_millis(16)) {
            Err(mpsc::RecvTimeoutError::Timeout) => (),
            _ => return Ok(()),
        }
    }
}

fn until(client: &mut Client, ready: impl Fn(&Client) -> bool) -> io::Result<()> {
    for _ in 0..120 {
        client.receive(predict)?;
        if ready(client) {
            return Ok(());
        }
    }
    Err(io::ErrorKind::TimedOut.into())
}
fn demo(addr: SocketAddr) -> io::Result<()> {
    let mut a = Client::connect(addr)?;
    let mut b = Client::connect(addr)?;
    until(&mut a, |c| c.snapshot().entities.len() == 2)?;
    until(&mut b, |c| c.snapshot().entities.len() == 2)?;
    let id = a.id();
    assert_ne!(id, b.id());
    println!("dedicated server {addr}: players {id} and {}", b.id());
    a.send([7, 0, 0], predict)?;
    a.send([1, 0, 0], predict)?;
    b.send([0, -2, 0], predict)?;
    assert_eq!(a.predicted(), [8, 0, 0]);
    until(&mut a, |c| {
        c.snapshot()
            .entities
            .iter()
            .any(|e| e.id == id && e.ack == 1)
    })?;
    assert_eq!(a.predicted(), [3, 0, 0]);
    until(&mut b, |c| {
        c.snapshot()
            .entities
            .iter()
            .any(|e| e.id == id && e.ack == 1)
    })?;
    let midpoint = b.interpolate(id, 0.5).unwrap();
    assert_eq!(midpoint, [1., 0., 0.]);
    println!(
        "prediction 8 -> {}; remote midpoint {midpoint:?}",
        a.predicted()[0]
    );
    a.disconnect();
    until(&mut b, |c| c.snapshot().entities.len() == 1)?;
    println!("disconnected {id}: {:?}", b.snapshot());
    a.reconnect()?;
    a.receive(predict)?;
    assert_eq!(a.id(), id);
    assert_eq!(a.predicted(), [3, 0, 0]);
    a.send([0, 0, 2], predict)?;
    let recovered = |c: &Client| {
        c.snapshot().entities.len() == 2
            && c.snapshot()
                .entities
                .iter()
                .all(|e| if e.id == id { e.ack == 3 } else { e.ack == 1 })
    };
    until(&mut a, recovered)?;
    until(&mut b, recovered)?;
    assert_eq!(a.snapshot().entities, b.snapshot().entities);
    assert_eq!(a.predicted(), [3, 0, 2]);
    assert_eq!(b.predicted(), [0, -2, 0]);
    println!("reconnected {id}: synchronized {:?}", a.snapshot());
    Ok(())
}
fn main() -> io::Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("server") => {
            let server = Server::bind(([127, 0, 0, 1], 37651).into())?;
            println!("dedicated server listening on {}", server.local_addr()?);
            let (_tx, rx) = mpsc::channel();
            return serve(server, &rx);
        }
        Some("clients") => return demo(([127, 0, 0, 1], 37651).into()),
        Some(_) => return Err(io::Error::other("expected server, clients or no arguments")),
        None => (),
    }
    let server = Server::bind(([127, 0, 0, 1], 0).into())?;
    let addr = server.local_addr()?;
    let (tx, rx) = mpsc::channel();
    let host = thread::spawn(move || serve(server, &rx));
    let result = demo(addr);
    drop(tx);
    host.join()
        .map_err(|_| io::Error::other("server panicked"))??;
    result
}
