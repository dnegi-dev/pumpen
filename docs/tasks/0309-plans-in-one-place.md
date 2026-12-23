# 0309 – Plans: build one in one place, with weight and minutes

| Field | Value |
| --- | --- |
| Issue | #309 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0044](0044-screen-plan-wizard.md), [0145](0145-plans-list-screen.md), [0177](0177-plan-step-from-library.md) |

## Goal

A paper plan from the physiotherapist ("leg press 3 × 12 at 30 kg, bike 10 minutes") can be entered in one go, and a plan can be started from its own page.

## Context

The careful persona needed 55 actions. "Choose an exercise" ended in "No exercises yet. Add some under Exercises on Home", and following that threw away the plan's name. A plan has no weight and no minutes: the bike asks for "Reps 10". Opening a plan lands in step 2 of a wizard. Needs #300, #301, #302, #305 and #306.

## Design

- **Data:** `PlanStep` and workout `Step` get optional `target_weight: Option<Grams>` and `target_seconds: Option<u32>` with `#[serde(default)]`. No format bump. `Workout::start` copies them.
- **Prefill:** the person's last value or suggestion wins. `target_weight` is used when the person never did the exercise. A step with `target_seconds` shows the minutes in the dock ("Log 10 min").
- **Plan page** (`Screen::Plan(id)`), opened from the list: name, last trained, exercises with "3 × 12 · 30 kg" or "10 min", the main button **"Start"**, and "Edit".
- **Editor**, one screen instead of the wizard: name, the list of exercises, "Add exercise" with the sheet of #305 (it stays open to add several; each tap adds a check mark). A tap on an exercise opens a sheet with steppers for sets, reps and weight, or minutes, plus "Remove", "Move up" and "Move down". Swipe to remove stays.
- **Nothing is lost:** the draft is kept in `AppState` until it is saved or discarded. Leaving with changes asks "Save plan?" with Save, Discard and Keep editing.
- An empty name is proposed as in #308. The workout type is an optional row "Type".
- **List:** each plan is a card with its name, the first exercises, "next up" or the last day, and a "Start" button. Week plan templates move below the plans as "Start from a template". Templates make empty plans; their cards say "Add exercises" in place of "Start".

## Acceptance criteria

1. **Given** a new phone, **when** leg press 3 × 12 at 30 kg, seated row 3 × 12 at 25 kg and bike 10 min are entered, **then** it takes at most 25 actions and never leaves the editor. Check: browser, with the count in the PR
2. **Given** that plan, **when** it is started, **then** the first set is prefilled with 12 × 30 kg and the bike offers "Log 10 min" once. Check: browser and test of the prefill rule
3. **Given** a person with an earlier value, **then** that value or its suggestion wins over the plan's. Check: test
4. **Given** plans and workouts saved before this task, **then** they load unchanged, and an export with the new fields imports again. Check: test and browser
5. **Given** an unsaved draft, **when** Back, a tab or a reload is used, **then** Back and tabs ask, and after a reload the draft may be gone. Check: browser
6. **Given** a plan, **then** it can be started with one tap from the list and from its page. Check: browser
7. **Given** 200 %, **then** the list and the editor have no cut-off text. Check: browser

## Out of scope

- Fixed weekdays for plans, supersets, a different weight per set.

## Deviations

- The editor has no tab bar (ADR 0013 puts it on the four root screens only), so it is left by
  Back: the tap bar, the magic button or the system back. All three ask "Save plan?". A reload
  drops the draft.
- Save is in the tap bar (and on the magic button), next to Back. It needs at least one exercise,
  so a plan made from a template cannot be saved while it is still empty.
- A plan without any exercise name to go by is called "My plan".
- A weight of 0 takes the planned weight back.
- A picked exercise starts with 3 × 10, a timed one with one set of 10 minutes. A scanned machine
  stays the machine of its step; an exercise from the list gets no machine until it is trained.
- A second tap on a checked exercise in the sheet does nothing; it is removed in the editor.
- A step whose exercise was replaced in a workout ignores the planned weight and time, and
  keeping the replacement in the plan clears them.
- "Save as plan" keeps the length of the last set of a timed exercise as its planned time.
- Today's card shows the planned weight or minutes for an exercise that was never done.
