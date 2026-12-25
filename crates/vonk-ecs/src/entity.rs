use vonk_id::Handle;
pub(crate) enum Kind {}
/// World-local identity. Restoring a snapshot creates a new ownership domain.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Entity(pub(crate) u64, pub(crate) Handle<Kind>);
impl Entity {
    /// Portable slot and generation. Store alongside the corresponding world snapshot.
    pub fn parts(self) -> (u32, u32) {
        (self.1.slot(), self.1.generation())
    }
    pub(crate) fn index(self) -> usize {
        self.1.slot() as usize
    }
}
