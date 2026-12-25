use vonk_ecs::*;
#[test]
fn swap_removal_and_drop() {
    let mut w = World::default();
    let a = w.spawn().unwrap();
    let b = w.spawn().unwrap();
    let rc = std::rc::Rc::new(1);
    w.insert(a, rc.clone()).unwrap();
    w.insert(a, 1).unwrap();
    w.insert(b, 2).unwrap();
    assert_eq!(w.insert(a, 3), Ok(Some(1)));
    w.despawn(a).unwrap();
    assert_eq!(std::rc::Rc::strong_count(&rc), 1);
    assert_eq!(w.get::<i32>(b), Some(&2));
    assert_eq!(w.remove::<i32>(b), Ok(Some(2)));
    assert_eq!(w.remove::<i32>(b), Ok(None));
}
