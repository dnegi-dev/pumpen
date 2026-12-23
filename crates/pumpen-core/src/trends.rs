//! Local days, weeks and months with their totals, the muscle split and the muscle groups not
//! trained lately. Owned by task #231, see the tables and charts design (0229). Pure functions,
//! no I/O; all arithmetic is integer (ADR 0005). The caller supplies the local-time rule as a
//! `day_of` function, so the core never knows a time zone.

use crate::exercise::Exercise;
use crate::logging::Set;
use crate::muscle::BUILTIN;
use crate::record::{RecordId, Timestamp};
use crate::stats::{set_volume, summarize};
use crate::workout::Workout;

const MS_PER_DAY: i64 = 86_400_000;
const CARDIO: &str = "cardio";

/// A calendar day in local time: days since 1970-01-01.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Day(pub i32);

impl Day {
    /// The day of a civil date. Month 1-12, day 1-31.
    pub fn from_ymd(y: i32, m: u32, d: u32) -> Day {
        let y = i64::from(y) - i64::from(m <= 2);
        let era = y.div_euclid(400);
        let yoe = y - era * 400;
        let mp = if m > 2 { m - 3 } else { m + 9 };
        let doy = (153 * i64::from(mp) + 2) / 5 + i64::from(d) - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        Day((era * 146_097 + doe - 719_468) as i32)
    }

    /// The civil date as (year, month 1-12, day 1-31).
    pub fn ymd(self) -> (i32, u32, u32) {
        let z = i64::from(self.0) + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
        let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
        let y = yoe + era * 400 + i64::from(m <= 2);
        (y as i32, m, d)
    }

    /// Day of the week, Monday = 0 to Sunday = 6.
    pub fn weekday(self) -> u32 {
        (i64::from(self.0) + 3).rem_euclid(7) as u32
    }

    /// The UTC day of a point in time.
    pub fn utc(at: Timestamp) -> Day {
        Day::with_offset(at, 0)
    }

    /// The day of a point in time at a fixed offset from UTC in minutes (east is positive).
    pub fn with_offset(at: Timestamp, minutes: i32) -> Day {
        Day((at.0 + i64::from(minutes) * 60_000).div_euclid(MS_PER_DAY) as i32)
    }

    fn plus(self, days: i32) -> Day {
        Day(self.0 + days)
    }
}

/// What a period spans.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PeriodKind {
    /// Monday to Sunday.
    Week,
    /// The first to the last day of a calendar month.
    Month,
}

/// One week or month, identified by its first day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Period {
    pub kind: PeriodKind,
    pub first: Day,
}

impl Period {
    /// The period of `kind` that holds `day`.
    pub fn of(kind: PeriodKind, day: Day) -> Period {
        let first = match kind {
            PeriodKind::Week => day.plus(-(day.weekday() as i32)),
            PeriodKind::Month => {
                let (y, m, _) = day.ymd();
                Day::from_ymd(y, m, 1)
            }
        };
        Period { kind, first }
    }

    /// Number of days: 7, or 28 to 31 for a month.
    pub fn days(&self) -> u32 {
        (self.next().first.0 - self.first.0) as u32
    }

    /// The last day, inclusive.
    pub fn last(&self) -> Day {
        self.next().first.plus(-1)
    }

    /// The period before this one.
    pub fn prev(&self) -> Period {
        let first = match self.kind {
            PeriodKind::Week => self.first.plus(-7),
            PeriodKind::Month => Period::of(PeriodKind::Month, self.first.plus(-1)).first,
        };
        Period {
            kind: self.kind,
            first,
        }
    }

    /// The period after this one.
    pub fn next(&self) -> Period {
        let first = match self.kind {
            PeriodKind::Week => self.first.plus(7),
            PeriodKind::Month => {
                let (y, m, _) = self.first.ymd();
                if m == 12 {
                    Day::from_ymd(y + 1, 1, 1)
                } else {
                    Day::from_ymd(y, m + 1, 1)
                }
            }
        };
        Period {
            kind: self.kind,
            first,
        }
    }

    /// Whether `day` lies in the period.
    pub fn contains(&self, day: Day) -> bool {
        day >= self.first && day <= self.last()
    }
}

