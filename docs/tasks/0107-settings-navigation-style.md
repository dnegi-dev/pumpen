# 0107 – Settings: navigation style (bottom bar or floating button, with or without delay)

| Field | Value |
| --- | --- |
| Issue | #107 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [#92](0092-bottom-bar-back-next.md), [#93](0093-settings-screen.md) |

## Goal

Outside the workout the user chooses how to move between screens: the tap bar with Back and Next, or the floating magic button, and for the floating button with a hold delay or without.

## Context

- **Release:** wave 12 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#93](0093-settings-screen.md) and [#106](0106-screen-slide-transition.md) (both change `app.rs`). Same `AppSettings` and `settings.rs` merge rule as in [#104](0104-settings-dark-mode.md).
- [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) made the tap bar the only navigation outside the workout. This task makes it the default of three options, so it **amends ADR 0012**: add a short "Amendment" section (the owner can choose the floating button again) and update the Gestures line in `AGENTS.md`. The workout is not affected: it always uses the magic button with its own hold time.
- The screens register their Back and Next through `use_bar`/`use_next` in `nav.rs`. The same registration drives both styles: the bar shows them as buttons, the magic button shows them as moves (Next: right, Back: left, as in ADR 0009).
- The hold time of the setting [#93](0093-settings-screen.md) is for the workout. Outside the workout, "with delay" uses that same hold time, and "without delay" means a plain tap on the floating button's move target (hold time 0 for these moves only).

## Contract

- `pumpen-core`: `NavStyle { Bar, FloatingHeld, FloatingInstant }`, `Default = Bar`, serde snake case, and `AppSettings.nav_style` (`#[serde(default)]`).
- `app.rs`: outside the workout it shows the `BottomBar` for `Bar` and the `MagicButton` for the two floating styles; in the workout the magic button as before. Switching the style takes effect at once, also on the Settings screen itself.
- A move that deletes or overwrites data still asks in a `Dialog` (ADR 0012), whatever the style. The `Dialog` layer is above the magic button, so its buttons are plain taps.
- Back on every screen must still be reachable in every style, including the first start's steps. A screen with no Next shows no right move.
- `settings.rs`: a section "Navigation" with the three choices and one line each of explanation.

## Acceptance criteria

1. **Given** Bar, **when** any screen except the workout is shown, **then** the bottom bar is there and the magic button is not. Check: phone
2. **Given** FloatingHeld, **when** a screen except the workout is shown, **then** the magic button is there, no bar, and holding the right move goes Next, the left move goes Back. Check: phone
3. **Given** FloatingInstant, **when** the right or left move is made, **then** it reacts without a hold. Check: phone
4. **Given** a style is changed, **when** Settings is left and entered again, **then** the style is kept after a restart. Check: phone
5. **Given** the workout screen in every style, **when** it is shown, **then** it works exactly as before. Check: phone
6. **Given** every style, **when** the first start is done from Welcome to Finish, **then** it works. Check: phone
7. **Given** a data-deleting action in every style, **when** it is triggered, **then** a dialog asks first. Check: phone
8. **Given** ADR 0012 and `AGENTS.md`, **when** read, **then** they describe the three styles. Check: review
9. **Given** an old record without the field, **when** loaded, **then** it reads as Bar. Check: test

## Out of scope

- Moving the bar or the button to another corner and a left-handed mode.

## Deviations

- The floating moves come from the screen's bar registration: `Nav::moves` and `Nav::on_move` read `bar_back` and `bar_next` outside the workout (Left runs Back, Right runs Next; a disabled action does nothing). The workout keeps `use_moves` unchanged.
- `app.rs` shows the magic button in the workout and for the two floating styles; "instant" is hold 0 for non-workout screens only, the workout always uses the hold time.
- `NavStyle` sits in `logging.rs` next to `AppSettings`; `AppState.nav_style` mirrors it. `settings.rs` got one shared `save_app_settings` helper (also used by the motion choice). `screens/start.rs` got one line for its `AppSettings` literal.
- With the floating styles no bar reserves space at the page bottom, and the round button floats over the content as in the workout.
- The bar or button is rebuilt on every screen change, as before. A bar kept across screens panicked ("reactive value already disposed") when the first start ended.
