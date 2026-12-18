//! Screen `machines`. Owned by task #129.
//!
//! Every machine that was scanned or created, grouped by gym. A row opens the machine, where it
//! can be renamed or removed. Scanning starts from the bar's "Scan"; an empty list also offers
//! "Scan a machine".

use leptos::prelude::*;
use pumpen_core::gym::Gym;
use pumpen_core::machine::Machine;
use pumpen_core::machine::copy_to_gym;
use pumpen_core::ports::Repository;
use pumpen_core::record::RecordId;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text, TextVariant};

use super::identify::set_next_gym;
use crate::nav::{Nav, Screen, history_back, navigate, show_toast, use_bar};
use crate::state::AppState;

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MachineRow {
    pub id: RecordId,
    pub name: String,
    pub gym: String,
    /// Maker and model, joined with a dot; empty when neither is known.
    pub summary: String,
}

/// The live machines by gym name, then machine name, ignoring case. A machine of an unknown
/// gym shows an empty gym name.
pub(crate) fn sorted_machines(machines: &[Machine], gyms: &[Gym]) -> Vec<MachineRow> {
    let mut rows: Vec<MachineRow> = machines
        .iter()
        .filter(|m| !m.meta.is_deleted())
        .map(|m| MachineRow {
            id: m.meta.id.clone(),
            name: m.name.clone(),
            gym: gyms
                .iter()
                .find(|g| g.meta.id == m.gym)
                .map(|g| g.name.clone())
                .unwrap_or_default(),
            summary: [m.maker.as_deref(), m.model.as_deref()]
                .into_iter()
                .flatten()
                .filter(|part| !part.trim().is_empty())
                .collect::<Vec<_>>()
                .join(" · "),
        })
        .collect();
    rows.sort_by_key(|r| (r.gym.to_lowercase(), r.name.to_lowercase()));
    rows
}

/// The rows of one gym, under its name. An empty gym name (unknown gym) has no header.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GymGroup {
    pub gym: String,
    pub rows: Vec<MachineRow>,
}

/// Groups sorted rows by gym, keeping their order. Rows of one gym must be adjacent, as
/// `sorted_machines` returns them.
pub(crate) fn group_by_gym(rows: Vec<MachineRow>) -> Vec<GymGroup> {
    let mut groups: Vec<GymGroup> = Vec::new();
    for row in rows {
        match groups.last_mut() {
            Some(group) if group.gym == row.gym => group.rows.push(row),
            _ => groups.push(GymGroup {
                gym: row.gym.clone(),
                rows: vec![row],
            }),
        }
    }
    groups
}

/// The machines of live gyms other than `gym`, as rows by gym and name: what can be copied
/// into `gym`.
pub(crate) fn copy_candidates(
    machines: &[Machine],
    gyms: &[Gym],
    gym: &RecordId,
) -> Vec<MachineRow> {
    let live_gyms: Vec<Gym> = gyms
        .iter()
        .filter(|g| !g.meta.is_deleted() && &g.meta.id != gym)
        .cloned()
        .collect();
    let others: Vec<Machine> = machines
        .iter()
        .filter(|m| live_gyms.iter().any(|g| g.meta.id == m.gym))
        .cloned()
        .collect();
    sorted_machines(&others, &live_gyms)
}

/// `name`, or `name 2`, `name 3`, ... when a live machine of the gym has the name already
/// (ignoring case).
pub(crate) fn unique_name(name: &str, taken: &[String]) -> String {
    let used = |candidate: &str| {
        taken
            .iter()
            .any(|t| t.to_lowercase() == candidate.to_lowercase())
    };
    if !used(name) {
        return name.to_string();
    }
    (2..)
        .map(|n| format!("{name} {n}"))
        .find(|candidate| !used(candidate))
        .unwrap_or_else(|| name.to_string())
}

