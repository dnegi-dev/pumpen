//! Workout summary, totals, personal bests, comparison and history rows. Owned by task #195,
//! see the workout flow design (0193). Pure functions, no I/O; all arithmetic is integer (ADR 0005).

use crate::exercise::Exercise;
use crate::kinds::Measure;
use crate::logging::Set;
use crate::record::{RecordId, Timestamp};
use crate::units::{Grams, Level};
use crate::workout::{Skip, Workout};

/// Estimated one-rep max by Epley: `w × (30 + r) / 30`, rounded half up to the gram.
/// `Some(w)` for 1 rep, `None` for 0 reps or more than 10.
pub fn e1rm(weight: Grams, reps: u32) -> Option<Grams> {
    match reps {
        0 => None,
        1 => Some(weight),
        2..=10 => {
            let w = u64::from(weight.get());
            let value = (w * u64::from(30 + reps) * 2 + 30) / 60;
            Some(Grams::new(value as u32))
        }
        _ => None,
    }
}

/// Reps × grams of a stopped set with a weight, else 0.
pub fn set_volume(set: &Set) -> u64 {
    match (set.stopped_at, set.weight, set.reps) {
        (Some(_), Some(w), Some(r)) => u64::from(w.get()) * u64::from(r),
        _ => 0,
    }
}

/// The measure-appropriate total of one exercise.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Total {
    /// Σ reps × grams.
    Volume(u64),
    /// The highest level and the time of all sets.
    Level { max: Level, time_ms: i64 },
    /// The longest set and the time of all sets.
    Time { longest_ms: i64, total_ms: i64 },
}

/// Length of a stopped set in ms, never negative; 0 for a running set.
fn set_time_ms(set: &Set) -> i64 {
    set.stopped_at
        .map_or(0, |end| (end.0 - set.started_at.0).max(0))
}

/// The total of the given sets of one exercise.
pub fn exercise_total(measure: Measure, sets: &[&Set]) -> Total {
    let total_ms: i64 = sets.iter().map(|s| set_time_ms(s)).sum();
    match measure {
        Measure::Weight => Total::Volume(sets.iter().map(|s| set_volume(s)).sum()),
        Measure::Level => Total::Level {
            max: sets
                .iter()
                .filter_map(|s| s.level)
                .max()
                .unwrap_or(Level::new(0)),
            time_ms: total_ms,
        },
        Measure::Duration => Total::Time {
            longest_ms: sets.iter().map(|s| set_time_ms(s)).max().unwrap_or(0),
            total_ms,
        },
    }
}

/// One exercise of a person in a workout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExerciseLine {
    pub exercise: RecordId,
    pub measure: Measure,
    /// Set ids in `stopped_at` order.
    pub sets: Vec<RecordId>,
    pub best_set: Option<RecordId>,
    pub total: Total,
}

/// One person's results in a workout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PersonSummary {
    pub person: RecordId,
    pub duration_ms: i64,
    /// Steps the person did or skipped.
    pub exercises_seen: usize,
    /// Steps with at least one stopped set.
    pub exercises_done: usize,
    /// Steps skipped without a stopped set.
    pub skipped: usize,
    pub sets: usize,
    /// Summed volume, only if the person did a Weight exercise.
    pub volume: Option<u64>,
    /// In the order of the workout's steps.
    pub lines: Vec<ExerciseLine>,
}

/// Whether `a` is a better set than `b` for the measure (strictly), by the tie-break table.
fn better(measure: Measure, a: &Set, b: &Set) -> bool {
    match measure {
        Measure::Weight => (a.weight, a.reps) > (b.weight, b.reps),
        Measure::Level => (a.level, a.reps, set_time_ms(a)) > (b.level, b.reps, set_time_ms(b)),
        Measure::Duration => set_time_ms(a) > set_time_ms(b),
    }
}

/// The best set of the session; the first one wins a full tie.
fn best_of<'a>(measure: Measure, sets: &[&'a Set]) -> Option<&'a Set> {
    let usable = |s: &&Set| match measure {
        Measure::Weight => s.weight.is_some(),
        Measure::Level => s.level.is_some(),
        Measure::Duration => true,
    };
    let mut best: Option<&Set> = None;
    for s in sets.iter().filter(|s| usable(s)) {
        if best.is_none_or(|b| better(measure, s, b)) {
            best = Some(s);
        }
    }
    best
}

fn is_live_stopped(set: &Set) -> bool {
    !set.meta.is_deleted() && set.stopped_at.is_some()
}

/// One summary per participant in join order. Only live, stopped sets of this workout count.
pub fn summarize(
    workout: &Workout,
    sets: &[Set],
    skips: &[Skip],
    exercises: &[Exercise],
) -> Vec<PersonSummary> {
    let wid = &workout.meta.id;
    let live: Vec<&Set> = sets
        .iter()
        .filter(|s| &s.workout == wid && is_live_stopped(s))
        .collect();
    let newest_set = sets
        .iter()
        .filter(|s| &s.workout == wid && !s.meta.is_deleted())
        .map(|s| s.stopped_at.unwrap_or(s.started_at))
        .max();
    let step_index = |step: &RecordId| workout.steps.iter().position(|s| &s.id == step);

    let mut people: Vec<&RecordId> = Vec::new();
    for p in &workout.participants {
        if !people.contains(&&p.person) {
            people.push(&p.person);
        }
    }

    people
        .into_iter()
        .map(|person| {
            let entries: Vec<_> = workout
                .participants
                .iter()
                .filter(|p| &p.person == person)
                .collect();
            let start = entries
                .iter()
                .map(|p| p.joined_at)
                .min()
                .unwrap_or_default();
            let end = if entries.iter().all(|p| p.left_at.is_some()) {
                entries.iter().filter_map(|p| p.left_at).max()
            } else {
                workout.ended_at.or(newest_set)
            }
            .unwrap_or(start);
            let duration_ms = (end.0 - start.0).max(0);

            let mine: Vec<&Set> = live
                .iter()
                .copied()
                .filter(|s| &s.person == person)
                .collect();
            let mut done_steps: Vec<&RecordId> = Vec::new();
            for s in &mine {
                if !done_steps.contains(&&s.step) {
                    done_steps.push(&s.step);
                }
            }
            let mut skipped_steps: Vec<&RecordId> = Vec::new();
            for k in skips
                .iter()
                .filter(|k| &k.workout == wid && &k.person == person && !k.meta.is_deleted())
            {
                if !done_steps.contains(&&k.step) && !skipped_steps.contains(&&k.step) {
                    skipped_steps.push(&k.step);
                }
            }

            // Group by exercise done, ordered by the first step it appears in.
            let mut groups: Vec<(usize, RecordId, Vec<&Set>)> = Vec::new();
            for s in &mine {
                let idx = step_index(&s.step).unwrap_or(usize::MAX);
                match groups.iter_mut().find(|g| g.1 == s.exercise) {
                    Some(g) => {
                        g.0 = g.0.min(idx);
                        g.2.push(s);
                    }
                    None => groups.push((idx, s.exercise.clone(), vec![s])),
                }
            }
            groups.sort_by_key(|g| g.0);
            let lines: Vec<ExerciseLine> = groups
                .into_iter()
                .map(|(_, exercise, mut group)| {
                    group.sort_by_key(|s| s.stopped_at);
                    let measure = exercises
                        .iter()
                        .find(|e| e.meta.id == exercise)
                        .map_or(Measure::Weight, |e| e.measure);
                    ExerciseLine {
                        best_set: best_of(measure, &group).map(|s| s.meta.id.clone()),
                        total: exercise_total(measure, &group),
                        sets: group.iter().map(|s| s.meta.id.clone()).collect(),
                        exercise,
                        measure,
                    }
                })
                .collect();
            let volume = lines.iter().any(|l| l.measure == Measure::Weight).then(|| {
                lines
                    .iter()
                    .map(|l| match l.total {
                        Total::Volume(v) => v,
                        _ => 0,
                    })
                    .sum()
            });

            PersonSummary {
                person: person.clone(),
                duration_ms,
                exercises_seen: done_steps.len() + skipped_steps.len(),
                exercises_done: done_steps.len(),
                skipped: skipped_steps.len(),
                sets: mine.len(),
                volume,
                lines,
            }
        })
        .collect()
}

