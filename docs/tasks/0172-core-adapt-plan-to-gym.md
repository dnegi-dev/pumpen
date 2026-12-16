# 0172 – Core: adapt a plan to a gym

| Field | Value |
| --- | --- |
| Issue | #172 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#adaptation-algorithm), [0171](0171-core-muscle-groups-and-exercise-attributes.md) |

## Goal

Given a plan and a gym, pumpen tells per step which machine to use there, or that the exercise is not possible there with up to three ranked replacements. Pure functions, so every rule is a unit test.

## Context

`PlanStep` references an exercise and an optional machine (`plan.rs`). Machines belong to one gym and list their exercises (`machine.rs`). `Workout::start` (`workout.rs`) copies each step's machine even when it is in another gym. The algorithm, its types (`Fit`, `Proposal`, `Reason`), tiers and tie rules are specified in the design; this task implements them in a new `pumpen-core/src/adapt.rs`. It also extracts the copy of a machine into another gym from `identify` into `machine::copy_to_gym`, used by the gym screen later.

## Acceptance criteria

1. **Given** a step whose exercise is on a live machine in the gym, **when** fitted, **then** it is `Ready` with the step's own machine if that one is here, else the first machine here by name. Check: test
2. **Given** a gym with no live machine, **when** any plan is fitted, **then** every step is `Unknown`. Check: test
3. **Given** an exercise listed on no live machine anywhere, **when** fitted, **then** it is `Unknown`. Check: test
4. **Given** an exercise on machines in other gyms only, **when** fitted, **then** it is `Missing`, and proposals come in tier order: same primary muscle, then shared muscle, then shared effective type. Check: test
5. **Given** two candidates in one tier, **when** ranked, **then** the ties are broken by: not in the plan, same measure, more shared muscles, same kind, name ignoring case, id. Check: test
6. **Given** more than three candidates, **when** fitted, **then** only three are returned, each with a machine here and its reason. Check: test
7. **Given** an original with no muscles and no types, **when** fitted, **then** candidates whose effective types contain the plan's type are proposed; with no plan type, the proposals are empty. Check: test
8. **Given** a soft-deleted original exercise, **when** fitted at any gym, **then** it is `Missing` with proposals from its stored muscles. Check: test
9. **Given** fits for a plan, **when** a workout starts, **then** each step gets the `Ready` machine or none, never a machine of another gym, and `replaces` is empty; old workout JSON without `replaces` loads. Check: test
10. **Given** a machine and another gym, **when** `copy_to_gym` runs, **then** the copy has a new id, the other gym, the same exercises, weights and fields (new field ids), no identifiers; `identify` still passes its tests using it. Check: test

## Out of scope

- Remembering replacements per gym; the last-used machine.
- Any screen ([0178](0178-workout-adapts-to-gym.md) uses this).

## Deviations

- `Workout::start` got a parameter `machines: &[Option<RecordId>]` after `plan` (the output of `adapt::resolve`), and the Start screen (`pumpen-web/src/screens/start.rs`) loads exercises and machines to compute it. Without this the workspace would not compile and the app would still copy foreign machines.
- `Workout::add_step` sets `replaces: None`.
