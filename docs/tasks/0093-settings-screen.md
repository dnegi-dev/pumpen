# 0093 – Settings screen with the hold time of the magic button

| Field | Value |
| --- | --- |
| Issue | #93 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [#92](0092-bottom-bar-back-next.md), [#25](0025-core-people-gyms-exercises.md) |

## Goal

A Settings screen where the user changes how the app behaves, first of all how long the magic button must be held in the workout, and where later settings and the legal pages (task [#94](0094-privacy-notice-and-imprint.md)) have a home.

## Context

- **Release:** wave 10 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#92](0092-bottom-bar-back-next.md) (the bottom bar and the new `nav.rs`).
- **Files you own:** a new `pumpen-web/src/screens/settings.rs` (one line in `screens/mod.rs`), the `Screen` enum and routing in `nav.rs` and `app.rs` (one new variant `Settings`), and `home.rs` (one new tile). New generic components go to `pumpen-ui` first (ADR 0010), for example a stepper or slider if `input.rs` has none.
- The hold time is already stored per person (`Person.hold_time`, type `HoldTime` in `pumpen-core`, with `DEFAULT_MS` and a valid range) and already applied by `AppState::set_active_person` to `state.hold_time`. No setting screen changes it yet.

## Contract

- Home gets a tile "Settings" (icon `Icon` from `icon.rs`; add a generic gear shape there if missing; this one edit in `icon.rs` is allowed).
- The screen shows the active person's name and these settings:
  - **Hold time** of the magic button, in steps within the `HoldTime` range, with the value in milliseconds as text and a "Reset" to the default. Saving writes `Person.hold_time` immediately (ADR 0003) and updates `state.hold_time` so the workout button changes at once.
  - **Build** line (the `PUMPEN_BUILD` caption moves here from Home if the owner prefers; keep it on Home for now).
- The hold-time logic (clamping, steps, default) lives in `pumpen-core` and is tested natively; the screen only combines components.
- Settings is read-only with a note when no person is active.

## Acceptance criteria

1. **Given** Home, **when** the Settings tile is tapped, **then** the Settings screen opens and Back returns. Check: phone
2. **Given** a new hold time, **when** it is changed, **then** the next held move in the workout uses it. Check: phone
3. **Given** the app is closed and reopened, **when** the same person is active, **then** the hold time is still the saved one. Check: phone
4. **Given** values below or above the range, **when** they are entered or stepped to, **then** they are clamped to the range. Check: test
5. **Given** "Reset", **when** tapped, **then** the default hold time is used. Check: phone
6. **Given** a backup, **when** exported and restored, **then** the hold time is part of the person as before. Check: test (existing backup tests stay green)

## Out of scope

- Settings for several people at once, a theme switch, language and any other setting (they get their own tasks).
- The legal pages (task #94).

## Deviations

- No new `pumpen-ui` component: the existing `ValueField` (plus/minus and tap-to-type) is the stepper. The settings screen uses it with 19 labels, 500 to 5000 ms in steps of 250 ms.
- The step list, clamping, step index and parsing of typed text are in `pumpen-core` next to `HoldTime` (`steps`, `clamped`, `step_index`, `from_step`, `parse_clamped`, `STEP_MS`) with native tests. A value between two steps (typed, e.g. 2100 ms) is shown as typed.
- The screen has no Next; the bar shows Back only (`use_next` with no action). Saving happens on every change.
- The `Build` caption stays on Home and is also shown on Settings.
- Added the `Gear` icon to `icon.rs`.
