# 0303 – UI: workout dock with steppers, rest bar and set list

| Field | Value |
| --- | --- |
| Issue | #303 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0256](0256-ui-progress-ring-and-segment-bar.md), [0302](0302-ui-tab-bar-sheet-badges.md) |

## Goal

One panel at the bottom of the screen, in reach of the thumb, that holds the numbers and the one main button and never scrolls away.

## Design

In `pumpen-ui`, no domain words:

- **`Dock`** (`dock.rs`): a raised panel fixed at the bottom with slots `top`, `children`, `side` (a small button) and `primary` (one large button that takes the rest of the row). The button row is always the last one, so the primary button stays at the same place on the screen whatever else the dock shows; the dock grows upwards. It reports its height as `--pu-bar-reserve`. When its content is higher than 60 % of the screen (large UI sizes), it scrolls inside, and the primary button stays visible.
- **`Stepper`** in `input.rs`: minus, a large number with its unit below, plus. Two fit side by side at 390 px and 100 %; at large sizes they stack. Buttons are at least 52 × 64 px. Holding a button repeats the step after 400 ms, then every 90 ms. A tap on the number opens it for typing, with the same `on_edit` and error rules as `ValueField`.
- **`TimeBar`** in `feedback.rs`: remaining time in large tabular digits, a bar that empties, and up to two small buttons. When the time is over it shows the given "done" text in the success color. It has the same screen-reader text as `ProgressRing`.
- **`SetList`** in `display.rs`: rows with a mark (done, current, open), a main text and a quiet text on the right. A **whole row** is the button when it has an action, not only its number.
- **`PersonChips`** in `avatar.rs`: a row of avatars with a name and a caption. A tap selects. The selected one has a ring and `aria-pressed`. It scrolls sideways when there are many.

## Acceptance criteria

1. **Given** 390 × 844 at 100 %, **when** a `Dock` with `TimeBar`, two steppers and buttons is shown, **then** it is at most 260 px high and the primary button is at least 200 px wide and 60 px high. Check: browser
2. **Given** 200 %, **then** the primary button is fully visible and the steppers are reachable. Check: browser
3. **Given** a pressed plus button, **when** it is held for 2 seconds, **then** the value moves by about 18 steps and stops on release, on leaving the button and at the end of the list. Check: test of the repeat rule and browser
4. **Given** a tap on the number, **then** the keyboard opens and a typed value is taken as in `ValueField`. Check: browser
5. **Given** a `SetList` row with an action, **when** its text on the right is tapped, **then** the action runs. Check: browser
6. **Given** a dock whose `top` appears and goes away, **then** the primary button does not move by a pixel. Check: browser
7. **Given** long weights such as "102.5", **then** they fit without breaking. Check: browser

## Out of scope

- Removing `ProgressRing`, `Carousel` or `BottomBar`; other screens and the magic button styles use them.

## Deviations

- A tap on a stepper button steps on release, not on press, so that a scroll that starts on it changes nothing. A hold steps first after 400 ms: 18 steps in 2 s.
- `Stepper` takes the same list and callbacks as `ValueField`. It has no swipe.
- Numbers of more than 5 characters, such as "107.25", are drawn smaller.
- The avatar entry of `PersonChips` is called `AvatarChip`, the prop `chips`.
- `TimeBar` takes the share that is left, and keeps its buttons when the time is over.
