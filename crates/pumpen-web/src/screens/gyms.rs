//! Screen `gyms`. Task #175.
//!
//! The live gyms, the last used one first and marked, each with its number of machines. A row
//! opens the gym's hub; Next "New gym" opens a dialog with a name and "Use my position".

use leptos::prelude::*;
use pumpen_core::gym::{GeoPoint, Gym, order_for_picking};
use pumpen_core::logging::AppSettings;
use pumpen_core::machine::Machine;
use pumpen_core::person::validate_name;
use pumpen_core::ports::{Clock, IdSource, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::input::{TextField, Toggle};
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{ButtonVariant, PageTitle, Text};

use super::identify::set_next_gym;
use crate::nav::{Screen, history_back, navigate, show_toast, use_bar};
use crate::platform::geo;
use crate::state::AppState;

/// How long to wait for the position of a new gym, in ms.
pub(crate) const FIX_TIMEOUT_MS: u32 = 10_000;

/// "No machines yet", "1 machine" or "14 machines".
pub(crate) fn machines_text(count: usize) -> String {
    match count {
        0 => "No machines yet".to_string(),
        1 => "1 machine".to_string(),
        n => format!("{n} machines"),
    }
}

/// One row of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Row {
    pub id: RecordId,
    pub name: String,
    pub summary: String,
}

/// The live gyms, the last used first, then by name, each with its live machine count; the last
/// used one says so.
pub(crate) fn rows(gyms: &[Gym], machines: &[Machine], last_used: Option<&RecordId>) -> Vec<Row> {
    order_for_picking(gyms, last_used)
        .into_iter()
        .map(|gym| {
            let count = machines
                .iter()
                .filter(|m| !m.meta.is_deleted() && m.gym == gym.meta.id)
                .count();
            let mut summary = machines_text(count);
            if Some(&gym.meta.id) == last_used {
                summary.push_str(" \u{b7} Last used");
            }
            Row {
                id: gym.meta.id.clone(),
                name: gym.name.clone(),
                summary,
            }
        })
        .collect()
}

