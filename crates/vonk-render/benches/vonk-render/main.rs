use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use vonk_render::{Canvas, Color, Rect};
#[cfg(feature = "gpu3d")]
mod gpu;
#[path = "../../tests/support/layers.rs"]
mod layers;
fn benches(c: &mut Criterion) {
    #[cfg(feature = "gpu3d")]
    gpu::benches(c);
    #[cfg(feature = "render3d")]
    raster(c);
    let blank = || Canvas::new(320, 240).unwrap();
    let canvas = blank();
    let ink = Color::rgb(10, 20, 30);
    let rect = Rect::new(-4, 8, 64, 32);
    c.bench_function("Color/rgb", |b| {
        b.iter(|| Color::rgb(black_box(10), 20, 30))
    });
    c.bench_function("Color/channels", |b| b.iter(|| black_box(ink).channels()));
    c.bench_function("Rect/new", |b| {
        b.iter(|| Rect::new(black_box(-4), 8, 64, 32))
    });
    c.bench_function("Rect/parts", |b| b.iter(|| black_box(rect).parts()));
    c.bench_function("Canvas/new", |b| {
        b.iter(|| Canvas::new(black_box(320), 240))
    });
    c.bench_function("Canvas/size", |b| b.iter(|| black_box(&canvas).size()));
    c.bench_function("Canvas/pixels", |b| b.iter(|| black_box(&canvas).pixels()));
    c.bench_function("Canvas/diamond", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.diamond(8, 32, 24, ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/cut_rect", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.cut_rect(rect, 4, ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/fill", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.fill(rect, ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/fill_translated", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.fill_translated(rect, 10, 5, ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/clear", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.clear(ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/disk", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.disk(8, 32, 24, ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/oval", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.oval(8, 32, 48, 24, ink),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Canvas/rect", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| {
                canvas.rect(-4, 8, 64, 32, ink);
            },
            criterion::BatchSize::PerIteration,
        )
    });
}
fn sprites(c: &mut Criterion) {
    use criterion::BatchSize;
    use layers::{CENTER, FRAMES, VIEW, texels};
    use vonk_render::{Atlas, Camera, Paint, Scene, Sprite, Texture};
    let rect = FRAMES[1];
    let texture = Texture::new(32, 16, texels()).unwrap();
    let sprite = Sprite::new(&texture, rect).unwrap();
    let atlas = Atlas::new(&texture, &FRAMES).unwrap();
    let camera = Camera::new(VIEW, CENTER, 2., 0.).unwrap();
    let blank = || Canvas::new(320, 240).unwrap();
    c.bench_function("Texture/new", |b| {
        b.iter_batched(
            texels,
            |data| Texture::new(32, 16, data),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Texture/rgba", |b| b.iter(|| black_box(&texture).rgba()));
    c.bench_function("Sprite/new", |b| {
        b.iter(|| Sprite::new(&texture, black_box(rect)))
    });
    c.bench_function("Sprite/source", |b| b.iter(|| black_box(sprite).source()));
    c.bench_function("Atlas/new", |b| b.iter(|| Atlas::new(&texture, &FRAMES)));
    c.bench_function("Atlas/frame", |b| b.iter(|| atlas.frame(black_box(1))));
    let dest = Rect::new(-4, 8, 32, 16);
    c.bench_function("Canvas/blit", |b| {
        b.iter_batched_ref(
            blank,
            |canvas| canvas.blit(sprite, dest),
            criterion::BatchSize::PerIteration,
        )
    });
    c.bench_function("Camera/new", |b| {
        b.iter(|| Camera::new(black_box(VIEW), CENTER, 2., 0.))
    });
    c.bench_function("Camera/viewport", |b| {
        b.iter(|| black_box(camera).viewport())
    });
    c.bench_function("Camera/screen", |b| {
        b.iter(|| camera.screen(black_box([3., 8.])))
    });
    c.bench_function("Camera/world", |b| {
        b.iter(|| camera.world(black_box([160., 144.])))
    });
    let paint = Paint::Image(sprite);
    let sprites = [atlas.frame(0).unwrap(), sprite];
    let layers = || layers::layers(sprites);
    c.bench_function("Scene/push", |b| {
        b.iter_batched_ref(
            Scene::default,
            |s| s.push(1, rect, paint),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Scene/ordered", |b| {
        b.iter_batched_ref(
            layers,
            |s| s.ordered().map(black_box).last(),
            BatchSize::SmallInput,
        )
    });
    c.bench_function("Scene/clear", |b| {
        b.iter_batched_ref(layers, Scene::clear, BatchSize::SmallInput)
    });
    c.bench_function("Scene/draw", |b| {
        b.iter_batched_ref(
            || (layers(), blank()),
            |(s, canvas)| s.draw(canvas, camera),
            BatchSize::PerIteration,
        )
    });
}
#[cfg(feature = "render3d")]
fn raster(c: &mut Criterion) {
    use criterion::BatchSize;
    use vonk_math::{Matrix4, Point3};
    use vonk_render::{Canvas3, Vertex3};
    let create = || Canvas3::new(64, 64).unwrap();
    let frame = create();
    let white = Color::rgb(255, 255, 255);
    let vertices = [(-1., 1.), (-1., -1.), (1., 1.)].map(|(x, y)| Vertex3 {
        position: Point3::new(x, y, 0.5),
        uv: [0., 0.],
    });
    c.bench_function("Canvas3/new", |b| {
        b.iter(|| Canvas3::new(black_box(64), 64))
    });
    c.bench_function("Canvas3/canvas", |b| b.iter(|| black_box(&frame).canvas()));
    c.bench_function("Canvas3/overlay", |b| {
        b.iter_batched_ref(
            create,
            |f| {
                black_box(f.overlay());
            },
            BatchSize::LargeInput,
        )
    });
    c.bench_function("Canvas3/clear", |b| {
        b.iter_batched_ref(create, |f| f.clear(white), BatchSize::LargeInput)
    });
    c.bench_function("Canvas3/triangle", |b| {
        b.iter_batched_ref(
            create,
            |f| f.triangle(Matrix4::IDENTITY, vertices, white, None),
            BatchSize::LargeInput,
        )
    });
}
criterion_group!(group, benches, sprites);
criterion_main!(group);
