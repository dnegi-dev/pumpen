//! Input components: text field, value field, stepper, toggle, choice, color choice and file input.
//! Generic, no domain words (ADR 0010).
//!
//! A `ValueField` steps through a list of labels with one swipe. Stepping is data entry and
//! needs no hold (see the spec's "Deviations"); the swipe rules come from `gesture::classify_swipe`.

use crate::gesture::{Direction, Point, SwipeConfig, classify_swipe};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-field {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  min-width: 0;
}
.pu-field-label {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 600;
  color: var(--pu-muted);
}
.pu-field-error {
  display: flex;
  flex-direction: row;
  align-items: flex-start;
  gap: var(--pu-gap-s);
  margin: 0;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 600;
  color: var(--pu-danger);
}
.pu-field-error::before {
  content: "!";
  flex: none;
  box-sizing: border-box;
  width: 1.25em;
  height: 1.25em;
  border-radius: 50%;
  background: var(--pu-danger);
  color: var(--pu-danger-fg);
  font-size: 0.85em;
  line-height: 1.25em;
  text-align: center;
}
.pu-field-invalid .pu-input {
  border-color: var(--pu-danger);
}
.pu-field-invalid .pu-input:focus {
  box-shadow: 0 0 0 3px var(--pu-accent-tint);
}
.pu-input {
  box-sizing: border-box;
  min-height: var(--pu-touch);
  width: 100%;
  padding: 0 var(--pu-pad);
  border: 2px solid var(--pu-outline);
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface);
  color: var(--pu-fg);
  font: inherit;
  font-size: max(16px, var(--pu-text-body));
  font-variant-numeric: tabular-nums;
}
.pu-input:focus {
  outline: none;
  border-color: var(--pu-accent);
  box-shadow: 0 0 0 4px var(--pu-accent-tint);
}
.pu-input::placeholder {
  color: var(--pu-muted);
  opacity: 0.8;
}
.pu-value-field {
  display: flex;
  flex-direction: row;
  align-items: stretch;
  gap: var(--pu-gap-s);
}
.pu-value-step {
  flex: none;
  align-self: center;
  box-sizing: border-box;
  width: 3.5rem;
  height: 3.5rem;
  padding: 0;
  border: 0;
  border-radius: 50%;
  background: var(--pu-surface-raised);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-large);
  font-weight: 700;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-user-select: none;
  user-select: none;
}
.pu-value-step:active:not(:disabled) {
  background: var(--pu-accent-tint);
}
.pu-value-step:focus-visible, .pu-toggle:focus-visible, .pu-chip:focus-visible, .pu-swatch:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: 2px;
}
.pu-value-step:disabled {
  opacity: 0.4;
  cursor: default;
}
.pu-value-zone {
  position: relative;
  flex: 1 1 auto;
  min-width: 0;
  min-height: 4rem;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface);
  box-shadow: inset 0 0 0 1px var(--pu-border);
  touch-action: none;
  -webkit-user-select: none;
  user-select: none;
}
.pu-value-text {
  font-size: var(--pu-text-large);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  text-align: center;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 0 var(--pu-gap-s);
}
.pu-field-invalid .pu-value-zone {
  box-shadow: inset 0 0 0 2px var(--pu-danger);
}
.pu-value-zone-editing {
  touch-action: auto;
}
.pu-value-zone-editing .pu-value-text {
  visibility: hidden;
}
.pu-value-edit {
  position: absolute;
  inset: 0;
  box-sizing: border-box;
  width: 100%;
  min-width: 0;
  border: 2px solid var(--pu-accent);
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface);
  color: var(--pu-fg);
  font: inherit;
  font-size: max(16px, var(--pu-text-large));
  font-weight: 700;
  font-variant-numeric: tabular-nums;
  text-align: center;
  opacity: 0;
  pointer-events: none;
}
.pu-value-zone-editing .pu-value-edit {
  opacity: 1;
  pointer-events: auto;
}
.pu-value-edit:focus {
  outline: none;
}
.pu-stepper {
  container-type: inline-size;
  display: flex;
  flex-direction: column;
  gap: var(--pu-space-1);
  min-width: 0;
}
.pu-stepper-row {
  display: flex;
  align-items: stretch;
}
.pu-stepper-button {
  flex: none;
  box-sizing: border-box;
  width: max(52px, min(3.25rem, 24cqw));
  min-height: max(64px, 4rem);
  padding: 0;
  border: 0;
  border-radius: var(--pu-radius-m);
  background: var(--pu-accent-tint);
  color: var(--pu-accent-text);
  font: inherit;
  font-size: var(--pu-text-large);
  font-weight: 700;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-touch-callout: none;
  -webkit-user-select: none;
  user-select: none;
  -webkit-tap-highlight-color: transparent;
}
.pu-stepper-button:active:not(:disabled) {
  box-shadow: inset 0 0 0 2px var(--pu-accent);
}
.pu-stepper-button:focus-visible, .pu-stepper-value:focus-visible {
  outline: 3px solid var(--pu-accent);
  outline-offset: -3px;
}
.pu-stepper-button:disabled {
  opacity: 0.4;
  cursor: default;
}
.pu-stepper-zone {
  position: relative;
  flex: 1 1 0;
  min-width: 0;
  display: flex;
}
.pu-stepper-value {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 0;
  border: 0;
  border-radius: var(--pu-radius-m);
  background: transparent;
  color: var(--pu-fg);
  font: inherit;
  cursor: pointer;
  touch-action: manipulation;
}
.pu-stepper-number {
  font-size: min(1.5rem, 14cqw);
  line-height: var(--pu-leading-large);
  font-weight: 800;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.pu-stepper-number-long {
  font-size: min(1.125rem, 11cqw);
}
.pu-stepper-unit {
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-stepper-zone.pu-value-zone-editing .pu-stepper-value {
  visibility: hidden;
}
.pu-stepper-zone .pu-value-edit {
  font-size: max(16px, min(1.5rem, 14cqw));
}
.pu-field-invalid .pu-stepper-zone {
  border-radius: var(--pu-radius-m);
  box-shadow: inset 0 0 0 2px var(--pu-danger);
}
.pu-toggle {
  display: flex;
  flex-direction: row;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: var(--pu-gap-m);
  box-sizing: border-box;
  width: 100%;
  min-height: 3.5rem;
  padding: var(--pu-gap-s) var(--pu-pad);
  border: 0;
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-body);
  text-align: left;
  cursor: pointer;
  touch-action: manipulation;
}
.pu-toggle > span:first-child {
  flex: 1 1 min-content;
}
.pu-toggle-track {
  flex: none;
  margin-left: auto;
  position: relative;
  width: 3.75rem;
  height: 2.25rem;
  border-radius: 1.125rem;
  background: var(--pu-track);
  transition: background-color var(--pu-ease);
}
.pu-toggle-knob {
  position: absolute;
  top: 0.25rem;
  left: 0.25rem;
  width: 1.75rem;
  height: 1.75rem;
  border-radius: 50%;
  background: var(--pu-knob);
  box-shadow: var(--pu-shadow-1);
  transition: transform var(--pu-ease);
}
.pu-toggle-on .pu-toggle-track {
  background: var(--pu-accent);
}
.pu-toggle-on .pu-toggle-knob {
  transform: translateX(1.5rem);
}
.pu-chips {
  display: flex;
  flex-direction: row;
  flex-wrap: wrap;
  gap: var(--pu-gap-s);
}
.pu-chip {
  box-sizing: border-box;
  min-height: var(--pu-touch);
  min-width: var(--pu-touch);
  padding: 0 var(--pu-pad);
  border: 2px solid var(--pu-outline);
  border-radius: calc(var(--pu-touch) / 2);
  background: transparent;
  color: var(--pu-fg);
  font: inherit;
  font-size: var(--pu-text-body);
  cursor: pointer;
  touch-action: manipulation;
}
.pu-chip-selected {
  border-color: var(--pu-accent);
  background: var(--pu-accent);
  color: var(--pu-accent-fg);
  font-weight: 700;
}
.pu-chip-selected::before {
  content: "\2713\00a0";
}
.pu-swatch {
  box-sizing: border-box;
  width: var(--pu-touch);
  height: var(--pu-touch);
  padding: 0;
  border: 3px solid transparent;
  border-radius: 50%;
  cursor: pointer;
  touch-action: manipulation;
}
.pu-swatch {
  box-shadow: inset 0 0 0 1px var(--pu-outline);
}
.pu-swatch-selected {
  border-color: var(--pu-fg);
  box-shadow: 0 0 0 2px var(--pu-bg) inset, 0 0 0 3px var(--pu-accent);
}
.pu-file {
  position: relative;
  max-width: 100%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}
.pu-file-input {
  position: absolute;
  width: 1px;
  height: 1px;
  opacity: 0;
  overflow: hidden;
  pointer-events: none;
}
.pu-file-label {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  max-width: 100%;
  padding-top: var(--pu-gap-s);
  padding-bottom: var(--pu-gap-s);
  text-align: center;
  overflow-wrap: normal;
  word-break: normal;
  text-wrap: balance;
}
"##;

/// A single-line text input with a label. Its font is at least 16 px so iOS does not zoom
/// the page on focus. `inputmode` and `enterkeyhint` are passed to the browser as given.
/// A non-empty `error` is shown under the field with a mark, not only as a color.
#[component]
pub fn TextField(
    #[prop(into)] label: String,
    #[prop(into)] value: Signal<String>,
    on_input: Callback<String>,
    #[prop(into, optional)] placeholder: String,
    #[prop(into, default = "text".to_string())] inputmode: String,
    #[prop(into, default = "done".to_string())] enterkeyhint: String,
    #[prop(into, optional)] error: Signal<String>,
) -> impl IntoView {
    view! {
        <label class="pu-field" class:pu-field-invalid=move || !error.with(String::is_empty)>
            <span class="pu-field-label">{label}</span>
            <input
                class="pu-input"
                type="text"
                placeholder=placeholder
                inputmode=inputmode
                enterkeyhint=enterkeyhint
                prop:value=move || value.get()
                aria-invalid=move || (!error.with(String::is_empty)).then_some("true")
                on:input=move |ev| on_input.run(event_target_value(&ev))
            />
            <Show when=move || !error.with(String::is_empty)>
                <p class="pu-field-error" role="alert">{move || error.get()}</p>
            </Show>
        </label>
    }
}

/// Scrolls the first field that shows an error into view, once the error is on the page.
pub fn reveal_invalid() {
    set_timeout(
        || {
            let field = document().query_selector(".pu-field-invalid");
            if let Some(field) = field.ok().flatten() {
                field.scroll_into_view();
            }
        },
        std::time::Duration::ZERO,
    );
}

/// The index after one step, or `None` when the value stays (at an end, or the list is empty).
/// From a value that is not in the list (`None`), either direction goes to the nearest end:
/// up to the first entry, down to the last.
fn step_index(current: Option<usize>, len: usize, up: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    match (current, up) {
        (None, true) => Some(0),
        (None, false) => Some(len - 1),
        (Some(i), true) if i + 1 < len => Some(i + 1),
        (Some(i), false) if i > 0 => Some(i - 1),
        _ => None,
    }
}

/// How far a pointer may move and still count as a tap, in CSS px.
const TAP_SLOP_PX: f64 = 10.0;

fn viewport_width() -> f64 {
    window()
        .inner_width()
        .ok()
        .and_then(|w| w.as_f64())
        .unwrap_or(f64::MAX)
}

/// Steps through a list of labels. Swipe up (or press +) for the next entry, swipe down
/// (or press -) for the previous one; at the ends the value stays. Swipes that start within
/// 48 CSS px of the left or right screen edge are ignored. No hold is needed.
///
/// `selected` is `None` for a value that is not in the list, e.g. one typed by the user; then
/// `custom_label` is shown. With `on_edit`, a tap on the value opens a text input, and
/// submitting it calls `on_edit` with the text. An optional `label` is shown above the field,
/// and a non-empty `error` under it.
#[component]
pub fn ValueField(
    #[prop(into)] labels: Signal<Vec<String>>,
    #[prop(into)] selected: Signal<Option<usize>>,
    on_change: Callback<usize>,
    #[prop(optional)] on_edit: Option<Callback<String>>,
    #[prop(into, optional)] custom_label: Signal<String>,
    #[prop(into, default = "text".to_string())] inputmode: String,
    #[prop(into, default = "Less".to_string())] decrease_label: String,
    #[prop(into, default = "More".to_string())] increase_label: String,
    #[prop(into, optional)] label: Option<String>,
    #[prop(into, optional)] error: Signal<String>,
) -> impl IntoView {
    let start: RwSignal<Option<Point>> = RwSignal::new(None);
    let editing = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let before = StoredValue::new(String::new());
    let (blur, keys) = typed_field_handlers(editing, draft, before, input_ref, on_edit);

    let shown = move || match selected.get() {
        Some(i) => labels.get().get(i).cloned().unwrap_or_default(),
        None => custom_label.get(),
    };
    let step = move |up: bool| {
        if let Some(i) = step_index(
            selected.get_untracked(),
            labels.with_untracked(Vec::len),
            up,
        ) {
            on_change.run(i);
        }
    };
    let at_start = move || selected.get() == Some(0);
    let at_end = move || {
        selected
            .get()
            .is_some_and(|i| i + 1 >= labels.with(Vec::len))
    };

    let begin_edit = move || {
        let text = shown();
        draft.set(text.clone());
        before.set_value(text.clone());
        editing.set(true);
        if let Some(input) = input_ref.get_untracked() {
            input.set_value(&text);
            // Focus inside the tap handler, or iOS does not open the keyboard.
            let _ = input.focus();
            input.select();
        }
    };

    let on_down = move |ev: web_sys::PointerEvent| {
        if editing.get_untracked() {
            return;
        }
        start.set(Some(Point {
            x: ev.client_x() as f64,
            y: ev.client_y() as f64,
        }));
        if let Some(target) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = target.set_pointer_capture(ev.pointer_id());
        }
    };
    let on_up = move |ev: web_sys::PointerEvent| {
        let Some(from) = start.get_untracked() else {
            return;
        };
        start.set(None);
        let to = Point {
            x: ev.client_x() as f64,
            y: ev.client_y() as f64,
        };
        let swipe = classify_swipe(
            from,
            to,
            viewport_width(),
            &[Direction::Up, Direction::Down],
            SwipeConfig::default(),
        );
        match swipe {
            Some(Direction::Up) => step(true),
            Some(Direction::Down) => step(false),
            _ => {
                let moved = (to.x - from.x).hypot(to.y - from.y);
                if moved <= TAP_SLOP_PX && on_edit.is_some() {
                    begin_edit();
                }
            }
        }
    };

    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        editing.set(false);
        if let (Some(cb), Some(input)) = (on_edit, input_ref.get_untracked()) {
            let text = input.value();
            let _ = input.blur();
            cb.run(text);
        }
    };

    let label_view = label.map(|text| view! { <span class="pu-field-label">{text}</span> });
    view! {
        <div class="pu-field" class:pu-field-invalid=move || !error.with(String::is_empty)>
        {label_view}
        <div class="pu-value-field">
            <button
                type="button"
                class="pu-value-step"
                aria-label=decrease_label
                disabled=at_start
                on:click=move |_| step(false)
            >
                "\u{2212}"
            </button>
            <div
                class="pu-value-zone"
                class:pu-value-zone-editing=move || editing.get()
                on:pointerdown=on_down
                on:pointerup=on_up
                on:pointercancel=move |_| start.set(None)
            >
                <span class="pu-value-text">{shown}</span>
                <form on:submit=submit>
                    <input
                        node_ref=input_ref
                        class="pu-value-edit"
                        type="text"
                        inputmode=inputmode
                        enterkeyhint="done"
                        prop:value=move || draft.get()
                        on:input=move |ev| draft.set(event_target_value(&ev))
                        on:blur=blur
                        on:keydown=keys
                    />
                </form>
            </div>
            <button
                type="button"
                class="pu-value-step"
                aria-label=increase_label
                disabled=at_end
                on:click=move |_| step(true)
            >
                "+"
            </button>
        </div>
        <Show when=move || !error.with(String::is_empty)>
            <p class="pu-field-error" role="alert">{move || error.get()}</p>
        </Show>
        </div>
    }
}

