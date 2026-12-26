use vonk_render::{Canvas, Color};
use vonk_text::{FONT, Font};

const INK: Color = Color::rgb(9, 8, 7);

#[test]
fn centers_the_measured_block() {
    let font = Font::decode(FONT).unwrap();
    let mut actual = Canvas::new(21, 17).unwrap();
    let mut expected = Canvas::new(21, 17).unwrap();
    font.draw_centered(&mut actual, "A A\nA", 10, 0, 1, INK);
    font.draw(&mut expected, "A A\nA", 2, 0, 1, INK);
    assert_eq!(actual.pixels(), expected.pixels());
}

#[test]
fn rejects_wrong_dimensions_count_length_and_unused_bits() {
    for index in [0, 1, 2, 3] {
        let mut bytes = FONT.to_vec();
        bytes[index] = 255;
        assert!(Font::decode(&bytes).is_err());
    }
    assert!(Font::decode(&[]).is_err());
    assert!(Font::decode(&FONT[..FONT.len() - 1]).is_err());
    let mut extra = FONT.to_vec();
    extra.push(0);
    assert!(Font::decode(&extra).is_err());
}

#[test]
fn exact_capital_a_mask() {
    let font = Font::decode(FONT).unwrap();
    let mut canvas = Canvas::new(5, 7).unwrap();
    font.draw(&mut canvas, "A", 0, 0, 1, INK);
    let rows = [
        ".###.", "#...#", "#...#", "#####", "#...#", "#...#", "#...#",
    ];
    let expected: Vec<_> = rows
        .concat()
        .bytes()
        .flat_map(|b| if b == b'#' { [9, 8, 7] } else { [0; 3] })
        .collect();
    assert_eq!(canvas.pixels(), expected);
}

#[test]
fn measure_counts_spaces_and_line_breaks_without_trailing_gaps() {
    let font = Font::decode(FONT).unwrap();
    assert_eq!(font.measure("", 2), (0, 0));
    assert_eq!(font.measure("A", 1), (5, 7));
    assert_eq!(font.measure("AB\nC D", 2), (34, 30));
    assert_eq!(font.measure("X\n", 1), (5, 15));
    assert_eq!(font.measure("🙂", 3), (15, 21));
    assert_eq!(font.measure("AB", u32::MAX), (u32::MAX, u32::MAX));
    assert_eq!(font.measure("AB", 0), (0, 0));
}

#[test]
fn fallback_is_one_question_mark_per_unsupported_character() {
    let font = Font::decode(FONT).unwrap();
    let mut expected = Canvas::new(11, 7).unwrap();
    let mut canvas = Canvas::new(11, 7).unwrap();
    font.draw(&mut expected, "??", 0, 0, 1, INK);
    font.draw(&mut canvas, "🙂\t", 0, 0, 1, INK);
    assert_eq!(canvas.pixels(), expected.pixels());
    assert!(canvas.pixels().contains(&9));
}

#[test]
fn scaled_multiline_text_clips_and_preserves_background() {
    let font = Font::decode(FONT).unwrap();
    let mut canvas = Canvas::new(4, 2).unwrap();
    canvas.clear(Color::rgb(1, 2, 3));
    font.draw(&mut canvas, "AB\n A", -12, -16, 2, INK);
    let fg = [9, 8, 7];
    let bg = [1, 2, 3];
    assert_eq!(
        canvas.pixels(),
        [bg, bg, fg, fg, bg, bg, fg, fg].as_flattened()
    );
}

#[test]
fn changing_score_only_changes_the_digit_cell() {
    let font = Font::decode(FONT).unwrap();
    let mut before = Canvas::new(41, 7).unwrap();
    let mut after = Canvas::new(41, 7).unwrap();
    font.draw(&mut before, "SCORE 0", 0, 0, 1, INK);
    font.draw(&mut after, "SCORE 1", 0, 0, 1, INK);
    assert_ne!(before.pixels(), after.pixels());
    let (old_rows, _) = before.pixels().as_chunks::<{ 41 * 3 }>();
    let (new_rows, _) = after.pixels().as_chunks::<{ 41 * 3 }>();
    for (a, b) in old_rows.iter().zip(new_rows) {
        assert_eq!(&a[..36 * 3], &b[..36 * 3]);
    }
}

#[test]
fn decoding_uses_the_supplied_rows_and_owns_them() {
    let mut custom = FONT.to_vec();
    custom[3..].fill(0);
    custom[3] = 16;
    let font = Font::decode(&custom).unwrap();
    drop(custom);
    let mut canvas = Canvas::new(2, 1).unwrap();
    font.draw(&mut canvas, " ", 0, 0, 1, INK);
    assert_eq!(canvas.pixels(), &[9, 8, 7, 0, 0, 0]);
}

#[test]
fn extreme_scale_and_origins_do_not_wrap() {
    let font = Font::decode(FONT).unwrap();
    let mut canvas = Canvas::new(1, 1).unwrap();
    font.draw(&mut canvas, "A", 0, 0, 0, INK);
    font.draw(&mut canvas, "A\nA", i32::MAX, i32::MAX, u32::MAX, INK);
    assert_eq!(canvas.pixels(), &[0; 3]);
    font.draw(&mut canvas, "A", i32::MIN, 0, 1 << 31, INK);
    assert_eq!(canvas.pixels(), &[9, 8, 7]);
}
