//! Authoritative TCP movement sessions for trusted networks.
//!
//! Drive [`Server::tick`] at a fixed rate independently of the clients.
//! Inputs and positions use game-defined integer units. Use the same pure
//! movement rule on both ends, adding privileged collision checks on the host.
//! Traffic, including resume credentials, is plaintext. Bind to loopback
//! or use a secure tunnel. This protocol carries no account identity.
use std::{
    collections::{BTreeMap, VecDeque},
    io::{self, ErrorKind, Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    time::Duration,
};

const LIMIT: usize = 32;
const WINDOW: usize = 64;
const MAGIC: &[u8; 4] = b"VNK1";
const WORLD_MAGIC: &[u8; 4] = b"VNW1";
/// Maximum world payload per snapshot, excluding roster and framing.
pub const WORLD_LIMIT: usize = 1024 * 1024;
const INPUT: usize = 16;
const HELLO: usize = 28;
const HEADER: usize = 24;
const RECORD: usize = 28;
const TIMEOUT: Duration = Duration::from_secs(3);

fn invalid() -> io::Error {
    io::Error::new(ErrorKind::InvalidData, "invalid multiplayer frame")
}
fn number(bytes: &[u8]) -> u64 {
    let mut word = [0; 8];
    word.copy_from_slice(&bytes[..8]);
    u64::from_be_bytes(word)
}

/// One connected player, ordered by server-assigned identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Replica {
    /// Stable through a successful resume.
    pub id: u64,
    /// Authoritative position in simulation units.
    pub position: [i32; 3],
    /// Last input sequence consumed by the server.
    pub ack: u64,
}

/// Complete connected roster after a server tick.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Snapshot {
    /// Monotonically increasing simulation tick.
    pub tick: u64,
    /// Up to 32 live entities, sorted by ID.
    pub entities: Vec<Replica>,
}
impl Snapshot {
    fn find(&self, id: u64) -> Option<&Replica> {
        self.entities.iter().find(|r| r.id == id)
    }
    fn encode(&self, id: u64, world: Option<&[u8]>) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(HEADER + RECORD * self.entities.len());
        bytes.extend(if world.is_some() { WORLD_MAGIC } else { MAGIC });
        bytes.extend(self.tick.to_be_bytes());
        bytes.extend(id.to_be_bytes());
        bytes.extend((self.entities.len() as u32).to_be_bytes());
        for r in &self.entities {
            bytes.extend(r.id.to_be_bytes());
            bytes.extend(r.ack.to_be_bytes());
            for x in r.position {
                bytes.extend(x.to_be_bytes());
            }
        }
        if let Some(payload) = world {
            bytes.extend((payload.len() as u32).to_be_bytes());
            bytes.extend_from_slice(payload);
        }
        bytes
    }
    fn read(stream: &mut TcpStream, magic: &[u8; 4]) -> io::Result<(u64, Self)> {
        let mut header = [0; HEADER];
        stream.read_exact(&mut header)?;
        let tick = number(&header[4..]);
        let id = number(&header[12..]);
        let count = u32::from_be_bytes([header[20], header[21], header[22], header[23]]) as usize;
        if &header[..4] != magic || tick == 0 || !(1..=LIMIT).contains(&count) {
            return Err(invalid());
        }
        let mut entities = Vec::with_capacity(count);
        let mut last = 0;
        for _ in 0..count {
            let mut row = [0; RECORD];
            stream.read_exact(&mut row)?;
            let entity = number(&row);
            if entity <= last {
                return Err(invalid());
            }
            last = entity;
            let position = std::array::from_fn(|i| {
                let j = 16 + i * 4;
                i32::from_be_bytes([row[j], row[j + 1], row[j + 2], row[j + 3]])
            });
            entities.push(Replica {
                id: entity,
                ack: number(&row[8..]),
                position,
            });
        }
        Ok((id, Self { tick, entities }))
    }
}

