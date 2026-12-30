use vonk_core::{
    ability::{Ability, AbilityState, Effect, Rejection, activate, advance},
    ecs::{Entity, World},
};

fn actor(world: &mut World) -> Entity {
    let e = world.spawn().unwrap();
    let mut state = AbilityState::default();
    state.define("mana", 6, 10).unwrap();
    state.define("health", 20, 20).unwrap();
    state.define("speed", 8, 20).unwrap();
    state.tags.insert("class.mage.fire".into());
    world.insert(e, state).unwrap();
    e
}

fn frost() -> Ability {
    Ability {
        name: "frost".into(),
        costs: [("mana".into(), 3)].into(),
        cooldown: 2,
        required: ["class.mage".into()].into(),
        blocked: ["status.stun".into()].into(),
        immune: ["immune.ice".into()].into(),
        instant: [("health".into(), -4)].into(),
        effect: Some(Effect {
            duration: 3,
            modifiers: [("speed".into(), -3)].into(),
            tags: ["status.slow.ice".into()].into(),
        }),
    }
}
fn state(w: &World, e: Entity) -> &AbilityState {
    w.get(e).unwrap()
}

#[test]
fn malformed_grants_and_duplicate_attributes_are_atomic() {
    let mut world = World::default();
    let id = actor(&mut world);
    let before = state(&world, id).clone();
    let attributes = world.get_mut::<AbilityState>(id).unwrap();
    for (name, value) in [("mana", 1), ("bad..name", 0), ("excess", 11)] {
        assert_eq!(attributes.define(name, value, 10), Err(Rejection::Invalid));
    }
    let mut spell = frost();
    spell.effect.as_mut().unwrap().duration = 0;
    assert_eq!(
        activate(&mut world, id, id, &spell),
        Err(Rejection::Invalid)
    );
    let mut spell = frost();
    spell
        .effect
        .as_mut()
        .unwrap()
        .modifiers
        .insert("absent".into(), 1);
    assert_eq!(
        activate(&mut world, id, id, &spell),
        Err(Rejection::UnknownAttribute)
    );
    assert_eq!(state(&world, id), &before);
}

#[test]
fn capacity_rejection_preserves_balances_and_expiration_order() {
    let mut world = World::default();
    let a = actor(&mut world);
    let b = actor(&mut world);
    let mut spell = frost();
    spell.costs.clear();
    spell.cooldown = 0;
    spell.instant.clear();
    let effect = spell.effect.as_mut().unwrap();
    effect.duration = 1;
    effect.modifiers.insert("speed".into(), i32::MAX);
    for i in 0..256 {
        spell.name = format!("grant{i}");
        activate(&mut world, a, b, &spell).unwrap();
    }
    assert_eq!(state(&world, b).value("speed"), Some(20));
    assert_eq!(activate(&mut world, a, b, &frost()), Err(Rejection::Full));
    assert_eq!(state(&world, a).base("mana"), Some(6));
    assert_eq!(state(&world, a).remaining("frost"), 0);
    activate(&mut world, b, a, &spell).unwrap();
    let ended = advance(&mut world);
    assert_eq!(ended.len(), 257);
    assert_eq!(ended[0].target, a);
    for (i, event) in ended[1..].iter().enumerate() {
        assert_eq!(event.target, b);
        assert_eq!(event.ability, format!("grant{i}"));
    }
    assert_eq!(state(&world, b).value("speed"), Some(8));
    activate(&mut world, a, b, &frost()).unwrap();
}

#[test]
fn schedule_ages_before_input_and_never_resurrects_a_despawned_grant() {
    use vonk_core::ecs::{Phase, Schedule};
    let mut world = World::default();
    let id = actor(&mut world);
    let mut schedule = Schedule::<Vec<Result<(), Rejection>>>::default();
    schedule.add(Phase::Simulation, move |w, log, _| {
        advance(w);
        log.push(activate(w, id, id, &frost()));
    });
    let mut log = vec![];
    for _ in 0..3 {
        assert!(schedule.run(&mut world, &mut log).is_empty());
    }
    assert_eq!(log, [Ok(()), Err(Rejection::Cooldown(1)), Ok(())]);
    world.despawn(id).unwrap();
    let fresh = actor(&mut world);
    assert!(schedule.run(&mut world, &mut log).is_empty());
    assert_eq!(log.last(), Some(&Err(Rejection::MissingState)));
    assert_eq!(state(&world, fresh).value("speed"), Some(8));
    assert!(advance(&mut world).is_empty());
}

