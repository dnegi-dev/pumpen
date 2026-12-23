# 0330 – Settings: delete training data, keep machines and plans

| Field | Value |
| --- | --- |
| Issue | #330 |
| Related | [0108](0108-settings-delete-all-data.md), [0045](0045-screen-backup-and-restore.md), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md) |

## Goal

The training history can be cleared for a fresh start, without setting up machines and plans again.

## Context

Settings only has "Delete all data", which removes the whole database. Test workouts can only be deleted one by one. Plans point to exercises and machines, so the parts cannot be deleted independently without care.

This task starts after #325, because both change `settings.rs`.

## Design

```text
Delete training data

 Will be deleted
 24 workouts with 312 sets, of all people

 Keep machines and exercises      [on]
 Keep plans                       [on]

 People, gyms and settings always stay.

 [ Export a backup first ]
 [ Delete training data  ]
```

- **Place:** Settings, group "Data", a new row "Delete training data" above "Delete all data". It opens its own page.
- **Always deleted:** workouts, sets and skips of all people, also those already soft-deleted.
- **Always kept:** people, gyms, own muscle groups, own workout types and the app settings.
- **Two switches,** both on:

| Kept | Machines, their codes, seat settings | Exercises | Plans |
| --- | --- | --- | --- |
| Both | stay | stay | stay |
| Only machines and exercises | stay | stay | deleted |
| Only plans | deleted | only those used in a plan stay | stay, their steps lose the machine |
| Neither | deleted | deleted | deleted |

- **The summary** at the top follows the switches: "24 workouts with 312 sets, 9 machines, 31 exercises, 3 plans". With "Only plans" a line says "Exercises used in your plans stay."
- **Confirmation:** the button opens a `Dialog` that repeats the summary, says "This cannot be undone." and needs the word `DELETE`, like "Delete all data". Both use the same check.
- **A running workout** blocks it: the button is disabled, with the line "Finish or discard your workout first."
- **All or nothing:** everything happens in one IndexedDB transaction. The records are really removed, not soft-deleted, so they are neither in a later backup nor back after an import of one. If it fails, nothing is changed and the error is shown.
- **What to do is decided in the core:** a pure function in a new module `cleanup.rs` takes the records and the two switches and returns which stores are cleared, which records are deleted and which are changed. The page shows its counts, and the storage adapter carries it out (`Database::apply_cleanup`).
- **Afterwards** the app loads again and opens Today with the toast "Training data deleted". The remembered place in a workout (`pumpen.place`) is cleared; an unsaved plan draft only if plans are deleted. The time of the last backup stays.
- Today, Progress and the suggestions then behave as before the first workout. Streaks and records start anew.

## Acceptance criteria

1. **Given** each of the four combinations, **then** the function returns exactly the table above. Check: test
2. **Given** "Only plans", **then** every plan step still finds its exercise, no step names a deleted machine, and a workout can be started from the plan. Check: test and browser
3. **Given** both switches on, **when** the data is deleted, **then** a known machine is still opened by its code with its seat settings and weights, and Progress is empty. Check: test and browser
4. **Given** the page, **when** a switch is changed, **then** the summary changes with it. Check: browser
5. **Given** the dialog, **when** anything but `DELETE` is typed, **then** the button stays disabled; Cancel changes nothing. Check: browser
6. **Given** a running workout, **then** the button is disabled and the reason is shown. Check: browser
7. **Given** a write error in the middle, **then** all records are still there and the error is shown. Check: browser with a forced error
8. **Given** a backup made before, **when** it is restored, **then** everything is back; **given** one made afterwards, **then** it has no workout, set or skip in it. Check: browser
9. **Given** soft-deleted workouts, **then** they are gone as well and are not counted in the summary. Check: test
10. **Given** no training data, **then** the page says "No training data" and the button is disabled while both switches are on. Check: browser
11. **Given** 200 % and dark mode, **then** nothing is cut. Check: browser

## Out of scope

- Deleting the data of only one person or of a period.
- Deleting people, gyms or settings; "Delete all data" does that.
- An undo, or a backup made automatically.

## Deviations

- "Only plans" also removes plans that were already soft-deleted: their steps would
  point to exercises and machines that are gone now, and nobody sees them.
- With "Only plans" an unsaved plan draft stays usable: its exercises are not deleted,
  and its steps lose the machine, as the saved plans do.
- The summary ends with "of all people" only when workouts and sets are all it lists,
  as in the two examples of this spec.
- `Toggle` in `pumpen-ui` now puts the switch below its label when both do not fit in
  one row. Without this the first switch was cut off at 200 %.
- The page is the settings sub-page `SettingsPart::TrainingData`, written in
  `screens/delete_training.rs`.
- The forced write error of criterion 7 was made in the browser by letting
  `IDBObjectStore.clear` throw for the third store.
