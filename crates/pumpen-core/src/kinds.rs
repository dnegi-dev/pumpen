//! Machine, exercise and measure kinds. Owned by task #19.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineType {
    Selectorized,
    CableTower,
    PlateLoaded,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseKind {
    Machine,
    Dumbbell,
    Barbell,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Measure {
    Weight,
    Level,
    /// Neither weight nor level and no reps; the set's length is its duration.
    Duration,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snake_case_names() {
        assert_eq!(
            serde_json::to_string(&MachineType::CableTower).unwrap(),
            "\"cable_tower\""
        );
        assert_eq!(
            serde_json::to_string(&MachineType::PlateLoaded).unwrap(),
            "\"plate_loaded\""
        );
        assert_eq!(
            serde_json::to_string(&ExerciseKind::Dumbbell).unwrap(),
            "\"dumbbell\""
        );
        assert_eq!(
            serde_json::to_string(&Measure::Duration).unwrap(),
            "\"duration\""
        );
        assert_eq!(
            serde_json::from_str::<Measure>("\"level\"").unwrap(),
            Measure::Level
        );
    }
}