/// What leaving a typed field commits: the new text, or nothing when it is empty or was not
/// changed.
fn typed_on_blur(before: &str, text: &str) -> Option<String> {
    let typed = text.trim();
    (!typed.is_empty() && typed != before.trim()).then(|| typed.to_string())
}

/// Blur and Escape of a typed field. Phones without an Enter key only blur, so leaving the field
/// commits; Enter has ended the editing before, so nothing is committed twice. Escape discards.
fn typed_field_handlers(
    editing: RwSignal<bool>,
    draft: RwSignal<String>,
    before: StoredValue<String>,
    input: NodeRef<leptos::html::Input>,
    on_edit: Option<Callback<String>>,
) -> (
    impl Fn(web_sys::FocusEvent),
    impl Fn(web_sys::KeyboardEvent),
) {
    let blur = move |_| {
        if editing.try_get_untracked() != Some(true) {
            return;
        }
        editing.set(false);
        let text = draft.get_untracked();
        if let (Some(cb), Some(text)) = (on_edit, typed_on_blur(&before.get_value(), &text)) {
            cb.run(text);
        }
    };
    let keys = move |ev: web_sys::KeyboardEvent| {
        if ev.key() == "Escape" {
            ev.prevent_default();
            ev.stop_propagation();
            editing.set(false);
            if let Some(input) = input.get_untracked() {
                let _ = input.blur();
            }
        }
    };
    (blur, keys)
}

