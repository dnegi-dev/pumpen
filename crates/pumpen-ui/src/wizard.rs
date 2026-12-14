//! Step view for wizards: progress dots, a title and the content of the current step.
//! Generic, no domain words (ADR 0010). Moving between steps is up to the caller.

use leptos::prelude::*;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-steps {
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-m);
}
.pu-steps-dots {
  display: flex;
  flex-direction: row;
  justify-content: center;
  gap: var(--pu-gap-s);
  margin: 0;
  padding: 0;
  list-style: none;
}
.pu-steps-dot {
  width: 0.75rem;
  height: 0.75rem;
  border-radius: 50%;
  box-shadow: inset 0 0 0 1px var(--pu-border);
  background: var(--pu-track);
  transition: opacity var(--pu-ease), background-color var(--pu-ease);
}
.pu-steps-dot-done {
  background: var(--pu-muted);
}
.pu-steps-dot-current {
  background: var(--pu-accent);
  width: 1.75rem;
  border-radius: 0.375rem;
  box-shadow: none;
}
.pu-steps-body {
  display: flex;
  flex-direction: column;
  gap: var(--pu-gap-m);
  min-width: 0;
}
"##;

/// One step of several: `count` progress dots with the dot at `index` (counted from 0) marked,
/// a `title` and the content of the current step. It does not move between steps.
#[component]
pub fn StepView(
    count: usize,
    #[prop(into)] index: Signal<usize>,
    #[prop(into)] title: Signal<String>,
    children: Children,
) -> impl IntoView {
    let dots = (0..count)
        .map(|i| {
            view! {
                <li
                    class="pu-steps-dot"
                    class:pu-steps-dot-done=move || i < index.get()
                    class:pu-steps-dot-current=move || i == index.get()
                    aria-current=move || (i == index.get()).then_some("step")
                ></li>
            }
        })
        .collect_view();
    let label = move || format!("{} / {}", (index.get() + 1).min(count), count);
    view! {
        <section class="pu-steps">
            <ol class="pu-steps-dots" role="img" aria-label=label>
                {dots}
            </ol>
            <h2 class="pu-heading">{move || title.get()}</h2>
            <div class="pu-steps-body">{children()}</div>
        </section>
    }
}
