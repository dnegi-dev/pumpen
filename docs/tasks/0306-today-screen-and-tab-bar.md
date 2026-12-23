# 0306 – Today screen and tab bar instead of the tile menu

| Field | Value |
| --- | --- |
| Issue | #306 |
| Related | [0299 design](0299-everyday-use-design.md), [ADR 0013](../adr/0013-propose-first-and-one-tap-logging.md), [0146](0146-home-tiles-and-settings-row.md), [0284](0284-continue-workout-tile.md), [0221](0221-backup-reminder-and-font-sizes.md) |

## Goal

Opening the app answers "what now?" and one tap starts it. On a rest day it is still worth a look.

## Context

Home is a menu of six tiles. "Start workout" and "History" look the same, nothing says which plan is next, and the Start screen preselects "No plan" and begins with a swipe-and-hold instruction. Starting the right plan takes three taps and a memory. Needs #300 and #302.

## Design

```text
Ready, Dani?                        (D) (K)
┌ blue card ───────────────────────────────┐
│ Next up                                  │
│ Full body B                              │
│ Lat pulldown                     55 kg ↑ │
│ Shoulder press                 27.5 kg ↑ │
│ and 2 more · about 50 min · FitX Mitte   │
└──────────────────────────────────────────┘
┌──────────────────────────────────────────┐
│ 1 of 2 this week          4 weeks in a row
│ (M) (T✓) (W) (T) (F) (S) (S)             │
└──────────────────────────────────────────┘
[          Start Full body B             ]
[   Just train   ] [  Something else     ]
 Today      Plans      Progress      More
```

- **The main button starts at once**: the proposed plan, the active person, the single or last gym, then the workout opens. No screen in between.
- **What is proposed:** the running workout ("Continue", with name and minutes); else `next_plan`; else, with an earlier workout but no plan, "Same as last time"; else, on a new phone, "Your first workout", which opens the exercise list.
- **After a workout today** the headline is "Done for today" and the card is quiet (not blue): "Next: Full body A". The start button is tonal, not blue. In the prototype test a loud "Start" right after a workout felt pushy.
- **The card shows what there is to beat:** up to 3 exercises with today's suggested value, an arrow when it is more than last time. Without a suggestion it shows the last value.
- **Who trains:** the faces of the phone's people at the top right, only with 2 or more. A tap selects who starts, more than one is possible, the name is in the headline ("Ready, Dani and Kim?").
- **While a workout runs** only "Continue" is offered; "Just train" and "Something else" are hidden, so nothing can replace the running workout by mistake.
- **"Just train"** starts a workout without a plan and opens the exercise list. **"Something else"** is a sheet: all plans, "Same as last time", and "Choose gym and people", which opens the old Start screen. There, a tap on a face adds or removes a person, and the swipe instruction is gone in the bar style.
- **Week card:** `WeekStrip`, "1 of 2 this week" and, from 2 on, "4 weeks in a row". Nothing is said when a streak ends. Goal in Settings: "Weekly goal: Off, 1 to 7 workouts". With Off, only the strip is shown. A tap opens Progress.
- **Tab bar** on the four root screens, in every navigation style: Today, Plans, Progress (today's History; Trends inside it until #310), More (Exercises, Machines, Gyms unless there is a single gym, People, Backup, Settings). Root screens have no Back. All other screens keep the bar or the magic button as they are. `Screen::Home` stays the name in code. The four tabs replace each other in the history, so the system back leads from a tab to Today and from Today out of the app.
- **"New plan"** on Plans becomes a button on the page, as the tab bar holds no actions.
- **Backup reminder** and "A new version is ready" are quiet rows below the week card, not the first thing on the screen.

## Acceptance criteria

1. **Given** two plans and last workout A, **when** the app is opened, **then** B is proposed and one tap opens the workout at its first exercise. Check: browser
2. **Given** 390 × 844 at 100 %, **then** the main button is in the lower half and everything above the tab bar fits without scrolling. Check: browser
3. **Given** a running workout, **then** the button reads "Continue" and opens it. Check: browser
4. **Given** a new phone, one with workouts but no plan, and one trained today, **then** the card shows the matching proposal. Check: test of the choice, browser
5. **Given** two people, **when** Kim is tapped alone and the workout is started, **then** the first set is saved for Kim. Check: browser
6. **Given** several gyms, **then** the card names the gym and "Choose gym and people" changes it; no location question appears by itself. Check: browser
7. **Given** the tabs, **then** the current one is marked, each is reached with one tap from any root screen, and system back behaves as described. Check: browser
8. **Given** all three navigation styles, **then** the tab bar is on root screens only, and every former tile target is reachable. Check: browser
9. **Given** a goal of 3 set in Settings, **then** the card says "1 of 3" after one training day, also after a reload. Check: browser
10. **Given** 200 %, light and dark, **then** nothing is clipped or cut off with "…". Check: browser

## Out of scope

- Notifications and reminders to train.
- The content of Progress (#310) and Plans (#309).

## Deviations

- The first tap on a face says who trains (the active person is only the default); further taps
  add or take out. So one tap on Kim starts for Kim alone, and two taps choose both.
- The card, the week and the streak are those of the person whose turn it will be: the active
  person if chosen, else the first one tapped.
- "Choose gym and people" opens the Start screen with the proposed plan chosen, and picking a gym
  there is remembered at once, so Today names it even when nothing is started.
- On the Start screen the faces are buttons with names in the bar style. In the magic button
  styles the carousel stays and also takes a tap.
- "Just train" and the first workout open today's add options; the exercise list of #305 is not
  merged yet.
- With no gym at all, a start button opens the Start screen, which offers to add one.
- Rows of More, Plans and the sheet put their value below the title when both do not fit
  (new `wrap` prop of `MenuRow`), so nothing is cut at 200 %.
- A workout can also not be replaced from the Start screen reached through the system back: the
  running one is opened.
- The page of the Progress tab is titled "Progress".