struct Peer {
    stream: TcpStream,
    id: u64,
    input: [u8; HELLO],
    used: usize,
    output: Vec<u8>,
    sent: usize,
    stalled: u64,
}
impl Peer {
    fn poll(&mut self) -> io::Result<bool> {
        let size = if self.id == 0 { HELLO } else { INPUT };
        while self.used < size {
            match self.stream.read(&mut self.input[self.used..size]) {
                Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
                Ok(n) => self.used += n,
                Err(e) if e.kind() == ErrorKind::WouldBlock => return Ok(false),
                Err(e) => return Err(e),
            }
        }
        self.used = 0;
        if &self.input[..4] != MAGIC {
            return Err(invalid());
        }
        Ok(true)
    }
    fn publish(&mut self, snapshot: &Snapshot, world: Option<&[u8]>) -> bool {
        if self.sent == self.output.len() {
            self.output = snapshot.encode(self.id, world);
            self.sent = 0;
        }
        match self.stream.write(&self.output[self.sent..]) {
            Ok(0) => false,
            Ok(n) => {
                self.sent += n;
                self.stalled = 0;
                true
            }
            Err(e) if e.kind() == ErrorKind::WouldBlock => {
                self.stalled += 1;
                self.stalled <= 120
            }
            Err(_) => false,
        }
    }
}
struct Player {
    token: [u8; 16],
    state: Replica,
    last: u64,
}
/// A nonblocking authoritative host for up to 32 active or reserved players.
pub struct Server {
    listener: TcpListener,
    peers: Vec<Peer>,
    players: BTreeMap<u64, Player>,
    tick: u64,
    next: u64,
}
impl Server {
    /// Listens on `addr`; port zero requests a free port.
    ///
    /// # Errors
    /// Returns socket binding or configuration failures.
    pub fn bind(addr: SocketAddr) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        listener.set_nonblocking(true)?;
        Ok(Self {
            listener,
            peers: Vec::new(),
            players: BTreeMap::new(),
            tick: 0,
            next: 1,
        })
    }
    /// Returns the bound endpoint.
    ///
    /// # Errors
    /// Propagates socket address lookup errors.
    pub fn local_addr(&self) -> io::Result<SocketAddr> {
        self.listener.local_addr()
    }

    fn join(&mut self, index: usize) -> bool {
        let packet = self.peers[index].input;
        let mut token = [0; 16];
        token.copy_from_slice(&packet[4..20]);
        let requested = number(&packet[20..]);
        if token == [0; 16] {
            return false;
        }
        let id = if let Some((&id, _)) = self.players.iter().find(|(_, p)| p.token == token) {
            if requested != 0 && requested != id {
                return false;
            }
            id
        } else {
            if requested != 0 || self.players.len() >= LIMIT || self.next == u64::MAX {
                return false;
            }
            let id = self.next;
            self.next += 1;
            self.players.insert(
                id,
                Player {
                    token,
                    state: Replica {
                        id,
                        position: [0; 3],
                        ack: 0,
                    },
                    last: self.tick,
                },
            );
            id
        };
        for peer in &mut self.peers {
            if peer.id == id {
                peer.id = u64::MAX;
            }
        }
        self.peers[index].id = id;
        self.peers[index].stalled = 0;
        true
    }

    /// Accepts peers, consumes at most one input per player and publishes a full snapshot.
    ///
    /// Calls `apply(id, position, input)` in ascending ID order for new inputs.
    /// Validate movement and game rules here. Idle positions persist. Disconnected
    /// players disappear from replication and retain their state for 600 ticks.
    /// Malformed peers are dropped independently. Slow peers may skip snapshots.
    ///
    /// # Errors
    /// Returns listener errors or tick exhaustion before applying commands.
    pub fn tick(
        &mut self,
        apply: impl FnMut(u64, [i32; 3], [i8; 3]) -> [i32; 3],
    ) -> io::Result<Snapshot> {
        self.advance(apply, None)
    }

    /// Publishes a complete application image alongside the authoritative roster.
    ///
    /// Use this mode for every tick with [`Client::receive_with_world`]. Capture
    /// the world before calling; `apply` updates player movement independently.
    /// Slow peers finish the current frame before receiving a newer snapshot.
    ///
    /// # Errors
    /// Rejects payloads over [`WORLD_LIMIT`] before advancing, and propagates
    /// the transport errors of [`Self::tick`].
    pub fn tick_with_world(
        &mut self,
        apply: impl FnMut(u64, [i32; 3], [i8; 3]) -> [i32; 3],
        world: &[u8],
    ) -> io::Result<Snapshot> {
        if world.len() > WORLD_LIMIT {
            return Err(invalid());
        }
        self.advance(apply, Some(world))
    }

    fn advance(
        &mut self,
        mut apply: impl FnMut(u64, [i32; 3], [i8; 3]) -> [i32; 3],
        world: Option<&[u8]>,
    ) -> io::Result<Snapshot> {
        while self.peers.len() < 2 * LIMIT {
            let stream = match self.listener.accept() {
                Ok((s, _)) => s,
                Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                Err(e) => return Err(e),
            };
            stream.set_nonblocking(true)?;
            stream.set_nodelay(true)?;
            self.peers.push(Peer {
                stream,
                id: 0,
                input: [0; HELLO],
                used: 0,
                output: vec![],
                sent: 0,
                stalled: 0,
            });
        }
        self.tick = self.tick.checked_add(1).ok_or_else(invalid)?;
        self.players.retain(|_, p| self.tick - p.last <= 600);
        let mut commands = BTreeMap::new();
        for i in 0..self.peers.len() {
            let peer = &mut self.peers[i];
            if peer.id == u64::MAX {
                continue;
            }
            match peer.poll() {
                Err(_) => peer.id = u64::MAX,
                Ok(false) => {
                    if peer.id == 0 {
                        peer.stalled += 1;
                        if peer.stalled > 120 {
                            peer.id = u64::MAX;
                        }
                    }
                }
                Ok(true) if peer.id == 0 => {
                    if !self.join(i) {
                        self.peers[i].id = u64::MAX;
                    }
                }
                Ok(true) => {
                    let seq = number(&peer.input[4..]);
                    let ack = self.players[&peer.id].state.ack;
                    if ack.checked_add(1) != Some(seq) || peer.input[15] != 0 {
                        peer.id = u64::MAX;
                    } else {
                        commands.insert(
                            peer.id,
                            [peer.input[12], peer.input[13], peer.input[14]].map(u8::cast_signed),
                        );
                    }
                }
            }
        }
        self.peers.retain(|p| p.id != u64::MAX);
        for p in &self.peers {
            if let Some(player) = self.players.get_mut(&p.id) {
                player.last = self.tick;
            }
        }
        let mut snapshot = Snapshot {
            tick: self.tick,
            entities: Vec::new(),
        };
        for (&id, player) in &mut self.players {
            if player.last != self.tick {
                continue;
            }
            if let Some(&v) = commands.get(&id) {
                player.state.position = apply(id, player.state.position, v);
                player.state.ack += 1;
            }
            snapshot.entities.push(player.state);
        }
        self.peers
            .retain_mut(|peer| peer.id == 0 || peer.publish(&snapshot, world));
        Ok(snapshot)
    }
}

