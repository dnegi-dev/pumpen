//! A list whose rows are dragged into another order. Task #324.
//!
//! `ReorderList` holds `ReorderItem`s; a `ReorderRow` inside an item puts a handle at the right
//! end of the row. A drag on the handle moves the row at once, the others make room, and letting
//! go calls `on_move(from, to)`. The caller then renders the items in their new order; the list
//! itself stays, so it can say the new place and keep the keyboard focus on the moved row.
//! Everything outside the handle is left alone, so a row may still be tapped, swiped or scrolled.
//! Where a row lands is a pure function. Generic, no domain words (ADR 0010).

use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;

/// How far (CSS px) to the side of the list the finger may go before the row goes back.
const LEAVE_PX: f64 = 48.0;
/// The height of the zones at the edges of the visible area in which the page scrolls along.
const EDGE_PX: f64 = 64.0;
/// How far the page scrolls in one frame at most.
const SPEED_PX: f64 = 12.0;
/// How far the finger must have gone toward an edge before the page scrolls that way.
const TOWARD_PX: f64 = 8.0;

/// CSS of this module, collected by `style::stylesheet`.
pub const CSS: &str = r##"
.pu-reorder {
  position: relative;
  min-width: 0;
}
.pu-reorder-item {
  position: relative;
  min-width: 0;
}
.pu-reorder-item + .pu-reorder-item .pu-swipe-front {
  box-shadow: inset 0 1px 0 var(--pu-border);
}
.pu-reorder-item.pu-reorder-lifted {
  z-index: 3;
  border-radius: var(--pu-radius-m);
  box-shadow: 0 6px 20px rgb(0 0 0 / 0.35);
}
.pu-reorder-row {
  display: flex;
  align-items: stretch;
  min-width: 0;
}
.pu-reorder-row > :first-child {
  flex: 1 1 auto;
  width: auto;
}
.pu-reorder-handle {
  box-sizing: border-box;
  display: flex;
  align-items: center;
  justify-content: center;
  flex: 0 0 auto;
  width: 2.75rem;
  min-width: 48px;
  min-height: 48px;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--pu-muted);
  font: inherit;
  font-size: 1.5rem;
  cursor: grab;
  touch-action: none;
  -webkit-user-select: none;
  user-select: none;
  -webkit-touch-callout: none;
  -webkit-tap-highlight-color: transparent;
}
.pu-reorder-handle:focus-visible {
  outline: 3px solid var(--pu-outline);
  outline-offset: -3px;
}
.pu-reorder-said {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
  white-space: nowrap;
}
@media (prefers-reduced-motion: no-preference) {
  .pu-reorder-dragging > .pu-reorder-item:not(.pu-reorder-lifted) {
    transition: transform 150ms ease-out;
  }
}
"##;

/// The index at which the row `from` lands when it is moved by `dy` CSS px down (negative: up)
/// among rows of `heights`. A row is passed when the leading edge of the moved row is beyond the
/// middle of that row, so rows of different height can reach both ends of the list.
pub fn target_index(from: usize, dy: f64, heights: &[f64]) -> usize {
    let Some(height) = heights.get(from) else {
        return from;
    };
    let top: f64 = heights[..from].iter().sum();
    let mut target = from;
    if dy > 0.0 {
        let leading = top + height + dy;
        let mut edge = top + height;
        for (i, h) in heights.iter().enumerate().skip(from + 1) {
            if leading <= edge + h / 2.0 {
                break;
            }
            edge += h;
            target = i;
        }
    } else {
        let leading = top + dy;
        let mut edge = top;
        for (i, h) in heights[..from].iter().enumerate().rev() {
            if leading >= edge - h / 2.0 {
                break;
            }
            edge -= h;
            target = i;
        }
    }
    target
}

/// `dy` kept so that the row `from` stays inside the list.
fn clamp_to_list(from: usize, dy: f64, heights: &[f64]) -> f64 {
    let above: f64 = heights.iter().take(from).sum();
    let below: f64 = heights.iter().skip(from + 1).sum();
    dy.clamp(-above, below)
}

/// By how far the row `i` makes room while the row `from`, `height` high, hovers over `to`.
fn shift_of(i: usize, from: usize, to: usize, height: f64) -> f64 {
    if i > from && i <= to {
        -height
    } else if i < from && i >= to {
        height
    } else {
        0.0
    }
}

