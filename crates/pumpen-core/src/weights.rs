//! Weights and weight lists (ADR 0005, task #23).
//!
//! All arithmetic is exact integer math on grams. Pounds are given in thousandths of a pound
//! (`10_000` is 10 lb) and converted with 1 lb = 453.59237 g, rounded half up to the gram.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::kinds::{ExerciseKind, MachineType};
use crate::units::Grams;

/// 1 lb = 453.59237 g = 45_359_237 / 100_000 g. Written with the thousandths of a pound
/// as the input unit, the divisor is `1_000 * 100_000`.
const LB_NUMERATOR: u64 = 45_359_237;
const LB_DENOMINATOR: u64 = 1_000 * 100_000;

/// Converts pounds given in thousandths to grams, rounded half up to the nearest gram.
///
/// `10_000` (10 lb) gives 4536 g.
pub fn lb_to_grams(lb_thousandths: u32) -> Grams {
    let scaled = u64::from(lb_thousandths) * LB_NUMERATOR;
    let grams = (scaled + LB_DENOMINATOR / 2) / LB_DENOMINATOR;
    // The input is at most u32::MAX thousandths of a pound, so the result is below 2 * 10^9 g.
    Grams::new(u32::try_from(grams).expect("u32 pound input gives grams within u32"))
}

/// Why a list of weights was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeightListError {
    /// A list needs at least one weight.
    Empty,
    /// Values must be strictly ascending: no duplicates and no unsorted values.
    /// `index` is the position of the first value that is not greater than the one before it.
    NotStrictlyAscending { index: usize },
    /// A generated value does not fit into `u32` grams.
    OutOfRange,
}

impl fmt::Display for WeightListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "a weight list needs at least one weight"),
            Self::NotStrictlyAscending { index } => {
                write!(
                    f,
                    "weight at position {index} is not greater than the one before"
                )
            }
            Self::OutOfRange => write!(f, "a generated weight is out of range"),
        }
    }
}

impl std::error::Error for WeightListError {}

/// The weights a machine offers: non-empty, strictly ascending grams.
///
/// Serialized as a plain array of grams. Deserializing validates the list, so an invalid
/// stored list fails to load instead of producing wrong swipe steps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Vec<Grams>", into = "Vec<Grams>")]
pub struct WeightList {
    values: Vec<Grams>,
}

impl WeightList {
    /// Builds a list from values that must already be strictly ascending.
    pub fn from_values(values: Vec<Grams>) -> Result<Self, WeightListError> {
        if values.is_empty() {
            return Err(WeightListError::Empty);
        }
        if let Some(pos) = values.windows(2).position(|pair| pair[0] >= pair[1]) {
            return Err(WeightListError::NotStrictlyAscending { index: pos + 1 });
        }
        Ok(Self { values })
    }

    /// The weights in ascending order.
    pub fn values(&self) -> &[Grams] {
        &self.values
    }

    /// Whether the list offers exactly this weight.
    pub fn contains(&self, grams: Grams) -> bool {
        self.values.binary_search(&grams).is_ok()
    }

    /// The next greater list value after `grams`, or `None` at the top end.
    /// For a weight that is not on the list, this is the first value above it.
    pub fn next_after(&self, grams: Grams) -> Option<Grams> {
        let index = self.values.partition_point(|value| *value <= grams);
        self.values.get(index).copied()
    }

    /// The next smaller list value before `grams`, or `None` at the bottom end.
    /// For a weight that is not on the list, this is the last value below it.
    pub fn prev_before(&self, grams: Grams) -> Option<Grams> {
        let index = self.values.partition_point(|value| *value < grams);
        index.checked_sub(1).map(|prev| self.values[prev])
    }

    /// The list value closest to `grams`. A tie goes to the smaller value.
    pub fn nearest(&self, grams: Grams) -> Grams {
        let index = self.values.partition_point(|value| *value < grams);
        let below = index.checked_sub(1).map(|prev| self.values[prev]);
        let above = self.values.get(index).copied();
        match (below, above) {
            (Some(lo), Some(hi)) => {
                let x = grams.get();
                // `lo < x <= hi`, so both differences are non-negative.
                if x - lo.get() <= hi.get() - x { lo } else { hi }
            }
            (Some(lo), None) => lo,
            (None, Some(hi)) => hi,
            // Unreachable: the list is never empty. The first value is the only sane answer.
            (None, None) => self.values[0],
        }
    }
}

impl TryFrom<Vec<Grams>> for WeightList {
    type Error = WeightListError;

