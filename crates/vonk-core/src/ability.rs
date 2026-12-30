//! Fixed-tick gameplay abilities for ECS entities.
//!
//! Call [`advance`] once at the beginning of each simulation tick, then
//! [`activate`] in recorded command order. Ability definitions belong to the
//! game; changing their meaning requires a matching replay rules revision.
//!
//! ```
//! use vonk_core::{ability::{Ability, AbilityState, activate}, ecs::World};
//! let mut world = World::default();
//! let entity = world.spawn()?;
//! let mut actor = AbilityState::default();
//! actor.define("energy", 5, 10)?;
//! world.insert(entity, actor)?;
//! let dash = Ability {
//!     name: "dash".into(), costs: [("energy".into(), 2)].into(),
//!     cooldown: 12, ..Default::default()
//! };
//! activate(&mut world, entity, entity, &dash)?;
//! assert_eq!(world.get::<AbilityState>(entity).unwrap().value("energy"), Some(3));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
use crate::ecs::{Entity, World};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt,
};

/// Reusable game-authored definition. Names identify shared cooldowns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ability {
    /// Nonempty, case-sensitive cooldown key.
    pub name: String,
    /// Amounts debited from the caster's unmodified attributes.
    pub costs: BTreeMap<String, u32>,
    /// Ticks before reuse; zero permits another cast immediately.
    pub cooldown: u32,
    /// All of these tags must be present on the caster.
    pub required: BTreeSet<String>,
    /// Any matching caster tag prevents use.
    pub blocked: BTreeSet<String>,
    /// Any matching target tag prevents use.
    pub immune: BTreeSet<String>,
    /// Permanent target attribute changes after payment, clamped to each capacity.
    pub instant: BTreeMap<String, i32>,
    /// Optional independent timed instance on the target.
    pub effect: Option<Effect>,
}

/// Additive modifiers and temporary tags. Each application expires independently.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Effect {
    /// Positive duration in simulation ticks.
    pub duration: u32,
    /// Signed changes summed before clamping. Base values are preserved.
    pub modifiers: BTreeMap<String, i32>,
    /// Tags granted while this instance is active.
    pub tags: BTreeSet<String>,
}

/// A failed definition or activation leaves the world unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    /// Stale handle or absent ability component.
    MissingState,
    /// Invalid name, duplicate attribute, initial value above capacity or zero duration.
    Invalid,
    /// A referenced attribute is absent.
    UnknownAttribute,
    /// A required caster tag is absent.
    MissingTag,
    /// A caster status prevents this action.
    Blocked,
    /// The target is protected.
    Immune,
    /// Remaining ticks until the named ability can be used again.
    Cooldown(u32),
    /// At least one cost exceeds the available base balance.
    Insufficient,
    /// The target already has 256 active effects.
    Full,
}
impl fmt::Display for Rejection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingState => f.write_str("missing ability state"),
            Self::Invalid => f.write_str("invalid ability or attribute definition"),
            Self::UnknownAttribute => f.write_str("unknown attribute"),
            Self::MissingTag => f.write_str("missing required tag"),
            Self::Blocked => f.write_str("caster blocked"),
            Self::Immune => f.write_str("target immune"),
            Self::Cooldown(n) => write!(f, "cooldown: {n} ticks remaining"),
            Self::Insufficient => f.write_str("insufficient resources"),
            Self::Full => f.write_str("active effect limit reached"),
        }
    }
}
impl std::error::Error for Rejection {}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Attribute {
    base: u32,
    cap: u32,
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Active {
    ability: String,
    effect: Effect,
}

/// ECS component containing balances, tags, cooldowns and active effects.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AbilityState {
    /// Persistent tags, independent of temporary grants.
    pub tags: BTreeSet<String>,
    attributes: BTreeMap<String, Attribute>,
    cooldowns: BTreeMap<String, u32>,
    effects: Vec<Active>,
}

fn valid(name: &str) -> bool {
    !name
        .split('.')
        .any(|part| part.trim().is_empty() || part.chars().any(char::is_control))
}

impl AbilityState {
    /// Defines a nonnegative attribute with an inclusive upper bound.
    ///
    /// # Errors
    /// Returns [`Rejection::Invalid`] for empty name segments, duplicates or `base > cap`.
    pub fn define(&mut self, name: &str, base: u32, cap: u32) -> Result<(), Rejection> {
        if !valid(name) || base > cap || self.attributes.contains_key(name) {
            return Err(Rejection::Invalid);
        }
        self.attributes.insert(name.into(), Attribute { base, cap });
        Ok(())
    }
    /// Returns the spendable amount before timed modifiers.
    pub fn base(&self, name: &str) -> Option<u32> {
        Some(self.attributes.get(name)?.base)
    }
    /// Returns the effective amount after summing and clamping active modifiers.
    pub fn value(&self, name: &str) -> Option<u32> {
        let attr = self.attributes.get(name)?;
        let delta: i64 = self
            .effects
            .iter()
            .filter_map(|a| a.effect.modifiers.get(name))
            .map(|&v| i64::from(v))
            .sum();
        u32::try_from((i64::from(attr.base) + delta).clamp(0, i64::from(attr.cap))).ok()
    }
    /// Matches a tag or its descendants at dot boundaries, case sensitively.
    pub fn has_tag(&self, name: &str) -> bool {
        valid(name)
            && self
                .tags
                .iter()
                .chain(self.effects.iter().flat_map(|a| &a.effect.tags))
                .any(|tag| {
                    tag == name
                        || tag
                            .strip_prefix(name)
                            .is_some_and(|tail| tail.starts_with('.'))
                })
    }
    /// Returns ticks remaining on a shared cooldown, or zero when ready.
    pub fn remaining(&self, name: &str) -> u32 {
        self.cooldowns.get(name).copied().unwrap_or(0)
    }
}