/// How far the page scrolls in this frame: the finger is at `y`, has moved `moved` px since the
/// drag began, and the list and the visible area span these heights.
fn scroll_step(y: f64, moved: f64, list: (f64, f64), view: (f64, f64)) -> f64 {
    let near_bottom = y - (view.1 - EDGE_PX);
    let near_top = view.0 + EDGE_PX - y;
    if near_bottom > 0.0 && moved > TOWARD_PX && list.1 > view.1 {
        (near_bottom / EDGE_PX).min(1.0) * SPEED_PX
    } else if near_top > 0.0 && moved < -TOWARD_PX && list.0 < view.0 {
        -(near_top / EDGE_PX).min(1.0) * SPEED_PX
    } else {
        0.0
    }
}

/// A drag in progress.
struct Drag {
    pointer_id: i32,
    from: usize,
    to: usize,
    heights: Vec<f64>,
    items: Vec<web_sys::HtmlElement>,
    label: String,
    /// The finger now, and at the start: from the left and from the top of the screen.
    x: f64,
    y: f64,
    start_y: f64,
    /// The start measured from the top of the list, which moves when the page scrolls.
    start_in_list: f64,
}

#[derive(Clone, Copy)]
struct List {
    node: NodeRef<leptos::html::Div>,
    drag: StoredValue<Option<Drag>, LocalStorage>,
    said: RwSignal<String>,
    on_move: Callback<(usize, usize)>,
}

/// The items of the list, in their order.
fn items_of(list: &web_sys::Element) -> Vec<web_sys::HtmlElement> {
    let children = list.children();
    (0..children.length())
        .filter_map(|i| children.item(i))
        .filter(|e| e.class_list().contains("pu-reorder-item"))
        .filter_map(|e| e.dyn_into().ok())
        .collect()
}

/// The item `node` is in, and its place in the list.
fn item_index(node: &web_sys::Element, items: &[web_sys::HtmlElement]) -> Option<usize> {
    let item = node.closest(".pu-reorder-item").ok().flatten()?;
    items.iter().position(|i| ***i == *item)
}

fn set_offset(item: &web_sys::HtmlElement, y: f64) {
    let style = item.style();
    let _ = if y == 0.0 {
        style.remove_property("transform").map(|_| ())
    } else {
        style.set_property("transform", &format!("translateY({y}px)"))
    };
}

/// The page that scrolls around the list, and the part of the screen it shows above the bar.
fn visible(list: &web_sys::Element) -> Option<(web_sys::Element, (f64, f64))> {
    let page = list.closest(".pu-page-scroll").ok().flatten()?;
    let top = page.get_bounding_client_rect().top();
    let height = window().inner_height().ok().and_then(|h| h.as_f64())?;
    let reserve = document()
        .document_element()
        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        .and_then(|e| e.style().get_property_value("--pu-bar-reserve").ok())
        .and_then(|v| v.trim().trim_end_matches("px").parse::<f64>().ok())
        .unwrap_or_default();
    Some((page, (top, height - reserve)))
}

impl List {
    /// Puts the rows where the finger is now.
    fn follow(&self) {
        let Some(node) = self.node.get_untracked() else {
            return;
        };
        let rect = node.get_bounding_client_rect();
        self.drag.try_update_value(|drag| {
            let Some(d) = drag else {
                return;
            };
            // Above or below the list the row waits at its end: with the page scrolling along,
            // the finger is often past it.
            let outside = d.x < rect.left() - LEAVE_PX || d.x > rect.right() + LEAVE_PX;
            let dy = if outside {
                0.0
            } else {
                clamp_to_list(d.from, d.y - rect.top() - d.start_in_list, &d.heights)
            };
            d.to = target_index(d.from, dy, &d.heights);
            for (i, item) in d.items.iter().enumerate() {
                let y = if i == d.from {
                    dy
                } else {
                    shift_of(i, d.from, d.to, d.heights[d.from])
                };
                set_offset(item, y);
            }
        });
    }

    /// Scrolls the page along, once per frame, for as long as the drag lasts.
    fn scroll_along(self, pointer_id: i32) {
        request_animation_frame(move || {
            let Some(node) = self.node.try_get_untracked().flatten() else {
                return;
            };
            let finger = self.drag.try_with_value(|d| {
                d.as_ref()
                    .filter(|d| d.pointer_id == pointer_id)
                    .map(|d| (d.y, d.y - d.start_y))
            });
            let Some(Some((y, moved))) = finger else {
                return;
            };
            if let Some((page, view)) = visible(&node) {
                let rect = node.get_bounding_client_rect();
                let step = scroll_step(y, moved, (rect.top(), rect.bottom()), view);
                if step != 0.0 {
                    page.set_scroll_top(page.scroll_top() + step.round() as i32);
                    self.follow();
                }
            }
            self.scroll_along(pointer_id);
        });
    }

