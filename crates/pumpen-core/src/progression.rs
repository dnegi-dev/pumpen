//! Next-set suggestion with a rule the owner can read, and the gain of a set over last time.
//! Owned by task #255, see the workout experience design (0253, "Earlier performance and
//! suggestions"). Pure functions, no I/O; all arithmetic is integer (ADR 0005). Every threshold
//! below is an assumption of that design.

use crate::kinds::Measure;
use crate::logging::Set;
use crate::record::{RecordId, Timestamp};
use crate::units::{Grams, Level};
use crate::weights::WeightList;

const WEEK_MS: i64 = 7 * 86_400_000;

/// Sets lighter than the heaviest of last time are warm-ups and do not count (assumption).
pub const WARMUP_LIGHTER: bool = true;
/// Last time at least this long ago (6 weeks): start again at the same load (assumption).
pub const LONG_BREAK_MS: i64 = 6 * WEEK_MS;
/// The best set of two workouts in a row this many reps below the target is "well short":
/// go one step lighter (assumption).
pub const WELL_SHORT_REPS: u32 = 3;
/// The highest machine level.
pub const LEVEL_MAX: u32 = 30;
/// The lowest machine level.
pub const LEVEL_MIN: u32 = 1;

/// A weight or a machine level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Load {
    Weight(Grams),
    Level(Level),
}

/// Why a load was suggested, with the numbers the screen shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// Last time was at least [`LONG_BREAK_MS`] ago.
    LongBreak { weeks: u32 },
    /// All working sets reached the target reps, so the load goes up.
    AllHit { sets: u32, reps: u32, load: Load },
    /// All sets hit, but there is no higher load.
    TopOfList { load: Load },
    /// The best set was well short of the target twice in a row, so the load goes down.
    ShortTwice { reps: u32, load: Load },
    /// Well short twice, but there is no lighter load.
    BottomOfList { load: Load },
    /// Some sets fell short: stay and try again. `done` holds the reps of the working sets.
    SomeShort {
        done: Vec<u32>,
        load: Load,
        reps: u32,
    },
}

/// A suggested load and reps with the reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Suggestion {
    pub load: Load,
    pub reps: u32,
    pub reason: Reason,
}

/// What `suggest` looks at.
#[derive(Debug, Clone, Copy)]
pub struct SuggestInput<'a> {
    pub measure: Measure,
    pub target_sets: u32,
    pub target_reps: u32,
    /// The person's sets of this exercise in the most recent other workout, see
    /// [`crate::logging::last_time`].
    pub last: &'a [&'a Set],
    /// The same for the workout before that, see [`session_before`].
    pub before_last: &'a [&'a Set],
    /// The weight list for a Weight exercise.
    pub list: Option<&'a WeightList>,
    pub now: Timestamp,
}

fn is_live_stopped(set: &Set) -> bool {
    !set.meta.is_deleted() && set.stopped_at.is_some()
}

/// The live stopped sets of the person and exercise in the second most recent other workout
/// (by its newest `stopped_at`): the one before [`crate::logging::last_time`]'s, in `stopped_at`
/// order. Empty if there is none.
pub fn session_before<'a>(
    person: &RecordId,
    exercise: &RecordId,
    workout: &RecordId,
    sets: &'a [Set],
) -> Vec<&'a Set> {
    let candidates = || {
        sets.iter().filter(|s| {
            &s.person == person
                && &s.exercise == exercise
                && &s.workout != workout
                && is_live_stopped(s)
        })
    };
    let mut newest: Vec<(Option<Timestamp>, &RecordId)> = Vec::new();
    for s in candidates() {
        match newest.iter_mut().find(|(_, w)| *w == &s.workout) {
            Some(entry) => entry.0 = entry.0.max(s.stopped_at),
            None => newest.push((s.stopped_at, &s.workout)),
        }
    }
    newest.sort();
    let Some((_, second)) = newest.iter().rev().nth(1) else {
        return Vec::new();
    };
    let mut out: Vec<&Set> = candidates().filter(|s| &s.workout == *second).collect();
    out.sort_by_key(|s| s.stopped_at);
    out
}

