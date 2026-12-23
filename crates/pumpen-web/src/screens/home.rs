//! Screen `home`, shown as "Today". Owned by task #37, rebuilt by task #306.
//!
//! It proposes what to do now and starts it with one tap: the running workout, else the next
//! plan, else the last workout again, else a first one. Below that the week, and the ways to
//! start something else.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::gym::{Gym, order_for_picking};
use pumpen_core::kinds::Measure;
use pumpen_core::logging::{
    AppSettings, DEFAULT_WEEKLY_GOAL, Set as LoggedSet, Suggestions, last_time,
};
use pumpen_core::machine::Machine;
use pumpen_core::person::{Person, initials};
use pumpen_core::plan::{Plan, PlanStep};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::progression::{self, SuggestInput};
use pumpen_core::record::{RecordId, Timestamp};
use pumpen_core::today::{next_plan, repeat, typical_minutes, week_streak};
use pumpen_core::trends::{Day, Period, PeriodKind, WorkoutFacts, trained_days, workout_facts};
use pumpen_core::weights::{WeightList, format_kg_exact};
use pumpen_core::workout::Workout;
use pumpen_ui::avatar::{AvatarChip, AvatarToggles};
use pumpen_ui::card::{ButtonRow, Card, FeatureCard, FeatureRow, SplitText, TitleRow};
use pumpen_ui::display::{WeekDay, WeekStrip};
use pumpen_ui::feedback::Banner;
use pumpen_ui::layout::{Page, Spacer, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::sheet::Sheet;
use pumpen_ui::text::{Button, ButtonVariant};

use super::identify::set_next_gym;
use super::reminder::ReminderBanner;
use super::start::{begin, group_in_order, machines_for, preselect_plan};
use super::summary::weight_list;
use super::trends::local_day;
use crate::nav::{Screen, navigate, open_tab};
use crate::pwa;
use crate::state::AppState;

/// How many exercises the card names.
const ROWS_SHOWN: usize = 3;

/// What Today reads once.
#[derive(Clone, Default)]
struct Loaded {
    people: Vec<Person>,
    gyms: Vec<Gym>,
    plans: Vec<Plan>,
    exercises: Vec<Exercise>,
    machines: Vec<Machine>,
    workouts: Vec<Workout>,
    sets: Vec<LoggedSet>,
    settings: Option<AppSettings>,
}

async fn load(state: &AppState) -> Loaded {
    Loaded {
        people: state.people().list().await.unwrap_or_default(),
        gyms: state.gyms().list().await.unwrap_or_default(),
        plans: state.repository::<Plan>().list().await.unwrap_or_default(),
        exercises: state.exercises().list().await.unwrap_or_default(),
        machines: state
            .repository::<Machine>()
            .list()
            .await
            .unwrap_or_default(),
        workouts: state
            .repository::<Workout>()
            .list()
            .await
            .unwrap_or_default(),
        sets: state
            .repository::<LoggedSet>()
            .list()
            .await
            .unwrap_or_default(),
        settings: state
            .repository::<AppSettings>()
            .list()
            .await
            .unwrap_or_default()
            .into_iter()
            .next(),
    }
}

/// What the screen proposes.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Proposal {
    /// The running workout.
    Running(RecordId),
    /// The plan whose turn it is.
    Plan(RecordId),
    /// No plan: the person's last workout again.
    Repeat(RecordId),
    /// Nothing to go by.
    First,
}

/// The newest finished workout of `person` that had exercises.
fn last_workout<'a>(person: &RecordId, workouts: &'a [Workout]) -> Option<&'a Workout> {
    workouts
        .iter()
        .filter(|w| !w.meta.is_deleted() && w.ended_at.is_some() && !w.steps.is_empty())
        .filter(|w| w.participants.iter().any(|p| &p.person == person))
        .max_by_key(|w| w.started_at)
}

/// The proposal for `person`.
fn propose(
    running: Option<&RecordId>,
    person: &RecordId,
    plans: &[Plan],
    workouts: &[Workout],
    now: Timestamp,
) -> Proposal {
    if let Some(id) = running {
        return Proposal::Running(id.clone());
    }
    if let Some(plan) = next_plan(person, plans, workouts, now) {
        return Proposal::Plan(plan);
    }
    last_workout(person, workouts).map_or(Proposal::First, |w| Proposal::Repeat(w.meta.id.clone()))
}

