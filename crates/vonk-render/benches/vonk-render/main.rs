use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_render::{Canvas, Color, Rect};

fn frame() -> Canvas {
    Canvas::new(320, 240).unwrap()
}

fn measure(c: &mut Criterion) {
    use vonk_render::{Atlas, Camera, Paint, Scene, Sprite, Texture};
    let rect = Rect::new(0, 0, 16, 16);
    let tex = Texture::new(16, 16, vec![128; 1024]).unwrap();
    let sprite = Sprite::new(&tex, rect).unwrap();
    let atlas = Atlas::new(&tex, &[rect]).unwrap();
    let cam = Camera::new(rect, [8., 8.], 1., 0.).unwrap();
    let scene = || {
        let mut s = Scene::default();
        s.push(1, rect, Paint::Image(sprite));
        s.push(0, rect, Paint::Solid(Color::rgb(1, 2, 3)));
        s
    };
    macro_rules! read {
        ($name:literal,$expr:expr) => {
            c.bench_function($name, |b| b.iter(|| black_box($expr)));
        };
    }
    c.bench_function("Texture/new", |b| {
        b.iter_batched(
            || vec![128; 1024],
            |v| Texture::new(16, 16, v),
            BatchSize::SmallInput,
        )
    });
    read!("Texture/rgba", black_box(&tex).rgba());
    read!("Sprite/new", Sprite::new(&tex, black_box(rect)));
    read!("Sprite/source", black_box(sprite).source());
    read!("Atlas/new", Atlas::new(&tex, black_box(&[rect])));
    read!("Atlas/frame", atlas.frame(black_box(0)));
    read!("Camera/new", Camera::new(rect, [8., 8.], 1., black_box(0.)));
    read!("Camera/viewport", black_box(cam).viewport());
    read!("Camera/screen", cam.screen(black_box([3., 2.])));
    read!("Camera/world", cam.world(black_box([3., 2.])));
    read!("Color/channels", black_box(Color::rgb(1, 2, 3)).channels());
    read!("Rect/parts", black_box(rect).parts());
    let canvas = frame();
    read!("Canvas/size", black_box(&canvas).size());
    c.bench_function("Canvas/blit", |b| {
        b.iter_batched_ref(frame, |f| f.blit(sprite, rect), BatchSize::LargeInput)
    });
    c.bench_function("Scene/push", |b| {
        b.iter_batched_ref(
            Scene::default,
            |s| s.push(1, rect, Paint::Image(sprite)),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Scene/ordered", |b| {
        b.iter_batched_ref(scene, |s| s.ordered().count(), BatchSize::SmallInput)
    });
    c.bench_function("Scene/clear", |b| {
        b.iter_batched_ref(scene, |s| s.clear(), BatchSize::SmallInput)
    });
    c.bench_function("Scene/draw", |b| {
        b.iter_batched_ref(
            || (scene(), frame()),
            |(s, f)| s.draw(f, cam),
            BatchSize::LargeInput,
        )
    });
    let ink = Color::rgb(4, 5, 6);
    c.bench_function("Canvas/diamond", |b| {
        b.iter_batched_ref(frame, |f| f.diamond(12, 10, 8, ink), BatchSize::LargeInput)
    });
    c.bench_function("Canvas/cut_rect", |b| {
        b.iter_batched_ref(
            frame,
            |f| f.cut_rect(Rect::new(2, 2, 100, 50), 4, ink),
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Color/rgb", |b| {
        b.iter(|| Color::rgb(black_box(255), black_box(128), black_box(64)))
    });
    c.bench_function("Rect/new", |b| {
        b.iter(|| Rect::new(black_box(3), black_box(-4), black_box(16), black_box(16)))
    });
    c.bench_function("Canvas/new", |b| {
        b.iter(|| Canvas::new(black_box(320), black_box(240)))
    });
    let canvas = frame();
    c.bench_function("Canvas/pixels", |b| b.iter(|| black_box(&canvas).pixels()));
    let color = Color::rgb(255, 128, 64);
    let tile = Rect::new(20, 32, 16, 16);
    c.bench_function("Canvas/clear", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| {
                canvas.clear(black_box(color));
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Canvas/fill", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| {
                canvas.fill(black_box(tile), black_box(color));
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Canvas/fill_translated/clipped", |b| {
        b.iter_batched_ref(
            frame,
            |canvas| {
                canvas.fill_translated(black_box(tile), -24, -36, black_box(color));
                black_box(canvas);
            },
            BatchSize::LargeInput,
        )
    });
}

criterion_group!(benches, measure);
criterion_main!(benches);