/// What kind of personal best a set is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BestKind {
    HeaviestWeight,
    BestE1rm,
    HighestLevel,
    LongestSet,
}

/// A set of this workout that beats the person's earlier sets.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Best {
    pub kind: BestKind,
    pub set: RecordId,
}

/// The personal bests of `this_workout` sets against `earlier` sets of the same person and
/// exercise (live, stopped). Empty when `earlier` has none (first time). At most one per kind.
pub fn bests(
    person: &RecordId,
    exercise: &RecordId,
    measure: Measure,
    this_workout: &[Set],
    earlier: &[Set],
) -> Vec<Best> {
    let pick = |sets: &[Set]| -> Vec<Set> {
        sets.iter()
            .filter(|s| &s.person == person && &s.exercise == exercise && is_live_stopped(s))
            .cloned()
            .collect()
    };
    let (now, before) = (pick(this_workout), pick(earlier));
    if before.is_empty() {
        return Vec::new();
    }
    // The best set of `now` by `key`, if its key is strictly above every key in `before`.
    // Among equal keys the tie-break of the measure decides.
    let beat = |key: &dyn Fn(&Set) -> Option<i64>| -> Option<RecordId> {
        let old = before.iter().filter_map(key).max();
        let top = now.iter().filter_map(key).max()?;
        if old.is_some_and(|o| top <= o) {
            return None;
        }
        let tied: Vec<&Set> = now.iter().filter(|s| key(s) == Some(top)).collect();
        best_of(measure, &tied).map(|s| s.meta.id.clone())
    };
    let mut out = Vec::new();
    let mut push = |kind, set: Option<RecordId>| {
        if let Some(set) = set {
            out.push(Best { kind, set });
        }
    };
    match measure {
        Measure::Weight => {
            push(
                BestKind::HeaviestWeight,
                beat(&|s| s.weight.map(|w| i64::from(w.get()))),
            );
            push(
                BestKind::BestE1rm,
                beat(&|s| {
                    let (w, r) = (s.weight?, s.reps?);
                    e1rm(w, r).map(|g| i64::from(g.get()))
                }),
            );
        }
        Measure::Level => push(
            BestKind::HighestLevel,
            beat(&|s| s.level.map(|l| i64::from(l.get()))),
        ),
        Measure::Duration => push(BestKind::LongestSet, beat(&|s| Some(set_time_ms(s)))),
    }
    out
}

/// A personal best in the history: the set that beat the person's earlier sets of an exercise.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BestEvent {
    pub workout: RecordId,
    /// The workout's `started_at`.
    pub at: Timestamp,
    pub exercise: RecordId,
    pub kind: BestKind,
    pub set: RecordId,
}

/// Running maxima of the sets stopped so far, for one exercise.
#[derive(Default)]
struct Maxima {
    count: usize,
    weight: Option<i64>,
    e1rm: Option<i64>,
    level: Option<i64>,
    longest: i64,
}

impl Maxima {
    fn add(&mut self, set: &Set) {
        self.count += 1;
        self.weight = self.weight.max(set.weight.map(|w| i64::from(w.get())));
        let e = set
            .weight
            .zip(set.reps)
            .and_then(|(w, r)| e1rm(w, r))
            .map(|g| i64::from(g.get()));
        self.e1rm = self.e1rm.max(e);
        self.level = self.level.max(set.level.map(|l| i64::from(l.get())));
        self.longest = self.longest.max(set_time_ms(set));
    }
}

/// Every personal best of `person`, oldest workout first, at most one per workout and exercise
/// with the summary's priority (heaviest weight before est. 1RM). "Earlier" are the live
/// stopped sets of live workouts stopped before the workout started; the first workout with an
/// exercise has no event. One pass per exercise over its sets sorted by time.
pub fn best_events(
    person: &RecordId,
    workouts: &[Workout],
    sets: &[Set],
    exercises: &[Exercise],
) -> Vec<BestEvent> {
    let started = |id: &RecordId| {
        workouts
            .iter()
            .find(|w| &w.meta.id == id && !w.meta.is_deleted())
            .map(|w| w.started_at)
    };
    let mut by_exercise: Vec<(&RecordId, Vec<&Set>)> = Vec::new();
    for s in sets
        .iter()
        .filter(|s| &s.person == person && is_live_stopped(s) && started(&s.workout).is_some())
    {
        match by_exercise.iter_mut().find(|(e, _)| *e == &s.exercise) {
            Some((_, group)) => group.push(s),
            None => by_exercise.push((&s.exercise, vec![s])),
        }
    }

    let mut events = Vec::new();
    for (exercise, mut group) in by_exercise {
        let measure = exercises
            .iter()
            .find(|e| &e.meta.id == exercise)
            .map_or(Measure::Weight, |e| e.measure);
        group.sort_by_key(|s| s.stopped_at);
        let mut sessions: Vec<(Timestamp, &RecordId)> = Vec::new();
        for s in &group {
            let at = started(&s.workout).unwrap_or_default();
            if !sessions.iter().any(|(_, w)| *w == &s.workout) {
                sessions.push((at, &s.workout));
            }
        }
        sessions.sort();
        let mut seen = Maxima::default();
        let mut next = 0;
        for (at, workout) in sessions {
            while next < group.len() && group[next].stopped_at.is_some_and(|t| t < at) {
                seen.add(group[next]);
                next += 1;
            }
            if seen.count == 0 {
                continue;
            }
            let now: Vec<&Set> = group
                .iter()
                .copied()
                .filter(|s| &s.workout == workout)
                .collect();
            // The best of `now` by `key`, if its key is strictly above `old`.
            let beat = |old: Option<i64>, key: &dyn Fn(&Set) -> Option<i64>| -> Option<RecordId> {
                let top = now.iter().filter_map(|s| key(s)).max()?;
                if old.is_some_and(|o| top <= o) {
                    return None;
                }
                let tied: Vec<&Set> = now
                    .iter()
                    .copied()
                    .filter(|s| key(s) == Some(top))
                    .collect();
                best_of(measure, &tied).map(|s| s.meta.id.clone())
            };
            let found = match measure {
                Measure::Weight => beat(seen.weight, &|s| s.weight.map(|w| i64::from(w.get())))
                    .map(|set| (BestKind::HeaviestWeight, set))
                    .or_else(|| {
                        beat(seen.e1rm, &|s| {
                            let (w, r) = (s.weight?, s.reps?);
                            e1rm(w, r).map(|g| i64::from(g.get()))
                        })
                        .map(|set| (BestKind::BestE1rm, set))
                    }),
                Measure::Level => beat(seen.level, &|s| s.level.map(|l| i64::from(l.get())))
                    .map(|set| (BestKind::HighestLevel, set)),
                Measure::Duration => beat(Some(seen.longest), &|s| Some(set_time_ms(s)))
                    .map(|set| (BestKind::LongestSet, set)),
            };
            if let Some((kind, set)) = found {
                events.push(BestEvent {
                    workout: workout.clone(),
                    at,
                    exercise: exercise.clone(),
                    kind,
                    set,
                });
            }
        }
    }
    events.sort_by(|a, b| (a.at, &a.workout, &a.exercise).cmp(&(b.at, &b.workout, &b.exercise)));
    events
}

