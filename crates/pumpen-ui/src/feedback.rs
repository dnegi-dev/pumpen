//! Banner and dialog components. Generic, no domain words (ADR 0010).
//!
//! A `Banner` and a `Dialog` stay until the user acts on them. A `Toast` is the exception: it
//! fades by itself after a short time.

use crate::bottom_bar::BarAction;
use crate::icon::{Icon, IconName, IconSize};
use crate::layout::{Gap, Stack};
use crate::text::{Button, ButtonVariant, Heading, Text};
use leptos::prelude::*;
use std::time::Duration;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-banner {
  box-sizing: border-box;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--pu-gap-s) var(--pu-gap-m);
  padding: var(--pu-gap-s) var(--pu-pad);
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface-raised);
  box-shadow: inset 4px 0 0 var(--pu-accent), inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
}
.pu-banner-quiet {
  background: transparent;
  box-shadow: inset 0 0 0 1px var(--pu-border);
  color: var(--pu-muted);
  font-size: var(--pu-text-caption);
}
.pu-banner-quiet .pu-text {
  font-size: var(--pu-text-caption);
}
.pu-banner-message {
  flex: 1 1 12rem;
  min-width: 0;
}
.pu-dialog-layer {
  position: fixed;
  inset: 0;
  z-index: 1000;
  display: flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  padding: var(--pu-pad);
  background: var(--pu-scrim);
  touch-action: none;
  overscroll-behavior: contain;
}
.pu-dialog {
  box-sizing: border-box;
  width: 100%;
  max-width: 28rem;
  max-height: 100%;
  overflow-y: auto;
  padding: var(--pu-gap-l) var(--pu-pad);
  border-radius: var(--pu-radius-l);
  background: var(--pu-surface-raised);
  color: var(--pu-fg);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-2);
}
.pu-dialog-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: flex-end;
  gap: var(--pu-gap-s);
}
.pu-dialog-actions > .pu-button {
  flex: 1 1 auto;
}
.pu-toast {
  position: fixed;
  left: 50%;
  bottom: calc(var(--pu-bottom-reserve, 0px) + var(--pu-gap-m));
  z-index: 700;
  box-sizing: border-box;
  width: max-content;
  max-width: min(28rem, calc(100% - 2 * var(--pu-pad)));
  padding: var(--pu-gap-s) var(--pu-pad);
  border-radius: var(--pu-radius-m);
  background: var(--pu-fg);
  color: var(--pu-bg);
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  font-weight: 600;
  text-align: center;
  opacity: 0;
  visibility: hidden;
  transform: translateX(-50%);
  pointer-events: none;
  box-shadow: var(--pu-shadow-2);
}
.pu-toast-shown {
  opacity: 1;
  visibility: visible;
}
.pu-toast-with-action {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: center;
  gap: var(--pu-space-1) var(--pu-gap-m);
}
.pu-toast-reward {
  background: var(--pu-reward-tint);
  color: var(--pu-reward);
  box-shadow: inset 0 0 0 2px var(--pu-reward), var(--pu-shadow-2);
}
.pu-toast-action {
  min-height: var(--pu-touch);
  min-width: var(--pu-touch);
  padding: 0 var(--pu-space-3);
  border: 0;
  border-radius: var(--pu-radius-s);
  background: transparent;
  color: inherit;
  font: inherit;
  font-weight: 700;
  text-decoration: underline;
  cursor: pointer;
  touch-action: manipulation;
  -webkit-tap-highlight-color: transparent;
}
.pu-toast-shown .pu-toast-action {
  pointer-events: auto;
}
.pu-toast-action:focus-visible {
  outline: 3px solid currentColor;
  outline-offset: -3px;
}
@media (prefers-reduced-motion: no-preference) {
  .pu-toast {
    transform: translate(-50%, 8px);
    transition: opacity 200ms ease-out, transform 200ms ease-out, visibility 0s linear 200ms;
  }
  .pu-toast-shown {
    transform: translateX(-50%);
    transition-delay: 0s;
  }
}
.pu-ring {
  position: relative;
  width: min(9rem, 60vw);
  aspect-ratio: 1;
  margin: 0 auto;
  container-type: inline-size;
  color: var(--pu-fg);
}
.pu-ring-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
}
.pu-ring-track {
  fill: none;
  stroke: var(--pu-border);
  stroke-width: 9;
}
.pu-ring-arc {
  fill: none;
  stroke: var(--pu-accent);
  stroke-width: 9;
  stroke-linecap: butt;
  transition: stroke-dasharray 300ms linear;
}
.pu-ring-text {
  position: absolute;
  inset: 0;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 16%;
  text-align: center;
  overflow-wrap: break-word;
}
.pu-ring-value {
  font-size: min(var(--pu-text-large), 20cqw);
  line-height: var(--pu-leading-large);
  font-weight: 700;
  font-variant-numeric: tabular-nums;
}
.pu-ring-caption {
  font-size: min(var(--pu-text-caption), 11cqw);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
}
.pu-goal-arc {
  fill: none;
  stroke: var(--pu-success);
  stroke-width: 9;
  stroke-linecap: round;
}
.pu-goal-arc-empty {
  stroke: none;
}
.pu-goal-mark {
  color: var(--pu-success);
}
.pu-goal-mark .pu-icon {
  width: 36cqw;
  height: 36cqw;
  stroke-width: 3;
}
@media (prefers-reduced-motion: no-preference) {
  @keyframes pu-celebrate-in {
    from { opacity: 0; transform: scale(0.9); }
    to { opacity: 1; transform: none; }
  }
  .pu-celebrate-appear {
    animation: pu-celebrate-in 400ms ease-out backwards;
  }
  .pu-goal-arc {
    animation: pu-goal-grow 700ms ease-out backwards;
  }
  @keyframes pu-goal-grow {
    from { stroke-dasharray: 0 283; }
  }
}
.pu-timebar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: var(--pu-space-2);
}
.pu-timebar-time {
  flex: 1 1 8rem;
  display: flex;
  align-items: center;
  gap: var(--pu-space-3);
  min-width: 0;
}
.pu-timebar-value {
  flex: none;
  min-width: 2.6em;
  font-size: var(--pu-text-large);
  line-height: var(--pu-leading-large);
  font-weight: 800;
  font-variant-numeric: tabular-nums;
}
.pu-timebar-track {
  flex: 1 1 0;
  min-width: 2rem;
  height: 0.625rem;
  overflow: hidden;
  border-radius: 0.3125rem;
  background: var(--pu-border);
}
.pu-timebar-fill {
  height: 100%;
  background: var(--pu-success);
  transition: width 300ms linear;
}
.pu-timebar-done .pu-timebar-value {
  color: var(--pu-success);
}
.pu-timebar-actions {
  display: flex;
  gap: var(--pu-space-2);
  margin-left: auto;
}
.pu-timebar-actions > .pu-button {
  padding: 0 var(--pu-space-3);
  font-size: var(--pu-text-caption);
  white-space: nowrap;
  font-variant-numeric: tabular-nums;
}
.pu-segments-wrap {
  container-type: inline-size;
  width: 100%;
  padding-top: 0.25rem;
}
.pu-segments {
  display: flex;
  gap: 0.25rem;
  width: 100%;
}
.pu-segment {
  box-sizing: border-box;
  flex: 1 1 0;
  min-width: 0;
  height: 1.5rem;
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
  border-radius: 0.375rem;
  border: 1px solid var(--pu-muted);
  font-size: min(0.875rem, 4.5cqw);
  font-weight: 700;
  line-height: 1;
  color: var(--pu-fg);
}
.pu-segment-done {
  background: var(--pu-accent);
  border-color: var(--pu-accent);
  color: var(--pu-accent-fg);
}
.pu-segment-current {
  border: 3px solid var(--pu-accent);
  transform: translateY(-0.25rem);
}
.pu-segment-skipped {
  border-style: dashed;
  color: var(--pu-muted);
}
.pu-celebrate {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: var(--pu-space-1);
  min-width: 0;
  text-align: center;
}
.pu-celebrate > .pu-icon {
  width: 4rem;
  height: 4rem;
  color: var(--pu-success);
}
.pu-celebrate-title {
  margin: 0;
  overflow-wrap: anywhere;
  text-wrap: balance;
  font-size: var(--pu-text-large);
  line-height: var(--pu-leading-large);
}
.pu-celebrate-caption {
  margin: 0;
  color: var(--pu-muted);
}
"##;

