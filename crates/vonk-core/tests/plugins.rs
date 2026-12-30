use vonk_core::ecs::{Phase, Schedule, World};

#[test]
fn plugin_runs_on_minimal_ecs() {
    let mut schedule = Schedule::<u32>::default();
    schedule
        .register("clock", &[], |systems| {
            systems.add(Phase::Simulation, |_, tick, _| *tick += 1);
            Ok(())
        })
        .unwrap();
    let mut tick = 0;
    assert!(schedule.run(&mut World::default(), &mut tick).is_empty());
    assert_eq!(tick, 1);
}

#[cfg(feature = "tasks")]
#[test]
fn worker_results_enter_the_world_at_a_phase_boundary() {
    use vonk_core::ecs::Tasks;
    let mut jobs = Tasks::<u32>::new(2, 2).unwrap();
    let mut schedule = Schedule::<Tasks<u32>>::default();
    schedule
        .register("produce", &[], |systems| {
            systems.add(Phase::Input, |_, jobs, _| {
                jobs.submit(|| 6 * 7).unwrap();
                jobs.submit(|| 2 * 3).unwrap();
            });
            Ok(())
        })
        .unwrap();
    schedule
        .register("apply", &["produce"], |systems| {
            systems.add(Phase::Simulation, |world, jobs, commands| {
                while let Some(value) = jobs.wait_next().unwrap() {
                    commands.spawn(value);
                }
                assert_eq!(world.query::<u32>().count(), 0);
            });
            systems.add(Phase::Cleanup, |world, _, _| {
                assert_eq!(
                    world.query::<u32>().map(|(_, n)| *n).collect::<Vec<_>>(),
                    [42, 6]
                );
            });
            Ok(())
        })
        .unwrap();
    assert!(schedule.run(&mut World::default(), &mut jobs).is_empty());
}
