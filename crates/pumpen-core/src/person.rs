//! People. Owned by task #25.

use serde::{Deserialize, Serialize};

use crate::record::{Record, RecordId, RecordMeta, stores};

/// The eight person colors, `#rrggbb`, in the order they are handed out.
pub const PERSON_PALETTE: [&str; 8] = [
    "#e6194b", "#3cb44b", "#ffe119", "#4363d8", "#f58231", "#911eb4", "#42d4f4", "#f032e6",
];

/// Longest allowed name, in characters.
pub const NAME_MAX_CHARS: usize = 60;

/// Hold time of the magic button in whole milliseconds: 500 to 5000, default 2000.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct HoldTime(u32);

impl HoldTime {
    pub const MIN_MS: u32 = 500;
    pub const MAX_MS: u32 = 5000;
    pub const DEFAULT_MS: u32 = 2000;

    /// A hold time of `ms` milliseconds, or an error outside 500 to 5000.
    pub fn new(ms: u32) -> Result<Self, HoldTimeError> {
        if (Self::MIN_MS..=Self::MAX_MS).contains(&ms) {
            Ok(Self(ms))
        } else {
            Err(HoldTimeError(ms))
        }
    }

    /// The hold time in milliseconds.
    pub fn millis(self) -> u32 {
        self.0
    }

    /// Distance between two steps of the settings screen, in ms.
    pub const STEP_MS: u32 = 250;

    /// `ms` pulled into 500 to 5000.
    pub fn clamped(ms: u32) -> Self {
        Self(ms.clamp(Self::MIN_MS, Self::MAX_MS))
    }

    /// Every step from 500 to 5000 ms in `STEP_MS` distance, ascending.
    pub fn steps() -> Vec<HoldTime> {
        (Self::MIN_MS..=Self::MAX_MS)
            .step_by(Self::STEP_MS as usize)
            .map(Self)
            .collect()
    }

    /// The index of this hold time in `steps()`, or `None` when it lies between two steps.
    pub fn step_index(self) -> Option<usize> {
        let offset = self.0 - Self::MIN_MS;
        offset
            .is_multiple_of(Self::STEP_MS)
            .then_some((offset / Self::STEP_MS) as usize)
    }

    /// The hold time of step `index`; an index past the end gives the maximum.
    pub fn from_step(index: usize) -> Self {
        let ms = u32::try_from(index)
            .unwrap_or(u32::MAX)
            .saturating_mul(Self::STEP_MS)
            .saturating_add(Self::MIN_MS);
        Self::clamped(ms)
    }

    /// Parses text typed by the user ("2500", "2500 ms") and clamps it to the range.
    /// `None` when the text holds no number.
    pub fn parse_clamped(text: &str) -> Option<Self> {
        let digits: String = text.chars().filter(char::is_ascii_digit).collect();
        if digits.is_empty() {
            return None;
        }
        // A number too long for u32 is far above the range.
        Some(Self::clamped(digits.parse().unwrap_or(u32::MAX)))
    }
}

impl Default for HoldTime {
    fn default() -> Self {
        Self(Self::DEFAULT_MS)
    }
}

impl TryFrom<u32> for HoldTime {
    type Error = HoldTimeError;

    fn try_from(ms: u32) -> Result<Self, Self::Error> {
        Self::new(ms)
    }
}

impl From<HoldTime> for u32 {
    fn from(hold: HoldTime) -> Self {
        hold.0
    }
}

/// A hold time outside 500 to 5000 ms; carries the rejected value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HoldTimeError(pub u32);

impl std::fmt::Display for HoldTimeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "hold time must be 500 to 5000 ms, got {} ms", self.0)
    }
}

impl std::error::Error for HoldTimeError {}

/// A person who trains. Has no login; see ADR 0006 and ADR 0009.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Person {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// `#rrggbb`.
    pub color: String,
    /// A data URL of the 256 px JPEG, if any.
    #[serde(default)]
    pub photo: Option<String>,
    #[serde(default)]
    pub hold_time: HoldTime,
}

impl Record for Person {
    const STORE: &'static str = stores::PEOPLE;