/// A message with an optional action button. Its `on_action` runs when the action is tapped.
#[component]
pub fn Banner(
    #[prop(into)] message: String,
    #[prop(optional, into)] action_label: Option<String>,
    #[prop(optional)] on_action: Option<Callback<()>>,
    /// An outlined hint without the accent bar, for things that can wait.
    #[prop(optional)]
    quiet: bool,
) -> impl IntoView {
    let press = on_action.unwrap_or_else(|| Callback::new(|()| {}));
    let action_view = action_label.map(|label| {
        view! {
            <Button label=label variant=ButtonVariant::Plain on_press=press />
        }
    });
    view! {
        <div class="pu-banner" class:pu-banner-quiet=quiet role="status">
            <div class="pu-banner-message">
                <Text>{message}</Text>
            </div>
            {action_view}
        </div>
    }
}

/// One button of a `Dialog`.
#[derive(Clone)]
pub struct DialogAction {
    pub label: String,
    pub variant: ButtonVariant,
    pub on_press: Callback<()>,
    /// While `true` the button cannot be tapped.
    pub disabled: Signal<bool>,
}

impl DialogAction {
    /// An action with a label, an emphasis and a tap handler.
    pub fn new(label: impl Into<String>, variant: ButtonVariant, on_press: Callback<()>) -> Self {
        Self {
            label: label.into(),
            variant,
            on_press,
            disabled: Signal::default(),
        }
    }

