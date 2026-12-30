use vonk_render::{Canvas, Color};
use vonk_text::{ABEL, OutlineFont};

#[test]
fn malformed_fonts_and_excessive_layouts_fail() {
    assert!(OutlineFont::decode(&ABEL[..20]).is_err());
    let f = OutlineFont::decode(ABEL).unwrap();
    assert!(f.layout("A", 0).is_err());
    assert!(f.layout("A", 513).is_err());
    assert!(f.layout(&"W".repeat(65536), 512).is_err());
}

#[test]
fn proportional_advances_spaces_and_line_breaks() {
    let f = OutlineFont::decode(ABEL).unwrap();
    let size = |s| f.layout(s, 32).unwrap().size();
    assert_eq!(size(""), (0, 0));
    assert!(size("WWW").0 > size("iii").0);
    assert!(size("A ").0 > size("A").0);
    assert_eq!(size("A \nA").0, size("A ").0);
    assert_eq!(size("A\r\nA"), size("A\nA"));
    assert_eq!(size("A\n").1, 64);
}

#[test]
fn antialiased_labels_scale_clip_and_repeat() {
    let f = OutlineFont::decode(ABEL).unwrap();
    let mut previous = 0;
    for (px, expected) in [
        (12, (23, 24)),
        (24, (46, 48)),
        (48, (91, 96)),
        (96, (182, 192)),
    ] {
        let label = f.layout("Café A\nVonk", px).unwrap();
        let (w, h) = label.size();
        assert_eq!((w, h), expected);
        let draw = |x, y| {
            let mut canvas = Canvas::new(w + 10, h + 10).unwrap();
            canvas.clear(Color::rgb(10, 20, 30));
            label.draw(&mut canvas, x, y, Color::rgb(210, 20, 30));
            canvas
        };
        let image = draw(5, 5);
        assert_eq!(image.pixels(), draw(5, 5).pixels());
        let pixels = image.pixels().as_chunks::<3>().0;
        assert!(pixels.iter().any(|p| p[0] > 10 && p[0] < 210));
        assert!(pixels.iter().all(|p| p[1..] == [20, 30]));
        let count = pixels.iter().filter(|p| p[0] != 10).count();
        assert!(count > previous * 2);
        previous = count;
        let clipped = draw(-2, -3);
        let stride = (w + 10) as usize * 3;
        for (src, dst) in image
            .pixels()
            .chunks_exact(stride)
            .skip(8)
            .zip(clipped.pixels().chunks_exact(stride))
        {
            assert_eq!(&src[21..], &dst[..stride - 21]);
        }
        assert!(
            draw(i32::MAX, i32::MIN)
                .pixels()
                .as_chunks::<3>()
                .0
                .iter()
                .all(|p| *p == [10, 20, 30])
        );
        println!("{px}px: {w}x{h}, {count} covered pixels");
    }
}