/// The most recent live ended workout with the same plan, started before this one, in which the
/// person has a live stopped set. A workout without a plan has none.
pub fn previous_workout<'a>(
    workout: &Workout,
    person: &RecordId,
    workouts: &'a [Workout],
    sets: &[Set],
) -> Option<&'a Workout> {
    let plan = workout.plan.as_ref()?;
    workouts
        .iter()
        .filter(|w| {
            w.meta.id != workout.meta.id
                && !w.meta.is_deleted()
                && w.ended_at.is_some()
                && w.plan.as_ref() == Some(plan)
                && w.started_at < workout.started_at
                && sets
                    .iter()
                    .any(|s| s.workout == w.meta.id && &s.person == person && is_live_stopped(s))
        })
        .max_by_key(|w| w.started_at)
}

/// How a value changed against last time. The number is the size of the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Up(i64),
    Down(i64),
    Same,
}

impl Change {
    fn of(now: i64, before: i64) -> Self {
        match now.cmp(&before) {
            std::cmp::Ordering::Greater => Change::Up(now - before),
            std::cmp::Ordering::Less => Change::Down(before - now),
            std::cmp::Ordering::Equal => Change::Same,
        }
    }
}

/// This workout against the previous one of the same plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Comparison {
    /// Whole percent, `None` if either volume is missing or the previous one is 0.
    pub volume_percent: Option<i64>,
    /// Per exercise in both: the change of the best set's load (grams, level, or ms longest).
    pub lines: Vec<(RecordId, Change)>,
}

fn best_load(line: &ExerciseLine, sets: &[Set]) -> Option<i64> {
    if let Total::Time { longest_ms, .. } = line.total {
        return Some(longest_ms);
    }
    let best = sets
        .iter()
        .find(|s| Some(&s.meta.id) == line.best_set.as_ref())?;
    match line.measure {
        Measure::Weight => best.weight.map(|w| i64::from(w.get())),
        _ => best.level.map(|l| i64::from(l.get())),
    }
}

/// Compares two summaries of the same person. `sets` must hold the best sets of both.
pub fn compare(this: &PersonSummary, previous: &PersonSummary, sets: &[Set]) -> Comparison {
    let volume_percent = match (this.volume, previous.volume) {
        (Some(now), Some(before)) if before > 0 => {
            let diff = i128::from(now) - i128::from(before);
            let before = i128::from(before);
            // Round half away from zero.
            let scaled = diff * 200 + diff.signum() * before;
            Some((scaled / (2 * before)) as i64)
        }
        _ => None,
    };
    let lines = this
        .lines
        .iter()
        .filter_map(|line| {
            let old = previous
                .lines
                .iter()
                .find(|l| l.exercise == line.exercise)?;
            let change = Change::of(best_load(line, sets)?, best_load(old, sets)?);
            Some((line.exercise.clone(), change))
        })
        .collect();
    Comparison {
        volume_percent,
        lines,
    }
}

/// One row of the history list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRow {
    pub workout: RecordId,
    pub started_at: Timestamp,
    pub duration_ms: i64,
    pub plan: Option<RecordId>,
    /// Participants in join order.
    pub people: Vec<RecordId>,
    /// Live stopped sets of the workout.
    pub sets: usize,
}

/// Live ended workouts, newest first; with a person, only those in which they have a live
/// stopped set.
pub fn history_rows(
    workouts: &[Workout],
    sets: &[Set],
    person: Option<&RecordId>,
) -> Vec<HistoryRow> {
    let mut rows: Vec<HistoryRow> = workouts
        .iter()
        .filter(|w| !w.meta.is_deleted())
        .filter_map(|w| {
            let ended = w.ended_at?;
            let mine: Vec<&Set> = sets
                .iter()
                .filter(|s| s.workout == w.meta.id && is_live_stopped(s))
                .collect();
            if person.is_some_and(|p| !mine.iter().any(|s| &s.person == p)) {
                return None;
            }
            let mut people: Vec<RecordId> = Vec::new();
            for p in &w.participants {
                if !people.contains(&p.person) {
                    people.push(p.person.clone());
                }
            }
            Some(HistoryRow {
                workout: w.meta.id.clone(),
                started_at: w.started_at,
                duration_ms: (ended.0 - w.started_at.0).max(0),
                plan: w.plan.clone(),
                people,
                sets: mine.len(),
            })
        })
        .collect();
    rows.sort_by_key(|r| std::cmp::Reverse(r.started_at));
    rows
}

/// What a progress chart plots per workout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    /// Heaviest weight of the session, in grams.
    BestWeight,
    /// Best estimated one-rep max of the session, in grams.
    E1rm,
    /// Σ reps × grams of the session.
    Volume,
    /// Highest level of the session.
    HighestLevel,
    /// Total reps of the session.
    LevelReps,
    /// Longest set of the session, in ms.
    LongestSet,
    /// Total set time of the session, in ms.
    TotalTime,
}

/// The metrics of a measure; the first one is the default.
pub fn metrics_for(measure: Measure) -> &'static [Metric] {
    match measure {
        Measure::Weight => &[Metric::BestWeight, Metric::E1rm, Metric::Volume],
        Measure::Level => &[Metric::HighestLevel, Metric::LevelReps],
        Measure::Duration => &[Metric::LongestSet, Metric::TotalTime],
    }
}

/// How far back a chart looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Range {
    Months3,
    Year,
    All,
}

const MS_PER_DAY: i64 = 86_400_000;

impl Range {
    /// The oldest time the range includes, `None` for all time.
    pub fn since(self, now: Timestamp) -> Option<Timestamp> {
        match self {
            Range::Months3 => Some(Timestamp(now.0 - 90 * MS_PER_DAY)),
            Range::Year => Some(Timestamp(now.0 - 365 * MS_PER_DAY)),
            Range::All => None,
        }
    }
}

/// One workout of a progress series.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Point {
    /// The start of the session's first set.
    pub at: Timestamp,
    pub workout: RecordId,
    /// Grams for weight metrics, the level number, reps or ms.
    pub value: i64,
    /// The highest value of the series (the latest on a tie).
    pub best: bool,
}

fn session_value(metric: Metric, sets: &[&Set]) -> Option<i64> {
    let grams = |s: &&Set| s.weight.map(|w| i64::from(w.get()));
    let sum = |it: &mut dyn Iterator<Item = i64>| {
        let v: Vec<i64> = it.collect();
        (!v.is_empty()).then(|| v.iter().sum())
    };
    match metric {
        Metric::BestWeight => sets.iter().filter_map(grams).max(),
        Metric::E1rm => sets
            .iter()
            .filter_map(|s| e1rm(s.weight?, s.reps?))
            .map(|g| i64::from(g.get()))
            .max(),
        Metric::Volume => sum(&mut sets
            .iter()
            .filter(|s| s.weight.is_some() && s.reps.is_some())
            .map(|s| set_volume(s) as i64)),
        Metric::HighestLevel => sets
            .iter()
            .filter_map(|s| s.level)
            .map(|l| i64::from(l.get()))
            .max(),
        Metric::LevelReps => sum(&mut sets.iter().filter_map(|s| s.reps.map(i64::from))),
        Metric::LongestSet => sets.iter().map(|s| set_time_ms(s)).max(),
        Metric::TotalTime => Some(sets.iter().map(|s| set_time_ms(s)).sum()),
    }
}

