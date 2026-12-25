use super::{SqliteEventStore, Usage, blob, change_one, charge, count, key, number};
use crate::stream::*;
use rusqlite::{OptionalExtension, Row, params};

struct Tip {
    head: Revision,
    last_tick: Option<u64>,
    prefix: u32,
    initial: u32,
    events: usize,
    bytes: usize,
}

impl SqliteEventStore {
    pub(super) fn contains_stream(&self, id: StreamId) -> Result<bool, StoreError> {
        Ok(self.db.query_row(
            "SELECT EXISTS(SELECT 1 FROM streams WHERE stream_id=?)",
            [key(id.0)],
            |r| r.get(0),
        )?)
    }

    fn tip(&self, id: StreamId) -> Result<Tip, StoreError> {
        let mut stmt = self.db.prepare(
            "SELECT s.head,s.last_tick,s.prefix,s.header_crc,s.events,s.bytes,b.offset,b.tick,b.prefix
             FROM streams s LEFT JOIN batches b ON b.stream_id=s.stream_id AND b.offset=(
                SELECT max(offset) FROM batches WHERE stream_id=s.stream_id
             ) WHERE s.stream_id=?",
        )?;
        let mut rows = stmt.query([key(id.0)])?;
        let row = rows.next()?.ok_or(StoreError::StreamNotFound(id))?;
        let tip = Tip {
            head: Revision(number(row, 0)?),
            last_tick: row.get::<_, Option<[u8; 8]>>(1)?.map(u64::from_be_bytes),
            prefix: row.get(2)?,
            initial: row.get(3)?,
            events: count(row, 4)?,
            bytes: count(row, 5)?,
        };
        let offset = row.get::<_, Option<[u8; 8]>>(6)?.map(u64::from_be_bytes);
        let tick = row.get::<_, Option<[u8; 8]>>(7)?.map(u64::from_be_bytes);
        let prefix: Option<u32> = row.get(8)?;
        let expected = tip.head.0.checked_sub(1);
        if offset < expected {
            return Err(StoreError::CorruptBatch(
                id,
                Revision(offset.map_or(0, |n| n + 1)),
            ));
        }
        if offset != expected
            || tick != tip.last_tick
            || prefix.unwrap_or(tip.initial) != tip.prefix
        {
            return Err(StoreError::Corrupt);
        }
        Ok(tip)
    }

    fn endpoint(
        &self,
        id: StreamId,
        at: Revision,
        tip: &Tip,
    ) -> Result<(Option<u64>, u32), StoreError> {
        if at > tip.head {
            return Err(StoreError::Invalid("revision range or page size"));
        }
        if at == tip.head {
            return Ok((tip.last_tick, tip.prefix));
        }
        if at.0 == 0 {
            return Ok((None, tip.initial));
        }
        let offset = Revision(at.0 - 1);
        self.db
            .query_row(
                "SELECT tick,prefix FROM batches WHERE stream_id=? AND offset=?",
                [key(id.0), key(offset.0)],
                |r| Ok((Some(number(r, 0)?), r.get(1)?)),
            )
            .optional()?
            .ok_or(StoreError::CorruptBatch(id, offset))
    }

    pub(super) fn insert_stream(
        &self,
        usage: &mut Usage,
        id: StreamId,
        header: &StreamHeader,
    ) -> Result<(), StoreError> {
        if self.contains_stream(id)? {
            return Err(StoreError::Duplicate);
        }
        usage.streams = charge(usage.streams, 1, self.limits.streams)?;
        let size = header.validate(&self.limits)?;
        usage.bytes = charge(usage.bytes, size, self.limits.bytes)?;
        let bytes = header.encode();
        change_one(
            &self.db,
            "INSERT INTO streams(stream_id,header,header_crc,head,last_tick,prefix,events,bytes)
             VALUES (?1,?2,?3,zeroblob(8),NULL,?3,zeroblob(8),?4)",
            params![key(id.0), bytes, crc(0, &bytes), key(size as u64)],
        )?;
        Ok(())
    }

