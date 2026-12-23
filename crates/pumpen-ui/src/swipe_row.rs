//! Swipe row. Task #287.
//!
//! Wraps one list row. A drag to the left pulls the row aside and shows a red area with the
//! action's label behind it; lifting after about half the row width, or after a quick flick,
//! calls `on_swipe` and the row snaps back at once. The swipe is only an addition: the caller
//! keeps the buttons that do the same, and the row also holds a visually hidden button with
//! the same action for screen readers and keyboards. The wrapper takes no role, so the wrapped
//! row stays a normal list item or menu row. Pure rules live in plain functions (as in
//! `gesture.rs`); the component only translates pointer events. Generic, no domain words
//! (ADR 0010). Touches that start within 48 CSS px of the left or right edge are ignored, so
//! the system back gesture keeps working (ADR 0009).

use crate::gesture::{Direction, Point, SwipeConfig, classify, classify_swipe, edge_blocked};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Pointer travel (CSS px) at which the browser-scroll or swipe decision is made.
const LOCK_PX: f64 = 10.0;
/// A swipe at least this fast (CSS px per ms) commits at the minimum distance.
const FLICK_PX_PER_MS: f64 = 0.5;
/// Fraction of the row width after which a slow drag commits.
const COMMIT_FRACTION: f64 = 0.5;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-swipe {
  position: relative;
  min-width: 0;
}
.pu-swipe-front {
  position: relative;
  z-index: 1;
  min-width: 0;
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface);
  touch-action: pan-y;
}
.pu-swipe-front-drag {
  -webkit-user-select: none;
  user-select: none;
}
.pu-swipe-back {
  position: absolute;
  inset: 0;
  box-sizing: border-box;
  display: flex;
  align-items: center;
  justify-content: flex-end;
  padding: 0 var(--pu-pad);
  border-radius: var(--pu-radius-m);
  background: var(--pu-danger);
  color: var(--pu-danger-fg);
  font-size: var(--pu-text-body);
  font-weight: 600;
  overflow: hidden;
  opacity: 0;
  pointer-events: none;
}
.pu-swipe-back-open {
  opacity: 1;
}
.pu-swipe-back-ready {
  letter-spacing: 0.02em;
}
.pu-swipe-assist {
  position: absolute;
  width: 1px;
  height: 1px;
  margin: -1px;
  padding: 0;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
  border: 0;
}
.pu-swipe-assist:focus-visible {
  z-index: 2;
  top: 0;
  right: 0;
  bottom: 0;
  width: auto;
  height: auto;
  margin: 0;
  padding: 0 var(--pu-pad);
  overflow: visible;
  clip-path: none;
  border-radius: var(--pu-radius-m);
  background: var(--pu-danger);
  color: var(--pu-danger-fg);
  font: inherit;
  font-weight: 600;
  outline: 3px solid var(--pu-outline);
  outline-offset: 2px;
}
.pu-menu-rows .pu-swipe,
.pu-menu-rows .pu-swipe-front,
.pu-menu-rows .pu-swipe-back {
  border-radius: 0;
}
.pu-menu-rows > .pu-swipe + .pu-swipe > .pu-swipe-front {
  box-shadow: inset 0 1px 0 var(--pu-border);
}
@media (prefers-reduced-motion: no-preference) {
  .pu-swipe-front-snap {
    transition: transform 180ms ease-out;
  }
}
"##;

/// What lifting the finger does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Release {
    /// The row calls its action.
    Commit,
    /// The row snaps back and nothing happens.
    Cancel,
}

/// The horizontal offset of the row for a drag of `dx` CSS px: only to the left, never further
/// than the row is wide.
pub fn offset_for(dx: f64, width: f64) -> f64 {
    dx.clamp(-width.max(0.0), 0.0)
}

/// Whether the drag has gone far enough to commit when the finger lifts: at least half the row
/// width, or at least `config.min_px` and fast enough to be a flick. The direction and the
/// edge guard are checked by `classify_swipe`.
pub fn release_for(
    start: Point,
    end: Point,
    elapsed_ms: f64,
    width: f64,
    viewport_width: f64,
    config: SwipeConfig,
) -> Release {
    if classify_swipe(start, end, viewport_width, &[Direction::Left], config).is_none() {
        return Release::Cancel;
    }
    let distance = start.x - end.x;
    let flick = distance / elapsed_ms.max(1.0) >= FLICK_PX_PER_MS;
    if distance >= width * COMMIT_FRACTION || flick {
        Release::Commit
    } else {
        Release::Cancel
    }
}

