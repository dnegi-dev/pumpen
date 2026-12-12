# 0045 – Backup screens: JSON export, sets CSV, 7-day reminder, restore and clean up

| Field | Value |
| --- | --- |
| Issue | #45 |
| Related | [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [overview §7](../architecture/overview.md#7-risks-and-open-decisions) |

## Goal

All data on the phone can be exported as a JSON backup or a sets CSV through the share sheet, the user is reminded after 7 days, and a backup can be restored safely.

## Context

- **Release:** v0.1, wave 5 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#28](./0028-core-backup-and-csv-formats.md), [#38](./0038-core-set-logging-and-active-person.md), [#35](./0035-core-plans-and-workout-structure.md), [#29](./0029-web-indexeddb-adapter.md), [#30](./0030-web-platform-adapters.md), [#37](./0037-web-app-shell-and-navigation.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/backup.rs`, `pumpen-web/src/screens/reminder.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md). Export is a tap: share sheet, then text fallback, then download (`share_file`). The JSON export stores `last_json_export_at` in `AppSettings`. The reminder banner appears on Home when `needs_reminder` is true; one tap starts the export.
- Restore: pick a JSON file, `parse_backup`, show the summary (date, workouts, sets, people) or the error ("update the app" for a newer file), ask to confirm in a `Dialog`, **export the current data the normal way first**, then `replace_all`. If it fails, nothing changes.
- Sets CSV: build `SetCsvRow`s from the live sets with workout date, person name, exercise name, machine name, set number within the workout and exercise, reps, `format_kg_exact` weight or level.
- "Clean up" runs `purge_deleted()` on every store after a confirm.
- Replace the stubs `pumpen-web/src/screens/backup.rs` and `pumpen-web/src/screens/reminder.rs`; do not edit other screens.

## Acceptance criteria

1. **Given** data exists and no export was made, **when** Home is opened, **then** the reminder banner shows and one tap starts the JSON export. Check: phone
2. **Given** a JSON export on an iPhone and on Android, **when** completed, **then** the share sheet opened with `pumpen-backup-YYYY-MM-DD.json`, and the banner is gone. Check: phone
3. **Given** a sets CSV export, **when** opened in a spreadsheet, **then** one row per set with the header and exact `weight_kg` such as `61.25`. Check: phone
4. **Given** a backup file, **when** restored on the same phone, **then** the summary is shown first, the current data is exported first, and afterwards the data equals the file. Check: phone
5. **Given** a backup with a newer `format_version`, **when** picked, **then** restore is refused with the message to update the app. Check: phone
6. **Given** a file that is not a backup, **when** picked, **then** an error and no change. Check: phone
7. **Given** Clean up, **when** confirmed, **then** soft-deleted records are gone and live data is unchanged. Check: phone
8. **Given** `backup.rs` and `reminder.rs`, **when** they are searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- Workout and profile transfer files (v0.2).
- Automatic cloud backup.
- Merging a backup into existing data (restore replaces).

## Deviations

- **No `Dialog` for the restore and clean-up confirm.** The `Dialog` layer (z-index 1000) covers the magic button (z-index 500), so a held move cannot be made while it is open, and a tap on a dialog button would break the AGENTS.md rule that every move changing data is held. The summary (date, workouts, sets, people) and the clean-up question show inline on the screen with a Cancel button; the magic button's right move, held, confirms. Left stays Back.
- **Clean up** also needs the held right move, for the same reason.
- **CSV columns.** The `workout` column holds the gym name of the workout (the spec lists no other workout label), and `date` is the UTC date of the workout start. The set number counts per workout and exercise, as specified, over all people of the workout.
- **Stopped restore.** If the share sheet is closed during the export before a restore, nothing is replaced, because the current data is then not saved anywhere.
- **Restore leaves the app state in sync:** the active person and running workout are re-read, and the app goes to the first-start screen if the file holds no person.
- `storage/mod.rs` still needs `#![allow(dead_code, unused_imports)]` after this task, because `force_next_write_failure`, `Database::close` and one import in `database.rs` stay unused; `replace_all`, `export_all` and `purge_deleted` are now used. Left to task #72.
- The export before a restore asks for the share sheet after reading the database, so on a strict browser the tap may have expired; the download fallback then still works. Not testable without a phone.
