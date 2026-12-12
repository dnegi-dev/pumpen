# 0025 – People, gyms and exercises: records, rules and choosing a gym by position

| Field | Value |
| --- | --- |
| Issue | #25 |
| Related | [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [overview §3](../architecture/overview.md#3-scope) |

## Goal

People with a color and hold time, gyms with an optional position, and exercises with a measure exist as validated records, and the gym for a workout can be chosen from a position.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/person.rs`, `pumpen-core/src/gym.rs`, `pumpen-core/src/exercise.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- A person has no login. The fields come from [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md) (id, aliases) and [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) (photo, color, hold time). The gym choice rule is from [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md); its distance limit is set here: **150 m**.
- A variation such as a grip is its own exercise with its own history; there is no variation field.
- Positions are the one place floats are fine (they are not weights).

## Contract

- `Person` (`STORE = stores::PEOPLE`): `name`, `aliases: Vec<String>`, `color: String` (`#rrggbb`), `photo: Option<String>` (a data URL of the 256 px JPEG), `hold_time: HoldTime`, `meta`. `HoldTime` is whole milliseconds, **500–5000**, default 2000, built through `HoldTime::new` (error outside the range).
- `PERSON_PALETTE: [&str; 8]` fixed colors, `next_free_color(existing_people) -> String` (first palette color no live person uses, else cycles), `initials(name) -> String` (first letters of up to two words, upper case; `""` for an empty name).
- `Gym` (`STORE = stores::GYMS`): `name`, `position: Option<GeoPoint { lat: f64, lon: f64 }>`, `aliases`, `meta`. `distance_m(a, b)` (haversine). `choose_gym(position: GeoPoint, gyms: &[Gym]) -> Option<GymChoice>`: the nearest live gym with a position within 150 m, else `None`. `order_for_picking(gyms, last_used: Option<&RecordId>) -> Vec<&Gym>`: last used first, the rest by name. `confirm_position(gym, position, now)` saves the position on the gym.
- `Exercise` (`STORE = stores::EXERCISES`): `name`, `kind: ExerciseKind`, `measure: Measure`, `aliases`, `meta`.
- Name rules for all three: trimmed, not empty, at most 60 characters, and unique (case-insensitive, among live records of that type): `validate_name(candidate, existing, ignoring: Option<&RecordId>) -> Result<String, NameError>`.

## Acceptance criteria

1. **Given** hold times 499, 500, 5000, 5001 ms, **when** `HoldTime::new` runs, **then** 499 and 5001 are errors, the others succeed; the default is 2000. Check: test
2. **Given** 8 people each using a palette color, **when** `next_free_color` runs, **then** it cycles back to the first color; with 2 people it returns the third. Check: test
3. **Given** "Anna Berger", "anna", "", **when** `initials` runs, **then** `"AB"`, `"A"`, `""`. Check: test
4. **Given** a position 100 m from gym A and 200 m from gym B, **when** `choose_gym` runs, **then** A; with only B in range limits (200 m) it is `None`; a soft-deleted gym or one without a position is ignored. Check: test
5. **Given** three gyms and a last-used id, **when** `order_for_picking` runs, **then** the last used is first, the rest alphabetical. Check: test
6. **Given** a name "Leg Press" and an existing "leg press", **when** `validate_name` runs, **then** duplicate error; the same record may keep its own name; "  " and 61 characters are errors. Check: test
7. **Given** a person, gym and exercise serialized to JSON and read back, **when** compared, **then** they are equal and carry `id`, `updated_at`, `deleted_at`. Check: test

## Out of scope

- Photo capture and scaling (the camera and image task).
- Editing and deleting UI.
- Merging people from another phone (planned for v0.2).

## Deviations

The contract names and signatures are kept. The spec left these open, so the code decides:

- `choose_gym` returns `GymChoice<'a>`, a struct with `gym: &'a Gym` and `distance_m: f64`. Distance equal to 150 m counts as within range.
- `confirm_position(gym: &mut Gym, position: GeoPoint, now: Timestamp)` takes the gym mutably and touches its `updated_at`.
- `validate_name` is generic over a new trait `Named` (implemented by `Person`, `Gym` and `Exercise`) and takes `existing: &[T]`. It skips soft-deleted records itself. It lives in `person.rs`, next to the rules that use it.
- `next_free_color(existing_people: &[Person])` cycles by the number of live people once all eight colors are used.
- `HoldTime` is `u32` milliseconds with `HoldTime::new` and `HoldTimeError`. Deserializing an out-of-range value fails, so stored data cannot break the range.
- `order_for_picking` leaves out soft-deleted gyms. Names are compared ignoring case.
- Extra helpers: `is_valid_color` (checks `#rrggbb`), `distance_m`, `GYM_RADIUS_M`, `NAME_MAX_CHARS`.
