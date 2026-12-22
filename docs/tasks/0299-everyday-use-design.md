# 0299 – Easier and more inviting for everyday use (design)

| Field | Value |
| --- | --- |
| Issue | #299 (design, no code) |
| Related | [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0253 design](0253-workout-experience-design.md), [0140 design](0140-navigation-redesign.md), [prototype](0299-prototype.html) |

## Goal

The owner finds the app not engaging or intuitive enough to use every day. It should be easier to operate, friendlier for spontaneous and casual use, clearly better to handle with one thumb, and closer to patterns people know. Tasks #300 to #310 build this.

## How this was checked

On 2026-12-22 the release build of `a749a88` ran in Chromium at 390 × 844. Four personas, each played by an agent that saw only the screen, did their own tasks. A fifth agent compared the app with published guidelines. Then three of the personas repeated their tasks in a clickable prototype. **Agents are not people:** the action counts are measured, the feelings are a guess. Nothing here was tried on a real phone.

| Persona | Task | Now | Prototype |
| --- | --- | --- | --- |
| Dani, trains 2 to 3 times a week | Start the right plan | 3 taps and remembering which | 1 |
| | A set as planned / one step more / other reps | 2 / 3 and a scroll / 4 | 1 / 2 / 3 |
| | This month against last month | 4 and counting by hand | 1 |
| Kim, spontaneous, shares the phone | Start without a plan, first set possible | 8 | 2 |
| | Second person joins, one set each | about 10 | 5 |
| | The same again another day | gave up | 1 |
| Lena, first time | First screen to the first exercise | 22 | not tested |
| Werner, 61, poor sight | Enter a paper plan | 55, incomplete | not built |

## What gets in the way

| Finding | Seen by | Task |
| --- | --- | --- |
| Weight and reps are pushed off the screen while a set runs or a rest counts down | Lena, Dani, Werner, expert | #304 |
| Two equal blue buttons side by side; a mistap skips an exercise | Dani, Werner, expert | #304 |
| A machine must be created, with its maker, before anything can be logged | Lena, Werner | #301, #305 |
| "No exercises yet. Add some under Exercises" is a dead end, twice | Lena, Werner | #305, #309 |
| Home is a menu; nothing says what is next; "No plan" is preselected | all | #306 |
| Faces need a swipe and a hold; a tap does nothing | Kim, Dani, Werner | #304, #306 |
| Back from a workout looks as if the workout were gone | Kim, Werner | #304 |
| Five setup steps before the first use | Lena, Werner | #307 |
| "↓ 75 %" and "2 skipped" right below new bests | Dani, Lena, expert | #308 |
| No way to repeat a workout | Kim, Lena | #306, #308 |
| "Your data is not backed up" is the first thing seen on day two | Lena, Werner | #300, #306 |
| Names break and values are cut off in lists | expert, Kim, Werner | #310 |

**Kept, because personas praised it:** prefilled values, the suggestion with its reason, the rest that starts by itself with ±15 s, "New best", large plus and minus, tapping a number to type it, two faces with their own rest, and that a reload loses nothing.

## Guidelines used

Only pages opened on 2026-12-22. The Material 3 guideline pages showed only a title, and Hevy's help pages answered 403, so nothing is taken from them.

| Source | Says | Used for |
| --- | --- | --- |
| [Apple, Tab bars](https://developer.apple.com/design/human-interface-guidelines/tab-bars) | "Use a tab bar to support navigation, not to provide actions." | Four tabs; Start and New plan are buttons on the page |
| [Apple, Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons) | One or two prominent buttons per view, hit region at least 44 × 44 pt | One main button |
| [Apple, Layout](https://developer.apple.com/design/human-interface-guidelines/layout) | "Order content by relative importance"; progressive disclosure | "Machine and options", "More details" |
| [Apple, Workouts](https://developer.apple.com/design/human-interface-guidelines/workouts) | Controls that are "easy to find and tap" | The dock |
| [Apple, Onboarding](https://developer.apple.com/design/human-interface-guidelines/onboarding) | "fast, fun, and optional" | One first screen |
| [Android, Navigation bar](https://developer.android.com/develop/ui/compose/components/navigation-bar) | "Three to five destinations of equal importance" | Today, Plans, Progress, More |
| [Android, Touch targets](https://support.google.com/accessibility/android/answer/7101858) | "at least 48dp" | All controls |
| [UXmatters, 2013](https://www.uxmatters.com/mt/archives/2013/02/how-do-users-really-hold-mobile-devices.php) | 49 % of people held the phone in one hand | Main actions in the lower half |
| [Strong, My first workout](https://help.strongapp.io/article/229-my-first-workout) | Empty workout or template as the two starts, a check per set | "Just train", one tap per set |
| [Gentler Streak](https://apps.apple.com/us/app/gentler-streak-workout-tracker/id1576857102) | "Rest days keep your streak alive" | A weekly goal instead of a daily streak |

## Principles

1. **Propose, then ask.** Every screen opens with the likeliest next step already chosen. Changing it is one tap away.
2. **One main button, always at the same place, always saying what it does.**
3. **Numbers never scroll away.** Weight, reps and rest are in the dock.
4. **Undo instead of asking or holding.** A `Dialog` stays for deleting and for finishing.
5. **Setup never blocks training.** Machines, makers, gyms and people can be completed later.
6. **Good news first.** Success is green, a new best is amber, blue is for actions. Less than last time is said plainly, and only in the details.
7. **A week, not a day.** The goal is per week; rest days are part of it. A lost streak is not mentioned. This changes "no streaks" in principle 5 of 0253.

## What the prototype test changed

- "One more set" took the place of the main button after the last set. It is now a row in the list, and the button never moves (#303, #304).
- Kim's sets were saved for Dani. The name is now always visible on a shared phone, and Today lets you pick (#304, #306).
- Finishing happened without a question. It asks once (#304).
- "Just train" replaced a running workout. It is hidden while one runs (#306).
- A loud "Start" right after training felt pushy. Today turns quiet then (#306).
- Small grey text was too weak for Werner (#304).

The [prototype](0299-prototype.html) shows the look and the flow with sample data. Where it differs from a spec, the spec counts. It has no typing of numbers, no fixing of a set and no plan editor.

## Decisions the owner can turn around

- **One tap per set** is the new default. Start and stop stays in Settings.
- **Finish** stays off the workout screen before the end, as asked in #226. Two personas would like it there; it is now always in the footer of the exercises sheet.
- **The weekly goal** starts at 2 and can be switched off.

## Order

| Wave | Tasks | Why |
| --- | --- | --- |
| 1 | #300, #301 in one chain; #302, then #303 in a second one | Core and UI share no files |
| 2 | #304, then #305 | Both work in the workout screen |
| 2 | #306, then #307 | Navigation, Today and first start; shares only `nav.rs` and `app.rs` with #304, so it starts after #304 is merged or leaves `workout` alone |
| 3 | #308; #309; #310 | Different screens |

## Not built

Pictures of exercises or bodies (rights and size; colored badges for now), sharing, notifications, accounts, confetti, voice, workouts made by an AI.

## Deviations

none
