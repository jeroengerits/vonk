include!("main.rs");

#[test]
fn map_picking_uses_exclusive_edges() {
    assert_eq!(render::cell(24, 94), Some((0, 0)));
    assert_eq!(render::cell(815, 621), Some((17, 11)));
    for (x, y) in [(23, 94), (816, 500), (400, 622), (-1, -1)] {
        assert_eq!(render::cell(x, y), None);
    }
}

#[test]
fn town_preview_has_map_and_sidebar() {
    let mut town = Town::new();
    town.title = false;
    let mut screen = render::Screen::new().unwrap();
    screen.draw(&town);
    let path = std::env::temp_dir().join(format!("tidewick-{}.ppm", std::process::id()));
    screen.export(path.to_str().unwrap()).unwrap();
    let frame = std::fs::read(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    let pixels = &frame[b"P6\n1120 720\n255\n".len()..];
    assert_eq!(pixels.len(), 1120 * 720 * 3);
    let pixel = |x: usize, y: usize| &pixels[(1120 * y + x) * 3..][..3];
    assert_ne!(pixel(24 + 10 * 44 + 3, 94 + 5 * 44 + 2), pixel(844, 99));
    assert_ne!(
        pixel(24 + 10 * 44 + 3, 94 + 5 * 44 + 2),
        pixel(24 + 3 * 44 + 3, 94 + 5 * 44 + 2)
    );
}
