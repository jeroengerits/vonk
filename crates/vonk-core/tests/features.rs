#[cfg(feature = "math")]
#[test]
fn math() {
    assert_eq!(vonk_core::math::Point2::ORIGIN.x, 0.);
}

#[cfg(feature = "geometry")]
#[test]
fn geometry_includes_math() {
    use vonk_core::{geometry::Aabb2, math::Point2};
    assert!(Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).is_some());
}

#[cfg(feature = "collision")]
#[test]
fn collision_includes_shapes() {
    use vonk_core::{collision::Query, geometry::Aabb2, math::Point2};
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    assert!(Query::default().intersects(&bounds, &bounds).unwrap());
}

#[cfg(feature = "spatial")]
#[test]
fn spatial_includes_shapes() {
    use vonk_core::{geometry::Aabb2, math::Point2, spatial::SweepAndPrune};
    let mut index = SweepAndPrune::<2>::default();
    let bounds = Aabb2::try_new(Point2::ORIGIN, Point2::new(1., 1.)).unwrap();
    index.insert(1, bounds).unwrap();
    assert!(index.overlapping_pairs().is_empty());
}

#[cfg(feature = "collection")]
#[test]
fn collection_prelude() {
    use vonk_core::collection::prelude::*;
    assert_eq!([2, 1, 2].into_iter().frequencies()[&2], 2);
}

#[cfg(feature = "string")]
#[test]
fn string_helpers() {
    assert_eq!(vonk_core::string::to_snake_case("Level One"), "level_one");
}

#[cfg(feature = "render3d")]
#[test]
fn render3d_includes_math() {
    use vonk_core::{math::Matrix4, render::Canvas3};
    let _ = Matrix4::IDENTITY;
    assert!(Canvas3::new(2, 2).is_ok());
}
#[cfg(feature = "foundation")]
#[test]
fn foundation_exports_the_six_primitives() {
    use vonk_core::{
        collection::prelude::*, id::Id, math::Point2, random::Random, string, time::FixedStep,
    };
    let _: Option<(Id<Random>, Point2)> = None;
    assert!(FixedStep::new(10, 4).is_ok());
    assert_eq!(
        ["One"].into_iter().count_by(|s| string::to_snake_case(s))["one"],
        1
    );
}

#[cfg(feature = "world")]
#[test]
fn world_supports_a_scene_with_entities() {
    use vonk_core::{
        ecs::World,
        hierarchy,
        physics::Body,
        prefab::Prefab,
        scene::{SceneStack, Transition},
        state::State,
        tilemap::Tile,
    };
    let mut scenes = SceneStack::default();
    scenes.apply(Transition::Push(World::default()), |_, _| {});
    assert!(scenes.active().is_some());
    let _ = (Prefab::default(), hierarchy::parent);
    let _: Option<State<(Body, Tile)>> = None;
}

#[cfg(feature = "audio")]
#[test]
fn standalone_mixer() {
    use vonk_core::audio::{Cue, Mixer};
    assert!(Mixer::new(1).play(Cue::Rise));
}

#[cfg(feature = "platform")]
#[test]
fn platform_drives_a_frame_without_a_mixer() {
    use vonk_core::runtime::{self, Application};
    struct Game;
    impl Application for Game {
        fn update(&mut self, _: u64) -> runtime::Result<()> {
            Ok(())
        }
    }
    assert!(!runtime::advance(&mut Game, [], 1).unwrap().quit);
}

#[cfg(feature = "full")]
#[test]
fn full_connects_runtime_audio_and_desktop() {
    use vonk_core::{audio::Mixer, runtime::Controls, window::Window};
    let _: Mixer = Controls::new(2).mixer;
    let _ = (Window::audio, vonk_core::render::Canvas3::new);
}

#[cfg(all(feature = "desktop", feature = "audio"))]
#[test]
fn desktop_forwards_playback() {
    use vonk_core::window::{AudioOutput, Window};
    let _: fn(&Window) -> &AudioOutput = Window::audio;
}

#[cfg(all(feature = "platform", feature = "audio"))]
#[test]
fn platform_forwards_audio_to_controls() {
    let _: vonk_core::audio::Mixer = vonk_core::runtime::Controls::new(1).mixer;
}

#[cfg(feature = "presentation")]
#[test]
fn presentation_exports_the_canvas() {
    assert!(vonk_core::render::Canvas::new(1, 1).is_ok());
}
