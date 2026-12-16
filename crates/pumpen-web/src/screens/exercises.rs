//! Screen `exercises`. Task #174.
//!
//! The exercise library, grouped by primary muscle in the built-in order, own groups after and
//! "Not set" last. Each row shows the kind and how many machines have the exercise. The bar's
//! Next is "New exercise". With more than 15 exercises a filter field narrows the rows by name.

use leptos::prelude::*;
use pumpen_core::exercise::Exercise;
use pumpen_core::exercise_catalog::match_name;
use pumpen_core::kinds::ExerciseKind;
use pumpen_core::machine::Machine;
use pumpen_core::muscle::{BUILTIN, MuscleGroup};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::RecordId;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::TextField;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{ButtonVariant, PageTitle, Text, TextVariant};

use super::muscle_groups::{self, NOT_SET};
use crate::nav::{Screen, history_back, navigate, show_toast, use_bar};
use crate::state::AppState;

/// The filter field is shown above this many exercises.
pub(crate) const FILTER_ABOVE: usize = 15;

/// The kinds in the order the choice shows them, with their labels.
const KINDS: [(ExerciseKind, &str); 4] = [
    (ExerciseKind::Machine, "Machine"),
    (ExerciseKind::Dumbbell, "Dumbbell"),
    (ExerciseKind::Barbell, "Barbell"),
    (ExerciseKind::Other, "Other"),
];

/// The labels of the kind choice.
pub(crate) fn kind_options() -> Vec<String> {
    KINDS.iter().map(|(_, l)| (*l).to_string()).collect()
}

/// The position of `kind` in the kind choice.
pub(crate) fn kind_index(kind: ExerciseKind) -> usize {
    KINDS.iter().position(|(k, _)| *k == kind).unwrap_or(0)
}

/// The kind at `index` of the kind choice; out of range falls back to machine.
pub(crate) fn kind_at(index: usize) -> ExerciseKind {
    KINDS.get(index).map_or(ExerciseKind::Machine, |(k, _)| *k)
}

/// The kind in words.
pub(crate) fn kind_text(kind: ExerciseKind) -> &'static str {
    KINDS[kind_index(kind)].1
}

/// "No machine yet", "On 1 machine" or "On 2 machines".
pub(crate) fn machines_text(count: usize) -> String {
    match count {
        0 => "No machine yet".to_string(),
        1 => "On 1 machine".to_string(),
        n => format!("On {n} machines"),
    }
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub id: RecordId,
    pub name: String,
    pub summary: String,
}

/// The rows of one muscle group, under its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Group {
    pub title: String,
    pub rows: Vec<Row>,
}

/// Whether the filter field is shown for `count` live exercises.
pub(crate) fn show_filter(count: usize) -> bool {
    count > FILTER_ABOVE
}

/// The live exercises whose name contains `query`, ignoring case and surrounding spaces. An
/// empty query keeps all.
pub(crate) fn filtered<'a>(exercises: &'a [Exercise], query: &str) -> Vec<&'a Exercise> {
    let q = query.trim().to_lowercase();
    exercises
        .iter()
        .filter(|e| !e.meta.is_deleted())
        .filter(|e| q.is_empty() || e.name.to_lowercase().contains(&q))
        .collect()
}

