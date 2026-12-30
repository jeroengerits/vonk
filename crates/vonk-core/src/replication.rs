//! Authoritative ECS snapshots and component deltas for one multiplayer server lifetime.
//!
//! Share a registry of public, losslessly serializable components and a schema
//! number. Use network IDs for references between objects. Local ECS handles
//! belong to a single world and must be resolved again after each commit.
use crate::{
    ecs::{Entity, World},
    multiplayer::WORLD_LIMIT,
    prefab::{Registry, SceneDocument, Value},
};
use std::{collections::BTreeMap, io};
use vonk_checksum::crc32c;

const MAX_ENTITIES: usize = 4096;
const MAGIC: &[u8; 4] = b"ECS1";
const DELTA: &[u8; 4] = b"ECD1";
type Records = BTreeMap<u64, SceneDocument>;

struct Baseline {
    tick: u64,
    schema: u64,
    checksum: u32,
    records: Records,
}

fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}

fn same_value(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) if x.is_f64() && y.is_f64() => {
            x.as_f64().map(f64::to_bits) == y.as_f64().map(f64::to_bits)
        }
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same_value(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len()
                && x.iter()
                    .all(|(k, a)| y.get(k).is_some_and(|b| same_value(a, b)))
        }
        _ => a == b,
    }
}

/// Assigns increasing network IDs independently of player IDs and ECS slots.
///
/// Keep one authority for the lifetime of the server and its ECS world.
#[derive(Default)]
pub struct Authority {
    last: u64,
    tracked: BTreeMap<u64, Entity>,
    baseline: Option<Baseline>,
}

impl Authority {
    /// Tracks a live entity, returning its existing ID on repeated calls.
    /// Despawning removes it from subsequent images. IDs are never recycled.
    ///
    /// # Errors
    /// Rejects stale handles, more than 4096 live registrations or ID exhaustion.
    pub fn track(&mut self, world: &World, entity: Entity) -> io::Result<u64> {
        if !world.contains(entity) {
            return Err(invalid());
        }
        if let Some((&id, _)) = self.tracked.iter().find(|&(_, e)| *e == entity) {
            return Ok(id);
        }
        if self.tracked.len() >= MAX_ENTITIES {
            self.tracked.retain(|_, e| world.contains(*e));
            if self.tracked.len() >= MAX_ENTITIES {
                return Err(invalid());
            }
        }
        self.last = self.last.checked_add(1).ok_or_else(invalid)?;
        self.tracked.insert(self.last, entity);
        Ok(self.last)
    }

    /// Encodes all tracked live entities in network ID order for
    /// [`crate::multiplayer::Server::tick_with_world`].
    ///
    /// # Errors
    /// Rejects unencodable components and images larger than [`WORLD_LIMIT`].
    pub fn encode(
        &mut self,
        world: &World,
        registry: &Registry,
        schema: u64,
    ) -> io::Result<Vec<u8>> {
        Ok(self.capture(world, registry, schema)?.0)
    }

    fn capture(
        &mut self,
        world: &World,
        registry: &Registry,
        schema: u64,
    ) -> io::Result<(Vec<u8>, Records)> {
        self.tracked.retain(|_, e| world.contains(*e));
        let mut bytes = header(MAGIC, schema, self.last, self.tracked.len());
        let mut records = Records::new();
        for (&id, &entity) in &self.tracked {
            let doc = registry
                .capture_entity(world, entity)
                .map_err(io::Error::other)?;
            registry.compile(&doc).map_err(io::Error::other)?;
            append(&mut bytes, id, &doc)?;
            records.insert(id, doc);
        }
        Ok((bytes, records))
    }