/// Who starts: the chosen people who still exist, in the order they were chosen; without a
/// choice the active person, else the first.
pub(super) fn selection(
    people: &[Person],
    chosen: &[RecordId],
    active: Option<&RecordId>,
) -> Vec<RecordId> {
    let exists = |id: &RecordId| people.iter().any(|p| &p.meta.id == id);
    let chosen: Vec<RecordId> = chosen.iter().filter(|id| exists(id)).cloned().collect();
    if !chosen.is_empty() {
        return chosen;
    }
    active
        .filter(|id| exists(id))
        .cloned()
        .or_else(|| people.first().map(|p| p.meta.id.clone()))
        .into_iter()
        .collect()
}

/// The choice after a tap on `person`. The first tap says who trains; further taps add or take
/// out, but never the last one.
fn after_tap(chosen: &[RecordId], person: &RecordId) -> Vec<RecordId> {
    if chosen.is_empty() {
        return vec![person.clone()];
    }
    let mut next = chosen.to_vec();
    if let Some(at) = next.iter().position(|id| id == person) {
        if next.len() > 1 {
            next.remove(at);
        }
    } else {
        next.push(person.clone());
    }
    next
}

/// The person whose turn it is at the start: the active one if chosen, else the first chosen.
pub(super) fn lead_of(chosen: &[RecordId], active: Option<&RecordId>) -> Option<RecordId> {
    active
        .filter(|id| chosen.contains(id))
        .or_else(|| chosen.first())
        .cloned()
}