/// `n` consecutive periods ending with `period`, oldest first.
pub fn periods_back(period: Period, n: usize) -> Vec<Period> {
    let mut out = Vec::with_capacity(n);
    let mut current = period;
    for _ in 0..n {
        out.push(current);
        current = current.prev();
    }
    out.reverse();
    out
}

/// Length of a stopped set in ms, never negative; 0 for a running set.
fn set_time_ms(set: &Set) -> i64 {
    set.stopped_at
        .map_or(0, |end| (end.0 - set.started_at.0).max(0))
}

fn is_live_stopped(set: &Set) -> bool {
    !set.meta.is_deleted() && set.stopped_at.is_some()
}

fn exercise_of<'a>(exercises: &'a [Exercise], id: &RecordId) -> Option<&'a Exercise> {
    exercises.iter().find(|e| &e.meta.id == id)
}

fn is_cardio(exercise: Option<&Exercise>) -> bool {
    exercise.is_some_and(|e| e.muscles.iter().any(|m| m == CARDIO))
}

/// What one person did in one finished workout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkoutFacts {
    pub workout: RecordId,
    /// Local day of the start.
    pub day: Day,
    pub started_at: Timestamp,
    pub duration_ms: i64,
    pub sets: u32,
    /// Summed volume, only if a set has a weight.
    pub volume: Option<u64>,
    /// Set time of cardio exercises.
    pub cardio_ms: i64,
}

/// The facts of the person's live, ended workouts that hold a live stopped set of the person,
/// oldest first.
pub fn workout_facts(
    person: &RecordId,
    workouts: &[Workout],
    sets: &[Set],
    exercises: &[Exercise],
    day_of: &dyn Fn(Timestamp) -> Day,
) -> Vec<WorkoutFacts> {
    let mut out: Vec<WorkoutFacts> = workouts
        .iter()
        .filter(|w| !w.meta.is_deleted() && w.ended_at.is_some())
        .filter_map(|w| {
            let mine: Vec<&Set> = sets
                .iter()
                .filter(|s| s.workout == w.meta.id && &s.person == person && is_live_stopped(s))
                .collect();
            if mine.is_empty() {
                return None;
            }
            let duration_ms = summarize(w, sets, &[], exercises)
                .into_iter()
                .find(|p| &p.person == person)
                .map_or(0, |p| p.duration_ms);
            let volume = mine
                .iter()
                .any(|s| s.weight.is_some())
                .then(|| mine.iter().map(|s| set_volume(s)).sum());
            let cardio_ms = mine
                .iter()
                .filter(|s| is_cardio(exercise_of(exercises, &s.exercise)))
                .map(|s| set_time_ms(s))
                .sum();
            Some(WorkoutFacts {
                workout: w.meta.id.clone(),
                day: day_of(w.started_at),
                started_at: w.started_at,
                duration_ms,
                sets: mine.len() as u32,
                volume,
                cardio_ms,
            })
        })
        .collect();
    out.sort_by_key(|f| (f.started_at, f.workout.clone()));
    out
}

/// The sums of one period.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PeriodTotal {
    pub workouts: u32,
    pub duration_ms: i64,
    pub sets: u32,
    /// `None` when no workout of the period had a weight set.
    pub volume: Option<u64>,
    pub cardio_ms: i64,
}

/// The sums of the workouts whose day lies in `period`.
pub fn totals(facts: &[WorkoutFacts], period: Period) -> PeriodTotal {
    let mut total = PeriodTotal::default();
    for f in facts.iter().filter(|f| period.contains(f.day)) {
        total.workouts += 1;
        total.duration_ms += f.duration_ms;
        total.sets += f.sets;
        total.cardio_ms += f.cardio_ms;
        if let Some(v) = f.volume {
            total.volume = Some(total.volume.unwrap_or(0) + v);
        }
    }
    total
}

/// Number of different days in `period` with a workout.
pub fn trained_days(facts: &[WorkoutFacts], period: Period) -> u32 {
    let mut days: Vec<Day> = facts
        .iter()
        .filter(|f| period.contains(f.day))
        .map(|f| f.day)
        .collect();
    days.sort();
    days.dedup();
    days.len() as u32
}

