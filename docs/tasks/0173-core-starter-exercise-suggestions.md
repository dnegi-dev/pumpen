# 0173 – Core: starter exercise suggestions

| Field | Value |
| --- | --- |
| Issue | to be created |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#first-run-and-lazy-mapping), [0171](0171-core-muscle-groups-and-exercise-attributes.md) |

## Goal

When the owner types an exercise name, pumpen suggests common exercises with their muscle groups, kind and measure already filled in, so a new exercise is useful for replacements without extra input.

## Context

A static list in a new `pumpen-core/src/exercise_catalog.rs`, like the machine catalog (`catalog.rs`) but much smaller. Entries use the built-in muscle keys of [0171](0171-core-muscle-groups-and-exercise-attributes.md). The list is only read for suggestions; nothing is stored from it unless the owner picks an entry.

## Acceptance criteria

1. **Given** the list, **when** read, **then** it has about 40 entries (for example Bench press: chest, triceps, shoulders, barbell, weight; Chest press: chest, triceps, machine, weight; Lat pulldown; Seated row; Leg press; Leg extension; Leg curl; Treadmill: cardio, machine, duration), names unique ignoring case, and every muscle key is a built-in key. Check: test
2. **Given** a query, **when** `suggest(query, existing)` runs, **then** it returns entries whose name or a word of it starts with the query, ignoring case and surrounding spaces, at most 5, without names that already exist as live exercises. Check: test
3. **Given** an empty query, **when** suggested, **then** the result is empty. Check: test
4. **Given** a name of an existing exercise that matches an entry, **when** `match_name` runs, **then** it returns that entry (used for "Fill in from suggestions"). Check: test

## Out of scope

- Translations, aliases, instructions.
- Any screen.

## Deviations

none