#[test]
fn target_damage_and_overlapping_slow_expire_independently() {
    let mut w = World::default();
    let (a, b) = (actor(&mut w), actor(&mut w));
    let spell = frost();
    activate(&mut w, a, b, &spell).unwrap();
    assert_eq!(state(&w, a).value("mana"), Some(3));
    assert_eq!(state(&w, b).value("health"), Some(16));
    assert_eq!(state(&w, b).value("speed"), Some(5));
    assert!(state(&w, b).has_tag("status.slow"));
    assert!(!state(&w, b).has_tag("status.s"));
    assert!(advance(&mut w).is_empty());
    assert_eq!(activate(&mut w, a, b, &spell), Err(Rejection::Cooldown(1)));
    advance(&mut w);
    activate(&mut w, a, b, &spell).unwrap();
    assert_eq!(state(&w, b).value("speed"), Some(2));
    let ended = advance(&mut w);
    assert_eq!(ended.len(), 1);
    assert_eq!(ended[0].target, b);
    assert_eq!(ended[0].ability, "frost");
    assert_eq!(state(&w, b).value("speed"), Some(5));
    assert!(state(&w, b).has_tag("status.slow"));
    advance(&mut w);
    assert_eq!(activate(&mut w, a, b, &spell), Err(Rejection::Insufficient));
    assert_eq!(advance(&mut w).len(), 1);
    assert!(!state(&w, b).has_tag("status.slow"));
    assert_eq!(state(&w, b).value("speed"), Some(8));
    assert_eq!(state(&w, b).value("health"), Some(12));
}

#[test]
fn rejection_never_charges_or_changes_target() {
    let mut w = World::default();
    let (a, b) = (actor(&mut w), actor(&mut w));
    let mut spell = frost();
    let before = (state(&w, a).clone(), state(&w, b).clone());
    for (tag, expected) in [
        ("class", Rejection::Blocked),
        ("status", Rejection::UnknownAttribute),
    ] {
        spell.blocked = [tag.into()].into();
        spell.instant.insert("missing".into(), 1);
        assert_eq!(activate(&mut w, a, b, &spell), Err(expected));
        assert_eq!((&before.0, &before.1), (state(&w, a), state(&w, b)));
    }
    let mut spell = frost();
    spell.costs.insert("speed".into(), 9);
    assert_eq!(activate(&mut w, a, b, &spell), Err(Rejection::Insufficient));
    assert_eq!(state(&w, a), &before.0);
    spell.required.insert("class.mage.water".into());
    assert_eq!(activate(&mut w, a, b, &spell), Err(Rejection::MissingTag));
    w.get_mut::<AbilityState>(b)
        .unwrap()
        .tags
        .insert("immune.ice".into());
    assert_eq!(activate(&mut w, a, b, &frost()), Err(Rejection::Immune));
    w.despawn(b).unwrap();
    let replacement = actor(&mut w);
    assert_eq!(
        activate(&mut w, a, b, &frost()),
        Err(Rejection::MissingState)
    );
    assert_eq!(state(&w, a), &before.0);
    assert_eq!(state(&w, replacement), &before.1);
}

#[test]
fn self_cast_charges_base_before_refund_and_temporary_grants_do_not_pay_costs() {
    let mut w = World::default();
    let a = actor(&mut w);
    let mut spell = frost();
    spell.instant = [("mana".into(), 1), ("health".into(), i32::MIN)].into();
    spell.cooldown = 0;
    let effect = spell.effect.as_mut().unwrap();
    effect.duration = 1;
    effect.modifiers = [("mana".into(), i32::MAX)].into();
    effect.tags.insert("status.stun.short".into());
    activate(&mut w, a, a, &spell).unwrap();
    assert_eq!(state(&w, a).value("health"), Some(0));
    assert_eq!(state(&w, a).value("mana"), Some(10));
    assert_eq!(activate(&mut w, a, a, &spell), Err(Rejection::Blocked));
    spell.blocked.clear();
    spell.costs.insert("mana".into(), 5);
    assert_eq!(activate(&mut w, a, a, &spell), Err(Rejection::Insufficient));
    advance(&mut w);
    assert_eq!(state(&w, a).value("mana"), Some(4));
    assert_eq!(state(&w, a).remaining("frost"), 0);
}
