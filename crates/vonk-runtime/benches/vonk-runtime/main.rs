use criterion::{BatchSize, Criterion, criterion_group, criterion_main};
use vonk_runtime::{Application, Event, Result, advance};
struct App(u64);
impl Application for App {
    fn update(&mut self, ns: u64) -> Result<()> {
        self.0 += ns;
        Ok(())
    }
}
fn measure(c: &mut Criterion) {
    #[cfg(feature = "gpu")]
    {
        let mut window = vonk_window::Window::new("Scene", 320, 180).unwrap();
        let mut scene = vonk_render::Scene::default();
        let mut canvas = vonk_render::Canvas::new(320, 180).unwrap();
        c.bench_function("Runtime/present_scene", |b| {
            b.iter(|| {
                vonk_runtime::present_scene(
                    &mut window,
                    &mut scene,
                    &mut canvas,
                    vonk_render::Color::rgb(0, 0, 0),
                )
                .unwrap()
            })
        });
    }
    c.bench_function("Runtime/advance", |b| {
        b.iter_batched_ref(
            || App(0),
            |app| advance(app, [Event::Focus(true)], 16_666_667).unwrap(),
            BatchSize::SmallInput,
        )
    });
}
criterion_group!(benches, measure);
criterion_main!(benches);