/// How long a button is held before it repeats, and the time between two repeats.
const HOLD_DELAY_MS: u64 = 400;
const REPEAT_MS: u64 = 90;

/// The wait before the next repeat, after `repeats` repeats of the same hold.
fn hold_delay(repeats: u32) -> u64 {
    if repeats == 0 {
        HOLD_DELAY_MS
    } else {
        REPEAT_MS
    }
}

/// Runs `step` after `hold_delay`, again and again, while `ticket` still holds `mine` and `step`
/// says that it moved.
fn repeat_later(
    ticket: StoredValue<u64>,
    mine: u64,
    repeats: u32,
    repeated: StoredValue<bool>,
    step: impl Fn() -> bool + Copy + 'static,
) {
    set_timeout(
        move || {
            if ticket.try_get_value() == Some(mine) && step() {
                repeated.try_set_value(true);
                repeat_later(ticket, mine, repeats + 1, repeated, step);
            }
        },
        std::time::Duration::from_millis(hold_delay(repeats)),
    );
}

/// Whether the pointer of `ev` is still over the element that listens.
fn is_over_target(ev: &web_sys::PointerEvent) -> bool {
    let Some(target) = ev
        .current_target()
        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
    else {
        return false;
    };
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.element_from_point(ev.client_x() as f32, ev.client_y() as f32))
        .is_some_and(|hit| target.contains(Some(&hit)))
}

