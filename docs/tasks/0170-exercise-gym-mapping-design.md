# 0170 – Exercises, gyms and a workout that adapts to the gym (design)

| Field | Value |
| --- | --- |
| Issue | #170 (design, no code) |
| Related | [0140](0140-navigation-redesign.md), [0162](0162-workout-types.md), [0160](0160-pick-registered-machine.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner keeps a library of exercises that exists on its own, links exercises to machines and machines to gyms when it is convenient, and gets a workout that fits the gym he is in: each plan step shows the machine to use there, or says clearly that the exercise is not possible there and proposes a replacement that trains the same thing. This task is the design only; tasks 0171 to 0178 implement it.

## Current state

What exists today, read from the code at `a682469`.

| Concept | Where | Today |
| --- | --- | --- |
| Exercise | `pumpen-core/src/exercise.rs` | A record in the store `exercises` with `name`, `kind` (`ExerciseKind`: machine, dumbbell, barbell, other), `measure` (`Measure`: weight, level, duration) and `aliases`. No muscle group, no workout type. Names are unique ignoring case (`person::validate_name`). |
| Machine → exercises | `pumpen-core/src/machine.rs` | `Machine.exercises: Vec<RecordId>` lists the exercises done on the machine. They are edited on the machine's sub-page Exercises (`pumpen-web/src/screens/machine/exercises.rs`), which is also **the only place where an exercise can be created**. |
| Gym → machines | `pumpen-core/src/machine.rs`, `gym.rs` | Each machine belongs to exactly one gym (`Machine.gym: RecordId`). `identify` copies a machine of another gym with the same QR text into the active gym (`Identification::CopyFromOtherGym`), with fresh ids for its setting fields. |
| Gym | `pumpen-core/src/gym.rs` | A record with `name`, optional `position`, `aliases`. Gyms are created in the first start wizard (`screens/first_start.rs`), in Start workout (`screens/start.rs`, "add gym") and in Identify's gym picker. **There is no screen to rename, locate or remove a gym.** |
| Machines list | `pumpen-web/src/screens/machines.rs` | Every machine, grouped by gym name (`group_by_gym`); the bar's Next is "Scan". |
| Plan step | `pumpen-core/src/plan.rs` | `PlanStep { exercise, machine: Option<RecordId>, target_sets, target_reps }`. A plan already references the **exercise**; the plan wizard (`screens/plan.rs`) fills `machine` because each step is added by identifying a machine and picking one of its exercises. |
| Workout type | `pumpen-core/src/workout_type.rs` | Six built-in keys (`push`, `pull`, `legs`, `upper`, `lower`, `full_body`) plus own types in the store `workout_types`. Only a **plan** has a type (`Plan.workout_type`); an exercise has none. |
| Workout | `pumpen-core/src/workout.rs` | `Workout::start(gym, plan, …)` copies each plan step, **including its machine**, into a `Step`. A step whose machine is in another gym is used as is. A step without a machine cannot log a set: "This exercise needs a machine first. Use Add a machine." (`screens/workout.rs`). |
| Home | `pumpen-web/src/screens/home.rs` | Hero tile Start workout, tiles Machines and Plans with a count, a Settings row. |
| Format version | `pumpen-core/src/migration.rs` | `FORMAT_VERSION = 2`; step `v1_to_v2` is empty (it added the store `workout_types`). |

So the links the owner asks for exist in part: exercise ↔ machine (on the machine) and machine → gym (one gym per machine). Missing are: creating exercises without a machine, saying what an exercise trains, managing gyms, and using these links when a workout starts.

## Inspiration

Only pages opened while writing this spec are listed. Several official help pages (Fitbod help centre and blog, Hevy help centre, Strong help) returned 403 or 404 and are not relied on.

| Source | What it shows | What pumpen takes |
| --- | --- | --- |
| [JEFIT exercise database](https://www.jefit.com/exercises?page=18) | Two filters, "Select by Muscle" (Abs, Back, Biceps, Cardio, Chest, Forearms, Glutes, Shoulders, Triceps, Upper Legs, Lower Legs) and "Select by Equipment"; each exercise shows one muscle group and one equipment label | A short fixed list of about a dozen muscle groups is enough to group and match exercises |
| [Fitbod on the App Store](https://apps.apple.com/sg/app/id1041517543) | Sessions "custom-built for your fitness level and equipment"; a reviewer notes replacements "that target the same muscle groups" | Equipment per place decides what is offered; "same muscle group" is the replacement rule users expect |
| [Hevy on the App Store](https://apps.apple.com/za/app/id1458862350) | "Create your own custom exercises"; analysis "with muscle group graphs" | Own exercises are first-class; muscle group is the attribute that ties analysis and choice together |
| [Strong on the App Store](https://apps.apple.com/sg/app/id464254577) | "add your own too"; an "Exercise Category in Create Exercise" | Creating an exercise asks one category, not a long form |
| [MacroFactor – exercise you cannot perform](https://help.macrofactorapp.com/en/articles/383-what-should-i-do-if-i-realize-mid-workout-that-i-cannot-perform-an-exercise) | Mid-workout "Swap" shows "smart substitutions", "Replace", and "Find Other Replacements" when the wanted one is missing | One tap on a proposal, a way out to the full list, and the change applies from now on in this workout |

Where pumpen differs: Fitbod's gym profile is a checklist of equipment kinds that the user fills in up front. pumpen's gym knows its **actual machines**, because they were scanned there; the "profile" grows by itself while training, and nothing has to be set up before the first workout.

## Design

### Data model

#### Exercise: a library entity

```rust
pub struct Exercise {
    #[serde(flatten)]
    pub meta: RecordMeta,
    pub name: String,
    pub kind: ExerciseKind,
    pub measure: Measure,
    #[serde(default)]
    pub aliases: Vec<String>,
    /// What it trains: muscle-group keys, the first is the primary one. At most 3. New.
    #[serde(default)]
    pub muscles: Vec<String>,
    /// Workout-type keys set by the owner. Empty means "derived from the primary muscle". New.
    #[serde(default)]
    pub workout_types: Vec<String>,
}
```

- **Muscle groups** follow the pattern of workout types (`workout_type.rs`): a fixed list with stable keys plus own groups as records in a new store `muscle_groups`, names unique ignoring case (built-in names included), 1 to 30 characters. New module `pumpen-core/src/muscle.rs`.
- **Built-in muscle groups** (key → name → default workout types):

  | Key | Name | Default types |
  | --- | --- | --- |
  | `chest` | Chest | push, upper, full_body |
  | `back` | Back | pull, upper, full_body |
  | `shoulders` | Shoulders | push, upper, full_body |
  | `biceps` | Biceps | pull, upper |
  | `triceps` | Triceps | push, upper |
  | `forearms` | Forearms | pull, upper |
  | `core` | Core | full_body |
  | `glutes` | Glutes | legs, lower, full_body |
  | `quads` | Quads | legs, lower, full_body |
  | `hamstrings` | Hamstrings | legs, lower, full_body |
  | `calves` | Calves | legs, lower |
  | `cardio` | Cardio | full_body |

  An own muscle group has no default types.
- **Effective workout types** of an exercise (`muscle::effective_types`): its own `workout_types` when not empty, else the default types of its primary muscle, else none. So the type link works with zero setup, and the owner can override it.
- An exercise is still created without any of these: `muscles` and `workout_types` may stay empty.

#### Machine ↔ exercise

Unchanged: `Machine.exercises`. The link is now also editable from the exercise's side (its "On machines" group), and it is made lazily (see [First run](#first-run-and-lazy-mapping)).

#### Gym ↔ machine

Unchanged: `Machine.gym`, one gym per machine. A machine is a physical station with its own weights, setting fields and QR codes ([ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md)); two gyms never share one. "Map a machine to a gym" therefore means one of:

1. **Scan it there** (existing): the machine is created in the gym where it is scanned.
2. **Copy from another gym** (new action): a copy in this gym with the same name, maker, model, type, exercises, weights and setting fields (fresh field ids), and no identifiers. Core function `machine::copy_to_gym`, extracted from the existing `CopyFromOtherGym` branch of `identify`.
3. **Move to another gym** (new action on the machine's Details): changes `Machine.gym`, for a machine filed under the wrong gym.

A many-to-many link was rejected: it would share weights and settings between physical machines that differ.

#### Plan step

`PlanStep` keeps referencing the exercise. `machine` changes its meaning from "the machine of this step" to "the machine preferred when it is in the workout's gym". The plan wizard may now add a step from the exercise library with `machine: None`. No field changes, so no record changes.

#### Workout step

```rust
pub struct Step {
    pub id: RecordId,
    pub exercise: RecordId,
    #[serde(default)]
    pub machine: Option<RecordId>,
    pub target_sets: u32,
    pub target_reps: u32,
    /// The plan's exercise this step stands in for, when the owner accepted a replacement. New.
    #[serde(default)]
    pub replaces: Option<RecordId>,
}
```

`Workout::start` takes the machines the adaptation resolved (see below) instead of copying the plan step's machine blindly.

#### Format version

`FORMAT_VERSION` goes from 2 to 3 with an empty step `v2_to_v3`, as in [0162](0162-workout-types.md): the new store `muscle_groups` is created by the IndexedDB upgrade, which runs only on a version change. All new fields are `#[serde(default)]`, so v1 and v2 data and backups load unchanged (empty muscles, no types, no `replaces`). A v3 backup fixture joins the backup tests.

#### Soft delete rules

All removals are soft deletes (`RecordMeta::soft_delete`) and ask first in a `Dialog` (AGENTS.md).

| Removed | What happens | Dialog text names |
| --- | --- | --- |
| Exercise | Hidden from the library and every picker. `Machine.exercises` and plan steps keep its id; readers skip deleted exercises on machines. A plan step with it shows "Removed exercise" and the adaptation treats it as missing everywhere, with proposals. Logged sets keep showing its name. | "Used in 2 plans, on 3 machines" |
| Machine | Existing behaviour. Its links go with it; steps that used it resolve again. | unchanged |
| Gym | The gym and its live machines are soft-deleted. Past workouts keep their gym id and name. The last live gym cannot be removed (the row is not shown). | "Removes Gym B and its 14 machines. Past workouts stay." |
| Own muscle group | Soft delete, and the key is removed from every exercise that had it (like `workout_type::remove`). The changed exercises are saved. | "3 exercises use it" |
| Own workout type | Existing behaviour (plans), plus the key is removed from `Exercise.workout_types`. | unchanged |

Undo and restore are out of scope; Backup's existing "clean up" purges soft-deleted records.

### Adaptation algorithm

New module `pumpen-core/src/adapt.rs`, pure functions over slices, no I/O, unit-tested natively.

```rust
pub const MAX_PROPOSALS: usize = 3;

pub enum Fit {
    /// A live machine in this gym has the exercise.
    Ready { machine: RecordId },
    /// pumpen cannot tell: the gym has no machine yet, or the exercise is on no machine anywhere.
    /// The workout behaves as today ("Add a machine").
    Unknown,
    /// The exercise is on machines elsewhere (or removed) and on none here.
    Missing { proposals: Vec<Proposal> },
}

pub struct Proposal {
    pub exercise: RecordId,
    pub machine: RecordId,
    pub reason: Reason,
}

pub enum Reason {
    SamePrimaryMuscle(String), // muscle key
    SharedMuscle(String),      // muscle key
    SameType(String),          // workout-type key
}

pub fn fit_plan(plan: &Plan, gym: &RecordId, exercises: &[Exercise], machines: &[Machine]) -> Vec<Fit>;
pub fn fit_step(step: &PlanStep, plan: &Plan, gym: &RecordId, exercises: &[Exercise], machines: &[Machine]) -> Fit;
```

Only live records count (not soft-deleted). "Here" means a live machine whose `gym` is the given gym.

1. **Machine for an exercise here** (`machine_here`): the step's own `machine` if it is live, here and lists the exercise; otherwise the live machine here that lists the exercise, first by name ignoring case, then by id. None if there is none.
2. **Fit of a step:**
   - The exercise is live and has a machine here → `Ready`.
   - The gym has no live machine at all → `Unknown` (a new or unmapped gym never shows warnings).
   - The exercise is live and listed on no live machine in any gym → `Unknown` (bodyweight work, or not linked yet).
   - Otherwise (on machines elsewhere only, or removed) → `Missing` with proposals.
3. **Candidates:** live exercises other than the original that have a machine here.
4. **Tiers**, best first; a candidate takes its best tier, and candidates in no tier are dropped:
   1. Same primary muscle as the original.
   2. Shares any muscle with the original.
   3. Shares an effective workout type with the original. When the original has no muscles and no effective types, the plan's `workout_type` stands in: candidates whose effective types contain it.
5. **Ties inside a tier**, in this order: not already a step of this plan first; same `measure` as the original first; more shared muscles first; same `kind` first; name ignoring case; id. The order is total, so the result is deterministic.
6. **Cut:** at most `MAX_PROPOSALS`, each with the machine from rule 1 and its reason.
7. **No candidate:** `Missing { proposals: [] }`. The UI then offers to pick any exercise that is ready here, to scan the machine, or to skip.

A removed original keeps its stored muscles and types (the record still exists), so it still gets proposals. An unknown id (record purged) has no muscles; only the plan-type rule applies.

`adapt::resolve(plan, fits) -> Vec<Option<RecordId>>` gives the machine per step for `Workout::start`: the `Ready` machine, else `None`. A step's machine from another gym is never carried into a workout.

### Screen map and navigation

Home gets two management tiles; each opens a list, and each list row opens a hub. All management screens are at most two levels below Home; cross-links (a gym's machines, an exercise's machine) open existing screens.

```text
Home
├── Start workout (hero) → Start workout → Workout          adapts to the chosen gym
├── Plans      "3 plans"           (unchanged)
├── Exercises  "24 exercises"      NEW tile
│   └── Exercises list, grouped by primary muscle          Next: New exercise
│       ├── New exercise (form)                            Next: Save → Exercise hub
│       └── Exercise (hub)                                 Next: none
│           ├── Details   "Barbell · weight"     Dialog: name, kind, measure
│           ├── Trains    "Chest, Triceps"       Dialog: choice of muscle groups
│           ├── Types     "Push, Upper (auto)"   Dialog: choice of types, "Automatic"
│           ├── On machines (group): one row per machine, by gym; tap → Dialog Open / Unlink
│           │   └── Add to a machine → Identify(Pick) (scan or choose, #160)
│           └── Remove exercise (danger row, Dialog)
├── Machines   "12 machines"       (unchanged; can be filtered to one gym)
├── Gyms       "2 gyms"            NEW tile
│   └── Gyms list                                          Next: New gym (Dialog)
│       └── Gym (hub)                                      Next: none
│           ├── Name      "Gym B"                Dialog
│           ├── Location  "Set" / "Not set"      Dialog: use current position, clear
│           ├── Machines  "14 machines"          → Machines list filtered to this gym
│           │                                      (bar: Scan; row "Copy from another gym")
│           ├── Plans here "3 of 4 plans fit"    Dialog: each plan with "2 missing"
│           └── Remove gym (danger row, Dialog; hidden for the last gym)
└── Settings
    └── App: Muscle groups  "Built-in" / "2 own"   sub-page like Workout types
```

- Home's grid becomes 2 × 2 under the hero: Plans, Exercises, Machines, Gyms, each with a count; Settings stays a row. Four peers is within the three to five destinations of the Android guideline cited in [0140](0140-navigation-redesign.md).
- The exercise hub edits through `Dialog`s, not sub-pages, so it adds no third level.
- Empty states (`EmptyState`): Exercises "No exercises yet. Exercises you add here or on a machine show up in this list." with the action "New exercise". Gyms always has at least one gym after the first start; if not, "No gym yet" with "New gym". A gym with no machines shows "No machines here yet. Scan one while you train here."
- The Exercises list shows a filter field on top only when it has more than 15 exercises.

### First run and lazy mapping

Nothing new is asked before the first workout. The first start wizard is unchanged and there is no setup wizard.

- **Exercises appear by themselves**: every exercise created on a machine (as today) is in the library.
- **Gym → machine** is made by scanning: a machine scanned in Gym B is in Gym B.
- **Exercise → machine** is made when the owner uses it: if a workout step without a machine gets a machine through "Add a machine" and that machine does not list the exercise yet, it is linked, with the toast "Bench press is now on Flat bench".
- **What an exercise trains** is optional. Without muscles, proposals fall back to the plan's type. A "Not set" group at the end of the Exercises list collects these; when names match the starter suggestions, a row "Fill in 5 from suggestions" fills muscles in one tap. It only fills empty fields; a `Dialog` lists the exercises before it saves.
- **Starter suggestions**: a static list of about 40 common exercises (name, muscles, kind, measure) in `pumpen-core/src/exercise_catalog.rs`. It only feeds the typeahead of the name field when creating an exercise ("Bench press – Chest, barbell"); picking one pre-fills the form. Nothing is inserted in bulk.
- **No false alarms**: a gym with no machines, and exercises linked to no machine, give `Unknown`, which looks exactly like today.

### The workout at a gym

**Start workout.** After gym and plan are chosen, a caption under the plan says "2 of 8 exercises are not here. The workout proposes replacements." Nothing blocks the start.

**Workout, step that is `Missing`.** Instead of the set values, the step shows a `Banner`: "Bench press is not at Gym B." Under it, the first proposal as a caption "Proposal: Chest press – also trains Chest" and two buttons:

- **"Use Chest press"**: one tap replaces the exercise of this workout step: `exercise` = the proposal, `machine` = its machine, `replaces` = the original. Toast: "Chest press instead of Bench press". The step's title keeps a small caption "Instead of Bench press".
- **"Other options"**: a `Dialog` with up to two more proposals (each with its reason), "Pick another exercise" (the exercises ready here, grouped by muscle), "It is here: scan it" (Identify(Pick); the scanned machine gets the exercise linked and the step becomes `Ready`), "Skip this exercise" (the existing skip), and, only after a replacement, "Back to Bench press" and "Replace in the plan too".

Rules:

- **Never silent.** A replacement happens only on a tap, and the step always says what it replaced.
- **The plan stays untouched** unless the owner taps "Replace in the plan too", which changes this plan step's exercise for every gym and shows the toast "Plan changed".
- **Taps, not holds.** These are buttons inside the step, like the existing "Add a machine"; nothing is logged or deleted by them, and every change can be undone in the same dialog. The magic button and its held moves (ADR 0009) are unchanged.
- With no proposal, the banner reads "Bench press is not at Gym B. No replacement found." and the first button is "Pick another exercise". If the original trains nothing known, a caption adds "Tell pumpen what Bench press trains" which opens the exercise hub.

### Avoid overwhelm

1. **Nothing up front.** No setup wizard, no required field beyond the exercise name. Every link is made in passing: scanning, picking a machine in a workout, or a suggestion.
2. **Counts, not lists, on hubs.** Home tiles, the gym hub ("14 machines", "3 of 4 plans fit") and the exercise hub show a number or a short summary; the full list is one tap away.
3. **One job per page, at most two levels** for the new screens; edits in `Dialog`s.
4. **Defaults that work.** Workout types follow the primary muscle; the machine at a gym is chosen by rule; only the top proposal is shown.
5. **Progressive disclosure.** The filter field appears after 15 exercises; "Copy from another gym" appears only when another gym has machines; "Remove gym" is hidden for the last gym; own muscle groups live in Settings.
6. **Plain words.** "Trains", "Not here", "Instead of". No "mapping", "profile" or "inventory" in the UI.
7. **No warning without evidence.** `Unknown` never shows a warning.

### Components

No new `pumpen-ui` component is expected: `MenuGroup`, `MenuRow`, `Disclosure`, `Toast`, `PageTitle`, `Dialog`, `Choice`, `TextField`, `Banner`, `EmptyState`, `Tile` cover the screens. A typeahead list under the name field may need a generic `Suggestions` component (rows under a field); if so, task 0174 adds it to `pumpen-ui` first, with no domain words (ADR 0010).

### ADR impact

None. Machines stay in one gym (ADR 0007, 0008), the workout keeps the magic button (ADR 0009), other screens use the bar (ADR 0012), and every removal asks in a `Dialog`.

## Tasks

Two chains plus two side tasks. Chain C (core) shares `pumpen-core/src/lib.rs`; chain W (web) shares `nav.rs`, `app.rs`, `screens/mod.rs` and `home.rs`. Each chain runs on one worker, one PR each, the next after the previous merged.

| # | Title | Scope | Depends on | Files touched | Model | Acceptance summary |
| --- | --- | --- | --- | --- | --- | --- |
| [0171](0171-core-muscle-groups-and-exercise-attributes.md) | Core: muscle groups and what an exercise trains | `muscle.rs`, `Exercise.muscles`/`workout_types`, store `muscle_groups`, format v3 | — | `pumpen-core/src/{muscle.rs (new), exercise.rs, record.rs, migration.rs, backup.rs, workout_type.rs, lib.rs}` | Sonnet | built-ins, own groups, effective types, v2 data loads, backup round trip |
| [0172](0172-core-adapt-plan-to-gym.md) | Core: adapt a plan to a gym | `adapt.rs`, `Step.replaces`, `Workout::start` with resolved machines, `copy_to_gym` | 0171 | `pumpen-core/src/{adapt.rs (new), workout.rs, machine.rs, lib.rs}` | Sonnet | Ready/Unknown/Missing, tiers, ties, cut at 3, no candidate, deterministic |
| [0173](0173-core-starter-exercise-suggestions.md) | Core: starter exercise suggestions | static list and search | 0172 (chain C) | `pumpen-core/src/{exercise_catalog.rs (new), lib.rs}` | Haiku | about 40 entries with valid keys, prefix search ignoring case |
| [0174](0174-exercises-library-and-hub.md) | Exercises: library list, new exercise, exercise hub | screens, Home tile, muscle-group choice and add dialog | 0171, 0173 | `pumpen-web/src/{nav.rs, app.rs, screens/mod.rs, screens/home.rs, screens/exercises.rs (new), screens/exercise.rs (new), screens/muscle_groups.rs (new)}` | Sonnet | list by muscle, create with suggestions, edit by Dialog, link/unlink machines, remove with counts |
| [0175](0175-gyms-list-and-hub.md) | Gyms: list, gym hub, machines per gym | screens, Home tile, Machines filtered by gym, copy and move machine, remove gym | 0172, 0174 | `pumpen-web/src/{nav.rs, app.rs, screens/mod.rs, screens/home.rs, screens/gyms.rs (new), screens/gym.rs (new), screens/machines.rs, screens/machine/details.rs}`, `pumpen-core/src/gym.rs` | Sonnet | rename, locate, filtered machines, copy, move, "plans fit" count, remove gym and its machines |
| [0176](0176-settings-muscle-groups.md) | Settings: own muscle groups | sub-page like Workout types | 0174, after 0175 (chain W) | `pumpen-web/src/{nav.rs, screens/settings.rs}` | Haiku | list, add, remove with count Dialog |
| [0177](0177-plan-step-from-library.md) | Plan wizard: add a step from the library | a step without a machine | 0171 | `pumpen-web/src/screens/plan.rs` | Sonnet | pick an exercise, `machine: None`, scan path kept |
| [0178](0178-workout-adapts-to-gym.md) | Workout adapts to the gym | Start caption, Missing banner, one-tap replace, options Dialog, lazy link | 0172, 0174 | `pumpen-web/src/screens/{start.rs, workout.rs}` | Sonnet | never silent, plan untouched unless chosen, undo, lazy link toast |

Order for one worker per chain: C: 0171 → 0172 → 0173. W: 0174 → 0175 → 0176. 0177 can run beside chain C once 0171 is merged (it touches only `plan.rs`). 0178 starts after 0172 and 0174.

## Open questions

Each has the default this design uses.

1. **One gym per machine or shared machines?** Default: one gym per machine, with "Copy from another gym" and "Move to another gym".
2. **Is an exercise on no machine anywhere available everywhere?** Default: yes (`Unknown`, no warning). Bodyweight and not-yet-linked exercises behave as today.
3. **Does a gym with no machines adapt?** Default: no, everything is `Unknown` until the first machine is scanned there.
4. **Which built-in muscle groups?** Default: the twelve above, English like the rest of the app.
5. **How many muscles per exercise?** Default: up to three, the first is the primary one.
6. **Which machine when several here have the exercise?** Default: the plan step's machine, then by name. Later: the machine last used for that exercise.
7. **Remember a replacement per gym** ("at Gym B always Chest press")? Default: not now; each workout proposes again, and the top proposal is the same one by the deterministic order.
8. **Change the plan from the workout?** Default: only through "Replace in the plan too" in the options Dialog.
9. **Remove the last gym?** Default: not possible; the row is hidden.
10. **Filter field in the Exercises list?** Default: shown above 15 exercises.
11. **Ask for muscles when an exercise is created on a machine?** Default: no; the machine's "New exercise" form stays as it is, and the library's "Not set" group collects them.

## Out of scope

- Exercise history, charts, instructions or videos.
- Equipment kinds per gym (a checklist like Fitbod's); pumpen uses the machines it knows.
- Automatic replacement without a tap.
- Sharing the exercise library between phones beyond what backups already do.
- Creating the issues; the owner decides.

## Deviations

none
