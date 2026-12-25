CREATE TABLE streams (
    stream_id BLOB PRIMARY KEY CHECK(length(stream_id) = 8),
    header BLOB NOT NULL,
    header_crc INTEGER NOT NULL,
    head BLOB NOT NULL CHECK(length(head) = 8),
    last_tick BLOB CHECK(length(last_tick) = 8),
    prefix INTEGER NOT NULL,
    events BLOB NOT NULL CHECK(length(events) = 8),
    bytes BLOB NOT NULL CHECK(length(bytes) = 8),
    CHECK((head = zeroblob(8)) = (last_tick IS NULL))
) STRICT, WITHOUT ROWID;

CREATE TABLE batches (
    stream_id BLOB NOT NULL REFERENCES streams,
    offset BLOB NOT NULL CHECK(length(offset) = 8),
    tick BLOB NOT NULL CHECK(length(tick) = 8),
    records BLOB NOT NULL CHECK(length(records) = 8),
    data BLOB NOT NULL,
    checksum INTEGER NOT NULL,
    prefix INTEGER NOT NULL,
    PRIMARY KEY(stream_id, offset)
) STRICT, WITHOUT ROWID;

CREATE TABLE snapshots (
    stream_id BLOB NOT NULL REFERENCES streams,
    revision BLOB NOT NULL CHECK(length(revision) = 8),
    tick BLOB NOT NULL CHECK(length(tick) = 8),
    prefix INTEGER NOT NULL,
    state_version INTEGER NOT NULL CHECK(state_version > 0),
    image BLOB NOT NULL,
    PRIMARY KEY(stream_id, revision)
) STRICT, WITHOUT ROWID;

CREATE TABLE replays (
    replay_id BLOB PRIMARY KEY CHECK(length(replay_id) = 8),
    stream_id BLOB NOT NULL REFERENCES streams,
    target BLOB NOT NULL CHECK(length(target) = 8),
    prefix INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

CREATE TABLE usage (
    singleton INTEGER PRIMARY KEY CHECK(singleton = 1),
    streams BLOB NOT NULL CHECK(length(streams) = 8),
    batches BLOB NOT NULL CHECK(length(batches) = 8),
    events BLOB NOT NULL CHECK(length(events) = 8),
    replays BLOB NOT NULL CHECK(length(replays) = 8),
    bytes BLOB NOT NULL CHECK(length(bytes) = 8)
) STRICT;
INSERT INTO usage VALUES (1, zeroblob(8), zeroblob(8), zeroblob(8), zeroblob(8), zeroblob(8));
