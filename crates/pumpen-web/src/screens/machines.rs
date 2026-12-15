//! Screen `machines`. Owned by task #129.
//!
//! Every machine that was scanned or created, by gym and name. A row opens the machine, where
//! it can be renamed or removed; "Scan a machine" starts the scan.

use leptos::prelude::*;
use pumpen_core::gym::Gym;
use pumpen_core::machine::Machine;
use pumpen_core::ports::Repository;
use pumpen_core::record::RecordId;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::Banner;
use pumpen_ui::layout::{Page, Stack};
use pumpen_ui::text::{Button, Heading, List, ListItem, Text, TextVariant};

use crate::nav::{IdentifyIntent, Screen, history_back, navigate, use_bar};
use crate::state::AppState;

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MachineRow {
    pub id: RecordId,
    pub name: String,
    pub gym: String,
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
        })
        .collect();
    rows.sort_by_key(|r| (r.gym.to_lowercase(), r.name.to_lowercase()));
    rows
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
    let scan = Callback::new(|()| navigate(Screen::Identify(IdentifyIntent::Open)));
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
                    }
                    .into_any(),
                    Some(list) => {
                        let items = list
                            .into_iter()
                            .map(|row| {
                                let id = row.id;
                                view! {
                                    <ListItem
                                        title=row.name
                                        subtitle=row.gym
                                        on_press=Callback::new(move |()| {
                                            navigate(Screen::Machine(id.clone()))
                                        })
                                    />
                                }
                            })
                            .collect_view();
                        view! { <List>{items}</List> }.into_any()
                    }
                }}
                <Button label="Scan a machine" on_press=scan />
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
