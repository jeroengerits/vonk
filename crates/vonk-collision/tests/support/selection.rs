use vonk_collision::{CollisionPair, TimeOfImpact};

pub fn hits<const D: usize>(impact: TimeOfImpact<D>) -> [(CollisionPair, TimeOfImpact<D>); 3] {
    let later = TimeOfImpact {
        time: 0.75,
        contact: None,
    };
    [
        (CollisionPair { a: 1, b: 2 }, later),
        (CollisionPair { a: 3, b: 5 }, impact),
        (CollisionPair { a: 3, b: 4 }, impact),
    ]
}