    /// Encodes one broadcast tick, omitting unchanged registered components.
    ///
    /// Send the result with the matching roster tick. The first update, schema
    /// changes, gaps, ticks 1, 17, 33, ... and oversized deltas use full images.
    /// Independent [`Self::encode`] calls leave the update baseline unchanged.
    ///
    /// # Errors
    /// Rejects zero or non-increasing ticks and the same inputs as [`Self::encode`].
    /// Failed captures leave the previous baseline available for a retry.
    pub fn encode_update(
        &mut self,
        tick: u64,
        world: &World,
        registry: &Registry,
        schema: u64,
    ) -> io::Result<Vec<u8>> {
        if tick == 0 || self.baseline.as_ref().is_some_and(|b| tick <= b.tick) {
            return Err(invalid());
        }
        let (full, records) = self.capture(world, registry, schema)?;
        let checksum = crc32c(0, &full);
        let mut packet = full;
        if let Some(base) = &self.baseline
            && base.schema == schema
            && base.tick == tick - 1
            && !(tick - 1).is_multiple_of(16)
        {
            let mut delta = header(DELTA, schema, self.last, 0);
            delta.extend(tick.to_be_bytes());
            delta.extend(base.checksum.to_be_bytes());
            delta.extend(checksum.to_be_bytes());
            let mut changes = 0u32;
            for &id in base
                .records
                .keys()
                .chain(records.keys().filter(|id| !base.records.contains_key(id)))
            {
                let old = base.records.get(&id);
                let next = records.get(&id);
                let Some(doc) = next else {
                    changes += 1;
                    delta.extend(id.to_be_bytes());
                    delta.extend(0u32.to_be_bytes());
                    continue;
                };
                let mut patch = doc.clone();
                let mut removed = Vec::new();
                if let Some(old) = old {
                    let before = &old.nodes[0].components;
                    let after = &doc.nodes[0].components;
                    for (i, key) in before.keys().enumerate() {
                        if !after.contains_key(key) {
                            removed.push(i as u32);
                        }
                    }
                    patch.nodes[0].components.retain(|k, v| {
                        before
                            .get(k)
                            .is_none_or(|original| !same_value(original, v))
                    });
                    if removed.is_empty() && patch.nodes[0].components.is_empty() {
                        continue;
                    }
                }
                changes += 1;
                if append(&mut delta, id, &patch).is_err() {
                    delta = Vec::new();
                    break;
                }
                delta.extend((removed.len() as u32).to_be_bytes());
                for index in removed {
                    delta.extend(index.to_be_bytes());
                }
            }
            if !delta.is_empty() && delta.len() < packet.len() {
                delta[20..24].copy_from_slice(&changes.to_be_bytes());
                packet = delta;
            }
        }
        self.baseline = Some(Baseline {
            tick,
            schema,
            checksum,
            records,
        });
        Ok(packet)
    }
}

fn header(magic: &[u8; 4], schema: u64, last: u64, count: usize) -> Vec<u8> {
    let mut bytes = magic.to_vec();
    bytes.extend(schema.to_be_bytes());
    bytes.extend(last.to_be_bytes());
    bytes.extend((count as u32).to_be_bytes());
    bytes
}

fn append(bytes: &mut Vec<u8>, id: u64, doc: &SceneDocument) -> io::Result<()> {
    let record = doc.encode().map_err(io::Error::other)?;
    if bytes.len() + 12 + record.len() > WORLD_LIMIT {
        return Err(invalid());
    }
    bytes.extend(id.to_be_bytes());
    bytes.extend((record.len() as u32).to_be_bytes());
    bytes.extend(record);
    Ok(())
}

fn take<const N: usize>(input: &mut &[u8]) -> io::Result<[u8; N]> {
    let (value, rest) = input.split_first_chunk().ok_or_else(invalid)?;
    *input = rest;
    Ok(*value)
}

/// Isolated client mirror. Keep this across reconnects to the same authority.
#[derive(Default)]
pub struct ReplicaWorld {
    world: World,
    entities: BTreeMap<u64, Entity>,
    tick: u64,
    last: u64,
    baseline: Option<Baseline>,
}

impl ReplicaWorld {
    /// Most recent committed server tick, initially zero.
    pub fn tick(&self) -> u64 {
        self.tick
    }
    /// Borrows the current read-only ECS image.
    pub fn world(&self) -> &World {
        &self.world
    }
    /// Resolves a live network ID to a handle for this snapshot only.
    pub fn entity(&self, id: u64) -> Option<Entity> {
        self.entities.get(&id).copied()
    }

