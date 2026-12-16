//! Screen `machines`. Owned by task #129.
//!
//! Every machine that was scanned or created, grouped by gym. A row opens the machine, where it
//! can be renamed or removed. Scanning starts from the bar's "Scan"; an empty list also offers
//! "Scan a machine".

use leptos::prelude::*;
use pumpen_core::gym::Gym;
use pumpen_core::machine::Machine;
use pumpen_core::ports::Repository;
use pumpen_core::record::RecordId;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::Banner;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{Button, Heading, Text, TextVariant};

use crate::nav::{Screen, history_back, navigate, use_bar};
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

/// The Machines screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    let rows: RwSignal<Option<Vec<MachineRow>>> = RwSignal::new(None);
    let error: RwSignal<Option<String>> = RwSignal::new(None);
    leptos::task::spawn_local(async move {
        let machines = state.repository::<Machine>().list().await;
        let gyms = state.gyms().list().await;
        match (machines, gyms) {
            (Ok(m), Ok(g)) => rows.set(Some(sorted_machines(&m, &g))),
            (Err(e), _) => {
                error.set(Some(format!("Could not read machines: {e}")));
                rows.set(Some(Vec::new()));
            }
            (_, Err(e)) => {
                error.set(Some(format!("Could not read gyms: {e}")));
                rows.set(Some(Vec::new()));
            }
        }
    });
    let scan = Callback::new(|()| navigate(Screen::ScanSetup));
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("Scan", scan))),
    );
    view! {
        <Page scroll=true>
            <Stack>
                <Heading level=1>"Machines"</Heading>
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {move || match rows.get() {
                    None => view! { <Text>"Loading"</Text> }.into_any(),
                    Some(list) if list.is_empty() => view! {
                        <Text variant=TextVariant::Caption>
                            "No machines yet. Scan one to add it."
                        </Text>
                        <Button label="Scan a machine" on_press=scan />
                    }
                    .into_any(),
                    Some(list) => {
                        let groups: Vec<_> = group_by_gym(list)
                            .into_iter()
                            .map(|group| {
                                let gym = group.gym;
                                let rows = group
                                    .rows
                                    .into_iter()
                                    .map(|row| {
                                        let id = row.id;
                                        view! {
                                            <MenuRow
                                                title=row.name
                                                value=row.summary
                                                on_press=Callback::new(move |()| {
                                                    navigate(Screen::Machine(id.clone()))
                                                })
                                            />
                                        }
                                    })
                                    .collect_view();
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
    }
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
