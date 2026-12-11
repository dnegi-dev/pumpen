# 0004 – Back up with a versioned JSON file, export sets as CSV, remind after 7 days

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | R3 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | — (data safety, see [overview section 4](../architecture/overview.md#4-quality-goals)) |
| Supersedes | — |

## Context

All data lives only in IndexedDB on the phone ([ADR 0003](0003-indexeddb-records-saved-immediately.md)). On iOS, persistent storage is granted only by heuristics and the user doesn't see the result, so the browser can still delete the data. An export file stored somewhere else is the only real protection. The overview puts export/backup and restore in the v1 scope.

What the platform allows, checked on 2026-12-11:

- **Share sheet** (`navigator.share`): iOS Safari 12.2+. `navigator.canShare` is available from iOS Safari 14. It needs a secure context and "transient activation", meaning it must be triggered by a tap. MDN's list of usually shareable file types includes `text/plain` and `text/csv`, but not `application/json`, so `canShare()` must be tested at runtime.
- **Download** (`<a download>`): iOS Safari 13+ and Chrome for Android.
- **Rust only** ([ADR 0001](0001-rust-core-with-leptos-ui.md)) and **an ADR for every new crate** ([Definition of Done](../definition-of-done.md)).

## Decision drivers

1. **No data loss:** a backup restores the exact state, including after app updates.
2. **Gets off the phone** easily: iCloud Drive, Google Drive, mail.
3. **Nobody has to remember:** the app reminds the user.
4. **Readable data:** the user can look at their training history in a spreadsheet.
5. **Few dependencies,** and the logic is testable without a browser.

## Options considered

### Option A – JSON backup and a sets CSV; share sheet with download fallback; 7-day banner; replace on restore

- Good: JSON restores everything exactly, and the CSV opens directly in Numbers, Excel or Sheets.
- Good: the share sheet reaches every cloud and mail app, and the download covers phones where sharing a file is refused.
- Bad: two export kinds to maintain. Sharing JSON may need a fallback because `application/json` isn't a usually shareable type.

### Option B – CSV files only

- Good: one format, readable everywhere.
- Bad: several files and the relations between them make an exact restore hard.

### Option C – Merge on restore instead of replace

- Good: data from two sources can be combined.
- Bad: conflict rules ("the newer change wins") are harder to get right and to test. With one phone per user, merging is rarely needed.

## Decision

We use **Option A**.

**Backup file (JSON).** One file, `pumpen-backup-YYYY-MM-DD.json`:

- A header with `format: "pumpen-backup"`, `format_version` (an integer), `app_version` and `exported_at` (UTC), plus all records of every entity type.
- Soft-deleted records **are included**, with their `deleted_at`, so a restore gives back the exact state.
- Written with `serde` and `serde_json`. This ADR is the crate ADR for both. `serde` is already named in ADR 0003.

**Spreadsheet file (CSV).** One flat file, `pumpen-sets-YYYY-MM-DD.csv`, with one row per set: date, workout, exercise, machine, set number, reps and weight.

- Soft-deleted records **are not included**.
- The CSV is for viewing only: restore never reads it.
- It is written by a small hand-written CSV writer in `pumpen-core` (quoting per RFC 4180), so no CSV crate is needed.

**Delivery.** Each export starts with a tap:

1. Share the file through the share sheet if `canShare()` accepts it.
2. If the JSON type is refused, share the same content as `text/plain`.
3. If sharing files isn't possible at all, fall back to a download.

**Reminder.** A banner appears when data exists and the last JSON export is more than 7 days old. One tap starts the JSON export. The time of the last export is stored with the other app data.

**Restore.**

1. The user picks a JSON file. pumpen checks the header and shows what the file contains (dates, number of workouts and sets).
2. After a confirmation, pumpen first exports the current data the normal way. Only then does it replace all data with the file's content.
3. The replacement works like a migration (ADR 0003): the current stores are copied to the backup database first, and if the import fails, nothing changes.

**Compatibility.** A file from **any older** `format_version` restores. pumpen-core converts it step by step to the current version. A file from a newer version is rejected with the message to update the app.

**Placement.** Building and reading both formats, versioning and conversion are pure functions in `pumpen-core`. Sharing, downloading and the file picker are in `pumpen-web` ([ADR 0001](0001-rust-core-with-leptos-ui.md)).

## Consequences

- Positive: a backup restores the exact state, even across app versions.
- Positive: the user can open their history in any spreadsheet.
- Positive: the reminder makes losing more than about a week of data unlikely, if the user acts on it.
- Negative: pumpen can't tell whether a shared or downloaded file was actually stored, so "last export" means "last export started".
- Negative: replacing on restore drops data that is only on the phone. The automatic export before the restore keeps that recoverable.
- Negative: every `format_version` stays supported forever, so old conversion steps are never deleted.
- Follow-up:
  - The weight ADR decides how weight appears in both files (unit, integer grams or decimals).
  - Tasks: JSON export and restore; CSV export; reminder banner.

## Enforcement

- **Automated:** `pumpen-core` keeps one example backup file per `format_version` as a test fixture. `cargo test` restores each one into the current version and compares the result. A new format version adds a new fixture in the same PR.
- **Review:** the [Definition of Done](../definition-of-done.md) data-safety items. A change to the record format must also bump `format_version` and add the conversion step.

## Sources

- <https://caniuse.com/web-share> (accessed 2026-12-11): `navigator.share` supported in iOS Safari 12.2+
- <https://caniuse.com/mdn-api_navigator_canshare> (accessed 2026-12-11): `navigator.canShare` supported in iOS Safari 14+
- <https://developer.mozilla.org/en-US/docs/Web/API/Navigator/share> (accessed 2026-12-11): needs a secure context and transient activation; the "usually shareable" file types include `text/plain` and `text/csv`, but not `application/json`; "always test with navigator.canShare()"
- <https://caniuse.com/download> (accessed 2026-12-11): the `download` attribute is supported in iOS Safari 13+
- <https://crates.io/crates/serde> (accessed 2026-12-11): 1.0.230, released 2026-12-08
- <https://crates.io/crates/serde_json> (accessed 2026-12-11): 1.0.157, released 2026-12-07