fn load_of(set: &Set, measure: Measure) -> Option<Load> {
    match measure {
        Measure::Weight => set.weight.map(Load::Weight),
        Measure::Level => set.level.map(Load::Level),
        Measure::Duration => None,
    }
}

fn load_key(load: Load) -> u32 {
    match load {
        Load::Weight(g) => g.get(),
        Load::Level(l) => l.get(),
    }
}

/// The live stopped sets at `load`, in the given order.
fn at_load<'a>(sets: &[&'a Set], measure: Measure, load: Load) -> Vec<&'a Set> {
    sets.iter()
        .copied()
        .filter(|s| is_live_stopped(s) && load_of(s, measure) == Some(load))
        .collect()
}

/// The load one step above or below, or `None` at the end of the list or the level range.
fn step(load: Load, up: bool, list: Option<&WeightList>) -> Option<Load> {
    match load {
        Load::Weight(g) => {
            let list = list?;
            let next = if up {
                list.next_after(g)
            } else {
                list.prev_before(g)
            };
            next.map(Load::Weight)
        }
        Load::Level(l) => {
            let v = l.get();
            if up {
                (v < LEVEL_MAX).then(|| Load::Level(Level::new(v + 1)))
            } else {
                (v > LEVEL_MIN).then(|| Load::Level(Level::new(v - 1)))
            }
        }
    }
}

/// The load and reps of the first set of an exercise, from the last two workouts with it, or
/// `None` without a last time or for a Duration exercise. A Weight exercise without a list
/// never goes up or down, as if it were at the end of the list.
pub fn suggest(input: SuggestInput<'_>) -> Option<Suggestion> {
    let SuggestInput {
        measure,
        target_sets,
        target_reps,
        last,
        before_last,
        list,
        now,
    } = input;
    if measure == Measure::Duration {
        return None;
    }
    let last: Vec<&Set> = last
        .iter()
        .copied()
        .filter(|s| is_live_stopped(s))
        .collect();
    let working_load = last
        .iter()
        .filter_map(|s| load_of(s, measure))
        .max_by_key(|l| load_key(*l))?;
    let working = if WARMUP_LIGHTER {
        at_load(&last, measure, working_load)
    } else {
        last.clone()
    };
    let same = |reason: Reason| Suggestion {
        load: working_load,
        reps: target_reps,
        reason,
    };

    let newest = last.iter().filter_map(|s| s.stopped_at).max()?;
    let since = now.0 - newest.0;
    if since >= LONG_BREAK_MS {
        let weeks = (since / WEEK_MS) as u32;
        return Some(same(Reason::LongBreak { weeks }));
    }

    let reps_of = |s: &&Set| s.reps.unwrap_or(0);
    if working.len() as u32 >= target_sets && working.iter().all(|s| reps_of(&s) >= target_reps) {
        return Some(match step(working_load, true, list) {
            Some(load) => Suggestion {
                load,
                reps: target_reps,
                reason: Reason::AllHit {
                    sets: working.len() as u32,
                    reps: target_reps,
                    load: working_load,
                },
            },
            None => same(Reason::TopOfList { load: working_load }),
        });
    }

    let best_reps = |sets: &[&Set]| sets.iter().map(reps_of).max();
    let before: Vec<&Set> = at_load(before_last, measure, working_load);
    let well_short = |reps: Option<u32>| reps.is_some_and(|r| r + WELL_SHORT_REPS <= target_reps);
    if well_short(best_reps(&working)) && well_short(best_reps(&before)) {
        return Some(match step(working_load, false, list) {
            Some(load) => Suggestion {
                load,
                reps: target_reps,
                reason: Reason::ShortTwice {
                    reps: target_reps,
                    load: working_load,
                },
            },
            None => same(Reason::BottomOfList { load: working_load }),
        });
    }

    Some(same(Reason::SomeShort {
        done: working.iter().map(reps_of).collect(),
        load: working_load,
        reps: target_reps,
    }))
}

