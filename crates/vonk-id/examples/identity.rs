use std::collections::BTreeMap;
use std::error::Error;
use vonk_id::{Handle, HandlePool, IdGenerator};

struct Body;

fn main() -> Result<(), Box<dyn Error>> {
    let mut ids = IdGenerator::<Body>::default();
    let mut pool = HandlePool::<Body>::default();
    let key = ids.issue().ok_or("ID space exhausted")?.get();
    let first = pool.allocate().ok_or("slot space exhausted")?;
    let mut bodies = BTreeMap::from([(key, first)]);
    let contact = bodies[&key];
    let saved_parts = (contact.slot(), contact.generation());

    bodies.remove(&key);
    assert!(pool.release(first));
    let cursor = ids.snapshot();
    let image = pool.snapshot();

    let new_key = ids.issue().ok_or("ID space exhausted")?.get();
    let replacement = pool.allocate().ok_or("slot space exhausted")?;
    bodies.insert(new_key, replacement);

    let mut replay_ids = IdGenerator::<Body>::from_snapshot(cursor)?;
    let mut replay_pool = HandlePool::<Body>::from_snapshot(image)?;
    let replay_key = replay_ids.issue().ok_or("ID space exhausted")?.get();
    let replay_body = replay_pool.allocate().ok_or("slot space exhausted")?;
    let pending = Handle::from_parts(saved_parts.0, saved_parts.1).ok_or("invalid contact")?;
    assert_eq!(bodies.get(&replay_key), Some(&replay_body));
    assert_eq!(pending.slot(), replay_body.slot());
    assert!(!replay_pool.contains(pending));
    println!(
        "Body {replay_key} reused slot {}; stale contact rejected.",
        replay_body.slot()
    );
    Ok(())
}
