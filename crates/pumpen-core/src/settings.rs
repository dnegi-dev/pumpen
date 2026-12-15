//! Machine settings: typed fields, range-checked values, stepping and resolution.
//! Owned by task #24, see ADR 0008.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::ports::{Clock, IdSource};
use crate::record::{Record, RecordId, RecordMeta, Timestamp, stores};

/// Why a settings operation failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsError {
    /// A range is empty, reversed or has letters outside `A`-`Z`.
    InvalidRange,
    /// The value is of another kind than the field.
    WrongKind,
    /// The value lies outside the field's range.
    OutOfRange,
    /// A per-exercise-only machine cannot keep a machine default.
    MachineDefaultNotAllowed,
    /// Keeping for an exercise needs an exercise in the scope.
    MissingExercise,
}

impl std::fmt::Display for SettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            SettingsError::InvalidRange => "invalid setting range",
            SettingsError::WrongKind => "value has the wrong kind for this field",
            SettingsError::OutOfRange => "value is outside the field's range",
            SettingsError::MachineDefaultNotAllowed => {
                "a per-exercise-only machine has no machine default"
            }
            SettingsError::MissingExercise => "keeping for an exercise needs an exercise",
        })
    }
}

impl std::error::Error for SettingsError {}

/// What a setting field holds, with its range.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettingKind {
    Number {
        min: i32,
        max: i32,
    },
    Letter {
        min: char,
        max: char,
    },
    OnOff,
    /// Picked from a list of named options, e.g. a treadmill program.
    Choice {
        options: Vec<String>,
    },
}

/// A value of a setting field. Build it through the `SettingKind::value_*` methods.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettingValue {
    Number(i32),
    Letter(char),
    On(bool),
    /// The index into the options of a `Choice` kind.
    Choice(u32),
}

impl SettingKind {
    /// A whole-number kind; errors if `min > max`.
    pub fn new_number(min: i32, max: i32) -> Result<Self, SettingsError> {
        if min > max {
            return Err(SettingsError::InvalidRange);
        }
        Ok(SettingKind::Number { min, max })
    }

    /// A letter kind; errors if `min > max` or a bound is outside `A`-`Z`.
    pub fn new_letter(min: char, max: char) -> Result<Self, SettingsError> {
        if !min.is_ascii_uppercase() || !max.is_ascii_uppercase() || min > max {
            return Err(SettingsError::InvalidRange);
        }
        Ok(SettingKind::Letter { min, max })
    }

    /// A choice kind; errors with fewer than 2 or more than 30 options, or an empty or
    /// duplicate name (ignoring case).
    pub fn new_choice(options: Vec<String>) -> Result<Self, SettingsError> {
        if !(2..=30).contains(&options.len()) {
            return Err(SettingsError::InvalidRange);
        }
        let mut seen = std::collections::BTreeSet::new();
        for o in &options {
            if o.trim().is_empty() || !seen.insert(o.to_lowercase()) {
                return Err(SettingsError::InvalidRange);
            }
        }
        Ok(SettingKind::Choice { options })
    }

    /// A range-checked choice value (the option index).
    pub fn value_choice(&self, index: u32) -> Result<SettingValue, SettingsError> {
        match self {
            SettingKind::Choice { options } if (index as usize) < options.len() => {
                Ok(SettingValue::Choice(index))
            }
            SettingKind::Choice { .. } => Err(SettingsError::OutOfRange),
            _ => Err(SettingsError::WrongKind),
        }
    }

    /// A range-checked number value.
    pub fn value_number(&self, n: i32) -> Result<SettingValue, SettingsError> {
        match self {
            SettingKind::Number { min, max } if (*min..=*max).contains(&n) => {
                Ok(SettingValue::Number(n))
            }
            SettingKind::Number { .. } => Err(SettingsError::OutOfRange),
            _ => Err(SettingsError::WrongKind),
        }
    }

    /// A range-checked letter value.
    pub fn value_letter(&self, c: char) -> Result<SettingValue, SettingsError> {
        match self {
            SettingKind::Letter { min, max } if (*min..=*max).contains(&c) => {
                Ok(SettingValue::Letter(c))
            }
            SettingKind::Letter { .. } => Err(SettingsError::OutOfRange),
            _ => Err(SettingsError::WrongKind),
        }
    }

