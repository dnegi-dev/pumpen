//! Adapting a plan to a gym. Task #172.
//!
//! Pure functions over slices: per plan step, which machine to use at a gym, or that the exercise
//! is not possible there, with up to [`MAX_PROPOSALS`] ranked replacements. Only live records
//! count. "Here" means a live machine whose `gym` is the given gym.

use std::cmp::Reverse;

use crate::exercise::Exercise;
use crate::machine::Machine;
use crate::muscle::effective_types;
use crate::plan::{Plan, PlanStep};
use crate::record::RecordId;

/// Most replacements proposed for one step.
pub const MAX_PROPOSALS: usize = 3;

/// What a plan step comes to at a gym.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fit {
    /// A live machine in this gym has the exercise.
    Ready { machine: RecordId },
    /// pumpen cannot tell: the gym has no machine yet, or the exercise is on no machine anywhere.
    Unknown,
    /// The exercise is on machines elsewhere (or removed) and on none here.
    Missing { proposals: Vec<Proposal> },
}

/// A replacement for a missing exercise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub exercise: RecordId,
    pub machine: RecordId,
    pub reason: Reason,
}

/// Why an exercise is proposed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// Same primary muscle; the muscle key.
    SamePrimaryMuscle(String),
    /// Shares a muscle; the muscle key.
    SharedMuscle(String),
    /// Shares a workout type; the type key.
    SameType(String),
}

/// The fit of every step of `plan` at `gym`, in step order.
pub fn fit_plan(
    plan: &Plan,
    gym: &RecordId,
    exercises: &[Exercise],
    machines: &[Machine],
) -> Vec<Fit> {
    plan.steps
        .iter()
        .map(|step| fit_step(step, plan, gym, exercises, machines))
        .collect()
}

/// The machine per step for [`crate::workout::Workout::start`]: the `Ready` machine, else `None`.
pub fn resolve(plan: &Plan, fits: &[Fit]) -> Vec<Option<RecordId>> {
    (0..plan.steps.len())
        .map(|i| match fits.get(i) {
            Some(Fit::Ready { machine }) => Some(machine.clone()),
            _ => None,
        })
        .collect()
}

/// The live machine here that has `exercise`: `preferred` if it qualifies, else the first by name
/// ignoring case, then by id.
fn machine_here(
    exercise: &RecordId,
    preferred: Option<&RecordId>,
    gym: &RecordId,
    machines: &[Machine],
) -> Option<RecordId> {
    let here = |m: &&Machine| {
        !m.meta.is_deleted() && &m.gym == gym && m.exercises.iter().any(|e| e == exercise)
    };
    if let Some(own) = preferred
        && let Some(m) = machines.iter().filter(here).find(|m| &m.meta.id == own)
    {
        return Some(m.meta.id.clone());
    }
    machines
        .iter()
        .filter(here)
        .min_by_key(|m| (m.name.to_lowercase(), m.meta.id.clone()))
        .map(|m| m.meta.id.clone())
}

/// The fit of one step at `gym`.
pub fn fit_step(
    step: &PlanStep,
    plan: &Plan,
    gym: &RecordId,
    exercises: &[Exercise],
    machines: &[Machine],
) -> Fit {
    let original = exercises.iter().find(|e| e.meta.id == step.exercise);
    let live_original = original.is_some_and(|e| !e.meta.is_deleted());
    if live_original
        && let Some(machine) = machine_here(&step.exercise, step.machine.as_ref(), gym, machines)
    {
        return Fit::Ready { machine };
    }
    let live_machines = || machines.iter().filter(|m| !m.meta.is_deleted());
    if !live_machines().any(|m| &m.gym == gym) {
        return Fit::Unknown;
    }
    if live_original && !live_machines().any(|m| m.exercises.iter().any(|e| e == &step.exercise)) {
        return Fit::Unknown;
    }
    Fit::Missing {
        proposals: propose(step, plan, original, gym, exercises, machines),
    }
}

/// A candidate with its tier and tie-break data, before the cut.
struct Ranked {
    tier: u8,
    reason: Reason,
    exercise: RecordId,
    machine: RecordId,
    in_plan: bool,
    same_measure: bool,
    shared: usize,
    same_kind: bool,
    name: String,
}

