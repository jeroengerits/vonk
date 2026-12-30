use vonk_render::FilmRenderer;

const SOURCE: &str = include_str!("../tests/film.wgsl");

#[test]
fn rejects_empty_target_before_requesting_adapter() {
    assert!(FilmRenderer::new(0, 1, SOURCE).is_err());
}

#[test]
#[ignore = "requires a graphics adapter"]
fn packed_hdr_shadow_environment_and_atomic_reload() {
    let mut film = FilmRenderer::new(17, 9, SOURCE).unwrap();
    eprintln!("adapter: {}", film.adapter_name());
    assert_eq!(film.gpu_us(), None);
    let mut sky = vec![[0.; 4]; 128 * 64];
    sky[0][1] = 2.;
    sky[8191][0] = 4.;
    film.set_environment(&sky).unwrap();
    assert!(film.set_environment(&sky[..8191]).is_err());
    sky[0][0] = f32::NAN;
    assert!(film.set_environment(&sky).is_err());

    let vertices = [[-1_f32, -1.], [1., -1.], [0., 1.]]
        .map(|[x, y]| [x.to_bits(), y.to_bits(), 0.25_f32.to_bits(), 0x570000ff]);
    let mut u = [[0.; 4]; 12];
    u[11] = [0.25, 0.125, 0., 0.];
    u[0][3] = 1.;
    assert!(film.render_packed(&vertices, &[0, 1, 3], &u).is_err());
    assert!(film.render_packed(&vertices, &[0, 1], &u).is_err());
    let frame = film.render_packed(&vertices, &[0, 1, 2], &u).unwrap();
    eprintln!("GPU microseconds: {:?}", film.gpu_us());
    assert_eq!(frame.len(), 17 * 9 * 4);
    let center = 4 * (4 * 17 + 8);
    assert_eq!(&frame[center..center + 4], &[128, 0, 87, 128]);
    assert_eq!(&frame[..4], &[0, 0, 0, 255]);
    assert!(film.reload("invalid shader").is_err());
    assert!(film.reload(&SOURCE.replace("fs_post", "bad")).is_err());
    assert!(film.reload(&SOURCE.replace("12>", "13>")).is_err());
    assert_eq!(
        film.render_packed(&vertices, &[0, 1, 2], &u).unwrap(),
        frame
    );
    u[0][3] = 0.;
    let lit = film.render_packed(&vertices, &[0, 1, 2], &u).unwrap();
    assert_eq!(&lit[center..center + 4], &[128, 255, 87, 128]);
    film.reload(&SOURCE.replace("c.r * u[11].y", "1.0"))
        .unwrap();
    assert_eq!(film.render_packed(&[], &[], &u).unwrap()[0], 255);
}
