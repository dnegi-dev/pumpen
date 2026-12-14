//! Magic button. Owned by task #32.
//!
//! A floating round button that is dragged in the allowed directions. Pressing it shows a
//! legend; a drag to the end of a direction, held until the ring is full and then lifted,
//! reports that direction once. All drag and hold rules live in `DragState` (`gesture.rs`);
//! this component only translates pointer events, animates and draws. Generic, no domain
//! words (ADR 0010). Feedback is visual only.

use crate::gesture::{Direction, DragConfig, DragFrame, DragState, Outcome, Point};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// Radius of the ring in the 88 x 88 view box.
const RING_RADIUS: f64 = 40.0;
/// Pointer travel (CSS px) up to which press and release still count as a tap.
const TAP_SLOP_PX: f64 = 10.0;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-magic {
  position: fixed;
  left: 50%;
  bottom: calc(env(safe-area-inset-bottom, 0px) + 4rem);
  z-index: 500;
  width: 5.5rem;
  height: 5.5rem;
  margin-left: -2.75rem;
  pointer-events: none;
  -webkit-user-select: none;
  user-select: none;
}
.pu-magic-knob {
  position: relative;
  box-sizing: border-box;
  width: 5.5rem;
  height: 5.5rem;
  border-radius: 50%;
  pointer-events: auto;
  touch-action: none;
  cursor: grab;
  -webkit-user-select: none;
  user-select: none;
  -webkit-touch-callout: none;
  -webkit-tap-highlight-color: transparent;
  transition: transform 180ms ease-out;
}
.pu-magic-knob-drag {
  transition: none;
}
.pu-magic-disc {
  position: absolute;
  inset: 0.75rem;
  border-radius: 50%;
  background: var(--pu-accent);
  box-shadow: var(--pu-shadow-2);
}
.pu-magic-disc::after {
  content: "";
  position: absolute;
  inset: 1.5rem;
  border-radius: 50%;
  background: var(--pu-accent-fg);
  opacity: 0.85;
}
.pu-magic-ring {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  transform: rotate(-90deg);
  pointer-events: none;
}
.pu-magic-ring-track {
  fill: none;
  stroke: var(--pu-track);
  stroke-width: 6;
}
.pu-magic-ring-fill {
  fill: none;
  stroke: var(--pu-fg);
  stroke-width: 6;
  stroke-linecap: round;
}
.pu-magic-legend {
  position: absolute;
  inset: 0;
  pointer-events: none;
  opacity: 0;
  transition: opacity 120ms ease-out;
}
.pu-magic-legend-open {
  opacity: 1;
}
.pu-magic-label {
  position: absolute;
  box-sizing: border-box;
  max-width: 40vw;
  padding: var(--pu-gap-s) var(--pu-gap-m);
  border-radius: var(--pu-radius-m);
  background: var(--pu-surface-raised);
  box-shadow: inset 0 0 0 1px var(--pu-border), var(--pu-shadow-1);
  color: var(--pu-fg);
  font-size: var(--pu-text-caption);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.pu-magic-label-up {
  bottom: 100%;
  left: 50%;
  transform: translateX(-50%);
  margin-bottom: var(--pu-gap-s);
}
.pu-magic-label-down {
  top: 100%;
  left: 50%;
  transform: translateX(-50%);
  margin-top: var(--pu-gap-s);
}
.pu-magic-label-left {
  top: 50%;
  right: 100%;
  transform: translateY(-50%);
  margin-right: var(--pu-gap-s);
}
.pu-magic-label-right {
  top: 50%;
  left: 100%;
  transform: translateY(-50%);
  margin-left: var(--pu-gap-s);
}
"##;

/// One allowed move: a direction and the text shown for it in the legend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveSpec {
    pub direction: Direction,
    pub label: String,
}

/// A drag in progress.
#[derive(Clone)]
struct Active {
    drag: DragState,
    pointer_id: i32,
    start: Point,
    last: Point,
    moved: bool,
    /// Identifies the animation loop that belongs to this press.
    generation: u32,
}