    /// Disables the button while `disabled` is `true`.
    pub fn disabled(mut self, disabled: impl Into<Signal<bool>>) -> Self {
        self.disabled = disabled.into();
        self
    }
}

/// A dialog that covers the page behind it: taps and scrolling do not reach the page.
/// Render it only while it is open, for example inside a `Show`.
#[component]
pub fn Dialog(
    #[prop(into)] title: String,
    #[prop(optional)] actions: Vec<DialogAction>,
    children: Children,
) -> impl IntoView {
    let buttons = actions
        .into_iter()
        .map(|action| {
            view! {
                <Button
                    label=action.label
                    variant=action.variant
                    on_press=action.on_press
                    disabled=action.disabled
                />
            }
        })
        .collect_view();
    let label = title.clone();
    view! {
        <div class="pu-dialog-layer">
            <div class="pu-dialog" role="dialog" aria-modal="true" aria-label=label>
                <Stack gap=Gap::Medium>
                    <Heading level=2>{title}</Heading>
                    {children()}
                    <div class="pu-dialog-actions">{buttons}</div>
                </Stack>
            </div>
        </div>
    }
}

/// How a `Toast` looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastTone {
    /// The default: inverted colors.
    #[default]
    Plain,
    /// Amber, for good news.
    Reward,
}

/// How long a toast with an action stays, in milliseconds.
const ACTION_TOAST_MS: u64 = 5000;

/// The time a toast is shown: one with an action stays 5 seconds, so it can be reached.
fn toast_ms(has_action: bool, duration_ms: u64) -> u64 {
    if has_action {
        ACTION_TOAST_MS
    } else {
        duration_ms
    }
}

/// A short message above the bottom bar or dock that fades by itself. Setting `message` to
/// `Some(text)` shows it for `duration_ms` milliseconds; setting it again restarts the time. The
/// element is always present as a polite live region (`role="status"`), so assistive technology
/// reads each new message. It sits above the bar and the magic button and below the `Dialog` layer.
///
/// With a non-empty `action_label` the toast has a button and stays 5 seconds; a tap runs
/// `on_action` once and hides the toast. `action_label` and `tone` are read when the message is
/// set, so set them together with it.
#[component]
pub fn Toast(
    #[prop(into)] message: Signal<Option<String>>,
    #[prop(default = 2000)] duration_ms: u64,
    #[prop(into, optional)] action_label: Signal<String>,
    #[prop(optional)] on_action: Option<Callback<()>>,
    #[prop(into, optional)] tone: Signal<ToastTone>,
) -> impl IntoView {
    let text = RwSignal::new(String::new());
    let action = RwSignal::new(String::new());
    let look = RwSignal::new(ToastTone::Plain);
    let shown = RwSignal::new(false);
    let ticket = StoredValue::new(0_u64);
    Effect::new(move |_| {
        if let Some(next) = message.get() {
            let label = action_label.get_untracked();
            let time = toast_ms(!label.is_empty(), duration_ms);
            text.set(next);
            action.set(label);
            look.set(tone.get_untracked());
            shown.set(true);
            let mine = ticket.get_value() + 1;
            ticket.set_value(mine);
            set_timeout(
                move || {
                    if ticket.try_get_value() == Some(mine) {
                        shown.try_set(false);
                    }
                },
                Duration::from_millis(time),
            );
        }
    });
    let press = move |_| {
        if shown.get_untracked() {
            shown.set(false);
            if let Some(on_action) = on_action {
                on_action.run(());
            }
        }
    };
    view! {
        <div
            class="pu-toast"
            class:pu-toast-shown=move || shown.get()
            class:pu-toast-with-action=move || !action.with(String::is_empty)
            class:pu-toast-reward=move || look.get() == ToastTone::Reward
            role="status"
        >
            <span>{move || text.get()}</span>
            <Show when=move || !action.with(String::is_empty)>
                <button type="button" class="pu-toast-action" on:click=press>
                    {move || action.get()}
                </button>
            </Show>
        </div>
    }
}

