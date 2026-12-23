//! The sheet that adds an exercise: a search field, "Scan", what the person did last and every
//! other exercise by muscle. Task #305, see ADR 0013.
//!
//! A tap saves what is missing (a starter exercise, a quick machine) and hands both to the
//! caller, so the sheet works for a workout and for a plan.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::kinds::{ExerciseKind, Measure};
use pumpen_core::logging::Set as LoggedSet;
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{BUILTIN, MuscleGroup, muscle_name};
use pumpen_core::person::validate_name;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::quick::{
    LastValue, PickEntry, PickList, PickSource, ensure_machine, exercise_from_starter, pick_list,
};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_core::weights::format_kg_exact;
use pumpen_ui::badge::Badge;
use pumpen_ui::feedback::Banner;
use pumpen_ui::input::{Choice, TextField};
use pumpen_ui::layout::Stack;
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::sheet::Sheet;
use pumpen_ui::text::{Button, ButtonVariant, Text};

use super::machine::{measure_at, measure_options};
use super::muscle_groups;
use crate::state::AppState;

/// What was tapped, saved and ready to use.
#[derive(Debug, Clone)]
pub struct Picked {
    pub exercise: Exercise,
    /// The machine of the gym for it. `None` when it needs none, or was taken already.
    pub machine: Option<Machine>,
}

#[derive(Clone, Default)]
struct Library {
    exercises: Vec<Exercise>,
    machines: Vec<Machine>,
    sets: Vec<LoggedSet>,
    muscles: Vec<MuscleGroup>,
}

async fn load(state: &AppState) -> Result<Library, String> {
    let error = |e| format!("Could not read the exercises: {e}");
    Ok(Library {
        exercises: state.exercises().list().await.map_err(error)?,
        machines: state.repository::<Machine>().list().await.map_err(error)?,
        sets: state
            .repository::<LoggedSet>()
            .list()
            .await
            .map_err(error)?,
        muscles: muscle_groups::load(state).await,
    })
}

/// The last value of an exercise as a row shows it: `55 kg × 10`, `Level 5 × 12` or `1:30`.
fn last_text(last: &LastValue) -> String {
    let load = last
        .weight
        .map(|w| format!("{} kg", format_kg_exact(w)))
        .or_else(|| last.level.map(|l| format!("Level {}", l.get())));
    match (load, last.reps) {
        (Some(load), Some(reps)) => format!("{load} \u{d7} {reps}"),
        (Some(load), None) => load,
        (None, Some(reps)) => format!("{reps} reps"),
        (None, None) if last.length_ms > 0 => {
            let seconds = last.length_ms / 1000;
            format!("{}:{:02}", seconds / 60, seconds % 60)
        }
        (None, None) => String::new(),
    }
}

fn entries(list: &PickList) -> Vec<&PickEntry> {
    match list {
        PickList::Found(found) => found.iter().collect(),
        PickList::Browse { recent, groups } => recent
            .iter()
            .chain(groups.iter().flat_map(|g| &g.entries))
            .collect(),
    }
}

/// Entries a muscle group shows before "Show all".
const GROUP_SHOWN: usize = 5;

/// How many of the `total` entries of a muscle group are listed.
fn shown_of(total: usize, open: bool) -> usize {
    if open { total } else { total.min(GROUP_SHOWN) }
}

/// The name to offer as a new exercise: the query, unless an exercise is called just that.
fn new_name(query: &str, list: &PickList) -> Option<String> {
    let name = query.trim();
    let lower = name.to_lowercase();
    let taken = entries(list)
        .iter()
        .any(|e| e.name.trim().to_lowercase() == lower);
    (!name.is_empty() && !taken).then(|| name.to_string())
}

/// What a new exercise probably trains: the muscle of an exercise whose name shares a word with
/// it, `None` when no name does.
fn guess_muscle(name: &str, list: &PickList) -> Option<String> {
    let all = entries(list);
    name.to_lowercase()
        .split_whitespace()
        .rev()
        .filter(|word| word.len() >= 3)
        .find_map(|word| {
            all.iter()
                .filter(|e| e.name.to_lowercase().contains(word))
                .find_map(|e| e.muscle.clone())
        })
}

/// The new exercise that was asked for. A timed one needs no machine.
struct Draft {
    name: String,
    muscle: String,
    measure: Measure,
}

