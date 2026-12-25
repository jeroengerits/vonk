use crate::stream::*;

/// Outcome after reopening the original database following an uncertain append.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppendStatus {
    /// Matching input exists. Reconstruct through this revision without repeating effects.
    Committed(Revision),
    /// The original expected head still holds. Retry only with this precondition.
    Retry(Revision),
}

/// Compares an uncertain input with the exact stored batch at its original offset.
/// A different input or regressed journal is a conflict. Read errors leave the outcome unknown.
pub fn reconcile_append(
    store: &(impl StreamReader + ?Sized),
    id: StreamId,
    expected: Revision,
    input: &TickBatch,
) -> Result<AppendStatus, StoreError> {
    let actual = store.head(id)?;
    if actual == expected {
        return Ok(AppendStatus::Retry(expected));
    }
    if actual > expected {
        let next = Revision(expected.0 + 1);
        let page = store.read_range(id, expected, next)?;
        let ([stored], None) = (page.batches.as_slice(), page.next) else {
            return Err(StoreError::CorruptBatch(id, expected));
        };
        if stored == input {
            return Ok(AppendStatus::Committed(next));
        }
    }
    Err(StoreError::Conflict {
        id,
        expected,
        actual,
    })
}
