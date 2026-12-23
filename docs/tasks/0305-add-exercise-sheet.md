# 0305 – Workout: add an exercise from a searchable list

| Field | Value |
| --- | --- |
| Issue | #305 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0282](0282-build-a-workout-on-the-fly.md), [0301](0301-core-train-without-machine-setup.md) |

## Goal

Someone at a machine without a plan taps its exercise and trains. Scanning is a shortcut, not a step.

## Context

The empty workout shows five equal rows about codes, numbers and machines. "Exercise without a machine" ends in "Add one under Exercises" when there is none. The new-machine form requires a maker, and its error appears off screen. Needs #301, #302 and #304.

## Design

- **`AddExerciseSheet`** in `screens/add_exercise.rs`, reusable (workout and plan editor): a search field, the button "Scan", "Recent" with the last value, then all exercises by muscle, each with a `Badge`. A name that is not found offers `Create "Hip thrust"`, which asks only what it trains and how it is measured, both already filled in.
- **A tap adds the exercise and goes to it.** `ensure_machine` creates the machine silently when one is needed; a starter exercise is saved to the library at the same time. When the exercise is already in the workout, the sheet closes and goes there.
- **"Scan"** opens the scanner with "Type the number" and "My machines" below the picture.
- **An empty workout** opens this sheet by itself. Behind it the page says "What are you training first?" with one button "Pick an exercise". There is no "Log set", no "Done" and no Finish button beside it.
- **"Add a machine" messages go away:** a step whose exercise has no machine at this gym gets a quick machine at its first set. The proposals of 0178 stay available under "Machine and options".
- **New machine form** (`identify.rs`): one field "Name" with the exercise below; maker, model and the measure are in a `Disclosure` "More details". Errors show at the field, and the page scrolls to the first one.

## Acceptance criteria

1. **Given** a phone with nothing but a person and a gym, **when** "Just train" is used, **then** the first set of Leg press can be logged after 3 taps (Just train, Leg press, Log set). Check: browser
2. **Given** a running workout, **when** another exercise is added, **then** it takes at most 3 taps from the workout screen. Check: browser
3. **Given** "leg" in the search, **then** only matching exercises are shown, own and starter ones, none twice. Check: browser
4. **Given** a name that does not exist, **when** it is created, **then** it can be logged at once and is in the library. Check: browser
5. **Given** an exercise already in the workout, **when** it is picked, **then** no second step appears. Check: browser
6. **Given** the new-machine form, **when** only a name and an exercise are given, **then** it is saved; an error is always on the screen. Check: browser
7. **Given** a scanned code that is unknown, **then** the new-machine form opens with the code linked, as today. Check: browser with a fake camera picture

## Out of scope

- Pictures of the exercises.
- Changing the scanner.

## Deviations

- The sheet is reusable but only the workout uses it; the plan editor keeps its own list.
- An empty workout has "Pick an exercise" in the dock (on the page in the magic button styles) and no "Exercises" button. So that it can still be thrown away, the sheet offers "Discard workout" while the workout has no exercise. To add a second person, pick an exercise first.
- The add sheet has no "New machine", "Machine number" or "My machines" rows any more: the number and the machines are below the camera of "Scan", a new machine comes from a number or code nobody knows.
- A new exercise is created as a machine exercise, or as one without a machine when it is measured by time only. The muscle is guessed from a shared word in a name, else "Chest".
- Scanning another machine for an exercise that is in the workout still adds it for that machine, as before; "no second step" holds for the list.
- The form for a new machine shows storage and code errors twice, at the top and above "Create machine".
- Criterion 7 was checked with a typed number, not with a camera picture.