#[derive(Clone)]
struct Ctx {
    state: AppState,
    gym: RecordId,
    taken: StoredValue<Vec<RecordId>>,
    library: RwSignal<Library>,
    error: RwSignal<Option<String>>,
    busy: RwSignal<bool>,
    on_pick: Callback<Picked>,
    marked: Option<Signal<Vec<RecordId>>>,
    bare: bool,
    creating: RwSignal<Option<(String, Option<String>)>>,
    /// The exercises checked by a tap in this sheet, which a second tap takes back.
    added: RwSignal<Vec<RecordId>>,
    on_unpick: Option<Callback<RecordId>>,
    query: RwSignal<String>,
    /// The muscle groups that show all their entries.
    open: RwSignal<Vec<Option<String>>>,
}

impl Ctx {
    /// Saves the exercise if it is new and the machine it needs, then hands both to the caller.
    fn hand_over(&self, exercise: Exercise, is_new: bool) {
        let this = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            match this.save(exercise, is_new).await {
                // Closed while saving: nothing is added.
                Ok(picked) => {
                    if this.busy.try_get_untracked().is_some() {
                        // A sheet that stays open takes over what was saved, ready for more.
                        if let Some(marked) = this.marked {
                            this.keep(&picked);
                            let id = picked.exercise.meta.id.clone();
                            if !marked.with_untracked(|m| m.contains(&id)) {
                                this.added.update(|a| a.push(id));
                            }
                        }
                        this.on_pick.run(picked);
                    }
                }
                Err(message) => {
                    this.error.try_set(Some(message));
                    this.busy.try_set(false);
                }
            }
        });
    }

    fn keep(&self, picked: &Picked) {
        self.library.update(|l| {
            let id = &picked.exercise.meta.id;
            if !l.exercises.iter().any(|e| &e.meta.id == id) {
                l.exercises.push(picked.exercise.clone());
            }
            if let Some(machine) = &picked.machine
                && !l.machines.iter().any(|m| m.meta.id == machine.meta.id)
            {
                l.machines.push(machine.clone());
            }
        });
        if self.creating.get_untracked().is_some() {
            self.query.set(String::new());
            self.creating.set(None);
        }
        self.busy.set(false);
    }

    async fn save(&self, exercise: Exercise, is_new: bool) -> Result<Picked, String> {
        let error = |e| format!("Could not save: {e}");
        if is_new {
            self.state.exercises().put(&exercise).await.map_err(error)?;
        }
        let id = &exercise.meta.id;
        let taken = self
            .taken
            .try_with_value(|t| t.contains(id))
            .unwrap_or(false);
        if taken || self.bare {
            return Ok(Picked {
                exercise,
                machine: None,
            });
        }
        let machines = self
            .library
            .try_with_untracked(|l| l.machines.clone())
            .unwrap_or_default();
        let existing = machines
            .iter()
            .find(|m| !m.meta.is_deleted() && m.gym == self.gym && m.exercises.contains(id))
            .cloned();
        let machine = match existing {
            Some(machine) => Some(machine),
            None => {
                let new = ensure_machine(
                    &exercise,
                    &self.gym,
                    &machines,
                    &self.state.ids,
                    &self.state.clock,
                );
                if let Some(machine) = &new {
                    self.state
                        .repository::<Machine>()
                        .put(machine)
                        .await
                        .map_err(error)?;
                }
                new
            }
        };
        Ok(Picked { exercise, machine })
    }

    /// Whether this press counts; a second one while saving does not.
    fn lock(&self) -> bool {
        if self.busy.get_untracked() {
            return false;
        }
        self.busy.set(true);
        self.error.set(None);
        true
    }

    fn pick(&self, source: &PickSource) {
        if let (Some(on_unpick), PickSource::Own { exercise, .. }) = (self.on_unpick, source)
            && self.added.with_untracked(|a| a.contains(exercise))
            && self
                .marked
                .is_some_and(|m| m.with_untracked(|m| m.contains(exercise)))
        {
            self.added.update(|a| a.retain(|id| id != exercise));
            on_unpick.run(exercise.clone());
            return;
        }
        if !self.lock() {
            return;
        }
        match source {
            PickSource::Own { exercise, .. } => {
                let found = self.library.with_untracked(|l| {
                    l.exercises.iter().find(|e| &e.meta.id == exercise).cloned()
                });
                match found {
                    Some(found) => self.hand_over(found, false),
                    None => self.busy.set(false),
                }
            }
            PickSource::Starter(starter) => {
                let exercise = exercise_from_starter(starter, &self.state.ids, &self.state.clock);
                self.hand_over(exercise, true);
            }
        }
    }

    fn create(&self, draft: Draft) {
        let name = match self
            .library
            .with_untracked(|l| validate_name(&draft.name, &l.exercises, None))
        {
            Ok(name) => name,
            Err(e) => {
                self.error.set(Some(format!("The name is not valid: {e}.")));
                return;
            }
        };
        if !self.lock() {
            return;
        }
        let exercise = Exercise {
            meta: RecordMeta::new(self.state.ids.new_id(), self.state.clock.now()),
            name,
            kind: if draft.measure == Measure::Duration {
                ExerciseKind::Other
            } else {
                ExerciseKind::Machine
            },
            measure: draft.measure,
            aliases: Vec::new(),
            muscles: vec![draft.muscle],
            workout_types: Vec::new(),
        };
        self.hand_over(exercise, true);
    }

    fn row(&self, entry: &PickEntry) -> impl IntoView + use<> {
        let (this, source) = (self.clone(), entry.source.clone());
        let name = entry.name.clone();
        let letters: String = name.chars().take(2).collect();
        let tint = name.bytes().map(usize::from).sum::<usize>();
        let value = entry.last.as_ref().map(last_text).unwrap_or_default();
        let (marked, own) = (
            self.marked,
            match &entry.source {
                PickSource::Own { exercise, .. } => Some(exercise.clone()),
                PickSource::Starter(_) => None,
            },
        );
        let checked = move || {
            marked
                .zip(own.clone())
                .is_some_and(|(marked, id)| marked.with(|m| m.contains(&id)))
        };
        let is_checked = checked.clone();
        let value = Signal::derive(move || {
            if is_checked() {
                "Added".to_string()
            } else {
                value.clone()
            }
        });
        let leading = ViewFn::from(move || {
            let (checked, letters) = (checked.clone(), letters.clone());
            move || {
                if checked() {
                    view! { <Badge text="\u{2713}".to_string() tint=tint /> }.into_any()
                } else {
                    view! { <Badge text=letters.clone() tint=tint /> }.into_any()
                }
            }
        });
        view! {
            <MenuRow
                title=name
                value=value
                detail=entry.also.clone().unwrap_or_default()
                leading=leading
                chevron=false
                on_press=Callback::new(move |()| this.pick(&source))
            />
        }
    }

    fn group(&self, header: String, rows: &[PickEntry]) -> impl IntoView + use<> {
        let rows = rows.iter().map(|e| self.row(e)).collect_view();
        view! { <MenuGroup header=header>{rows}</MenuGroup> }
    }

    /// A muscle group: its first entries, and a row that opens the rest.
    fn muscle_group(
        &self,
        header: String,
        key: Option<String>,
        rows: &[PickEntry],
    ) -> impl IntoView + use<> {
        let (open, total) = (self.open, rows.len());
        let shown = shown_of(total, open.with(|o| o.contains(&key)));
        let first = rows[..shown].iter().map(|e| self.row(e)).collect_view();
        let more = (shown < total).then(|| {
            view! {
                <MenuRow
                    title=format!("Show all ({total})")
                    chevron=false
                    on_press=Callback::new(move |()| open.update(|o| o.push(key.clone())))
                />
            }
        });
        view! { <MenuGroup header=header>{first} {more}</MenuGroup> }
    }

    fn list(&self, list: &PickList) -> AnyView {
        let muscles = self.library.with_untracked(|l| l.muscles.clone());
        match list {
            PickList::Found(found) if found.is_empty() => ().into_any(),
            PickList::Found(found) => self.group("Found".to_string(), found).into_any(),
            PickList::Browse { recent, groups } => {
                let recent = (!recent.is_empty()).then(|| self.group("Recent".to_string(), recent));
                let groups = groups
                    .iter()
                    .map(|g| {
                        let name = g
                            .muscle
                            .as_deref()
                            .and_then(|m| muscle_name(m, &muscles))
                            .unwrap_or("Other")
                            .to_string();
                        self.muscle_group(name, g.muscle.clone(), &g.entries)
                    })
                    .collect_view();
                view! { {recent} {groups} }.into_any()
            }
        }
    }

    /// The two questions about a new exercise, both filled in.
    fn form(
        &self,
        name: String,
        guess: Option<&str>,
        on_back: Callback<()>,
    ) -> impl IntoView + use<> {
        let (keys, names): (Vec<String>, Vec<String>) = self.library.with_untracked(|l| {
            BUILTIN
                .iter()
                .map(|m| (m.key.to_string(), m.name.to_string()))
                .chain(
                    l.muscles
                        .iter()
                        .filter(|g| !g.meta.is_deleted())
                        .map(|g| (g.key().to_string(), g.name.clone())),
                )
                .unzip()
        });
        let muscle = RwSignal::new(keys.iter().position(|k| Some(k.as_str()) == guess));
        let measure = RwSignal::new(0usize);
        let label = format!("Create \"{name}\"");
        let this = self.clone();
        let error = self.error;
        let create = Callback::new(move |()| {
            let Some(chosen) = muscle.get_untracked() else {
                error.set(Some("Choose what it trains.".to_string()));
                return;
            };
            this.create(Draft {
                name: name.clone(),
                muscle: keys[chosen].clone(),
                measure: measure_at(measure.get_untracked()),
            });
        });
        view! {
            <Text>"What does it train?"</Text>
            <Choice
                options=names
                selected=Signal::derive(move || muscle.get())
                on_select=Callback::new(move |i: usize| {
                    error.set(None);
                    muscle.set(Some(i));
                })
            />
            <Text>"Measured by"</Text>
            <Choice
                options=Signal::derive(measure_options)
                selected=Signal::derive(move || Some(measure.get()))
                on_select=Callback::new(move |i: usize| measure.set(i))
            />
            <Button label=label on_press=create />
            <Button label="Back" variant=ButtonVariant::Plain on_press=on_back />
        }
    }
}

