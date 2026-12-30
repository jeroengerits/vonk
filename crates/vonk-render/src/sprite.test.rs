use vonk_render::*;
#[test]
fn straight_alpha_and_four_edges() {
    let t = Texture::new(
        3,
        1,
        vec![255, 255, 255, 0, 255, 255, 255, 128, 255, 0, 0, 255],
    )
    .unwrap();
    let s = Sprite::new(&t, Rect::new(0, 0, 3, 1)).unwrap();
    let (source, rect) = s.source();
    assert!(std::ptr::eq(source, &t));
    assert_eq!(rect.parts(), (0, 0, 3, 1));
    let (width, height, rgba) = source.rgba();
    assert_eq!((width, height), (3, 1));
    assert_eq!(&rgba[4..8], &[255, 255, 255, 128]);
    let mut c = Canvas::new(3, 1).unwrap();
    c.blit(s, Rect::new(0, 0, 3, 1));
    assert_eq!(c.pixels(), [0, 0, 0, 128, 128, 128, 255, 0, 0]);
    c.clear(Color::rgb(0, 0, 0));
    c.blit(s, Rect::new(-3, -1, 9, 3));
    assert_eq!(c.pixels(), [128; 9]);
    assert!(Sprite::new(&t, Rect::new(-1, 0, 1, 1)).is_none());
    assert_eq!(c.pixels(), [128; 9]);
}
