# 0092 – Bottom Back/Next bar on all screens except the workout

| Field | Value |
| --- | --- |
| Issue | #92 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [#37](0037-web-app-shell-and-navigation.md) |

## Goal

The round magic button is only for the workout itself. Everywhere else (Home, first start, identify, machine, start workout, plans, backup and all later screens) a fixed bar at the bottom with a Back and a Next button works with a plain tap and reacts at once.

## Context

- **Release:** wave 9 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#90](0090-identify-take-or-choose-photo.md) and [#91](0091-first-start-gym-address.md), which edit `identify.rs` and `first_start.rs`. Start after both are merged.
- **Files you own:** a new `pumpen-ui/src/bottom_bar.rs` (one line each in `lib.rs` and `style.rs`), `pumpen-web/src/app.rs`, `nav.rs`, and the screens that today register magic-button moves or call `use_back_move`. Edit every screen only for that.
- Today `app.rs` shows the `MagicButton` over every screen; screens register moves through `nav.rs` (`moves()`, `use_back_move`). Held moves that change data (ADR 0009) are used for "Next" in wizards and for confirming.
- **This changes [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md).** The owner decided: outside the workout, buttons react to a tap. Write ADR 0012 "Tap bar outside the workout" that supersedes ADR 0009 for every screen but the workout, mark ADR 0009 as partly superseded, and update the Gestures line in [AGENTS.md](../../AGENTS.md): the held move and the 48 px edge rule now apply to the workout only.
- **Safety replaces the hold:** an action that deletes or overwrites data outside the workout (delete a plan, remove a machine setting, restore a backup) asks first in a `Dialog` with a clear "Delete" and "Cancel", and the confirming button is the second tap. Saving and moving on do not ask. List every such action in the PR.
- The `Dialog` layer is above the bar. Keep the bar clear of the system's home indicator with the safe-area inset, and give pages bottom space for it (the magic-button reserve token from [#73](0073-ui-design-tokens-and-theme.md) is reused or renamed).

## Contract

- `BottomBar` (generic, no domain words): props `back: Option<BarAction>` and `next: Option<BarAction>`, where `BarAction` has a `label`, `enabled: Signal<bool>` and `on_press`. A hidden side leaves its half empty. Each button is at least 56 px high and full half-width on a phone; Next is the primary (filled) style.
- `nav.rs` exposes a way for a screen to set its bar (for example `use_bar(back, next)`), cleared automatically when the screen unmounts. Default for a screen that sets nothing: Back goes back in history (hidden on Home), Next hidden.
- `app.rs` shows the `MagicButton` only while the current screen is `Screen::Workout`, and the `BottomBar` otherwise. The workout screen is unchanged.
- First start: Back and Next replace the held Right move; Next on the last step says "Finish". The identify, machine, start, plan and backup screens map their former moves to Back and Next the same way, with Next labelled by what it does ("Save", "Start", "Next", "Finish").

## Acceptance criteria

1. **Given** any screen except the workout, **when** it is shown, **then** the magic button is not there and the bar is. Check: phone
2. **Given** the bar, **when** Back or Next is tapped, **then** it reacts at once with no hold. Check: phone
3. **Given** the workout screen, **when** it is shown, **then** it works exactly as before, including the held moves and the avatar carousel. Check: phone
4. **Given** the first start, **when** all steps are done with Next, **then** the person and the gym are saved and Home opens, as before. Check: phone
5. **Given** an action that deletes or overwrites data, **when** its button is tapped, **then** a dialog asks first and nothing changes on Cancel. Check: phone
6. **Given** a long page, **when** scrolled to the end, **then** the last content is not hidden behind the bar. Check: phone
7. **Given** a phone with a home indicator, **when** the bar is shown, **then** the buttons are not under the indicator. Check: phone
8. **Given** `pumpen-ui`, **when** `bottom_bar.rs` is searched for domain words, **then** none are found. Check: review
9. **Given** ADR 0012 and the AGENTS.md line, **when** read, **then** they state the new rule. Check: review

## Out of scope

- Changing the workout screen, the avatar carousel or the magic button itself.
- Swipe navigation between screens.

## Deviations

- Identify: Next is "Look up" and appears only while the machine number can be typed; it replaces the former "Look up" button on the screen. The scan, photo and confirm steps keep their own buttons, and Back is Back in history.
- The reserve for the bar is a new token `--pu-bar-reserve`; `--pu-bottom-reserve` points to it while a bar is shown (`:root:has(.pu-bar)`), else to `--pu-magic-reserve`. `layout.rs` got these lines.
- The avatar carousel on the start screen keeps its held swipe (it is a `pumpen-ui` component); only the magic-button moves were replaced.
- Delete or overwrite actions with a Dialog: delete a plan (already there, button now red), remove a setting field (already there, button now red), restore a backup and clean up (new Dialogs instead of the held move).
- `docs/definition-of-done.md` Gestures line updated to match ADR 0012.