/// Circumference of the ring's circle (radius 45 in a 100 x 100 box).
const RING_LENGTH: f64 = 2.0 * std::f64::consts::PI * 45.0;
/// Above this many segments the glyphs inside them are hidden.
const MAX_GLYPH_SEGMENTS: usize = 12;

/// Dash and gap of the ring's arc for a fraction. The fraction is clamped to 0.0 ..= 1.0; `None`
/// (or an invalid number) gives no arc.
pub fn ring_dash(fraction: Option<f64>) -> (f64, f64) {
    let f = fraction
        .filter(|f| f.is_finite())
        .map_or(0.0, |f| f.clamp(0.0, 1.0));
    let dash = f * RING_LENGTH;
    (dash, RING_LENGTH - dash)
}

/// A ring that fills clockwise from 12 o'clock with words in its centre. `fraction` `None` shows
/// only the track; `done` shows a full ring and a check mark before the value. `label` is read by
/// assistive technology (the ring is an image, not a live region).
#[component]
pub fn ProgressRing(
    #[prop(into)] fraction: Signal<Option<f64>>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] caption: Signal<String>,
    #[prop(into)] done: Signal<bool>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let dash = move || {
        let (dash, gap) = ring_dash(if done.get() {
            Some(1.0)
        } else {
            fraction.get()
        });
        format!("{dash:.2} {gap:.2}")
    };
    view! {
        <div class="pu-ring" role="img" aria-label=move || label.get()>
            <svg class="pu-ring-svg" viewBox="0 0 100 100" aria-hidden="true">
                <circle class="pu-ring-track" cx="50" cy="50" r="45" />
                <circle class="pu-ring-arc" cx="50" cy="50" r="45" stroke-dasharray=dash />
            </svg>
            <div class="pu-ring-text" aria-hidden="true">
                <div class="pu-ring-value">
                    {move || if done.get() { format!("\u{2713} {}", value.get()) } else { value.get() }}
                </div>
                <div class="pu-ring-caption">{move || caption.get()}</div>
            </div>
        </div>
    }
}

/// A mark of success (a ring or an icon) with a headline and a `caption` under it, centred.
/// With `appear` it comes in once; with reduced motion nothing moves. An empty caption is left
/// out.
#[component]
pub fn Celebrate(
    #[prop(into)] title: String,
    #[prop(into, optional)] caption: String,
    #[prop(optional)] appear: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="pu-celebrate" class:pu-celebrate-appear=appear>
            {children()}
            <h2 class="pu-celebrate-title">{title}</h2>
            {(!caption.is_empty()).then(|| view! { <p class="pu-celebrate-caption">{caption}</p> })}
        </div>
    }
}

/// The share of a goal that is reached, or `None` when there is no goal.
fn goal_fraction(value: u32, target: u32) -> Option<f64> {
    (target > 0).then(|| (f64::from(value) / f64::from(target)).min(1.0))
}

