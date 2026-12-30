use vonk_chunk::{ChunkKey, ChunkMap};

pub const KEY: ChunkKey = (-2, 1);

pub fn empty() -> ChunkMap<u32> {
    ChunkMap::new(16).unwrap()
}

pub fn loaded() -> ChunkMap<u32> {
    let mut chunks = empty();
    chunks.load(KEY, 42);
    chunks.drain_dirty();
    chunks
}

pub fn dirty() -> ChunkMap<u32> {
    let mut chunks = empty();
    for y in (-4..4).rev() {
        for x in (-4..4).rev() {
            chunks.load((x, y), 42);
        }
    }
    chunks.load(KEY, 7);
    chunks.unload((1, -2));
    chunks
}
