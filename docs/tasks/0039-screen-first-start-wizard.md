# 0039 – First-start wizard: people and the first gym

| Field | Value |
| --- | --- |
| Issue | #39 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [overview §3](../architecture/overview.md#3-scope) |

## Goal

After installing, the user sets up everyone who trains on this phone (name, color, optional photo) and the first gym, one step per screen, and lands on Home.

## Context

- **Release:** v0.1, wave 4 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#25](./0025-core-people-gyms-exercises.md), [#31](./0031-ui-input-components-and-wizard.md), [#33](./0033-ui-avatar-and-carousel.md), [#36](./0036-web-camera-and-image-adapters.md), [#37](./0037-web-app-shell-and-navigation.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/first_start.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): wizards guide the first start after installing (people and the first gym), one step per screen. The magic button's right move is Next and its left move is Back, both held.
- Rules live in the core: `HoldTime` default, `next_free_color`, `initials`, `validate_name`, `Gym` with a position. The screen only combines components. If a component is missing, add it to `pumpen-ui` first, generically ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)).
- A gym's position is saved only when the user confirms that gym while a position is available (one fix, `current_position`). If the user refuses location, the gym is saved without a position.
- Replace the stub `pumpen-web/src/screens/first_start.rs`; do not edit other screens.

## Steps

- Welcome (one sentence) → person: name (`TextField`), color (`ColorChoice`, default `next_free_color`), photo (optional, `FileInput` with `capture="user"`, scaled to 256 px) → "Another person?" (`Choice` yes/no, yes repeats the person step) → gym: name and a "Use my location" `Toggle` → done: all records are saved, `AppSettings.last_gym` is set, the first person becomes the active person, navigate to Home.
- Every record is saved immediately when its step is left. Going back and returning edits the same record instead of creating another.

## Acceptance criteria

1. **Given** a fresh install, **when** the wizard is completed with two people and a gym, **then** two people and one gym exist, with different colors, and Home opens. Check: phone
2. **Given** a person without a photo, **when** shown later, **then** initials on the color. Check: phone
3. **Given** a duplicate or empty name, **when** Next is held, **then** the move is refused with a message and the step stays. Check: phone
4. **Given** Back is held on the second step and the user returns, **when** the first step is edited, **then** the same person record changes, no duplicate appears. Check: phone
5. **Given** location refused, **when** the gym step is finished, **then** the gym is saved without a position. Check: phone
6. **Given** `first_start.rs`, **when** it is searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- Editing or deleting people later.
- Editing the hold time (v0.2: settings screen).
- Importing a profile file (v0.2).

## Deviations

- `AppSettings.last_gym` is not set. `AppSettings` does not exist in `pumpen-core` yet (it belongs to #38, not merged), so there is no type to write. #42 must treat a missing `last_gym` as "no gym used yet" until a later change sets it; the gym is saved and is the only one.
- The Left move is registered only from the person step on. On the welcome step there is nothing to go back to, and the shell's own Back would open Home without a person.
- A refused or failed position fix saves the gym without a position and shows no message (criterion 5). The fix is requested when Finish is held, not when the toggle is switched.
- Not verified on a real phone: the camera capture for the photo and the real location prompt. A headless Chromium run covered the steps, refusal messages, going back to edit the same person, and the saved records.
