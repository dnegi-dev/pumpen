//! Screens `week_templates` and `week_template`. Task #163.
//!
//! The list of week plan templates, and the preview of one: its days with their workout types.
//! Next "Create plans" asks in a `Dialog`, then makes one empty plan per day and goes back to the
//! Plans screen (ADR 0012).

use leptos::prelude::*;
use pumpen_core::plan::Plan;
use pumpen_core::ports::Repository;
use pumpen_core::week_template::{self, WeekTemplate, summary};
use pumpen_core::workout_type::type_name;
use pumpen_ui::bottom_bar::BarAction;
use pumpen_ui::feedback::{Banner, Dialog, DialogAction};
use pumpen_ui::icon::IconName;
use pumpen_ui::layout::{Gap, Page, Stack};
use pumpen_ui::menu::{MenuGroup, MenuRow};
use pumpen_ui::text::{ButtonVariant, PageTitle, Text, TextVariant};

use crate::nav::{Nav, Screen, back_by, history_back, navigate, show_toast, use_bar};
use crate::state::AppState;

/// The question of the dialog before the plans are created.
fn confirm_text(template: &WeekTemplate) -> String {
    format!(
        "{} will be created, one for each day, each with its workout type and no exercises yet. Open a plan from the list to add them.",
        plans_phrase(template.days.len())
    )
}

/// "1 plan" or "4 plans".
fn plans_phrase(count: usize) -> String {
    if count == 1 {
        "1 plan".to_string()
    } else {
        format!("{count} plans")
    }
}

/// The list of templates; a row opens the preview.
#[allow(non_snake_case)]
pub fn List() -> impl IntoView {
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(|| None),
    );
    // One group per template: the name is the row, the summary is the footer under it, so the
    // summary is never cut off on a narrow phone.
    let groups = week_template::TEMPLATES
        .iter()
        .map(|template| {
            let key = template.key;
            view! {
                <MenuGroup footer=summary(template)>
                    <MenuRow
                        title=template.name
                        icon=IconName::Dumbbell
                        on_press=Callback::new(move |()| navigate(Screen::WeekTemplate(key)))
                    />
                </MenuGroup>
            }
        })
        .collect_view();
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title="Week plan templates" overline="Plans" />
                <Text variant=TextVariant::Caption>
                    "Pick a template to create one empty plan for each training day."
                </Text>
                {groups}
            </Stack>
        </Page>
    }
}

/// The preview of one template, chosen by the current screen.
#[allow(non_snake_case)]
pub fn Preview() -> impl IntoView {
    let state = expect_context::<AppState>();
    let template = use_context::<Nav>()
        .and_then(|nav| match nav.screen().get_untracked() {
            Screen::WeekTemplate(key) => week_template::find(key),
            _ => None,
        })
        .unwrap_or(&week_template::TEMPLATES[0]);
    let asking = RwSignal::new(false);
    let creating = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    use_bar(
        Signal::derive(|| Some(history_back())),
        Signal::derive(move || {
            Some(
                BarAction::new("Create plans", Callback::new(move |()| asking.set(true)))
                    .enabled(Signal::derive(move || !creating.get())),
            )
        }),
    );
    let create = Callback::new(move |()| {
        asking.set(false);
        if creating.get_untracked() {
            return;
        }
        creating.set(true);
        error.set(None);
        let state = state.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let result: Result<(), String> = async {
                let repo = state.repository::<Plan>();
                let existing = repo.list().await.map_err(|e| e.to_string())?;
                let plans = week_template::apply(template, &existing, &state.ids, &state.clock);
                for plan in &plans {
                    repo.put(plan).await.map_err(|e| e.to_string())?;
                }
                Ok(())
            }
            .await;
            match result {
                Ok(()) => {
                    show_toast("Saved");
                    // Past the list of templates, to the Plans screen.
                    back_by(2);
                }
                Err(e) => error.set(Some(format!("The plans could not be created: {e}"))),
            }
            creating.set(false);
        });
    });
    let days = template
        .days
        .iter()
        .map(|day| {
            view! {
                <MenuRow
                    title=day.label
                    value=Signal::stored(type_name(day.type_key, &[]).unwrap_or_default().to_string())
                    chevron=false
                    on_press=Callback::new(|()| {})
                />
            }
        })
        .collect_view();
    view! {
        <Page scroll=true>
            <Stack gap=Gap::Large>
                <PageTitle title=template.name overline="Week plan template" />
                {move || error.get().map(|message| view! { <Banner message=message /> })}
                <Text>{template.description}</Text>
                <MenuGroup
                    header=format!("{} and their workout types", week_template::day_count(template.days.len()))
                    footer="Tap Create plans in the bar to make them."
                >
                    {days}
                </MenuGroup>
            </Stack>
            <Show when=move || asking.get()>
                <Dialog
                    title="Create plans?"
                    actions=vec![
                        DialogAction::new(
                            "Cancel",
                            ButtonVariant::Plain,
                            Callback::new(move |()| asking.set(false)),
                        ),
                        DialogAction::new("Create", ButtonVariant::Primary, create),
                    ]
                >
                    <Text>{confirm_text(template)}</Text>
                </Dialog>
            </Show>
        </Page>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_question_names_how_many_plans_are_created() {
        let upper_lower = week_template::find("upper_lower").unwrap();
        assert!(confirm_text(upper_lower).starts_with("4 plans will be created"));
        assert_eq!(plans_phrase(1), "1 plan");
    }
}
