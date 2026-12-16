//! Week plan templates: static lists of training days. Task #163.
//!
//! A template names its days and gives each a built-in workout type ([`crate::workout_type`]).
//! Applying it makes one empty plan per day; the owner fills them with the plan wizard.

use crate::plan::Plan;
use crate::ports::{Clock, IdSource};
use crate::record::RecordMeta;
use crate::workout_type::type_name;

/// One training day of a template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemplateDay {
    /// The day's label, used as the name of its plan.
    pub label: &'static str,
    /// The key of a built-in workout type.
    pub type_key: &'static str,
}

/// A week plan template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekTemplate {
    pub key: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub days: &'static [TemplateDay],
}

const fn day(label: &'static str, type_key: &'static str) -> TemplateDay {
    TemplateDay { label, type_key }
}

/// The templates in display order.
pub const TEMPLATES: [WeekTemplate; 4] = [
    WeekTemplate {
        key: "full_body",
        name: "Full body",
        description: "Three whole-body days a week, with a rest day in between.",
        days: &[
            day("Full body A", "full_body"),
            day("Full body B", "full_body"),
            day("Full body C", "full_body"),
        ],
    },
    WeekTemplate {
        key: "upper_lower",
        name: "Upper / Lower",
        description: "Four days: upper body and lower body, each twice a week.",
        days: &[
            day("Upper A", "upper"),
            day("Lower A", "lower"),
            day("Upper B", "upper"),
            day("Lower B", "lower"),
        ],
    },
    WeekTemplate {
        key: "push_pull_legs",
        name: "Push / Pull / Legs",
        description: "Three days: pushing, pulling and legs, once a week each.",
        days: &[
            day("Push", "push"),
            day("Pull", "pull"),
            day("Legs", "legs"),
        ],
    },
    WeekTemplate {
        key: "push_pull_legs_twice",
        name: "Push / Pull / Legs, twice",
        description: "Six days: the push, pull and legs round, done twice a week.",
        days: &[
            day("Push A", "push"),
            day("Pull A", "pull"),
            day("Legs A", "legs"),
            day("Push B", "push"),
            day("Pull B", "pull"),
            day("Legs B", "legs"),
        ],
    },
];

/// The template with this key.
pub fn find(key: &str) -> Option<&'static WeekTemplate> {
    TEMPLATES.iter().find(|t| t.key == key)
}

/// "1 day" or "4 days".
pub fn day_count(count: usize) -> String {
    if count == 1 {
        "1 day".to_string()
    } else {
        format!("{count} days")
    }
}

/// The type names of the days, each once, in order of first use: "Upper and Lower",
/// "Push, Pull and Legs".
pub fn type_names(template: &WeekTemplate) -> String {
    let mut names: Vec<&str> = Vec::new();
    for d in template.days {
        if let Some(name) = type_name(d.type_key, &[])
            && !names.contains(&name)
        {
            names.push(name);
        }
    }
    match names.split_last() {
        None => String::new(),
        Some((only, [])) => (*only).to_string(),
        Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
    }
}

/// The summary of a template, for example "4 days, Upper and Lower".
pub fn summary(template: &WeekTemplate) -> String {
    format!(
        "{}, {}",
        day_count(template.days.len()),
        type_names(template)
    )
}

/// The first name from `label`, `label 2`, `label 3`, ... that `taken` does not hold
/// (compared ignoring case).
fn free_name(label: &str, taken: &[String]) -> String {
    let is_taken = |name: &str| taken.iter().any(|t| *t == name.to_lowercase());
    if !is_taken(label) {
        return label.to_string();
    }
    (2..)
        .map(|n| format!("{label} {n}"))
        .find(|name| !is_taken(name))
        .unwrap_or_else(|| label.to_string())
}