    fn try_from(values: Vec<Grams>) -> Result<Self, Self::Error> {
        Self::from_values(values)
    }
}

impl From<WeightList> for Vec<Grams> {
    fn from(list: WeightList) -> Self {
        list.values
    }
}

/// Builds `start + i * step` for `i` in `0..count`, each value computed from the start,
/// then converted with `to_grams`. Rounding never accumulates this way.
fn generate(
    start: u32,
    step: u32,
    count: usize,
    to_grams: fn(u32) -> Grams,
) -> Result<WeightList, WeightListError> {
    let mut values = Vec::new();
    for index in 0..count {
        let index = u64::try_from(index).map_err(|_| WeightListError::OutOfRange)?;
        let raw = u64::from(step)
            .checked_mul(index)
            .and_then(|offset| offset.checked_add(u64::from(start)))
            .ok_or(WeightListError::OutOfRange)?;
        let raw = u32::try_from(raw).map_err(|_| WeightListError::OutOfRange)?;
        values.push(to_grams(raw));
    }
    WeightList::from_values(values)
}

/// Generates `count` weights from `start` in steps of `step`, both in kg.
///
/// `start` and `step` are already grams (a kilogram is 1000 g, so kg thousandths are grams).
/// Values are exact and never need rounding.
pub fn generate_kg(start: Grams, step: Grams, count: usize) -> Result<WeightList, WeightListError> {
    generate(start.get(), step.get(), count, Grams::new)
}

/// Generates `count` weights from `start_lb_thousandths` in steps of `step_lb_thousandths`.
///
/// Each value is `lb_to_grams(start + i * step)`, so the 30th value of a 10 lb stack is not
/// off by the rounding of 29 earlier steps.
pub fn generate_lb(
    start_lb_thousandths: u32,
    step_lb_thousandths: u32,
    count: usize,
) -> Result<WeightList, WeightListError> {
    generate(
        start_lb_thousandths,
        step_lb_thousandths,
        count,
        lb_to_grams,
    )
}

/// Formats grams as kg, rounded half up to 0.1 kg, with the unit: `"4.5 kg"`.
pub fn format_kg(grams: Grams) -> String {
    let tenths = (u64::from(grams.get()) + 50) / 100;
    format!("{}.{} kg", tenths / 10, tenths % 10)
}

/// Formats grams as exact kg with no unit and no trailing zeros: `"61.25"`, `"60"`.
pub fn format_kg_exact(grams: Grams) -> String {
    let whole = grams.get() / 1000;
    let fraction = grams.get() % 1000;
    if fraction == 0 {
        whole.to_string()
    } else {
        let digits = format!("{fraction:03}");
        format!("{whole}.{}", digits.trim_end_matches('0'))
    }
}

/// Why a typed kg value was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseWeightError {
    /// The input is empty or only spaces.
    Empty,
    /// The input starts with a minus sign.
    Negative,
    /// The input is not a number in the form `12`, `12.5` or `12,125`.
    NotANumber,
    /// More than three decimals (grams are 0.001 kg).
    TooManyDecimals,
    /// The value is above `u32::MAX` grams.
    TooLarge,
}

impl fmt::Display for ParseWeightError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "enter a weight"),
            Self::Negative => write!(f, "a weight cannot be negative"),
            Self::NotANumber => write!(f, "enter a number in kg"),
            Self::TooManyDecimals => write!(f, "use at most 3 decimals"),
            Self::TooLarge => write!(f, "the weight is too large"),
        }
    }
}

impl std::error::Error for ParseWeightError {}

/// Reads a string of ASCII digits as an integer, checking for overflow.
fn digits_value(digits: &str) -> Result<u64, ParseWeightError> {
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ParseWeightError::NotANumber);
    }
    digits.bytes().try_fold(0_u64, |acc, byte| {
        acc.checked_mul(10)
            .and_then(|acc| acc.checked_add(u64::from(byte - b'0')))
            .ok_or(ParseWeightError::TooLarge)
    })
}

