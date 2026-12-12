# 0030 – Platform adapters: clock, ids, geolocation, file sharing and file reading

| Field | Value |
| --- | --- |
| Issue | #30 |
| Related | [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md), [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) |

## Goal

The browser services that the core's ports and the export flow need exist behind small functions: time, unique ids, one position fix, sharing or downloading a file, and reading a picked file.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/platform/{mod,clock,ids,share,geo,files}.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0006](../adr/0006-send-workouts-and-profiles-between-phones.md): ids are made by `crypto.randomUUID()` and handed to the core through the `IdSource` port; the clock implements `Clock`.
- [ADR 0004](../adr/0004-json-backup-and-sets-csv-export.md): delivery is a tap, then (1) the share sheet if `canShare()` accepts the file, (2) if the JSON type is refused, the same content as `text/plain`, (3) a download if sharing files is impossible. This must work in iOS Safari and Android Chrome.
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md): one position fix, the position never leaves the phone.
- No automated browser tests (Definition of Done §5). Keep each function small and say how you checked it.

## Contract

- `BrowserClock` implements `Clock` (`js_sys::Date::now()`); `BrowserIdSource` implements `IdSource` (`crypto.randomUUID()`, with a clear error if unavailable).
- `share_file(name: &str, mime: &str, content: &str) -> ShareOutcome { Shared, Downloaded, Cancelled }` implementing the three delivery steps. A user who closes the share sheet gets `Cancelled`, not an error.
- `current_position(timeout_ms) -> Result<GeoPoint, GeoError>`: one fix, `GeoError { Denied, Unavailable, Timeout }`. `GeoPoint` is the core's type from the directory task. Until that task is merged, define a local `(f64, f64)` and adapt when rebasing.
- `read_file_text(&File) -> Result<String, FileError>` and `read_file_bytes(&File) -> Result<Vec<u8>, FileError>`.

## Acceptance criteria

1. **Given** an iPhone and an Android phone, **when** `share_file` runs with a JSON file, **then** the share sheet opens with the file; closing it returns `Cancelled`. Check: phone
2. **Given** a desktop browser without file sharing, **when** `share_file` runs, **then** the file downloads. Check: phone
3. **Given** a browser that refuses the JSON type for sharing, **when** `share_file` runs, **then** the same content is shared as text. Check: phone
4. **Given** location permission refused, **when** `current_position` runs, **then** `Denied` is returned and nothing is stored. Check: phone
5. **Given** `BrowserIdSource` called twice, **when** ids are compared, **then** they differ and look like UUID v4. Check: phone
6. **Given** `read_file_text` on a picked JSON file, **when** it runs, **then** the text equals the file content. Check: phone

## Out of scope

- The file picker control (a `pumpen-ui` input component).
- Camera and image functions (camera and image task).
- Any screen.

## Deviations

- `GeoPoint` is a local struct `{ lat, lon }` in `geo.rs` because task #25 runs in parallel. Swap it for the core type when #25 is merged.
- Each file has `#![allow(dead_code)]` until the app shell uses the adapters.
- `BrowserIdSource::new_id` panics with a clear message if `crypto.randomUUID` is missing, because the `IdSource` port cannot return an error. `try_new_id` returns the message as `Err` instead.
- Step 2 of `share_file` shares the content as a `text/plain` file named `<name>.txt`. If nothing can deliver the file (no document), it returns `Cancelled`.
- Checked in headless Chromium with a temporary harness (not committed): two ids differ and match UUID v4, `read_file_text` and `read_file_bytes` return the file content, the download fallback saves the exact content, a stubbed `canShare` that refuses JSON shares `b.json.txt` as `text/plain`, a stubbed `AbortError` gives `Cancelled`, geolocation without permission gives `Denied` and with a granted fake position gives the point. Not checked: the real iOS and Android share sheets and a real GPS fix.