/// One of the two buttons of a `Stepper`. A tap steps once. Held, it repeats until the release,
/// until the pointer leaves it or until `step` cannot move any more.
fn step_button(
    text: &'static str,
    label: String,
    disabled: impl Fn() -> bool + Send + Sync + 'static,
    step: impl Fn() -> bool + Copy + 'static,
) -> impl IntoView {
    let ticket = StoredValue::new(0_u64);
    let repeated = StoredValue::new(false);
    let stop = move || {
        ticket.try_update_value(|t| *t += 1);
    };
    on_cleanup(stop);
    view! {
        <button
            type="button"
            class="pu-stepper-button"
            aria-label=label
            disabled=disabled
            on:pointerdown=move |ev: web_sys::PointerEvent| {
                stop();
                repeated.set_value(false);
                if ev.button() == 0 {
                    repeat_later(ticket, ticket.get_value(), 0, repeated, step);
                }
            }
            on:pointermove=move |ev| {
                if !is_over_target(&ev) {
                    stop();
                }
            }
            on:pointerup=move |_| stop()
            on:pointercancel=move |_| stop()
            on:pointerleave=move |_| stop()
            on:contextmenu=move |ev| ev.prevent_default()
            on:click=move |ev: web_sys::MouseEvent| {
                // The click that ends a hold has already been counted; `detail` 0 is the keyboard.
                if ev.detail() == 0 || !repeated.get_value() {
                    step();
                }
            }
        >
            {text}
        </button>
    }
}

