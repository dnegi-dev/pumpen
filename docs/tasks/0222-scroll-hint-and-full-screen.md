# 0222 – Scroll hint on scrollable pages; Home and workout use the whole screen

| Field | Value |
| --- | --- |
| Issue | #222 |
| Related | [0010 ADR](../adr/0010-generic-ui-components-in-pumpen-ui.md), [0009 ADR](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [0012 ADR](../adr/0012-tap-bar-outside-the-workout.md), [0221](0221-backup-reminder-and-font-sizes.md) |

## Goal

A page that scrolls shows that it does, so nothing important hides below the fold unnoticed. Home and the workout always fill the whole screen, with no empty band and no dead area.

## Context

`Page` in `pumpen-ui/src/layout.rs` is the screen shell. With `scroll=true` it gets `overflow-y: auto` (class `pu-page-scroll`), but nothing shows that there is more below, and mobile browsers hide scrollbars. Settings, Home and the workout all use `Page scroll=true`. The page has a minimum height of the viewport (`100dvh`), a reserve at the bottom for the magic button or the bar, and safe-area padding.

## Design

- **Scroll hint, in `Page` only (generic, no domain words):** when the content is taller than the page, a soft fade at the edge where more content is hidden: at the bottom until the end is reached, at the top once scrolled away from the start. It disappears when everything fits. It sits above the bottom reserve, never over the magic button or the bar, and does not catch taps. A thin scrollbar is also kept visible where the browser allows it. The mechanism (CSS scroll shadows or a small scroll listener) is the implementer's choice; styling stays in the `CSS` const.
- **Reduced motion and dark mode:** the fade uses the page background color, so it works in light and dark.
- **Whole screen:** Home and the workout fill the viewport height. The content is laid out from top to bottom across the full height, and the lower area is not left empty: on Home the tile grid takes the space left over, and in the workout the avatar carousel or main area does. Nothing is limited to a narrow centered column on a phone. When the content is taller than the screen (large font), the page scrolls and shows the hint above.
- No domain words in `pumpen-ui`; the screens in `pumpen-web` only combine components.

## Acceptance criteria

1. **Given** a scrollable page taller than the screen (Settings), **when** it opens, **then** a fade shows at the bottom and goes away at the end. Check: phone
2. **Given** a page that fits, **when** it opens, **then** there is no fade. Check: phone
3. **Given** a scrolled page, **when** it is not at its start, **then** a fade shows at the top. Check: phone
4. **Given** the hint, **when** the owner taps or drags through it, **then** the content below reacts and the magic button or the bar stays reachable. Check: phone
5. **Given** a normal font size, **when** Home opens, **then** the tiles fill the screen down to the bottom reserve and no empty band is left. Check: phone
6. **Given** a normal font size, **when** the workout opens, **then** its content fills the screen, the same way. Check: phone
7. **Given** the largest font size ([0221](0221-backup-reminder-and-font-sizes.md)), **when** Home or the workout opens, **then** the page scrolls and shows the hint. Check: phone
8. **Given** dark mode, **when** the hint shows, **then** it blends with the background. Check: phone

## Out of scope

- Changing which screens scroll.
- Pull to refresh or a "scroll to top" button.
- The other navigation styles, beyond keeping the bottom reserve as it is.

## Deviations

- `Page` with `scroll=true` is now exactly one screen high (`100dvh`) and scrolls inside. Before, it only had a minimum height, so the whole document scrolled and a hint inside the page could not work. The fade is two fixed elements next to the page, switched by a scroll listener plus `ResizeObserver` and `MutationObserver` (new `web-sys` features, no new crate).
- Home: `Tile` padding and gaps are smaller (padding 12 px instead of 16 px, grid gap 12 px), so that Home fits 390x844 at 100 % without scrolling. `TileGrid` takes the free height and stretches its rows.
- Workout: a `Spacer` before "Finish workout" pushes the button to the bottom of the screen; the main area otherwise keeps its content-sized layout.
- At 200 % the bar buttons (Back, Start set, Next exercise) are still clipped on a 390 px phone; not changed here.
