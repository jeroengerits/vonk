use vonk_render::*;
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
