use vonk_render::*;

#[path = "../tests/support/layers.rs"]
mod layers;

#[test]
fn adjacent_frames_keep_their_source_and_clip_the_destination() {
    use layers::{FRAMES, texels};
    let bytes = texels();
    let texture = Texture::new(32, 16, bytes).unwrap();
    assert!(Texture::new(32, 16, vec![0; 2047]).is_none());
    let (w, h, rgba) = texture.rgba();
    assert_eq!((w, h, rgba.len()), (32, 16, 2048));
    for row in rgba.as_chunks::<128>().0 {
        assert_eq!(&row[..64], [255, 0, 0, 128].repeat(16));
        assert_eq!(&row[64..], [0, 0, 255, 128].repeat(16));
    }
    let invalid = Rect::new(17, 0, 16, 16);
    assert!(Sprite::new(&texture, invalid).is_none());
    assert!(Atlas::new(&texture, &[FRAMES[0], invalid]).is_none());
    let atlas = Atlas::new(&texture, &FRAMES).unwrap();
    assert!(atlas.frame(2).is_none());
    assert_eq!(atlas.frame(0).unwrap().source().1, Rect::new(0, 0, 16, 16));
    let sprite = Sprite::new(&texture, FRAMES[1]).unwrap();
    for frame in [sprite, atlas.frame(1).unwrap()] {
        let (source, rect) = frame.source();
        assert!(std::ptr::eq(source, &texture));
        assert_eq!(rect.parts(), (16, 0, 16, 16));
    }
    let mut canvas = Canvas::new(320, 240).unwrap();
    canvas.blit(sprite, Rect::new(-4, 8, 32, 16));
    for (i, &pixel) in canvas.pixels().as_chunks::<3>().0.iter().enumerate() {
        let covered = i % 320 < 28 && (8..24).contains(&(i / 320));
        assert_eq!(pixel, if covered { [0, 0, 128] } else { [0; 3] });
    }
}

#[test]
fn reverse_layers_blend_in_world_order_and_clear_for_reuse() {
    use layers::{CENTER, FRAMES, VIEW, texels};
    let camera = Camera::new(VIEW, CENTER, 2., 0.).unwrap();
    assert!(Camera::new(VIEW, CENTER, 0., 0.).is_none());
    assert_eq!(camera.viewport().parts(), (0, 0, 320, 240));
    assert_eq!(camera.screen([3., 8.]), [160., 144.]);
    assert_eq!(camera.world([160., 144.]), [3., 8.]);
    assert_eq!(camera.screen([0., 0.]), [154., 128.]);
    let texture = Texture::new(32, 16, texels()).unwrap();
    let atlas = Atlas::new(&texture, &FRAMES).unwrap();
    let sprites = FRAMES.map(|r| Sprite::new(&texture, r).unwrap());
    let mut scene = layers::layers(sprites);
    let commands: Vec<_> = scene.ordered().collect();
    assert_eq!(commands.len(), 8);
    for (i, (dest, paint)) in commands.into_iter().enumerate() {
        assert_eq!(dest.parts(), (8 * i as i32, 0, 16, 16));
        let Paint::Image(sprite) = paint else {
            panic!("expected a sprite")
        };
        assert_eq!(sprite.source().1, FRAMES[i % 2]);
    }
    let mut canvas = Canvas::new(320, 240).unwrap();
    layers::layers(sprites).draw(&mut canvas, camera);
    let pixel = |x: usize, y: usize| {
        let i = (320 * y + x) * 3;
        &canvas.pixels()[i..i + 3]
    };
    assert_eq!(pixel(153, 128), [0; 3]);
    assert_eq!(pixel(154, 128), [128, 0, 0]);
    assert_eq!(pixel(170, 128), [64, 0, 128]);
    assert_eq!(pixel(186, 128), [128, 0, 64]);
    assert_eq!(pixel(297, 159), [0, 0, 128]);
    assert_eq!(pixel(298, 159), [0; 3]);
    assert_eq!(pixel(154, 160), [0; 3]);
    scene.clear();
    assert!(scene.ordered().next().is_none());
    scene.push(1, FRAMES[1], Paint::Image(atlas.frame(1).unwrap()));
    assert_eq!(
        scene.ordered().map(|(r, _)| r).collect::<Vec<_>>(),
        [FRAMES[1]]
    );
}
#[test]
fn translucent_order_and_fixed_hud() {
    let mut c = Canvas::new(3, 2).unwrap();
    let t = Texture::new(2, 1, vec![255, 0, 0, 128, 0, 0, 255, 128]).unwrap();
    let a = Atlas::new(&t, &[Rect::new(0, 0, 1, 1), Rect::new(1, 0, 1, 1)]).unwrap();
    for (order, expected) in [([0, 1], [64, 0, 128]), ([1, 0], [128, 0, 64])] {
        let mut scene = Scene::default();
        for i in order {
            scene.push(
                0,
                Rect::new(-8, -8, 16, 16),
                Paint::Image(a.frame(i).unwrap()),
            );
        }
        c.clear(Color::rgb(0, 0, 0));
        scene.draw(
            &mut c,
            Camera::new(
                Rect::new(0, 1, 3, 1),
                [order[0] as f64, 0.],
                0.5,
                std::f64::consts::FRAC_PI_2,
            )
            .unwrap(),
        );
        c.fill(Rect::new(0, 0, 3, 1), Color::rgb(7, 8, 9));
        assert_eq!(&c.pixels()[..9], [7, 8, 9].repeat(3));
        assert_eq!(&c.pixels()[9..], expected.repeat(3));
    }
}
#[test]
fn stable_layers_and_viewport() {
    let t = Texture::new(1, 1, vec![255, 0, 0, 128]).unwrap();
    let r = Rect::new(0, 0, 1, 1);
    let s = Sprite::new(&t, r).unwrap();
    let camera = Camera::new(Rect::new(1, 0, 1, 1), [0.5; 2], 1., 0.).unwrap();
    let mut c = Canvas::new(2, 1).unwrap();
    let mut q = Scene::default();
    for reverse in [false, true] {
        let mut commands = [Paint::Solid(Color::rgb(0, 0, 255)), Paint::Image(s)];
        if reverse {
            commands.reverse();
        }
        for p in commands {
            q.push(2, r, p);
        }
        q.push(
            1,
            Rect::new(-10, -10, 20, 20),
            Paint::Solid(Color::rgb(255, 255, 255)),
        );
        q.push(3, Rect::new(i32::MAX, 0, 2, 2), Paint::Image(s));
        q.draw(&mut c, camera);
        assert_eq!(&c.pixels()[..3], &[0; 3]);
        assert_eq!(
            &c.pixels()[3..],
            if reverse {
                &[0, 0, 255]
            } else {
                &[128, 0, 127]
            }
        );
        q.clear();
        assert_eq!(q.ordered().count(), 0);
    }
}