/// Parses a typed kg value. `.` or `,` is the decimal mark, with up to 3 decimals.
/// Surrounding spaces are ignored. `"61,25"` gives 61250 g.
pub fn parse_kg(input: &str) -> Result<Grams, ParseWeightError> {
    let text = input.trim();
    if text.is_empty() {
        return Err(ParseWeightError::Empty);
    }
    if text.starts_with('-') {
        return Err(ParseWeightError::Negative);
    }
    let (whole, fraction) = match text.find(['.', ',']) {
        Some(pos) => (&text[..pos], Some(&text[pos + 1..])),
        None => (text, None),
    };
    let whole_kg = digits_value(whole)?;
    let fraction_g = match fraction {
        None => 0,
        Some(digits) => {
            let value = digits_value(digits)?;
            if digits.len() > 3 {
                return Err(ParseWeightError::TooManyDecimals);
            }
            // Pad to three decimals: "5" is 500 g, "25" is 250 g.
            value * 10_u64.pow((3 - digits.len()) as u32)
        }
    };
    let grams = whole_kg
        .checked_mul(1000)
        .and_then(|g| g.checked_add(fraction_g))
        .ok_or(ParseWeightError::TooLarge)?;
    let grams = u32::try_from(grams).map_err(|_| ParseWeightError::TooLarge)?;
    Ok(Grams::new(grams))
}

/// A kg range `start..=end` in steps of `step`, all in grams. The range must divide evenly.
fn kg_range(start: u32, end: u32, step: u32) -> WeightList {
    let count = ((end - start) / step + 1) as usize;
    generate_kg(Grams::new(start), Grams::new(step), count)
        .expect("built-in default ranges are valid")
}

/// Default list for a machine type, if the type has one.
fn machine_type_default(machine_type: Option<MachineType>) -> Option<WeightList> {
    match machine_type? {
        MachineType::Selectorized => Some(kg_range(5_000, 100_000, 5_000)),
        MachineType::CableTower => Some(kg_range(2_500, 80_000, 2_500)),
        MachineType::PlateLoaded => Some(kg_range(10_000, 200_000, 5_000)),
        MachineType::Other => None,
    }
}

/// Default list for an exercise kind, if the kind has one.
fn exercise_kind_default(exercise_kind: Option<ExerciseKind>) -> Option<WeightList> {
    match exercise_kind? {
        ExerciseKind::Dumbbell => Some(kg_range(2_000, 50_000, 2_000)),
        ExerciseKind::Barbell => Some(kg_range(20_000, 200_000, 2_500)),
        ExerciseKind::Machine | ExerciseKind::Other => None,
    }
}

