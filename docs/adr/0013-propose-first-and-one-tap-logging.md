# 0013 – Propose first, a tab bar, and one tap per set

| Field | Value |
| --- | --- |
| Status | Accepted, with the order of the owner to set #300 to #310 to `ready` |
| Date | 2026-12-22 |
| Deciders | dnegi-dev |
| Resolves | — |
| Quality goals | 1, 2 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | Parts of [0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md) (start and stop of every set, the hold as the only protection) and of [0012](0012-tap-bar-outside-the-workout.md) (Back and Next on every screen) |

## Context

In a test with personas ([0299](../tasks/0299-everyday-use-design.md)) the app was correct but slow to get into: three taps and a decision to start, two taps per set, the numbers off the screen during a rest, and faces that react only to a swipe and a hold. The owner asked for an app that is easier, better to handle and inviting enough for daily use.

## Decision drivers

1. A planned set takes one tap and one glance.
2. The app can be used without setup and without a plan.
3. A stray touch must not lose data.
4. Patterns that people know from other apps.

## Options considered

### Option A – Polish the current screens

- Good: small changes.
- Bad: the two taps per set, the menu as the first screen and the order of the content stay.

### Option B – Propose first, a dock with one main button, undo

- Good: fewest taps, everything in reach of the thumb.
- Bad: the length of a set is no longer measured by default.
- Bad: a tap by mistake logs a set, which must be easy to take back.

### Option C – Full-screen swipes

- Bad: rejected in 0009 because of the system's edge gestures.

## Decision

We use **Option B**.

- **Today** is the first screen. It proposes a workout, and one tap starts it.
- **Tab bar** with Today, Plans, Progress and More on these four root screens, in every navigation style. It holds no actions. All other screens keep the Back and Next bar or the magic button.
- **Workout:** a fixed dock with rest, reps, weight and **one** main button. One tap logs a set. "Undo" for 5 seconds and a short lock against double taps protect the data. Start and stop can be chosen in Settings. Time-only exercises keep the timer.
- **People** are switched and added with a tap. Swipes stay in the magic button styles.
- **Machines** are created silently when an exercise needs one.
- Deleting data and finishing a workout still ask in a `Dialog`.

## Consequences

- Positive: about half the taps for a workout; no setup before the first set.
- Negative: sets logged with one tap have no length, so their time is 0. Volume, bests, rest and the workout's duration do not depend on it.
- Negative: two ways to log have to be kept working.
- Follow-up: the magic button styles use the same screen, with the dock but without its button row.