fn propose(
    step: &PlanStep,
    plan: &Plan,
    original: Option<&Exercise>,
    gym: &RecordId,
    exercises: &[Exercise],
    machines: &[Machine],
) -> Vec<Proposal> {
    let muscles: &[String] = original.map_or(&[], |e| &e.muscles);
    let types = original.map(effective_types).unwrap_or_default();
    // With nothing to match on, the plan's type stands in.
    let plan_type = if muscles.is_empty() && types.is_empty() {
        plan.workout_type.clone()
    } else {
        None
    };
    let mut ranked: Vec<Ranked> = Vec::new();
    for cand in exercises {
        if cand.meta.is_deleted() || cand.meta.id == step.exercise {
            continue;
        }
        let Some(machine) = machine_here(&cand.meta.id, None, gym, machines) else {
            continue;
        };
        let cand_types = effective_types(cand);
        let shared_muscle = muscles.iter().find(|m| cand.muscles.contains(m));
        let (tier, reason) = if let Some(primary) = muscles.first()
            && cand.muscles.first() == Some(primary)
        {
            (1, Reason::SamePrimaryMuscle(primary.clone()))
        } else if let Some(key) = shared_muscle {
            (2, Reason::SharedMuscle(key.clone()))
        } else if let Some(key) = types.iter().find(|t| cand_types.contains(t)) {
            (3, Reason::SameType(key.clone()))
        } else if let Some(key) = plan_type.as_ref().filter(|t| cand_types.contains(t)) {
            (3, Reason::SameType(key.clone()))
        } else {
            continue;
        };
        ranked.push(Ranked {
            tier,
            reason,
            exercise: cand.meta.id.clone(),
            machine,
            in_plan: plan.steps.iter().any(|s| s.exercise == cand.meta.id),
            same_measure: original.is_some_and(|o| o.measure == cand.measure),
            shared: muscles.iter().filter(|m| cand.muscles.contains(m)).count(),
            same_kind: original.is_some_and(|o| o.kind == cand.kind),
            name: cand.name.to_lowercase(),
        });
    }
    ranked.sort_by_key(|r| {
        (
            r.tier,
            r.in_plan,
            !r.same_measure,
            Reverse(r.shared),
            !r.same_kind,
            r.name.clone(),
            r.exercise.clone(),
        )
    });
    ranked
        .into_iter()
        .take(MAX_PROPOSALS)
        .map(|r| Proposal {
            exercise: r.exercise,
            machine: r.machine,
            reason: r.reason,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::{ExerciseKind, MachineType, Measure};
    use crate::record::{RecordMeta, Timestamp};
    use crate::units::Grams;
    use crate::weights::generate_kg;

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn ex(i: &str, name: &str, muscles: &[&str]) -> Exercise {
        Exercise {
            meta: RecordMeta::new(id(i), Timestamp(1)),
            name: name.into(),
            kind: ExerciseKind::Machine,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: muscles.iter().map(|m| m.to_string()).collect(),
            workout_types: vec![],
        }
    }

    fn mach(i: &str, gym: &str, name: &str, exercises: &[&str]) -> Machine {
        Machine {
            meta: RecordMeta::new(id(i), Timestamp(1)),
            gym: id(gym),
            name: name.into(),
            maker: None,
            model: None,
            machine_type: MachineType::Selectorized,
            exercises: exercises.iter().map(|e| id(e)).collect(),
            identifiers: vec![],
            weights: generate_kg(Grams::new(10_000), Grams::new(10_000), 5).unwrap(),
            setting_fields: vec![],
            per_exercise_only: false,
            aliases: vec![],
        }
    }

    fn step(exercise: &str, machine: Option<&str>) -> PlanStep {
        PlanStep {
            exercise: id(exercise),
            machine: machine.map(id),
            target_sets: 3,
            target_reps: 10,
            target_weight: None,
            target_seconds: None,
        }
    }

    fn plan(steps: Vec<PlanStep>, workout_type: Option<&str>) -> Plan {
        Plan {
            meta: RecordMeta::new(id("p"), Timestamp(1)),
            name: "Plan".into(),
            steps,
            workout_type: workout_type.map(str::to_string),
        }
    }

    fn fit(plan: &Plan, exercises: &[Exercise], machines: &[Machine]) -> Fit {
        fit_step(&plan.steps[0], plan, &id("here"), exercises, machines)
    }

    fn proposals(f: Fit) -> Vec<(String, Reason)> {
        match f {
            Fit::Missing { proposals } => proposals
                .into_iter()
                .map(|p| (p.exercise.as_str().to_string(), p.reason))
                .collect(),
            other => panic!("expected Missing, got {other:?}"),
        }
    }

    /// The original "orig" is on a machine in another gym; `cands` are exercises ready here.
    fn setup(orig: Exercise, cands: Vec<Exercise>) -> (Vec<Exercise>, Vec<Machine>) {
        let mut machines = vec![mach("far", "there", "Far", &[orig.meta.id.as_str()])];
        for c in &cands {
            machines.push(mach(
                &format!("m-{}", c.meta.id.as_str()),
                "here",
                "M",
                &[c.meta.id.as_str()],
            ));
        }
        let mut exercises = vec![orig];
        exercises.extend(cands);
        (exercises, machines)
    }

    #[test]
    fn ready_uses_the_steps_own_machine_here_else_the_first_by_name() {
        let exercises = vec![ex("e", "Press", &[])];
        let machines = vec![
            mach("b", "here", "beta", &["e"]),
            mach("a", "here", "Alpha", &["e"]),
            mach("c", "there", "Aardvark", &["e"]),
        ];
        let own = plan(vec![step("e", Some("b"))], None);
        assert_eq!(
            fit(&own, &exercises, &machines),
            Fit::Ready { machine: id("b") }
        );
        let other_gym = plan(vec![step("e", Some("c"))], None);
        assert_eq!(
            fit(&other_gym, &exercises, &machines),
            Fit::Ready { machine: id("a") }
        );
        let none = plan(vec![step("e", None)], None);
        assert_eq!(
            fit(&none, &exercises, &machines),
            Fit::Ready { machine: id("a") }
        );
        // A deleted machine does not count.
        let mut gone = machines.clone();
        gone[1].meta.soft_delete(Timestamp(2));
        assert_eq!(
            fit(&none, &exercises, &gone),
            Fit::Ready { machine: id("b") }
        );
    }

    #[test]
    fn a_gym_without_machines_is_unknown_for_every_step() {
        let exercises = vec![ex("e", "Press", &[]), ex("f", "Row", &[])];
        let machines = vec![mach("far", "there", "Far", &["e", "f"])];
        let p = plan(vec![step("e", None), step("f", None)], None);
        assert_eq!(
            fit_plan(&p, &id("here"), &exercises, &machines),
            vec![Fit::Unknown, Fit::Unknown]
        );
        // Also when the only machine here is deleted.
        let mut m = machines;
        let mut dead = mach("d", "here", "Dead", &["e"]);
        dead.meta.soft_delete(Timestamp(2));
        m.push(dead);
        assert_eq!(fit(&p, &exercises, &m), Fit::Unknown);
    }

    #[test]
    fn an_exercise_on_no_machine_anywhere_is_unknown() {
        let exercises = vec![ex("e", "Pull-up", &[])];
        let machines = vec![mach("m", "here", "Other", &["x"])];
        let p = plan(vec![step("e", None)], None);
        assert_eq!(fit(&p, &exercises, &machines), Fit::Unknown);
    }

    #[test]
    fn an_exercise_on_other_gyms_only_is_missing_with_proposals_in_tier_order() {
        let orig = ex("o", "Bench", &["chest", "triceps"]);
        let cands = vec![
            ex("t3", "Dip", &["shoulders"]),
            ex("t2", "Fly", &["triceps", "chest"]),
            ex("t1", "Press", &["chest"]),
        ];
        // t3 shares the type push; t2 shares muscles but not the primary; t1 has the primary.
        let (exercises, machines) = setup(orig, cands);
        let p = plan(vec![step("o", None)], None);
        assert_eq!(
            proposals(fit(&p, &exercises, &machines)),
            vec![
                ("t1".into(), Reason::SamePrimaryMuscle("chest".into())),
                ("t2".into(), Reason::SharedMuscle("chest".into())),
                ("t3".into(), Reason::SameType("push".into())),
            ]
        );
    }

    #[test]
    fn ties_are_broken_by_plan_measure_shared_kind_name_and_id() {
        let orig = ex("o", "Bench", &["chest", "triceps"]);
        let mut in_plan = ex("a-in-plan", "Aaa", &["chest"]);
        in_plan.meta.id = id("a-in-plan");
        let mut other_measure = ex("b-measure", "Bbb", &["chest"]);
        other_measure.measure = Measure::Level;
        let fewer = ex("c-fewer", "Ccc", &["chest"]);
        let mut more = ex("d-more", "Ddd", &["chest", "triceps"]);
        more.kind = ExerciseKind::Barbell;
        let mut kind = ex("e-kind", "Eee", &["chest"]);
        kind.kind = ExerciseKind::Machine;
        let mut other_kind = ex("f-kind", "Fff", &["chest"]);
        other_kind.kind = ExerciseKind::Dumbbell;
        let zed = ex("g-name", "zzz", &["chest"]);
        let twin_b = ex("h-b", "Same", &["chest"]);
        let twin_a = ex("h-a", "same", &["chest"]);

        let order = |cands: Vec<Exercise>, in_plan_id: Option<&str>| {
            let (exercises, machines) = setup(orig.clone(), cands);
            let mut steps = vec![step("o", None)];
            if let Some(i) = in_plan_id {
                steps.push(step(i, None));
            }
            let p = plan(steps, None);
            let f = fit_step(&p.steps[0], &p, &id("here"), &exercises, &machines);
            let out: Vec<String> = proposals(f).into_iter().map(|(i, _)| i).collect();
            out
        };
        // not in the plan first (all candidates would otherwise sort by measure/name)
        assert_eq!(
            order(vec![in_plan.clone(), fewer.clone()], Some("a-in-plan")),
            ["c-fewer", "a-in-plan"]
        );
        // same measure first
        assert_eq!(
            order(vec![other_measure, fewer.clone()], None),
            ["c-fewer", "b-measure"]
        );
        // more shared muscles first (d-more is also tier 1 with two shared)
        assert_eq!(
            order(vec![fewer.clone(), more], None),
            ["d-more", "c-fewer"]
        );
        // same kind first
        assert_eq!(order(vec![other_kind, kind], None), ["e-kind", "f-kind"]);
        // name ignoring case
        assert_eq!(order(vec![zed, fewer.clone()], None), ["c-fewer", "g-name"]);
        // id decides when the names are equal ignoring case
        assert_eq!(order(vec![twin_b, twin_a], None), ["h-a", "h-b"]);
    }

    #[test]
    fn at_most_three_proposals_each_with_a_machine_here() {
        let orig = ex("o", "Bench", &["chest"]);
        let cands: Vec<_> = ["a", "b", "c", "d", "e"]
            .iter()
            .map(|n| ex(n, n, &["chest"]))
            .collect();
        let (exercises, machines) = setup(orig, cands);
        let p = plan(vec![step("o", None)], None);
        let Fit::Missing { proposals } = fit(&p, &exercises, &machines) else {
            panic!("expected Missing");
        };
        assert_eq!(proposals.len(), MAX_PROPOSALS);
        for pr in &proposals {
            let m = machines.iter().find(|m| m.meta.id == pr.machine).unwrap();
            assert_eq!(m.gym, id("here"));
            assert!(m.exercises.contains(&pr.exercise));
        }
    }

    #[test]
    fn an_original_without_muscles_and_types_uses_the_plan_type() {
        let orig = ex("o", "Mystery", &[]);
        let cands = vec![
            ex("push-ex", "Press", &["chest"]),
            ex("leg-ex", "Squat", &["quads"]),
            ex("none-ex", "Walk", &[]),
        ];
        let (exercises, machines) = setup(orig, cands);
        let with_type = plan(vec![step("o", None)], Some("push"));
        assert_eq!(
            proposals(fit(&with_type, &exercises, &machines)),
            vec![("push-ex".into(), Reason::SameType("push".into()))]
        );
        let without = plan(vec![step("o", None)], None);
        assert_eq!(proposals(fit(&without, &exercises, &machines)), vec![]);
    }

    #[test]
    fn a_removed_original_is_missing_and_keeps_its_muscles() {
        let mut orig = ex("o", "Bench", &["chest"]);
        orig.meta.soft_delete(Timestamp(2));
        let (exercises, mut machines) = setup(orig, vec![ex("c", "Press", &["chest"])]);
        // Even with a machine here that lists it, a removed exercise is never Ready.
        machines.push(mach("here-o", "here", "HereO", &["o"]));
        let p = plan(vec![step("o", None)], None);
        assert_eq!(
            proposals(fit(&p, &exercises, &machines)),
            vec![("c".into(), Reason::SamePrimaryMuscle("chest".into()))]
        );
    }

    #[test]
    fn a_purged_original_only_gets_the_plan_type_rule() {
        let (mut exercises, machines) =
            setup(ex("x", "X", &[]), vec![ex("c", "Press", &["chest"])]);
        exercises.remove(0);
        let p = plan(vec![step("gone", None)], Some("push"));
        assert_eq!(
            proposals(fit(&p, &exercises, &machines)),
            vec![("c".into(), Reason::SameType("push".into()))]
        );
    }

    #[test]
    fn resolve_gives_the_ready_machine_or_none() {
        let exercises = vec![ex("e", "Press", &[]), ex("f", "Row", &["back"])];
        let machines = vec![
            mach("m", "here", "M", &["e"]),
            mach("far", "there", "Far", &["f"]),
        ];
        let p = plan(
            vec![
                step("e", Some("elsewhere")),
                step("f", None),
                step("g", None),
            ],
            None,
        );
        let fits = fit_plan(&p, &id("here"), &exercises, &machines);
        assert_eq!(fits[0], Fit::Ready { machine: id("m") });
        assert!(matches!(fits[1], Fit::Missing { .. }));
        assert_eq!(resolve(&p, &fits), vec![Some(id("m")), None, None]);
    }
}
