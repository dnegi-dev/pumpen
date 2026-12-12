# 0028 – Backup file, restore checks, sets CSV and the 7-day reminder rule

| Field | Value |
| --- | --- |
| Issue | #28 |
| Related | [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0005](../adr/0005-weights-as-integer-grams.md), [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md) |

## Goal

The JSON backup and the sets CSV can be built and read in pure Rust, an older backup restores through the migration chain, a newer one is refused, and the reminder rule is testable.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/backup.rs`, `pumpen-core/src/csv.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md). The backup holds all records of every store, including soft-deleted ones. It uses `StoreData` and `convert_to_current` from the kernel, so it knows no concrete record type and adding a record type never changes this module.
- The CSV is for viewing only and never read back. It has a `person` column ([ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md)) and leaves soft-deleted records out; the caller builds the rows, so this module needs no record type either. The caller passes `weight_kg` already formatted by `format_kg_exact` (weights task).
- `serde_json` is the crate named in [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md).

## Contract

- `BackupFile { format: String /* "pumpen-backup" */, format_version: u32, app_version: String, exported_at: String /* RFC 3339 UTC */, stores: StoreData }`.
- `build_backup(app_version, now: Timestamp, stores: StoreData) -> BackupFile`, `backup_to_json(&BackupFile) -> String`, `backup_file_name(now) -> String` (`pumpen-backup-2026-12-12.json`).
- `parse_backup(json: &str) -> Result<ParsedBackup { file, summary }, BackupError>` with `BackupError { NotJson, WrongFormat, Newer { file: u32, supported: u32 }, Migration(_) }`. An older `format_version` is converted to the current one by `convert_to_current`. `summary` is `BackupSummary { exported_at, workouts: usize, sets: usize, people: usize }` counting live records of the `workouts`, `sets` and `people` stores.
- `needs_reminder(has_data: bool, last_json_export: Option<Timestamp>, now: Timestamp) -> bool`: true when data exists and the last JSON export is more than 7 days old or missing.
- `csv.rs`: `SetCsvRow { date: String, workout: String, person: String, exercise: String, machine: String, set_number: u32, reps: u32, weight_kg: Option<String>, level: Option<u32> }` and `write_sets_csv(&[SetCsvRow]) -> String` with the header `date,workout,person,exercise,machine,set,reps,weight_kg,level`, RFC 4180 quoting (fields with comma, quote, CR or LF are quoted, quotes doubled) and CRLF line ends. `sets_csv_file_name(now)` (`pumpen-sets-2026-12-12.csv`).

## Acceptance criteria

1. **Given** stores with live and soft-deleted records, **when** a backup is built, written and parsed, **then** the soft-deleted records are in the file with their `deleted_at`, and the parsed stores equal the input. Check: test
2. **Given** a test fixture file with `format_version` 1 and a test-only chain to 2, **when** `parse_backup` runs with the current version set to 2, **then** it is converted and parses; a file from version 3 returns `Newer`. Check: test
3. **Given** JSON that is not JSON, and JSON with another `format`, **when** `parse_backup` runs, **then** `NotJson` and `WrongFormat`. Check: test
4. **Given** a backup with 3 live and 1 soft-deleted workouts, **when** `summary` is read, **then** workouts = 3. Check: test
5. **Given** last export 7 days, 7 days + 1 ms and `None`, with data; and any age without data, **when** `needs_reminder` runs, **then** false, true, true; always false without data. Check: test
6. **Given** a CSV row whose exercise is `Lat pulldown, wide grip` and whose machine contains a quote, **when** written, **then** the grip name is quoted because of the comma and the quote is doubled; lines end with CRLF. Check: test
7. **Given** a row with weight `61.25` and no level, and a row with a level and no weight, **when** written, **then** `61.25,` and `,4` appear in their columns. Check: test
8. **Given** 2026-12-12 00:00 UTC, **when** the file names are built, **then** `pumpen-backup-2026-12-12.json` and `pumpen-sets-2026-12-12.csv`. Check: test

## Out of scope

- Share sheet, download and file picker (platform adapters and backup screens).
- Workout and profile transfer files (planned for v0.2).
- Doing the export before a restore: orchestration in the backup screens task.

## Deviations

- The kernel's `convert` in `migration.rs` is private, so the test-only chain cannot be passed to it from `backup.rs`. `parse_backup` calls `convert_to_current`; the version-2 test goes through an internal `parse_with_version(json, current, convert)` that takes the version and the conversion as arguments. The kernel's own chain is still tested in `migration.rs`.
- The `format`/`format_version` check runs before the full decode, so a newer file is reported as `Newer` even if its layout changed. Malformed headers and stores report `WrongFormat`.
- After conversion, `ParsedBackup.file.format_version` is the current version, and its stores are the converted ones.
- `build_backup` takes `app_version` as `&str`.
- Every CSV line ends with CRLF, the last one included (RFC 4180 allows leaving it off; the spec says lines end with CRLF).
