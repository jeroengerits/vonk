use vonk_collection::prelude::*;

struct Entity {
    team: u8,
    health: u32,
}

/// Groups live entities by team and selects a wounded member by health.
fn main() {
    let entities = [
        Entity { team: 2, health: 0 },
        Entity {
            team: 1,
            health: 20,
        },
        Entity {
            team: 1,
            health: 50,
        },
        Entity {
            team: 2,
            health: 30,
        },
    ];
    let teams = entities
        .iter()
        .filter(|e| e.health > 0)
        .group_by_key_ordered(|e| e.team);
    assert_eq!(teams[&2].len(), 1);
    let wounded = teams[&1].iter().bottom_by(1, |e| e.health);
    assert_eq!(wounded[0].health, 20);
}
