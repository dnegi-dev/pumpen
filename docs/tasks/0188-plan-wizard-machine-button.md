# 0188 – Plan wizard: one tap to choose a registered machine

| Field | Value |
| --- | --- |
| Issue | #188 |
| Related | [0160](0160-pick-registered-machine.md), [0177](0177-plan-step-from-library.md), [0044](0044-screen-plan-wizard.md) |

## Goal

When the owner builds a plan, choosing an already registered machine is one tap from the wizard, not hidden behind a button that reads "Scan or type a machine".

## Context

[0160](0160-pick-registered-machine.md) put "Choose from my machines" inside Identify (intent Pick). In the plan wizard (`screens/plan.rs`) the only way there is the plain button "Scan or type a machine", which then asks "Which gym are you in?" (with two or more gyms) before the choice appears. The owner reads that button as "scan again" and does not find the list. Since [0177](0177-plan-step-from-library.md) the wizard offers "Choose an exercise" as the main button.

## Acceptance criteria

1. **Given** the plan wizard step for adding exercises, **when** it opens, **then** it offers three clearly named ways: choose an exercise, choose from my machines, scan or type a machine. Check: phone
2. **Given** "Choose from my machines", **when** tapped, **then** Identify opens directly on the list of registered machines (after the gym question only if more than one gym exists and no workout is running), without the scan and type controls first. Check: phone
3. **Given** a machine picked from the list, **when** it is tapped, **then** the wizard continues exactly as after a scan (exercise choice, sets, reps). Check: phone
4. **Given** the Workout's "Add a machine", **when** it opens Identify, **then** it behaves as before. Check: phone
5. **Given** the owner has no registered machines, **when** the list opens, **then** the existing empty note appears. Check: phone

## Out of scope

- Searching or filtering the list.
- Changing scanning, typing or the exercise library.

## Deviations

None. A new intent `IdentifyIntent::PickRegistered` opens Identify on the registered-machines list; `Pick` is unchanged.
