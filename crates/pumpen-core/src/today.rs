//! What the Today, Finish and Progress screens ask: what is next, can I do that again, am I on
//! track this week and how is this month going. Task #300, see ADR 0013. Pure functions, no I/O.

use std::collections::BTreeSet;

use crate::logging::Set;
use crate::plan::{Plan, PlanStep};
use crate::ports::{Clock, IdSource};
use crate::record::{RecordId, RecordMeta, Timestamp};
use crate::trends::{Day, Period, PeriodKind, WorkoutFacts, trained_days};
use crate::workout::{Step, Workout};

/// A plan that was neither used nor changed this long is not proposed.
const STALE_MS: i64 = 42 * 86_400_000;
/// How many recent workouts [`typical_minutes`] looks at.
const TYPICAL_WORKOUTS: usize = 5;

/// The plan to propose: among live plans with at least one step the one whose last ended workout
/// with `person` is the oldest; a plan never used comes first; ties go by name, then id. A plan
/// neither used by the person nor changed in the last 42 days is left out, unless that leaves
/// none.
pub fn next_plan(
    person: &RecordId,
    plans: &[Plan],
    workouts: &[Workout],
    now: Timestamp,
) -> Option<RecordId> {
    let last_used = |plan: &Plan| {
        workouts
            .iter()
            .filter(|w| !w.meta.is_deleted() && w.plan.as_ref() == Some(&plan.meta.id))
            .filter(|w| w.participants.iter().any(|p| &p.person == person))
            .filter_map(|w| w.ended_at)
            .max()
    };
    let candidates: Vec<(Option<Timestamp>, &Plan)> = plans
        .iter()
        .filter(|p| !p.meta.is_deleted() && !p.steps.is_empty())
        .map(|p| (last_used(p), p))
        .collect();
    let since = Timestamp(now.0.saturating_sub(STALE_MS));
    let fresh = |(used, plan): &(Option<Timestamp>, &Plan)| {
        used.is_some_and(|at| at >= since) || plan.meta.updated_at >= since
    };
    let any_fresh = candidates.iter().any(&fresh);
    candidates
        .iter()
        .filter(|c| !any_fresh || fresh(c))
        .min_by_key(|(used, plan)| (*used, plan.name.to_lowercase(), plan.meta.id.clone()))
        .map(|(_, plan)| plan.meta.id.clone())
}

