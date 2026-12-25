use vonk_debug::{Action, Controls};
#[test]
fn toggles_are_independent() {
    let mut c = Controls::default();
    c.apply(Action::Spatial);
    assert!(c.spatial && !c.collisions && !c.overlay);
}