/// The place of a workout among those of `period`, oldest first, as `(position, count)`, both
/// counted from 1. `None` when the workout is not in the period.
pub fn position_in_period(
    facts: &[WorkoutFacts],
    workout: &RecordId,
    period: Period,
) -> Option<(u32, u32)> {
    let mut in_period: Vec<&WorkoutFacts> =
        facts.iter().filter(|f| period.contains(f.day)).collect();
    in_period.sort_by_key(|f| (f.started_at, f.workout.clone()));
    let index = in_period.iter().position(|f| &f.workout == workout)?;
    Some((index as u32 + 1, in_period.len() as u32))
}

/// Sets per primary muscle group.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Split {
    /// Muscle key and set count, most sets first.
    pub groups: Vec<(String, u32)>,
    /// Sets of exercises without muscles.
    pub not_set: u32,
    /// Set time of exercises that train `cardio`.
    pub cardio_ms: i64,
}

/// Position of a muscle key in the built-in order; custom keys come after.
fn builtin_rank(key: &str) -> usize {
    BUILTIN
        .iter()
        .position(|m| m.key == key)
        .unwrap_or(BUILTIN.len())
}

/// One count per live stopped set for the primary muscle key. Primary `cardio` is left out of
/// `groups`; its set time, and that of any set with `cardio` as a secondary muscle, goes to
/// `cardio_ms`.
pub fn muscle_split(sets: &[Set], exercises: &[Exercise]) -> Split {
    let mut split = Split::default();
    for set in sets.iter().filter(|s| is_live_stopped(s)) {
        let exercise = exercise_of(exercises, &set.exercise);
        let muscles: &[String] = exercise.map_or(&[], |e| e.muscles.as_slice());
        if is_cardio(exercise) {
            split.cardio_ms += set_time_ms(set);
        }
        match muscles.first() {
            None => split.not_set += 1,
            Some(primary) if primary == CARDIO => {}
            Some(primary) => match split.groups.iter_mut().find(|g| &g.0 == primary) {
                Some(g) => g.1 += 1,
                None => split.groups.push((primary.clone(), 1)),
            },
        }
    }
    split.groups.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| {
            builtin_rank(&a.0)
                .cmp(&builtin_rank(&b.0))
                .then_with(|| a.0.cmp(&b.0))
        })
    });
    split
}