/// The Machines screen: all machines, or those of one gym when the screen carries a gym.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let filter: Option<RecordId> =
        use_context::<Nav>().and_then(|nav| match nav.screen().get_untracked() {
            Screen::Machines(gym) => gym,
            _ => None,
        });
    set_next_gym(None);
    let all: RwSignal<Option<Vec<Machine>>> = RwSignal::new(None);
    let gyms: RwSignal<Vec<Gym>> = RwSignal::new(Vec::new());
    let error: RwSignal<Option<String>> = RwSignal::new(None);
    let copying = RwSignal::new(false);
    let single_gym = state.single_gym;
    {
        let state = state.clone();
        leptos::task::spawn_local(async move {
            let machines = state.repository::<Machine>().list().await;
            let loaded = state.gyms().list().await;
            match (machines, loaded) {
                (Ok(m), Ok(g)) => {
                    gyms.try_set(g);
                    all.try_set(Some(m));
                }
                (Err(e), _) => {
                    error.try_set(Some(format!("Could not read machines: {e}")));
                    all.try_set(Some(Vec::new()));
                }
                (_, Err(e)) => {
                    error.try_set(Some(format!("Could not read gyms: {e}")));
                    all.try_set(Some(Vec::new()));
                }
            }
        });
    }
    let scan_gym = filter.clone();
    let scan = Callback::new(move |()| {
        set_next_gym(scan_gym.clone());
        navigate(Screen::ScanSetup)
    });
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("Scan", scan))),
    );
    let gym_name = {
        let filter = filter.clone();
        Signal::derive(move || {
            filter
                .as_ref()
                .and_then(|id| {
                    gyms.with(|g| g.iter().find(|g| &g.meta.id == id).map(|g| g.name.clone()))
                })
                .unwrap_or_default()
        })
    };
    let copy_into = {
        let filter = filter.clone();
        let state = state.clone();
        Callback::new(move |source: RecordId| {
            copying.set(false);
            let (Some(target), Some(list)) = (filter.clone(), all.get_untracked()) else {
                return;
            };
            let Some(src) = list.iter().find(|m| m.meta.id == source).cloned() else {
                return;
            };
            let mut copy = copy_to_gym(&src, &target, &state.ids, &state.clock);
            let taken: Vec<String> = list
                .iter()
                .filter(|m| m.gym == target && !m.meta.is_deleted())
                .map(|m| m.name.clone())
                .collect();
            copy.name = unique_name(&copy.name, &taken);
            let state = state.clone();
            leptos::task::spawn_local(async move {
                match state.repository::<Machine>().put(&copy).await {
                    Ok(()) => {
                        all.update(|l| {
                            if let Some(l) = l {
                                l.push(copy);
                            }
                        });
                        show_toast("Copied");
                    }
                    Err(e) => {
                        error.try_set(Some(format!("Could not save: {e}")));
                    }
                }
            });
        })
    };
    let heading_filter = filter.clone();
    let dialog_filter = StoredValue::new(filter.clone());
    let body_filter = filter.clone();
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                {move || match heading_filter.is_some() {
                    true => view! { <PageTitle title="Machines" overline=gym_name.get() /> }.into_any(),
                    false => view! { <PageTitle title="Machines" /> }.into_any(),
                }}
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {move || match (all.get(), body_filter.clone()) {
                    (None, _) => view! { <Text>"Loading"</Text> }.into_any(),
                    (Some(list), Some(gym)) => {
                        let rows = sorted_machines(
                            &list.iter().filter(|m| m.gym == gym).cloned().collect::<Vec<_>>(),
                            &gyms.get(),
                        );
                        let can_copy = !copy_candidates(&list, &gyms.get(), &gym).is_empty();
                        view! {
                            <Stack gap=Gap::Large>
                                {if rows.is_empty() {
                                    view! {
                                        <EmptyState
                                            title="No machines here yet"
                                            text="Scan one while you train here."
                                            action_label="Scan"
                                            on_action=scan
                                        />
                                    }
                                    .into_any()
                                } else {
                                    view! { <MenuGroup>{machine_rows(rows)}</MenuGroup> }.into_any()
                                }}
                                {can_copy
                                    .then(|| {
                                        view! {
                                            <MenuGroup>
                                                <MenuRow
                                                    title="Copy from another gym"
                                                    icon=IconName::Copy
                                                    chevron=false
                                                    on_press=Callback::new(move |()| copying.set(true))
                                                />
                                            </MenuGroup>
                                        }
                                    })}
                            </Stack>
                        }
                        .into_any()
                    }
                    (Some(list), None) if single_gym.get().is_some() => {
                        // Always the same gym: one flat list, no gym groups.
                        let gym = single_gym.get();
                        let own: Vec<Machine> = list
                            .into_iter()
                            .filter(|m| Some(&m.gym) == gym.as_ref())
                            .collect();
                        if own.is_empty() {
                            view! {
                                <Text variant=TextVariant::Caption>
                                    "No machines yet. Scan one to add it."
                                </Text>
                                <Button label="Scan a machine" on_press=scan />
                            }
                            .into_any()
                        } else {
                            let rows = sorted_machines(&own, &gyms.get());
                            view! { <MenuGroup>{machine_rows(rows)}</MenuGroup> }.into_any()
                        }
                    }
                    (Some(list), None) if list.is_empty() => view! {
                        <Text variant=TextVariant::Caption>
                            "No machines yet. Scan one to add it."
                        </Text>
                        <Button label="Scan a machine" on_press=scan />
                    }
                    .into_any(),
                    (Some(list), None) => {
                        let groups: Vec<_> = group_by_gym(sorted_machines(&list, &gyms.get()))
                            .into_iter()
                            .map(|group| {
                                let gym = group.gym;
                                let rows = machine_rows(group.rows);
                                if gym.is_empty() {
                                    view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
                                } else {
                                    view! { <MenuGroup header=gym>{rows}</MenuGroup> }.into_any()
                                }
                            })
                            .collect_view();
                        view! { <Stack>{groups}</Stack> }.into_any()
                    }
                }}
            </Stack>
        </Page>
        <Show when=move || copying.get()>
            <Dialog
                title="Copy from another gym"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| copying.set(false)),
                    ),
                ]
            >
                <Text variant=TextVariant::Caption>
                    "A copy keeps the name, exercises and weights. Scan it here to add its code."
                </Text>
                {move || {
                    let (Some(gym), Some(list)) = (dialog_filter.get_value(), all.get()) else {
                        return ().into_any();
                    };
                    group_by_gym(copy_candidates(&list, &gyms.get(), &gym))
                        .into_iter()
                        .map(|group| {
                            let rows = group
                                .rows
                                .into_iter()
                                .map(|row| {
                                    let id = row.id;
                                    view! {
                                        <MenuRow
                                            title=row.name
                                            chevron=false
                                            on_press=Callback::new(move |()| copy_into.run(id.clone()))
                                        />
                                    }
                                })
                                .collect_view();
                            view! { <MenuGroup header=group.gym>{rows}</MenuGroup> }
                        })
                        .collect_view()
                        .into_any()
                }}
            </Dialog>
        </Show>
    }
}

