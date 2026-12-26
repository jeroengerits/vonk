#![doc = include_str!("../README.md")]

use std::collections::{BTreeMap, btree_map::Entry};
use std::fmt;

/// A rejected operation and the resource kind that caused it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ResourceError<K> {
    /// The kind already has a unit and capacity.
    DuplicateKind(K),
    /// The unit label is empty or entirely whitespace.
    EmptyUnit(K),
    /// The kind has no declaration in this store.
    UnknownKind(K),
    /// Consumption would leave a negative balance.
    InsufficientSupply(K),
    /// The new balance fits in `u64` but exceeds the declared limit.
    CapacityExceeded(K),
    /// Production would raise the balance above `u64::MAX`.
    Overflow(K),
}

impl<K: fmt::Debug> fmt::Display for ResourceError<K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, reason) = match self {
            Self::DuplicateKind(k) => (k, "already declared"),
            Self::EmptyUnit(k) => (k, "empty base unit"),
            Self::UnknownKind(k) => (k, "undeclared kind"),
            Self::InsufficientSupply(k) => (k, "insufficient supply"),
            Self::CapacityExceeded(k) => (k, "capacity exceeded"),
            Self::Overflow(k) => (k, "quantity overflow"),
        };
        write!(f, "resource {kind:?}: {reason}")
    }
}

impl<K: fmt::Debug> std::error::Error for ResourceError<K> {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Stock {
    unit: &'static str,
    capacity: u64,
    available: u64,
}

impl Stock {
    fn produce<K: Copy>(&mut self, kind: K, amount: u64) -> Result<(), ResourceError<K>> {
        let next = self
            .available
            .checked_add(amount)
            .ok_or(ResourceError::Overflow(kind))?;
        if next > self.capacity {
            return Err(ResourceError::CapacityExceeded(kind));
        }
        self.available = next;
        Ok(())
    }

    fn consume<K>(&mut self, kind: K, amount: u64) -> Result<(), ResourceError<K>> {
        self.available = self
            .available
            .checked_sub(amount)
            .ok_or(ResourceError::InsufficientSupply(kind))?;
        Ok(())
    }
}

/// Independent balances keyed by a caller-defined resource kind, typically an enum.
///
/// Every operation leaves the store unchanged on error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResourceStore<K> {
    stock: BTreeMap<K, Stock>,
}

impl<K> Default for ResourceStore<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K> ResourceStore<K> {
    /// Creates an empty store with no declared kinds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            stock: BTreeMap::new(),
        }
    }
}

impl<K: Copy + Ord> ResourceStore<K> {
    /// Declares an initially empty kind with a fixed base unit and inclusive capacity.
    ///
    /// # Errors
    ///
    /// Returns [`ResourceError::EmptyUnit`] for a blank label, then checks for
    /// [`ResourceError::DuplicateKind`] even if the declaration is identical.
    pub fn declare(
        &mut self,
        kind: K,
        unit: &'static str,
        capacity: u64,
    ) -> Result<(), ResourceError<K>> {
        if unit.trim().is_empty() {
            return Err(ResourceError::EmptyUnit(kind));
        }
        let Entry::Vacant(entry) = self.stock.entry(kind) else {
            return Err(ResourceError::DuplicateKind(kind));
        };
        entry.insert(Stock {
            unit,
            capacity,
            available: 0,
        });
        Ok(())
    }

    /// Returns the original base unit label, or `None` for an undeclared kind.
    #[must_use]
    pub fn unit(&self, kind: K) -> Option<&'static str> {
        self.stock.get(&kind).map(|s| s.unit)
    }

    /// Returns the total limit in base units, or `None` for an undeclared kind.
    #[must_use]
    pub fn capacity(&self, kind: K) -> Option<u64> {
        self.stock.get(&kind).map(|s| s.capacity)
    }

    /// Returns the quantity ready to consume, or `None` for an undeclared kind.
    #[must_use]
    pub fn available(&self, kind: K) -> Option<u64> {
        self.stock.get(&kind).map(|s| s.available)
    }

    /// Adds the full amount in base units.
    ///
    /// # Errors
    ///
    /// Returns [`ResourceError::UnknownKind`] for undeclared kinds,
    /// [`ResourceError::Overflow`] if the sum exceeds `u64::MAX`, or
    /// [`ResourceError::CapacityExceeded`] if a representable sum exceeds capacity.
    pub fn produce(&mut self, kind: K, amount: u64) -> Result<(), ResourceError<K>> {
        self.stock
            .get_mut(&kind)
            .ok_or(ResourceError::UnknownKind(kind))?
            .produce(kind, amount)
    }

    /// Removes the full amount in base units, allowing exact exhaustion.
    ///
    /// # Errors
    ///
    /// Returns [`ResourceError::UnknownKind`] for undeclared kinds or
    /// [`ResourceError::InsufficientSupply`] if the amount exceeds available stock.
    pub fn consume(&mut self, kind: K, amount: u64) -> Result<(), ResourceError<K>> {
        self.stock
            .get_mut(&kind)
            .ok_or(ResourceError::UnknownKind(kind))?
            .consume(kind, amount)
    }

    /// Consumes all inputs and produces all outputs as one atomic conversion.
    ///
    /// Each `(kind, amount)` uses that kind's base unit. Both slices may be
    /// empty. Repeated entries see all earlier changes, so consuming a kind
    /// frees capacity for later output of that kind.
    ///
    /// # Errors
    ///
    /// Returns the first [`Self::consume`] or [`Self::produce`] error in slice
    /// order, inputs first. No balances change unless every entry succeeds.
    pub fn convert(
        &mut self,
        inputs: &[(K, u64)],
        outputs: &[(K, u64)],
    ) -> Result<(), ResourceError<K>> {
        let mut pending = BTreeMap::new();
        for &(kind, amount) in inputs {
            self.stage(&mut pending, kind)?.consume(kind, amount)?;
        }
        for &(kind, amount) in outputs {
            self.stage(&mut pending, kind)?.produce(kind, amount)?;
        }
        self.stock.extend(pending);
        Ok(())
    }

    fn stage<'a>(
        &self,
        pending: &'a mut BTreeMap<K, Stock>,
        kind: K,
    ) -> Result<&'a mut Stock, ResourceError<K>> {
        Ok(match pending.entry(kind) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(
                *self
                    .stock
                    .get(&kind)
                    .ok_or(ResourceError::UnknownKind(kind))?,
            ),
        })
    }
}