fn write_input(stream: &mut TcpStream, seq: u64, input: [i8; 3]) -> io::Result<()> {
    let mut bytes = [0; INPUT];
    bytes[..4].copy_from_slice(MAGIC);
    bytes[4..12].copy_from_slice(&seq.to_be_bytes());
    bytes[12..15].copy_from_slice(&input.map(i8::cast_unsigned));
    stream.write_all(&bytes)
}

/// A single locally predicted player and a pair of confirmed world snapshots.
pub struct Client {
    addr: SocketAddr,
    token: [u8; 16],
    id: u64,
    stream: Option<TcpStream>,
    syncing: bool,
    pending: VecDeque<(u64, [i8; 3])>,
    previous: Snapshot,
    latest: Snapshot,
    predicted: [i32; 3],
}
impl Client {
    /// Opens a connection. Receive the initial snapshot before sending input.
    ///
    /// # Errors
    /// Returns random source, connection or handshake write errors.
    pub fn connect(addr: SocketAddr) -> io::Result<Self> {
        let mut token = [0; 16];
        getrandom::fill(&mut token).map_err(|_| io::Error::other("resume token unavailable"))?;
        let mut client = Self {
            addr,
            token,
            id: 0,
            stream: None,
            syncing: true,
            pending: VecDeque::new(),
            previous: Snapshot::default(),
            latest: Snapshot::default(),
            predicted: [0; 3],
        };
        client.reconnect()?;
        Ok(client)
    }
    /// Closes transport while keeping unconfirmed input and the resume token.
    pub fn disconnect(&mut self) {
        self.stream = None;
        self.syncing = true;
    }
    /// Requests the same entity. The next receive resends only the unconfirmed tail.
    ///
    /// # Errors
    /// Propagates connection and handshake write failures. An expired resume
    /// fails at receive; create a new client to join as a new player.
    pub fn reconnect(&mut self) -> io::Result<()> {
        self.disconnect();
        let mut stream = TcpStream::connect_timeout(&self.addr, TIMEOUT)?;
        stream.set_read_timeout(Some(TIMEOUT))?;
        stream.set_write_timeout(Some(TIMEOUT))?;
        stream.set_nodelay(true)?;
        let mut hello = [0; HELLO];
        hello[..4].copy_from_slice(MAGIC);
        hello[4..20].copy_from_slice(&self.token);
        hello[20..].copy_from_slice(&self.id.to_be_bytes());
        stream.write_all(&hello)?;
        self.stream = Some(stream);
        Ok(())
    }
    /// Server-assigned identity, zero until the first snapshot.
    pub fn id(&self) -> u64 {
        self.id
    }
    /// Last confirmed roster, empty before the handshake completes.
    pub fn snapshot(&self) -> &Snapshot {
        &self.latest
    }
    /// Current local simulation position, including pending commands.
    pub fn predicted(&self) -> [i32; 3] {
        self.predicted
    }
    /// Samples between the last two confirmed positions; new entities snap into place.
    /// Missing entities and fractions outside `[0,1]` return `None`.
    pub fn interpolate(&self, id: u64, fraction: f32) -> Option<[f32; 3]> {
        if !(0.0..=1.).contains(&fraction) {
            return None;
        }
        let b = self.latest.find(id)?.position;
        let a = self.previous.find(id).map_or(b, |r| r.position);
        Some(std::array::from_fn(|i| {
            a[i] as f32 + (b[i] as f32 - a[i] as f32) * fraction
        }))
    }
    /// Queues and predicts one command before writing it to the server.
    ///
    /// # Errors
    /// Rejects disconnected or syncing clients, sequence exhaustion and more
    /// than 64 pending inputs. A failed write retains this command for resume.
    pub fn send(
        &mut self,
        input: [i8; 3],
        predict: impl FnOnce(u64, [i32; 3], [i8; 3]) -> [i32; 3],
    ) -> io::Result<()> {
        if self.syncing {
            return Err(ErrorKind::NotConnected.into());
        }
        if self.pending.len() >= WINDOW {
            return Err(ErrorKind::WouldBlock.into());
        }
        let stream = self.stream.as_mut().ok_or(ErrorKind::NotConnected)?;
        let ack = self.latest.find(self.id).ok_or_else(invalid)?.ack;
        let seq = self
            .pending
            .back()
            .map_or(ack, |p| p.0)
            .checked_add(1)
            .ok_or_else(invalid)?;
        self.predicted = predict(self.id, self.predicted, input);
        self.pending.push_back((seq, input));
        let result = write_input(stream, seq, input);
        if result.is_err() {
            self.disconnect();
        }
        result
    }
    /// Reads one snapshot, rewinds local state and replays pending inputs in sequence.
    ///
    /// # Errors
    /// Disconnects on timeout, I/O failure, stale ticks, unexpected identity or
    /// invalid acknowledgements. The last confirmed state survives a failed read.
    pub fn receive(
        &mut self,
        predict: impl FnMut(u64, [i32; 3], [i8; 3]) -> [i32; 3],
    ) -> io::Result<()> {
        self.read_frame(predict, false, |_, _| Ok(()))
    }