/// The Gyms screen.
#[allow(non_snake_case)]
pub fn View() -> impl IntoView {
    let state = expect_context::<AppState>();
    set_next_gym(None);
    let gyms: RwSignal<Option<Vec<Gym>>> = RwSignal::new(None);
    let machines: RwSignal<Vec<Machine>> = RwSignal::new(Vec::new());
    let last_used: RwSignal<Option<RecordId>> = RwSignal::new(None);
    let error = RwSignal::new(None::<String>);
    let adding = RwSignal::new(false);
    let name = RwSignal::new(String::new());
    let name_error = RwSignal::new(String::new());
    let with_position = RwSignal::new(false);
    let saving = RwSignal::new(false);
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
            let settings = state
                .repository::<AppSettings>()
                .list()
                .await
                .unwrap_or_default();
            last_used.try_set(settings.into_iter().next().and_then(|s| s.last_gym));
            match state.gyms().list().await {
                Ok(list) => gyms.try_set(Some(list)),
                Err(e) => {
                    error.try_set(Some(format!("Could not read gyms: {e}")));
                    gyms.try_set(Some(Vec::new()))
                }
            };
        });
    }
    let open_dialog = Callback::new(move |()| {
        name.set(String::new());
        name_error.set(String::new());
        with_position.set(false);
        adding.set(true);
    });
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || Some(BarAction::new("New gym", open_dialog))),
    );
    let add = {
        let state = state.clone();
        Callback::new(move |()| {
            if saving.get_untracked() {
                return;
            }
            let existing = gyms.get_untracked().unwrap_or_default();
            let valid = match validate_name(&name.get_untracked(), &existing, None) {
                Ok(valid) => valid,
                Err(e) => {
                    name_error.set(e.to_string());
                    return;
                }
            };
            saving.set(true);
            let want_position = with_position.get_untracked();
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let mut notice = "Gym added";
                let position = if want_position {
                    match geo::current_position(FIX_TIMEOUT_MS).await {
                        Ok(p) => Some(GeoPoint {
                            lat: p.lat,
                            lon: p.lon,
                        }),
                        Err(_) => {
                            notice = "Gym added without a position";
                            None
                        }
                    }
                } else {
                    None
                };
                let gym = Gym {
                    meta: RecordMeta::new(state.ids.new_id(), state.clock.now()),
                    name: valid,
                    position,
                    aliases: Vec::new(),
                };
                match state.gyms().put(&gym).await {
                    Ok(()) => {
                        gyms.update(|list| {
                            if let Some(list) = list {
                                list.push(gym);
                            }
                        });
                        adding.set(false);
                        show_toast(notice);
                    }
                    Err(e) => {
                        name_error.try_set(format!("Could not save: {e}"));
                    }
                }
                saving.try_set(false);
            });
        })
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Gyms" />
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                {move || match gyms.get() {
                    None => view! { <Text>"Loading"</Text> }.into_any(),
                    Some(list) if list.is_empty() => view! {
                        <EmptyState
                            title="No gym yet"
                            text="A gym holds the machines you scan there."
                            action_label="New gym"
                            on_action=open_dialog
                        />
                    }
                    .into_any(),
                    Some(list) => {
                        let rows = rows(&list, &machines.get(), last_used.get().as_ref())
                            .into_iter()
                            .map(|row| {
                                let id = row.id;
                                view! {
                                    <MenuRow
                                        title=row.name
                                        value=Signal::stored(row.summary)
                                        on_press=Callback::new(move |()| {
                                            navigate(Screen::Gym(id.clone()))
                                        })
                                    />
                                }
                            })
                            .collect_view();
                        view! { <MenuGroup>{rows}</MenuGroup> }.into_any()
                    }
                }}
            </Stack>
        </Page>
        <Show when=move || adding.get()>
            <Dialog
                title="New gym"
                actions=vec![
                    DialogAction::new(
                        "Cancel",
                        ButtonVariant::Plain,
                        Callback::new(move |()| adding.set(false)),
                    ),
                    DialogAction::new("Add", ButtonVariant::Primary, add)
                        .disabled(Signal::derive(move || saving.get())),
                ]
            >
                <Stack gap=Gap::Small>
                    <TextField
                        label="Name"
                        value=name
                        on_input=Callback::new(move |v: String| {
                            name_error.set(String::new());
                            name.set(v);
                        })
                        placeholder="Downtown gym"
                        error=name_error
                    />
                    <Toggle
                        label="Use my position"
                        checked=with_position
                        on_change=Callback::new(move |on: bool| with_position.set(on))
                    />
                </Stack>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::kinds::MachineType;
    use pumpen_core::record::Timestamp;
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

    fn machine(id: &str, gym: &str) -> Machine {
        Machine {
            meta: RecordMeta::new(RecordId::new(id), Timestamp(1)),
            gym: RecordId::new(gym),
            name: id.to_string(),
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
    fn counts_read_as_none_one_or_many() {
        assert_eq!(machines_text(0), "No machines yet");
        assert_eq!(machines_text(1), "1 machine");
        assert_eq!(machines_text(14), "14 machines");
    }

    #[test]
    fn the_last_used_gym_comes_first_and_says_so() {
        let gyms = vec![gym("g1", "Alpha"), gym("g2", "Beta")];
        let mut gone = machine("m3", "g2");
        gone.meta.soft_delete(Timestamp(2));
        let machines = vec![machine("m1", "g2"), machine("m2", "g2"), gone];
        let list = rows(&gyms, &machines, Some(&RecordId::new("g2")));
        let shown: Vec<_> = list
            .iter()
            .map(|r| (r.name.as_str(), r.summary.as_str()))
            .collect();
        assert_eq!(
            shown,
            vec![
                ("Beta", "2 machines \u{b7} Last used"),
                ("Alpha", "No machines yet")
            ]
        );
    }

    #[test]
    fn removed_gyms_are_not_listed() {
        let mut closed = gym("g2", "Closed");
        closed.meta.soft_delete(Timestamp(2));
        let list = rows(&[gym("g1", "Alpha"), closed], &[], None);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].summary, "No machines yet");
    }
}
