use crate::{Commands, Error, World};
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
pub struct Schedule<R>([Vec<System<R>>; 3]);
impl<R> Default for Schedule<R> {
    fn default() -> Self {
        Self(Default::default())
    }
}
impl<R> Schedule<R> {
    /// Appends a system. Use its queue for structural changes; direct edits are immediate.
    pub fn add(
        &mut self,
        phase: Phase,
        f: impl FnMut(&mut World, &mut R, &mut Commands) + 'static,
    ) {
        self.0[phase as usize].push(Box::new(f));
    }
    /// Runs one tick, flushing commands after each phase and returning all failures.
    pub fn run(&mut self, w: &mut World, r: &mut R) -> Vec<Error> {
        let mut q = Commands::default();
        let mut errors = vec![];
        for phase in &mut self.0 {
            for f in phase {
                f(w, r, &mut q);
            }
            errors.extend(q.flush(w));
        }
        errors
    }
}
