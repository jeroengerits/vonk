use vonk_particle::*;
#[test]
fn particles_expire_and_repeat_at_exact_boundaries() {
    let p = Particle {
        origin: [1, 5],
        velocity: [2, -1],
        lifetime: 3,
    };
    assert_eq!(p.position(2), Some([5, 3]));
    assert_eq!(p.position(3), None);
    assert_eq!(p.repeating(2, 1), Some([1, 5]));
    assert_eq!(Particle { lifetime: 0, ..p }.repeating(1, 1), None);
}