/// Groups `exercises` by primary muscle: built-in groups in their order, own groups by name,
/// "Not set" last (also for a primary muscle that is gone). Rows are by name, ignoring case.
/// Empty groups are left out.
pub(crate) fn group_by_muscle(
    exercises: &[&Exercise],
    machines: &[Machine],
    own: &[MuscleGroup],
) -> Vec<Group> {
    let mut slots: Vec<(Option<String>, String)> = BUILTIN
        .iter()
        .map(|b| (Some(b.key.to_string()), b.name.to_string()))
        .collect();
    let mut own_sorted: Vec<&MuscleGroup> = own.iter().filter(|g| !g.meta.is_deleted()).collect();
    own_sorted.sort_by_key(|g| g.name.to_lowercase());
    slots.extend(
        own_sorted
            .iter()
            .map(|g| (Some(g.key().to_string()), g.name.clone())),
    );
    slots.push((None, NOT_SET.to_string()));
    let known = |key: &str| slots.iter().any(|(k, _)| k.as_deref() == Some(key));
    let slot_of = |e: &Exercise| e.muscles.first().filter(|k| known(k)).cloned();
    slots
        .iter()
        .filter_map(|(key, title)| {
            let mut members: Vec<&&Exercise> =
                exercises.iter().filter(|e| slot_of(e) == *key).collect();
            members.sort_by_key(|e| e.name.to_lowercase());
            let rows: Vec<Row> = members
                .into_iter()
                .map(|e| {
                    let count = machines
                        .iter()
                        .filter(|m| !m.meta.is_deleted() && m.exercises.contains(&e.meta.id))
                        .count();
                    Row {
                        id: e.meta.id.clone(),
                        name: e.name.clone(),
                        summary: format!("{} \u{b7} {}", kind_text(e.kind), machines_text(count)),
                    }
                })
                .collect();
            (!rows.is_empty()).then(|| Group {
                title: title.clone(),
                rows,
            })
        })
        .collect()
}

/// The exercises without muscles whose name matches a starter suggestion, with the muscles the
/// suggestion has: (index in `exercises`, name, muscle keys). Only empty fields are filled.
pub(crate) fn fillable(exercises: &[Exercise]) -> Vec<(usize, String, Vec<String>)> {
    exercises
        .iter()
        .enumerate()
        .filter(|(_, e)| !e.meta.is_deleted() && e.muscles.is_empty())
        .filter_map(|(i, e)| {
            let starter = match_name(&e.name)?;
            let keys = starter.muscles.iter().map(|k| k.to_string()).collect();
            Some((i, e.name.clone(), keys))
        })
        .collect()
}

