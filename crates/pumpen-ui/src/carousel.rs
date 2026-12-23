//! Carousel of avatars: the selected one is large in the middle, the neighbours smaller and tilted.
//! Generic, no domain words (ADR 0010). Gestures come from `gesture.rs` (ADR 0009).
//!
//! Swiping left or right turns it and needs no hold. Dragging the selected avatar down or up shows
//! the hold ring; lifting with a full ring calls the matching callback.

use std::time::Duration;

use leptos::ev;
use leptos::leptos_dom::helpers::{IntervalHandle, set_interval_with_handle};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

use crate::avatar::{Avatar, AvatarSize};
use crate::gesture::{
    Direction, DragConfig, DragState, Outcome, Point, SwipeConfig, classify_swipe,
};

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-carousel {
  position: relative;
  box-sizing: border-box;
  width: 100%;
  height: 7.5rem;
  touch-action: none;
  user-select: none;
  -webkit-user-select: none;
  -webkit-touch-callout: none;
}
.pu-carousel-item {
  position: absolute;
  top: 0.75rem;
  left: 50%;
  width: 6rem;
  height: 6rem;
  margin-left: -3rem;
  transform-origin: 50% 100%;
  transition: transform var(--pu-ease), opacity var(--pu-ease);
  pointer-events: none;
}
.pu-carousel-tappable .pu-carousel-item {
  pointer-events: auto;
}
.pu-carousel-captioned {
  height: 9rem;
}
.pu-carousel-caption {
  position: absolute;
  top: 100%;
  left: 50%;
  width: 8rem;
  margin-left: -4rem;
  padding-top: 0.125rem;
  text-align: center;
  font-size: var(--pu-text-caption);
  line-height: var(--pu-leading-caption);
  color: var(--pu-muted);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.pu-carousel-item-dragging {
  transition: opacity var(--pu-ease);
}
.pu-carousel-ring {
  position: absolute;
  top: -0.375rem;
  right: -0.375rem;
  bottom: -0.375rem;
  left: -0.375rem;
  border-radius: 50%;
  background: conic-gradient(var(--pu-accent) var(--pu-ring, 0deg), transparent 0deg);
  -webkit-mask: radial-gradient(farthest-side, transparent calc(100% - 0.375rem), #000 calc(100% - 0.3125rem));
  mask: radial-gradient(farthest-side, transparent calc(100% - 0.375rem), #000 calc(100% - 0.3125rem));
}
"##;

/// Horizontal distance between neighbours, in CSS px.
const SPACING_PX: f64 = 76.0;
/// Interval that keeps the hold ring growing while the finger rests.
const TICK_MS: u64 = 50;

/// One avatar in a `Carousel`. `key` identifies it across changes of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct CarouselItem {
    pub key: String,
    pub image: Option<String>,
    pub initials: String,
    pub color: String,
    pub dimmed: bool,
    /// Small text under the avatar, also for the smaller neighbours.
    pub caption: Option<String>,
}

/// What is drawn while the selected avatar is dragged.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Drag {
    dy: f64,
    ring: f64,
}

fn now_ms() -> f64 {
    web_sys::window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}

fn viewport_width() -> f64 {
    web_sys::window()
        .and_then(|w| w.inner_width().ok())
        .and_then(|v| v.as_f64())
        .unwrap_or(f64::MAX)
}

/// Where the item at `offset` from the selected one sits: shift, tilt, scale, opacity.
fn item_style(offset: i64, drag_dy: Option<f64>) -> String {
    let abs = offset.unsigned_abs();
    let scale = match abs {
        0 => 1.0,
        1 => 0.7,
        _ => 0.5,
    };
    let opacity = if abs > 2 { 0.0 } else { 1.0 };
    let tilt = (offset as f64 * 12.0).clamp(-36.0, 36.0);
    let x = offset as f64 * SPACING_PX;
    let y = drag_dy.unwrap_or(0.0);
    let z = 10 - abs.min(10);
    format!(
        "transform: translate({x}px, {y}px) rotate({tilt}deg) scale({scale}); opacity: {opacity}; z-index: {z};"
    )
}

/// Whether a press that ended at `up` stayed where it started.
fn is_tap(down: Point, up: Point) -> bool {
    (up.x - down.x).hypot(up.y - down.y) < 10.0
}

/// The index of the avatar at a point of the screen.
fn item_at(at: Point) -> Option<usize> {
    web_sys::window()?
        .document()?
        .element_from_point(at.x as f32, at.y as f32)?
        .closest(".pu-carousel-item")
        .ok()??
        .get_attribute("data-index")?
        .parse()
        .ok()
}

/// A row of avatars. Swipe left or right to turn it (`selected` changes by one, no wrap). Drag the
/// selected avatar down or up and hold until the ring is full, then lift: `on_swipe_down` or
/// `on_swipe_up` gets its index. Lifting earlier snaps it back. Swipes that start within 48 CSS px of
/// the left or right screen edge are ignored.
#[component]
pub fn Carousel(
    #[prop(into)] items: Signal<Vec<CarouselItem>>,
    selected: RwSignal<usize>,
    #[prop(into)] hold_ms: Signal<u32>,
    #[prop(into)] on_swipe_down: Callback<usize>,
    #[prop(into)] on_swipe_up: Callback<usize>,
    /// A tap on an avatar, with its index.
    #[prop(optional, into)]
    on_tap: Option<Callback<usize>>,
) -> impl IntoView {
    // The same avatar stays selected when the list changes; if it is gone, `selected` is clamped.
    let selected_key = StoredValue::new(None::<String>);
    Effect::new(move |_| {
        let index = selected.get();
        let key = items.with_untracked(|list| list.get(index).map(|i| i.key.clone()));
        selected_key.set_value(key);
    });
    Effect::new(move |_| {
        items.with(|list| {
            let index = selected.get_untracked();
            let moved = selected_key
                .get_value()
                .and_then(|key| list.iter().position(|i| i.key == key));
            match moved {
                Some(new_index) if new_index != index => selected.set(new_index),
                Some(_) => {}
                None if !list.is_empty() && index >= list.len() => selected.set(list.len() - 1),
                None => {}
            }
        });
    });

    let drag = RwSignal::new(None::<Drag>);
    let state = StoredValue::new(None::<DragState>);
    let start = StoredValue::new(Point { x: 0.0, y: 0.0 });
    let last = StoredValue::new(Point { x: 0.0, y: 0.0 });
    let ticker = StoredValue::new_local(None::<IntervalHandle>);

    let stop_ticker = move || {
        if let Some(handle) = ticker.try_update_value(|t| t.take()).flatten() {
            handle.clear();
        }
    };
    let feed = move |point: Point| {
        last.set_value(point);
        let mut frame = None;
        state.update_value(|s| {
            if let Some(s) = s {
                frame = Some(s.update(point, now_ms()));
            }
        });
        if let Some(f) = frame {
            drag.set(Some(Drag {
                dy: f.offset.1,
                ring: f.ring,
            }));
        }
    };
    let end = move || {
        stop_ticker();
        state.set_value(None);
        drag.set(None);
    };

    let on_down = move |ev: ev::PointerEvent| {
        if !ev.is_primary() || state.get_value().is_some() {
            return;
        }
        let p = Point {
            x: ev.client_x() as f64,
            y: ev.client_y() as f64,
        };
        let config = DragConfig {
            hold_ms: hold_ms.get_untracked() as f64,
            ..DragConfig::default()
        };
        let Some(s) = DragState::begin(
            p,
            viewport_width(),
            &[Direction::Up, Direction::Down],
            config,
        ) else {
            return; // inside the edge guard
        };
        if let Some(el) = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
        {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
        state.set_value(Some(s));
        start.set_value(p);
        last.set_value(p);
        stop_ticker();
        if let Ok(handle) = set_interval_with_handle(
            move || {
                if state.get_value().is_some() {
                    feed(last.get_value());
                }
            },
            Duration::from_millis(TICK_MS),
        ) {
            ticker.set_value(Some(handle));
        }
    };
    let on_move = move |ev: ev::PointerEvent| {
        if state.get_value().is_some() {
            feed(Point {
                x: ev.client_x() as f64,
                y: ev.client_y() as f64,
            });
        }
    };
    let on_up = move |ev: ev::PointerEvent| {
        let Some(s) = state.get_value() else {
            return;
        };
        let p = Point {
            x: ev.client_x() as f64,
            y: ev.client_y() as f64,
        };
        let len = items.with(|i| i.len());
        let index = selected.get_untracked();
        let swipe = classify_swipe(
            start.get_value(),
            p,
            viewport_width(),
            &[Direction::Left, Direction::Right],
            SwipeConfig::default(),
        );
        // Finish the drag state with the final position and time first.
        let mut s = s;
        s.update(p, now_ms());
        let outcome = s.release(now_ms());
        end();
        if let Some(on_tap) = on_tap
            && is_tap(start.get_value(), p)
            && let Some(index) = item_at(p)
            && index < len
        {
            on_tap.run(index);
            return;
        }
        match swipe {
            Some(Direction::Left) if index + 1 < len => selected.set(index + 1),
            Some(Direction::Right) if index > 0 => selected.set(index - 1),
            Some(_) => {}
            None => match outcome {
                Outcome::Confirmed(Direction::Down) if index < len => on_swipe_down.run(index),
                Outcome::Confirmed(Direction::Up) if index < len => on_swipe_up.run(index),
                _ => {}
            },
        }
    };
    let on_cancel = move |_ev: ev::PointerEvent| end();

    view! {
        <div
            class="pu-carousel"
            class:pu-carousel-tappable=on_tap.is_some()
            class:pu-carousel-captioned=move || items.with(|l| l.iter().any(|i| i.caption.is_some()))
            on:pointerdown=on_down
            on:pointermove=on_move
            on:pointerup=on_up
            on:pointercancel=on_cancel
        >
            <For
                each=move || items.get()
                key=|item| item.key.clone()
                children=move |item| {
                    let key = item.key.clone();
                    let current = {
                        let key = key.clone();
                        Memo::new(move |_| {
                            items.with(|list| list.iter().find(|i| i.key == key).cloned())
                        })
                    };
                    let offset = Memo::new(move |_| {
                        let position = items.with(|list| list.iter().position(|i| i.key == key));
                        position.map_or(i64::MAX / 2, |p| p as i64 - selected.get() as i64)
                    });
                    let is_selected = Memo::new(move |_| offset.get() == 0);
                    let style = move || {
                        let dy = if is_selected.get() { drag.get().map(|d| d.dy) } else { None };
                        item_style(offset.get(), dy)
                    };
                    let ring_style = move || {
                        let ring = drag.get().map_or(0.0, |d| d.ring);
                        format!("--pu-ring: {}deg;", ring * 360.0)
                    };
                    view! {
                        <div
                            class="pu-carousel-item"
                            data-index=move || (selected.get() as i64 + offset.get()).to_string()
                            class:pu-carousel-item-dragging=move || is_selected.get() && drag.get().is_some()
                            style=style
                        >
                            {move || {
                                current.get().map(|it| view! {
                                    <Avatar
                                        image=it.image
                                        initials=it.initials
                                        color=it.color
                                        size=AvatarSize::Large
                                        dimmed=it.dimmed
                                    />
                                })
                            }}
                            {move || {
                                current
                                    .get()
                                    .and_then(|it| it.caption)
                                    .map(|c| view! { <div class="pu-carousel-caption">{c}</div> })
                            }}
                            <Show when=move || is_selected.get() && drag.get().is_some_and(|d| d.ring > 0.0)>
                                <div class="pu-carousel-ring" style=ring_style></div>
                            </Show>
                        </div>
                    }
                }
            />
        </div>
    }
}