/// A ring for `value` of `target`, with a check mark in place of the numbers once the goal is
/// reached. It grows in once, unless motion is reduced. `label` is read by assistive technology.
#[component]
pub fn GoalRing(
    #[prop(into)] value: Signal<u32>,
    #[prop(into)] target: Signal<u32>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let dash = move || {
        let (dash, gap) = ring_dash(goal_fraction(value.get(), target.get()));
        format!("{dash:.2} {gap:.2}")
    };
    let reached = move || goal_fraction(value.get(), target.get()) == Some(1.0);
    let empty = move || goal_fraction(value.get(), target.get()).is_none_or(|f| f == 0.0);
    view! {
        <div class="pu-ring" role="img" aria-label=move || label.get()>
            <svg class="pu-ring-svg" viewBox="0 0 100 100" aria-hidden="true">
                <circle class="pu-ring-track" cx="50" cy="50" r="45" />
                <circle
                    class="pu-goal-arc"
                    class:pu-goal-arc-empty=empty
                    cx="50"
                    cy="50"
                    r="45"
                    stroke-dasharray=dash
                />
            </svg>
            <div class="pu-ring-text" aria-hidden="true">
                <Show
                    when=reached
                    fallback=move || {
                        view! {
                            <div class="pu-ring-value">
                                {move || format!("{}/{}", value.get(), target.get())}
                            </div>
                        }
                    }
                >
                    <div class="pu-goal-mark">
                        <Icon name=IconName::Check size=IconSize::Large />
                    </div>
                </Show>
            </div>
        </div>
    }
}

/// The width of a `TimeBar`'s fill in percent; nothing is left once it is done.
fn fill_percent(fraction: Option<f64>, done: bool) -> f64 {
    let share = fraction.filter(|f| f.is_finite() && !done).unwrap_or(0.0);
    share.clamp(0.0, 1.0) * 100.0
}

/// Remaining time in large digits with a bar that empties, and up to two small buttons.
/// `fraction` is the share that is left, from 1.0 down to 0.0. Once `done`, `done_text` stands in
/// place of `value`. `label` is read by assistive technology, as for a `ProgressRing`.
#[component]
pub fn TimeBar(
    #[prop(into)] fraction: Signal<Option<f64>>,
    #[prop(into)] value: Signal<String>,
    #[prop(into)] done: Signal<bool>,
    #[prop(into)] done_text: Signal<String>,
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] actions: Vec<BarAction>,
) -> impl IntoView {
    let buttons = actions
        .into_iter()
        .take(2)
        .map(|action| {
            let disabled = Signal::derive(move || !action.enabled.get());
            view! {
                <Button
                    label=action.label
                    variant=ButtonVariant::Tonal
                    on_press=action.on_press
                    disabled=disabled
                />
            }
        })
        .collect_view();
    view! {
        <div class="pu-timebar" class:pu-timebar-done=move || done.get()>
            <div class="pu-timebar-time" role="img" aria-label=move || label.get()>
                <div class="pu-timebar-value" aria-hidden="true">
                    {move || if done.get() { done_text.get() } else { value.get() }}
                </div>
                <div class="pu-timebar-track" aria-hidden="true">
                    <div
                        class="pu-timebar-fill"
                        style:width=move || format!("{:.1}%", fill_percent(fraction.get(), done.get()))
                    ></div>
                </div>
            </div>
            <div class="pu-timebar-actions">{buttons}</div>
        </div>
    }
}

/// State of one segment of a `SegmentBar`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentState {
    /// Finished: filled, with a check mark.
    Done,
    /// The one in progress: thick outline, raised.
    Current,
    /// Not reached yet: thin outline.
    Open,
    /// Left out: dashed outline with a dash.
    Skipped,
}

impl SegmentState {
    fn class(self) -> &'static str {
        match self {
            SegmentState::Done => "pu-segment pu-segment-done",
            SegmentState::Current => "pu-segment pu-segment-current",
            SegmentState::Open => "pu-segment pu-segment-open",
            SegmentState::Skipped => "pu-segment pu-segment-skipped",
        }
    }

    /// The glyph inside a segment of this state, if any.
    fn glyph(self) -> &'static str {
        match self {
            SegmentState::Done => "\u{2713}",
            SegmentState::Skipped => "\u{2013}",
            _ => "",
        }
    }
}

/// One segment of a `SegmentBar`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Segment {
    pub state: SegmentState,
}

/// Whether segments show their glyphs: only up to 12 segments.
fn shows_glyphs(count: usize) -> bool {
    count <= MAX_GLYPH_SEGMENTS
}