/// The Exercises screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let exercises: RwSignal<Option<Vec<Exercise>>> = RwSignal::new(None);
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let own: RwSignal<Vec<MuscleGroup>> = RwSignal::new(Vec::new());
    let error = RwSignal::new(None::<String>);
    let query = RwSignal::new(String::new());
    let filling = RwSignal::new(false);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            machines.try_set(
                state
                    .repository::<Machine>()
                    .list()
                    .await
                    .unwrap_or_default(),
            );
            own.try_set(muscle_groups::load(&state).await);
            match state.exercises().list().await {
                Ok(list) => exercises.try_set(Some(list)),
                Err(e) => {
                    error.try_set(Some(format!("Could not read exercises: {e}")));
                    exercises.try_set(Some(Vec::new()))
                }
            };
        });
    }
    let new_exercise = Callback::new(|()| navigate(Screen::ExerciseNew));
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("New exercise", new_exercise))),
    );
    let fill_list = Memo::new(move |_| {
        exercises.with(|list| list.as_deref().map(fillable).unwrap_or_default())
    });
    let fill = {
        let state = state.clone();
        Callback::new(move |()| {
            filling.set(false);
            let state = state.clone();
            let plan = fill_list.get_untracked();
            wasm_bindgen_futures::spawn_local(async move {
                let Some(mut all) = exercises.get_untracked() else {
                    return;
                };
                let now = state.clock.now();
                let mut done = 0;
                for (i, _, keys) in plan {
                    let Some(e) = all.get_mut(i).filter(|e| e.muscles.is_empty()) else {
                        continue;
                    };
                    e.set_muscles(&keys);
                    e.meta.touch(now);
                    match state.exercises().put(e).await {
                        Ok(()) => done += 1,
                        Err(err) => {
                            error.set(Some(format!("Could not save: {err}")));
                            break;
                        }
                    }
                }
                exercises.set(Some(all));
                if done > 0 {
                    show_toast(format!("Filled in {done}"));
                }
            });
        })
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Exercises" />
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {move || match exercises.get() {
                    None => view! { <Text>"Loading"</Text> }.into_any(),
                    Some(list) if list.is_empty() => view! {
                        <EmptyState
                            title="No exercises yet"
                            text="Exercises you add here or on a machine show up in this list."
                            action_label="New exercise"
                            on_action=new_exercise
                        />
                    }
                    .into_any(),
                    Some(list) => {
                        let total = list.len();
                        view! {
                            <Stack gap=Gap::Large>
                                <Show when=move || show_filter(total)>
                                    <TextField
                                        label="Filter by name"
                                        value=query
                                        on_input=Callback::new(move |v: String| query.set(v))
                                        placeholder="Bench"
                                    />
                                </Show>
                                {move || {
                                    let list = exercises.get().unwrap_or_default();
                                    let hits = filtered(&list, &query.get());
                                    if hits.is_empty() {
                                        return view! {
                                            <Text variant=TextVariant::Caption>
                                                "No exercise matches."
                                            </Text>
                                        }
                                        .into_any();
                                    }
                                    let groups = group_by_muscle(
                                        &hits,
                                        &machines.get(),
                                        &own.get(),
                                    );
                                    let n_fill = fill_list.get().len();
                                    let unfiltered = query.get().trim().is_empty();
                                    groups
                                        .into_iter()
                                        .map(|group| {
                                            let not_set = group.title == NOT_SET;
                                            let rows = group
                                                .rows
                                                .into_iter()
                                                .map(|row| {
                                                    let id = row.id;
                                                    view! {
                                                        <MenuRow
                                                            title=row.name
                                                            value=Signal::stored(row.summary)
                                                            on_press=Callback::new(move |()| {
                                                                navigate(Screen::Exercise(id.clone()))
                                                            })
                                                        />
                                                    }
                                                })
                                                .collect_view();
                                            let suggest = (not_set && n_fill > 0 && unfiltered)
                                                .then(|| {
                                                    view! {
                                                        <MenuRow
                                                            title=format!(
                                                                "Fill in {n_fill} from suggestions",
                                                            )
                                                            icon=IconName::Plus
                                                            chevron=false
                                                            on_press=Callback::new(move |()| {
                                                                filling.set(true)
                                                            })
                                                        />
                                                    }
                                                });
                                            view! {
                                                <MenuGroup header=group.title>{rows}{suggest}</MenuGroup>
                                            }
                                        })
                                        .collect_view()
                                        .into_any()
                                }}
                            </Stack>
                        }
                        .into_any()
                    }
                }}
            </Stack>
        </Page>
        <Show when=move || filling.get()>
            <Dialog
                title="Fill in from suggestions?"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| filling.set(false)),
                    ),
                    DialogAction::new("Fill in", ButtonVariant::Primary, fill),
                ]
            >
                <Text>"These exercises get what they train. Nothing else changes."</Text>
                <MenuGroup>
                    {move || {
                        let own = own.get();
                        fill_list
                            .get()
                            .into_iter()
                            .map(|(_, name, keys)| {
                                view! {
                                    <MenuRow
                                        title=name
                                        chevron=false
                                        value=Signal::stored(muscle_groups::names_text(&keys, &own))
                                        on_press=Callback::new(|()| {})
                                    />
                                }
                            })
                            .collect_view()
                    }}
                </MenuGroup>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::kinds::{MachineType, Measure};
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::units::Grams;
    use pumpen_core::weights::generate_kg;

    fn exercise(id: &str, name: &str, muscles: &[&str]) -> Exercise {
        Exercise {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
            kind: ExerciseKind::Barbell,
            measure: Measure::Weight,
            aliases: vec![],
            muscles: muscles.iter().map(|m| m.to_string()).collect(),
            workout_types: vec![],
        }
    }

    fn machine(id: &str, exercises: &[&str]) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new("g"),
            name: id.to_string(),
            maker: None,
            model: None,
            machine_type: MachineType::Other,
            exercises: exercises.iter().map(|e| RecordId::new(*e)).collect(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 2).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    fn own(id: &str, name: &str) -> MuscleGroup {
        MuscleGroup {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
        }
    }

    #[test]
    fn groups_follow_the_built_in_order_then_own_then_not_set() {
        let list = [
            exercise("e1", "Unknown thing", &[]),
            exercise("e2", "Neck curl", &["g1"]),
            exercise("e3", "Squat", &["quads"]),
            exercise("e4", "Bench", &["chest", "triceps"]),
            exercise("e5", "Fly", &["chest"]),
            exercise("e6", "Orphan", &["gone"]),
        ];
        let refs: Vec<&Exercise> = list.iter().collect();
        let groups = group_by_muscle(&refs, &[], &[own("g1", "Neck")]);
        let shown: Vec<(&str, Vec<&str>)> = groups
            .iter()
            .map(|g| {
                (
                    g.title.as_str(),
                    g.rows.iter().map(|r| r.name.as_str()).collect(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            vec![
                ("Chest", vec!["Bench", "Fly"]),
                ("Quads", vec!["Squat"]),
                ("Neck", vec!["Neck curl"]),
                ("Not set", vec!["Orphan", "Unknown thing"]),
            ]
        );
    }

    #[test]
    fn rows_show_the_kind_and_the_live_machines() {
        let list = [exercise("e1", "Bench", &["chest"])];
        let refs: Vec<&Exercise> = list.iter().collect();
        let mut gone = machine("m3", &["e1"]);
        gone.meta.soft_delete(Timestamp(2));
        let none = group_by_muscle(&refs, &[], &[]);
        assert_eq!(none[0].rows[0].summary, "Barbell \u{b7} No machine yet");
        let one = group_by_muscle(&refs, &[machine("m1", &["e1"]), gone.clone()], &[]);
        assert_eq!(one[0].rows[0].summary, "Barbell \u{b7} On 1 machine");
        let two = group_by_muscle(
            &refs,
            &[machine("m1", &["e1"]), machine("m2", &["e1"])],
            &[],
        );
        assert_eq!(two[0].rows[0].summary, "Barbell \u{b7} On 2 machines");
    }

    #[test]
    fn the_filter_shows_above_fifteen_and_matches_ignoring_case() {
        assert!(!show_filter(15));
        assert!(show_filter(16));
        let list = [
            exercise("e1", "Bench press", &[]),
            exercise("e2", "Leg press", &[]),
            exercise("e3", "Curl", &[]),
        ];
        let names = |q: &str| -> Vec<String> {
            filtered(&list, q).iter().map(|e| e.name.clone()).collect()
        };
        assert_eq!(names("PRESS"), ["Bench press", "Leg press"]);
        assert_eq!(names("  ben "), ["Bench press"]);
        assert_eq!(names("").len(), 3);
        assert!(names("zzz").is_empty());
    }

    #[test]
    fn only_empty_muscle_fields_with_a_starter_name_are_filled() {
        let mut set = exercise("e2", "Squat", &["glutes"]);
        set.muscles = vec!["glutes".into()];
        let list = [
            exercise("e1", "bench press", &[]),
            set,
            exercise("e3", "Mystery move", &[]),
        ];
        let plan = fillable(&list);
        assert_eq!(plan.len(), 1);
        assert_eq!(plan[0].0, 0);
        assert_eq!(plan[0].2.first().map(String::as_str), Some("chest"));
    }

    #[test]
    fn kind_choice_round_trips() {
        for i in 0..4 {
            assert_eq!(kind_index(kind_at(i)), i);
        }
        assert_eq!(kind_options(), ["Machine", "Dumbbell", "Barbell", "Other"]);
        assert_eq!(machines_text(0), "No machine yet");
    }
}