    /// Ends the drag of `pointer_id`. With `drop`, the row stays where it is now.
    fn finish(&self, pointer_id: i32, drop: bool) {
        let taken = self
            .drag
            .try_update_value(|d| d.take_if(|d| d.pointer_id == pointer_id));
        let Some(Some(d)) = taken else {
            return;
        };
        if let Some(node) = self.node.get_untracked() {
            let _ = node.class_list().remove_1("pu-reorder-dragging");
        }
        for item in &d.items {
            set_offset(item, 0.0);
            let _ = item.class_list().remove_1("pu-reorder-lifted");
        }
        if drop && d.to != d.from {
            self.moved(&d.label, d.from, d.to, d.items.len());
        }
    }

    fn moved(&self, label: &str, from: usize, to: usize, count: usize) {
        self.said.set(format!("{label}, {} of {count}", to + 1));
        self.on_move.run((from, to));
    }
}

/// A list of `ReorderItem`s whose order can be changed. `on_move(from, to)` is called when the row
/// at `from` should end up at index `to`.
#[component]
pub fn ReorderList(on_move: Callback<(usize, usize)>, children: Children) -> impl IntoView {
    let list = List {
        node: NodeRef::new(),
        drag: StoredValue::new_local(None),
        said: RwSignal::new(String::new()),
        on_move,
    };
    provide_context(list);
    view! {
        <div class="pu-reorder" node_ref=list.node>
            {children()}
            <span class="pu-reorder-said" aria-live="polite">
                {move || list.said.get()}
            </span>
        </div>
    }
}

/// One row of a `ReorderList`, with whatever is in it.
#[component]
pub fn ReorderItem(children: Children) -> impl IntoView {
    view! { <div class="pu-reorder-item">{children()}</div> }
}

/// A row with a handle at its right end. `label` names the row for screen readers. With
/// `handle=false` there is nothing to reorder and only the children are shown.
#[component]
pub fn ReorderRow(
    #[prop(into)] label: String,
    #[prop(default = true)] handle: bool,
    children: Children,
) -> impl IntoView {
    let handle = handle.then(|| view! { <Handle label=label /> });
    view! { <div class="pu-reorder-row">{children()} {handle}</div> }
}