    fn meta(&self) -> &RecordMeta {
        &self.meta
    }

    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

/// A record with a name, for [`validate_name`].
pub trait Named: Record {
    fn name(&self) -> &str;
}

impl Named for Person {
    fn name(&self) -> &str {
        &self.name
    }
}

/// Why a name is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NameError {
    /// Empty after trimming.
    Empty,
    /// Longer than [`NAME_MAX_CHARS`] characters.
    TooLong,
    /// Another live record of the same type has this name, ignoring case.
    Duplicate,
}

impl std::fmt::Display for NameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NameError::Empty => write!(f, "name must not be empty"),
            NameError::TooLong => write!(f, "name must be at most {NAME_MAX_CHARS} characters"),
            NameError::Duplicate => write!(f, "this name is already used"),
        }
    }
}

impl std::error::Error for NameError {}

/// Checks a name for people, gyms and exercises and returns it trimmed.
///
/// The name must not be empty after trimming, must be at most [`NAME_MAX_CHARS`] characters,
/// and must not equal (ignoring case) the name of a live record in `existing`. The record
/// `ignoring` (the one being renamed) is skipped, so it may keep its own name.
pub fn validate_name<T: Named>(
    candidate: &str,
    existing: &[T],
    ignoring: Option<&RecordId>,
) -> Result<String, NameError> {
    let name = candidate.trim();
    if name.is_empty() {
        return Err(NameError::Empty);
    }
    if name.chars().count() > NAME_MAX_CHARS {
        return Err(NameError::TooLong);
    }
    let key = name.to_lowercase();
    let taken = existing
        .iter()
        .filter(|r| !r.meta().is_deleted())
        .filter(|r| Some(&r.meta().id) != ignoring)
        .any(|r| r.name().trim().to_lowercase() == key);
    if taken {
        Err(NameError::Duplicate)
    } else {
        Ok(name.to_string())
    }
}

/// The first palette color that no live person uses; once all eight are used, the palette
/// cycles by the number of live people.
pub fn next_free_color(existing_people: &[Person]) -> String {
    let live: Vec<&Person> = existing_people
        .iter()
        .filter(|p| !p.meta.is_deleted())
        .collect();
    let free = PERSON_PALETTE
        .iter()
        .find(|c| !live.iter().any(|p| p.color.eq_ignore_ascii_case(c)));
    let color = free.unwrap_or(&PERSON_PALETTE[live.len() % PERSON_PALETTE.len()]);
    (*color).to_string()
}

/// Whether `text` is a color in the form `#rrggbb`.
pub fn is_valid_color(text: &str) -> bool {
    text.len() == 7
        && text.starts_with('#')
        && text.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}

