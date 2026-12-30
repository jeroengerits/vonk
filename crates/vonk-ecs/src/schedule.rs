use crate::{Commands, Error, World};
use std::{collections::BTreeSet, fmt};

/// A plugin could not be installed into a schedule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginError {
    /// The name is empty or already registered.
    InvalidName(String),
    /// A prerequisite has not yet been registered.
    Missing(String),
    /// The plugin rejected its configuration.
    Rejected(String),
}

impl fmt::Display for PluginError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(name) => write!(f, "invalid or duplicate plugin name: {name}"),
            Self::Missing(name) => write!(f, "missing plugin: {name}"),
            Self::Rejected(reason) => write!(f, "plugin rejected: {reason}"),
        }
    }
}
impl std::error::Error for PluginError {}
/// Fixed order within one simulation tick.
#[derive(Clone, Copy, Debug)]
pub enum Phase {
    /// Translate the current command batch.
    Input,
    /// Apply game rules.
    Simulation,
    /// Resolve end-of-tick changes.
    Cleanup,
}
type System<R> = Box<dyn FnMut(&mut World, &mut R, &mut Commands)>;
/// Ordered systems sharing game-owned resources, including tick data.
pub struct Schedule<R> {
    phases: [Vec<System<R>>; 3],
    plugins: BTreeSet<String>,
}
impl<R> Default for Schedule<R> {
    fn default() -> Self {
        Self {
            phases: Default::default(),
            plugins: BTreeSet::new(),
        }
    }
}
impl<R> Schedule<R> {
    /// Installs a named set of systems after its prerequisites, preserving order within each phase.
    ///
    /// The builder receives an empty schedule with the existing names reserved.
    /// Register dependencies first. External builder side effects cannot be undone.
    ///
    /// # Errors
    /// Invalid names, missing dependencies and builder errors leave this schedule unchanged.
    pub fn register(
        &mut self,
        name: &str,
        requires: &[&str],
        build: impl FnOnce(&mut Self) -> Result<(), PluginError>,
    ) -> Result<(), PluginError> {
        if name.trim().is_empty() || self.plugins.contains(name) {
            return Err(PluginError::InvalidName(name.into()));
        }
        for &required in requires {
            if !self.plugins.contains(required) {
                return Err(PluginError::Missing(required.into()));
            }
        }
        let mut staged = Self {
            plugins: self.plugins.clone(),
            ..Self::default()
        };
        staged.plugins.insert(name.into());
        build(&mut staged)?;
        for (phase, additions) in self.phases.iter_mut().zip(staged.phases) {
            phase.extend(additions);
        }
        self.plugins.extend(staged.plugins);
        self.plugins.insert(name.into());
        Ok(())
    }
    /// Appends a system. Use its queue for structural changes; direct edits are immediate.
    pub fn add(
        &mut self,
        phase: Phase,
        f: impl FnMut(&mut World, &mut R, &mut Commands) + 'static,
    ) {
        self.phases[phase as usize].push(Box::new(f));
    }
    /// Runs one tick, flushing commands after each phase and returning all failures.
    pub fn run(&mut self, w: &mut World, r: &mut R) -> Vec<Error> {
        let mut q = Commands::default();
        let mut errors = vec![];
        for phase in &mut self.phases {
            for f in phase {
                f(w, r, &mut q);
            }
            errors.extend(q.flush(w));
        }
        errors
    }
}
