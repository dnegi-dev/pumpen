# 0302 – UI: tab bar, bottom sheet, badges, reward colors and toast with undo

| Field | Value |
| --- | --- |
| Issue | #302 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0073](0073-ui-design-tokens-and-theme.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

The generic parts the new screens are made of. Nothing in the app looks different after this task except the new color tokens being available.

## Design

All in `pumpen-ui`, no domain words, CSS in the module's `CSS` constant. New modules are registered in `lib.rs` and `style.rs` by this task.

- **Tokens** in `layout.rs`: `--pu-success`, `--pu-success-tint`, `--pu-success-fg` (green, "done"), `--pu-reward`, `--pu-reward-tint` (amber, "new best"), each as `light-dark(...)`. Blue stays the color of actions only. Six tint pairs `--pu-tag-1` to `--pu-tag-6` with their text colors for badges. Every text and background pair has a contrast of at least 4.5 : 1 in both modes.
- **`TabBar`** (`tab_bar.rs`): 3 to 5 tabs, each an icon above a label of at least 0.8125 rem, the current one marked by color, weight and `aria-current="page"`. Fixed at the bottom, clear of the safe area, targets at least 48 px high. It reports its height as `--pu-bar-reserve`, as `BottomBar` does.
- **`Sheet`** (`sheet.rs`): a dialog that comes from the bottom, at most 88 % high, scrolls inside, has a title and a "Close" button. A tap beside it, Escape or Close closes it. Focus moves in and returns. An optional footer stays visible while the content scrolls.
- **`Badge`** (`badge.rs`): a rounded square with 1 or 2 letters or an icon in one of the six tints.
- **`GoalRing`** in `feedback.rs`: a ring for `value` of `target` with a check mark once reached. It grows in once; with `prefers-reduced-motion` it is just there.
- **`WeekStrip`** in `display.rs`: seven days with letter, number, "done" (filled, check mark) and "today" (outline). One text for screen readers.
- **`Toast`**: an optional action (`action_label`, `on_action`), shown for 5 seconds then, and a tone `Reward`. It sits directly above the bar or dock, in reach of the thumb, and covers neither of them (the prototype shows it at the top; this spec counts).
- **`ButtonVariant::Tonal`** (tinted, for the second choice) and a `large` size (60 px high, bold).
- **Icons:** Home, Chart, More, Person, Star, Undo.

## Acceptance criteria

1. **Given** 390 px and 50, 100 and 200 % UI size, **when** each component is shown, **then** nothing is clipped, no word breaks and the page does not scroll sideways. Check: browser
2. **Given** light and dark, **then** the contrast of all new token pairs is at least 4.5 : 1. Check: test that computes it from the hex values
3. **Given** a `Sheet`, **when** Escape, Close or the area beside it is used, **then** it closes and the focus is back on the button that opened it. Check: browser
4. **Given** a toast with an action, **when** it is tapped within 5 seconds, **then** the action runs once and the toast is gone. Check: browser
5. **Given** `prefers-reduced-motion`, **then** `GoalRing` and `Sheet` do not move. Check: browser
6. Each new component has a CSS or render test like the existing ones. Check: test

## Out of scope

- Using the components in screens.
- Pictures of exercises or bodies.

## Deviations

- `ButtonVariant::Tonal` existed already; only the `large` size is new.
- The light `--pu-reward` is `#805300`, a little darker than the prototype's amber.
- A sheet lies above the bar and the magic button but below the toast, so that a toast raised from inside a sheet is seen.
- `Sheet` ignores Escape while a `Dialog` lies above it.
- Tabs that do not fit side by side wrap to a second row (seen only with 5 tabs at 200 %).
- A done day of `WeekStrip` shows the check mark in place of its number, as in the prototype.
