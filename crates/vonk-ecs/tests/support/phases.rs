use vonk_ecs::{Commands, Phase, PluginError, Schedule, World};

pub fn model() -> Schedule<Vec<u32>> {
    let mut schedule = Schedule::<Vec<u32>>::default();
    schedule
        .register("model", &[], |systems| {
            systems.add(Phase::Input, |_, _, queue| queue.spawn(5u32));
            systems.add(Phase::Input, |world, log, _| {
                log.push(world.query::<u32>().count() as u32);
            });
            systems.add(Phase::Simulation, |_, log, _| log.push(1));
            Ok(())
        })
        .unwrap();
    schedule
}

pub fn observe(world: &mut World, log: &mut Vec<u32>, _: &mut Commands) {
    log.extend(world.query::<u32>().map(|(_, value)| *value));
}

pub fn view(systems: &mut Schedule<Vec<u32>>) -> Result<(), PluginError> {
    systems.add(Phase::Simulation, observe);
    systems.add(Phase::Cleanup, |_, log, _| log.push(9));
    Ok(())
}