/// One timed instance expired on this tick.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expired {
    /// Live recipient at expiration.
    pub target: Entity,
    /// Name captured at activation.
    pub ability: String,
}

/// Checks both participants, charges costs and applies the ability atomically.
///
/// The caller controls which definitions a caster may use. A self-cast
/// spends resources before applying instant changes. Repeated timed grants stack.
///
/// # Errors
/// Returns [`Rejection`] for invalid definitions, missing components or
/// attributes, denied tags, cooldowns, insufficient funds or full effect slots.
pub fn activate(
    world: &mut World,
    caster: Entity,
    target: Entity,
    skill: &Ability,
) -> Result<(), Rejection> {
    let source = world
        .get::<AbilityState>(caster)
        .ok_or(Rejection::MissingState)?;
    let recipient = world
        .get::<AbilityState>(target)
        .ok_or(Rejection::MissingState)?;
    if !valid(&skill.name)
        || !skill
            .required
            .iter()
            .chain(&skill.blocked)
            .chain(&skill.immune)
            .all(|s| valid(s))
        || skill
            .effect
            .as_ref()
            .is_some_and(|e| e.duration == 0 || !e.tags.iter().all(|s| valid(s)))
    {
        return Err(Rejection::Invalid);
    }
    if !skill.required.iter().all(|s| source.has_tag(s)) {
        return Err(Rejection::MissingTag);
    }
    if skill.blocked.iter().any(|s| source.has_tag(s)) {
        return Err(Rejection::Blocked);
    }
    if skill.immune.iter().any(|s| recipient.has_tag(s)) {
        return Err(Rejection::Immune);
    }
    let remaining = source.remaining(&skill.name);
    if remaining > 0 {
        return Err(Rejection::Cooldown(remaining));
    }
    for (name, cost) in &skill.costs {
        if source.base(name).ok_or(Rejection::UnknownAttribute)? < *cost {
            return Err(Rejection::Insufficient);
        }
    }
    if skill.effect.is_some() && recipient.effects.len() >= 256 {
        return Err(Rejection::Full);
    }
    for name in skill
        .instant
        .keys()
        .chain(skill.effect.iter().flat_map(|e| e.modifiers.keys()))
    {
        if !recipient.attributes.contains_key(name) {
            return Err(Rejection::UnknownAttribute);
        }
    }
    // Both handles and every attribute key were checked above. No structural
    // edits or callbacks can invalidate them between payment and application.
    let paid = world
        .get_mut::<AbilityState>(caster)
        .ok_or(Rejection::MissingState)?;
    for (name, cost) in &skill.costs {
        if let Some(balance) = paid.attributes.get_mut(name) {
            balance.base -= cost;
        }
    }
    if skill.cooldown > 0 {
        paid.cooldowns.insert(skill.name.clone(), skill.cooldown);
    }
    let result = world
        .get_mut::<AbilityState>(target)
        .ok_or(Rejection::MissingState)?;
    for (name, amount) in &skill.instant {
        if let Some(attr) = result.attributes.get_mut(name) {
            attr.base = attr.base.saturating_add_signed(*amount).min(attr.cap);
        }
    }
    if let Some(effect) = &skill.effect {
        result.effects.push(Active {
            ability: skill.name.clone(),
            effect: effect.clone(),
        });
    }
    Ok(())
}

/// Ages all cooldowns and effects by one tick in ECS slot and application order.
///
/// Apply once before each tick's commands. A grant made on tick `t` with
/// duration `n` expires before commands on tick `t + n`.
pub fn advance(world: &mut World) -> Vec<Expired> {
    let ids: Vec<_> = world
        .query::<AbilityState>()
        .filter(|(_, state)| !state.effects.is_empty() || !state.cooldowns.is_empty())
        .map(|(e, _)| e)
        .collect();
    let mut expired = Vec::new();
    for target in ids {
        let Some(state) = world.get_mut::<AbilityState>(target) else {
            continue;
        };
        state.cooldowns.retain(|_, ticks| {
            *ticks -= 1;
            *ticks != 0
        });
        state.effects.retain_mut(|a| {
            a.effect.duration -= 1;
            if a.effect.duration == 0 {
                expired.push(Expired {
                    target,
                    ability: std::mem::take(&mut a.ability),
                });
                false
            } else {
                true
            }
        });
    }
    expired
}
