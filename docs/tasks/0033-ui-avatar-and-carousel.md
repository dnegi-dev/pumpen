# 0033 – Avatar and Carousel components: turn by swipe, add/remove by held swipe

| Field | Value |
| --- | --- |
| Issue | #33 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

A row of avatars where the middle one is large and the neighbours smaller and tilted; swiping sideways turns it, and swiping an avatar down or up (held to confirm) reports an add or remove.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md), [#20](./0020-ui-gesture-engine.md). Start only when these are merged.
- **Files you own:** `pumpen-ui/src/avatar.rs`, `pumpen-ui/src/carousel.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), "The avatar carousel". The component is generic: items, a selected index, and callbacks. Which avatars are in color (today's group) is a prop of each item, not a domain concept.
- Turning changes no data, so it needs no hold and uses `classify_swipe`. Swipe down and swipe up on an avatar need the hold and use `DragState` with `allowed = [Up, Down]`. Both from `gesture.rs`.
- Edge guard of 48 px applies. The avatar with no photo shows initials on its color.
- The tint of the screen in the active person's color is the layout task's `Tint`, not this component.

## Contract

- `Avatar(image: Option<String>, initials: String, color: String, size: AvatarSize, dimmed: bool)`: a round image, or the initials on the color; `dimmed` greys it out.
- `Carousel(items: Signal<Vec<CarouselItem { key: String, image: Option<String>, initials: String, color: String, dimmed: bool }>>, selected: RwSignal<usize>, hold_ms: Signal<u32>, on_swipe_down: Callback<usize>, on_swipe_up: Callback<usize>)`.
- The selected item is large in the middle, neighbours are smaller and tilted toward the sides. Swiping left or right changes `selected` by one (clamped, no wrap). Dragging the selected avatar down or up shows the hold ring on it; on lift with a full ring the matching callback gets the index, otherwise the avatar snaps back.

## Acceptance criteria

1. **Given** a carousel with 4 items and the second selected, **when** swiped left and right, **then** `selected` becomes 2 and 0 (clamped at the ends). Check: phone
2. **Given** an avatar dragged down and held until the ring is full, **when** lifted, **then** `on_swipe_down(index)` is called once. Check: phone
3. **Given** an avatar dragged up and lifted before the ring is full, **when** released, **then** no callback; the avatar snaps back. Check: phone
4. **Given** an `Avatar` without an image, **when** shown, **then** the initials appear on the given color; with `dimmed` it is greyed. Check: phone
5. **Given** a swipe that starts within 48 px of the edge, **when** it begins, **then** it is ignored. Check: phone
6. **Given** `items` changes while mounted, **when** an item is added, **then** the carousel updates without losing `selected`. Check: phone

## Out of scope

- Who is in the group and what add or remove means (screens).
- Switching order after a set (core logging task).
- The screen tint.

## Deviations

- `Avatar` also has a small `AvatarSize` enum (`Small` 40 px, `Medium` 64 px, `Large` 96 px); the carousel draws every item as `Large` and scales the neighbours with CSS.
- `Avatar.image` is a plain `Option<String>` prop (pass `None` or `Some(src)`), not `Into`.
- When `items` changes, the carousel keeps the same item selected by its `key` (it moves `selected` if the item's index shifts) and clamps `selected` if that item is gone. The spec only asked that `selected` is not lost.
- Only the selected avatar can be dragged down or up; neighbours are not draggable.
- Added the `Performance` web-sys feature to `crates/pumpen-ui/Cargo.toml` for the timestamps the gesture engine needs.
