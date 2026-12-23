# 0325 – Remove the magic button navigation

| Field | Value |
| --- | --- |
| Issue | #325 |
| Related | [ADR 0014](../adr/0014-remove-the-magic-button.md), [0107](0107-settings-navigation-style.md), [0206](0206-workout-follows-navigation-setting.md) |

## Goal

There is one way to move through the app. The code and the setting of the magic button are gone.

## Context

`NavStyle` has Bar (default), FloatingHeld and FloatingInstant. It is read in `app.rs`, `state.rs`, `settings.rs`, `start.rs` and `screens/workout/`. `MagicButton` and `Carousel` in `pumpen-ui` are used only by the two floating styles. `HoldTime` of a person is used only by them, too.

## Design

- **Settings:** the row "Navigation" and its page are removed.
- **Screens:** the workout, the Start screen and the app shell keep only the path of the bar style. The screens look exactly as they do today with the bar.
- **`nav.rs`:** `use_moves`, `moves`, `on_move` and `MoveSpec` are removed. `use_bar`, `use_next` and the leave guard stay.
- **`pumpen-ui`:** `magic_button.rs`, `carousel.rs`, the `floating` prop of `Dock` and the drag part of `gesture.rs` (`DragConfig`, `DragState`, `DragFrame`, `Outcome`) are removed. `classify`, `classify_swipe` and `edge_blocked` stay for `SwipeRow` and `ValueField`.
- **Core:** `NavStyle`, `AppSettings::nav_style`, `HoldTime` and `Person::hold_time` are removed. Old records and backups still have the fields; they are ignored. The format version stays 3.
- **Dead code:** whatever is then unused goes as well (CSS, texts, icons, props such as `MenuRow` `wrap`). `cargo clippy` with `-D warnings` does not find unused public items, so search for each removed name.
- **Documents:** rewrite the "UI" section of `AGENTS.md` to the one navigation and drop "Being changed by"; the overview and the Definition of Done where they name the magic button. Old specs and ADRs stay as history; 0009 and 0012 get their status line with this spec's PR.

## Acceptance criteria

1. **Given** settings with `"nav_style": "floating_held"` and a person with `"hold_time": 3500`, **when** they are loaded, **then** both load and everything else in them is kept. Check: test
2. **Given** a backup made before this task, **then** it imports. Check: test and browser
3. **Given** a phone that was set to a floating button, **when** the app opens after the update, **then** the bar, the tab bar and the dock are shown and a running workout continues. Check: browser
4. **Given** the bar style before and after, **then** screenshots of Today, Start, Plans, the plan editor, the workout (set, rest, two people) and Settings are the same at 100 % and 200 %, apart from the removed row. Check: browser
5. **Given** the workspace, **then** `grep -ri "magic\|NavStyle\|hold_time\|carousel"` over `crates/` finds nothing but the test of criterion 1. Check: command, in the PR
6. The PR names the lines removed and the size of the wasm file before and after. Check: PR text

## Out of scope

- A question or a notice for phones that used the magic button.
- Swiping rows and values.

## Deviations

- Pages without a bar (first start, loading) no longer keep 9.5rem free at the bottom for the button; only the home indicator area stays free.
- Also removed as unused: `Direction::opposite`, `Direction::is_horizontal`, `Nav::can_back`, `Ctx::up` and the workout's `at_end` with its test.
- Quality goal 2 in the overview ("swipe-based navigation") does not name the magic button and stays; the owner may want to reword it.
