# Architecture Overview: pumpen

Status: Draft · Source: overview quiz, 2026-12-11 · Updated 2026-12-11: machine settings and several people per phone; sending workouts and profiles between phones; machine identification; settings and participants data model · Updated 2026-12-12: swipe-based workout with magic button and avatar carousel; generic UI components

## 1. Purpose

pumpen is a personal gym tracking app. The user logs sets live during a workout, follows their own plans and sees progress over time. Besides the weight, pumpen remembers **how each machine was set up**, e.g. the seat position, so the next session starts with the right settings. **Several people** who do the same workout together, such as training partners, can be logged on one phone. It is built for the owner and a few friends. Everyone installs the same app on their own phone and keeps their own data. A workout logged for someone else, or a person's profile, can be sent to their phone as a file.

## 2. Users and usage

| Aspect | Decision |
| --- | --- |
| Users | The owner plus a few friends, each on their own device. No accounts. |
| People per phone | One phone can log a session for several people who do the same workout. Each person has a local profile, with no login. If a partner forgot their phone, their workout is sent to their phone afterwards. |
| Main situation | Standing at a machine, phone in one hand, sweaty fingers, logging each set right after doing it |
| Devices | Phones, iOS and Android. Both must work well. |
| Delivery | Progressive Web App (PWA), installed to the home screen |

## 3. Scope

### In scope (v1)

- **Workout logging**: exercises, sets, reps and weight, entered live during the workout
- **Plans / routines**: reusable workout templates, created step by step in a wizard (see 6.2)
- **Progress and PRs**: personal records, charts and volume over time
- **Body metrics**: bodyweight and body measurements
- **Machine identification**: scan the manufacturer QR code on a machine, or enter the machine number, to pick or create the exercise. Works offline.
- **Machine settings**: per person and machine, e.g. seat position, back pad or handle position, with typed values (number, letter, on/off). A multi-use machine such as a cable tower can keep other values per exercise. They are shown when the person reaches the machine; after a set, a change can be kept for next time ([ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md)).
- **Exercise variations**: a variation such as the grip (wide, narrow, neutral) is its own exercise with its own history, e.g. "Lat pulldown, wide grip"
- **Several people, one workout**: profiles on one phone. A session logs the sets of every participant doing the same workout. People can join late or leave early, and each person can skip or swap an exercise. Plans are shared on the phone. Each person has their own sets, PRs, progress and body metrics. Today's group is chosen in an avatar carousel, which also switches the active person ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)).
- **Export / backup**: download all data on the phone as a file, and restore it from that file
- **Sending between phones**: a person's workout or profile (machine settings, machines, gyms, plans) is sent to another phone as a file and merged there ([ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md))

### Out of scope (v1)

- Live sharing between phones: no sync and no leaderboards. Phones exchange data only through files the user sends.
- Nutrition and cardio tracking
- AI coaching. Suggestions for the next set follow a fixed rule shown in words and never change data on their own ([0253](../tasks/0253-workout-experience-design.md)).
- Accounts, login and cloud sync between devices

## 4. Quality goals

The order is the priority. When two goals conflict, the higher one wins.

1. **Fast logging**: logging a set takes as few taps as possible and can be done with one hand.
2. **Swipe-based navigation**: the main flows use large swipe gestures that work with sweaty hands, not small tap targets.
3. **Focused design**: each screen shows only what matters for the current step.
4. **Effortless plan creation**: plans are built from machine metadata (QR code or machine number) instead of typing.

Because all data lives only on the phone, **export/backup** is the only protection against data loss (see section 7).

## 5. Constraints

| Constraint | Consequence |
| --- | --- |
| Hosted on **GitHub Pages** (static files only) | No backend, no server-side code, no database server. The app is static HTML, CSS, JS and WebAssembly files. |
| **Local-only data** | All data is stored in the browser on the device. The network is only used to load and update the app. |
| **iOS and Android** browsers | Only browser features that work in iOS Safari and Android Chrome may be used. iOS is the stricter platform. |
| **No accounts** | No identity, no auth, no multi-device sync |
| Stack: **Rust + Leptos**, compiled to WebAssembly | Decided in [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md). The building blocks below stay stack-neutral. |

## 6. System context

```mermaid
flowchart LR
  user([Gym user]) -->|swipe, tap, scan| app
  machine[Gym machine<br/>QR code or number] -.->|scanned or typed| app
  subgraph phone[Phone: installed PWA]
    app[pumpen app] --> store[(Browser storage)]
    app --> cam[Camera]
  end
  pages[GitHub Pages<br/>static files] -->|install and updates| app
  app -->|export| file[/Backup file/]
  file -->|restore| app
```

### 6.1 Building blocks (stack-neutral)

| Block | Responsibility |
| --- | --- |
| UI shell | Swipe navigation through the magic button, focused screens, and wizards for the first start and for plans. Built only from generic components ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)). Installable and works offline (PWA). |
| People | Local profiles on the phone with photo or initials, and the participants of a session, chosen in the avatar carousel |
| Workout logging | Active session with one or more participants: sets started and stopped with the magic button, reps, weight |
| Plans | Routines made of exercises. Creation through machine identification. |
| Machine identification | Turns a QR payload or machine number into an exercise (see 6.2) |
| Machine settings | Per person and machine, optionally per exercise: typed settings such as seat position |
| Progress | PRs, charts, volume and body metrics, per person |
| Storage | Local persistence and schema versioning/migrations |
| Backup | Export of all data to a file, and restore from that file |
| Transfer | A person's workout or profile as a file for another phone, merged there on import |

