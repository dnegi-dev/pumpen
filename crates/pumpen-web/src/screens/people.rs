//! Screens `people` (task #190): the list of people, the form for a new person and the page of
//! one person.
//!
//! The list is reached from Settings and from the Start screen. A person's page is a hub of rows
//! (name, color, photo, hold time); each row opens a `Dialog` that saves at once. Removing a
//! person is a soft delete behind a `Dialog`; the last person cannot be removed.

use leptos::prelude::*;
use pumpen_core::person::{HoldTime, Person, initials, next_free_color, validate_name};
use pumpen_core::ports::{Clock, Repository};
use pumpen_core::record::{RecordId, RecordMeta};
use pumpen_ui::avatar::{Avatar, AvatarSize};
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::card::EmptyState;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::input::ValueField;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow, RowTone};
use pumpen_ui::text::{Button, ButtonVariant, PageTitle, Text, TextVariant};

use crate::nav::{Nav, Screen, back, history_back, navigate, show_toast, use_bar};
use crate::screens::person_form::{ColorField, NameField, PersonForm, PersonPreview, PhotoField};
use crate::state::AppState;

/// A person can be removed while at least one other live person stays.
pub(crate) fn can_remove(live_count: usize) -> bool {
    live_count > 1
}

/// Who becomes active when `removed` goes: the first live person that is not `removed`.
pub(crate) fn successor(people: &[Person], removed: &RecordId) -> Option<Person> {
    people
        .iter()
        .find(|p| !p.meta.is_deleted() && &p.meta.id != removed)
        .cloned()
}

/// The text under "Hold time", for example `2000 ms`.
fn hold_text(hold: HoldTime) -> String {
    format!("{} ms", hold.millis())
}

/// The live people, loaded in the background; `None` while loading.
fn load_people(state: &AppState) -> RwSignal<Option<Vec<Person>>> {
    let people = RwSignal::new(None);
    let state = state.clone();
    wasm_bindgen_futures::spawn_local(async move {
        people.try_set(Some(state.people().list().await.unwrap_or_default()));
    });
    people
}

/// A round picture row for one person.
fn leading_avatar(person: &Person) -> ViewFn {
    let (image, initials, color) = (
        person.photo.clone(),
        initials(&person.name),
        person.color.clone(),
    );
    ViewFn::from(move || {
        view! {
            <Avatar
                image=image.clone()
                initials=initials.clone()
                color=color.clone()
                size=AvatarSize::Small
            />
        }
    })
}

/// The people list.
#[allow(non_snake_case)]
pub fn List() -> impl IntoView {
    let state = expect_context::<AppState>();
    let active = state.active_person;
    let people = load_people(&state);
    let add = Callback::new(|()| navigate(Screen::PersonNew));
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="People" overline="Settings" />
                {move || match people.get() {
                    None => view! { <Text>"Loading"</Text> }.into_any(),
                    Some(list) if list.is_empty() => view! {
                        <EmptyState
                            title="No person yet"
                            text="Add the people who train on this phone."
                            action_label="Add a person"
                            on_action=add
                        />
                    }
                    .into_any(),
                    Some(list) => {
                        let current = active.get().map(|p| p.meta.id);
                        let rows = list
                            .into_iter()
                            .map(|p| {
                                let id = p.meta.id.clone();
                                let value = Signal::stored(
                                    if current.as_ref() == Some(&id) { "Active" } else { "" }
                                        .to_string(),
                                );
                                view! {
                                    <MenuRow
                                        title=p.name.clone()
                                        leading=leading_avatar(&p)
                                        value=value
                                        on_press=Callback::new(move |()| {
                                            navigate(Screen::Person(id.clone()))
                                        })
                                    />
                                }
                            })
                            .collect_view();
                        view! {
                            <MenuGroup>{rows}</MenuGroup>
                            <MenuGroup>
                                <MenuRow title="Add a person" icon=IconName::Plus on_press=add />
                            </MenuGroup>
                        }
                        .into_any()
                    }
                }}
            </Stack>
        </Page>
    }
}

