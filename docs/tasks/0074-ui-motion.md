# 0074 – Motion: screen transitions, press feedback and entrance animations

| Field | Value |
| --- | --- |
| Issue | #74 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md) |

## Goal

Moving through the app feels smooth: screens slide or fade instead of jumping, taps give an immediate visual response, and dialogs and banners appear gently. People who turn motion off get none of it.

## Context

- **Release:** v0.1, wave 7 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#73](./0073-ui-design-tokens-and-theme.md) (tokens for durations and easing). Runs in parallel with [#75](./0075-ui-icons-and-tile-home.md) and [#76](./0076-ui-cards-empty-states-inputs.md).
- **Files you own:** a new `pumpen-ui/src/motion.rs` (add `pub mod motion;` to `lib.rs` and one line to `style.rs`; these are the only edits allowed there), `pumpen-web/src/app.rs` and `pumpen-web/src/nav.rs`. Edit no other task's file.
- Screens are switched in `app.rs` with a `match` on the current `Screen`; `nav.rs` knows whether the last change was a push, a back or a replace. Today the new screen replaces the old one at once.
- The magic button stays outside the transitioning area, so it does not move or flicker while screens change.
- Motion CSS is additive: `motion.rs` adds rules that target the existing classes (`.pu-button`, `.pu-list-item`, `.pu-dialog`, `.pu-banner`). No other module is edited.
- Gestures follow [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): motion never delays a held confirm and never moves a touch target away from the finger.

## Contract

- `Transition` component in `motion.rs`: wraps the current screen, takes the direction (`Forward`, `Back`, `None`) as a signal, and plays a short slide-and-fade (at most 250 ms). The outgoing screen is not kept in the DOM longer than the animation.
- Press feedback: `:active` scale and tint on buttons and list rows, no longer than 100 ms.
- Entrance: dialogs fade and rise, banners slide in.
- Everything is wrapped in `@media (prefers-reduced-motion: no-preference)`. With reduced motion, changes are immediate.
- `nav.rs` exposes the last direction as a signal for `app.rs` to pass to `Transition`.

## Acceptance criteria

1. **Given** Home, **when** a tile is opened, **then** the new screen slides in from the right, and **when** back is used, **then** it slides back out. Check: phone
2. **Given** the first start finishing with `replace`, **when** Home appears, **then** it fades in and the back button does not return to the wizard. Check: phone
3. **Given** the system back swipe, **when** it is used, **then** the transition is the back transition and the screen never shows twice. Check: phone
4. **Given** the magic button, **when** screens change, **then** it stays in place and keeps working. Check: phone
5. **Given** a button or list row, **when** it is pressed, **then** it reacts within 100 ms. Check: phone
6. **Given** reduced motion is switched on in the phone, **when** the app is used, **then** no transition or entrance animation plays. Check: phone
7. **Given** a held move of the magic button, **when** a transition is running, **then** the hold timing is not affected. Check: phone
8. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** they pass with 0 warnings. Check: test (CI)

## Out of scope

- Shared-element or physics animations, and haptics (the Vibration API does not exist on iOS).
- Changing gesture behaviour.

## Deviations

- `layout.rs` only has the single `--pu-ease` token (no duration tokens), so `motion.rs` declares its own `--pu-motion-*` custom properties (screen 220 ms, enter 200 ms, press 80 ms) in an additive `:root` block.
- `Transition` takes a `Change` (direction plus a counter) instead of a bare direction. The counter restarts the animation for two changes in the same direction. The screens are not remounted by the transition; only the wrapper's class changes, so the old screen is gone at once.
- Browser forward (a `popstate` to a higher index) plays the forward slide; an unknown history index fades.
