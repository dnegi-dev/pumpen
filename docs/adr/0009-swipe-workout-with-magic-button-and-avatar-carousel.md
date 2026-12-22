# 0009 – Swipe-based workout: a magic button with hold to confirm, and an avatar carousel for participants

| Field | Value |
| --- | --- |
| Status | Accepted, partly superseded by [0012](0012-tap-bar-outside-the-workout.md): it now applies to the workout screen only; logging and people changed by [0013](0013-propose-first-and-one-tap-logging.md) |
| Date | 2026-12-12 |
| Deciders | dnegi-dev |
| Resolves | R6 and R8 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | 1, 2 and 3 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — (adds start and stop times to the set of [ADR 0008](0008-typed-machine-settings-and-workout-participants.md), and the person's photo, color and hold time to the profile file of [ADR 0006](0006-send-workouts-and-profiles-between-phones.md)) |

## Context

The user stands at a machine with the phone in one hand and sweaty fingers ([overview, section 2](../architecture/overview.md#2-users-and-usage)). Logging must be fast and one-handed (quality goal 1), with large swipes instead of small tap targets (quality goal 2). Several people can share one workout, join late, leave early, and skip or swap steps ([ADR 0008](0008-typed-machine-settings-and-workout-participants.md)). Switching between them must not slow logging (R8).

What the platforms do with swipes, checked on 2026-12-12:

- **Android:** the system back gesture is "an inward swipe from either the left or the right edge". Native apps can exclude areas from it with `View.setSystemGestureExclusionRects`. We found no web equivalent. Apps can't opt out of the home and recent-apps gestures at the bottom edge.
- **Android edge width:** the gesture overlay in AOSP sets the back zone to 30dp. Users can scale it by 0.60, 1.00 or 1.33, so it can reach about 40dp. Phone makers may change these values.
- **iOS:** web apps installed to the home screen have swipe gestures for back and forward. A web app can't turn them off (W3C manifest issue 1041, 2022). There is no web control for the home indicator either (WebKit bug 272391, closed as INVALID).
- **iOS history:** a back swipe skips history entries that a page added without a user interaction (WebKit bug 248303, still open).
- **iOS 26** lets the back swipe start anywhere on the screen in native apps. Whether installed web apps get the same is not known.
- **Feedback:** `navigator.vibrate` works in Chrome for Android but not in Safari on iOS, so feedback can't rely on vibration.
- **Pull-to-refresh:** `overscroll-behavior` is in Chrome from 63 and in Safari from 16. In Safari it has no effect on containers without scrollable overflow. On iOS it does not stop pull-to-refresh (WebKit bug 275947, open).

## Decision drivers

1. Fast, one-handed logging (quality goal 1)
2. Large swipes that never clash with the system's edge gestures (quality goal 2, R6)
3. A stray touch with sweaty fingers must not create, change or lose data
4. Switching the active person is quick and always visible (R8)
5. The same behaviour on iOS and Android; iOS is the stricter platform

## Options considered

### Option A – A magic button and an avatar carousel, every move held to confirm

- Good: all of pumpen's swipes start on two controls placed away from the screen edges, so they never meet the system's edge gestures.
- Good: one thumb on one button runs the whole workout, and the hold stops accidents.
- Bad: every move waits for the hold time.
- Bad: the gestures are hidden until learned. Pressing the button shows them.

### Option B – Full-screen swipes on the set card

- Good: the biggest possible target.
- Bad: horizontal swipes that start near an edge trigger the system back, and no web API can prevent that.
- Bad: any touch while holding the phone can trigger a move.

### Option C – Tap buttons with an undo bar

- Good: simple, and no conflict with system gestures.
- Bad: small targets for sweaty fingers, against quality goal 2.
- Bad: switching people needs a row of tabs at the top, out of thumb reach.

## Decision

We use **option A**. It is the only option that meets drivers 2 and 3 at the same time. B loses because the web can't keep the system back away from its swipes, and C because it is built on taps.

### Where swipes are used

- **Everyday use is swipe-based:** choosing who trains today and the workout itself.
- **Wizards** guide the first start after installing (people and the first gym) and the creation of a plan, one step per screen.

### The magic button

- A round floating button on every screen. It sits in thumb reach at the bottom, away from the left and right edges and above the bottom safe area (`env(safe-area-inset-bottom)`).
- It is dragged in four directions. **Left is always back.** The other directions depend on the screen:

| Screen | Up | Down | Right | Left |
| --- | --- | --- | --- | --- |
| Workout | Start the set | Stop the set | Next exercise for the active person. With no set on the current step, this counts as a skip ([ADR 0008](0008-typed-machine-settings-and-workout-participants.md)). | Back |
| Wizard | — | — | Next step | Back |

- **Pressing** the button shows a legend of what each direction does on this screen. A direction without an action is not shown and doesn't move.

### Hold to confirm

- Every move of the magic button needs the hold, including back.
- The button follows the finger and snaps back unless it is dragged to the end and held there. While held, a ring around it fills up.
- The move takes effect when the finger lifts after the ring is full. Lifting earlier, or dragging back to the middle first, cancels it.
  - Acting on the lift, not on a timer, makes the move a user interaction. History entries made then are not skipped by the iOS back swipe (WebKit bug 248303).
- The **hold time** defaults to 2 seconds and is a per-person setting. During a workout, the active person's hold time applies.
- Feedback is visual only, the same on both platforms, because iOS can't vibrate.

### Entering values

- Reps, weight and the machine settings ([ADR 0008](0008-typed-machine-settings-and-workout-participants.md)) are entered in the upper part of the screen.
- After a set is stopped, ADR 0008's question follows: keep a changed setting for the machine, or for the machine and this exercise.

### The avatar carousel (R8)

- A carousel of avatars: the middle one is large, the neighbours smaller and tilted to the sides. It shows every person on the phone. Those in today's group are in full color, the others greyed.
- **Swipe left or right** to turn it. The participant in the middle is the **active person**. The active person is shown by the carousel alone (see the amendment under Decision). Turning changes no data, so it needs no hold.
- **Swipe down** on an avatar to add the person to today's group (join). **Swipe up** to take them out (leave). Both need the hold.
- **After a set is stopped**, the carousel turns to the next participant in group order, which is the order they joined. People who left are skipped. A phone setting can change this to "same person stays" or "longest rest first".
- Each participant can have one running set. Turning the carousel doesn't stop it.

### Avatars

- An optional photo, taken with the front camera or picked from the gallery (`<input type="file" accept="image/*" capture="user">`, as in [ADR 0007](0007-identify-machines-offline-with-qr-number-and-catalog.md)). It is scaled down to a 256 px square JPEG and stored with the person.
- Without a photo: the person's initials on their color. Every person gets a color from a fixed palette when created, and can change it.

### System back and screen edges

- Every change of screen adds a history entry, so the system back gesture or button goes back one pumpen screen. It lands where the button's left move would.
- The system back acts at once, without the hold, because the system owns that gesture. Nothing is lost, because every record is saved immediately ([ADR 0003](0003-indexeddb-records-saved-immediately.md)). If the system closes the app, pumpen reopens on the running workout.
- pumpen ignores touches that start within 48 CSS px of the left or right edge and leaves them to the system. That is wider than Android's largest default back zone of about 40dp.
- The root of the page has `overscroll-behavior: none`. The workout screen doesn't scroll as a page, so iOS pull-to-refresh has nothing to pull.

### Data

| Record | Change |
| --- | --- |
| Set | Adds `started_at` and `stopped_at`. The set is saved when it starts; while `stopped_at` is empty, it is running. |
| Person | Adds an optional photo, a color and the hold time (default 2 s). All three go into the profile file ([ADR 0006](0006-send-workouts-and-profiles-between-phones.md)) and the backup ([ADR 0004](0004-json-backup-and-sets-csv-export.md)). |
| Phone setting | Who is active after a set: next in group (default), same person, or longest rest |

### Placement

- `pumpen-core`: the rules. They choose who is active next in each mode, count a "next exercise" move without a set as a skip, keep one running set per person, and validate the hold time.
- `pumpen-ui`: the magic button with the ring and legend, the carousel, the avatar, value fields and the wizard as generic components ([ADR 0010](0010-generic-ui-components-in-pumpen-ui.md)).
- `pumpen-web`: the screens that combine them, the history entries, and the photo capture.

### Amendment (task 0191): no tint

The workout screen was first tinted in the active person's color. That tint was dropped: the screen has the normal page background, and the carousel alone shows who is active (photo or initials in the person's color, the active one in the middle, the others dimmed).

### Amendment: fixing a logged set (task 0200)

In the workout, a logged set is fixed or removed by tapping its row and confirming in a `Dialog`, the same way [ADR 0012](0012-tap-bar-outside-the-workout.md) does outside the workout. The `Dialog` asks before the data changes (Save, Remove set, Cancel). This is the only tap in the workout that changes data. Every move of the workout itself (start, stop, next exercise, back) is still made with the magic button, held to confirm, and the carousel still joins and removes people with the hold. The reason: a wrong weight is found when the set is already stopped, and a held move cannot point at one set among several.

### Amendment: the workout follows the navigation setting (task 0206)

The workout no longer always uses the held magic button. It follows the Navigation setting of [ADR 0012](0012-tap-bar-outside-the-workout.md): "floating held" is the behavior described here; "floating instant" is the same button with every move taking effect on the lift; "tap bar" shows Back, Start set or Stop set, and Next exercise as plain taps. The carousel swipes keep the hold only in "floating held". Stopping, skipping and ending still ask in a `Dialog` where they delete data; a stray tap or lift can start or stop a set, and fixing a set and undoing a skipped step stay available.

## Consequences

- Positive: no clash with the system's edge gestures on either platform, because pumpen's swipes start on the button or the carousel, away from the edges.
- Positive: a stray touch can't create or lose data, because every move needs the hold and the lift.
- Positive: start and stop times give each set's duration and the rest between sets, for later analysis.
- Negative: the hold costs time. Example: 20 sets with start and stop, plus 6 exercise changes, are 46 holds, about 1.5 minutes at 2 s. Each person can shorten their hold time.
- Negative: values are entered in the upper part, which is harder to reach with the thumb on a large phone.
- Negative: turning the carousel needs no hold, so a stray swipe can change the active person. The enlarged avatar in the middle makes the change visible; the screen itself is not tinted.
- Negative: photos make profile files and backups bigger. Scaling them down keeps this small.
- Follow-up:
  - [ADR 0010](0010-generic-ui-components-in-pumpen-ui.md): every UI element is a generic component in `pumpen-ui`.
  - Phone check on iOS 26: does the back swipe start anywhere in an installed web app, and does it then clash with the carousel? Tracked as R11 in the overview.
  - The logging task decides which values are pre-filled, so the upper part rarely needs a touch.
  - Tasks: magic button with hold and legend; avatar carousel with join, leave and turning; set start and stop; first-start wizard; plan wizard; settings for hold time and the next person.

## Enforcement

- **Automated:** `cargo test` in `pumpen-core` covers the three "who is next" modes, people who left, the skip on a "next exercise" move without a set, and one running set per person. `cargo test` in `pumpen-ui` covers the direction, distance and hold timing of a drag.
- **Review:** every move that changes data goes through the magic button or the carousel with the hold. The one exception is fixing a logged set by tapping its row and confirming in a `Dialog` (see the amendment above). No other swipe handler exists outside `pumpen-ui`.
- **Phone check** ([Definition of Done](../definition-of-done.md), section 5), on an iPhone and on Android:
  - the system back returns exactly one screen;
  - a swipe starting at the edge triggers only the system, never pumpen;
  - the ring fills in the set hold time, and lifting early cancels the move.

## Sources

- <https://developer.android.com/training/gestures/gesturenav> (accessed 2026-12-12): "an inward swipe from either the left or the right edge"; native exclusion with `View.setSystemGestureExclusionRects()`; "Apps can't opt out of these gestures as they can with the back gesture" (home and recents)
- <https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/packages/overlays/NavigationBarModeGesturalOverlay/res/values/config.xml> (accessed 2026-12-12): `config_backGestureInset` 30dp
- <https://android.googlesource.com/platform/frameworks/base/+/refs/heads/main/core/res/res/values/config.xml> (accessed 2026-12-12): `config_backGestureInsetScales` 0.60, 1.00, 1.33
- <https://lists.w3.org/Archives/Public/public-webapps-github/2022Jun/0288.html> (accessed 2026-12-12): W3C manifest issue 1041, "web apps installed to the home screen have swipe gestures that allow users to navigate back and forth"; disabling them is "not currently possible"
- <https://bugs.webkit.org/show_bug.cgi?id=272391> (accessed 2026-12-12): no `prefersHomeIndicatorAutoHidden` control for PWAs; RESOLVED INVALID
- <https://bugs.webkit.org/show_bug.cgi?id=248303> (accessed 2026-12-12): NEW, modified 2024-11-03; entries added by `history.pushState()` "get skipped on user navigation unless they were added with a user interaction"
- <https://www.macrumors.com/2025/06/10/ios-26-tweaks-swipe-back-gesture/> (accessed 2026-12-12): iOS 26 back swipe in native apps, "start the gesture from anywhere, like the middle of the display"
- <https://github.com/mdn/browser-compat-data/blob/main/api/Navigator.json> (accessed 2026-12-12): `vibrate` in Chrome for Android 32; Safari `version_added: false`, iOS mirrors Safari
- <https://github.com/mdn/browser-compat-data/blob/main/css/properties/overscroll-behavior.json> (accessed 2026-12-12): Safari 16, partial: "no effect on scroll containers that have no scrollable overflow"
- <https://developer.chrome.com/blog/overscroll-behavior> (accessed 2026-12-12): "requires Chrome 63+"
- <https://bugs.webkit.org/show_bug.cgi?id=275947> (accessed 2026-12-12): NEW; `overscroll-behavior` none or contain "doesn't disable pull to refresh"