/// The sheet "Add exercise". Render it only while it is open.
///
/// `person` is whose last values it shows. For the exercises in `taken` no machine is made,
/// because the caller has them already. With `on_discard` the sheet offers "Discard workout".
///
/// `extra` is shown above the search. With `on_unpick`, a second tap on an exercise that was
/// checked in this sheet takes it back.
///
/// With `marked` the sheet stays usable after a pick, to add several: the exercises in it carry
/// a check mark, and the button that closes it reads "Done". With `bare` no machine is made at
/// all, for a caller that only needs the exercise.
#[component]
pub fn AddExerciseSheet(
    gym: RecordId,
    person: RecordId,
    #[prop(optional)] taken: Vec<RecordId>,
    on_pick: Callback<Picked>,
    on_scan: Callback<()>,
    on_close: Callback<()>,
    #[prop(optional_no_strip)] on_discard: Option<Callback<()>>,
    #[prop(optional, into)] marked: Option<Signal<Vec<RecordId>>>,
    #[prop(optional)] bare: bool,
    #[prop(optional_no_strip)] extra: Option<ViewFn>,
    #[prop(optional, into)] on_unpick: Option<Callback<RecordId>>,
) -> impl IntoView {
    let state = expect_context::<AppState>();
    let loaded = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    // The name and muscle guess of the exercise being created.
    let creating: RwSignal<Option<(String, Option<String>)>> = RwSignal::new(None);
    let ctx = Ctx {
        state: state.clone(),
        gym: gym.clone(),
        taken: StoredValue::new(taken),
        library: RwSignal::new(Library::default()),
        error: RwSignal::new(None),
        busy: RwSignal::new(false),
        on_pick,
        marked,
        bare,
        creating,
        added: RwSignal::new(Vec::new()),
        on_unpick,
        query,
        open: RwSignal::new(Vec::new()),
    };
    let (library, error) = (ctx.library, ctx.error);
    wasm_bindgen_futures::spawn_local(async move {
        match load(&state).await {
            Ok(data) => {
                library.try_set(data);
                loaded.try_set(true);
            }
            Err(message) => {
                error.try_set(Some(message));
            }
        }
    });
    let ctx = StoredValue::new_local(ctx);
    let list = Memo::new(move |_| {
        let query = query.get();
        let person = person.clone();
        let gym = gym.clone();
        library.with(move |l| {
            pick_list(
                &query,
                &l.exercises,
                &l.machines,
                &gym,
                &l.sets,
                &person,
                &l.muscles,
            )
        })
    });
    let search = move || {
        view! {
            <TextField
                label="Search or type a new name"
                value=query
                on_input=Callback::new(move |v| {
                    error.set(None);
                    query.set(v);
                })
                enterkeyhint="search"
            />
            <Button label="Scan" variant=ButtonVariant::Tonal on_press=on_scan />
            {move || {
                ctx.with_value(|c| c.open.track());
                loaded
                    .get()
                    .then(|| {
                        list.with(|l| {
                            let offer = new_name(&query.get(), l)
                                .map(|name| {
                                    let guess = guess_muscle(&name, l);
                                    let label = format!("Create \"{name}\"");
                                    view! {
                                        <Button
                                            label=label
                                            variant=ButtonVariant::Tonal
                                            on_press=Callback::new(move |()| {
                                                creating.set(Some((name.clone(), guess.clone())));
                                            })
                                        />
                                    }
                                });
                            view! { {ctx.with_value(|c| c.list(l))} {offer} }
                        })
                    })
            }}
        }
    };
    let content = move || {
        view! {
            <Stack>
                {move || error.get().map(|m| view! { <Banner message=m /> })}
                {move || match creating.get() {
                    Some((name, guess)) => {
                        let back = Callback::new(move |()| creating.set(None));
                        ctx.with_value(|c| c.form(name, guess.as_deref(), back))
                            .into_any()
                    }
                    None => view! { {extra.as_ref().map(ViewFn::run)} {search()} }.into_any(),
                }}
            </Stack>
        }
    };
    if marked.is_some() {
        return view! {
            <Sheet title="Add exercise" close_label="Done" on_close=on_close>{content()}</Sheet>
        }
        .into_any();
    }
    match on_discard {
        Some(discard) => {
            let footer = ViewFn::from(move || {
                view! {
                    <Button
                        label="Discard workout"
                        variant=ButtonVariant::Plain
                        on_press=discard
                    />
                }
            });
            view! {
                <Sheet title="Add exercise" on_close=on_close footer=footer>
                    {content()}
                </Sheet>
            }
            .into_any()
        }
        None => {
            view! { <Sheet title="Add exercise" on_close=on_close>{content()}</Sheet> }.into_any()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::units::Grams;

    fn entry(name: &str, muscle: &str) -> PickEntry {
        PickEntry {
            name: name.to_string(),
            also: None,
            muscle: Some(muscle.to_string()),
            last: None,
            source: PickSource::Own {
                exercise: RecordId::new(name),
                machine: None,
            },
        }
    }

    #[test]
    fn a_new_name_is_offered_only_when_no_exercise_has_it() {
        let list = PickList::Found(vec![entry("Leg press", "quads")]);
        assert_eq!(new_name(" leg ", &list).as_deref(), Some("leg"));
        assert_eq!(new_name("leg press", &list), None);
        assert_eq!(new_name("  ", &list), None);
    }

    #[test]
    fn the_muscle_is_guessed_from_a_shared_word() {
        let list = PickList::Found(vec![entry("Shoulder press", "shoulders")]);
        assert_eq!(
            guess_muscle("Incline press", &list).as_deref(),
            Some("shoulders")
        );
        assert_eq!(guess_muscle("Hip thrust", &list), None);
        assert_eq!(guess_muscle("Zercher", &list), None);
    }

    #[test]
    fn a_group_shows_five_until_it_is_opened() {
        assert_eq!(shown_of(3, false), 3);
        assert_eq!(shown_of(14, false), 5);
        assert_eq!(shown_of(14, true), 14);
    }

    #[test]
    fn last_values_carry_their_unit() {
        let last = |reps, weight, length_ms| LastValue {
            reps,
            weight,
            level: None,
            length_ms,
        };
        assert_eq!(
            last_text(&last(Some(10), Some(Grams::new(55_000)), 0)),
            "55 kg \u{d7} 10"
        );
        assert_eq!(last_text(&last(None, None, 600_000)), "10:00");
    }
}