/// The rows of machines: a row opens the machine.
fn machine_rows(rows: Vec<MachineRow>) -> impl IntoView {
    rows.into_iter()
        .map(|row| {
            let id = row.id;
            view! {
                <MenuRow
                    title=row.name
                    value=row.summary
                    on_press=Callback::new(move |()| navigate(Screen::Machine(id.clone())))
                />
            }
        })
        .collect_view()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::kinds::MachineType;
    use pumpen_core::record::{RecordMeta, Timestamp};
    use pumpen_core::units::Grams;
    use pumpen_core::weights::generate_kg;

    fn gym(id: &str, name: &str) -> Gym {
        Gym {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            name: name.to_string(),
            position: None,
            aliases: Vec::new(),
        }
    }

    fn machine(id: &str, gym: &str, name: &str) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: name.to_string(),
            maker: None,
            model: None,
            machine_type: MachineType::Other,
            exercises: Vec::new(),
            identifiers: Vec::new(),
            weights: generate_kg(Grams::new(5000), Grams::new(5000), 2).unwrap(),
            setting_fields: Vec::new(),
            per_exercise_only: false,
            aliases: Vec::new(),
        }
    }

    #[test]
    fn copy_candidates_are_the_live_machines_of_other_live_gyms() {
        let mut closed = gym("g3", "Closed");
        closed.meta.soft_delete(Timestamp(2));
        let gyms = vec![gym("g1", "Alpha"), gym("g2", "Beta"), closed];
        let mut gone = machine("m4", "g2", "Gone");
        gone.meta.soft_delete(Timestamp(2));
        let machines = vec![
            machine("m1", "g1", "Here"),
            machine("m2", "g2", "There"),
            machine("m3", "g3", "Closed gym machine"),
            gone,
        ];
        let rows = copy_candidates(&machines, &gyms, &RecordId::new("g1"));
        let names: Vec<_> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, vec!["There"]);
        assert!(copy_candidates(&machines, &gyms, &RecordId::new("g2")).len() == 1);
    }

    #[test]
    fn a_copy_gets_a_free_name() {
        let taken = vec!["Row".to_string(), "row 2".to_string()];
        assert_eq!(unique_name("Press", &taken), "Press");
        assert_eq!(unique_name("ROW", &taken), "ROW 3");
    }

    #[test]
    fn rows_carry_maker_and_model_as_summary() {
        let gyms = vec![gym("g1", "Alpha")];
        let mut both = machine("m1", "g1", "Press");
        both.maker = Some("Technogym".to_string());
        both.model = Some("Selection 700".to_string());
        let mut maker_only = machine("m2", "g1", "Row");
        maker_only.maker = Some("Life Fitness".to_string());
        let neither = machine("m3", "g1", "Curl");
        let rows = sorted_machines(&[both, maker_only, neither], &gyms);
        let summaries: Vec<_> = rows.iter().map(|r| r.summary.as_str()).collect();
        // Sorted by name: Curl, Press, Row.
        assert_eq!(
            summaries,
            vec!["", "Technogym · Selection 700", "Life Fitness"]
        );
    }

    #[test]
    fn groups_rows_under_their_gym_in_order() {
        let gyms = vec![gym("g1", "beta"), gym("g2", "Alpha")];
        let machines = vec![
            machine("m1", "g1", "Row"),
            machine("m2", "g2", "press"),
            machine("m3", "g1", "Abs"),
        ];
        let groups = group_by_gym(sorted_machines(&machines, &gyms));
        let shown: Vec<_> = groups
            .iter()
            .map(|g| {
                (
                    g.gym.as_str(),
                    g.rows.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
                )
            })
            .collect();
        assert_eq!(
            shown,
            vec![("Alpha", vec!["press"]), ("beta", vec!["Abs", "Row"])]
        );
    }

    #[test]
    fn sorted_by_gym_then_name_ignoring_case_and_removed() {
        let gyms = vec![gym("g1", "beta"), gym("g2", "Alpha")];
        let mut gone = machine("m5", "g2", "A first");
        gone.meta.soft_delete(Timestamp(2));
        let machines = vec![
            machine("m1", "g1", "Row"),
            machine("m2", "g2", "press"),
            machine("m3", "g2", "Curl"),
            machine("m4", "g1", "Abs"),
            gone,
        ];
        let rows = sorted_machines(&machines, &gyms);
        let shown: Vec<_> = rows
            .iter()
            .map(|r| (r.gym.as_str(), r.name.as_str()))
            .collect();
        assert_eq!(
            shown,
            vec![
                ("Alpha", "Curl"),
                ("Alpha", "press"),
                ("beta", "Abs"),
                ("beta", "Row")
            ]
        );
    }
}