/// How a touch that has just started moving is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// Not far enough to tell.
    Undecided,
    /// A clear move to the left: the row follows the finger.
    Swipe,
    /// Anything else (up, down, right): the page or the browser keeps it.
    Other,
}

/// Reads the first movement of a touch from `start` to `current`.
pub fn lock_for(start: Point, current: Point, config: SwipeConfig) -> Lock {
    match classify(start, current, LOCK_PX, config.dominance) {
        None => Lock::Undecided,
        Some(Direction::Left) => Lock::Swipe,
        Some(_) => Lock::Other,
    }
}

/// A drag in progress.
#[derive(Clone, Copy)]
struct Active {
    pointer_id: i32,
    start: Point,
    start_ms: f64,
    last: Point,
    width: f64,
    locked: bool,
    viewport: f64,
}

fn now_ms() -> f64 {
    window().performance().map(|p| p.now()).unwrap_or_default()
}

fn point_of(ev: &web_sys::PointerEvent) -> Point {
    Point {
        x: f64::from(ev.client_x()),
        y: f64::from(ev.client_y()),
    }
}

/// A row that can be swiped to the left to run `on_swipe`. `label` is the text on the red area
/// and on the hidden button. `assist_label` is the accessible name of that hidden button (for
/// example "Delete Push day"); leave it out when the row already has a visible button for the
/// same action. While `enabled` is false the row does not move; a left swipe then calls
/// `on_blocked` instead, if given.
#[component]
pub fn SwipeRow(
    #[prop(into)] label: String,
    on_swipe: Callback<()>,
    #[prop(optional, into)] assist_label: Option<String>,
    #[prop(optional, into)] enabled: Option<Signal<bool>>,
    #[prop(optional)] on_blocked: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let config = SwipeConfig::default();
    let active: StoredValue<Option<Active>, LocalStorage> = StoredValue::new_local(None);
    let offset = RwSignal::new(0.0_f64);
    let dragging = RwSignal::new(false);
    let swallow_click = StoredValue::new_local(false);
    let is_enabled = move || enabled.is_none_or(|e| e.get_untracked());

    let on_down = move |ev: web_sys::PointerEvent| {
        if !ev.is_primary() || active.with_value(|a| a.is_some()) {
            return;
        }
        let viewport = window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .unwrap_or_default();
        let start = point_of(&ev);
        if edge_blocked(start.x, viewport, config.edge_guard_px) {
            return;
        }
        let width = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok())
            .map(|e| f64::from(e.offset_width()))
            .unwrap_or_default();
        swallow_click.set_value(false);
        active.set_value(Some(Active {
            pointer_id: ev.pointer_id(),
            start,
            start_ms: now_ms(),
            last: start,
            width,
            locked: false,
            viewport,
        }));
    };

    let on_move = move |ev: web_sys::PointerEvent| {
        let point = point_of(&ev);
        let Some(mut a) = active.get_value() else {
            return;
        };
        if a.pointer_id != ev.pointer_id() {
            return;
        }
        a.last = point;
        if !a.locked {
            match lock_for(a.start, point, config) {
                Lock::Undecided => {}
                Lock::Other => {
                    active.set_value(None);
                    return;
                }
                Lock::Swipe if !is_enabled() => {
                    active.set_value(None);
                    if let Some(blocked) = on_blocked {
                        blocked.run(());
                    }
                    return;
                }
                Lock::Swipe => {
                    a.locked = true;
                    swallow_click.set_value(true);
                    dragging.set(true);
                    if let Some(target) = ev
                        .current_target()
                        .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    {
                        let _ = target.set_pointer_capture(ev.pointer_id());
                    }
                }
            }
        }
        if a.locked {
            ev.prevent_default();
            offset.set(offset_for(point.x - a.start.x, a.width));
        }
        active.set_value(Some(a));
    };

    let finish = move |ev: &web_sys::PointerEvent, commit_allowed: bool| {
        let Some(a) = active
            .get_value()
            .filter(|a| a.pointer_id == ev.pointer_id())
        else {
            return;
        };
        active.set_value(None);
        dragging.set(false);
        offset.set(0.0);
        if a.locked && commit_allowed {
            let end = point_of(ev);
            let elapsed = now_ms() - a.start_ms;
            if release_for(a.start, end, elapsed, a.width, a.viewport, config) == Release::Commit {
                on_swipe.run(());
            }
        }
    };
    let on_up = move |ev: web_sys::PointerEvent| finish(&ev, true);
    let on_cancel = move |ev: web_sys::PointerEvent| finish(&ev, false);

    let front_class = move || match (dragging.get(), offset.get() == 0.0) {
        (true, _) => "pu-swipe-front pu-swipe-front-drag",
        (false, _) => "pu-swipe-front pu-swipe-front-snap",
    };
    let front_style = move || {
        let x = offset.get();
        if x == 0.0 {
            String::new()
        } else {
            format!("transform: translateX({x}px);")
        }
    };
    let back_class = move || {
        if offset.get() < 0.0 {
            "pu-swipe-back pu-swipe-back-open"
        } else {
            "pu-swipe-back"
        }
    };
    let back_label = label.clone();
    let assist = assist_label.map(|name| {
        let text = label.clone();
        view! {
            <button
                type="button"
                class="pu-swipe-assist"
                aria-label=name
                disabled=move || enabled.is_some_and(|e| !e.get())
                on:click=move |_| on_swipe.run(())
            >
                {text}
            </button>
        }
    });

    view! {
        <div class="pu-swipe" role="presentation">
            <div class=back_class aria-hidden="true">
                {back_label}
            </div>
            <div
                class=front_class
                style=front_style
                on:pointerdown=on_down
                on:pointermove=on_move
                on:pointerup=on_up
                on:pointercancel=on_cancel
                on:click:capture=move |ev| {
                    if swallow_click.get_value() {
                        swallow_click.set_value(false);
                        ev.stop_propagation();
                        ev.prevent_default();
                    }
                }
            >
                {children()}
            </div>
            {assist}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VW: f64 = 390.0;
    const W: f64 = 358.0;

    fn p(x: f64, y: f64) -> Point {
        Point { x, y }
    }

    fn release(end_x: f64, end_y: f64, ms: f64) -> Release {
        release_for(
            p(300.0, 100.0),
            p(end_x, end_y),
            ms,
            W,
            VW,
            SwipeConfig::default(),
        )
    }

    #[test]
    fn the_offset_only_goes_left_and_stops_at_the_row_width() {
        assert_eq!(offset_for(-30.0, W), -30.0);
        assert_eq!(offset_for(25.0, W), 0.0);
        assert_eq!(offset_for(-900.0, W), -W);
    }

    #[test]
    fn a_drag_past_half_the_width_commits() {
        assert_eq!(release(300.0 - W * 0.5, 100.0, 2000.0), Release::Commit);
        assert_eq!(
            release(300.0 - W * 0.5 + 1.0, 100.0, 2000.0),
            Release::Cancel
        );
    }

    #[test]
    fn a_short_slow_drag_cancels() {
        assert_eq!(release(250.0, 100.0, 1500.0), Release::Cancel);
    }

    #[test]
    fn a_quick_flick_commits_from_the_minimum_distance() {
        assert_eq!(release(250.0, 100.0, 80.0), Release::Commit);
        assert_eq!(release(270.0, 100.0, 20.0), Release::Cancel, "under 40 px");
    }

    #[test]
    fn a_right_or_a_vertical_drag_cancels() {
        assert_eq!(release(380.0, 100.0, 50.0), Release::Cancel);
        assert_eq!(release(280.0, 400.0, 50.0), Release::Cancel);
    }

    #[test]
    fn a_drag_that_starts_in_the_edge_guard_cancels() {
        let cfg = SwipeConfig::default();
        let (s, e) = (p(40.0, 100.0), p(0.0, 100.0));
        assert_eq!(release_for(s, e, 20.0, W, VW, cfg), Release::Cancel);
        let (s, e) = (p(380.0, 100.0), p(100.0, 100.0));
        assert_eq!(release_for(s, e, 20.0, W, VW, cfg), Release::Cancel);
        assert!(edge_blocked(47.0, VW, cfg.edge_guard_px));
        assert!(!edge_blocked(48.0, VW, cfg.edge_guard_px));
    }

    #[test]
    fn the_first_movement_decides_between_swipe_and_scroll() {
        let cfg = SwipeConfig::default();
        let s = p(200.0, 200.0);
        assert_eq!(lock_for(s, p(197.0, 200.0), cfg), Lock::Undecided);
        assert_eq!(lock_for(s, p(185.0, 203.0), cfg), Lock::Swipe);
        assert_eq!(lock_for(s, p(190.0, 220.0), cfg), Lock::Other, "vertical");
        assert_eq!(lock_for(s, p(190.0, 205.0), cfg), Lock::Swipe);
        assert_eq!(lock_for(s, p(215.0, 200.0), cfg), Lock::Other, "right");
    }

    #[test]
    fn css_lets_the_page_scroll_and_respects_reduced_motion() {
        assert!(CSS.contains("touch-action: pan-y"));
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        let snap = CSS.find("transition: transform").unwrap();
        assert!(snap > guard);
    }
}