/// `Dani`, `Dani and Kim` or `Dani, Kim and Alex`.
fn names_text(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// The gym a workout starts in: the single one, else the last used, else the first by name.
pub(super) fn gym_for(
    gyms: &[Gym],
    single: Option<&RecordId>,
    last: Option<&RecordId>,
) -> Option<RecordId> {
    let known = |id: &&RecordId| {
        gyms.iter()
            .any(|g| !g.meta.is_deleted() && &&g.meta.id == id)
    };
    single
        .filter(known)
        .or_else(|| last.filter(known))
        .cloned()
        .or_else(|| {
            order_for_picking(gyms, None)
                .first()
                .map(|g| g.meta.id.clone())
        })
}

/// What a card line says about one exercise: today's suggested value, with an arrow when it is
/// more than last time, else the last value; empty when the person never did it.
fn target_text(
    person: &RecordId,
    step: &PlanStep,
    sets: &[LoggedSet],
    measure: Measure,
    list: &WeightList,
    suggestions: bool,
    now: Timestamp,
) -> String {
    let none = RecordId::new("");
    let last = last_time(person, &step.exercise, &none, sets);
    let before_last = progression::session_before(person, &step.exercise, &none, sets);
    let Some(first) = last.first() else {
        // Never done: what the plan says, if it says.
        return match (step.target_weight, step.target_seconds) {
            (_, Some(seconds)) if measure == Measure::Duration => {
                format!("{}\u{a0}min", (seconds + 30) / 60)
            }
            (Some(weight), _) if measure == Measure::Weight => {
                format!("{}\u{a0}kg", format_kg_exact(weight))
            }
            _ => String::new(),
        };
    };
    let kg = |g| format!("{}\u{a0}kg", format_kg_exact(g));
    let suggestion = suggestions
        .then(|| {
            progression::suggest(SuggestInput {
                measure,
                target_sets: step.target_sets,
                target_reps: step.target_reps,
                last: &last,
                before_last: &before_last,
                list: (measure == Measure::Weight).then_some(list),
                now,
            })
        })
        .flatten();
    if let Some(suggestion) = suggestion {
        let (text, more) = match suggestion.load {
            progression::Load::Weight(g) => (kg(g), first.weight.is_some_and(|l| g > l)),
            progression::Load::Level(l) => (
                format!("Level {}", l.get()),
                first.level.is_some_and(|before| l.get() > before.get()),
            ),
        };
        return if more {
            format!("{text} \u{2191}")
        } else {
            text
        };
    }
    match measure {
        Measure::Weight => first.weight.map(kg),
        Measure::Level => first.level.map(|l| format!("Level {}", l.get())),
        Measure::Duration => first.stopped_at.map(|end| {
            let seconds = (end.0 - first.started_at.0).max(0) / 1000;
            format!("{}:{:02}", seconds / 60, seconds % 60)
        }),
    }
    .or_else(|| first.reps.map(|r| format!("{r}\u{a0}reps")))
    .unwrap_or_default()
}

/// The foot of the card: what is not shown, how long it takes and where.
fn foot_text(more: usize, minutes: Option<u32>, gym: Option<&str>) -> String {
    let mut parts = Vec::new();
    if more > 0 {
        parts.push(format!("and {more} more"));
    }
    if let Some(minutes) = minutes {
        parts.push(format!("about {minutes}\u{a0}min"));
    }
    if let Some(gym) = gym {
        parts.push(gym.to_string());
    }
    parts.join(" \u{b7} ")
}

/// "1 of 2 this week".
fn week_text(days: u32, goal: u8) -> String {
    format!("{days} of {goal} this week")
}

/// "4 weeks in a row", from the second week on. Nothing is said when a streak ends.
fn streak_text(weeks: u32) -> String {
    if weeks < 2 {
        String::new()
    } else {
        format!("{weeks} weeks in a row")
    }
}

/// The seven days of the week of `today`, done where a workout was.
fn week_days(facts: &[WorkoutFacts], today: Day) -> Vec<WeekDay> {
    let monday = Period::of(PeriodKind::Week, today).first;
    ["M", "T", "W", "T", "F", "S", "S"]
        .iter()
        .zip(0..)
        .map(|(letter, offset)| {
            let day = Day(monday.0 + offset);
            WeekDay {
                letter: (*letter).to_string(),
                number: day.ymd().2.to_string(),
                done: facts.iter().any(|f| f.day == day),
                today: day == today,
            }
        })
        .collect()
}

impl Loaded {
    fn facts(&self, person: &RecordId) -> Vec<WorkoutFacts> {
        workout_facts(
            person,
            &self.workouts,
            &self.sets,
            &self.exercises,
            &local_day,
        )
    }

    fn plan(&self, id: &RecordId) -> Option<&Plan> {
        self.plans.iter().find(|p| &p.meta.id == id)
    }

    fn workout(&self, id: &RecordId) -> Option<&Workout> {
        self.workouts.iter().find(|w| &w.meta.id == id)
    }

    fn gym(&self, single: Option<&RecordId>) -> Option<RecordId> {
        let last = self.settings.as_ref().and_then(|s| s.last_gym.as_ref());
        gym_for(&self.gyms, single, last)
    }

    /// The steps of a workout as plan steps, so that they are fitted to a gym like a plan.
    fn as_plan(workout: &Workout) -> Plan {
        Plan {
            meta: workout.meta.clone(),
            name: String::new(),
            workout_type: None,
            steps: workout
                .steps
                .iter()
                .map(|s| PlanStep {
                    exercise: s.exercise.clone(),
                    machine: s.machine.clone(),
                    target_sets: s.target_sets,
                    target_reps: s.target_reps,
                    target_weight: s.target_weight,
                    target_seconds: s.target_seconds,
                })
                .collect(),
        }
    }

    /// The card lines of the first exercises of `steps`, and how many are left out.
    fn rows(
        &self,
        person: &RecordId,
        steps: &[PlanStep],
        gym: Option<&RecordId>,
        now: Timestamp,
    ) -> (Vec<FeatureRow>, usize) {
        let suggestions = self
            .settings
            .as_ref()
            .is_none_or(|s| s.suggestions != Suggestions::Hide);
        let shown = &steps[..steps.len().min(ROWS_SHOWN)];
        let plan = Plan {
            meta: pumpen_core::record::RecordMeta::new(RecordId::new(""), now),
            name: String::new(),
            workout_type: None,
            steps: shown.to_vec(),
        };
        let machines = gym.map_or_else(Vec::new, |gym| {
            machines_for(&plan, gym, &self.exercises, &self.machines)
        });
        let rows = shown
            .iter()
            .enumerate()
            .map(|(i, step)| {
                let exercise = self.exercises.iter().find(|e| e.meta.id == step.exercise);
                let machine = machines
                    .get(i)
                    .cloned()
                    .flatten()
                    .and_then(|id| self.machines.iter().find(|m| m.meta.id == id));
                FeatureRow {
                    text: exercise.map_or_else(|| "Exercise".to_string(), |e| e.name.clone()),
                    value: target_text(
                        person,
                        step,
                        &self.sets,
                        exercise.map_or(Measure::Weight, |e| e.measure),
                        &weight_list(machine, exercise),
                        suggestions,
                        now,
                    ),
                }
            })
            .collect();
        (rows, steps.len() - shown.len())
    }
}

/// What a tap on a start button begins.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Start {
    Plan(RecordId),
    Repeat(RecordId),
    Free,
}