/// One point per workout for the person and exercise: live stopped sets only, oldest first,
/// starting at `since`. Exactly one point is the best, unless there are none.
pub fn session_points(
    person: &RecordId,
    exercise: &RecordId,
    metric: Metric,
    sets: &[Set],
    since: Option<Timestamp>,
) -> Vec<Point> {
    let mut groups: Vec<(&RecordId, Vec<&Set>)> = Vec::new();
    for s in sets
        .iter()
        .filter(|s| &s.person == person && &s.exercise == exercise && is_live_stopped(s))
    {
        match groups.iter_mut().find(|g| g.0 == &s.workout) {
            Some(g) => g.1.push(s),
            None => groups.push((&s.workout, vec![s])),
        }
    }
    let mut points: Vec<Point> = groups
        .into_iter()
        .filter_map(|(workout, group)| {
            let at = group.iter().map(|s| s.started_at).min()?;
            if since.is_some_and(|since| at < since) {
                return None;
            }
            Some(Point {
                at,
                workout: workout.clone(),
                value: session_value(metric, &group)?,
                best: false,
            })
        })
        .collect();
    points.sort_by(|a, b| a.at.cmp(&b.at).then_with(|| a.workout.cmp(&b.workout)));
    let mut best: Option<usize> = None;
    for (i, p) in points.iter().enumerate() {
        if best.is_none_or(|b| p.value >= points[b].value) {
            best = Some(i);
        }
    }
    if let Some(i) = best {
        points[i].best = true;
    }
    points
}

/// The value of a set for a kind of best, with the same key as [`bests`]: grams of weight,
/// grams of est. 1RM, the level, or the set time in ms. `None` when the set has no such value.
pub fn best_value(kind: BestKind, set: &Set) -> Option<i64> {
    match kind {
        BestKind::HeaviestWeight => set.weight.map(|w| i64::from(w.get())),
        BestKind::BestE1rm => {
            let (w, r) = (set.weight?, set.reps?);
            e1rm(w, r).map(|g| i64::from(g.get()))
        }
        BestKind::HighestLevel => set.level.map(|l| i64::from(l.get())),
        BestKind::LongestSet => Some(set_time_ms(set)),
    }
}

/// The best value of `kind` among the person's live stopped sets of the exercise in `earlier`,
/// or `None` without such a set. `best_value(new best) - previous_best` is always above 0.
pub fn previous_best(
    person: &RecordId,
    exercise: &RecordId,
    kind: BestKind,
    earlier: &[Set],
) -> Option<i64> {
    earlier
        .iter()
        .filter(|s| &s.person == person && &s.exercise == exercise && is_live_stopped(s))
        .filter_map(|s| best_value(kind, s))
        .max()
}

/// The heaviest weight lifted at exactly this number of reps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepBest {
    pub reps: u32,
    pub weight: Grams,
    /// The set's `started_at`.
    pub at: Timestamp,
    pub workout: RecordId,
    pub set: RecordId,
}

/// For every rep count from 1 to `max_reps` the heaviest weight (the earliest set on a tie),
/// without the rows that a row with more reps matches or beats in weight. Live stopped sets
/// with a weight only, sorted by reps.
pub fn rep_bests(
    person: &RecordId,
    exercise: &RecordId,
    sets: &[Set],
    max_reps: u32,
) -> Vec<RepBest> {
    let mut rows: Vec<RepBest> = Vec::new();
    for s in sets
        .iter()
        .filter(|s| &s.person == person && &s.exercise == exercise && is_live_stopped(s))
    {
        let (Some(weight), Some(reps)) = (s.weight, s.reps) else {
            continue;
        };
        if reps < 1 || reps > max_reps {
            continue;
        }
        let row = RepBest {
            reps,
            weight,
            at: s.started_at,
            workout: s.workout.clone(),
            set: s.meta.id.clone(),
        };
        match rows.iter_mut().find(|r| r.reps == reps) {
            Some(old) => {
                if (row.weight, std::cmp::Reverse(row.at)) > (old.weight, std::cmp::Reverse(old.at))
                {
                    *old = row;
                }
            }
            None => rows.push(row),
        }
    }
    rows.sort_by_key(|r| r.reps);
    let kept: Vec<RepBest> = rows
        .iter()
        .filter(|r| !rows.iter().any(|o| o.reps > r.reps && o.weight >= r.weight))
        .cloned()
        .collect();
    kept
}

/// The first range of `Months3`, `Year`, `All` in which the exercise has at least `min_sessions`
/// sessions of the person; `All` when none does.
pub fn range_with_data(
    person: &RecordId,
    exercise: &RecordId,
    sets: &[Set],
    now: Timestamp,
    min_sessions: usize,
) -> Range {
    [Range::Months3, Range::Year]
        .into_iter()
        .find(|range| {
            session_points(person, exercise, Metric::LongestSet, sets, range.since(now)).len()
                >= min_sessions
        })
        .unwrap_or(Range::All)
}

/// ISO week number since the epoch: the Thursday of the week, in whole weeks.
fn iso_week_key(at: Timestamp) -> i64 {
    let days = at.0.div_euclid(MS_PER_DAY);
    let weekday = (days + 3).rem_euclid(7); // Monday = 0
    (days - weekday + 3).div_euclid(7)
}

/// Keeps one point per group (the group's highest value, the best point wins in its group;
/// on a tie the later one). The order stays oldest first.
fn thin_by<K: PartialEq>(points: &[Point], key: impl Fn(&Point) -> K) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    let mut group: Vec<&Point> = Vec::new();
    let mut flush = |group: &mut Vec<&Point>| {
        let pick = group
            .iter()
            .copied()
            .reduce(|a, b| {
                if a.best || (!b.best && a.value > b.value) {
                    a
                } else {
                    b
                }
            })
            .cloned();
        out.extend(pick);
        group.clear();
    };
    for p in points {
        if group.last().is_some_and(|l| key(l) != key(p)) {
            flush(&mut group);
        }
        group.push(p);
    }
    flush(&mut group);
    out
}

/// At most `max` points if possible: unchanged when short enough, else one per ISO week, and
/// if still too many one per calendar month. The best point survives with its own value.
pub fn thin(points: &[Point], max: usize) -> Vec<Point> {
    if points.len() <= max {
        return points.to_vec();
    }
    let weekly = thin_by(points, |p| iso_week_key(p.at));
    if weekly.len() <= max {
        return weekly;
    }
    thin_by(&weekly, |p| {
        let (y, m, _) = p.at.to_utc_ymd();
        (y, m)
    })
}