#[derive(Clone, Copy)]
struct Ctx {
    active: StoredValue<Option<Active>, LocalStorage>,
    generation: StoredValue<u32, LocalStorage>,
    frame: RwSignal<DragFrame>,
    pressed: RwSignal<bool>,
    legend: RwSignal<bool>,
}

fn idle_frame() -> DragFrame {
    DragFrame {
        offset: (0.0, 0.0),
        direction: None,
        in_end_zone: false,
        ring: 0.0,
    }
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

fn side_class(direction: Direction) -> &'static str {
    match direction {
        Direction::Up => "pu-magic-label pu-magic-label-up",
        Direction::Down => "pu-magic-label pu-magic-label-down",
        Direction::Left => "pu-magic-label pu-magic-label-left",
        Direction::Right => "pu-magic-label pu-magic-label-right",
    }
}

/// Length of the ring that stays empty at `progress` (0..=1).
fn ring_dash_offset(progress: f64) -> f64 {
    let circumference = 2.0 * std::f64::consts::PI * RING_RADIUS;
    circumference * (1.0 - progress.clamp(0.0, 1.0))
}

/// Keeps the ring filling while the finger rests, because no pointer event arrives then.
fn tick(ctx: Ctx, generation: u32) {
    request_animation_frame(move || {
        let mut next = None;
        ctx.active.update_value(|slot| {
            if let Some(a) = slot.as_mut().filter(|a| a.generation == generation) {
                next = Some(a.drag.update(a.last, now_ms()));
            }
        });
        if let Some(frame) = next {
            ctx.frame.set(frame);
            tick(ctx, generation);
        }
    });
}

fn take_active(ctx: Ctx, pointer_id: i32) -> Option<Active> {
    let mut taken = None;
    ctx.active.update_value(|slot| {
        if slot.as_ref().is_some_and(|a| a.pointer_id == pointer_id) {
            taken = slot.take();
        }
    });
    taken
}

fn reset(ctx: Ctx) {
    ctx.frame.set(idle_frame());
    ctx.pressed.set(false);
}

