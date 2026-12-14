//! Integer micro-USD budget engine.
//!
//! All money is tracked as u64 micro-dollars (1 USD = 1_000_000 micro-USD).
//! This avoids floating-point drift and makes budget enforcement exact.

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// One US dollar in micro-units.
pub const MICRO_PER_USD: u64 = 1_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct MicroUsd(pub u64);

impl MicroUsd {
    pub fn from_usd(usd: f64) -> Self {
        Self((usd * MICRO_PER_USD as f64).round() as u64)
    }

    pub fn as_usd(self) -> f64 {
        self.0 as f64 / MICRO_PER_USD as f64
    }

    pub fn saturating_add(self, other: Self) -> Self {
        Self(self.0.saturating_add(other.0))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Budget {
    ceiling: MicroUsd,
    spent: MicroUsd,
}

#[derive(Debug, Error)]
pub enum BudgetError {
    #[error("budget exceeded: spent {spent:?} / ceiling {ceiling:?}")]
    Exceeded { spent: MicroUsd, ceiling: MicroUsd },
}

impl Budget {
    pub fn new(ceiling: MicroUsd) -> Self {
        Self {
            ceiling,
            spent: MicroUsd(0),
        }
    }

    pub fn from_usd(usd: f64) -> Self {
        Self::new(MicroUsd::from_usd(usd))
    }

    pub fn remaining(&self) -> MicroUsd {
        MicroUsd(self.ceiling.0.saturating_sub(self.spent.0))
    }

    pub fn spent(&self) -> MicroUsd {
        self.spent
    }

    pub fn ceiling(&self) -> MicroUsd {
        self.ceiling
    }

    /// Charge the budget. Returns error if the charge would exceed the ceiling.
    pub fn charge(&mut self, amount: MicroUsd) -> Result<(), BudgetError> {
        let next = self.spent.saturating_add(amount);
        if next.0 > self.ceiling.0 {
            return Err(BudgetError::Exceeded {
                spent: next,
                ceiling: self.ceiling,
            });
        }
        self.spent = next;
        Ok(())
    }

    pub fn is_exhausted(&self) -> bool {
        self.spent.0 >= self.ceiling.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_within_budget() {
        let mut b = Budget::from_usd(1.0);
        b.charge(MicroUsd::from_usd(0.4)).unwrap();
        b.charge(MicroUsd::from_usd(0.4)).unwrap();
        assert!((b.remaining().as_usd() - 0.2).abs() < 1e-6);
    }

    #[test]
    fn charge_exceeds() {
        let mut b = Budget::from_usd(0.5);
        let err = b.charge(MicroUsd::from_usd(0.6)).unwrap_err();
        matches!(err, BudgetError::Exceeded { .. });
    }
}
