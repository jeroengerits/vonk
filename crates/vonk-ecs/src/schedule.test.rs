use vonk_ecs::*;

#[test]
fn plugin_failures_preserve_names_and_reasons() {
    assert_eq!(
        PluginError::InvalidName("ui".into()).to_string(),
        "invalid or duplicate plugin name: ui"
    );
    assert_eq!(
        PluginError::Missing("input".into()).to_string(),
        "missing plugin: input"
    );
    assert_eq!(
        PluginError::Rejected("conflict".into()).to_string(),
        "plugin rejected: conflict"
    );
}

#[test]
fn plugin_dependencies_and_failed_registration_preserve_phase_order() {
    let mut schedule = Schedule::<Vec<u32>>::default();
    assert!(schedule.register("view", &["model"], |_| panic!()).is_err());
    schedule
        .register("model", &[], |systems| {
            systems.add(Phase::Input, |_, _, q| q.spawn(5u32));
            systems.add(Phase::Simulation, |_, log, _| log.push(1));
            Ok(())
        })
        .unwrap();
    assert!(schedule.register("model", &[], |_| panic!()).is_err());
    assert!(
        schedule
            .register("view", &["model"], |systems| {
                systems.add(Phase::Simulation, |_, log, _| log.push(99));
                Err(PluginError::Rejected("bad configuration".into()))
            })
            .is_err()
    );
    schedule
        .register("view", &["model"], |systems| {
            systems.add(Phase::Simulation, |world, log, _| {
                log.extend(world.query::<u32>().map(|(_, n)| *n));
            });
            Ok(())
        })
        .unwrap();
    let mut log = vec![];
    assert!(schedule.run(&mut World::default(), &mut log).is_empty());
    assert_eq!(log, [1, 5]);
}

#[test]
fn stale_deferred_commands_cannot_change_a_reused_slot() {
    let mut world = World::default();
    let old = world.spawn().unwrap();
    world.insert(old, 1_i32).unwrap();
    let mut schedule = Schedule::<()>::default();
    schedule.add(Phase::Input, move |_, _, queue| {
        queue.despawn(old);
        queue.spawn(2_i32);
        queue.insert(old, 3_i32);
        queue.remove::<i32>(old);
        queue.despawn(old);
        queue.spawn(4_i32);
    });
    schedule.add(Phase::Input, move |w, _, _| {
        assert_eq!(w.query::<i32>().collect::<Vec<_>>(), [(old, &1)]);
    });
    schedule.add(Phase::Simulation, move |w, _, _| {
        let mut rows = w.query::<i32>();
        let (current, value) = rows.next().unwrap();
        assert_eq!(current.parts().0, old.parts().0);
        assert_ne!(current.parts().1, old.parts().1);
        assert_eq!(*value, 2);
        assert_eq!(rows.next().unwrap().1, &4);
        assert_eq!(rows.next(), None);
        assert_eq!(w.resolve(old.parts()), None);
        assert_eq!(w.get::<i32>(old), None);
    });
    assert_eq!(schedule.run(&mut world, &mut ()), [Error::Stale; 3]);
}
#[test]
fn phase_boundary_controls_visibility() {
    let mut s = Schedule::<Vec<usize>>::default();
    for phase in [Phase::Input, Phase::Input, Phase::Cleanup] {
        s.add(phase, |w, r, q| {
            r.push(w.query::<i32>().count());
            q.spawn(1);
        });
    }
    let mut r = vec![];
    assert!(s.run(&mut World::default(), &mut r).is_empty());
    assert_eq!(r, [0, 0, 2]);
}

#[path = "../tests/support/phases.rs"]
mod phases;

#[test]
fn appended_observer_runs_after_existing_systems_and_the_input_flush() {
    let mut schedule = phases::model();
    schedule.add(Phase::Simulation, phases::observe);
    let mut log = Vec::new();
    assert!(schedule.run(&mut World::default(), &mut log).is_empty());
    assert_eq!(log, [0, 1, 5]);
}

#[test]
fn dependent_view_commits_once_after_a_rejected_build() {
    let mut empty = Schedule::<Vec<u32>>::default();
    assert_eq!(
        empty.register("view", &["model"], phases::view),
        Err(PluginError::Missing("model".into()))
    );
    let mut schedule = phases::model();
    assert_eq!(
        schedule.register("view", &["model"], |systems| {
            systems.add(Phase::Cleanup, |_, log, _| log.push(99));
            Err(PluginError::Rejected("disabled".into()))
        }),
        Err(PluginError::Rejected("disabled".into()))
    );
    schedule.register("view", &["model"], phases::view).unwrap();
    assert_eq!(
        schedule.register("view", &["model"], phases::view),
        Err(PluginError::InvalidName("view".into()))
    );
    let mut world = World::default();
    let mut log = Vec::new();
    assert!(schedule.run(&mut world, &mut log).is_empty());
    assert_eq!(log, [0, 1, 5, 9]);
    log.clear();
    assert!(schedule.run(&mut world, &mut log).is_empty());
    assert_eq!(log, [1, 1, 5, 5, 9]);
}
