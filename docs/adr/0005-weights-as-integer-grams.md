# 0005 – Store weights as integer grams, show kg, and give every machine its own list of weights

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | — (domain decision, needed before the first record format; see [ADR 0003](0003-indexeddb-records-saved-immediately.md) and [ADR 0004](0004-json-backup-and-sets-csv-export.md)) |
| Quality goals | 1, 4 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — |

## Context

Every set carries a weight, and PRs, volume and progress charts are computed from it. Once stored, the format is hard to change, because migrations and backups of every older version must keep working (ADR 0003, ADR 0004).

What the owner sees in the gym:

- Machines usually show kg, but some were **built in lb steps**. They are labelled in kg, yet one plate is 10 lb = 4.5359237 kg. A fixed kg step drifts away from the printed labels as the stack gets heavier.
- Some machines show only a **pin position or level number**, with no weight at all.
- Small **add-on plates** are sometimes added to a stack.

Logging must stay fast, with swipe steps instead of typing (quality goal 1). Plans are built from machine data (quality goal 4). When the overview says a machine is identified by QR code or machine number ([overview section 6.2](../architecture/overview.md#62-machine-identification)), that can also supply its weights.

## Decision drivers

1. **Exact:** sums, PRs and comparisons never suffer from rounding errors.
2. **Matches the machine:** the values pumpen offers are the ones printed on the stack.
3. **Fast input:** one swipe moves to the next real weight.
4. **Simple UI:** one unit everywhere.

## Options considered

### Option A – Integer grams, kg in the UI, a weight list per machine, "level" as a separate measure

- Good: integer arithmetic is exact. lb-built stacks are stored exactly, to the gram.
- Good: swiping through the machine's real weights matches the labels.
- Bad: each machine needs a weight list, so good defaults are essential.

### Option B – Decimal kilograms (floating point)

- Good: simple.
- Bad: floating-point sums can be off, e.g. `0.1 + 0.2 ≠ 0.3`. Comparing for PRs needs a tolerance.

### Option C – Value and unit as entered (e.g. "135 lb")

- Good: keeps exactly what was typed.
- Bad: every comparison and sum needs a conversion first, and two units mixed in one exercise are easy to get wrong.

### Option D – One step size per machine or globally

- Good: less configuration.
- Bad: computed values don't match lb-built stacks or irregular stacks, so the app shows weights the machine doesn't have.

## Decision

We use **Option A**.

### Storage

- A weight is an **integer number of grams**: the newtype `Grams` in `pumpen-core`. No floating-point type is ever used for a stored or compared weight. Bodyweight in body metrics uses `Grams` too.
- lb values are converted with 1 lb = 453.59237 g, and each value is rounded to the nearest whole gram (10 lb → 4536 g).
- Each exercise has a **measure**:
  - **weight** (`Grams`), or
  - **level** (the newtype `Level`, whole numbers only: 1, 2, 3 …).
  
  PRs and progress compare values only within the same exercise and measure.

### Display and input

- The UI shows and accepts **kg only**.
- Weights are shown **rounded to 0.1 kg**, half up (4536 g → "4.5 kg", 22 680 g → "22.7 kg"). The stored value stays exact.
- **Every machine has its own list of available weights**, as grams in ascending order. The list is either:
  - generated from a start, a step and a count in **kg or lb**, where each value is computed from the start directly so rounding doesn't add up, or
  - entered value by value, as printed.
- Swiping moves to the next or previous weight in the list.
- A tap allows **typing any weight** for that one set, e.g. with an add-on plate, up to 0.001 kg. It is stored exactly.

### Defaults for new machines and exercises

Used in this order:

1. data from the detected machine (QR code or machine number), when it contains weights;
2. the default list for the type of machine (e.g. a selectorized stack or a cable tower);
3. the default list for the type of exercise (e.g. dumbbell or barbell);
4. a global fallback.

The default lists live in `pumpen-core`. Their values are chosen in the task that implements them.

### Exports

For [ADR 0004](0004-json-backup-and-sets-csv-export.md):

- The JSON backup stores `weight_g` (integer) or `level` (integer).
- The sets CSV has a `weight_kg` column with the exact value (e.g. `61.25`), not rounded to 0.1, plus a `level` column.

## Consequences

- Positive: PRs, volume and charts are exact, and lb-built stacks match their labels to the gram.
- Positive: the compiler keeps grams and levels apart, so they can't be mixed or added by mistake.
- Negative: showing 0.1 kg hides finer differences. A set of 61.25 kg shows as "61.3 kg", while the backup and CSV keep 61.25.
- Negative: a machine's weight list is extra setup. Defaults and machine data must cover most cases.
- Negative: there is no lb display. Adding one later is a UI change, because storage stays in grams.
- Follow-up:
  - Open: exercises with no weight at all (bodyweight, e.g. push-ups) and assisted machines (negative weight?) are not decided here.
  - ADR on QR scanning and machine data (R4, R5): which weight information can be read from a machine.
  - Task: `Grams`, `Level` and the weight-list types in `pumpen-core`, with default lists and tests.

## Enforcement

- **Compiler:** weights are only `Grams` and levels only `Level`, newtypes without implicit conversion. Mixing them doesn't compile.
- **Automated:** unit tests in `pumpen-core` cover the lb conversion (10 lb → 4536 g), list generation without accumulated rounding, display rounding (4536 g → "4.5 kg") and parsing of typed kg values.
- **Review:** no `f32`/`f64` is used for stored or compared weights (a [Definition of Done](../definition-of-done.md) code review).
