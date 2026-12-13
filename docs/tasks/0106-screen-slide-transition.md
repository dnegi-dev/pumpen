# 0106 – Slide transition between screens, with a setting

| Field | Value |
| --- | --- |
| Issue | #106 |
| Related | [#74](0074-ui-motion.md), [#93](0093-settings-screen.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

Moving between screens feels like turning pages: on Next the current screen slides out to the left while the next one slides in from the right; on Back the earlier screen returns and the current one leaves to the right. The user can switch the animation off in Settings.

## Context

- **Release:** wave 11 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#93](0093-settings-screen.md), merged. Same `AppSettings` and `settings.rs` merge rule as in [#104](0104-settings-dark-mode.md).
- [#74](0074-ui-motion.md) added `Transition` in `pumpen-ui/src/motion.rs`: only the new screen moves (220 ms slide and fade); the old one disappears at once, because a second copy of a screen is not kept. `nav.rs` reports the direction of the last change (forward, back, or replace).
- **Direction, as the owner described it:** the old screen moves away to the left when the new one comes (Next); on Back the earlier screen is brought back and the current one moves away. The exact side for Back is an open reading ("from the right" in the owner's words, "from the left" in the usual stack of pages). Build the usual one (Back: the earlier screen enters from the left, the current one leaves to the right) and keep both sides in one table of constants, so that a change is one line. Say which one was built under "Deviations".
- Both screens must be on screen during the move. A screen is a function of the navigation state and reads state signals, so mounting the old one a second time must not run its start-up work twice (no second database read that races, no second camera start, no registration of a second bar or magic-button move). Keep the old screen as a frozen picture of its last rendered DOM if mounting twice is not safe: clone the node and remove it after the animation. Decide by trying it, and write the choice in "Deviations".

## Contract

- `pumpen-core`: `ScreenTransition { Slide, Off }`, `Default = Slide`, serde lowercase, and `AppSettings.screen_transition` (`#[serde(default)]`).
- `pumpen-ui/src/motion.rs`: `Transition` gets a `mode` prop (slide or off) and the two-layer slide described above; duration about 250 ms with the existing easing token; the layer does not take clicks while moving; no horizontal scrollbar flashes; the bottom bar and the magic button stay still (they are outside the transition).
- With `prefers-reduced-motion: reduce` the transition is off, whatever the setting says.
- `replace` changes (for example the first start ending on Home) fade instead of sliding, as today.
- `settings.rs`: a section "Motion" with the choice Slide or Off, applied at once.

## Acceptance criteria

1. **Given** Slide, **when** Next or a forward navigation happens, **then** the old screen leaves to the left while the new one enters from the right. Check: phone
2. **Given** Slide, **when** Back is tapped or the system back gesture is used, **then** the earlier screen returns and the current one leaves; both are visible during the move. Check: phone
3. **Given** Off, **when** screens change, **then** they change at once. Check: phone
4. **Given** reduced motion on the phone, **when** screens change, **then** they change at once. Check: phone
5. **Given** a change while another is running (fast double tap), **when** it happens, **then** the end state is the right screen and no copy is left behind. Check: phone
6. **Given** the Workout screen, **when** it is entered or left, **then** gestures and the magic button work right after the move. Check: phone
7. **Given** an old record without the field, **when** loaded, **then** it reads as Slide. Check: test

## Out of scope

- Other animation styles, an animation speed setting and animating the bottom bar.

## Deviations

none