/// Whether a number needs the smaller digits to fit between the buttons.
fn is_long(text: &str) -> bool {
    text.chars().count() > 5
}

/// Minus, a large number with its `unit` below, and plus. It steps through a list of labels like
/// a `ValueField`: `selected` is `None` for a typed value, then `custom_label` is shown; with
/// `on_edit` a tap on the number opens it for typing; a non-empty `error` is shown under it.
/// Holding a button repeats the step.
#[component]
pub fn Stepper(
    #[prop(into)] labels: Signal<Vec<String>>,
    #[prop(into)] selected: Signal<Option<usize>>,
    on_change: Callback<usize>,
    #[prop(into, optional)] unit: Signal<String>,
    #[prop(optional)] on_edit: Option<Callback<String>>,
    #[prop(into, optional)] custom_label: Signal<String>,
    #[prop(into, default = "text".to_string())] inputmode: String,
    #[prop(into, default = "Less".to_string())] decrease_label: String,
    #[prop(into, default = "More".to_string())] increase_label: String,
    #[prop(into, optional)] error: Signal<String>,
) -> impl IntoView {
    let editing = RwSignal::new(false);
    let draft = RwSignal::new(String::new());
    let input_ref = NodeRef::<leptos::html::Input>::new();
    let before = StoredValue::new(String::new());
    let (blur, keys) = typed_field_handlers(editing, draft, before, input_ref, on_edit);
    let shown = move || match selected.get() {
        Some(i) => labels.get().get(i).cloned().unwrap_or_default(),
        None => custom_label.get(),
    };
    let step = move |up: bool| -> bool {
        let next = selected
            .try_get_untracked()
            .zip(labels.try_with_untracked(Vec::len))
            .and_then(|(current, len)| step_index(current, len, up));
        if let Some(i) = next {
            on_change.run(i);
        }
        next.is_some()
    };
    let at_start = move || selected.get() == Some(0) || labels.with(Vec::is_empty);
    let at_end = move || {
        let len = labels.with(Vec::len);
        len == 0 || selected.get().is_some_and(|i| i + 1 >= len)
    };
    let begin_edit = move |_| {
        if on_edit.is_none() {
            return;
        }
        let text = match selected.get_untracked() {
            Some(i) => labels.with_untracked(|l| l.get(i).cloned().unwrap_or_default()),
            None => custom_label.get_untracked(),
        };
        draft.set(text.clone());
        before.set_value(text.clone());
        editing.set(true);
        if let Some(input) = input_ref.get_untracked() {
            input.set_value(&text);
            // Focus inside the tap handler, or iOS does not open the keyboard.
            let _ = input.focus();
            input.select();
        }
    };
    let submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        editing.set(false);
        if let (Some(cb), Some(input)) = (on_edit, input_ref.get_untracked()) {
            let text = input.value();
            let _ = input.blur();
            cb.run(text);
        }
    };
    view! {
        <div class="pu-stepper" class:pu-field-invalid=move || !error.with(String::is_empty)>
            <div class="pu-stepper-row">
                {step_button("\u{2212}", decrease_label, at_start, move || step(false))}
                <div class="pu-stepper-zone" class:pu-value-zone-editing=move || editing.get()>
                    <button type="button" class="pu-stepper-value" on:click=begin_edit>
                        <span
                            class="pu-stepper-number"
                            class:pu-stepper-number-long=move || is_long(&shown())
                        >
                            {shown}
                        </span>
                        <span class="pu-stepper-unit">{move || unit.get()}</span>
                    </button>
                    <form on:submit=submit>
                        <input
                            node_ref=input_ref
                            class="pu-value-edit"
                            type="text"
                            tabindex="-1"
                            aria-label=move || unit.get()
                            inputmode=inputmode
                            enterkeyhint="done"
                            prop:value=move || draft.get()
                            on:input=move |ev| draft.set(event_target_value(&ev))
                            on:blur=blur
                        on:keydown=keys
                        />
                    </form>
                </div>
                {step_button("+", increase_label, at_end, move || step(true))}
            </div>
            <Show when=move || !error.with(String::is_empty)>
                <p class="pu-field-error" role="alert">{move || error.get()}</p>
            </Show>
        </div>
    }
}