/// The form for a new person. Back leaves without saving; Next "Add" saves.
#[allow(non_snake_case)]
pub fn New() -> impl IntoView {
    let state = expect_context::<AppState>();
    let name = RwSignal::new(String::new());
    let color = RwSignal::new(String::new());
    let photo = RwSignal::new(None::<String>);
    let message = RwSignal::new(None::<String>);
    let saving = RwSignal::new(false);
    {
        // The next free color is suggested; the owner can change it.
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let existing = state.people().list().await.unwrap_or_default();
            color.try_set(next_free_color(&existing));
        });
    }
    let save = {
        let state = state.clone();
        Callback::new(move |()| {
            if saving.get_untracked() {
                return;
            }
            saving.set(true);
            message.set(None);
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let repo = state.people();
                let existing = repo.list().await.unwrap_or_default();
                let valid = match validate_name(&name.get_untracked(), &existing, None) {
                    Ok(valid) => valid,
                    Err(e) => {
                        message.try_set(Some(format!("Please check the name: {e}.")));
                        saving.try_set(false);
                        return;
                    }
                };
                let id = match state.ids.try_new_id() {
                    Ok(id) => id,
                    Err(e) => {
                        message.try_set(Some(e.to_string()));
                        saving.try_set(false);
                        return;
                    }
                };
                let person = Person {
                    meta: RecordMeta::new(id, state.clock.now()),
                    name: valid,
                    aliases: Vec::new(),
                    color: color.get_untracked(),
                    photo: photo.get_untracked(),
                    hold_time: HoldTime::default(),
                };
                match repo.put(&person).await {
                    Ok(()) => {
                        // The first person is the active one.
                        if state.active_person.get_untracked().is_none() {
                            state.set_active_person(Some(person));
                        }
                        show_toast("Person added");
                        back();
                    }
                    Err(e) => {
                        message.try_set(Some(e.to_string()));
                        saving.try_set(false);
                    }
                }
            });
        })
    };
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || {
            Some(BarAction::new("Add", save).enabled(Signal::derive(move || !saving.get())))
        }),
    );
    let on_error = Callback::new(move |text: String| message.set(Some(text)));
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="New person" overline="People" />
                {move || message.get().map(|m| view! { <Banner message=m /> })}
                <PersonForm name=name color=color photo=photo on_error=on_error />
            </Stack>
        </Page>
    }
}

/// Which dialog of the person's page is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Editing {
    Name,
    Color,
    Photo,
    Hold,
    Remove,
}

/// One change of a person's page.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Edit {
    Name(String),
    Color(String),
    Photo(Option<String>),
    Hold(HoldTime),
}

impl Edit {
    fn apply(self, person: &mut Person) {
        match self {
            Edit::Name(name) => person.name = name,
            Edit::Color(color) => person.color = color,
            Edit::Photo(photo) => person.photo = photo,
            Edit::Hold(hold) => person.hold_time = hold,
        }
    }
}