/// Muscle keys (`cardio` excluded) the person did not train in `period` but did in the
/// `lookback` periods before it. A set trains all muscles of its exercise. Sorted in built-in
/// order, then by key.
pub fn not_trained(
    person: &RecordId,
    sets: &[Set],
    exercises: &[Exercise],
    period: Period,
    day_of: &dyn Fn(Timestamp) -> Day,
    lookback: usize,
) -> Vec<String> {
    let earliest = periods_back(period, lookback + 1)[0].first;
    let mut now: Vec<&str> = Vec::new();
    let mut before: Vec<&str> = Vec::new();
    for set in sets
        .iter()
        .filter(|s| &s.person == person && is_live_stopped(s))
    {
        let day = day_of(set.started_at);
        let Some(exercise) = exercise_of(exercises, &set.exercise) else {
            continue;
        };
        let bucket = if period.contains(day) {
            &mut now
        } else if day >= earliest && day < period.first {
            &mut before
        } else {
            continue;
        };
        bucket.extend(exercise.muscles.iter().map(String::as_str));
    }
    let mut keys: Vec<String> = before
        .iter()
        .filter(|k| **k != CARDIO && !now.contains(k))
        .map(|k| k.to_string())
        .collect();
    keys.sort_by(|a, b| builtin_rank(a).cmp(&builtin_rank(b)).then_with(|| a.cmp(b)));
    keys.dedup();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kinds::{ExerciseKind, Measure};
    use crate::record::RecordMeta;
    use crate::units::Grams;
    use crate::workout::{Participant, Step};

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn meta(s: &str) -> RecordMeta {
        RecordMeta::new(id(s), Timestamp(0))
    }

    fn exercise(name: &str, measure: Measure, muscles: &[&str]) -> Exercise {
        Exercise {
            meta: meta(name),
            name: name.to_string(),
            kind: ExerciseKind::Machine,
            measure,
            aliases: vec![],
            muscles: muscles.iter().map(|m| m.to_string()).collect(),
            workout_types: vec![],
        }
    }

    fn exercises() -> Vec<Exercise> {
        vec![
            exercise("press", Measure::Weight, &["chest", "triceps"]),
            exercise("pushdown", Measure::Weight, &["triceps"]),
            exercise("bike", Measure::Duration, &["cardio"]),
            exercise("calf", Measure::Weight, &["calves"]),
            exercise("curl", Measure::Weight, &["forearms"]),
            exercise("misc", Measure::Weight, &[]),
            exercise("rower", Measure::Duration, &["back", "cardio"]),
        ]
    }

    fn ts(day: Day, ms: i64) -> i64 {
        i64::from(day.0) * MS_PER_DAY + ms
    }

    fn workout(wid: &str, person: &str, start: i64, end: Option<i64>) -> Workout {
        Workout {
            meta: meta(wid),
            gym: id("gym"),
            plan: None,
            steps: vec![Step {
                id: id("st"),
                exercise: id("press"),
                machine: None,
                target_sets: 3,
                target_reps: 10,
                target_weight: None,
                target_seconds: None,
                replaces: None,
            }],
            participants: vec![Participant {
                person: id(person),
                joined_at: Timestamp(start),
                left_at: end.map(Timestamp),
            }],
            started_at: Timestamp(start),
            ended_at: end.map(Timestamp),
        }
    }

    fn set(sid: &str, w: &str, p: &str, ex: &str, started: i64, stopped: Option<i64>) -> Set {
        Set {
            meta: meta(sid),
            workout: id(w),
            person: id(p),
            step: id("st"),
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

    fn wset(sid: &str, w: &str, p: &str, ex: &str, at: i64) -> Set {
        let mut s = set(sid, w, p, ex, at, Some(at + 10));
        s.weight = Some(Grams::new(10_000));
        s.reps = Some(10);
        s
    }

    const H: i64 = 3_600_000;

    #[test]
    fn local_day_follows_the_offset() {
        let at = Timestamp(ts(Day::from_ymd(2024, 5, 6), 23 * H + 30 * 60_000));
        assert_eq!(Day::utc(at), Day::from_ymd(2024, 5, 6));
        assert_eq!(Day::with_offset(at, 60), Day::from_ymd(2024, 5, 7));
        assert_eq!(Day::with_offset(at, -60), Day::from_ymd(2024, 5, 6));
    }

    #[test]
    fn civil_round_trip_and_weekday() {
        assert_eq!(Day::from_ymd(1970, 1, 1), Day(0));
        assert_eq!(Day(0).weekday(), 3);
        for d in [Day::from_ymd(2024, 2, 29), Day::from_ymd(1969, 12, 31)] {
            let (y, m, dd) = d.ymd();
            assert_eq!(Day::from_ymd(y, m, dd), d);
        }
        // 2024-05-06 was a Monday
        assert_eq!(Day::from_ymd(2024, 5, 6).weekday(), 0);
        assert_eq!(Day::from_ymd(2024, 5, 12).weekday(), 6);
    }

    #[test]
    fn weeks_start_on_monday() {
        let monday = Day::from_ymd(2024, 5, 6);
        let sunday = Day::from_ymd(2024, 5, 5);
        let wk = |d| Period::of(PeriodKind::Week, d);
        assert_ne!(wk(sunday), wk(monday));
        assert_eq!(wk(monday).first, monday);
        assert_eq!(wk(Day::from_ymd(2024, 5, 12)).first, monday);
        assert_eq!(wk(monday).days(), 7);
        assert_eq!(wk(monday).last(), Day::from_ymd(2024, 5, 12));
        assert_eq!(wk(monday).prev(), wk(sunday));
        assert_eq!(wk(sunday).next(), wk(monday));
    }

    #[test]
    fn months_have_the_right_length() {
        let m = |y, mo| Period::of(PeriodKind::Month, Day::from_ymd(y, mo, 15));
        assert_eq!(m(2023, 2).days(), 28);
        assert_eq!(m(2024, 2).days(), 29);
        assert_eq!(m(2024, 4).days(), 30);
        assert_eq!(m(2024, 1).days(), 31);
        assert_eq!(m(2024, 12).next(), m(2025, 1));
        assert_eq!(m(2025, 1).prev(), m(2024, 12));
        assert_eq!(m(2024, 12).last(), Day::from_ymd(2024, 12, 31));
        assert!(m(2024, 2).contains(Day::from_ymd(2024, 2, 29)));
        assert!(!m(2024, 2).contains(Day::from_ymd(2024, 3, 1)));
    }

    fn day_of(at: Timestamp) -> Day {
        Day::utc(at)
    }

    #[test]
    fn totals_count_one_person() {
        let d = Day::from_ymd(2024, 5, 6);
        let mut workouts = Vec::new();
        let mut sets = Vec::new();
        for (i, (w, p)) in [
            ("w1", "anna"),
            ("w2", "anna"),
            ("w3", "anna"),
            ("w4", "ben"),
        ]
        .into_iter()
        .enumerate()
        {
            let start = ts(d.plus(i as i32), 9 * H);
            workouts.push(workout(w, p, start, Some(start + H)));
            sets.push(wset(&format!("a{i}"), w, p, "press", start + 10));
            sets.push(wset(&format!("b{i}"), w, p, "press", start + 100));
        }
        let facts = workout_facts(&id("anna"), &workouts, &sets, &exercises(), &day_of);
        let week = Period::of(PeriodKind::Week, d);
        let total = totals(&facts, week);
        assert_eq!(total.workouts, 3);
        assert_eq!(total.duration_ms, 3 * H);
        assert_eq!(total.sets, 6);
        assert_eq!(total.volume, Some(6 * 10_000 * 10));
        assert_eq!(trained_days(&facts, week), 3);
        assert_eq!(totals(&facts, week.next()), PeriodTotal::default());
    }

    #[test]
    fn deleted_and_running_are_ignored() {
        let d = Day::from_ymd(2024, 5, 6);
        let start = ts(d, 9 * H);
        let w1 = workout("w1", "anna", start, Some(start + H));
        let mut w2 = workout("w2", "anna", start, Some(start + H));
        w2.meta.soft_delete(Timestamp(5));
        let w3 = workout("w3", "anna", start, None);
        let w4 = workout("w4", "anna", start, Some(start + H));
        let mut s1 = wset("s1", "w1", "anna", "press", start + 10);
        s1.meta.soft_delete(Timestamp(5));
        let sets = vec![
            s1,
            wset("s2", "w1", "anna", "press", start + 20),
            wset("s3", "w2", "anna", "press", start + 20),
            wset("s4", "w3", "anna", "press", start + 20),
            set("s5", "w4", "anna", "press", start + 20, None),
        ];
        let facts = workout_facts(&id("anna"), &[w1, w2, w3, w4], &sets, &exercises(), &day_of);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].sets, 1);
    }

    #[test]
    fn volume_is_none_without_weight_sets() {
        let d = Day::from_ymd(2024, 5, 6);
        let start = ts(d, 9 * H);
        let w = workout("w1", "anna", start, Some(start + H));
        let mut s = set("s1", "w1", "anna", "bike", start, Some(start + 600_000));
        s.level = Some(crate::units::Level::new(5));
        let facts = workout_facts(&id("anna"), &[w], &[s], &exercises(), &day_of);
        assert_eq!(facts[0].volume, None);
        let total = totals(&facts, Period::of(PeriodKind::Week, d));
        assert_eq!(total.volume, None);
        assert_eq!(total.sets, 1);
    }

    #[test]
    fn cardio_time_is_counted_apart() {
        let d = Day::from_ymd(2024, 5, 6);
        let start = ts(d, 9 * H);
        let w = workout("w1", "anna", start, Some(start + H));
        let twelve = 12 * 60_000;
        let sets = vec![
            set("s1", "w1", "anna", "bike", start, Some(start + twelve)),
            wset("s2", "w1", "anna", "press", start + twelve + 1000),
        ];
        let facts = workout_facts(&id("anna"), &[w], &sets, &exercises(), &day_of);
        assert_eq!(facts[0].cardio_ms, twelve);
        let total = totals(&facts, Period::of(PeriodKind::Week, d));
        assert_eq!(total.cardio_ms, twelve);
        let split = muscle_split(&sets, &exercises());
        assert_eq!(split.cardio_ms, twelve);
        assert_eq!(split.groups, vec![("chest".to_string(), 1)]);
    }

    #[test]
    fn secondary_cardio_adds_time_but_counts_for_the_primary() {
        let sets = vec![set("s1", "w1", "anna", "rower", 0, Some(60_000))];
        let split = muscle_split(&sets, &exercises());
        assert_eq!(split.cardio_ms, 60_000);
        assert_eq!(split.groups, vec![("back".to_string(), 1)]);
    }

    #[test]
    fn split_orders_groups_and_counts_unset() {
        let mut sets = Vec::new();
        for i in 0..6 {
            sets.push(wset(&format!("t{i}"), "w1", "anna", "pushdown", 100));
        }
        for i in 0..8 {
            sets.push(wset(&format!("c{i}"), "w1", "anna", "press", 100));
        }
        sets.push(wset("m", "w1", "anna", "misc", 100));
        let mut gone = wset("g", "w1", "anna", "misc", 100);
        gone.meta.soft_delete(Timestamp(1));
        sets.push(gone);
        let split = muscle_split(&sets, &exercises());
        assert_eq!(
            split.groups,
            vec![("chest".to_string(), 8), ("triceps".to_string(), 6)]
        );
        assert_eq!(split.not_set, 1);
        assert_eq!(split.cardio_ms, 0);
    }

    #[test]
    fn split_ties_follow_builtin_order() {
        let sets = vec![
            wset("a", "w", "p", "pushdown", 0),
            wset("b", "w", "p", "press", 0),
        ];
        let split = muscle_split(&sets, &exercises());
        assert_eq!(split.groups[0].0, "chest");
    }

    #[test]
    fn not_trained_finds_lapsed_groups() {
        let this_week = Period::of(PeriodKind::Week, Day::from_ymd(2024, 5, 8));
        let at = |weeks_ago: i32| ts(this_week.first.plus(-7 * weeks_ago + 1), 9 * H);
        let sets = vec![
            wset("s1", "w1", "anna", "press", at(0)),
            wset("s2", "w2", "anna", "calf", at(2)),
            wset("s3", "w3", "anna", "press", at(2)),
            wset("s4", "w4", "ben", "curl", at(1)),
            wset("s5", "w5", "anna", "bike", at(1)),
            wset("s6", "w6", "anna", "curl", at(9)),
        ];
        let keys = not_trained(&id("anna"), &sets, &exercises(), this_week, &day_of, 4);
        assert_eq!(keys, vec!["calves".to_string()]);
    }

    #[test]
    fn periods_back_ends_with_the_period() {
        let week = Period::of(PeriodKind::Week, Day::from_ymd(2024, 5, 8));
        let back = periods_back(week, 12);
        assert_eq!(back.len(), 12);
        assert_eq!(back[11], week);
        for pair in back.windows(2) {
            assert_eq!(pair[0].next(), pair[1]);
        }
    }

    #[test]
    fn position_counts_from_one() {
        let d = Day::from_ymd(2024, 5, 6);
        let mut workouts = Vec::new();
        let mut sets = Vec::new();
        for i in 0..4 {
            let w = format!("w{i}");
            let start = ts(d.plus(i), 9 * H);
            workouts.push(workout(&w, "anna", start, Some(start + H)));
            sets.push(wset(&format!("s{i}"), &w, "anna", "press", start + 10));
        }
        let facts = workout_facts(&id("anna"), &workouts, &sets, &exercises(), &day_of);
        let week = Period::of(PeriodKind::Week, d);
        assert_eq!(position_in_period(&facts, &id("w1"), week), Some((2, 4)));
        assert_eq!(position_in_period(&facts, &id("w1"), week.next()), None);
    }
}