#[component]
fn Handle(label: String) -> impl IntoView {
    let list = expect_context::<List>();
    let name = format!("Move {label}");
    let label = StoredValue::new(label);

    let on_down = move |ev: web_sys::PointerEvent| {
        // The row around the handle must not read this touch as its own.
        ev.stop_propagation();
        if !ev.is_primary() || list.drag.with_value(Option::is_some) {
            return;
        }
        let (Some(node), Some(handle)) = (
            list.node.get_untracked(),
            ev.current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok()),
        ) else {
            return;
        };
        let items = items_of(&node);
        let Some(from) = item_index(&handle, &items) else {
            return;
        };
        ev.prevent_default();
        let _ = handle.set_pointer_capture(ev.pointer_id());
        let _ = node.class_list().add_1("pu-reorder-dragging");
        let _ = items[from].class_list().add_1("pu-reorder-lifted");
        let heights = items
            .iter()
            .map(|i| i.get_bounding_client_rect().height())
            .collect();
        let y = f64::from(ev.client_y());
        list.drag.set_value(Some(Drag {
            pointer_id: ev.pointer_id(),
            from,
            to: from,
            heights,
            items,
            label: label.get_value(),
            x: f64::from(ev.client_x()),
            y,
            start_y: y,
            start_in_list: y - node.get_bounding_client_rect().top(),
        }));
        list.scroll_along(ev.pointer_id());
    };
    let on_drag = move |ev: web_sys::PointerEvent| {
        let mine = list.drag.try_update_value(|d| {
            let d = d.as_mut().filter(|d| d.pointer_id == ev.pointer_id())?;
            d.x = f64::from(ev.client_x());
            d.y = f64::from(ev.client_y());
            Some(())
        });
        if mine.flatten().is_some() {
            ev.prevent_default();
            list.follow();
        }
    };
    let on_up = move |ev: web_sys::PointerEvent| list.finish(ev.pointer_id(), true);
    let on_cancel = move |ev: web_sys::PointerEvent| list.finish(ev.pointer_id(), false);

    let on_key = move |ev: web_sys::KeyboardEvent| {
        let step: isize = match ev.key().as_str() {
            "ArrowUp" => -1,
            "ArrowDown" => 1,
            _ => return,
        };
        ev.prevent_default();
        let (Some(node), Some(handle)) = (
            list.node.get_untracked(),
            ev.current_target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok()),
        ) else {
            return;
        };
        let items = items_of(&node);
        let Some(from) = item_index(&handle, &items) else {
            return;
        };
        let Some(to) = from.checked_add_signed(step).filter(|to| *to < items.len()) else {
            return;
        };
        list.moved(&label.get_value(), from, to, items.len());
        // The rows are drawn anew; the focus follows the moved one.
        request_animation_frame(move || {
            let Some(node) = list.node.try_get_untracked().flatten() else {
                return;
            };
            let handle = items_of(&node)
                .get(to)
                .and_then(|i| i.query_selector(".pu-reorder-handle").ok().flatten())
                .and_then(|h| h.dyn_into::<web_sys::HtmlElement>().ok());
            if let Some(handle) = handle {
                let _ = handle.focus();
            }
        });
    };

    view! {
        <button
            type="button"
            class="pu-reorder-handle"
            aria-label=name
            on:pointerdown=on_down
            on:pointermove=on_drag
            on:pointerup=on_up
            on:pointercancel=on_cancel
            on:keydown=on_key
        >
            <span aria-hidden="true">"\u{2261}"</span>
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVEN: [f64; 4] = [56.0; 4];
    const UNEVEN: [f64; 4] = [56.0, 200.0, 56.0, 96.0];

    #[test]
    fn a_row_passes_another_at_its_middle() {
        assert_eq!(target_index(0, 0.0, &EVEN), 0);
        assert_eq!(target_index(0, 28.0, &EVEN), 0);
        assert_eq!(target_index(0, 29.0, &EVEN), 1);
        assert_eq!(target_index(0, 85.0, &EVEN), 2);
        assert_eq!(target_index(3, -29.0, &EVEN), 2);
        assert_eq!(target_index(3, -1000.0, &EVEN), 0);
        assert_eq!(target_index(1, 1000.0, &EVEN), 3);
    }

    #[test]
    fn rows_of_different_height_land_where_they_are_dropped() {
        // Down over a tall row: only past its middle.
        assert_eq!(target_index(0, 100.0, &UNEVEN), 0);
        assert_eq!(target_index(0, 101.0, &UNEVEN), 1);
        // Up over a tall row.
        assert_eq!(target_index(2, -100.0, &UNEVEN), 2);
        assert_eq!(target_index(2, -101.0, &UNEVEN), 1);
    }

    #[test]
    fn every_row_reaches_both_ends_while_it_stays_in_the_list() {
        for from in 0..UNEVEN.len() {
            let top = clamp_to_list(from, -10_000.0, &UNEVEN);
            let bottom = clamp_to_list(from, 10_000.0, &UNEVEN);
            assert_eq!(target_index(from, top, &UNEVEN), 0, "from {from}");
            assert_eq!(target_index(from, bottom, &UNEVEN), 3, "from {from}");
        }
    }

    #[test]
    fn an_unknown_row_stays() {
        assert_eq!(target_index(7, 100.0, &EVEN), 7);
    }

    #[test]
    fn the_rows_between_make_room() {
        let shifts = |from, to| [0, 1, 2, 3].map(|i| shift_of(i, from, to, 10.0));
        assert_eq!(shifts(0, 2), [0.0, -10.0, -10.0, 0.0]);
        assert_eq!(shifts(3, 1), [0.0, 10.0, 10.0, 0.0]);
        assert_eq!(shifts(2, 2), [0.0; 4]);
    }

    #[test]
    fn the_page_scrolls_only_toward_hidden_rows() {
        let view = (0.0, 700.0);
        let long = (-200.0, 900.0);
        assert_eq!(scroll_step(400.0, 100.0, long, view), 0.0);
        assert_eq!(scroll_step(700.0, 100.0, long, view), SPEED_PX);
        assert_eq!(scroll_step(0.0, -100.0, long, view), -SPEED_PX);
        // Held where it was picked up, or moving away from the edge.
        assert_eq!(scroll_step(690.0, 0.0, long, view), 0.0);
        assert_eq!(scroll_step(690.0, -40.0, long, view), 0.0);
        // Nothing hidden below.
        assert_eq!(scroll_step(690.0, 100.0, (100.0, 600.0), view), 0.0);
    }

    #[test]
    fn the_handle_takes_the_touch_and_motion_is_optional() {
        assert!(CSS.contains("touch-action: none"));
        assert!(CSS.contains("min-width: 48px"));
        let guard = CSS.find("prefers-reduced-motion: no-preference").unwrap();
        assert!(CSS.find("transition: transform").unwrap() > guard);
    }
}
