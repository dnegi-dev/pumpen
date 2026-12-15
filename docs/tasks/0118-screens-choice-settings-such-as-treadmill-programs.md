# 0118 – Screens: choice settings such as treadmill programs

| Field | Value |
| --- | --- |
| Issue | #118 |
| Related | [#116](0116-core-time-only-exercises-and-choice-settings.md), [#117](0117-screens-choose-how-an-exercise-is-measured.md), [ADR 0008](../adr/0008-typed-machine-settings-and-participants.md) |

## Goal

A machine can have a setting that is picked from a list, for example the treadmill's program next to speed and incline.

## Context

- Machine settings are typed fields (number, letter, on/off). A treadmill's speed and incline fit a number field; its programs do not.
- #116 adds `SettingKind::Choice`. This task lets the owner define such a field and pick its value during a workout.
- Files: `screens/machine.rs` (define a field: new kind "List" with comma-separated options, validated by `new_choice`), `screens/workout.rs` (pick a value; the owner's last value is kept like every other setting).

## Acceptance criteria

1. **Given** the field editor, **when** "List" is chosen and the options "Manual, Hills, Fat burn" are entered, **then** the field is saved and lists three options. Check: phone
2. **Given** invalid options (one option, a duplicate), **when** saving, **then** the error text from the core is shown and nothing is saved. Check: phone
3. **Given** a workout on that machine, **when** the field is shown, **then** the options can be picked and the last pick is kept like the other settings. Check: phone
4. **Given** the "Keep for this exercise or the machine" question, **when** a program changes, **then** it works as for numbers. Check: phone
5. **Given** the machine's field list, **when** shown, **then** the kind reads "List: 3 options". Check: phone

## Out of scope

- Built-in program names for Technogym (no verified source), steps in decimals (speed uses whole numbers or tenths entered as a number field).

## Deviations

- `value_text` in `workout.rs` now takes the field's kind so a choice shows its option name (also in the keep question); the `Ask` changes carry the kind for that.
- Typing a name into a list field's value field picks the option with that name (case ignored).
- The error for invalid options is the core's `invalid setting range`.