/// A switch with a label.
#[component]
pub fn Toggle(
    #[prop(into)] label: String,
    #[prop(into)] checked: Signal<bool>,
    on_change: Callback<bool>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            role="switch"
            class="pu-toggle"
            class:pu-toggle-on=move || checked.get()
            aria-checked=move || checked.get().to_string()
            on:click=move |_| on_change.run(!checked.get_untracked())
        >
            <span>{label}</span>
            <span class="pu-toggle-track">
                <span class="pu-toggle-knob"></span>
            </span>
        </button>
    }
}

/// Labeled options as chips; one can be selected. `selected` is the index, `None` for none.
#[component]
pub fn Choice(
    #[prop(into)] options: Signal<Vec<String>>,
    #[prop(into)] selected: Signal<Option<usize>>,
    on_select: Callback<usize>,
) -> impl IntoView {
    view! {
        <div class="pu-chips" role="radiogroup">
            <For
                each=move || options.get().into_iter().enumerate()
                key=|(i, label)| (*i, label.clone())
                children=move |(i, label)| {
                    view! {
                        <button
                            type="button"
                            role="radio"
                            class="pu-chip"
                            class:pu-chip-selected=move || selected.get() == Some(i)
                            aria-checked=move || (selected.get() == Some(i)).to_string()
                            on:click=move |_| on_select.run(i)
                        >
                            {label}
                        </button>
                    }
                }
            />
        </div>
    }
}