    /// An on/off value.
    pub fn value_on(&self, on: bool) -> Result<SettingValue, SettingsError> {
        match self {
            SettingKind::OnOff => Ok(SettingValue::On(on)),
            _ => Err(SettingsError::WrongKind),
        }
    }

    /// Whether the value fits this kind and range. Use it on values read from storage.
    pub fn accepts(&self, value: &SettingValue) -> bool {
        match (self, value) {
            (SettingKind::Number { min, max }, SettingValue::Number(n)) => {
                (*min..=*max).contains(n)
            }
            (SettingKind::Letter { min, max }, SettingValue::Letter(c)) => {
                (*min..=*max).contains(c)
            }
            (SettingKind::OnOff, SettingValue::On(_)) => true,
            (SettingKind::Choice { options }, SettingValue::Choice(i)) => {
                (*i as usize) < options.len()
            }
            _ => false,
        }
    }

    /// Steps a value by `delta`, clamped to the range (never wraps). On/off toggles for any
    /// non-zero delta. A value of the wrong kind is returned unchanged.
    pub fn step(&self, value: &SettingValue, delta: i32) -> SettingValue {
        match (self, value) {
            (SettingKind::Number { min, max }, SettingValue::Number(n)) => {
                let v = (i64::from(*n) + i64::from(delta)).clamp(i64::from(*min), i64::from(*max));
                SettingValue::Number(v as i32)
            }
            (SettingKind::Letter { min, max }, SettingValue::Letter(c)) => {
                let v = (i64::from(u32::from(*c)) + i64::from(delta))
                    .clamp(i64::from(u32::from(*min)), i64::from(u32::from(*max)));
                SettingValue::Letter(char::from_u32(v as u32).unwrap_or(*c))
            }
            (SettingKind::OnOff, SettingValue::On(b)) => {
                SettingValue::On(if delta != 0 { !*b } else { *b })
            }
            (SettingKind::Choice { options }, SettingValue::Choice(i)) => {
                let last = options.len().saturating_sub(1) as i64;
                let v = (i64::from(*i) + i64::from(delta)).clamp(0, last);
                SettingValue::Choice(v as u32)
            }
            _ => value.clone(),
        }
    }
}

/// One setting field of a machine, e.g. "Seat" 1-12.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingField {
    pub id: RecordId,
    pub name: String,
    pub kind: SettingKind,
    #[serde(default)]
    pub deleted_at: Option<Timestamp>,
}

impl SettingField {
    /// Renames the field; id and stored values stay.
    pub fn rename(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Soft-deletes the field so old sets still show it.
    pub fn soft_delete(&mut self, now: Timestamp) {
        self.deleted_at = Some(now);
    }

    /// Whether the field is soft-deleted.
    pub fn is_deleted(&self) -> bool {
        self.deleted_at.is_some()
    }
}

/// A person's values for a machine: the default (no exercise) or an override for one exercise.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineSetting {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub person: RecordId,
    pub machine: RecordId,
    #[serde(default)]
    pub exercise: Option<RecordId>,
    pub values: BTreeMap<RecordId, SettingValue>,
}

impl Record for MachineSetting {
    const STORE: &'static str = stores::MACHINE_SETTINGS;
    fn meta(&self) -> &RecordMeta {
        &self.meta
    }
    fn meta_mut(&mut self) -> &mut RecordMeta {
        &mut self.meta
    }
}

/// The value shown for one field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedValue {
    pub field: RecordId,
    pub value: Option<SettingValue>,
}

/// Values shown at the machine: override, then default, then `None`. Soft-deleted fields are
/// left out.
pub fn resolve(
    fields: &[SettingField],
    default: Option<&MachineSetting>,
    exercise_override: Option<&MachineSetting>,
) -> Vec<ResolvedValue> {
    fields
        .iter()
        .filter(|f| !f.is_deleted())
        .map(|f| ResolvedValue {
            field: f.id.clone(),
            value: exercise_override
                .and_then(|o| o.values.get(&f.id))
                .or_else(|| default.and_then(|d| d.values.get(&f.id)))
                .cloned(),
        })
        .collect()
}

/// Setting values stored on a set, by field id.
pub type SettingSnapshot = BTreeMap<RecordId, SettingValue>;

