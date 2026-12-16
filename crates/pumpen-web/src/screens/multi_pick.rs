//! A dialog to pick several entries from a list of rows. Task #174.
//!
//! The exercise screens use it for what an exercise trains and for its workout types. A tap on a
//! row adds or removes its key in `draft`; `max` entries at most. With `ordered`, the first entry
//! is marked "Main". Done runs `on_done` and closes; Cancel only closes.

use leptos::prelude::*;
use pumpen_ui::feedback::{Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{ButtonVariant, Text, TextVariant};

/// Adds `key` to `list`, or removes it when it is there already. At `max` entries a new key is
/// not added. Returns whether the list changed.
pub(crate) fn toggle(list: &mut Vec<String>, key: &str, max: usize) -> bool {
    if let Some(at) = list.iter().position(|k| k == key) {
        list.remove(at);
        true
    } else if list.len() < max {
        list.push(key.to_string());
        true
    } else {
        false
    }
}

/// The mark of a row: its place with `ordered` ("Main", "2", "3"), else "Selected"; empty when
/// the key is not in the list.
pub(crate) fn mark(list: &[String], key: &str, ordered: bool) -> String {
    match list.iter().position(|k| k == key) {
        None => String::new(),
        Some(_) if !ordered => "Selected".to_string(),
        Some(0) => "Main".to_string(),
        Some(n) => (n + 1).to_string(),
    }
}

/// The dialog. `options` are (key, label) pairs. `extra` adds one more row at the end.
#[component]
pub fn MultiPickDialog(
    #[prop(into)] title: String,
    open: RwSignal<bool>,
    #[prop(into)] options: Signal<Vec<(String, String)>>,
    draft: RwSignal<Vec<String>>,
    max: usize,
    #[prop(optional)] ordered: bool,
    #[prop(into, optional)] hint: String,
    #[prop(optional)] extra: Option<(String, Callback<()>)>,
    on_done: Callback<()>,
) -> impl IntoView {
    let close = Callback::new(move |()| open.set(false));
    let done = Callback::new(move |()| {
        open.set(false);
        on_done.run(());
    });
    let hint = StoredValue::new(hint);
    let extra = StoredValue::new(extra);
    let title = StoredValue::new(title);
    view! {
        <Show when=move || open.get()>
            <Dialog
                title=title.get_value()
                actions=vec![
                    DialogAction::new("Cancel", ButtonVariant::Plain, close),
                    DialogAction::new("Done", ButtonVariant::Primary, done),
                ]
            >
                <Stack gap=Gap::Small>
                    <Text variant=TextVariant::Caption>{hint.get_value()}</Text>
                    <MenuGroup>
                        {move || {
                            options
                                .get()
                                .into_iter()
                                .map(|(key, label)| {
                                    let shown = key.clone();
                                    view! {
                                        <MenuRow
                                            title=label
                                            chevron=false
                                            value=Signal::derive(move || {
                                                draft.with(|list| mark(list, &shown, ordered))
                                            })
                                            on_press=Callback::new(move |()| {
                                                draft.update(|list| {
                                                    toggle(list, &key, max);
                                                })
                                            })
                                        />
                                    }
                                })
                                .collect_view()
                        }}
                        {extra
                            .get_value()
                            .map(|(label, press)| {
                                view! {
                                    <MenuRow
                                        title=label
                                        icon=IconName::Plus
                                        chevron=false
                                        on_press=press
                                    />
                                }
                            })}
                    </MenuGroup>
                </Stack>
            </Dialog>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(keys: &[&str]) -> Vec<String> {
        keys.iter().map(|k| k.to_string()).collect()
    }

    #[test]
    fn a_tap_adds_then_removes() {
        let mut l = list(&["chest"]);
        assert!(toggle(&mut l, "back", 3));
        assert_eq!(l, ["chest", "back"]);
        assert!(toggle(&mut l, "chest", 3));
        assert_eq!(l, ["back"]);
    }

    #[test]
    fn a_full_list_takes_no_new_entry_but_lets_one_go() {
        let mut l = list(&["a", "b", "c"]);
        assert!(!toggle(&mut l, "d", 3));
        assert_eq!(l, ["a", "b", "c"]);
        assert!(toggle(&mut l, "b", 3));
        assert_eq!(l, ["a", "c"]);
    }

    #[test]
    fn marks_show_the_place_or_selected() {
        let l = list(&["a", "b", "c"]);
        assert_eq!(mark(&l, "a", true), "Main");
        assert_eq!(mark(&l, "b", true), "2");
        assert_eq!(mark(&l, "c", true), "3");
        assert_eq!(mark(&l, "x", true), "");
        assert_eq!(mark(&l, "b", false), "Selected");
    }
}
