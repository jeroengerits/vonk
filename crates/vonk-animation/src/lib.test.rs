use vonk_animation::*;
#[test]
fn repeat_wraps_and_once_holds() {
    assert_eq!(frame(12, 3, 4, Mode::Repeat), 0);
    assert_eq!(frame(u64::MAX, 3, 4, Mode::Once), 3);
    assert_eq!(frame(4, 0, 0, Mode::Repeat), 0);
    assert_eq!(tween(2., 6., 0.5, Easing::Smooth), 4.);
    assert_eq!(tween(2., 6., 2., Easing::Linear), 6.);
}