### 6.2 Machine identification

A machine is identified within the active gym in one of two ways ([ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md)):

- by **scanning its QR code**: a live camera view, or a photo if the camera fails;
- by **entering the machine number** shown at the gym.

The gym is chosen when the workout starts, by location or picked by the user.

1. **Known machine**: the scan or number jumps straight to its exercise.
2. **Auto-fill**: if the same code is known from another gym, or matches pumpen's small built-in catalog, the new machine is pre-filled: maker, model, exercise and weight list.
3. **Link once**: otherwise the user links the code or number to a machine once. The maker and model from the name plate are picked or typed.

pumpen never fetches anything from a QR link. QR codes are one input among several; the design must not depend on them.

## 7. Risks and open decisions

These are candidates for ADRs or task specs. Decided ones link to their ADR.

| # | Topic | Why it matters |
| --- | --- | --- |
| R1 | Stack / framework | Decided: [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) (Rust domain crate + Leptos UI). |
| R2 | Browser storage technology and eviction | Decided: [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md) (IndexedDB via `idb`, saved immediately, persistent storage requested). Eviction on iOS stays possible, so backups (R3) remain essential. |
| R3 | Backup strategy | Decided: [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md) (versioned JSON backup, sets CSV, share sheet or download, 7-day reminder, restore replaces after an automatic export). |
| R4 | QR scanning on iOS | Decided: [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) (live camera with photo fallback, decoded in Rust with `rqrr`). |
| R5 | Manufacturer QR content | Decided: [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) (offline only; the QR text is an identifier; a small built-in catalog grows as real codes are recorded). |
| R6 | Swipe gestures vs. system gestures | Decided: [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) (pumpen's swipes start on the magic button or the avatar carousel, away from the edges; every move is held to confirm; system back goes one screen back). |
| R7 | Machine numbers across gyms | Decided: [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) (numbers and QR texts are matched within the active gym, which is chosen by location or picked before the workout). |
| R8 | Fast logging for several people | Decided: [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md) (the avatar carousel picks today's group and the active person; after a set it turns to the next participant). |
| R9 | Per-person export vs. full restore | Decided: [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md) (workout and profile files for one person, merged on import with matching and a conflict list; the full backup still replaces). |
| R10 | Data model for people and settings | Decided: [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md) (typed setting fields per machine, per-person defaults with per-exercise overrides, a settings snapshot on every set, participants who join and leave, per-person skips and swaps). |
| R11 | iOS 26 back swipe from anywhere | iOS 26 lets the back swipe start anywhere in native apps. If installed web apps get it too, it can clash with the avatar carousel ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). Open: check on the owner's iPhone. |

## 8. Glossary

| Term | Meaning |
| --- | --- |
| Exercise | A movement, e.g. "Leg press". The unit a set belongs to. A variation such as the grip is its own exercise, e.g. "Lat pulldown, wide grip". |
| Gym | A place with machines. A machine number is unique only within its gym. |
| Machine | A physical device in a gym, optionally linked to one or more exercises. Has its own list of available weights. |
| Machine catalog | A small list built into pumpen of known makers, models and QR patterns, used to fill in new machines |
| Machine identifier | A QR text or machine number that points to a machine within its gym |
| Machine setting | A person's adjustment of a machine, e.g. seat position 4 or back pad C. A default per person and machine, optionally overridden for one exercise. |
| Setting field | One adjustable part of a machine with its kind: whole number with a range, letter with a range, or on/off |
| Person | A local profile on the phone. Sets, PRs, body metrics and machine settings belong to one person. No login. Has an ID that lets other phones recognise it, a photo or initials on a color, and their own hold time. |
| Profile file | One person's machine settings, used machines with their identification, gyms and plans, for another phone ([ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md)) |
| Workout file | One person's sets of one workout, for their own phone; other participants by name only ([ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md)) |
| Plan / routine | An ordered list of exercises with target sets/reps, reused across workouts |
| Workout | One gym session with one or more participants following the same steps, containing each person's sets. A person can skip or swap a step. |
| Set | One round of an exercise by one person: reps × weight, or reps × level for machines that only show a pin position ([ADR 0005](../adr/0005-weights-as-integer-grams.md)). Stores the settings used and when the set was started and stopped. |
| PR | Personal record, e.g. heaviest weight or most reps for an exercise |
| Body metric | A dated measurement such as bodyweight or waist circumference |
| Magic button | A round floating button dragged in four directions; left is always back. Pressing it shows what each direction does ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). |
| Hold to confirm | A move takes effect only after it is held at the end until a ring fills (2 s by default) and the finger lifts |
| Avatar carousel | A row of avatars of everyone on the phone. Swipe down adds a person to today's group, swipe up takes them out. |
| Active person | The participant in the middle of the avatar carousel. The sets being logged are theirs. |
| Wizard | A step-by-step flow, one step per screen, for the first start and for creating a plan |
| Component | A generic, reusable UI element in `pumpen-ui`. Screens only combine components ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)). |
