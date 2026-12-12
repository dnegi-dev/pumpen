# 0029 – IndexedDB adapter: repositories, persistent storage, safe upgrade, export and replace

| Field | Value |
| --- | --- |
| Issue | #29 |
| Related | [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md) |

## Goal

Every record is saved in the browser's IndexedDB the moment it changes, survives closing the app, and can be upgraded, exported and replaced without losing data.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/storage/`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Follow [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md). `idb` is its crate; the version is pinned by the scaffold task. One object store per entry in `stores::ALL`, key path `id`, records stored as JSON through `serde_json`.
- Migration and the version chain are the kernel's pure `convert_to_current`; this task only applies them. The IndexedDB version is `FORMAT_VERSION`.
- There is no automated browser test (Definition of Done §5). Keep the adapter thin, put every decision in `pumpen-core`, and say in the PR how you checked it on a phone or in a desktop browser.
- No UI code may touch IndexedDB directly; screens go through `Repository<T>`.

## Contract

- `Database::open() -> Result<Database, StorageError>`: opens the database `pumpen`, creates all stores, requests `navigator.storage.persist()` silently if not yet persistent, and upgrades older data (see below).
- `Database::repository::<T: Record>() -> IdbRepository<T>` implementing `Repository<T>` from the kernel. Every `put` and `soft_delete` is its own transaction and completes before the future resolves. `list()` leaves soft-deleted records out.
- `Database::export_all() -> Result<StoreData, StorageError>` (including soft-deleted records) and `Database::replace_all(StoreData) -> Result<(), StorageError>` for restore. Both use the same safety copy as an upgrade.
- Upgrade and replace: copy the existing stores to a separate database `pumpen-backup-before-v{n}`, convert with `convert_to_current`, write, and delete the copy only after success. On failure the original data stays untouched and the copy remains.

## Acceptance criteria

1. **Given** a record is put and the page reloaded, **when** it is read back, **then** it is there, and a record is shown as saved only after the write succeeded. Check: phone
2. **Given** a soft-deleted record, **when** `list()` and `list_all()` run through the adapter, **then** `list()` leaves it out. Check: phone
3. **Given** `purge_deleted()`, **when** it runs, **then** soft-deleted records are gone and live ones stay. Check: phone
4. **Given** `replace_all` with a failing step (forced in a debug build), **when** it runs, **then** the original data is unchanged and the safety copy still exists. Check: phone
5. **Given** `export_all` then `replace_all` with its own output, **when** they run, **then** the data is identical afterwards. Check: phone
6. **Given** a database from an older format version (simulated by a debug build with a test chain), **when** the app opens, **then** data is converted and the safety copy is deleted afterwards. Check: phone
7. **Given** `pumpen-web` code outside `storage/`, **when** it is searched, **then** it contains no `IdbFactory`, `idb::` or `indexedDB` use. Check: review

## Out of scope

- Merging records (v0.2).
- Showing storage state in the UI.
- Migrations from versions before 1: there are none.

## Deviations

- `storage/mod.rs` has `#![allow(dead_code, unused_imports)]` because nothing uses the adapter until the shell task wires it in. Remove it then.
- `export_all` only reads, in one transaction. It makes no safety copy because it writes nothing.
- Failure points are debug-only: `force_next_write_failure()` (compiled out of release builds) and `Database::open_with(target, convert)`, which lets a debug build simulate an upgrade from an older format with a test chain. `open()` calls `open_with(FORMAT_VERSION, convert_to_current)`.
- The safety copy is written before the conversion runs, so a failing conversion also leaves the copy behind. The upgrade itself runs inside IndexedDB's own version-change transaction, so a failure rolls the version and the data back.
- No browser test is committed (Definition of Done section 5). The adapter was checked in headless Chromium with a temporary harness that is not part of the PR; no real phone.
