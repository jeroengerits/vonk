use vonk_debug::*;
use vonk_render::*;

#[test]
fn marker_limit_preserves_first_row_and_clips_both_edges() {
    let mut list = DrawList::new(32);
    let red = Color::rgb(255, 0, 0);
    let camera = Camera::new(Rect::new(8, 10, 250, 160), [125., 0.], 1., 0.).unwrap();
    let mut canvas = Canvas::new(320, 180).unwrap();
    for x in 0..32 {
        list.push(Shape::Marker([f64::from(x * 8), 0.]), red);
    }
    assert_eq!(list.dropped(), 0);
    for x in [0., 8.] {
        list.push(Shape::Marker([x, 12.]), red);
    }
    assert_eq!(list.dropped(), 2);
    list.draw(&mut canvas, camera);
    for (i, &pixel) in canvas.pixels().as_chunks::<3>().0.iter().enumerate() {
        let (x, y) = (i % 320, i / 320);
        let cross = (8..258).contains(&x)
            && ((y == 90 && matches!(x%8,0..=2 | 6..=7)) || (x % 8 == 0 && (88..=92).contains(&y)));
        assert_eq!(
            pixel,
            if cross { [255, 0, 0] } else { [0; 3] },
            "pixel ({x},{y})"
        );
    }
    list.clear();
    assert_eq!(list.dropped(), 0);
    canvas.clear(Color::rgb(0, 0, 0));
    list.draw(&mut canvas, camera);
    assert!(canvas.pixels().iter().all(|&b| b == 0));
    for x in 0..16 {
        list.push(Shape::Marker([f64::from(x * 8), 0.]), red);
    }
    list.push(Shape::Marker([0., 4.]), red);
    list.draw(&mut canvas, camera);
    assert_eq!(list.dropped(), 0);
    assert_eq!(
        canvas.pixels().as_chunks::<3>().0[94 * 320 + 8],
        [255, 0, 0]
    );
}
#[test]
fn query_highlights_the_selected_cell() {
    let grid = vonk_spatial::Grid2::try_new(
        [3, 1],
        vonk_math::Point2::new(8., 0.),
        2.,
        vec![false, true, false],
    )
    .unwrap();
    let cell = grid.cell(vonk_math::Point2::new(11., 1.)).unwrap();
    let mut list = DrawList::new(4);
    for i in 0..3 {
        let x = 8. + 2. * i as f64;
        list.push(Shape::Bounds([x, 0.], [x + 2., 2.]), Color::rgb(10, 10, 10));
    }
    if *grid.get(cell).unwrap() {
        list.push(
            Shape::Marker([9. + 2. * cell[0] as f64, 1.]),
            Color::rgb(255, 0, 0),
        );
    }
    let mut canvas = Canvas::new(9, 9).unwrap();
    list.draw(
        &mut canvas,
        Camera::new(Rect::new(1, 1, 7, 7), [11., 1.], 2., 0.).unwrap(),
    );
    assert_eq!(&canvas.pixels()[120..123], &[255, 0, 0]);
    assert_eq!(&canvas.pixels()[..27], &[0; 27]);
}
#[test]
fn translated_cells_and_candidate_clip() {
    let mut c = Canvas::new(5, 1).unwrap();
    let cam = Camera::new(Rect::new(1, 0, 3, 1), [10.5, 0.5], 1., 0.).unwrap();
    let mut d = DrawList::new(2);
    for shape in [
        Shape::Bounds([8., 0.], [13., 1.]),
        Shape::Marker([10., 0.]),
        Shape::Circle([10., 0.], 1.),
    ] {
        d.push(shape, Color::rgb(255, 255, 255));
    }
    d.draw(&mut c, cam);
    assert_eq!(d.dropped(), 1);
    assert_eq!(c.pixels(), [&[0; 3][..], &[255; 9], &[0; 3]].concat());
    d.clear();
    assert_eq!(d.dropped(), 0);
    c.clear(Color::rgb(0, 0, 0));
    d.draw(&mut c, cam);
    assert_eq!(c.pixels(), [0; 15]);
}