/// Today: the proposal, the week and the ways to start.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let update = pwa::update_available();
    let state = expect_context::<AppState>();
    let loaded = RwSignal::new(None::<std::sync::Arc<Loaded>>);
    let other_open = RwSignal::new(false);
    let starting = RwSignal::new(false);
    let message = RwSignal::new(None::<String>);
    set_next_gym(None);
    preselect_plan(None);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let data = load(&state).await;
            loaded.try_set(Some(std::sync::Arc::new(data)));
        });
    }
    let (today_group, active, running, single_gym) = (
        state.today_group,
        state.active_person,
        state.active_workout,
        state.single_gym,
    );
    let clock = state.clock;
    let now = clock.now();
    let today = local_day(now);
    let state = StoredValue::new_local(state);

    let active_id = move || active.get().map(|p| p.meta.id);
    let chosen = Memo::new(move |_| {
        loaded.get().map_or_else(Vec::new, |data| {
            selection(&data.people, &today_group.get(), active_id().as_ref())
        })
    });
    let lead = Memo::new(move |_| lead_of(&chosen.get(), active_id().as_ref()));
    // Not a memo: a view that reads this and `chosen` would miss changes of `chosen`.
    let trained_today = move || {
        loaded.get().is_some_and(|data| {
            chosen
                .get()
                .iter()
                .any(|p| data.facts(p).iter().any(|f| f.day == today))
        })
    };
    let proposal = Memo::new(move |_| {
        let data = loaded.get()?;
        let lead = lead.get()?;
        Some(propose(
            running.get().as_ref(),
            &lead,
            &data.plans,
            &data.workouts,
            now,
        ))
    });

    // Starts at once: the chosen people, the single or last gym.
    let start = Callback::new(move |what: Start| {
        if starting.get_untracked() {
            return;
        }
        let Some(data) = loaded.get_untracked() else {
            return;
        };
        let state = state.get_value();
        let Some(gym) = data.gym(single_gym.get_untracked().as_ref()) else {
            // No gym at all: the Start screen offers to add one.
            other_open.set(false);
            navigate(Screen::StartWorkout);
            return;
        };
        let group = group_in_order(&data.people, &chosen.get_untracked());
        if group.is_empty() {
            return;
        }
        let workout = match &what {
            Start::Plan(id) => {
                let Some(plan) = data.plan(id) else {
                    return;
                };
                let machines = machines_for(plan, &gym, &data.exercises, &data.machines);
                Workout::start(gym, Some(plan), &machines, &group, &state.ids, &state.clock)
            }
            Start::Repeat(id) => {
                let Some(last) = data.workout(id) else {
                    return;
                };
                let machines = machines_for(
                    &Loaded::as_plan(last),
                    &gym,
                    &data.exercises,
                    &data.machines,
                );
                repeat(last, gym, &machines, &group, &state.ids, &state.clock)
            }
            Start::Free => Workout::start(gym, None, &[], &group, &state.ids, &state.clock),
        };
        let lead_id = lead.get_untracked();
        let lead = data
            .people
            .iter()
            .find(|p| Some(&p.meta.id) == lead_id.as_ref())
            .cloned();
        starting.set(true);
        message.set(None);
        wasm_bindgen_futures::spawn_local(async move {
            if let Err(e) = begin(&state, workout, lead).await {
                message.set(Some(e));
                starting.set(false);
            }
        });
    });

    let is_running = Memo::new(move |_| running.get().is_some());
    let header = move || {
        let data = loaded.get()?;
        let title = {
            let data = data.clone();
            Signal::derive(move || {
                if is_running.get() {
                    return "Workout running".to_string();
                }
                if trained_today() {
                    return "Done for today".to_string();
                }
                let chosen = chosen.get();
                let names: Vec<String> = chosen
                    .iter()
                    .filter_map(|id| data.people.iter().find(|p| &p.meta.id == id))
                    .map(|p| p.name.clone())
                    .collect();
                format!("Ready, {}?", names_text(&names))
            })
        };
        let faces = (data.people.len() > 1 && !is_running.get()).then(|| {
            let chips: Vec<AvatarChip> = data
                .people
                .iter()
                .map(|p| AvatarChip {
                    name: p.name.clone(),
                    caption: String::new(),
                    initials: initials(&p.name),
                    color: p.color.clone(),
                    image: p.photo.clone(),
                })
                .collect();
            let ids: Vec<RecordId> = data.people.iter().map(|p| p.meta.id.clone()).collect();
            let on = {
                let ids = ids.clone();
                Signal::derive(move || {
                    let chosen = chosen.get();
                    ids.iter().map(|id| chosen.contains(id)).collect::<Vec<_>>()
                })
            };
            let toggle = Callback::new(move |i: usize| {
                if let Some(id) = ids.get(i) {
                    today_group.set(after_tap(&today_group.get_untracked(), id));
                }
            });
            view! { <AvatarToggles chips=Signal::stored(chips) on=on on_toggle=toggle /> }
        });
        Some(view! { <TitleRow title=title>{faces}</TitleRow> })
    };

    let card = move || {
        let data = loaded.get()?;
        let proposal = proposal.get()?;
        let lead = lead.get()?;
        let gym = data.gym(single_gym.get().as_ref());
        // The gym is named only where it could be another one.
        let gym_name = (single_gym.get().is_none() && data.gyms.len() > 1)
            .then(|| {
                data.gyms
                    .iter()
                    .find(|g| Some(&g.meta.id) == gym.as_ref())
                    .map(|g| g.name.clone())
            })
            .flatten();
        let done = trained_today();
        let next = |name: String| if done { format!("Next: {name}") } else { name };
        let overline = if done { "" } else { "Next up" };
        let (overline, title, rows, foot) = match &proposal {
            Proposal::Running(id) => {
                let workout = data.workout(id);
                let name = workout
                    .and_then(|w| w.plan.as_ref())
                    .and_then(|p| data.plan(p))
                    .map_or_else(|| "Workout".to_string(), |p| p.name.clone());
                let minutes = workout.map(|w| (clock.now().0 - w.started_at.0).max(0) / 60_000);
                let foot = minutes.map_or_else(String::new, |m| format!("{m}\u{a0}min"));
                ("You are in the middle of", name, Vec::new(), foot)
            }
            Proposal::Plan(id) => {
                let plan = data.plan(id)?;
                let (rows, more) = data.rows(&lead, &plan.steps, gym.as_ref(), now);
                let foot = foot_text(
                    more,
                    typical_minutes(id, &data.workouts),
                    gym_name.as_deref(),
                );
                (overline, next(plan.name.clone()), rows, foot)
            }
            Proposal::Repeat(id) => {
                let steps = Loaded::as_plan(data.workout(id)?).steps;
                let (rows, more) = data.rows(&lead, &steps, gym.as_ref(), now);
                let foot = foot_text(more, None, gym_name.as_deref());
                (overline, next("Same as last time".to_string()), rows, foot)
            }
            Proposal::First => (
                overline,
                next("Your first workout".to_string()),
                Vec::new(),
                gym_name.unwrap_or_else(|| "Pick your exercises as you go.".to_string()),
            ),
        };
        let quiet = done && !matches!(proposal, Proposal::Running(_));
        Some(view! {
            <FeatureCard overline=overline title=title rows=rows foot=foot quiet=quiet />
        })
    };

    let week = move || {
        let data = loaded.get()?;
        let lead = lead.get()?;
        let goal = data
            .settings
            .as_ref()
            .map_or(DEFAULT_WEEKLY_GOAL, |s| s.weekly_goal);
        let facts = data.facts(&lead);
        let days = trained_days(&facts, Period::of(PeriodKind::Week, today));
        let summary = (goal > 0).then(|| {
            (
                week_text(days, goal),
                streak_text(week_streak(&facts, today, goal)),
            )
        });
        let label = match &summary {
            Some((week, _)) => week.clone(),
            None => format!("{days} training days this week"),
        };
        let strip = week_days(&facts, today);
        Some(view! {
            <Card on_press=Callback::new(|()| open_tab(Screen::History))>
                {summary.map(|(start, end)| view! { <SplitText start=start end=end /> })}
                <WeekStrip days=Signal::stored(strip) label=Signal::stored(label) />
            </Card>
        })
    };

    let buttons = move || {
        let data = loaded.get()?;
        let proposal = proposal.get()?;
        let (label, what) = match &proposal {
            Proposal::Running(id) => {
                let id = id.clone();
                return Some(
                    view! {
                        <Button
                            label="Continue"
                            large=true
                            on_press=Callback::new(move |()| {
                                navigate(Screen::Workout(id.clone()))
                            })
                        />
                    }
                    .into_any(),
                );
            }
            Proposal::Plan(id) => (
                format!("Start {}", data.plan(id)?.name),
                Start::Plan(id.clone()),
            ),
            Proposal::Repeat(id) => ("Same as last time".to_string(), Start::Repeat(id.clone())),
            Proposal::First => ("Start training".to_string(), Start::Free),
        };
        // Right after a workout a loud start would feel pushy.
        let variant = if trained_today() {
            ButtonVariant::Tonal
        } else {
            ButtonVariant::Primary
        };
        Some(
            view! {
                <Button
                    label=label
                    large=true
                    variant=variant
                    on_press=Callback::new(move |()| start.run(what.clone()))
                />
                <ButtonRow>
                    <Button
                        label="Just train"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| start.run(Start::Free))
                    />
                    <Button
                        label="Something else"
                        variant=ButtonVariant::Plain
                        on_press=Callback::new(move |()| other_open.set(true))
                    />
                </ButtonRow>
            }
            .into_any(),
        )
    };

    let sheet = move || {
        let data = loaded.get()?;
        let lead = lead.get()?;
        let next = next_plan(&lead, &data.plans, &data.workouts, now);
        let mut plans: Vec<&Plan> = data.plans.iter().filter(|p| !p.steps.is_empty()).collect();
        plans.sort_by_key(|p| p.name.to_lowercase());
        let plan_rows = plans
            .into_iter()
            .map(|plan| {
                let id = plan.meta.id.clone();
                let value = if next.as_ref() == Some(&id) {
                    "Next up"
                } else {
                    ""
                };
                view! {
                    <MenuRow
                        wrap=true
                        title=plan.name.clone()
                        value=Signal::stored(value.to_string())
                        on_press=Callback::new(move |()| start.run(Start::Plan(id.clone())))
                    />
                }
            })
            .collect_view();
        let again = last_workout(&lead, &data.workouts).map(|w| {
            let id = w.meta.id.clone();
            view! {
                <MenuRow
                        wrap=true
                    title="Same as last time"
                    on_press=Callback::new(move |()| start.run(Start::Repeat(id.clone())))
                />
            }
        });
        let choose = Callback::new(move |()| {
            preselect_plan(next.clone());
            navigate(Screen::StartWorkout);
        });
        Some(view! {
            <Sheet title="Something else" on_close=Callback::new(move |()| other_open.set(false))>
                <Stack>
                    <MenuGroup>{plan_rows}{again}</MenuGroup>
                    <MenuGroup>
                        <MenuRow wrap=true title="Choose gym and people" on_press=choose />
                    </MenuGroup>
                </Stack>
            </Sheet>
        })
    };

    view! {
        <Page scroll=true>
            <Stack>
                {header}
                {move || message.get().map(|m| view! { <Banner message=m /> })}
                {card}
                {week}
                <Show when=move || update.get()>
                    <Banner
                        message="A new version is ready."
                        action_label="Update"
                        on_action=Callback::new(|()| pwa::apply_update())
                        quiet=true
                    />
                </Show>
                <ReminderBanner />
                <Spacer />
                {buttons}
            </Stack>
        </Page>
        <Show when=move || other_open.get()>{sheet}</Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::RecordMeta;
    use pumpen_core::testing::{FixedClock, SeqIdSource};

    const NOW: Timestamp = Timestamp(1_000 * 86_400_000);

    fn id(s: &str) -> RecordId {
        RecordId::new(s)
    }

    fn step() -> PlanStep {
        PlanStep {
            exercise: id("press"),
            machine: None,
            target_sets: 1,
            target_reps: 10,
            target_weight: None,
            target_seconds: None,
        }
    }

    fn done_workout() -> Workout {
        let ids = SeqIdSource::new();
        let clock = FixedClock::new(Timestamp(NOW.0 - 1000));
        let mut w = Workout::start(id("gym"), None, &[], &[id("me")], &ids, &clock);
        w.meta.id = id("w");
        w.add_step(step(), &ids, &clock).unwrap();
        w.end_at(NOW, &clock).unwrap();
        w
    }

    #[test]
    fn a_running_workout_is_proposed_before_everything() {
        let proposal = propose(Some(&id("r")), &id("me"), &[], &[done_workout()], NOW);
        assert_eq!(proposal, Proposal::Running(id("r")));
    }

    #[test]
    fn without_a_plan_the_last_workout_or_a_first_one_is_proposed() {
        assert_eq!(propose(None, &id("me"), &[], &[], NOW), Proposal::First);
        let workouts = [done_workout()];
        assert_eq!(
            propose(None, &id("me"), &[], &workouts, NOW),
            Proposal::Repeat(id("w"))
        );
        // Another person's workouts do not count.
        assert_eq!(
            propose(None, &id("kim"), &[], &workouts, NOW),
            Proposal::First
        );
        let plan = Plan {
            meta: RecordMeta::new(id("a"), NOW),
            name: "A".to_string(),
            workout_type: None,
            steps: vec![step()],
        };
        assert_eq!(
            propose(None, &id("me"), &[plan], &workouts, NOW),
            Proposal::Plan(id("a"))
        );
    }

    #[test]
    fn the_first_tap_says_who_and_the_next_ones_add_or_take_out() {
        let one = after_tap(&[], &id("kim"));
        assert_eq!(one, [id("kim")]);
        let both = after_tap(&one, &id("dani"));
        assert_eq!(both, [id("kim"), id("dani")]);
        assert_eq!(after_tap(&both, &id("kim")), [id("dani")]);
        assert_eq!(after_tap(&one, &id("kim")), [id("kim")]);
        assert_eq!(lead_of(&both, Some(&id("dani"))), Some(id("dani")));
        assert_eq!(lead_of(&one, Some(&id("dani"))), Some(id("kim")));
    }

    #[test]
    fn names_are_listed_as_a_sentence() {
        let names = |n: &[&str]| n.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(names_text(&names(&["Dani"])), "Dani");
        assert_eq!(names_text(&names(&["Dani", "Kim"])), "Dani and Kim");
        assert_eq!(names_text(&names(&["A", "B", "C"])), "A, B and C");
    }

    #[test]
    fn the_foot_names_only_what_there_is() {
        assert_eq!(
            foot_text(2, Some(50), Some("FitX")),
            "and 2 more \u{b7} about 50\u{a0}min \u{b7} FitX"
        );
        assert_eq!(foot_text(0, None, None), "");
    }

    #[test]
    fn a_streak_is_told_from_the_second_week() {
        assert_eq!(week_text(1, 3), "1 of 3 this week");
        assert_eq!(streak_text(1), "");
        assert_eq!(streak_text(4), "4 weeks in a row");
    }

    #[test]
    fn the_week_starts_on_monday_and_marks_today() {
        // 2026-03-02 is a Monday.
        let days = week_days(&[], Day::from_ymd(2026, 3, 4));
        assert_eq!(days.len(), 7);
        assert_eq!(days[0].number, "2");
        assert!(days[2].today);
    }
}