/// How a set beat the same-numbered set of last time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gain {
    MoreLoad(Grams),
    MoreLevel(u32),
    MoreReps(u32),
    /// Longer by this many ms.
    Longer(i64),
}

fn set_time_ms(set: &Set) -> Option<i64> {
    set.stopped_at.map(|end| (end.0 - set.started_at.0).max(0))
}

/// What `set` gained over `last_same_number`, the set with the same number last time. More load
/// wins over more reps; a lighter load is never a gain; Duration compares the times. `None` when
/// equal, worse, deleted or without last time.
pub fn gain(set: &Set, last_same_number: Option<&Set>, measure: Measure) -> Option<Gain> {
    let last = last_same_number?;
    if set.meta.is_deleted() || last.meta.is_deleted() {
        return None;
    }
    let more_reps = || match (set.reps, last.reps) {
        (Some(now), Some(before)) if now > before => Some(Gain::MoreReps(now - before)),
        _ => None,
    };
    match measure {
        Measure::Duration => {
            let (now, before) = (set_time_ms(set)?, set_time_ms(last)?);
            (now > before).then_some(Gain::Longer(now - before))
        }
        Measure::Weight => match (set.weight, last.weight) {
            (Some(now), Some(before)) if now > before => {
                Some(Gain::MoreLoad(Grams::new(now.get() - before.get())))
            }
            (Some(now), Some(before)) if now == before => more_reps(),
            (None, None) => more_reps(),
            _ => None,
        },
        Measure::Level => match (set.level, last.level) {
            (Some(now), Some(before)) if now > before => {
                Some(Gain::MoreLevel(now.get() - before.get()))
            }
            (Some(now), Some(before)) if now == before => more_reps(),
            (None, None) => more_reps(),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::RecordMeta;

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn kg(tenths: u32) -> Grams {
        Grams::new(tenths * 100)
    }

    fn wset(sid: &str, w: &str, weight: Grams, reps: u32, stopped: i64) -> Set {
        Set {
            meta: RecordMeta::new(id(sid), Timestamp(0)),
            workout: id(w),
            person: id("a"),
            step: id("st"),
            exercise: id("press"),
            machine: None,
            reps: Some(reps),
            weight: Some(weight),
            level: None,
            settings: Default::default(),
            started_at: Timestamp(stopped - 10),
            stopped_at: Some(Timestamp(stopped)),
        }
    }

    fn lset(sid: &str, level: u32, reps: u32, stopped: i64) -> Set {
        let mut s = wset(sid, "old", Grams::new(0), reps, stopped);
        s.weight = None;
        s.level = Some(Level::new(level));
        s
    }

    fn list() -> WeightList {
        WeightList::from_values(
            [40_000, 57_500, 60_000, 62_500, 65_000]
                .into_iter()
                .map(Grams::new)
                .collect(),
        )
        .unwrap()
    }

    const NOW: Timestamp = Timestamp(3 * 86_400_000);

    fn input<'a>(
        measure: Measure,
        last: &'a [&'a Set],
        before_last: &'a [&'a Set],
        list: Option<&'a WeightList>,
    ) -> SuggestInput<'a> {
        SuggestInput {
            measure,
            target_sets: 3,
            target_reps: 10,
            last,
            before_last,
            list,
            now: NOW,
        }
    }

    fn sixty(reps: &[u32]) -> Vec<Set> {
        reps.iter()
            .enumerate()
            .map(|(i, r)| wset(&format!("s{i}"), "old", kg(600), *r, 1000 + i as i64))
            .collect()
    }

    fn refs(sets: &[Set]) -> Vec<&Set> {
        sets.iter().collect()
    }

    #[test]
    fn nothing_to_suggest() {
        let l = list();
        assert_eq!(suggest(input(Measure::Weight, &[], &[], Some(&l))), None);
        let sets = sixty(&[10, 10, 10]);
        let r = refs(&sets);
        assert_eq!(suggest(input(Measure::Duration, &r, &[], None)), None);
    }

    #[test]
    fn all_hit_goes_up() {
        let l = list();
        let sets = sixty(&[10, 10, 10]);
        let r = refs(&sets);
        let got = suggest(input(Measure::Weight, &r, &[], Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(625)));
        assert_eq!(got.reps, 10);
        assert_eq!(
            got.reason,
            Reason::AllHit {
                sets: 3,
                reps: 10,
                load: Load::Weight(kg(600))
            }
        );
    }

    #[test]
    fn warm_up_is_ignored() {
        let l = list();
        let mut sets = vec![wset("w", "old", kg(400), 12, 900)];
        sets.extend(sixty(&[10, 10, 10]));
        let r = refs(&sets);
        let got = suggest(input(Measure::Weight, &r, &[], Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(625)));
        assert!(matches!(got.reason, Reason::AllHit { sets: 3, .. }));
    }

    #[test]
    fn some_short_stays() {
        let l = list();
        let sets = sixty(&[10, 9, 8]);
        let r = refs(&sets);
        let got = suggest(input(Measure::Weight, &r, &[], Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(600)));
        assert_eq!(got.reps, 10);
        assert_eq!(
            got.reason,
            Reason::SomeShort {
                done: vec![10, 9, 8],
                load: Load::Weight(kg(600)),
                reps: 10
            }
        );
    }

    #[test]
    fn too_few_sets_stays() {
        let l = list();
        let sets = sixty(&[10, 10]);
        let r = refs(&sets);
        let got = suggest(input(Measure::Weight, &r, &[], Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(600)));
        assert!(matches!(got.reason, Reason::SomeShort { .. }));
    }

    #[test]
    fn well_short_twice_goes_down() {
        let l = list();
        let last: Vec<Set> = [6, 5]
            .iter()
            .enumerate()
            .map(|(i, r)| wset(&format!("l{i}"), "old", kg(650), *r, 1000 + i as i64))
            .collect();
        let before = vec![wset("b", "older", kg(650), 7, 500)];
        let (lr, br) = (refs(&last), refs(&before));
        let got = suggest(input(Measure::Weight, &lr, &br, Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(625)));
        assert_eq!(
            got.reason,
            Reason::ShortTwice {
                reps: 10,
                load: Load::Weight(kg(650))
            }
        );
        // Only once short: stay.
        let got = suggest(input(Measure::Weight, &lr, &[], Some(&l))).unwrap();
        assert!(matches!(got.reason, Reason::SomeShort { .. }));
        // At the bottom of the list: stay.
        let low: Vec<Set> = vec![wset("x", "old", kg(400), 5, 1000)];
        let lowr = refs(&low);
        let got = suggest(input(Measure::Weight, &lowr, &lowr, Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(400)));
        assert_eq!(
            got.reason,
            Reason::BottomOfList {
                load: Load::Weight(kg(400))
            }
        );
    }

    #[test]
    fn top_of_list_and_level_30_stay() {
        let l = list();
        let sets: Vec<Set> = (0..3)
            .map(|i| wset(&format!("t{i}"), "old", kg(650), 10, 1000 + i))
            .collect();
        let r = refs(&sets);
        let got = suggest(input(Measure::Weight, &r, &[], Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(650)));
        assert!(matches!(got.reason, Reason::TopOfList { .. }));

        let levels: Vec<Set> = (0..3)
            .map(|i| lset(&format!("v{i}"), 30, 10, 1000 + i))
            .collect();
        let r = refs(&levels);
        let got = suggest(input(Measure::Level, &r, &[], None)).unwrap();
        assert_eq!(got.load, Load::Level(Level::new(30)));
        assert!(matches!(got.reason, Reason::TopOfList { .. }));
    }

    #[test]
    fn long_break_keeps_the_load() {
        let l = list();
        let sets = sixty(&[10, 10, 10]);
        let r = refs(&sets);
        let mut i = input(Measure::Weight, &r, &[], Some(&l));
        i.now = Timestamp(1002 + 7 * WEEK_MS + 5);
        let got = suggest(i).unwrap();
        assert_eq!(got.load, Load::Weight(kg(600)));
        assert_eq!(got.reps, 10);
        assert_eq!(got.reason, Reason::LongBreak { weeks: 7 });
    }

    #[test]
    fn level_goes_up_by_one() {
        let sets: Vec<Set> = (0..3)
            .map(|i| lset(&format!("v{i}"), 8, 10, 1000 + i))
            .collect();
        let r = refs(&sets);
        let got = suggest(input(Measure::Level, &r, &[], None)).unwrap();
        assert_eq!(got.load, Load::Level(Level::new(9)));
    }

    #[test]
    fn deleted_sets_are_ignored() {
        let l = list();
        let mut sets = sixty(&[10, 10, 10]);
        let mut heavy = wset("h", "old", kg(650), 3, 1100);
        heavy.meta.soft_delete(Timestamp(1));
        sets.push(heavy);
        sets[2].meta.soft_delete(Timestamp(1));
        let r = refs(&sets);
        // Two live working sets of three: stay at 60 kg.
        let got = suggest(input(Measure::Weight, &r, &[], Some(&l))).unwrap();
        assert_eq!(got.load, Load::Weight(kg(600)));
        assert!(matches!(got.reason, Reason::SomeShort { .. }));

        let mut gone = wset("g", "w", kg(600), 11, 2000);
        gone.meta.soft_delete(Timestamp(1));
        let last = wset("l", "old", kg(600), 10, 1000);
        assert_eq!(gain(&gone, Some(&last), Measure::Weight), None);
        assert_eq!(gain(&last, Some(&gone), Measure::Weight), None);
    }

    #[test]
    fn gains() {
        let last = wset("l", "old", kg(600), 10, 1000);
        let more_reps = wset("n", "w", kg(600), 11, 2000);
        assert_eq!(
            gain(&more_reps, Some(&last), Measure::Weight),
            Some(Gain::MoreReps(1))
        );
        let heavier = wset("n", "w", kg(625), 8, 2000);
        assert_eq!(
            gain(&heavier, Some(&last), Measure::Weight),
            Some(Gain::MoreLoad(Grams::new(2_500)))
        );
        let lighter = wset("n", "w", kg(575), 12, 2000);
        assert_eq!(gain(&lighter, Some(&last), Measure::Weight), None);
        assert_eq!(gain(&last, Some(&last), Measure::Weight), None);
        assert_eq!(gain(&last, None, Measure::Weight), None);

        let (a, b) = (lset("a", 9, 10, 100), lset("b", 7, 10, 100));
        assert_eq!(gain(&a, Some(&b), Measure::Level), Some(Gain::MoreLevel(2)));
        assert_eq!(gain(&b, Some(&a), Measure::Level), None);

        let mut short = wset("s", "old", Grams::new(0), 0, 100);
        short.started_at = Timestamp(40);
        let mut long = short.clone();
        long.stopped_at = Some(Timestamp(130));
        assert_eq!(
            gain(&long, Some(&short), Measure::Duration),
            Some(Gain::Longer(30))
        );
        assert_eq!(gain(&short, Some(&long), Measure::Duration), None);
    }

    #[test]
    fn session_before_finds_the_second_newest_workout() {
        let sets = vec![
            wset("a", "w1", kg(600), 10, 100),
            wset("b", "w2", kg(600), 10, 200),
            wset("c", "w3", kg(600), 10, 300),
            wset("d", "w4", kg(600), 10, 400),
        ];
        let got = session_before(&id("a"), &id("press"), &id("w4"), &sets);
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].workout, id("w2"));
        assert!(session_before(&id("a"), &id("press"), &id("w2"), &sets[..2]).is_empty());
    }
}
