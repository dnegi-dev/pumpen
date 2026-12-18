# 0206 – The workout follows the navigation setting

| Field | Value |
| --- | --- |
| Issue | #206 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0144](0144-settings-hub-and-subpages.md), [0199](0199-workout-last-time-and-timers.md), [0200](0200-workout-fix-a-set-and-finish.md) |

## Goal

The Navigation setting (tap bar, floating held, floating instant) applies in the workout too, so an owner who prefers taps or an instant button gets them there as well.

## Context

Outside the workout the setting decides how to move between screens ([ADR 0012](../adr/0012-tap-bar-outside-the-workout.md)). In the workout `app.rs` always shows the magic button and uses the active person's hold time; the setting is ignored there. The workout's four moves are: Up start the set, Down stop the set, Right next exercise (a skip without a set), Left back ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). The tap bar (`pumpen-ui` `BottomBar`) has Back and Next.

## Design

- **Floating held** (default): unchanged, the active person's hold time.
- **Floating instant**: the same magic button, every move takes effect on the lift without the hold. The legend still shows the four moves.
- **Tap bar**: no magic button. The bottom bar shows three buttons: Back, a middle button that reads "Start set" or "Stop set" depending on whether the active person has a running set, and Next ("Next exercise"). Plain taps, no hold. The middle button needs a third action slot on the generic `BottomBar`; add it as an optional slot, so the other screens keep two buttons.
- The setting's description under Settings → App → Navigation says that it now covers the workout, and that the instant style and the bar can start and stop a set by a stray tap; fixing a set ([0200](0200-workout-fix-a-set-and-finish.md)) and the undo of a skipped step remain available.
- Stopping a set, skipping and ending still ask in a `Dialog` where they delete data today; plain set logging does not.
- The carousel swipes (turn, join, leave) keep their hold in "held" and are instant in "instant" and "bar"; in the bar style, joining and leaving use the swipe as before. 💭 Assumption: the owner wants the swipes to follow the style too.

## Acceptance criteria

1. **Given** the style "floating held", **when** the workout runs, **then** it behaves exactly as today. Check: phone
2. **Given** "floating instant", **when** a move is dragged and released, **then** it takes effect on the lift without the ring filling. Check: phone
3. **Given** "tap bar", **when** the workout opens, **then** there is no magic button and the bar shows Back, the Start/Stop button and Next. Check: phone
4. **Given** the bar, **when** a set is running, **then** the middle button reads "Stop set" and stops it with one tap; otherwise "Start set" starts one. Check: phone
5. **Given** the bar, **when** Next is tapped, **then** it moves to the next exercise, counting a skip when no set was logged, as the right move does. Check: phone
6. **Given** a change of the style in Settings during a workout, **when** the workout is shown again, **then** the new style is used. Check: phone
7. **Given** ADR 0009 and ADR 0012, **when** this task is done, **then** a short amendment in each says that the workout follows the setting. Check: docs

## Out of scope

- A separate workout-only setting.
- New moves or a different set of actions in the workout.

## Deviations

- The workout screen is `screens/workout.rs`, not `start.rs`. The bar is registered there with a new `use_bar_with_middle` in `nav.rs`; `BottomBar` got an optional `middle` prop.
- While the end of the workout is confirmed, the bar shows Keep going and Finish workout (no middle button), mirroring the legend of the held button.
- Settings captions of the Navigation setting were reworded for the workout.