/// A new running workout with the steps of `last` in order, new step ids, the same targets and
/// the same plan. A replaced step keeps the exercise that was done and has no `replaces`.
/// Machines are not copied: `machines` holds the resolved one per step, as for
/// [`Workout::start`]; a missing entry means no machine.
pub fn repeat(
    last: &Workout,
    gym: RecordId,
    machines: &[Option<RecordId>],
    group: &[RecordId],
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Workout {
    let steps = last
        .steps
        .iter()
        .enumerate()
        .map(|(i, s)| Step {
            id: ids.new_id(),
            exercise: s.exercise.clone(),
            machine: machines.get(i).cloned().flatten(),
            target_sets: s.target_sets,
            target_reps: s.target_reps,
            target_weight: s.target_weight,
            target_seconds: s.target_seconds,
            replaces: None,
        })
        .collect();
    let mut workout = Workout::start(gym, None, &[], group, ids, clock);
    workout.plan = last.plan.clone();
    workout.steps = steps;
    workout
}

/// The length of a time-only set (no reps, weight or level), rounded to whole minutes, at least
/// one; `None` for any other set.
fn timed_seconds(set: &Set) -> Option<u32> {
    if set.reps.is_some() || set.weight.is_some() || set.level.is_some() {
        return None;
    }
    let ms = (set.stopped_at?.0 - set.started_at.0).max(0);
    let minutes = ((ms + 30_000) / 60_000).max(1);
    Some(u32::try_from(minutes.saturating_mul(60)).unwrap_or(u32::MAX))
}

/// A plan from what `person` did in `workout`: one step per workout step with a live stopped set
/// of the person, in order, with as many target sets as sets done, the most frequent reps (the
/// higher on a tie, at least 1) and the exercise and machine of the last of those sets. The
/// name is trimmed. A time-only step plans the length of its last set, see [`timed_seconds`];
/// weights are not planned. The result is not checked: see [`crate::plan::validate`].
pub fn plan_from_workout(
    workout: &Workout,
    sets: &[Set],
    person: &RecordId,
    name: &str,
    ids: &dyn IdSource,
    clock: &dyn Clock,
) -> Plan {
    let steps = workout
        .steps
        .iter()
        .filter_map(|step| {
            let done: Vec<&Set> = sets
                .iter()
                .filter(|s| {
                    !s.meta.is_deleted()
                        && s.stopped_at.is_some()
                        && s.workout == workout.meta.id
                        && &s.person == person
                        && s.step == step.id
                })
                .collect();
            let last = done.iter().max_by_key(|s| s.stopped_at)?;
            let reps = done
                .iter()
                .filter_map(|s| s.reps)
                .max_by_key(|r| (done.iter().filter(|s| s.reps == Some(*r)).count(), *r))
                .unwrap_or(1)
                .max(1);
            Some(PlanStep {
                exercise: last.exercise.clone(),
                machine: last.machine.clone(),
                target_sets: u32::try_from(done.len()).unwrap_or(u32::MAX),
                target_reps: reps,
                target_weight: None,
                target_seconds: timed_seconds(last),
            })
        })
        .collect();
    Plan {
        meta: RecordMeta::new(ids.new_id(), clock.now()),
        name: name.trim().to_string(),
        steps,
        workout_type: None,
    }
}

/// Weeks in a row (Monday to Sunday) with at least `goal` trained days, back from the week of
/// `today`. The running week counts once its goal is reached and does not end the streak before
/// that. A goal of 0 gives 0.
pub fn week_streak(facts: &[WorkoutFacts], today: Day, goal: u8) -> u32 {
    if goal == 0 {
        return 0;
    }
    let reached = |week: Period| trained_days(facts, week) >= u32::from(goal);
    let current = Period::of(PeriodKind::Week, today);
    let mut streak = u32::from(reached(current));
    let mut week = current.prev();
    while reached(week) {
        streak += 1;
        week = week.prev();
    }
    streak
}

/// Workouts of the month of `today` up to today, and of the month before up to the same day (its
/// last day when that month is shorter).
pub fn month_so_far(facts: &[WorkoutFacts], today: Day) -> (u32, u32) {
    let month = Period::of(PeriodKind::Month, today);
    let before = month.prev();
    let offset = today.0 - month.first.0;
    let same_day = Day((before.first.0 + offset).min(before.last().0));
    let count = |from: Day, to: Day| {
        facts
            .iter()
            .filter(|f| f.day >= from && f.day <= to)
            .count() as u32
    };
    (count(month.first, today), count(before.first, same_day))
}

/// The median duration of the last 5 ended workouts of `plan`, in minutes rounded to 5 (at
/// least 5); `None` with none.
pub fn typical_minutes(plan: &RecordId, workouts: &[Workout]) -> Option<u32> {
    let ended: BTreeSet<(Timestamp, i64, &RecordId)> = workouts
        .iter()
        .filter(|w| !w.meta.is_deleted() && w.plan.as_ref() == Some(plan))
        .filter_map(|w| {
            let end = w.ended_at?;
            Some((w.started_at, (end.0 - w.started_at.0).max(0), &w.meta.id))
        })
        .collect();
    let mut durations: Vec<i64> = ended
        .iter()
        .rev()
        .take(TYPICAL_WORKOUTS)
        .map(|e| e.1)
        .collect();
    if durations.is_empty() {
        return None;
    }
    durations.sort_unstable();
    let mid = durations.len() / 2;
    let median = if durations.len() % 2 == 1 {
        durations[mid]
    } else {
        (durations[mid - 1] + durations[mid]) / 2
    };
    const FIVE: i64 = 5 * 60_000;
    let fives = ((median + FIVE / 2) / FIVE).max(1);
    Some(u32::try_from(fives * 5).unwrap_or(u32::MAX))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{FixedClock, SeqIdSource};

    const DAY: i64 = 86_400_000;
    const NOW: Timestamp = Timestamp(1_000 * DAY);

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn ago(days: i64) -> Timestamp {
        Timestamp(NOW.0 - days * DAY)
    }

    fn plan(name: &str, updated: Timestamp) -> Plan {
        Plan {
            meta: RecordMeta::new(id(name), updated),
            name: name.into(),
            steps: vec![PlanStep {
                exercise: id("ex"),
                machine: None,
                target_sets: 3,
                target_reps: 10,
                target_weight: None,
                target_seconds: None,
            }],
            workout_type: None,
        }
    }

    fn done(plan: &str, started: Timestamp, minutes: i64) -> Workout {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(started);
        let mut w = Workout::start(id("gym"), None, &[], &[id("me")], &ids, &clock);
        w.meta.id = id(&format!("w{}", started.0));
        w.plan = Some(id(plan));
        w.end_at(Timestamp(started.0 + minutes * 60_000), &clock)
            .unwrap();
        w
    }

    fn set(workout: &Workout, step: usize, reps: u32, at: i64) -> Set {
        let s = &workout.steps[step];
        Set {
            meta: RecordMeta::new(id(&format!("s{at}")), Timestamp(at)),
            workout: workout.meta.id.clone(),
            person: id("me"),
            step: s.id.clone(),
            exercise: s.exercise.clone(),
            machine: None,
            reps: Some(reps),
            weight: None,
            level: None,
            settings: Default::default(),
            started_at: Timestamp(at),
            stopped_at: Some(Timestamp(at)),
        }
    }

    fn fact(day: Day) -> WorkoutFacts {
        WorkoutFacts {
            workout: id(&format!("w{}", day.0)),
            day,
            started_at: Timestamp(i64::from(day.0) * DAY),
            duration_ms: 0,
            sets: 1,
            volume: None,
            cardio_ms: 0,
        }
    }

    #[test]
    fn a_time_only_exercise_plans_the_length_of_its_last_set() {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(NOW);
        let pick = |exercise: &str| PlanStep {
            exercise: id(exercise),
            machine: None,
            target_sets: 1,
            target_reps: 1,
            target_weight: None,
            target_seconds: None,
        };
        let base = Plan {
            steps: vec![pick("bike"), pick("row"), pick("sprint")],
            ..plan("base", NOW)
        };
        let w = Workout::start(id("gym"), Some(&base), &[], &[id("me")], &ids, &clock);
        let timed = |step: usize, at: i64, length_ms: i64| Set {
            reps: None,
            stopped_at: Some(Timestamp(at + length_ms)),
            ..set(&w, step, 0, at)
        };
        let sets = [
            timed(0, 1_000, 60_000),
            timed(0, 900_000, 620_000),
            set(&w, 1, 10, 2_000_000),
            timed(2, 3_000_000, 10_000),
        ];
        let saved = plan_from_workout(&w, &sets, &id("me"), "Bike", &ids, &clock);
        let seconds: Vec<_> = saved.steps.iter().map(|s| s.target_seconds).collect();
        assert_eq!(seconds, [Some(600), None, Some(60)]);
    }

    #[test]
    fn a_plan_made_from_todays_workout_is_not_proposed_again() {
        let plans = [plan("Just done", NOW), plan("Other", NOW)];
        let linked = [done("Just done", ago(0), 45), done("Other", ago(3), 45)];
        assert_eq!(
            next_plan(&id("me"), &plans, &linked, NOW),
            Some(id("Other"))
        );
    }

    #[test]
    fn plans_take_turns() {
        let plans = [plan("A", NOW), plan("B", NOW), plan("C", NOW)];
        let next = |w: &[Workout], p: &[Plan]| next_plan(&id("me"), p, w, NOW).unwrap();
        let mut done_so_far = vec![done("A", ago(3), 60)];
        assert_eq!(next(&done_so_far, &plans[..2]), id("B"));
        done_so_far.push(done("B", ago(2), 60));
        assert_eq!(next(&done_so_far, &plans[..2]), id("A"));
        assert_eq!(next(&done_so_far, &plans), id("C"));
        done_so_far.push(done("C", ago(1), 60));
        assert_eq!(next(&done_so_far, &plans), id("A"));
    }

    #[test]
    fn stale_plans_are_left_out_unless_all_are() {
        let plans = [plan("Old", ago(60)), plan("New", ago(60))];
        let workouts = [done("Old", ago(60), 60), done("New", ago(5), 60)];
        assert_eq!(
            next_plan(&id("me"), &plans, &workouts, NOW),
            Some(id("New"))
        );
        assert_eq!(
            next_plan(&id("me"), &plans[..1], &workouts, NOW),
            Some(id("Old"))
        );
        assert_eq!(next_plan(&id("me"), &[], &workouts, NOW), None);
    }

    #[test]
    fn repeat_keeps_what_was_done() {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(NOW);
        let mut last = done("A", ago(2), 60);
        last.steps = vec![Step {
            id: id("old-step"),
            exercise: id("row"),
            machine: Some(id("old-machine")),
            target_sets: 4,
            target_reps: 8,
            target_weight: None,
            target_seconds: None,
            replaces: Some(id("pulldown")),
        }];
        let new = repeat(&last, id("gym2"), &[], &[id("me")], &ids, &clock);
        assert_ne!(new.steps[0].id, id("old-step"));
        assert_eq!(new.steps[0].exercise, id("row"));
        assert_eq!(new.steps[0].machine, None);
        assert_eq!(new.steps[0].replaces, None);
        assert_eq!((new.steps[0].target_sets, new.steps[0].target_reps), (4, 8));
        assert_eq!(new.plan, Some(id("A")));
        assert_eq!(new.ended_at, None);
        assert_eq!(new.active_participants(), vec![&id("me")]);
    }

    #[test]
    fn a_plan_from_a_workout_takes_the_usual_reps() {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(NOW);
        let mut w = Workout::start(id("gym"), None, &[], &[id("me")], &ids, &clock);
        for ex in ["press", "skipped"] {
            let step = PlanStep {
                exercise: id(ex),
                machine: None,
                target_sets: 5,
                target_reps: 5,
                target_weight: None,
                target_seconds: None,
            };
            w.add_step(step, &ids, &clock).unwrap();
        }
        let sets = [set(&w, 0, 10, 1), set(&w, 0, 10, 2), set(&w, 0, 8, 3)];
        let plan = plan_from_workout(&w, &sets, &id("me"), " Legs ", &ids, &clock);
        assert_eq!(plan.name, "Legs");
        assert_eq!(plan.steps.len(), 1);
        assert_eq!(plan.steps[0].exercise, id("press"));
        assert_eq!(
            (plan.steps[0].target_sets, plan.steps[0].target_reps),
            (3, 10)
        );
        let tie = [set(&w, 0, 8, 1), set(&w, 0, 10, 2)];
        let plan = plan_from_workout(&w, &tie, &id("me"), "Legs", &ids, &clock);
        assert_eq!(plan.steps[0].target_reps, 10);
    }

    #[test]
    fn the_streak_counts_full_weeks() {
        // 2026-03-02 is a Monday.
        let monday = Day::from_ymd(2026, 3, 16);
        let day = |offset: i32| Day(monday.0 + offset);
        let mut facts: Vec<WorkoutFacts> = [-14, -12, -7, -5, 0].map(|o| fact(day(o))).into();
        assert_eq!(week_streak(&facts, day(2), 2), 2);
        facts.push(fact(day(1)));
        assert_eq!(week_streak(&facts, day(2), 2), 3);
        facts.retain(|f| f.day < day(-7) || f.day >= day(0));
        assert_eq!(week_streak(&facts, day(2), 2), 1);
        assert_eq!(week_streak(&facts, day(2), 0), 0);
    }

    #[test]
    fn a_shorter_month_counts_to_its_end() {
        let facts = [
            fact(Day::from_ymd(2026, 2, 1)),
            fact(Day::from_ymd(2026, 2, 28)),
            fact(Day::from_ymd(2026, 3, 31)),
        ];
        assert_eq!(month_so_far(&facts, Day::from_ymd(2026, 3, 31)), (1, 2));
        assert_eq!(month_so_far(&facts, Day::from_ymd(2026, 3, 27)), (0, 1));
    }

    #[test]
    fn typical_minutes_is_the_rounded_median_of_the_last_five() {
        let workouts: Vec<Workout> = [200, 41, 52, 47, 90, 30]
            .iter()
            .enumerate()
            .map(|(i, m)| done("A", ago(20 - i as i64), *m))
            .collect();
        assert_eq!(typical_minutes(&id("A"), &workouts), Some(45));
        assert_eq!(typical_minutes(&id("B"), &workouts), None);
    }
}