/// The best point and the change from the first to the last point of the series.
/// The change is `None` with fewer than two points.
pub fn headline(points: &[Point]) -> Option<(Point, Option<Change>)> {
    let best = points
        .iter()
        .find(|p| p.best)
        .or_else(|| points.iter().max_by_key(|p| p.value))?;
    let change = match (points.first(), points.last()) {
        (Some(first), Some(last)) if points.len() >= 2 => Some(Change::of(last.value, first.value)),
        _ => None,
    };
    Some((best.clone(), change))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::ExerciseKind;
    use crate::record::RecordMeta;
    use crate::workout::{Participant, Step};

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn meta(s: &str) -> RecordMeta {
        RecordMeta::new(id(s), Timestamp(0))
    }

    fn exercise(name: &str, measure: Measure) -> Exercise {
        Exercise {
            meta: meta(name),
            name: name.to_string(),
            kind: ExerciseKind::Machine,
            measure,
            aliases: vec![],
            muscles: vec![],
            workout_types: vec![],
        }
    }

    fn step(sid: &str, ex: &str) -> Step {
        Step {
            id: id(sid),
            exercise: id(ex),
            machine: None,
            target_sets: 3,
            target_reps: 10,
            target_weight: None,
            target_seconds: None,
            replaces: None,
        }
    }

    fn workout(
        wid: &str,
        plan: Option<&str>,
        start: i64,
        end: Option<i64>,
        people: &[&str],
    ) -> Workout {
        Workout {
            meta: meta(wid),
            gym: id("gym"),
            plan: plan.map(id),
            steps: vec![step("s1", "press"), step("s2", "plank"), step("s3", "bike")],
            participants: people
                .iter()
                .map(|p| Participant {
                    person: id(p),
                    joined_at: Timestamp(start),
                    left_at: end.map(Timestamp),
                })
                .collect(),
            started_at: Timestamp(start),
            ended_at: end.map(Timestamp),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn set(
        sid: &str,
        w: &str,
        p: &str,
        st: &str,
        ex: &str,
        started: i64,
        stopped: Option<i64>,
    ) -> Set {
        Set {
            meta: meta(sid),
            workout: id(w),
            person: id(p),
            step: id(st),
            exercise: id(ex),
            machine: None,
            reps: None,
            weight: None,
            level: None,
            settings: Default::default(),
            started_at: Timestamp(started),
            stopped_at: stopped.map(Timestamp),
        }
    }

    fn wset(sid: &str, w: &str, p: &str, kg_x10: u32, reps: u32, stopped: i64) -> Set {
        let mut s = set(sid, w, p, "s1", "press", stopped - 10, Some(stopped));
        s.weight = Some(Grams::new(kg_x10 * 100));
        s.reps = Some(reps);
        s
    }

    fn exercises() -> Vec<Exercise> {
        vec![
            exercise("press", Measure::Weight),
            exercise("plank", Measure::Duration),
            exercise("bike", Measure::Level),
        ]
    }

    #[test]
    fn e1rm_epley() {
        assert_eq!(e1rm(Grams::new(100_000), 5), Some(Grams::new(116_667)));
        assert_eq!(e1rm(Grams::new(80_000), 1), Some(Grams::new(80_000)));
        assert_eq!(e1rm(Grams::new(80_000), 11), None);
        assert_eq!(e1rm(Grams::new(80_000), 0), None);
        assert!(e1rm(Grams::new(80_000), 10).is_some());
    }

    #[test]
    fn weight_volume_and_total() {
        let w = workout("w", None, 0, Some(1000), &["a"]);
        let sets = vec![
            wset("1", "w", "a", 600, 10, 100),
            wset("2", "w", "a", 600, 10, 200),
            wset("3", "w", "a", 600, 8, 300),
        ];
        let out = summarize(&w, &sets, &[], &exercises());
        assert_eq!(out[0].lines[0].total, Total::Volume(1_680_000));
        assert_eq!(out[0].volume, Some(1_680_000));
        assert_eq!(out[0].sets, 3);
        // 10 reps beat 8 at equal weight; the first of the equal ones wins.
        assert_eq!(out[0].lines[0].best_set, Some(id("1")));
        assert_eq!(out[0].lines[0].sets, vec![id("1"), id("2"), id("3")]);
    }

    #[test]
    fn level_and_duration_totals() {
        let w = workout("w", None, 0, Some(1000), &["a"]);
        let mut b1 = set("b1", "w", "a", "s3", "bike", 0, Some(300));
        b1.level = Some(Level::new(6));
        let mut b2 = set("b2", "w", "a", "s3", "bike", 300, Some(500));
        b2.level = Some(Level::new(8));
        let p1 = set("p1", "w", "a", "s2", "plank", 0, Some(90));
        let p2 = set("p2", "w", "a", "s2", "plank", 100, Some(160));
        let out = summarize(&w, &[b1, b2, p1, p2], &[], &exercises());
        let s = &out[0];
        assert_eq!(s.volume, None);
        // Lines follow the step order: plank (s2) before bike (s3).
        assert_eq!(
            s.lines[0].total,
            Total::Time {
                longest_ms: 90,
                total_ms: 150
            }
        );
        assert_eq!(
            s.lines[1].total,
            Total::Level {
                max: Level::new(8),
                time_ms: 500
            }
        );
        assert_eq!(s.lines[1].best_set, Some(id("b2")));
    }

    #[test]
    fn ignores_deleted_running_and_foreign_sets() {
        let w = workout("w", None, 0, Some(1000), &["a"]);
        let mut deleted = wset("d", "w", "a", 600, 10, 100);
        deleted.meta.soft_delete(Timestamp(5));
        let mut running = wset("r", "w", "a", 600, 10, 200);
        running.stopped_at = None;
        let foreign = wset("f", "other", "a", 600, 10, 300);
        let ok = wset("ok", "w", "a", 100, 1, 400);
        let out = summarize(&w, &[deleted, running, foreign, ok], &[], &exercises());
        assert_eq!(out[0].sets, 1);
        assert_eq!(out[0].volume, Some(10_000));
    }

    #[test]
    fn duration_and_skips() {
        let mut w = workout("w", None, 0, Some(5000), &["a", "b"]);
        w.participants[1].joined_at = Timestamp(1000);
        w.participants[1].left_at = Some(Timestamp(3000));
        let sets = vec![wset("1", "w", "b", 100, 5, 2000)];
        let skip = Skip {
            meta: meta("k"),
            workout: id("w"),
            person: id("b"),
            step: id("s2"),
        };
        let out = summarize(&w, &sets, &[skip], &exercises());
        assert_eq!(out[0].person, id("a"));
        assert_eq!(out[0].duration_ms, 5000);
        assert_eq!(out[1].duration_ms, 2000);
        assert_eq!(out[1].skipped, 1);
        assert_eq!(out[1].exercises_done, 1);
        assert_eq!(out[1].exercises_seen, 2);
    }

    #[test]
    fn running_workout_duration_ends_at_newest_set() {
        let mut w = workout("w", None, 100, None, &["a"]);
        w.participants[0].left_at = None;
        let sets = vec![wset("1", "w", "a", 100, 5, 700)];
        assert_eq!(summarize(&w, &sets, &[], &exercises())[0].duration_ms, 600);
    }

    #[test]
    fn first_time_has_no_bests() {
        let now = vec![wset("1", "w", "a", 800, 8, 100)];
        assert!(bests(&id("a"), &id("press"), Measure::Weight, &now, &[]).is_empty());
    }

    #[test]
    fn weight_bests() {
        let earlier = vec![wset("e", "old", "a", 800, 6, 10)];
        let same_weight = vec![wset("1", "w", "a", 800, 8, 100)];
        let got = bests(
            &id("a"),
            &id("press"),
            Measure::Weight,
            &same_weight,
            &earlier,
        );
        assert_eq!(
            got,
            vec![Best {
                kind: BestKind::BestE1rm,
                set: id("1")
            }]
        );
        let heavier = vec![wset("2", "w", "a", 825, 3, 100)];
        let got = bests(&id("a"), &id("press"), Measure::Weight, &heavier, &earlier);
        assert_eq!(
            got,
            vec![Best {
                kind: BestKind::HeaviestWeight,
                set: id("2")
            }]
        );
        // Another person's earlier sets do not count.
        let got = bests(&id("b"), &id("press"), Measure::Weight, &heavier, &earlier);
        assert!(got.is_empty());
    }

    #[test]
    fn level_and_duration_bests() {
        let mut e = set("e", "old", "a", "s3", "bike", 0, Some(100));
        e.level = Some(Level::new(6));
        let mut n = set("n", "w", "a", "s3", "bike", 0, Some(100));
        n.level = Some(Level::new(7));
        let got = bests(
            &id("a"),
            &id("bike"),
            Measure::Level,
            &[n.clone()],
            &[e.clone()],
        );
        assert_eq!(
            got,
            vec![Best {
                kind: BestKind::HighestLevel,
                set: id("n")
            }]
        );
        n.level = Some(Level::new(6));
        assert!(bests(&id("a"), &id("bike"), Measure::Level, &[n], &[e]).is_empty());

        let pe = set("pe", "old", "a", "s2", "plank", 0, Some(60));
        let pn = set("pn", "w", "a", "s2", "plank", 0, Some(90));
        let got = bests(&id("a"), &id("plank"), Measure::Duration, &[pn], &[pe]);
        assert_eq!(
            got,
            vec![Best {
                kind: BestKind::LongestSet,
                set: id("pn")
            }]
        );
    }

    #[test]
    fn previous_workout_same_plan() {
        let old = workout("old", Some("push"), 100, Some(200), &["a"]);
        let older = workout("older", Some("push"), 10, Some(20), &["a"]);
        let other = workout("other", Some("pull"), 150, Some(250), &["a"]);
        let this = workout("this", Some("push"), 300, Some(400), &["a"]);
        let sets = vec![
            wset("1", "old", "a", 100, 5, 150),
            wset("2", "older", "a", 100, 5, 15),
            wset("3", "other", "a", 100, 5, 160),
        ];
        let all = vec![older, old, other, this.clone()];
        let got = previous_workout(&this, &id("a"), &all, &sets).unwrap();
        assert_eq!(got.meta.id, id("old"));
        // The person did not log in "old" -> falls back to the older one.
        let got = previous_workout(&this, &id("b"), &all, &sets);
        assert!(got.is_none());
        let planless = workout("p", None, 500, Some(600), &["a"]);
        assert!(previous_workout(&planless, &id("a"), &all, &sets).is_none());
    }

    #[test]
    fn compare_changes() {
        let w1 = workout("w1", Some("p"), 0, Some(100), &["a"]);
        let w2 = workout("w2", Some("p"), 200, Some(300), &["a"]);
        let s1 = vec![wset("a1", "w1", "a", 600, 8, 50), {
            let mut s = wset("a2", "w1", "a", 700, 5, 80);
            s.reps = Some(5);
            s
        }];
        let s2 = vec![wset("b1", "w2", "a", 625, 8, 250)];
        let prev = &summarize(&w1, &s1, &[], &exercises())[0];
        let this = &summarize(&w2, &s2, &[], &exercises())[0];
        let mut all = s1.clone();
        all.extend(s2.clone());
        let c = compare(this, prev, &all);
        // Best of last time was 70 kg; now 62.5 kg.
        assert_eq!(c.lines, vec![(id("press"), Change::Down(7500))]);
        let c = compare(prev, this, &all);
        assert_eq!(c.lines, vec![(id("press"), Change::Up(7500))]);

        let mut a = this.clone();
        a.lines[0].best_set = Some(id("b1"));
        let mut b = this.clone();
        b.lines[0].best_set = Some(id("b1"));
        assert_eq!(compare(&a, &b, &all).lines[0].1, Change::Same);
    }

    #[test]
    fn compare_volume_percent_and_up() {
        let mut this = PersonSummary {
            person: id("a"),
            duration_ms: 0,
            exercises_seen: 0,
            exercises_done: 0,
            skipped: 0,
            sets: 0,
            volume: Some(4_000_000),
            lines: vec![],
        };
        let mut prev = this.clone();
        prev.volume = Some(4_250_000);
        assert_eq!(compare(&this, &prev, &[]).volume_percent, Some(-6));
        assert_eq!(compare(&prev, &this, &[]).volume_percent, Some(6));
        prev.volume = Some(0);
        assert_eq!(compare(&this, &prev, &[]).volume_percent, None);
        this.volume = None;
        prev.volume = Some(10);
        assert_eq!(compare(&this, &prev, &[]).volume_percent, None);

        // Heavier best gives Up(2500).
        let w1 = workout("w1", Some("p"), 0, Some(100), &["a"]);
        let w2 = workout("w2", Some("p"), 200, Some(300), &["a"]);
        let s1 = vec![wset("a1", "w1", "a", 800, 5, 50)];
        let s2 = vec![wset("b1", "w2", "a", 825, 5, 250)];
        let prev = &summarize(&w1, &s1, &[], &exercises())[0];
        let this = &summarize(&w2, &s2, &[], &exercises())[0];
        let all: Vec<Set> = s1.into_iter().chain(s2).collect();
        assert_eq!(compare(this, prev, &all).lines[0].1, Change::Up(2500));
    }

    #[test]
    fn history_rows_filter_and_order() {
        let a = workout("a", Some("p"), 100, Some(200), &["x", "y"]);
        let b = workout("b", None, 300, Some(450), &["x"]);
        let running = workout("r", None, 500, None, &["x"]);
        let mut gone = workout("g", None, 600, Some(700), &["x"]);
        gone.meta.soft_delete(Timestamp(1));
        let sets = vec![
            wset("1", "a", "y", 100, 5, 150),
            wset("2", "b", "x", 100, 5, 350),
            wset("3", "r", "x", 100, 5, 550),
            wset("4", "g", "x", 100, 5, 650),
        ];
        let all = vec![a, b, running, gone];
        let rows = history_rows(&all, &sets, None);
        assert_eq!(
            rows.iter().map(|r| r.workout.as_str()).collect::<Vec<_>>(),
            ["b", "a"]
        );
        assert_eq!(rows[0].duration_ms, 150);
        assert_eq!(rows[1].people, vec![id("x"), id("y")]);
        let rows = history_rows(&all, &sets, Some(&id("y")));
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].workout, id("a"));
        assert_eq!(rows[0].sets, 1);
    }

    fn day(n: i64) -> i64 {
        n * 86_400_000
    }

    fn at_day(sid: &str, w: &str, d: i64, kg_x10: u32, reps: u32) -> Set {
        let mut s = wset(sid, w, "a", kg_x10, reps, day(d) + 100);
        s.started_at = Timestamp(day(d));
        s
    }

    #[test]
    fn session_points_best_weight() {
        let sets = vec![
            at_day("1", "w1", 1, 600, 8),
            at_day("2", "w1", 1, 700, 5),
            at_day("3", "w3", 30, 800, 5),
            at_day("4", "w2", 10, 650, 8),
        ];
        let pts = session_points(&id("a"), &id("press"), Metric::BestWeight, &sets, None);
        let v: Vec<(i64, bool)> = pts.iter().map(|p| (p.value, p.best)).collect();
        assert_eq!(v, vec![(70_000, false), (65_000, false), (80_000, true)]);
        assert_eq!(pts[0].at, Timestamp(day(1)));
        assert_eq!(pts[2].workout, id("w3"));
        let vol = session_points(&id("a"), &id("press"), Metric::Volume, &sets, None);
        assert_eq!(vol[0].value, 60_000 * 8 + 70_000 * 5);
    }

    #[test]
    fn session_points_ignore_foreign_running_deleted() {
        let mut other_person = at_day("1", "w1", 1, 900, 5);
        other_person.person = id("b");
        let mut other_ex = at_day("2", "w1", 1, 900, 5);
        other_ex.exercise = id("squat");
        let mut running = at_day("3", "w1", 1, 900, 5);
        running.stopped_at = None;
        let mut deleted = at_day("4", "w1", 1, 900, 5);
        deleted.meta.soft_delete(Timestamp(1));
        let ok = at_day("5", "w2", 2, 500, 5);
        let sets = vec![other_person, other_ex, running, deleted, ok];
        let pts = session_points(&id("a"), &id("press"), Metric::BestWeight, &sets, None);
        assert_eq!(pts.len(), 1);
        assert_eq!(pts[0].value, 50_000);
        assert!(pts[0].best);
    }

    #[test]
    fn e1rm_point_skips_high_rep_sessions() {
        let sets = vec![at_day("1", "w1", 1, 400, 12), at_day("2", "w2", 2, 400, 10)];
        let pts = session_points(&id("a"), &id("press"), Metric::E1rm, &sets, None);
        assert_eq!(pts.len(), 1);
        assert_eq!(pts[0].workout, id("w2"));
    }

    #[test]
    fn since_leaves_out_older_sessions() {
        let now = Timestamp(day(400));
        let sets = vec![
            at_day("1", "w1", 100, 400, 5),
            at_day("2", "w2", 350, 400, 5),
        ];
        let since = Range::Months3.since(now);
        assert_eq!(since, Some(Timestamp(day(310))));
        let pts = session_points(&id("a"), &id("press"), Metric::BestWeight, &sets, since);
        assert_eq!(pts.len(), 1);
        assert_eq!(pts[0].workout, id("w2"));
        assert_eq!(Range::Year.since(now), Some(Timestamp(day(35))));
        assert_eq!(Range::All.since(now), None);
    }

    fn series(n: usize, step_days: i64) -> Vec<Point> {
        let mut pts: Vec<Point> = (0..n)
            .map(|i| Point {
                at: Timestamp(day(i as i64 * step_days)),
                workout: id(&format!("w{i}")),
                value: 50_000 + (i as i64 * 37) % 9_000,
                best: false,
            })
            .collect();
        let best = pts
            .iter()
            .enumerate()
            .max_by_key(|(_, p)| p.value)
            .unwrap()
            .0;
        pts[best].best = true;
        pts
    }

    #[test]
    fn thin_long_series_keeps_best_and_order() {
        let pts = series(200, 5); // about 2.7 years
        let thinned = thin(&pts, 60);
        assert!(thinned.len() <= 60, "{}", thinned.len());
        assert!(thinned.windows(2).all(|w| w[0].at < w[1].at));
        let best = pts.iter().find(|p| p.best).unwrap();
        assert!(thinned.iter().any(|p| p == best));
        assert_eq!(thinned.iter().filter(|p| p.best).count(), 1);
    }

    #[test]
    fn thin_short_series_unchanged() {
        let pts = series(40, 3);
        assert_eq!(thin(&pts, 60), pts);
    }

    #[test]
    fn thin_goes_weekly_first() {
        let pts = series(70, 1); // 70 days: 11 ISO weeks fit
        let thinned = thin(&pts, 60);
        assert!(thinned.len() < 60 && thinned.len() >= 10);
    }

    #[test]
    fn headline_best_and_change() {
        let pts = series(5, 7);
        let (best, change) = headline(&pts).unwrap();
        assert!(best.best);
        let expected = Change::of(pts[4].value, pts[0].value);
        assert_eq!(change, Some(expected));
        assert!(headline(&pts[..1]).unwrap().1.is_none());
        assert!(headline(&[]).is_none());
    }

    #[test]
    fn metrics_per_measure() {
        assert_eq!(
            metrics_for(Measure::Weight),
            [Metric::BestWeight, Metric::E1rm, Metric::Volume]
        );
        assert_eq!(
            metrics_for(Measure::Level),
            [Metric::HighestLevel, Metric::LevelReps]
        );
        assert_eq!(
            metrics_for(Measure::Duration),
            [Metric::LongestSet, Metric::TotalTime]
        );
    }

    fn event_fixture() -> (Vec<Workout>, Vec<Set>) {
        let mut workouts = Vec::new();
        let mut sets = Vec::new();
        let mut seed: u64 = 12345;
        let mut rnd = |n: u64| {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        for i in 0..10i64 {
            let start = i * 10_000;
            let wid = format!("w{i}");
            workouts.push(workout(&wid, None, start, Some(start + 9000), &["a", "b"]));
            for j in 0..4i64 {
                let at = start + 100 + j * 1000;
                let mut press = wset(
                    &format!("p{i}{j}"),
                    &wid,
                    "a",
                    (500 + rnd(6) * 25 + i as u64 * 10) as u32,
                    1 + rnd(12) as u32,
                    at,
                );
                if rnd(5) == 0 {
                    press.meta.soft_delete(Timestamp(1));
                }
                sets.push(press);
                let mut bike = set(
                    &format!("b{i}{j}"),
                    &wid,
                    "a",
                    "s3",
                    "bike",
                    at,
                    Some(at + 50),
                );
                bike.level = Some(Level::new(3 + rnd(3) as u32 + i as u32 / 3));
                sets.push(bike);
                sets.push(set(
                    &format!("k{i}{j}"),
                    &wid,
                    "a",
                    "s2",
                    "plank",
                    at,
                    Some(at + 20 + rnd(60) as i64 + i * 4),
                ));
                sets.push(wset(&format!("o{i}{j}"), &wid, "b", 900, 5, at));
            }
        }
        (workouts, sets)
    }

    #[test]
    fn best_events_agree_with_bests() {
        let (workouts, sets) = event_fixture();
        let got = best_events(&id("a"), &workouts, &sets, &exercises());
        let mut expected = Vec::new();
        for w in &workouts {
            for ex in exercises() {
                let this: Vec<Set> = sets
                    .iter()
                    .filter(|s| s.workout == w.meta.id && s.exercise == ex.meta.id)
                    .cloned()
                    .collect();
                let earlier: Vec<Set> = sets
                    .iter()
                    .filter(|s| s.stopped_at.is_some_and(|t| t < w.started_at))
                    .cloned()
                    .collect();
                if let Some(b) = bests(&id("a"), &ex.meta.id, ex.measure, &this, &earlier).first() {
                    expected.push(BestEvent {
                        workout: w.meta.id.clone(),
                        at: w.started_at,
                        exercise: ex.meta.id.clone(),
                        kind: b.kind,
                        set: b.set.clone(),
                    });
                }
            }
        }
        assert!(expected.len() > 8, "{}", expected.len());
        for kind in [
            BestKind::HeaviestWeight,
            BestKind::HighestLevel,
            BestKind::LongestSet,
        ] {
            assert!(expected.iter().any(|e| e.kind == kind), "{kind:?}");
        }
        let key = |e: &BestEvent| (e.at, e.exercise.clone());
        expected.sort_by_key(key);
        let mut got_sorted = got.clone();
        got_sorted.sort_by_key(key);
        assert_eq!(got_sorted, expected);
        assert!(got.windows(2).all(|p| p[0].at <= p[1].at));
    }

    #[test]
    fn best_events_none_for_a_single_session() {
        let w = workout("w", None, 0, Some(1000), &["a"]);
        let sets = vec![wset("1", "w", "a", 800, 8, 100)];
        assert!(best_events(&id("a"), &[w], &sets, &exercises()).is_empty());
    }

    #[test]
    fn best_events_weight_beats_e1rm() {
        let old = workout("old", None, 0, Some(1000), &["a"]);
        let new = workout("new", None, 2000, Some(3000), &["a"]);
        let sets = vec![
            wset("e", "old", "a", 800, 6, 100),
            wset("1", "new", "a", 825, 3, 2100),
            wset("2", "new", "a", 800, 12, 2200),
        ];
        let got = best_events(&id("a"), &[old, new], &sets, &exercises());
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].kind, BestKind::HeaviestWeight);
        assert_eq!(got[0].set, id("1"));
        assert_eq!(got[0].at, Timestamp(2000));
    }

    #[test]
    fn best_events_ignore_removed_records() {
        let old = workout("old", None, 0, Some(1000), &["a"]);
        let mut gone = workout("gone", None, 1500, Some(1800), &["a"]);
        gone.meta.soft_delete(Timestamp(5));
        let new = workout("new", None, 2000, Some(3000), &["a"]);
        let mut removed_set = wset("x", "old", "a", 1000, 5, 100);
        removed_set.meta.soft_delete(Timestamp(5));
        let sets = vec![
            wset("e", "old", "a", 800, 6, 200),
            removed_set,
            // A huge set in a removed workout must not block the new best.
            wset("g", "gone", "a", 2000, 5, 1600),
            wset("1", "new", "a", 825, 3, 2100),
        ];
        let got = best_events(&id("a"), &[old, gone, new], &sets, &exercises());
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].workout, id("new"));
    }

    #[test]
    fn best_events_ignore_other_people() {
        let old = workout("old", None, 0, Some(1000), &["a", "b"]);
        let new = workout("new", None, 2000, Some(3000), &["a", "b"]);
        let sets = vec![
            wset("e", "old", "a", 800, 6, 100),
            wset("b1", "old", "b", 500, 6, 100),
            wset("1", "new", "a", 700, 3, 2100),
            wset("b2", "new", "b", 900, 3, 2100),
        ];
        assert!(best_events(&id("a"), &[old.clone(), new.clone()], &sets, &exercises()).is_empty());
        let got = best_events(&id("b"), &[old, new], &sets, &exercises());
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].set, id("b2"));
    }

    fn rset(sid: &str, w: &str, p: &str, grams: u32, reps: u32, started: i64) -> Set {
        let mut s = wset(sid, w, p, 0, reps, started + 10);
        s.weight = Some(Grams::new(grams));
        s.started_at = Timestamp(started);
        s
    }

    #[test]
    fn previous_best_per_kind() {
        let earlier = vec![
            rset("1", "o", "a", 77_500, 8, 10),
            rset("2", "o", "a", 75_000, 10, 20),
        ];
        let p = id("a");
        let ex = id("press");
        assert_eq!(
            previous_best(&p, &ex, BestKind::HeaviestWeight, &earlier),
            Some(77_500)
        );
        let e = |g, r| i64::from(e1rm(Grams::new(g), r).unwrap().get());
        assert_eq!(
            previous_best(&p, &ex, BestKind::BestE1rm, &earlier),
            Some(e(77_500, 8).max(e(75_000, 10)))
        );
        assert_eq!(previous_best(&p, &ex, BestKind::HeaviestWeight, &[]), None);
        assert_eq!(
            previous_best(&id("b"), &ex, BestKind::HeaviestWeight, &earlier),
            None
        );
        assert_eq!(
            previous_best(&p, &id("bike"), BestKind::HighestLevel, &earlier),
            None
        );
    }

    #[test]
    fn new_best_beats_previous_best() {
        let earlier = vec![
            rset("e", "old", "a", 80_000, 6, 10),
            {
                let mut b = set("eb", "old", "a", "s3", "bike", 0, Some(100));
                b.level = Some(Level::new(6));
                b
            },
            set("ep", "old", "a", "s2", "plank", 0, Some(60)),
        ];
        let mut nb = set("nb", "w", "a", "s3", "bike", 0, Some(100));
        nb.level = Some(Level::new(7));
        let now = vec![
            rset("n1", "w", "a", 82_500, 3, 200),
            rset("n2", "w", "a", 80_000, 8, 210),
            nb,
            set("np", "w", "a", "s2", "plank", 0, Some(90)),
        ];
        let mut checked = Vec::new();
        for (ex, measure) in [
            ("press", Measure::Weight),
            ("bike", Measure::Level),
            ("plank", Measure::Duration),
        ] {
            for b in bests(&id("a"), &id(ex), measure, &now, &earlier) {
                let set = now.iter().find(|s| s.meta.id == b.set).unwrap();
                let new = best_value(b.kind, set).unwrap();
                let old = previous_best(&id("a"), &id(ex), b.kind, &earlier).unwrap();
                assert!(new - old > 0, "{:?}", b.kind);
                checked.push(b.kind);
            }
        }
        for kind in [
            BestKind::HeaviestWeight,
            BestKind::BestE1rm,
            BestKind::HighestLevel,
            BestKind::LongestSet,
        ] {
            assert!(checked.contains(&kind), "{kind:?}");
        }
    }

    #[test]
    fn rep_bests_keep_the_useful_rows() {
        let sets = vec![
            rset("1", "w", "a", 100_000, 1, 10),
            rset("2", "w", "a", 90_000, 5, 20),
            rset("3", "w", "a", 85_000, 5, 30),
            rset("4", "w", "a", 80_000, 8, 40),
            rset("5", "w", "a", 80_000, 6, 50),
            rset("6", "w", "a", 75_000, 10, 60),
        ];
        let rows = rep_bests(&id("a"), &id("press"), &sets, 12);
        let got: Vec<(u32, u32)> = rows.iter().map(|r| (r.reps, r.weight.get())).collect();
        assert_eq!(
            got,
            vec![(1, 100_000), (5, 90_000), (8, 80_000), (10, 75_000)]
        );
    }

    #[test]
    fn rep_bests_tie_goes_to_the_earlier_set() {
        let sets = vec![
            rset("late", "w2", "a", 90_000, 5, 500),
            rset("early", "w1", "a", 90_000, 5, 100),
        ];
        let rows = rep_bests(&id("a"), &id("press"), &sets, 12);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].set, id("early"));
        assert_eq!(rows[0].at, Timestamp(100));
        assert_eq!(rows[0].workout, id("w1"));
    }

    #[test]
    fn rep_bests_ignore_what_does_not_count() {
        let mut removed = rset("rm", "w", "a", 120_000, 3, 10);
        removed.meta.soft_delete(Timestamp(1));
        let mut no_weight = rset("nw", "w", "a", 0, 4, 10);
        no_weight.weight = None;
        let sets = vec![
            rset("ok", "w", "a", 50_000, 2, 10),
            rset("many", "w", "a", 40_000, 15, 10),
            removed,
            rset("other", "w", "b", 120_000, 3, 10),
            no_weight,
            set("running", "w", "a", "s1", "press", 0, None),
        ];
        let rows = rep_bests(&id("a"), &id("press"), &sets, 12);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].set, id("ok"));
    }

    #[test]
    fn range_with_data_widens() {
        let day = MS_PER_DAY;
        let now = Timestamp(1000 * day);
        let ex = |name: &str, ago: i64| {
            let mut s = set(name, name, "a", "s2", "plank", now.0 - ago * day, None);
            s.stopped_at = Some(Timestamp(s.started_at.0 + 60));
            s
        };
        let (p, e) = (id("a"), id("plank"));
        let recent = vec![ex("a", 5), ex("b", 20)];
        assert_eq!(range_with_data(&p, &e, &recent, now, 2), Range::Months3);
        let older = vec![ex("a", 150), ex("b", 160)];
        assert_eq!(range_with_data(&p, &e, &older, now, 2), Range::Year);
        let far = vec![ex("a", 100), ex("b", 830)];
        assert_eq!(range_with_data(&p, &e, &far, now, 2), Range::All);
        assert_eq!(range_with_data(&p, &e, &[], now, 2), Range::All);
    }
}