    /// Receives a [`Server::tick_with_world`] frame and commits the roster
    /// only after the application accepts the matching tick and image.
    ///
    /// # Errors
    /// Rejects malformed or oversized frames and propagates callback and
    /// transport errors. On failure reconnect before receiving again. The
    /// callback must preserve its own state when returning an error.
    pub fn receive_with_world(
        &mut self,
        predict: impl FnMut(u64, [i32; 3], [i8; 3]) -> [i32; 3],
        apply: impl FnOnce(u64, &[u8]) -> io::Result<()>,
    ) -> io::Result<()> {
        self.read_frame(predict, true, apply)
    }

    fn read_frame(
        &mut self,
        mut predict: impl FnMut(u64, [i32; 3], [i8; 3]) -> [i32; 3],
        world: bool,
        apply: impl FnOnce(u64, &[u8]) -> io::Result<()>,
    ) -> io::Result<()> {
        let mut stream = self.stream.take().ok_or(ErrorKind::NotConnected)?;
        let (id, snapshot) = Snapshot::read(&mut stream, if world { WORLD_MAGIC } else { MAGIC })?;
        let mine = *snapshot.find(id).ok_or_else(invalid)?;
        let ack = self.latest.find(id).map_or(0, |p| p.ack);
        if (self.id != 0 && self.id != id)
            || snapshot.tick <= self.latest.tick
            || mine.ack < ack
            || mine.ack > self.pending.back().map_or(ack, |p| p.0)
        {
            return Err(invalid());
        }
        let mut payload = Vec::new();
        if world {
            let mut size = [0; 4];
            stream.read_exact(&mut size)?;
            let len = u32::from_be_bytes(size) as usize;
            if len > WORLD_LIMIT {
                return Err(invalid());
            }
            payload.resize(len, 0);
            stream.read_exact(&mut payload)?;
        }
        let mut position = mine.position;
        for &(seq, input) in &self.pending {
            if seq <= mine.ack {
                continue;
            }
            if self.syncing {
                write_input(&mut stream, seq, input)?;
            }
            position = predict(id, position, input);
        }
        apply(snapshot.tick, &payload)?;
        self.pending.retain(|p| p.0 > mine.ack);
        self.id = id;
        self.previous = std::mem::replace(&mut self.latest, snapshot);
        if self.syncing {
            self.previous = Snapshot::default();
        }
        self.predicted = position;
        self.syncing = false;
        self.stream = Some(stream);
        Ok(())
    }
}
