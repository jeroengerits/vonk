/// Host actions consumed before recording gameplay input.
#[derive(Debug, Clone, Copy)]
pub enum Action {
    /// Toggle timing display.
    Overlay,
    /// Toggle collision bounds.
    Collisions,
    /// Toggle spatial queries.
    Spatial,
    /// Freeze gameplay input and time.
    Pause,
    /// Resume with a fresh baseline.
    Resume,
    /// Queue one empty batch while paused.
    Step,
}
/// Host timing decision, subject to the game's own pause state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Advance {
    /// Nanoseconds for the fixed-step accumulator.
    Elapsed(u64),
    /// Exact number of ticks outside the accumulator.
    Steps(u32),
}
/// Independent presentation toggles and debugger pause state.
#[derive(Default, Debug)]
pub struct Controls {
    /// Show frame history.
    pub overlay: bool,
    /// Show contact geometry.
    pub collisions: bool,
    /// Show index cells and candidates.
    pub spatial: bool,
    paused: bool,
    steps: u32,
    reset: bool,
}
impl Controls {
    /// While true, consume gameplay events and keep handling focus and quit.
    pub fn paused(&self) -> bool {
        self.paused
    }
    /// Applies one non-repeating action in host event order.
    pub fn apply(&mut self, a: Action) {
        match a {
            Action::Overlay => self.overlay = !self.overlay,
            Action::Collisions => self.collisions = !self.collisions,
            Action::Spatial => self.spatial = !self.spatial,
            Action::Pause => self.paused = true,
            Action::Resume if self.paused => {
                self.reset = true;
                self.paused = false;
            }
            Action::Step if self.paused => self.steps = self.steps.saturating_add(1),
            _ => {}
        }
    }
    /// Drains steps and discards paused wall time, including the resume frame.
    pub fn advance(&mut self, ns: u64) -> Advance {
        if self.paused || self.steps != 0 {
            Advance::Steps(std::mem::take(&mut self.steps))
        } else if std::mem::take(&mut self.reset) {
            Advance::Elapsed(0)
        } else {
            Advance::Elapsed(ns)
        }
    }
}