    pub(super) fn insert_batch(
        &self,
        usage: &mut Usage,
        id: StreamId,
        expected: Revision,
        batch: &TickBatch,
    ) -> Result<Revision, StoreError> {
        let tip = self.tip(id)?;
        if tip.head != expected {
            return Err(StoreError::Conflict {
                id,
                expected,
                actual: tip.head,
            });
        }
        let next = expected.advance(tip.last_tick, batch)?;
        let size = batch.validate(&self.limits)?;
        usage.bytes = charge(usage.bytes, size, self.limits.bytes)?;
        usage.batches = charge(usage.batches, 1, self.limits.batches)?;
        usage.events = charge(usage.events, batch.events.len(), self.limits.events)?;
        let bytes = charge(tip.bytes, size, usage.bytes)?;
        let events = charge(tip.events, batch.events.len(), usage.events)?;
        let mut data = Vec::new();
        data.try_reserve_exact(size)
            .map_err(|_| StoreError::Capacity)?;
        data.extend(((size - 8) as u64).to_le_bytes());
        batch.write_to(|bytes| data.extend_from_slice(bytes));
        let prefix = crc(tip.prefix, &data);
        change_one(
            &self.db,
            "INSERT INTO batches(stream_id,offset,tick,records,data,checksum,prefix)
             VALUES (?,?,?,?,?,?,?)",
            params![
                key(id.0),
                key(expected.0),
                key(batch.tick),
                key(batch.events.len() as u64),
                data,
                crc(0, &data),
                prefix
            ],
        )?;
        change_one(
            &self.db,
            "UPDATE streams SET head=?,last_tick=?,prefix=?,events=?,bytes=? WHERE stream_id=?",
            params![
                key(next.0),
                key(batch.tick),
                prefix,
                key(events as u64),
                key(bytes as u64),
                key(id.0)
            ],
        )?;
        Ok(next)
    }
}

impl StreamAppender for SqliteEventStore {
    fn create_stream(&mut self, id: StreamId, header: StreamHeader) -> Result<(), StoreError> {
        self.write(Operation::Create(id), |usage| {
            self.insert_stream(usage, id, &header)
        })
    }

    fn append(
        &mut self,
        id: StreamId,
        expected: Revision,
        batch: TickBatch,
    ) -> Result<Revision, AppendError> {
        self.write(Operation::Append(id, expected), |usage| {
            self.insert_batch(usage, id, expected, &batch)
        })
        .map_err(|reason| AppendError { batch, reason })
    }
}

impl StreamReader for SqliteEventStore {
    fn limits(&self) -> Limits {
        self.limits
    }

    fn header(&self, id: StreamId) -> Result<StreamHeader, StoreError> {
        let mut query = self
            .db
            .prepare("SELECT header,header_crc FROM streams WHERE stream_id=?")?;
        let mut rows = query.query([key(id.0)])?;
        let row = rows.next()?.ok_or(StoreError::StreamNotFound(id))?;
        let data = blob(row, 0)?;
        if crc(0, data) != row.get::<_, u32>(1)? {
            return Err(StoreError::Corrupt);
        }
        StreamHeader::decode(data, &self.limits)
    }

    fn head(&self, id: StreamId) -> Result<Revision, StoreError> {
        Ok(self.tip(id)?.head)
    }

    fn prefix(&self, id: StreamId, at: Revision) -> Result<u32, StoreError> {
        let tip = self.tip(id)?;
        Ok(self.endpoint(id, at, &tip)?.1)
    }

    fn read_range(&self, id: StreamId, from: Revision, to: Revision) -> Result<Page, StoreError> {
        let tip = self.tip(id)?;
        let end = tip.head.page(from, to, self.limits.page)?;
        let mut batches = Vec::new();
        let (mut last, mut prefix) = self.endpoint(id, from, &tip)?;
        let mut stmt = self.db.prepare(
            "SELECT offset,tick,records,data,checksum,prefix FROM batches
             WHERE stream_id=? AND offset>=? AND offset<? ORDER BY offset",
        )?;
        let mut rows = stmt.query([key(id.0), key(from.0), key(end.0)])?;
        for offset in from.0..end.0 {
            let corrupt = StoreError::CorruptBatch(id, Revision(offset));
            let row = rows.next()?.ok_or_else(|| corrupt.clone())?;
            let (batch, running) =
                decode(row, &self.limits, Revision(offset), last, prefix).map_err(|_| corrupt)?;
            last = Some(batch.tick);
            prefix = running;
            batches.push(batch);
        }
        if end == tip.head && (last, prefix) != (tip.last_tick, tip.prefix) {
            return Err(StoreError::Corrupt);
        }
        Ok(Page {
            batches,
            next: (end < to).then_some(end),
        })
    }
}

fn decode(
    row: &Row<'_>,
    limits: &Limits,
    offset: Revision,
    last: Option<u64>,
    prior: u32,
) -> Result<(TickBatch, u32), StoreError> {
    let data = blob(row, 3)?;
    if data.len() > limits.bytes
        || number(row, 0)? != offset.0
        || crc(0, data) != row.get::<_, u32>(4)?
    {
        return Err(StoreError::Corrupt);
    }
    let mut decoder = Decoder(data);
    let batch = TickBatch::decode(decoder.bytes(limits.bytes)?, limits)?;
    decoder.finish()?;
    let prefix = crc(prior, data);
    if batch.tick != number(row, 1)?
        || batch.events.len() != count(row, 2)?
        || prefix != row.get::<_, u32>(5)?
    {
        return Err(StoreError::Corrupt);
    }
    offset.advance(last, &batch)?;
    Ok((batch, prefix))
}
