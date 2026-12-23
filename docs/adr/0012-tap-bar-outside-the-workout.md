# 0012 – Tap bar with Back and Next outside the workout

| Field | Value |
| --- | --- |
| Status | Accepted, partly superseded by [0013](0013-propose-first-and-one-tap-logging.md); the choice of a style ended with [0014](0014-remove-the-magic-button.md) |
| Date | 2026-12-13 |
| Deciders | dnegi-dev |
| Resolves | — |
| Quality goals | 1, 2 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | [0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md) for every screen but the workout |

## Context

[ADR 0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md) put one magic button on every screen, with held moves to confirm. It is made for the workout, where the user trains with sweaty hands and looks at the phone for a second. On Home, the wizards, identify, plans and backup the user sits still and reads. There a held move feels slow and hidden: the first start asks the user to hold "Next on the round button", and a plain "Next" is what people expect from a form.

## Decision drivers

1. Quick use: a screen outside the workout reacts at once to a tap.
2. Safe data: deleting or overwriting data still needs a second, deliberate step.
3. The workout stays as it is, with its magic button, held moves and avatar carousel.

## Options considered

### Option A – Magic button everywhere (the status quo of ADR 0009)

- Good: one gesture model for the whole app.
- Bad: held moves slow down simple navigation and wizards, and people do not find them.

### Option B – Tap bar outside the workout, magic button in the workout

- Good: the usual pattern for forms. Back and Next are always in the same place, at least 56 px high.
- Good: the safety of a hold moves to a `Dialog` where data is deleted or overwritten.
- Bad: two input models in one app.

## Decision

We use **Option B**. Every screen except the workout shows a fixed `BottomBar` (`pumpen-ui`) with a Back and a Next button. A tap runs them at once. A screen sets its bar with `use_bar` or `use_next` in `nav.rs`; a screen that sets nothing gets Back in history (hidden on Home) and no Next. Next is labelled by what it does ("Next", "Save", "Start workout", "Look up", "Finish").

The workout keeps the magic button, the held moves and the avatar carousel exactly as [ADR 0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md) says. The 48 CSS px edge rule applies to the workout only.

**Safety replaces the hold.** An action outside the workout that deletes or overwrites data (delete a plan, remove a setting field, restore a backup, clean up) opens a `Dialog` with a clear confirming button (for example "Delete") and "Cancel". The confirming button is the second tap, and Cancel changes nothing. Saving and moving on do not ask. The `Dialog` layer is above the bar, the bar stays clear of the safe-area inset, and pages reserve space for it.

The avatar carousel keeps its own held swipe wherever it is shown, because it is a `pumpen-ui` component with its own confirm.

## Consequences

- Positive: the first start, wizards and lists work with plain taps.
- Positive: the bar is generic and has no domain words ([ADR 0010](0010-generic-ui-components-in-pumpen-ui.md)).
- Negative: the user learns two models. The workout is the only place with the magic button.
- Follow-up: every new screen sets its bar; a new action that deletes or overwrites data asks in a `Dialog`.

## Amendment: navigation style ([#107](../tasks/0107-settings-navigation-style.md))

The owner can choose the floating magic button again outside the workout. Settings has a "Navigation" choice, stored as `AppSettings.nav_style`:

- **Bar** (default): the `BottomBar` as decided above.
- **FloatingHeld**: the magic button, Back on the left move and Next on the right move, held for the person's hold time.
- **FloatingInstant**: the same button, but a move reacts without a hold.

The screens do not change: the same `use_bar` and `use_next` registration drives the bar as buttons and the magic button as moves. A screen with no Next has no right move. An action that deletes or overwrites data still asks in a `Dialog` in every style; the `Dialog` layer is above the magic button.

### Amendment: the workout follows the setting (task 0206)

The workout follows the same choice. Held: the magic button with the person's hold time. Instant: the same button, no hold. Bar: the `BottomBar` with an optional middle button, here Start set or Stop set, between Back and Next exercise, all plain taps. The carousel swipes keep the hold only in the held style. See the amendment in [ADR 0009](0009-swipe-workout-with-magic-button-and-avatar-carousel.md).

## Enforcement

- Review: the gestures item in the [Definition of Done](../definition-of-done.md).
- Automated: a test in `crates/pumpen-ui/src/bottom_bar.rs` checks that the bar has no domain words, keeps clear of the safe-area inset and sits below the dialog layer.
