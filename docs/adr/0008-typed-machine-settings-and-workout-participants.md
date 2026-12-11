# 0008 – Typed machine settings with per-exercise overrides; workouts with changing participants

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | R10 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | 1 and 4 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — |

## Context

pumpen remembers how each person sets up each machine, and several people can be logged in one workout ([overview, section 3](../architecture/overview.md#3-scope)). The ADRs so far have added these pieces:

- persons, gyms, `id`, `updated_at` and aliases ([ADR 0006](0006-send-workouts-and-profiles-between-phones.md));
- machine identifiers and the catalog ([ADR 0007](0007-identify-machines-offline-with-qr-number-and-catalog.md));
- weights and levels ([ADR 0005](0005-weights-as-integer-grams.md)).

All of these are records in IndexedDB ([ADR 0003](0003-indexeddb-records-saved-immediately.md)). Still open: what a setting looks like, how settings relate to exercises, and how participants and their sets are stored.

What the owner sees on machines:

- seat positions are whole numbers;
- back pads are letters;
- some parts can be switched on or off, e.g. a range limiter;
- a multi-use machine such as a cable tower needs other values for each exercise, e.g. the pulley height.

## Decision drivers

1. **Fast at the machine** (quality goal 1): the right values are shown at once, and changing one is one tap.
2. **Little setup** (quality goal 4): a machine's setting fields come pre-filled where possible.
3. **Valid values only:** a seat can't be set to a position the machine doesn't have.
4. **History:** pumpen can tell which settings were used in which set, e.g. at a PR.
5. **Flexible groups:** people can join late or leave early, and each person can skip or swap an exercise.

## Options considered

### Option A – Typed fields per machine, per-person values with exercise overrides, a snapshot on every set

- Good: values are validated and can be stepped with +/-. Multi-use machines are handled, and the history comes for free.
- Bad: each machine needs its fields set up, and there are two levels of values to resolve.

### Option B – Named fields with a short free value ("4", "C")

- Good: no field types to set up.
- Bad: no validation, and letters can't be stepped reliably.

### Option C – One free-text note per person and machine

- Good: the simplest.
- Bad: no +/-, no structure and no per-exercise values.

## Decision

We use **Option A**.

### Setting fields (per machine, shared on the phone)

- A machine has an ordered list of **setting fields**. Each has a stable `id`, a name and a kind:
  - **whole number** with a range, e.g. seat 1–12;
  - **letter** with a range, e.g. back pad A–F;
  - **on/off**.
- **Where new fields come from:**
  1. the catalog model ([ADR 0007](0007-identify-machines-offline-with-qr-number-and-catalog.md));
  2. otherwise, the same maker and model already set up in another gym;
  3. otherwise, the user adds them when first needed.
- Renaming a field keeps its values. A removed field is soft-deleted, so old sets still show it.
- A machine can carry the flag **per exercise only**, e.g. a cable tower. It then keeps values only per exercise, never for the whole machine.

### Setting values (per person)

- A **machine setting** record belongs to a person, a machine and optionally an exercise:
  - without an exercise, it is the person's **default for the machine**;
  - with an exercise, it is an **override** that only holds the fields that differ.
- **Shown at the machine:** for each field, pumpen shows the override for this exercise if there is one, otherwise the machine default, otherwise nothing.
- **Changing a value during an exercise:**
  - The new value applies to this exercise in this workout right away.
  - After the set, pumpen offers to keep it: as the default for the machine, or for the machine and this exercise. If the machine is per exercise only, it offers only the latter.
  - If the user keeps neither, the stored values stay as they were.
- **History:** every set stores a snapshot of the setting values used, keyed by field `id`.

### Workouts and participants

- A workout has a gym, an optional plan and an ordered list of **steps**, one exercise per step. The steps are copied from the plan at the start.
- Each **participant** has a join time and an optional leave time. People can join late and leave early; their sets simply start or stop.
- **One record per set:** workout, person, step, the exercise actually done, the machine, reps, weight or level (ADR 0005), and the settings snapshot.
  - A **swap** is a set with another exercise on the same step.
  - A **skip** is stored per person and step, so that person moves on to the next step and the others don't.

### Records

| Record | Holds |
| --- | --- |
| Person | name, aliases |
| Gym | name, optional position, aliases |
| Machine | gym, name, maker, model, identifiers, weight list, setting fields, "per exercise only" flag, aliases |
| Machine setting | person, machine, optional exercise, values by field `id` |
| Workout | gym, optional plan, steps, participants with join and leave times |
| Set | workout, person, step, exercise, machine, reps, weight or level, settings snapshot |
| Skip | workout, person, step |

Every record also has `id`, `updated_at` and `deleted_at` (ADR 0003, ADR 0006). The machine setting records go into the profile file, and the settings snapshots go with the sets into the workout file (ADR 0006).

### Placement

These are pure functions and types in `pumpen-core`: `SettingKind`, `SettingValue`, range checks, stepping, resolving the shown value from override and default, and the steps and skips of each participant. `pumpen-web` only stores and displays them ([ADR 0001](0001-rust-core-with-leptos-ui.md)).

## Consequences

- Positive: values are always valid for the machine and can be stepped with +/-.
- Positive: a cable tower keeps one pulley height for curls and another for face pulls.
- Positive: each set shows the settings it was done with, so progress can be compared fairly.
- Negative: machines need their fields set up once. The catalog and the copy from other gyms only cover known models.
- Negative: two levels of values (default and override) must be explained in the UI, through the question after the set.
- Negative: a settings snapshot on every set makes sets a little bigger. At this data size that doesn't matter (ADR 0003).
- Follow-up:
  - R8 decides how the active person is switched during logging.
  - The catalog (ADR 0007) gains setting fields and the "per exercise only" flag per model.
  - Tasks: setting fields and values in `pumpen-core`; settings view at the machine with the question after the set; workout steps, participants, swaps and skips.

## Enforcement

- **Compiler:** `SettingValue` can only be built through range-checked constructors, so an out-of-range value doesn't type-check.
- **Automated:** `cargo test` in `pumpen-core` covers:
  - stepping at range ends;
  - resolving the shown value (override, then default, then nothing);
  - "per exercise only" machines never keeping a machine default;
  - the settings snapshot on each set;
  - skips and swaps of one participant not touching the others.
- **Review:** the [Definition of Done](../definition-of-done.md) data-safety items for every new record type, including `id` and `updated_at`.
