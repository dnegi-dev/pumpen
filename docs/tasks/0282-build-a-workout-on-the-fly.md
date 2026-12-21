# 0282 – Build a workout on the fly

| Field | Value |
| --- | --- |
| Issue | #282 |
| Related | [0042](0042-screen-start-workout.md) (start screen), [0035](0035-core-plans-and-workout-structure.md) (`add_step`), [0258](0258-workout-set-table-and-extra-sets.md) (Go to exercise, extra sets), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

When the owner starts a workout without a plan, they can build it while training: add machines by scanning the QR code, by typing the machine number, by picking a registered machine or by creating a new one, in any mix, and add exercises that need no machine. Each addition takes the owner straight to the new exercise.

## Context

- The start screen already lets the owner choose no plan. `Workout::start` then makes a workout with no steps, and `Workout::add_step` adds one step at the end with targets (`crates/pumpen-core/src/workout.rs`).
- The workout screen shows "This workout has no exercise yet." and one button, "Add a machine". It opens `Screen::Identify(IdentifyIntent::Pick)`; `Workout::add_machine` and `add_step` in `screens/workout.rs` turn the picked machine into a step with `NEW_STEP_SETS` x `NEW_STEP_REPS` (3 x 10). A machine with several exercises asks which one.
- `screens/identify.rs` with `Pick` already offers scan, machine number, "Choose from my machines" and, for a code nobody knows, linking it to an existing machine or making a new one from the name plate. `PickRegistered` opens on the list of registered machines.
- Exercises that are not of kind Machine (dumbbell, barbell, other) log without a machine (`is_free`), but nothing can add such an exercise to a workout without a plan.
- The owner can choose the navigation style in Settings (held, instant, bar). The addition must work in all three; in the bar style the bar keeps Back and Next.
- UI rules: every element is a component of `pumpen-ui`, screens use no HTML tags in `view!`, no domain words in `pumpen-ui`, a `Dialog` before an action deletes or overwrites data.

## Acceptance criteria

1. **Given** a workout without steps, **when** the workout screen opens, **then** it says what to do ("Add what you train first.") and offers these choices as one group of rows: Scan QR code, Machine number, My machines, New machine, Exercise without a machine. Check: phone
2. **Given** the workout has steps, **when** the owner opens "Go to exercise" (or the options in the bar style), **then** the same group is offered at the end under "Add". Check: phone
3. **Given** "Scan QR code", **when** it is chosen, **then** the identify screen opens with the camera already running; a known machine is added, an unknown code goes through the existing link or create step, and the workout shows the new exercise afterwards. Check: phone
4. **Given** "Machine number" or "My machines", **when** a machine is chosen, **then** it is added the same way as a scanned one. Check: phone
5. **Given** "New machine", **when** the owner saves the new machine with at least one exercise, **then** it is added to the workout at once and the owner does not have to pick it again. Check: phone
6. **Given** "Exercise without a machine", **when** the owner chooses an exercise whose kind is not Machine from the exercise list, **then** a step without a machine is added. Exercises of kind Machine are not offered here. Check: phone, and a test for the filter
7. **Given** a machine or exercise was added, **when** the workout screen returns, **then** the new step is the current one and the carousel is on it, whatever step was current before. Check: phone
8. **Given** the machine or exercise is already a step of this workout, **when** it is added again, **then** no second step is made: the workout goes to the existing step and says "Already in this workout." Check: test for the pure rule, phone
9. **Given** a machine with several exercises, **when** it is added, **then** the owner chooses the exercise as today; with one exercise nothing is asked. Check: phone
10. **Given** the owner has done the exercise before, **when** it is added, **then** the step starts with the number of sets of the last session (at least 1) and that session's rep target; without history it is 3 x 10. Check: test
11. **Given** any navigation style, **when** the owner adds exercises, **then** every action works with the controls of that style and the bar never covers the group of rows (also at 200 % UI size on 390 px). Check: phone
12. **Given** a camera that is refused or missing, **when** "Scan QR code" is chosen, **then** the identify screen still allows the machine number and the list, as today. Check: phone
13. **Given** a plan workout, **when** the owner adds an exercise, **then** the same actions work and the plan is not changed. Check: phone

## Out of scope

- Saving the built workout as a plan afterwards (a possible follow-up task).
- Editing the targets of a step; the owner can already do more sets than the target.
- Reordering or removing steps.
- Changes to the identify screen beyond starting the camera at once for this entry.
- Changes to the data format. A step without a machine already exists; no new field and no migration.

## Deviations

- **Route for "New machine".** Two new `IdentifyIntent` values: `PickNew` opens the identify screen on the existing "Make a new machine" form (the form of the link step, now without a code to link), and `PickScan` opens it with the camera already running. Both hand the machine back like `Pick`. "Machine number" uses `Pick`, "My machines" uses `PickRegistered`.
- **Go to exercise** now shows whenever no set runs, also with one step, so "Add" is reachable. The add rows are a `MenuGroup` "Add" at its end (no chevrons in the dialog, so words do not break at 200 %).
- **Sets and reps from the last session.** The number of stopped sets of the last session and the reps of its first stopped set (a step's own target is not stored on a set). Without history 3 x 10.
- **A picked machine fills the current step** only when that step has no machine and no set and the machine already has its exercise; otherwise (and always for a step with a machine) a new step is added. The "Add a machine" of a step without a machine and "It is here: scan it" keep their old behaviour.
- **Duplicate rule** is `Workout::step_for` (same exercise and same machine, or none). The message "Already in this workout." is the banner.
- Pure rules with tests are in `pumpen-core/src/workout.rs`: `Workout::step_for`, `targets_from_last`, `free_exercises`.
- Checked in Chromium (390x844): bar, instant and held style at 100 % and 200 %; empty workout, all five choices (scan only up to the photo step, the headless browser has no camera), the same machine and the same free exercise twice, a machine with two exercises, adding while another step is current. Not checked: a real camera scan, and held moves on the identify screen (the number lookup was used in the bar style).
