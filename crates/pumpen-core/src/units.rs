//! Weight and level newtypes. Owned by task #19.
//!
//! The compiler keeps them apart; there is no conversion and no arithmetic between them.
//!
//! ```compile_fail
//! use pumpen_core::units::{Grams, Level};
//! let _ = Grams::new(1) + Level::new(1);
//! ```
//!
//! ```compile_fail
//! use pumpen_core::units::{Grams, Level};
//! let _: Grams = Level::new(1).into();
//! ```

use serde::{Deserialize, Serialize};

/// A weight in integer grams (ADR 0005).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Grams(u32);

impl Grams {
    pub const fn new(grams: u32) -> Self {
        Self(grams)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

/// A whole-number machine level (ADR 0005).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Level(u32);

impl Level {
    pub const fn new(level: u32) -> Self {
        Self(level)
    }

    pub const fn get(self) -> u32 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_get_ord_serde() {
        assert_eq!(Grams::new(500).get(), 500);
        assert_eq!(Level::new(7).get(), 7);
        assert!(Grams::new(1) < Grams::new(2));
        assert!(Level::new(3) > Level::new(2));
        assert_eq!(serde_json::to_string(&Grams::new(20_000)).unwrap(), "20000");
        assert_eq!(serde_json::from_str::<Level>("4").unwrap(), Level::new(4));
    }
}
