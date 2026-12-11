# 0003 – Store data in IndexedDB as records, saved immediately, via the `idb` crate

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | R2 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | 1 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — |

## Context

All pumpen data lives only in the browser on the phone. There is no server and no sync ([overview, section 5](../architecture/overview.md#5-constraints)), so data the browser deletes is gone unless the user exported it. The data volume is small: years of workouts amount to a few megabytes.

What the browsers say about deleting data:

- **iOS (WebKit, 2023 policy):** by default every site is "best-effort". When the overall quota is exceeded or the device runs low on storage, WebKit deletes whole origins, least recently used first. `navigator.storage.persist()` exists, and WebKit grants it based on heuristics, "like whether the website is opened as a Home Screen Web App".
- **iOS 7-day rule (WebKit, 2020):** Safari deletes script-written data after 7 days of use without interaction. Home-screen web apps have their own counter, and WebKit did not expect their first-party data to be deleted.
- **Android Chrome:** `persist()` is granted automatically when the site counts as "important", e.g. installed. Persistent data is then only deleted by the user.

[ADR 0001](0001-rust-core-with-leptos-ui.md) puts the domain in `pumpen-core` with ports (traits), and the browser adapters in `pumpen-web`. It also requires Rust only. [ADR 0002](0002-pin-dependencies-and-cache-in-ci.md) requires exact pins, and the [Definition of Done](../definition-of-done.md) requires an ADR for every new crate. This ADR is that ADR for `idb`.

## Decision drivers

1. **No data loss:** a logged set survives the app being closed, killed or updated.
2. **Fast logging:** saving must not slow down the UI (quality goal 1).
3. **Small and Rust only:** no large extra download, no JavaScript library.
4. **Simple** to build, query and migrate.
5. **Maintained crate:** a release within the last 12 months.

## Options considered

### Option A – IndexedDB through the `idb` crate

- Good: the browser's own database, supported in iOS Safari since 10.3. Nothing extra to download.
- Good: `idb` 0.6.5 was released 2025-12-29. The author of the older `rexie` crate recommends `idb` for new projects.
- Bad: no SQL. Progress statistics are computed in Rust over the records, which is fine at this data size.
- Other IndexedDB crates: `indexed_db_futures` has more downloads, but its last release (0.6.4, 2025-05-11) is older than 12 months. `rexie` 0.6.2 (2024-08-12) gets bug fixes only.

### Option B – SQLite compiled to WebAssembly (`sqlite-wasm-rs`)

- Good: real SQL for statistics. Actively released (0.7.0 on 2026-12-02).
- Bad: a much larger download. It is unverified how it stores data permanently on iOS.

### Option C – Files in the Origin Private File System (OPFS)

- Good: simple files, supported in iOS Safari since 15.2.
- Bad: fast synchronous access only inside a worker. Queries, indexes and safe partial updates would have to be built by hand.

## Decision

We use **Option A: IndexedDB, accessed from Rust through `idb`**, pinned exactly per ADR 0002.

- **Ports and adapters:** `pumpen-core` defines one repository trait per entity type: workouts, sets, plans, exercises, machines, body metrics. `pumpen-web` implements them with IndexedDB. Tests in `pumpen-core` use an in-memory implementation.
- **Records:** one object store per entity type. Records are created, updated and deleted in place, and serialized with `serde`.
- **Saved immediately:** every change is written in its own transaction right away. The UI shows a set as logged only after the write has succeeded.
- **Soft delete:** deleting sets a `deleted_at` timestamp. Soft-deleted records are hidden everywhere, and repository methods leave them out by default. A **"Clean up" function in the menu** permanently removes all soft-deleted records.
- **Persistent storage:** on start, pumpen silently calls `navigator.storage.persist()` if the storage isn't persistent yet. The UI shows nothing about it.
- **Migrations:** the IndexedDB database version is the schema version. Before an upgrade, the existing stores are copied to a separate backup database. Then the data is migrated, and the copy is deleted only after the migration has succeeded. If the migration fails, the original data stays untouched. The conversion from the old record format to the new one is a pure function in `pumpen-core`, so `cargo test` can prove that old data still loads.

## Consequences

- Positive: no extra download and no extra language. The storage technology can be replaced behind the repository traits.
- Positive: a set is safe as soon as it shows as logged.
- Negative: `persist()` is only a heuristic on iOS, and the user doesn't see whether it was granted. Export and backup stay the only real safety net (ADR 0004).
- Negative: soft-deleted records take space until "Clean up" is run. Every query must leave them out, so the repository does that by default.
- Negative: a migration temporarily needs about twice the storage, for the copy.
- Follow-up:
  - ADR 0004 on backup, export and restore (R3). Open there: whether exports include soft-deleted records.
  - An ADR on how weights are stored (e.g. integer grams instead of floating-point kilograms), before the first record format is written.
  - Task: IndexedDB adapter and repository traits.

## Enforcement

- **Automated:** from the first storage PR on, `cargo test` covers the migration functions in `pumpen-core`, and the repository tests check that soft-deleted records are left out by default.
- **Review:** the [Definition of Done](../definition-of-done.md) data-safety items (migration, test that old data loads, export/import still works). A reviewer also checks that no UI code writes to IndexedDB directly, bypassing the repository traits.

## Sources

- <https://webkit.org/blog/14403/updates-to-storage-policy/> (accessed 2026-12-11): best-effort by default; eviction per origin, least recently used, "when exceeding the overall quota, when the system is under storage pressure"; `persist()` granted by heuristics "like whether the website is opened as a Home Screen Web App"
- <https://webkit.org/blog/10218/full-third-party-cookie-blocking-and-more/> (accessed 2026-12-11): the 7-day rule; home-screen web apps "have their own counter of days of use"
- <https://web.dev/articles/persistent-storage> (accessed 2026-12-11): Chrome grants persistent storage automatically to "important" sites; persistent data is not evicted automatically
- <https://caniuse.com/indexeddb2> (accessed 2026-12-11): IndexedDB 2.0 supported in iOS Safari since 10.3
- <https://caniuse.com/mdn-api_storagemanager_getdirectory> (accessed 2026-12-11): OPFS supported in iOS Safari since 15.2
- <https://crates.io/crates/idb> (accessed 2026-12-11): 0.6.5, released 2025-12-29
- <https://crates.io/crates/indexed_db_futures> (accessed 2026-12-11): 0.6.4, released 2025-05-11
- <https://crates.io/crates/rexie>, <https://github.com/devashishdxt/rexie> (accessed 2026-12-11): 0.6.2 (2024-08-12); the README recommends `idb` for new projects
- <https://crates.io/crates/sqlite-wasm-rs> (accessed 2026-12-11): 0.7.0, released 2026-12-02