/// The weight list for a new machine or exercise (ADR 0005), in this order:
/// machine data, the default for the machine type, the default for the exercise kind,
/// then the global fallback 5–150 kg in steps of 5 kg.
pub fn default_weights(
    machine_data: Option<&WeightList>,
    machine_type: Option<MachineType>,
    exercise_kind: Option<ExerciseKind>,
) -> WeightList {
    machine_data
        .cloned()
        .or_else(|| machine_type_default(machine_type))
        .or_else(|| exercise_kind_default(exercise_kind))
        .unwrap_or_else(|| kg_range(5_000, 150_000, 5_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn g(grams: u32) -> Grams {
        Grams::new(grams)
    }

    fn kg_list(kgs: &[u32]) -> WeightList {
        WeightList::from_values(kgs.iter().map(|kg| g(kg * 1000)).collect()).unwrap()
    }

    // AC 1
    #[test]
    fn ten_pounds_is_4536_grams() {
        assert_eq!(lb_to_grams(10_000), g(4536));
    }

    #[test]
    fn lb_conversion_rounds_half_up_and_keeps_small_values() {
        assert_eq!(lb_to_grams(0), g(0));
        assert_eq!(lb_to_grams(1), g(0)); // 0.00045 g
        assert_eq!(lb_to_grams(1_000), g(454)); // 1 lb = 453.59 g
        assert_eq!(lb_to_grams(300_000), g(136_078)); // 136077.711 g
    }

    // AC 2
    #[test]
    fn lb_stack_values_do_not_accumulate_rounding() {
        let list = generate_lb(10_000, 10_000, 30).unwrap();
        assert_eq!(list.values().len(), 30);
        for (i, value) in list.values().iter().enumerate() {
            let i = u32::try_from(i).unwrap();
            assert_eq!(*value, lb_to_grams(10_000 + i * 10_000));
        }
        assert_eq!(list.values()[29], g(136_078));
        // Adding the rounded 10 lb step 30 times would drift to 136080 g.
        let accumulated: u32 = (0..30).map(|_| lb_to_grams(10_000).get()).sum();
        assert_eq!(accumulated, 136_080);
        assert_ne!(list.values()[29].get(), accumulated);
    }

    #[test]
    fn kg_steps_are_exact() {
        let list = generate_kg(g(2_500), g(2_500), 4).unwrap();
        assert_eq!(list.values(), &[g(2_500), g(5_000), g(7_500), g(10_000)]);
    }

    // AC 3
    #[test]
    fn format_kg_rounds_half_up_to_tenths() {
        assert_eq!(format_kg(g(4536)), "4.5 kg");
        assert_eq!(format_kg(g(22_680)), "22.7 kg");
        assert_eq!(format_kg(g(4550)), "4.6 kg");
        assert_eq!(format_kg(g(4549)), "4.5 kg");
        assert_eq!(format_kg(g(0)), "0.0 kg");
        assert_eq!(format_kg(g(61_250)), "61.3 kg");
    }

    // AC 4
    #[test]
    fn parse_accepts_comma_and_dot() {
        assert_eq!(parse_kg("61,25"), Ok(g(61_250)));
        assert_eq!(parse_kg("61.25"), Ok(g(61_250)));
        assert_eq!(parse_kg("0.001"), Ok(g(1)));
        assert_eq!(parse_kg("5"), Ok(g(5_000)));
        assert_eq!(parse_kg("  2,5 "), Ok(g(2_500)));
    }

    // AC 5
    #[test]
    fn parse_rejects_bad_input() {
        assert_eq!(parse_kg(""), Err(ParseWeightError::Empty));
        assert_eq!(parse_kg("   "), Err(ParseWeightError::Empty));
        assert_eq!(parse_kg("-5"), Err(ParseWeightError::Negative));
        assert_eq!(parse_kg("1.2345"), Err(ParseWeightError::TooManyDecimals));
        assert_eq!(parse_kg("abc"), Err(ParseWeightError::NotANumber));
        assert_eq!(parse_kg("1,2,3"), Err(ParseWeightError::NotANumber));
        assert_eq!(parse_kg("5."), Err(ParseWeightError::NotANumber));
        assert_eq!(parse_kg(".5"), Err(ParseWeightError::NotANumber));
        assert_eq!(parse_kg("+5"), Err(ParseWeightError::NotANumber));
        assert_eq!(parse_kg("4294968"), Err(ParseWeightError::TooLarge));
        assert_eq!(
            parse_kg("99999999999999999999999"),
            Err(ParseWeightError::TooLarge)
        );
    }

    #[test]
    fn parse_accepts_the_largest_value() {
        assert_eq!(parse_kg("4294967.295"), Ok(g(u32::MAX)));
        assert_eq!(parse_kg("4294967.296"), Err(ParseWeightError::TooLarge));
    }

    // AC 6
    #[test]
    fn format_exact_has_no_trailing_zeros() {
        assert_eq!(format_kg_exact(g(61_250)), "61.25");
        assert_eq!(format_kg_exact(g(60_000)), "60");
        assert_eq!(format_kg_exact(g(1)), "0.001");
        assert_eq!(format_kg_exact(g(0)), "0");
        assert_eq!(format_kg_exact(g(4_536)), "4.536");
    }

    // AC 7
    #[test]
    fn stepping_on_a_list() {
        let list = kg_list(&[5, 10, 15]);
        assert_eq!(list.next_after(g(10_000)), Some(g(15_000)));
        assert_eq!(list.prev_before(g(10_000)), Some(g(5_000)));
        assert_eq!(list.next_after(g(15_000)), None);
        assert_eq!(list.prev_before(g(5_000)), None);
        assert_eq!(list.next_after(g(5_000)), Some(g(10_000)));
        assert_eq!(list.prev_before(g(15_000)), Some(g(10_000)));
    }

    #[test]
    fn stepping_from_an_off_list_weight() {
        let list = kg_list(&[5, 10, 15]);
        assert_eq!(list.next_after(g(12_000)), Some(g(15_000)));
        assert_eq!(list.prev_before(g(12_000)), Some(g(10_000)));
        assert_eq!(list.next_after(g(20_000)), None);
        assert_eq!(list.prev_before(g(1_000)), None);
        assert_eq!(list.next_after(g(0)), Some(g(5_000)));
    }

    #[test]
    fn contains_and_nearest() {
        let list = kg_list(&[5, 10, 15]);
        assert!(list.contains(g(10_000)));
        assert!(!list.contains(g(12_000)));
        assert_eq!(list.nearest(g(12_000)), g(10_000));
        assert_eq!(list.nearest(g(13_000)), g(15_000));
        assert_eq!(
            list.nearest(g(12_500)),
            g(10_000),
            "a tie goes to the smaller value"
        );
        assert_eq!(list.nearest(g(1_000)), g(5_000));
        assert_eq!(list.nearest(g(99_000)), g(15_000));
        assert_eq!(list.nearest(g(10_000)), g(10_000));
    }

    // AC 8
    #[test]
    fn from_values_rejects_bad_lists() {
        assert_eq!(WeightList::from_values(vec![]), Err(WeightListError::Empty));
        assert_eq!(
            WeightList::from_values(vec![g(10), g(5)]),
            Err(WeightListError::NotStrictlyAscending { index: 1 })
        );
        assert_eq!(
            WeightList::from_values(vec![g(5), g(10), g(10)]),
            Err(WeightListError::NotStrictlyAscending { index: 2 })
        );
        assert!(WeightList::from_values(vec![g(5)]).is_ok());
    }

    #[test]
    fn generate_rejects_zero_step_and_zero_count() {
        assert_eq!(
            generate_kg(g(5_000), g(0), 3),
            Err(WeightListError::NotStrictlyAscending { index: 1 })
        );
        assert_eq!(
            generate_kg(g(5_000), g(5_000), 0),
            Err(WeightListError::Empty)
        );
        assert_eq!(generate_lb(10_000, 10_000, 0), Err(WeightListError::Empty));
    }

    #[test]
    fn generate_rejects_values_above_u32() {
        // MAX-5, MAX-2, then MAX+1 overflows.
        assert_eq!(
            generate_kg(g(u32::MAX - 5), g(3), 3),
            Err(WeightListError::OutOfRange)
        );
        assert_eq!(
            generate_lb(u32::MAX, 1, 2),
            Err(WeightListError::OutOfRange)
        );
    }

    #[test]
    fn serde_is_a_plain_array_and_validates_on_load() {
        let list = kg_list(&[5, 10]);
        assert_eq!(serde_json::to_string(&list).unwrap(), "[5000,10000]");
        assert_eq!(
            serde_json::from_str::<WeightList>("[5000,10000]").unwrap(),
            list
        );
        assert!(serde_json::from_str::<WeightList>("[10000,5000]").is_err());
        assert!(serde_json::from_str::<WeightList>("[5000,5000]").is_err());
        assert!(serde_json::from_str::<WeightList>("[]").is_err());
    }

    // AC 9
    #[test]
    fn default_order_machine_data_then_type_then_exercise_then_fallback() {
        let data = kg_list(&[7, 9]);
        let from_data = default_weights(Some(&data), Some(MachineType::Selectorized), None);
        assert_eq!(from_data, data);

        let selectorized = default_weights(None, Some(MachineType::Selectorized), None);
        assert_eq!(selectorized.values().first(), Some(&g(5_000)));
        assert_eq!(selectorized.values().last(), Some(&g(100_000)));

        // Machine type wins over exercise kind.
        let by_machine = default_weights(
            None,
            Some(MachineType::Selectorized),
            Some(ExerciseKind::Dumbbell),
        );
        assert_eq!(by_machine, selectorized);

        let fallback = default_weights(None, None, None);
        assert_eq!(fallback.values().first(), Some(&g(5_000)));
        assert_eq!(fallback.values().last(), Some(&g(150_000)));
        assert_eq!(fallback.values().len(), 30);
    }

    #[test]
    fn exercise_kind_is_used_when_machine_type_has_no_default() {
        let dumbbell =
            default_weights(None, Some(MachineType::Other), Some(ExerciseKind::Dumbbell));
        assert_eq!(dumbbell.values().first(), Some(&g(2_000)));
        assert_eq!(dumbbell.values().last(), Some(&g(50_000)));
        assert_eq!(dumbbell.values().len(), 25);

        let barbell = default_weights(None, None, Some(ExerciseKind::Barbell));
        assert_eq!(barbell.values().first(), Some(&g(20_000)));
        assert_eq!(barbell.values().last(), Some(&g(200_000)));
        assert_eq!(barbell.values().len(), 73);
    }

    #[test]
    fn every_machine_type_default_has_its_range() {
        let cable = default_weights(None, Some(MachineType::CableTower), None);
        assert_eq!(cable.values().first(), Some(&g(2_500)));
        assert_eq!(cable.values().last(), Some(&g(80_000)));
        assert_eq!(cable.values().len(), 32);

        let plate = default_weights(None, Some(MachineType::PlateLoaded), None);
        assert_eq!(plate.values().first(), Some(&g(10_000)));
        assert_eq!(plate.values().last(), Some(&g(200_000)));
        assert_eq!(plate.values().len(), 39);
    }

    #[test]
    fn default_lists_are_strictly_ascending_in_steps() {
        let cable = default_weights(None, Some(MachineType::CableTower), None);
        assert!(
            cable
                .values()
                .windows(2)
                .all(|pair| pair[1].get() - pair[0].get() == 2_500)
        );
    }
}
