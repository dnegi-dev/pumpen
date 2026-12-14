# 0108 – Settings: delete all data (reset)

| Field | Value |
| --- | --- |
| Issue | #108 |
| Related | [#93](0093-settings-screen.md), [#45](0045-screen-backup-and-restore.md), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The user can wipe everything pumpen stores on the phone and start again from the first start, for example before giving the phone away or after a bad test.

## Context

- **Release:** wave 11 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#93](0093-settings-screen.md), merged. Same `settings.rs` merge rule as in [#104](0104-settings-dark-mode.md). This task adds no field to `AppSettings`.
- All data lives in the browser's IndexedDB database of the app (people, gyms, machines, plans, workouts, sets, settings). Records are normally soft-deleted ([ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md)); this reset is the one place that really removes them, by deleting the whole database.
- This cannot be undone. [#45](0045-screen-backup-and-restore.md) has the JSON export, so the screen points to it first.
- The service worker and its cache (the app's own files) stay: the app must still open offline afterwards.

## Contract

- `pumpen-web` storage adapter: `Database::delete_all()` (or a free function) closes the open connection, deletes the IndexedDB database, and reports success or a clear error (blocked by another open tab, for example). Tested in the browser run; the pure parts (which stores exist, the result type) natively where possible.
- `settings.rs`: a section "Danger zone" with one button "Delete all data". It opens a `Dialog` that says what is deleted, that it cannot be undone, and links to Backup ("Export a backup first"). The confirming button "Delete everything" is red and stays disabled until the user has typed the word `DELETE` into a text field in the dialog (generic `TextField`, no domain words in `pumpen-ui`).
- After success the app reloads to its start (a full page reload), which shows the first start because no person exists. On failure the dialog shows the error and nothing is half-deleted: if the delete is blocked, nothing is changed.
- Local storage and session storage keys of the app, if any, are cleared too (list them in the PR).

## Acceptance criteria

1. **Given** Settings, **when** "Delete all data" is tapped, **then** a dialog explains the effect and offers Cancel and a disabled red button. Check: phone
2. **Given** the dialog, **when** `DELETE` is typed exactly, **then** the red button is enabled; any other text keeps it disabled. Check: test (the check function) and phone
3. **Given** Cancel or tapping outside, **when** used, **then** nothing is deleted. Check: phone
4. **Given** confirmation, **when** it runs, **then** the database is gone and the app opens at the first start with no people, gyms or workouts. Check: phone
5. **Given** the reset, **when** the phone is offline afterwards, **then** the app still opens. Check: phone
6. **Given** a second open tab of the app blocks the delete, **when** it happens, **then** an error says so and the data is still there. Check: browser run
7. **Given** a backup exported before the reset, **when** it is restored after, **then** the data returns (existing restore path). Check: phone

## Out of scope

- Deleting only parts (one person, one gym), an automatic backup before the reset and clearing the service worker cache.

## Deviations

- `pumpen-ui` `DialogAction` gained a `disabled` signal (builder `.disabled(..)`, default enabled), because the red button must stay disabled until `DELETE` is typed.
- Before the delete, `Database::delete_all()` runs a probe: opening `pumpen` one version higher with an upgrade that aborts at once. A blocked `deleteDatabase` stays queued and would wipe the data later, when the other page closes, after an error was shown. The queued probe changes nothing when it runs later. Blocked reports `StorageError::Blocked`; the page must be reloaded before use, because its own connection is closed.
- The app uses no local or session storage keys, so there are none to list. The reset still calls `clear()` on both, which only affects this origin.
- Also deletes the `pumpen-backup-before-v{n}` safety copies of an interrupted upgrade.
- `web-sys` feature `Storage` added to `pumpen-web`.