    /// Stages a complete image or applies a delta to the previous tick.
    /// Resolve local handles again after every successful commit.
    ///
    /// # Errors
    /// Rejects stale ticks, mismatched schemas, reordered or retired IDs,
    /// invalid component records and malformed framing without changing the
    /// previous world. A missing baseline returns [`io::ErrorKind::WouldBlock`];
    /// skip dependent updates until a full image arrives.
    pub fn apply(
        &mut self,
        tick: u64,
        mut input: &[u8],
        registry: &Registry,
        schema: u64,
    ) -> io::Result<()> {
        let packet = input;
        let magic = take::<4>(&mut input)?;
        let delta = magic == *DELTA;
        if tick <= self.tick
            || packet.len() > WORLD_LIMIT
            || (!delta && magic != *MAGIC)
            || u64::from_be_bytes(take(&mut input)?) != schema
        {
            return Err(invalid());
        }
        let last = u64::from_be_bytes(take(&mut input)?);
        let count = u32::from_be_bytes(take(&mut input)?) as usize;
        if last < self.last
            || count
                > if delta {
                    2 * MAX_ENTITIES
                } else {
                    MAX_ENTITIES
                }
        {
            return Err(invalid());
        }
        let (mut records, checksum) = if delta {
            let target = u64::from_be_bytes(take(&mut input)?);
            let prior = u32::from_be_bytes(take(&mut input)?);
            let checksum = u32::from_be_bytes(take(&mut input)?);
            if target != tick {
                return Err(invalid());
            }
            let Some(base) = &self.baseline else {
                return Err(io::ErrorKind::WouldBlock.into());
            };
            if base.tick != tick - 1 {
                return Err(io::ErrorKind::WouldBlock.into());
            }
            if base.schema != schema || prior != base.checksum {
                return Err(invalid());
            }
            (base.records.clone(), checksum)
        } else {
            (Records::new(), crc32c(0, packet))
        };
        let mut previous = 0;
        for _ in 0..count {
            let id = u64::from_be_bytes(take(&mut input)?);
            if id <= previous || id > last || (id <= self.last && !self.entities.contains_key(&id))
            {
                return Err(invalid());
            }
            let len = u32::from_be_bytes(take(&mut input)?) as usize;
            previous = id;
            if delta && len == 0 {
                records.remove(&id).ok_or_else(invalid)?;
                continue;
            }
            let (bytes, rest) = input.split_at_checked(len).ok_or_else(invalid)?;
            input = rest;
            let doc = SceneDocument::decode(bytes).map_err(io::Error::other)?;
            if doc.nodes.len() != 1 {
                return Err(invalid());
            }
            if delta {
                let removed = u32::from_be_bytes(take(&mut input)?) as usize;
                if let Some(old) = records.get_mut(&id) {
                    let components = &mut old.nodes[0].components;
                    let keys: Vec<_> = components.keys().cloned().collect();
                    let mut prior = None;
                    for _ in 0..removed {
                        let index = u32::from_be_bytes(take(&mut input)?) as usize;
                        let key = keys.get(index).ok_or_else(invalid)?;
                        if prior.is_some_and(|p| p >= index)
                            || doc.nodes[0].components.contains_key(key)
                        {
                            return Err(invalid());
                        }
                        components.remove(key);
                        prior = Some(index);
                    }
                    components.extend(doc.nodes[0].components.clone());
                    continue;
                }
                if removed != 0 {
                    return Err(invalid());
                }
            }
            records.insert(id, doc);
        }
        if !input.is_empty() || records.len() > MAX_ENTITIES {
            return Err(invalid());
        }
        if delta {
            let mut full = header(MAGIC, schema, last, records.len());
            for (&id, doc) in &records {
                append(&mut full, id, doc)?;
            }
            if crc32c(0, &full) != checksum {
                return Err(invalid());
            }
        }
        let mut world = World::default();
        let mut entities = BTreeMap::new();
        for (&id, doc) in &records {
            let prefab = registry.compile(doc).map_err(io::Error::other)?;
            let entity = prefab.spawn(&mut world).map_err(io::Error::other)?;
            entities.insert(id, entity);
        }
        *self = Self {
            world,
            entities,
            tick,
            last,
            baseline: Some(Baseline {
                tick,
                schema,
                checksum,
                records,
            }),
        };
        Ok(())
    }
}