/// One empty plan per day of `template`, named by the day's label and with the day's type. A
/// name that a live plan in `existing` (or an earlier day) already has gets a number: "Upper A 2".
/// The plans have no steps; the caller saves them. `existing` is not changed.
pub fn apply(
    template: &WeekTemplate,
    existing: &[Plan],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Vec<Plan> {
    let mut taken: Vec<String> = existing
        .iter()
        .filter(|p| !p.meta.is_deleted())
        .map(|p| p.name.trim().to_lowercase())
        .collect();
    template
        .days
        .iter()
        .map(|d| {
            let name = free_name(d.label, &taken);
            taken.push(name.to_lowercase());
            Plan {
                meta: RecordMeta::new(ids.new_id(), clock.now()),
                name,
                steps: Vec::new(),
                workout_type: Some(d.type_key.to_string()),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::{RecordId, Timestamp};
    use crate::testing::{FixedClock, SeqIdSource};
    use crate::workout_type::BUILTIN;

    fn plan(name: &str) -> Plan {
        Plan {
            meta: RecordMeta::new(RecordId::new(name), Timestamp(1)),
            name: name.into(),
            steps: Vec::new(),
            workout_type: None,
        }
    }

    fn names(plans: &[Plan]) -> Vec<&str> {
        plans.iter().map(|p| p.name.as_str()).collect()
    }

    #[test]
    fn the_four_templates_have_the_planned_days() {
        let list: Vec<(&str, Vec<&str>)> = TEMPLATES
            .iter()
            .map(|t| (t.name, t.days.iter().map(|d| d.label).collect()))
            .collect();
        assert_eq!(
            list,
            [
                (
                    "Full body",
                    vec!["Full body A", "Full body B", "Full body C"]
                ),
                (
                    "Upper / Lower",
                    vec!["Upper A", "Lower A", "Upper B", "Lower B"]
                ),
                ("Push / Pull / Legs", vec!["Push", "Pull", "Legs"]),
                (
                    "Push / Pull / Legs, twice",
                    vec!["Push A", "Pull A", "Legs A", "Push B", "Pull B", "Legs B"]
                ),
            ]
        );
        let types: Vec<_> = TEMPLATES[1].days.iter().map(|d| d.type_key).collect();
        assert_eq!(types, ["upper", "lower", "upper", "lower"]);
    }

    #[test]
    fn every_day_type_is_a_built_in_type_and_keys_are_unique() {
        for t in &TEMPLATES {
            for d in t.days {
                assert!(BUILTIN.iter().any(|b| b.key == d.type_key), "{}", d.label);
            }
            assert_eq!(find(t.key), Some(t));
        }
        let mut keys: Vec<_> = TEMPLATES.iter().map(|t| t.key).collect();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), TEMPLATES.len());
        assert_eq!(find("nope"), None);
    }

    #[test]
    fn the_summary_names_the_days_and_the_types() {
        assert_eq!(summary(&TEMPLATES[0]), "3 days, Full body");
        assert_eq!(summary(&TEMPLATES[1]), "4 days, Upper and Lower");
        assert_eq!(summary(&TEMPLATES[2]), "3 days, Push, Pull and Legs");
        assert_eq!(summary(&TEMPLATES[3]), "6 days, Push, Pull and Legs");
        assert_eq!(day_count(1), "1 day");
    }

    #[test]
    fn applying_makes_one_empty_typed_plan_per_day() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(7)));
        let plans = apply(&TEMPLATES[1], &[], &ids, &clock);
        assert_eq!(names(&plans), ["Upper A", "Lower A", "Upper B", "Lower B"]);
        let types: Vec<_> = plans.iter().map(|p| p.workout_type.as_deref()).collect();
        assert_eq!(
            types,
            [Some("upper"), Some("lower"), Some("upper"), Some("lower")]
        );
        assert!(plans.iter().all(|p| p.steps.is_empty()));
        assert!(plans.iter().all(|p| p.meta.updated_at == Timestamp(7)));
        let mut ids: Vec<_> = plans.iter().map(|p| p.meta.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 4);
    }

    #[test]
    fn a_taken_name_gets_a_number_and_existing_plans_stay() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(7)));
        let mut gone = plan("Lower A");
        gone.meta.soft_delete(Timestamp(2));
        let existing = vec![plan("upper a"), plan("Upper A 2"), gone];
        let before = existing.clone();
        let plans = apply(&TEMPLATES[1], &existing, &ids, &clock);
        assert_eq!(
            names(&plans),
            ["Upper A 3", "Lower A", "Upper B", "Lower B"]
        );
        assert_eq!(existing, before);
    }

    #[test]
    fn applying_twice_in_a_row_does_not_repeat_names() {
        let (ids, clock) = (SeqIdSource::new(), FixedClock::new(Timestamp(7)));
        let first = apply(&TEMPLATES[2], &[], &ids, &clock);
        let second = apply(&TEMPLATES[2], &first, &ids, &clock);
        assert_eq!(names(&second), ["Push 2", "Pull 2", "Legs 2"]);
    }
}
