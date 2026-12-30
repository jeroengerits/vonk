use criterion::{BatchSize, Criterion};
use std::hint::black_box;
use vonk_session::multiplayer::{Client, Server};

fn bind() -> Server {
    Server::bind(([127, 0, 0, 1], 0).into()).unwrap()
}
fn motion(_: u64, p: [i32; 3], _: [i8; 3]) -> [i32; 3] {
    p
}

fn pair() -> (Server, Client) {
    let mut host = bind();
    let client = Client::connect(host.local_addr().unwrap()).unwrap();
    while host.tick(motion).unwrap().entities.is_empty() {}
    (host, client)
}

pub fn benches(c: &mut Criterion) {
    c.bench_function("Server/bind", |b| b.iter(bind));
    let mut host = bind();
    c.bench_function("Server/local_addr", |b| b.iter(|| host.local_addr()));
    c.bench_function("Server/tick", |b| b.iter(|| host.tick(motion)));
    let world_pair = || {
        let mut server = bind();
        let client = Client::connect(server.local_addr().unwrap()).unwrap();
        while server
            .tick_with_world(motion, &[1; 256])
            .unwrap()
            .entities
            .is_empty()
        {}
        (server, client)
    };
    c.bench_function("Server/tick_with_world", |b| {
        b.iter_batched_ref(
            world_pair,
            |(s, _)| s.tick_with_world(motion, &[2; 256]).unwrap(),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Client/receive_with_world", |b| {
        b.iter_batched_ref(
            world_pair,
            |(_, client)| {
                client
                    .receive_with_world(motion, |_, image| {
                        black_box(image);
                        Ok(())
                    })
                    .unwrap()
            },
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Client/connect", |b| {
        b.iter_batched_ref(
            || {
                let host = bind();
                let addr = host.local_addr().unwrap();
                (host, addr)
            },
            |(_, addr)| Client::connect(*addr),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Client/disconnect", |b| {
        b.iter_batched_ref(
            pair,
            |(_, client)| client.disconnect(),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Client/reconnect", |b| {
        b.iter_batched_ref(
            || {
                let (host, mut client) = pair();
                client.receive(motion).unwrap();
                client.disconnect();
                (host, client)
            },
            |(_, client)| client.reconnect(),
            BatchSize::PerIteration,
        )
    });
    let (mut host, mut client) = pair();
    client.receive(motion).unwrap();
    c.bench_function("Client/id", |b| b.iter(|| black_box(&client).id()));
    c.bench_function("Client/predicted", |b| {
        b.iter(|| black_box(&client).predicted())
    });
    c.bench_function("Client/snapshot", |b| {
        b.iter(|| black_box(&client).snapshot())
    });
    c.bench_function("Client/interpolate", |b| {
        b.iter(|| client.interpolate(client.id(), 0.5))
    });
    c.bench_function("Client/send", |b| {
        b.iter_batched_ref(
            || {
                let (host, mut client) = pair();
                client.receive(motion).unwrap();
                (host, client)
            },
            |(_, client)| client.send([1; 3], motion),
            BatchSize::PerIteration,
        )
    });
    c.bench_function("Client/receive", |b| {
        b.iter_custom(|n| {
            let mut elapsed = std::time::Duration::ZERO;
            for _ in 0..n {
                host.tick(motion).unwrap();
                let start = std::time::Instant::now();
                client.receive(motion).unwrap();
                elapsed += start.elapsed();
            }
            elapsed
        })
    });
}
