use vonk_debug::*;
use vonk_render::*;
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
