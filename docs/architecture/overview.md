# Architecture Overview: pumpen

Status: Draft · Source: overview quiz, 2026-12-11

## 1. Purpose

pumpen is a personal gym tracking app. The user logs sets live during a workout, follows their own plans and sees progress over time. It is built for the owner and a few friends. Everyone installs the same app on their own phone and keeps their own data.

## 2. Users and usage

| Aspect | Decision |
| --- | --- |
| Users | The owner plus a few friends, each on their own device. No accounts. |
| Main situation | Standing at a machine, phone in one hand, sweaty fingers, logging each set right after doing it |
| Devices | Phones, iOS and Android. Both must work well. |
| Delivery | Progressive Web App (PWA), installed to the home screen |

## 3. Scope

### In scope (v1)

- **Workout logging**: exercises, sets, reps and weight, entered live during the workout
- **Plans / routines**: reusable workout templates, easy to create (see 6.2)
- **Progress and PRs**: personal records, charts and volume over time
- **Body metrics**: bodyweight and body measurements
- **Machine identification**: scan the manufacturer QR code on a machine, or enter the machine number, to pick or create the exercise
- **Export / backup**: download all your own data as a file, and restore it from that file

### Out of scope (v1)

- Sharing between friends: no shared plans, leaderboards or viewing each other's workouts
- Nutrition and cardio tracking
- Smart suggestions: no automatic progression and no AI coaching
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
| UI shell | Swipe navigation and focused screens. Installable and works offline (PWA). |
| Workout logging | Active session, sets, reps, weight |
| Plans | Routines made of exercises. Creation through machine identification. |
| Machine identification | Turns a QR payload or machine number into an exercise (see 6.2) |
| Progress | PRs, charts, volume, body metrics |
| Storage | Local persistence and schema versioning/migrations |
| Backup | Export of all data to a file; import of that file |

### 6.2 Machine identification

A machine can be identified in two ways: by **scanning the manufacturer QR code**, or by **entering the machine number** shown at the gym.

1. **Auto-fill**: if the QR payload contains usable data (manufacturer, model, exercise), pumpen pre-fills the machine and the exercise.
2. **Manual fallback**: if it doesn't, the user links the code or number to an exercise once. pumpen remembers the link, and later scans or entries jump straight to that exercise.

QR codes are one input among several; the design must not depend on them.

## 7. Risks and open decisions

These are candidates for ADRs or task specs. None of them is decided yet.

| # | Topic | Why it matters |
| --- | --- | --- |
| R1 | Stack / framework | Decided: [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) (Rust domain crate + Leptos UI). |
| R2 | Browser storage technology and eviction | Decided: [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md) (IndexedDB via `idb`, saved immediately, persistent storage requested). Eviction on iOS stays possible, so backups (R3) remain essential. |
| R3 | Backup strategy | Decided: [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md) (versioned JSON backup, sets CSV, share sheet or download, 7-day reminder, restore replaces after an automatic export). |
| R4 | QR scanning on iOS | Browser support for camera-based barcode detection differs between iOS and Android, so a library may be needed. Check this. |
| R5 | Manufacturer QR content | It is unknown what manufacturer QR codes contain (URL, model ID, nothing usable). Fetching manufacturer pages from a static site may be blocked by the browser's cross-origin rules (CORS). Auto-fill may only work offline from the QR string itself. |
| R6 | Swipe gestures vs. system gestures | iOS and Android use edge swipes for back navigation. pumpen's swipes must not collide with them. |
| R7 | Machine numbers across gyms | Machine numbers are gym-specific. Open: does a user train at more than one gym? |

## 8. Glossary

| Term | Meaning |
| --- | --- |
| Exercise | A movement, e.g. "Leg press". The unit a set belongs to. |
| Machine | A physical device in a gym, optionally linked to one or more exercises. Has its own list of available weights. |
| Machine identifier | A QR payload or machine number that points to a machine |
| Plan / routine | An ordered list of exercises with target sets/reps, reused across workouts |
| Workout | One gym session, containing the sets that were done |
| Set | One round of an exercise: reps × weight, or reps × level for machines that only show a pin position ([ADR 0005](../adr/0005-weights-as-integer-grams.md)) |
| PR | Personal record, e.g. heaviest weight or most reps for an exercise |
| Body metric | A dated measurement such as bodyweight or waist circumference |