/// A floating round button, dragged in the directions of `moves`. After a drag to the end,
/// held for `hold_ms` (ring full) and lifted, `on_move` gets that direction once. Pressing and
/// releasing without a drag toggles the legend, which is also shown while pressed.
#[component]
pub fn MagicButton(
    moves: Signal<Vec<MoveSpec>>,
    hold_ms: Signal<u32>,
    on_move: Callback<Direction>,
) -> impl IntoView {
    let ctx = Ctx {
        active: StoredValue::new_local(None),
        generation: StoredValue::new_local(0),
        frame: RwSignal::new(idle_frame()),
        pressed: RwSignal::new(false),
        legend: RwSignal::new(false),
    };

    let on_down = move |ev: web_sys::PointerEvent| {
        if ctx.active.with_value(|a| a.is_some()) || !ev.is_primary() {
            return;
        }
        let allowed: Vec<Direction> = moves.get_untracked().iter().map(|m| m.direction).collect();
        let config = DragConfig {
            hold_ms: f64::from(hold_ms.get_untracked()),
            ..DragConfig::default()
        };
        let viewport = window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .unwrap_or_default();
        let start = point_of(&ev);
        // Within the edge guard: ignore, so the system keeps the gesture.
        let Some(drag) = DragState::begin(start, viewport, &allowed, config) else {
            return;
        };
        ev.prevent_default();
        if let Some(target) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = target.set_pointer_capture(ev.pointer_id());
        }
        let generation = ctx.generation.try_update_value(|g| {
            *g = g.wrapping_add(1);
            *g
        });
        let generation = generation.unwrap_or_default();
        ctx.active.set_value(Some(Active {
            drag,
            pointer_id: ev.pointer_id(),
            start,
            last: start,
            moved: false,
            generation,
        }));
        ctx.pressed.set(true);
        tick(ctx, generation);
    };

    let on_pointer_move = move |ev: web_sys::PointerEvent| {
        let point = point_of(&ev);
        let mut frame = None;
        ctx.active.update_value(|slot| {
            if let Some(a) = slot.as_mut().filter(|a| a.pointer_id == ev.pointer_id()) {
                a.last = point;
                let (dx, dy) = (point.x - a.start.x, point.y - a.start.y);
                if dx.hypot(dy) > TAP_SLOP_PX {
                    a.moved = true;
                }
                frame = Some(a.drag.update(point, now_ms()));
            }
        });
        if let Some(frame) = frame {
            ev.prevent_default();
            ctx.frame.set(frame);
        }
    };

    let on_up = move |ev: web_sys::PointerEvent| {
        let Some(a) = take_active(ctx, ev.pointer_id()) else {
            return;
        };
        match a.drag.release(now_ms()) {
            Outcome::Confirmed(direction) => {
                ctx.legend.set(false);
                on_move.run(direction);
            }
            Outcome::Cancelled => {
                if !a.moved {
                    ctx.legend.update(|open| *open = !*open);
                }
            }
        }
        reset(ctx);
    };

    let on_cancel = move |ev: web_sys::PointerEvent| {
        if let Some(mut a) = take_active(ctx, ev.pointer_id()) {
            a.drag.cancel();
            reset(ctx);
        }
    };

    let knob_style = move || {
        let (x, y) = ctx.frame.get().offset;
        format!("transform: translate({x}px, {y}px);")
    };
    let knob_class = move || {
        if ctx.pressed.get() {
            "pu-magic-knob pu-magic-knob-drag"
        } else {
            "pu-magic-knob"
        }
    };
    let legend_class = move || {
        if ctx.pressed.get() || ctx.legend.get() {
            "pu-magic-legend pu-magic-legend-open"
        } else {
            "pu-magic-legend"
        }
    };
    let circumference = 2.0 * std::f64::consts::PI * RING_RADIUS;

    view! {
        <div class="pu-magic">
            <div class=legend_class>
                {move || {
                    moves
                        .get()
                        .into_iter()
                        .map(|m| view! { <span class=side_class(m.direction)>{m.label}</span> })
                        .collect_view()
                }}
            </div>
            <div
                class=knob_class
                style=knob_style
                on:pointerdown=on_down
                on:pointermove=on_pointer_move
                on:pointerup=on_up
                on:pointercancel=on_cancel
                on:lostpointercapture=on_cancel
            >
                <div class="pu-magic-disc"></div>
                <svg class="pu-magic-ring" viewBox="0 0 88 88" aria-hidden="true">
                    <circle class="pu-magic-ring-track" cx="44" cy="44" r=RING_RADIUS />
                    <circle
                        class="pu-magic-ring-fill"
                        cx="44"
                        cy="44"
                        r=RING_RADIUS
                        stroke-dasharray=circumference
                        stroke-dashoffset=move || ring_dash_offset(ctx.frame.get().ring)
                    />
                </svg>
            </div>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_offset_runs_from_full_to_empty() {
        let c = 2.0 * std::f64::consts::PI * RING_RADIUS;
        assert!((ring_dash_offset(0.0) - c).abs() < 1e-9);
        assert!(ring_dash_offset(1.0).abs() < 1e-9);
        assert!((ring_dash_offset(0.5) - c / 2.0).abs() < 1e-9);
        assert!(ring_dash_offset(2.0).abs() < 1e-9);
    }

    #[test]
    fn labels_sit_on_their_side() {
        assert!(side_class(Direction::Up).contains("-up"));
        assert!(side_class(Direction::Down).contains("-down"));
        assert!(side_class(Direction::Left).contains("-left"));
        assert!(side_class(Direction::Right).contains("-right"));
    }

    #[test]
    fn css_has_touch_rules() {
        assert!(CSS.contains("touch-action: none"));
        assert!(CSS.contains("env(safe-area-inset-bottom"));
    }
}
