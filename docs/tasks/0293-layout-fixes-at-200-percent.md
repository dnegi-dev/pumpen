# 0293 – Four layout fixes at 200 % UI size

| Field | Value |
| --- | --- |
| Issue | #293, also closes #294, #295 and #296 |
| Related | [0221](0221-backup-reminder-and-font-sizes.md), [0222](0222-scroll-hint-and-full-screen.md), [0242](0242-bar-buttons-wrap-at-large-sizes.md), [0284](0284-continue-workout-tile.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

At 200 % UI size on a 390 px wide screen nothing runs over the screen edge, no page scrolls sideways, and no label breaks in the middle of a word. The four places below are fixed in one change because they are all small CSS or layout changes in `pumpen-ui` and two screens.

## Context

Found by workers while checking other tasks, each in Chromium at 390 x 844:

- **#293:** the hero tile on Home reads "Continue workout" while a workout runs (task 0284). At 200 % the label wraps to two lines. The style is in `.pu-tile-wide` in `crates/pumpen-ui/src/icon.rs`. This task **amends criterion 7 of 0284**: the label may use two lines, as long as it is centred, whole words stay together and nothing is clipped.
- **#294:** the "Export" button of `ReminderBanner` (`screens/reminder.rs`, `.pu-banner` in `crates/pumpen-ui/src/feedback.rs`) runs over the right edge. The banner is one non-wrapping row.
- **#295:** the photo button in the first-start wizard (`PhotoField` in `screens/person_form.rs`, `FileInput` and `.pu-file-label` in `crates/pumpen-ui/src/input.rs`) is left-aligned and breaks over four lines.
- **#296:** in the plan step "Order and remove" (`screens/plan.rs`) each row carries Up, Down and Remove in `ListItem`'s trailing area (`.pu-list-trailing` in `text.rs`). The three buttons do not fit and the page scrolls sideways. The row keeps its three buttons; the swipe from 0287 is an addition.
- UI rules: every element is a `pumpen-ui` component with no domain words, styling in the module's `CSS` constant, screens use no HTML tags in `view!`. Do not edit `lib.rs` or `style.rs`.

## Acceptance criteria

1. **Given** a running workout and 200 % UI size, **when** Home is shown, **then** the tile "Continue workout" is whole, centred, on at most two lines and not clipped; at 100 % and below it looks as before. Check: browser at 390 px
2. **Given** the backup reminder is shown at 200 %, **when** the banner is rendered, **then** the message and "Export" are fully on the screen: the button moves under the message when the row is too narrow, and is at least the touch size. Check: browser
3. **Given** the first-start wizard at 200 %, **when** the step with the photo button is shown, **then** the label is centred, uses at most two lines and the button is not wider than the page. Check: browser
4. **Given** the plan step "Order and remove" at 200 %, **when** a row has Up, Down and Remove, **then** the three buttons wrap onto a second line inside the row, all are fully visible and the page does not scroll sideways. Check: browser
5. **Given** 50 %, 70 % and 100 % UI size, **when** the four places are shown, **then** they look and work as before (one row, no extra gaps). Check: browser
6. **Given** light and dark mode, **when** the four places are shown at 200 %, **then** they are readable in both. Check: browser
7. Each CSS change has a test in its module that checks for the rule, as the other `CSS` tests do. Check: test
8. 0284 gets a line in its Deviations section that criterion 7 was changed by this task. Check: review

## Out of scope

- Other places that may break at 200 %; add an issue for each one found.
- Changes to the sizes themselves (0244) or to the bottom bar (0242, done).
- A new component. Fix the existing ones.

## Deviations

- Criterion 3: at 200 % the label "Take or choose a photo (optional)" needs four lines at the button's font size, so two lines are not reachable by CSS alone. The label text in `PhotoField` is now "Add a photo (optional)" (two lines, centred, whole words). The button still offers the camera and the gallery.
- Criterion 4: at 200 % the three buttons do not fit two per line (Up 119, Down 175, Remove 220 px against about 294 px of row), so they stack right-aligned on three lines inside the row. All are fully visible and the page does not scroll sideways. The fix is in `text.rs` (`.pu-list-item` and `.pu-list-trailing` wrap, and a `Row` inside the trailing area wraps).