/// Color swatches given as `#rrggbb`; one can be selected. `selected` holds the chosen color.
#[component]
pub fn ColorChoice(
    #[prop(into)] colors: Signal<Vec<String>>,
    #[prop(into)] selected: Signal<String>,
    on_select: Callback<String>,
) -> impl IntoView {
    view! {
        <div class="pu-chips" role="radiogroup">
            <For
                each=move || colors.get()
                key=|color| color.clone()
                children=move |color| {
                    let picked = color.clone();
                    let compare = color.clone();
                    let is_selected = move || selected.get().eq_ignore_ascii_case(&compare);
                    view! {
                        <button
                            type="button"
                            role="radio"
                            class="pu-swatch"
                            class:pu-swatch-selected=is_selected.clone()
                            aria-label=color.clone()
                            aria-checked=move || is_selected().to_string()
                            style:background-color=color
                            on:click=move |_| on_select.run(picked.clone())
                        ></button>
                    }
                }
            />
        </div>
    }
}

/// A button that opens the file picker. `accept` is a file type filter such as `image/*`;
/// `capture` (for example `user` or `environment`) asks phones to open the camera.
/// `on_file` gets the chosen file.
#[component]
pub fn FileInput(
    #[prop(into)] label: String,
    on_file: Callback<web_sys::File>,
    #[prop(into, optional)] accept: Option<String>,
    #[prop(into, optional)] capture: Option<String>,
) -> impl IntoView {
    let on_change = move |ev: web_sys::Event| {
        let Some(input) = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok())
        else {
            return;
        };
        if let Some(file) = input.files().and_then(|files| files.get(0)) {
            on_file.run(file);
        }
        // Clear it so choosing the same file again fires another change.
        input.set_value("");
    };
    view! {
        <label class="pu-button pu-button-primary pu-file-label">
            {label}
            <input
                class="pu-file-input"
                type="file"
                accept=accept
                capture=capture
                on:change=on_change
            />
        </label>
    }
}

#[cfg(test)]
mod tests {
    use super::{CSS, hold_delay, is_long, step_index};

    #[test]
    fn steps_by_one() {
        assert_eq!(step_index(Some(2), 5, true), Some(3));
        assert_eq!(step_index(Some(2), 5, false), Some(1));
    }

    #[test]
    fn stays_at_the_ends() {
        assert_eq!(step_index(Some(0), 5, false), None);
        assert_eq!(step_index(Some(4), 5, true), None);
        assert_eq!(step_index(Some(0), 5, true), Some(1));
        assert_eq!(step_index(Some(4), 5, false), Some(3));
    }

    #[test]
    fn a_typed_value_goes_to_the_nearest_end() {
        assert_eq!(step_index(None, 5, true), Some(0));
        assert_eq!(step_index(None, 5, false), Some(4));
    }

    #[test]
    fn an_empty_list_never_steps() {
        assert_eq!(step_index(None, 0, true), None);
        assert_eq!(step_index(Some(0), 0, false), None);
    }

    #[test]
    fn file_label_is_centred_and_never_wider_than_the_page() {
        let rule = CSS
            .split(".pu-file-label {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(rule.contains("text-align: center"));
        assert!(rule.contains("max-width: 100%"));
    }

    /// The repeats of a hold of `ms` milliseconds, on a list of `len` entries from `from`.
    fn held(ms: u64, from: usize, len: usize) -> usize {
        let (mut at, mut time, mut repeats) = (from, 0, 0);
        loop {
            time += hold_delay(repeats);
            match step_index(Some(at), len, true) {
                Some(next) if time < ms => at = next,
                _ => return at - from,
            }
            repeats += 1;
        }
    }

    #[test]
    fn a_hold_repeats_after_400_ms_then_every_90_ms() {
        assert_eq!(held(399, 0, 100), 0);
        assert_eq!(held(401, 0, 100), 1);
        assert_eq!(held(491, 0, 100), 2);
        assert_eq!(held(2000, 0, 100), 18);
        assert_eq!(held(2000, 0, 6), 5);
    }

    #[test]
    fn only_numbers_of_more_than_five_characters_get_small_digits() {
        assert!(!is_long("102.5"));
        assert!(is_long("107.25"));
        assert!(CSS.contains(".pu-stepper-number-long"));
    }
}
