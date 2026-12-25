use vonk_render::*;
#[test]
fn frames_do_not_bleed() {
    let t = Texture::new(2, 1, vec![1, 2, 3, 255, 4, 5, 6, 255]).unwrap();
    assert!(Atlas::new(&t, &[Rect::new(1, 0, 2, 1)]).is_none());
    let a = Atlas::new(&t, &[Rect::new(0, 0, 1, 1), Rect::new(1, 0, 1, 1)]).unwrap();
    assert!(a.frame(2).is_none());
    let mut c = Canvas::new(3, 1).unwrap();
    c.blit(a.frame(0).unwrap(), Rect::new(0, 0, 3, 1));
    assert_eq!(c.pixels(), [1, 2, 3].repeat(3));
}