/// Up to two initials: the first letter of the first two words, upper case.
/// Empty for an empty name.
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .take(2)
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::Timestamp;

    fn person(id: &str, color: &str) -> Person {
        Person {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: id.to_string(),
            aliases: vec![],
            color: color.to_string(),
            photo: None,
            hold_time: HoldTime::default(),
        }
    }

    #[test]
    fn hold_time_steps_clamp_and_parse() {
        let steps = HoldTime::steps();
        assert_eq!(steps.len(), 19);
        assert_eq!(steps[0].millis(), 500);
        assert_eq!(steps[18].millis(), 5000);
        assert!(steps.contains(&HoldTime::default()));
        assert_eq!(HoldTime::default().step_index(), Some(6));
        assert_eq!(HoldTime::new(2100).unwrap().step_index(), None);
        assert_eq!(HoldTime::from_step(0).millis(), 500);
        assert_eq!(HoldTime::from_step(6).millis(), 2000);
        assert_eq!(HoldTime::from_step(99).millis(), 5000);
        assert_eq!(HoldTime::clamped(0).millis(), 500);
        assert_eq!(HoldTime::clamped(99_999).millis(), 5000);
        assert_eq!(HoldTime::parse_clamped("100").unwrap().millis(), 500);
        assert_eq!(HoldTime::parse_clamped("9000 ms").unwrap().millis(), 5000);
        assert_eq!(HoldTime::parse_clamped("2750").unwrap().millis(), 2750);
        assert_eq!(
            HoldTime::parse_clamped("99999999999999").unwrap().millis(),
            5000
        );
        assert_eq!(HoldTime::parse_clamped("abc"), None);
    }

    #[test]
    fn hold_time_bounds_and_default() {
        assert!(HoldTime::new(499).is_err());
        assert_eq!(HoldTime::new(500).unwrap().millis(), 500);
        assert_eq!(HoldTime::new(5000).unwrap().millis(), 5000);
        assert!(HoldTime::new(5001).is_err());
        assert_eq!(HoldTime::default().millis(), 2000);
        assert_eq!(HoldTimeError(499).0, 499);
    }

    #[test]
    fn hold_time_serde_rejects_out_of_range() {
        assert_eq!(serde_json::to_string(&HoldTime::default()).unwrap(), "2000");
        assert!(serde_json::from_str::<HoldTime>("499").is_err());
        assert!(serde_json::from_str::<HoldTime>("5001").is_err());
        assert_eq!(
            serde_json::from_str::<HoldTime>("750").unwrap().millis(),
            750
        );
    }

    #[test]
    fn palette_cycles_when_all_colors_are_used() {
        let eight: Vec<Person> = PERSON_PALETTE
            .iter()
            .enumerate()
            .map(|(i, c)| person(&format!("p{i}"), c))
            .collect();
        assert_eq!(next_free_color(&eight), PERSON_PALETTE[0]);
    }

    #[test]
    fn next_free_color_picks_first_unused() {
        let two = vec![
            person("a", PERSON_PALETTE[0]),
            person("b", PERSON_PALETTE[1]),
        ];
        assert_eq!(next_free_color(&two), PERSON_PALETTE[2]);
        assert_eq!(next_free_color(&[]), PERSON_PALETTE[0]);
    }

    #[test]
    fn next_free_color_ignores_deleted_people() {
        let mut gone = person("a", PERSON_PALETTE[0]);
        gone.meta.soft_delete(Timestamp(2));
        assert_eq!(next_free_color(&[gone]), PERSON_PALETTE[0]);
    }

    #[test]
    fn palette_colors_are_valid() {
        assert!(PERSON_PALETTE.iter().all(|c| is_valid_color(c)));
        assert!(is_valid_color("#A0b1C2"));
        assert!(!is_valid_color("#abc"));
        assert!(!is_valid_color("abcdef0"));
        assert!(!is_valid_color("#gggggg"));
    }

    #[test]
    fn initials_of_names() {
        assert_eq!(initials("Anna Berger"), "AB");
        assert_eq!(initials("anna"), "A");
        assert_eq!(initials(""), "");
        assert_eq!(initials("  jean  paul  kurt "), "JP");
    }

    #[test]
    fn person_name_rules_use_live_people() {
        let mut old = person("p1", PERSON_PALETTE[0]);
        old.name = "Anna".into();
        assert_eq!(
            validate_name("anna", std::slice::from_ref(&old), None),
            Err(NameError::Duplicate)
        );
        assert_eq!(
            validate_name("anna", std::slice::from_ref(&old), Some(&old.meta.id)),
            Ok("anna".to_string())
        );
        old.meta.soft_delete(Timestamp(2));
        assert_eq!(
            validate_name("Anna", std::slice::from_ref(&old), None),
            Ok("Anna".to_string())
        );
    }

    #[test]
    fn person_serde_round_trip() {
        let mut p = person("p1", PERSON_PALETTE[3]);
        p.aliases = vec!["Annie".into()];
        p.photo = Some("data:image/jpeg;base64,AAAA".into());
        p.hold_time = HoldTime::new(3500).unwrap();
        let json = serde_json::to_value(&p).unwrap();
        assert_eq!(json["id"], "p1");
        assert_eq!(json["updated_at"], 1);
        assert!(json.get("deleted_at").is_some());
        assert_eq!(json["hold_time"], 3500);
        let back: Person = serde_json::from_value(json).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn person_store_is_people() {
        assert_eq!(Person::STORE, stores::PEOPLE);
    }
}
