mod session;

use session::{Recording, play, restore};
use vonk_core::{collection::CollectionExt, string::format_named};

#[cfg(all(feature = "collision", feature = "spatial"))]
fn check_collision() -> Result<(), Box<dyn std::error::Error>> {
    use vonk_core::{
        collision::Query, geometry::Aabb2, id::IdGenerator, math::Point2, spatial::SweepAndPrune,
    };
    struct Body;
    let mut ids = IdGenerator::<Body>::default();
    let a = ids.issue().unwrap();
    let b = ids.issue().unwrap();
    let left = Aabb2::try_new(Point2::ORIGIN, Point2::new(2., 2.)).unwrap();
    let right = Aabb2::try_new(Point2::new(1., 1.), Point2::new(3., 3.)).unwrap();
    let mut index = SweepAndPrune::<2>::default();
    index.insert(a.get(), left)?;
    index.insert(b.get(), right)?;
    assert_eq!(index.overlapping_pairs(), [(a.get(), b.get())]);
    assert!(Query::default().intersects(&left, &right)?);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(all(feature = "collision", feature = "spatial"))]
    check_collision()?;
    let game = Recording::demo();
    let ticks = game.ticks(&[10, 5, 25])?;
    let live = play(&game, None, ticks.len(), true)?;
    let first = play(&game, None, 1, true)?;
    let snapshot = game.snapshot(&first.state)?;
    let replay = game.encode()?;
    let mut active = first.state;
    restore(&mut active, &replay, &snapshot, ticks.len())?;
    assert_eq!(active, live.state);
    let saved = Recording::decode(&replay)?;
    let reconstructed = play(&saved, None, ticks.len(), false)?;
    assert_eq!(live.trace, reconstructed.trace);
    assert_eq!((live.effects, reconstructed.effects), (3, 0));
    let counts = live.trace.iter().count_by(|fact| fact.step.tick);
    assert_eq!(counts[&121], 2);
    assert_eq!(counts[&123], 1);
    println!(
        "{}",
        format_named(
            "Restored balance: {n}",
            &[("n", &active.remaining.to_string())]
        )
    );
    Ok(())
}