/// The snapshot of resolved values: only fields that have a value.
pub fn snapshot(resolved: &[ResolvedValue]) -> SettingSnapshot {
    resolved
        .iter()
        .filter_map(|r| r.value.clone().map(|v| (r.field.clone(), v)))
        .collect()
}

/// Where a changed value may be kept after a set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeepChoice {
    Machine,
    MachineAndExercise,
    Neither,
}

/// The choices to offer. A per-exercise-only machine never offers `Machine`.
pub fn offered_choices(per_exercise_only: bool) -> Vec<KeepChoice> {
    if per_exercise_only {
        vec![KeepChoice::MachineAndExercise, KeepChoice::Neither]
    } else {
        vec![
            KeepChoice::Machine,
            KeepChoice::MachineAndExercise,
            KeepChoice::Neither,
        ]
    }
}

/// Whose settings these are, needed to create records that do not exist yet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingScope {
    pub person: RecordId,
    pub machine: RecordId,
    pub exercise: Option<RecordId>,
}

/// The records to save after a keep choice. `None` means nothing to save.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KeepResult {
    pub default: Option<MachineSetting>,
    pub exercise_override: Option<MachineSetting>,
}

fn fresh(
    scope: &SettingScope,
    exercise: Option<RecordId>,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> MachineSetting {
    MachineSetting {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        person: scope.person.clone(),
        machine: scope.machine.clone(),
        exercise,
        values: BTreeMap::new(),
    }
}

/// Applies the user's keep choice for one changed field and returns the records to save.
///
/// `Machine` writes the machine default (an error on a per-exercise-only machine) and drops the
/// field from an existing override so the new default is not shadowed. `MachineAndExercise`
/// writes the override, which holds only fields that differ from the default. `Neither` saves
/// nothing.
///
/// `scope` is needed to create records that do not exist yet; see the task's Deviations.
#[allow(clippy::too_many_arguments)]
pub fn apply_keep(
    scope: &SettingScope,
    default: Option<&MachineSetting>,
    exercise_override: Option<&MachineSetting>,
    field: &RecordId,
    value: &SettingValue,
    choice: KeepChoice,
    per_exercise_only: bool,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Result<KeepResult, SettingsError> {
    match choice {
        KeepChoice::Neither => Ok(KeepResult::default()),
        KeepChoice::Machine => {
            if per_exercise_only {
                return Err(SettingsError::MachineDefaultNotAllowed);
            }
            let mut d = default
                .cloned()
                .unwrap_or_else(|| fresh(scope, None, ids, clock));
            d.values.insert(field.clone(), value.clone());
            d.meta.touch(clock.now());
            let o = exercise_override
                .filter(|o| o.values.contains_key(field))
                .map(|o| {
                    let mut o = o.clone();
                    o.values.remove(field);
                    o.meta.touch(clock.now());
                    o
                });
            Ok(KeepResult {
                default: Some(d),
                exercise_override: o,
            })
        }
        KeepChoice::MachineAndExercise => {
            let exercise = scope
                .exercise
                .clone()
                .ok_or(SettingsError::MissingExercise)?;
            let differs = if per_exercise_only {
                true
            } else {
                default.and_then(|d| d.values.get(field)) != Some(value)
            };
            let had = exercise_override.is_some_and(|o| o.values.contains_key(field));
            if !differs && !had {
                return Ok(KeepResult::default());
            }
            let mut o = exercise_override
                .cloned()
                .unwrap_or_else(|| fresh(scope, Some(exercise), ids, clock));
            if differs {
                o.values.insert(field.clone(), value.clone());
            } else {
                o.values.remove(field);
            }
            o.meta.touch(clock.now());
            Ok(KeepResult {
                default: None,
                exercise_override: Some(o),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn three() -> SettingKind {
        SettingKind::new_choice(vec!["Fat burn".into(), "Hills".into(), "Intervals".into()])
            .unwrap()
    }

    #[test]
    fn choice_step_clamps_without_wrap() {
        let k = three();
        assert_eq!(k.step(&SettingValue::Choice(2), 1), SettingValue::Choice(2));
        assert_eq!(
            k.step(&SettingValue::Choice(0), -1),
            SettingValue::Choice(0)
        );
        assert_eq!(k.step(&SettingValue::Choice(0), 5), SettingValue::Choice(2));
        assert_eq!(k.step(&SettingValue::Choice(0), 1), SettingValue::Choice(1));
    }

    #[test]
    fn choice_rejects_bad_options() {
        let dup = vec!["Hills".to_string(), "hills".to_string()];
        assert_eq!(
            SettingKind::new_choice(dup),
            Err(SettingsError::InvalidRange)
        );
        let one = vec!["Hills".to_string()];
        assert_eq!(
            SettingKind::new_choice(one),
            Err(SettingsError::InvalidRange)
        );
        let empty = vec!["Hills".to_string(), " ".to_string()];
        assert_eq!(
            SettingKind::new_choice(empty),
            Err(SettingsError::InvalidRange)
        );
        let many: Vec<String> = (0..31).map(|i| format!("p{i}")).collect();
        assert_eq!(
            SettingKind::new_choice(many),
            Err(SettingsError::InvalidRange)
        );
        let ok: Vec<String> = (0..30).map(|i| format!("p{i}")).collect();
        assert!(SettingKind::new_choice(ok).is_ok());
    }

    #[test]
    fn choice_accepts_only_indexes_in_range() {
        let k = three();
        assert!(k.accepts(&SettingValue::Choice(2)));
        assert!(!k.accepts(&SettingValue::Choice(3)));
        assert!(!k.accepts(&SettingValue::Number(1)));
        assert_eq!(k.value_choice(1), Ok(SettingValue::Choice(1)));
        assert_eq!(k.value_choice(3), Err(SettingsError::OutOfRange));
        assert_eq!(
            SettingKind::OnOff.value_choice(0),
            Err(SettingsError::WrongKind)
        );
    }
    use crate::testing::{FixedClock, SeqIdSource};

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn seat() -> SettingKind {
        SettingKind::new_number(1, 12).unwrap()
    }

    fn pad() -> SettingKind {
        SettingKind::new_letter('A', 'F').unwrap()
    }

    fn field(i: &str, name: &str, kind: SettingKind) -> SettingField {
        SettingField {
            id: id(i),
            name: name.into(),
            kind,
            deleted_at: None,
        }
    }

    fn setting(exercise: Option<&str>, values: &[(&str, SettingValue)]) -> MachineSetting {
        MachineSetting {
            meta: RecordMeta::new(id("ms"), Timestamp(1)),
            person: id("p"),
            machine: id("m"),
            exercise: exercise.map(id),
            values: values.iter().map(|(k, v)| (id(k), v.clone())).collect(),
        }
    }

    fn scope(exercise: Option<&str>) -> SettingScope {
        SettingScope {
            person: id("p"),
            machine: id("m"),
            exercise: exercise.map(id),
        }
    }

    #[test]
    fn number_steps_clamp_at_range_ends() {
        let k = seat();
        let v = |n| SettingValue::Number(n);
        assert_eq!(k.step(&v(12), 1), v(12));
        assert_eq!(k.step(&v(1), -1), v(1));
        assert_eq!(k.step(&v(5), 1), v(6));
        assert_eq!(k.step(&v(5), -1), v(4));
        assert_eq!(k.step(&v(5), i32::MAX), v(12));
        assert_eq!(k.step(&v(5), i32::MIN), v(1));
    }

    #[test]
    fn letter_steps_clamp_at_range_ends() {
        let k = pad();
        let v = |c| SettingValue::Letter(c);
        assert_eq!(k.step(&v('C'), 1), v('D'));
        assert_eq!(k.step(&v('C'), -1), v('B'));
        assert_eq!(k.step(&v('F'), 1), v('F'));
        assert_eq!(k.step(&v('A'), -1), v('A'));
    }

    #[test]
    fn on_off_toggles() {
        let k = SettingKind::OnOff;
        let v = |b| SettingValue::On(b);
        assert_eq!(k.step(&v(false), 1), v(true));
        assert_eq!(k.step(&v(true), -1), v(false));
        assert_eq!(k.step(&v(true), 5), v(false));
        assert_eq!(k.step(&v(true), 0), v(true));
    }

    #[test]
    fn values_are_range_and_kind_checked() {
        let k = seat();
        assert_eq!(k.value_number(4), Ok(SettingValue::Number(4)));
        assert_eq!(k.value_number(13), Err(SettingsError::OutOfRange));
        assert_eq!(k.value_number(0), Err(SettingsError::OutOfRange));
        assert_eq!(k.value_letter('C'), Err(SettingsError::WrongKind));
        assert_eq!(k.value_on(true), Err(SettingsError::WrongKind));
        let p = pad();
        assert_eq!(p.value_letter('C'), Ok(SettingValue::Letter('C')));
        assert_eq!(p.value_letter('G'), Err(SettingsError::OutOfRange));
        assert_eq!(p.value_number(1), Err(SettingsError::WrongKind));
        assert_eq!(
            SettingKind::OnOff.value_on(false),
            Ok(SettingValue::On(false))
        );
        assert_eq!(
            SettingKind::OnOff.value_number(1),
            Err(SettingsError::WrongKind)
        );
    }

    #[test]
    fn constructors_reject_bad_ranges() {
        assert_eq!(
            SettingKind::new_number(5, 4),
            Err(SettingsError::InvalidRange)
        );
        assert!(SettingKind::new_number(3, 3).is_ok());
        assert_eq!(
            SettingKind::new_letter('F', 'A'),
            Err(SettingsError::InvalidRange)
        );
        assert_eq!(
            SettingKind::new_letter('a', 'f'),
            Err(SettingsError::InvalidRange)
        );
        assert_eq!(
            SettingKind::new_letter('A', '1'),
            Err(SettingsError::InvalidRange)
        );
        assert!(SettingKind::new_letter('A', 'Z').is_ok());
    }

    #[test]
    fn resolve_override_then_default_then_none() {
        let fields = [field("seat", "Seat", seat()), field("pad", "Pad", pad())];
        let default = setting(
            None,
            &[
                ("seat", SettingValue::Number(4)),
                ("pad", SettingValue::Letter('C')),
            ],
        );
        let over = setting(Some("ex"), &[("seat", SettingValue::Number(6))]);
        let r = resolve(&fields, Some(&default), Some(&over));
        assert_eq!(r[0].value, Some(SettingValue::Number(6)));
        assert_eq!(r[1].value, Some(SettingValue::Letter('C')));
        let r = resolve(&fields, Some(&default), None);
        assert_eq!(r[0].value, Some(SettingValue::Number(4)));
        let r = resolve(&fields, None, None);
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|x| x.value.is_none()));
        assert_eq!(r[0].field, id("seat"));
    }

    #[test]
    fn per_exercise_only_never_keeps_machine_default() {
        assert_eq!(
            offered_choices(true),
            vec![KeepChoice::MachineAndExercise, KeepChoice::Neither]
        );
        assert!(offered_choices(false).contains(&KeepChoice::Machine));
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let v = SettingValue::Number(6);
        let err = apply_keep(
            &scope(Some("ex")),
            None,
            None,
            &id("seat"),
            &v,
            KeepChoice::Machine,
            true,
            &ids,
            &clock,
        );
        assert_eq!(err, Err(SettingsError::MachineDefaultNotAllowed));
        let ok = apply_keep(
            &scope(Some("ex")),
            None,
            None,
            &id("seat"),
            &v,
            KeepChoice::MachineAndExercise,
            true,
            &ids,
            &clock,
        )
        .unwrap();
        assert_eq!(ok.default, None);
        let o = ok.exercise_override.unwrap();
        assert_eq!(o.exercise, Some(id("ex")));
        assert_eq!(o.values.get(&id("seat")), Some(&v));
    }

    #[test]
    fn keep_machine_writes_default_and_neither_saves_nothing() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let v = SettingValue::Number(7);
        let r = apply_keep(
            &scope(Some("ex")),
            None,
            None,
            &id("seat"),
            &v,
            KeepChoice::Machine,
            false,
            &ids,
            &clock,
        )
        .unwrap();
        let d = r.default.unwrap();
        assert_eq!(d.exercise, None);
        assert_eq!(d.values.get(&id("seat")), Some(&v));
        assert_eq!(d.meta.updated_at, Timestamp(5));
        assert_eq!(r.exercise_override, None);
        let r = apply_keep(
            &scope(Some("ex")),
            None,
            None,
            &id("seat"),
            &v,
            KeepChoice::Neither,
            false,
            &ids,
            &clock,
        )
        .unwrap();
        assert_eq!(r, KeepResult::default());
    }

    #[test]
    fn keep_machine_unshadows_existing_override() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let over = setting(Some("ex"), &[("seat", SettingValue::Number(6))]);
        let r = apply_keep(
            &scope(Some("ex")),
            None,
            Some(&over),
            &id("seat"),
            &SettingValue::Number(7),
            KeepChoice::Machine,
            false,
            &ids,
            &clock,
        )
        .unwrap();
        assert!(r.exercise_override.unwrap().values.is_empty());
    }

    #[test]
    fn override_holds_only_differing_fields() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(5)));
        let default = setting(
            None,
            &[
                ("seat", SettingValue::Number(4)),
                ("pad", SettingValue::Letter('C')),
            ],
        );
        // equals the default: no override needed
        let r = apply_keep(
            &scope(Some("ex")),
            Some(&default),
            None,
            &id("seat"),
            &SettingValue::Number(4),
            KeepChoice::MachineAndExercise,
            false,
            &ids,
            &clock,
        )
        .unwrap();
        assert_eq!(r, KeepResult::default());
        // differs: held
        let r = apply_keep(
            &scope(Some("ex")),
            Some(&default),
            None,
            &id("seat"),
            &SettingValue::Number(6),
            KeepChoice::MachineAndExercise,
            false,
            &ids,
            &clock,
        )
        .unwrap();
        let o = r.exercise_override.unwrap();
        assert_eq!(o.values.len(), 1);
        // back to the default: the field leaves the override, the other stays
        let mut o = o;
        o.values.insert(id("pad"), SettingValue::Letter('E'));
        let r = apply_keep(
            &scope(Some("ex")),
            Some(&default),
            Some(&o),
            &id("seat"),
            &SettingValue::Number(4),
            KeepChoice::MachineAndExercise,
            false,
            &ids,
            &clock,
        )
        .unwrap();
        let o = r.exercise_override.unwrap();
        assert_eq!(o.values.len(), 1);
        assert!(o.values.contains_key(&id("pad")));
        // no exercise in scope is an error
        let e = apply_keep(
            &scope(None),
            Some(&default),
            None,
            &id("seat"),
            &SettingValue::Number(6),
            KeepChoice::MachineAndExercise,
            false,
            &ids,
            &clock,
        );
        assert_eq!(e, Err(SettingsError::MissingExercise));
    }

    #[test]
    fn rename_and_soft_delete_of_fields() {
        let mut seat_f = field("seat", "Seat", seat());
        let pad_f = field("pad", "Pad", pad());
        let default = setting(
            None,
            &[
                ("seat", SettingValue::Number(4)),
                ("pad", SettingValue::Letter('C')),
            ],
        );
        seat_f.rename("Sitz");
        assert_eq!(seat_f.id, id("seat"));
        let fields = [seat_f.clone(), pad_f.clone()];
        let r = resolve(&fields, Some(&default), None);
        assert_eq!(r[0].value, Some(SettingValue::Number(4)));
        let old = snapshot(&r);
        assert_eq!(old.len(), 2);

        let mut pad_f = pad_f;
        pad_f.soft_delete(Timestamp(9));
        assert!(pad_f.is_deleted());
        let fields = [seat_f, pad_f];
        let r = resolve(&fields, Some(&default), None);
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].field, id("seat"));
        // an old snapshot still shows the deleted field
        assert_eq!(old.get(&id("pad")), Some(&SettingValue::Letter('C')));
        // a fresh snapshot holds only fields with a value
        let none = resolve(&fields, None, None);
        assert!(snapshot(&none).is_empty());
    }

    #[test]
    fn stored_value_outside_range_is_detected() {
        let ms = setting(None, &[("seat", SettingValue::Number(13))]);
        let json = serde_json::to_string(&ms).unwrap();
        let back: MachineSetting = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ms);
        assert!(!seat().accepts(&back.values[&id("seat")]));
        assert!(seat().accepts(&SettingValue::Number(12)));
        assert!(!seat().accepts(&SettingValue::Letter('C')));
        assert!(pad().accepts(&SettingValue::Letter('F')));
        assert!(!pad().accepts(&SettingValue::Letter('G')));
        assert!(SettingKind::OnOff.accepts(&SettingValue::On(true)));
        assert!(!SettingKind::OnOff.accepts(&SettingValue::Number(1)));
        let v = serde_json::to_value(&ms).unwrap();
        assert_eq!(v["id"], "ms");
    }
}
