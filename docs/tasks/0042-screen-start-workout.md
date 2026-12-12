# 0042 – Start workout: choose the gym, today's group and a plan, then begin

| Field | Value |
| --- | --- |
| Issue | #42 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [overview §3](../architecture/overview.md#3-scope) |

## Goal

Starting a workout picks the gym by location (or by the user), lets the user choose today's group in the avatar carousel, optionally picks a plan, and opens the workout.

## Context

- **Release:** v0.1, wave 4 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#25](./0025-core-people-gyms-exercises.md), [#35](./0035-core-plans-and-workout-structure.md), [#33](./0033-ui-avatar-and-carousel.md), [#30](./0030-web-platform-adapters.md), [#37](./0037-web-app-shell-and-navigation.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/start.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), "Active gym": one position fix; if allowed and a saved gym is within 150 m, it is chosen (`choose_gym`), otherwise the user picks (`order_for_picking`, last used first), and may create a new gym. A gym's position is saved when the user confirms it while a position is available.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), "The avatar carousel": swipe down adds a person to today's group, swipe up takes them out, both held; those in the group are in color, the others greyed; the middle person is the active person and the screen is tinted in their color.
- Replace the stub `pumpen-web/src/screens/start.rs`; do not edit other screens.

## Flow

- Gym (automatic or picked) → group in the carousel (at least one person) → plan (`List` of plans or "No plan") → right move held: `Workout::start`, save, `AppSettings.last_gym`, navigate to the workout screen.

## Acceptance criteria

1. **Given** a saved gym within 150 m and location allowed, **when** Start is opened, **then** that gym is chosen and shown with a way to change it. Check: phone
2. **Given** location refused, **when** Start is opened, **then** the gym list shows the last used gym first. Check: phone
3. **Given** a carousel of four people, **when** one is swiped down and held, another swiped up and held, **then** the first is in color and in the group, the second is greyed and out. Check: phone
4. **Given** no person in the group, **when** the start move is held, **then** it is refused with a message. Check: phone
5. **Given** a plan is selected, **when** the workout starts, **then** its steps are copied and the workout screen opens on the first step. Check: phone
6. **Given** no plan is selected, **when** the workout starts, **then** it opens with no steps and a way to add the first machine. Check: phone
7. **Given** `start.rs`, **when** it is searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- The workout screen itself.
- Joining or leaving during the workout beyond what the workout screen offers.
- Creating plans.

## Deviations

- `AppSettings` (task #38) is not in `pumpen-core` yet. `start.rs` holds a private `AppSettings` record for the `app_settings` store that reads and writes `last_gym` only and keeps every other field it finds. Replace it with the core type once #38 is merged.
- `pumpen-web/Cargo.toml` gains `serde = "=1.0.230"` (derive), the version `pumpen-core` already uses, for that private record. `Cargo.lock` gains the matching dependency line.
- Today's group starts with the active person already in it, and that person is selected in the carousel.
- The person in the middle when the workout starts becomes the active person (if in the group, else the first of the group).
- A picked gym without a position gets the position fix saved (ADR 0007); a new gym is saved with the fix when there is one.
- The workout screen (#43) is still a stub on `main`, so "opens on the first step" was checked in the saved workout, not on screen.