/// A row of equal segments that shows how far through a list of steps someone is. The segments
/// are hidden from assistive technology; the bar is one image with the `label`.
#[component]
pub fn SegmentBar(
    #[prop(into)] segments: Signal<Vec<Segment>>,
    #[prop(into)] label: Signal<String>,
) -> impl IntoView {
    let items = move || {
        let list = segments.get();
        let glyphs = shows_glyphs(list.len());
        list.into_iter()
            .map(|segment| {
                let glyph = if glyphs { segment.state.glyph() } else { "" };
                view! { <div class=segment.state.class() aria-hidden="true">{glyph}</div> }
            })
            .collect_view()
    };
    view! {
        <div class="pu-segments-wrap">
            <div class="pu-segments" role="img" aria-label=move || label.get()>{items}</div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn z_index_of(selector: &str) -> u32 {
        CSS.split(selector)
            .nth(1)
            .and_then(|rest| rest.split("z-index:").nth(1))
            .and_then(|rest| rest.split(';').next())
            .and_then(|value| value.trim().parse().ok())
            .expect("a z-index")
    }

    #[test]
    fn toast_sits_below_the_dialog_layer_and_above_the_bar() {
        let toast = z_index_of(".pu-toast {");
        let dialog = z_index_of(".pu-dialog-layer {");
        assert!(
            toast < dialog,
            "toast {toast} must be below dialog {dialog}"
        );
        // The bar is 400 and the magic button 500.
        assert!(toast > 500);
    }

    #[test]
    fn toast_motion_is_inside_the_reduced_motion_guard() {
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        assert!(!CSS[..guard].contains("transition"));
    }

    #[test]
    fn toast_does_not_block_taps() {
        assert!(CSS.contains("pointer-events: none"));
    }

    #[test]
    fn module_has_no_domain_words() {
        let source = include_str!("feedback.rs");
        let code = source.split("#[cfg(test)]").next().unwrap().to_lowercase();
        for word in ["workout", "machine", "plan", "gym", "exercise", "backup"] {
            assert!(!code.contains(word), "domain word: {word}");
        }
    }

    #[test]
    fn ring_dash_is_a_share_of_the_circumference() {
        let (dash, gap) = ring_dash(Some(0.25));
        assert!((dash - RING_LENGTH / 4.0).abs() < 1e-9);
        assert!((dash + gap - RING_LENGTH).abs() < 1e-9);
        assert_eq!(ring_dash(None).0, 0.0);
        let (full, rest) = ring_dash(Some(1.4));
        assert!((full - RING_LENGTH).abs() < 1e-9 && rest.abs() < 1e-9);
        assert_eq!(ring_dash(Some(-1.0)).0, 0.0);
        assert_eq!(ring_dash(Some(f64::NAN)).0, 0.0);
    }

    #[test]
    fn segments_show_glyphs_only_up_to_twelve() {
        assert!(shows_glyphs(12));
        assert!(!shows_glyphs(13));
        assert_eq!(SegmentState::Done.glyph(), "\u{2713}");
        assert_eq!(SegmentState::Skipped.glyph(), "\u{2013}");
        assert_eq!(SegmentState::Open.glyph(), "");
        assert_eq!(SegmentState::Current.glyph(), "");
    }

    #[test]
    fn banner_wraps_its_action_under_the_message() {
        let rule = CSS
            .split(".pu-banner {")
            .nth(1)
            .unwrap()
            .split('}')
            .next()
            .unwrap();
        assert!(rule.contains("flex-wrap: wrap"));
    }

    #[test]
    fn a_toast_with_an_action_stays_five_seconds() {
        assert_eq!(toast_ms(true, 2000), 5000);
        assert_eq!(toast_ms(false, 3000), 3000);
        assert!(CSS.contains(".pu-toast-shown .pu-toast-action"));
        assert!(CSS.contains(".pu-toast-reward"));
    }

    #[test]
    fn goal_ring_is_capped_and_grows_only_with_motion() {
        assert_eq!(goal_fraction(1, 2), Some(0.5));
        assert_eq!(goal_fraction(3, 2), Some(1.0));
        assert_eq!(goal_fraction(1, 0), None);
        let guard = CSS.rfind("prefers-reduced-motion: no-preference").unwrap();
        assert!(!CSS[..guard].contains("animation"));
        assert!(CSS[guard..].contains("pu-goal-grow"));
    }

    #[test]
    fn time_bar_empties_and_shows_done_in_the_success_color() {
        assert_eq!(fill_percent(Some(0.5), false), 50.0);
        assert_eq!(fill_percent(Some(2.0), false), 100.0);
        assert_eq!(fill_percent(Some(0.5), true), 0.0);
        assert_eq!(fill_percent(None, false), 0.0);
        assert!(CSS.contains(".pu-timebar-done .pu-timebar-value"));
        assert!(CSS.contains("font-variant-numeric: tabular-nums"));
    }
}
