# 0014 – Remove the magic button navigation

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-23 |
| Deciders | dnegi-dev |
| Resolves | — |
| Quality goals | 1, 2 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | [0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md) and the choice of a navigation style in [0012](0012-tap-bar-outside-the-workout.md); the magic button exceptions in [0013](0013-propose-first-and-one-tap-logging.md) |

## Context

The workout began as a screen driven by swipes from a floating button ([0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). Since [0012](0012-tap-bar-outside-the-workout.md) the bar is the default, and since [0013](0013-propose-first-and-one-tap-logging.md) every screen has one main button at a fixed place. The magic button stayed as a setting with two variants. After using the redesign the owner said it does not fit any more and can go.

## Decision drivers

1. One way to operate the app that is always the same.
2. Less code and fewer combinations to test: every screen had to work in three styles.

## Options considered

### Option A – Keep it as a setting

- Good: nobody has to get used to something new.
- Bad: three styles for every new screen. The last layout errors were found only in the magic button styles or at 200 %.

### Option B – Remove it

- Good: one style, less code, a shorter Settings screen.
- Bad: anyone who chose it has to change over.

## Decision

We use **Option B**.

- There is one navigation: the tab bar on the four root screens, the Back and Next bar on all others, and the dock in the workout.
- The magic button, the avatar carousel, held moves and the hold time of a person are removed, together with the setting.
- These gestures stay: swipe a row to remove it, swipe a value to step it, and drag a row to another place. Each has an equivalent that needs only taps.

## Consequences

- Positive: a new screen has to be checked in one style.
- Negative: a phone set to a floating button shows the bar after the update, without a question.
- Neutral: the stored fields `nav_style` and `hold_time` are ignored when read and no longer written. The format version stays 3.

## Enforcement

- **Automated:** a test loads settings and people saved with the old fields.
- **Review:** no gesture without an equivalent by tap.
