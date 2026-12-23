# 0301 – Core: train any exercise without setting up a machine

| Field | Value |
| --- | --- |
| Issue | #301 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0282](0282-build-a-workout-on-the-fly.md), [0173](0173-core-starter-exercise-suggestions.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md) |

## Goal

Tapping "Leg press" is enough to train it. Nobody has to know the maker, scan a code or fill in a form first.

## Context

Today an exercise of kind `Machine` cannot be logged without a `Machine` record at the gym ("This exercise needs a machine first"). Creating one asks for the maker, which is on a plate the user may not find. The first-time and the careful persona both nearly quit there. `Machine.maker` is already optional in the data; only `new_from_name_plate` and the form in `identify.rs` insist on it.

## Design

New module `crates/pumpen-core/src/quick.rs`:

- **`quick_machine(gym, exercise, ids, clock) -> Machine`**: named after the exercise, `maker` and `model` `None`, type `Other`, linked to the exercise, weights from `default_weights`, no identifiers and no setting fields. It is an ordinary machine: a code, a maker or its own weight list can be added later.
- **`ensure_machine(exercise, gym, machines, ids, clock) -> Option<Machine>`**: `None` when the exercise needs no machine or the gym has one for it; else the new machine for the caller to save.
- **`pick_list(query, exercises, machines, gym, sets, person, muscles) -> PickList`**, the content of the "Add exercise" sheet: `recent` (up to 6 the person did last, newest first), then all others grouped by first muscle. Every entry has a name, its muscle key and the last value of the person, and is either an own exercise or a `StarterExercise` that is not in the library yet. With a query, one flat list: names that start with it, then names that contain it, ignoring case.
- **`exercise_from_starter(starter, ids, clock) -> Exercise`**, if no such function exists yet.
- **`first_weight(kind, weights) -> Grams`**: the start value when a person never did the exercise: the list value nearest to 20 kg for machines and barbells, 6 kg for dumbbells. It replaces the lowest list value in `prefill`.
- `new_from_name_plate` accepts an empty maker when a name is given.

## Acceptance criteria

Each is a unit test.

1. **Given** "Leg press" and no machine at the gym, **when** `ensure_machine` runs, **then** it returns a machine "Leg press" without a maker, with a non-empty weight list and the exercise linked; a second run with that machine returns `None`.
2. **Given** a machine for the exercise in another gym only, **then** a new one for this gym is returned.
3. **Given** a dumbbell exercise, **then** `ensure_machine` returns `None`.
4. **Given** a new phone, **when** `pick_list` runs with "leg", **then** the starter exercises with "leg" are there, and none twice when the library has one of the same name.
5. **Given** sets of three exercises, **then** `recent` lists them newest first with the last value.
6. **Given** no earlier set of a machine exercise, **then** the prefilled weight is 20 kg on a list of 5 kg steps.

## Out of scope

- The sheet (0305) and the plan editor (0309).
- Merging a quick machine with one that is scanned later.

## Deviations

- `new_from_name_plate` got a `name` parameter (after `model`), so the core never builds a machine
  without a name. In `identify.rs` the maker is optional once a name is typed, and the hint says so.
- `ensure_machine` numbers the name ("Leg press 2") when the gym already has another machine of
  that name.
- `pick_list` returns an enum: `Browse` with `recent` and `groups`, or `Found` with a flat list.
  An own entry also names its machine at the gym. `recent` entries are not repeated in the groups.
- `first_weight` gives the lowest value for exercises of kind `Other`.
- `PrefillInput::first_on_list` is now `first_weight`, and `screens/workout.rs` passes it.
