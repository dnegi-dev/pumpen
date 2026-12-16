# 0177 – Plan wizard: add a step from the exercise library

| Field | Value |
| --- | --- |
| Issue | #177 |
| Related | [0170 design](0170-exercise-gym-mapping-design.md#plan-step), [0171](0171-core-muscle-groups-and-exercise-attributes.md), [0044](0044-screen-plan-wizard.md), [0160](0160-pick-registered-machine.md) |

## Goal

A plan is built from exercises, not from machines: the owner can add a step by picking an exercise, without being at a machine. The machine is chosen per gym when the workout starts.

## Context

The wizard's step "Add exercises" (`screens/plan.rs`) adds a step only by identifying a machine and picking one of its exercises, so every step stores a machine. `PlanStep.machine` is optional already; after [0172](0172-core-adapt-plan-to-gym.md) it means "preferred machine".

## Acceptance criteria

1. **Given** the step "Add exercises", **when** it shows, **then** there are two actions: "Choose an exercise" and the existing "Scan or type a machine". Check: phone
2. **Given** "Choose an exercise", **when** tapped, **then** a `Dialog` lists the live exercises grouped by primary muscle; picking one asks for sets and reps like today and adds a step with `machine: None`. Check: phone
3. **Given** a step without a machine, **when** listed, **then** its subtitle shows the targets and the primary muscle instead of a machine name. Check: test (subtitle) and phone
4. **Given** no exercises yet, **when** "Choose an exercise" is tapped, **then** the `Dialog` says so and offers only Cancel. Check: phone

## Out of scope

- Creating an exercise from inside the wizard (the library does that).

## Deviations

- The "Scan or type a machine" button is now the plain (secondary) one, and a caption explains both paths.
- The dialog reuses the grouping of the Exercises list (`exercises::group_by_muscle`), so its group headers and order are the same.