/// The page of one person.
#[allow(non_snake_case)]
pub fn Detail() -> impl IntoView {
    let state = expect_context::<AppState>();
    let id = use_context::<Nav>()
        .and_then(|nav| match nav.screen().get_untracked() {
            Screen::Person(id) => Some(id),
            _ => None,
        })
        .unwrap_or_else(|| RecordId::new(""));
    let person = RwSignal::new(None::<Person>);
    let live_count = RwSignal::new(0_usize);
    let message = RwSignal::new(None::<String>);
    let editing = RwSignal::new(None::<Editing>);
    let name = RwSignal::new(String::new());
    let color = RwSignal::new(String::new());
    let photo = RwSignal::new(None::<String>);
    {
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            live_count.try_set(state.people().list().await.unwrap_or_default().len());
            let found = state
                .people()
                .get(&id)
                .await
                .ok()
                .flatten()
                .filter(|p| !p.meta.is_deleted());
            person.try_set(found);
        });
    }
    let is_active = {
        let active = state.active_person;
        Signal::derive(move || {
            let own = person.with(|p| p.as_ref().map(|p| p.meta.id.clone()));
            own.is_some() && own == active.get().map(|p| p.meta.id)
        })
    };

    // Saves a change and keeps the shared state in step; `close` also closes the dialog.
    let change = {
        let state = state.clone();
        Callback::new(move |(edit, close): (Edit, bool)| {
            let Some(mut updated) = person.get_untracked() else {
                return;
            };
            edit.apply(&mut updated);
            updated.meta.touch(state.clock.now());
            message.set(None);
            // Shown at once; the save follows.
            person.set(Some(updated.clone()));
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match state.people().put(&updated).await {
                    Ok(()) => {
                        let was_active = state
                            .active_person
                            .get_untracked()
                            .is_some_and(|a| a.meta.id == updated.meta.id);
                        if was_active {
                            state.set_active_person(Some(updated));
                        }
                        if close {
                            editing.try_set(None);
                        }
                    }
                    Err(e) => {
                        message.try_set(Some(format!("Could not save: {e}")));
                    }
                }
            });
        })
    };
    let open = move |what: Editing| {
        Callback::new(move |()| {
            if let Some(p) = person.get_untracked() {
                name.set(p.name);
                color.set(p.color);
                photo.set(p.photo);
            }
            message.set(None);
            editing.set(Some(what));
        })
    };
    let close = Callback::new(move |()| editing.set(None));
    let save_name = {
        let state = state.clone();
        Callback::new(move |()| {
            let state = state.clone();
            let typed = name.get_untracked();
            let own = person.get_untracked().map(|p| p.meta.id);
            wasm_bindgen_futures::spawn_local(async move {
                let existing = state.people().list().await.unwrap_or_default();
                match validate_name(&typed, &existing, own.as_ref()) {
                    Ok(valid) => change.run((Edit::Name(valid), true)),
                    Err(e) => {
                        message.try_set(Some(format!("Please check the name: {e}.")));
                    }
                }
            });
        })
    };
    let save_color =
        Callback::new(move |()| change.run((Edit::Color(color.get_untracked()), true)));
    let save_photo =
        Callback::new(move |()| change.run((Edit::Photo(photo.get_untracked()), true)));
    let make_active = {
        let state = state.clone();
        Callback::new(move |()| {
            if let Some(p) = person.get_untracked() {
                let name = p.name.clone();
                state.set_active_person(Some(p));
                show_toast(format!("{name} is active"));
            }
        })
    };
    let remove = {
        let state = state.clone();
        Callback::new(move |()| {
            let Some(p) = person.get_untracked() else {
                return;
            };
            if !can_remove(live_count.get_untracked()) {
                return;
            }
            let state = state.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let repo = state.people();
                if let Err(e) = repo.soft_delete(&p.meta.id, state.clock.now()).await {
                    message.try_set(Some(format!("Could not remove: {e}")));
                    editing.try_set(None);
                    return;
                }
                let was_active = state
                    .active_person
                    .get_untracked()
                    .is_some_and(|a| a.meta.id == p.meta.id);
                if was_active {
                    let all = repo.list().await.unwrap_or_default();
                    state.set_active_person(successor(&all, &p.meta.id));
                }
                show_toast(format!("{} removed", p.name));
                back();
            });
        })
    };
    let hold = Signal::derive(move || {
        person.with(|p| p.as_ref().map_or_else(HoldTime::default, |p| p.hold_time))
    });
    let hold_labels = Signal::stored(
        HoldTime::steps()
            .into_iter()
            .map(hold_text)
            .collect::<Vec<_>>(),
    );
    let hold_selected = Signal::derive(move || hold.get().step_index());
    let hold_custom = Signal::derive(move || hold_text(hold.get()));
    let cancel = DialogAction::new("Cancel", ButtonVariant::Plain, close);
    let value_of = move |read: fn(&Person) -> String| {
        Signal::derive(move || person.with(|p| p.as_ref().map(read).unwrap_or_default()))
    };
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                {move || {
                    person
                        .with(|p| p.as_ref().map(|p| p.name.clone()))
                        .map(|title| view! { <PageTitle title=title overline="People" /> })
                }}
                {move || message.get().map(|m| view! { <Banner message=m /> })}
                <MenuGroup>
                    <MenuRow title="Name" value=value_of(|p| p.name.clone()) on_press=open(Editing::Name) />
                    <MenuRow
                        title="Color"
                        leading=ViewFn::from(move || {
                            // The page shows before the person is loaded, so read it reactively.
                            move || {
                                let c = person.with(|p| p.as_ref().map(|p| p.color.clone()));
                                view! {
                                    <Avatar
                                        initials=""
                                        color=c.unwrap_or_default()
                                        size=AvatarSize::Small
                                    />
                                }
                            }
                        })
                        on_press=open(Editing::Color)
                    />
                    <MenuRow
                        title="Photo"
                        value=value_of(|p| {
                            if p.photo.is_some() { "Set" } else { "None" }.to_string()
                        })
                        on_press=open(Editing::Photo)
                    />
                    <MenuRow
                        title="Hold time"
                        icon=IconName::Timer
                        value=value_of(|p| hold_text(p.hold_time))
                        on_press=open(Editing::Hold)
                    />
                </MenuGroup>
                <Show when=move || person.with(Option::is_some) && !is_active.get()>
                    <MenuGroup>
                        <MenuRow
                            title="Make active"
                            icon=IconName::Check
                            chevron=false
                            on_press=make_active
                        />
                    </MenuGroup>
                </Show>
                <Show when=move || person.with(Option::is_some) && can_remove(live_count.get())>
                    <MenuGroup>
                        <MenuRow
                            title="Remove person"
                            icon=IconName::Trash
                            tone=RowTone::Danger
                            on_press=open(Editing::Remove)
                        />
                    </MenuGroup>
                </Show>
            </Stack>
            {move || {
                let what = editing.get()?;
                let view = match what {
                    Editing::Name => view! {
                        <Dialog
                            title="Name"
                            actions=vec![
                                cancel.clone(),
                                DialogAction::new("Save", ButtonVariant::Primary, save_name),
                            ]
                        >
                            {move || message.get().map(|m| view! { <Banner message=m /> })}
                            <NameField name=name />
                        </Dialog>
                    }
                    .into_any(),
                    Editing::Color => view! {
                        <Dialog
                            title="Color"
                            actions=vec![
                                cancel.clone(),
                                DialogAction::new("Save", ButtonVariant::Primary, save_color),
                            ]
                        >
                            <ColorField color=color />
                        </Dialog>
                    }
                    .into_any(),
                    Editing::Photo => view! {
                        <Dialog
                            title="Photo"
                            actions=vec![
                                cancel.clone(),
                                DialogAction::new("Save", ButtonVariant::Primary, save_photo),
                            ]
                        >
                            {move || message.get().map(|m| view! { <Banner message=m /> })}
                            <PhotoField
                                photo=photo
                                on_error=Callback::new(move |t: String| message.set(Some(t)))
                            />
                            {move || {
                                let own = person.get();
                                own.map(|p| view! {
                                    <PersonPreview
                                        name=RwSignal::new(p.name)
                                        color=RwSignal::new(p.color)
                                        photo=photo
                                    />
                                })
                            }}
                        </Dialog>
                    }
                    .into_any(),
                    Editing::Hold => view! {
                        <Dialog
                            title="Hold time"
                            actions=vec![DialogAction::new("Done", ButtonVariant::Primary, close)]
                        >
                            <Text variant=TextVariant::Caption>
                                "How long the round button in the workout is held to confirm a move."
                            </Text>
                            <ValueField
                                labels=hold_labels
                                selected=hold_selected
                                custom_label=hold_custom
                                inputmode="numeric"
                                decrease_label="Shorter"
                                increase_label="Longer"
                                on_change=Callback::new(move |i| {
                                    change.run((Edit::Hold(HoldTime::from_step(i)), false))
                                })
                                on_edit=Callback::new(move |text: String| {
                                    if let Some(value) = HoldTime::parse_clamped(&text) {
                                        change.run((Edit::Hold(value), false));
                                    }
                                })
                            />
                            <Button
                                label="Reset"
                                variant=ButtonVariant::Tonal
                                disabled=Signal::derive(move || hold.get() == HoldTime::default())
                                on_press=Callback::new(move |()| {
                                    change.run((Edit::Hold(HoldTime::default()), false))
                                })
                            />
                        </Dialog>
                    }
                    .into_any(),
                    Editing::Remove => {
                        let who = person.with(|p| p.as_ref().map(|p| p.name.clone()).unwrap_or_default());
                        view! {
                            <Dialog
                                title=format!("Remove {who}?")
                                actions=vec![
                                    cancel.clone(),
                                    DialogAction::new("Remove", ButtonVariant::Danger, remove),
                                ]
                            >
                                <Text>
                                    "Past workouts keep their entries and the name. The person is no longer offered for new workouts."
                                </Text>
                            </Dialog>
                        }
                        .into_any()
                    }
                };
                Some(view)
            }}
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pumpen_core::record::Timestamp;

    fn person(id: &str, deleted: bool) -> Person {
        let mut meta = RecordMeta::new(RecordId::new(id), Timestamp(1));
        if deleted {
            meta.soft_delete(Timestamp(2));
        }
        Person {
            meta,
            name: id.to_string(),
            aliases: vec![],
            color: "#336699".to_string(),
            photo: None,
            hold_time: HoldTime::default(),
        }
    }

    #[test]
    fn the_last_person_cannot_be_removed() {
        assert!(!can_remove(0));
        assert!(!can_remove(1));
        assert!(can_remove(2));
    }

    #[test]
    fn the_first_other_live_person_takes_over() {
        let all = vec![person("a", false), person("b", true), person("c", false)];
        let next = successor(&all, &RecordId::new("a")).unwrap();
        assert_eq!(next.name, "c");
        assert!(successor(&all[..1], &RecordId::new("a")).is_none());
    }

    #[test]
    fn an_edit_changes_only_its_field() {
        let mut p = person("a", false);
        Edit::Color("#000000".into()).apply(&mut p);
        Edit::Hold(HoldTime::new(3000).unwrap()).apply(&mut p);
        Edit::Photo(Some("data:x".into())).apply(&mut p);
        Edit::Name("Ann".into()).apply(&mut p);
        assert_eq!(p.color, "#000000");
        assert_eq!(p.hold_time.millis(), 3000);
        assert_eq!(p.photo.as_deref(), Some("data:x"));
        assert_eq!(p.name, "Ann");
    }
}
