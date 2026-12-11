# 0006 – Send workouts and profiles to another phone as files, merged on import

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | R9 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | 4 from [overview section 4](../architecture/overview.md#4-quality-goals), and data safety |
| Supersedes | — (extends [ADR 0004](0004-json-backup-and-sets-csv-export.md): its backup and restore stay as they are; the sets CSV gets a person column) |

## Context

Several people can be logged on one phone, and each person has their own sets, PRs and machine settings ([overview, section 3](../architecture/overview.md#3-scope)). Usually everyone still has pumpen on their own phone. Two situations need data to move between phones:

- **Forgotten phone:** a training partner forgot their phone. Both are logged on one phone, and the partner's workout is sent to their phone afterwards.
- **Profile:** a partner trains with someone else's phone. Their machine settings, the machines they use and their plans should be there too.

[ADR 0004](0004-json-backup-and-sets-csv-export.md) only knows the full backup of a whole phone, and its restore replaces all data. That would wipe the receiving phone. There is no server, so the only way between phones is a file.

ADR 0003 doesn't define record IDs. IDs made on two phones must never collide, and merging needs the time of each record's last change.

What the platform offers, checked on 2026-12-11:

- `crypto.randomUUID()` returns a version 4 UUID from a cryptographically secure random generator. It only works in secure contexts (HTTPS), which GitHub Pages provides. Safari 15.4+ (iOS mirrors Safari) and Chrome 92+.
- `web-sys` exposes it as `Crypto::random_uuid`. `web-sys` is already part of `pumpen-web` ([ADR 0001](0001-rust-core-with-leptos-ui.md)), so no new crate is needed.

## Decision drivers

1. **Forgotten phone:** a workout logged for someone else reaches their phone without retyping.
2. **Settings travel:** machine settings, machines and plans can be brought to another phone.
3. **No data loss on either phone:** an import never silently drops or overwrites data.
4. **One person per file:** a file never carries another person's sets.
5. **Same machinery as the backup:** the same file envelope, versioning and delivery as ADR 0004, Rust only, no new crate.

## Options considered

### Option A – Workout and profile files, merged on import

- Good: covers both situations. A file only holds one person's data.
- Good: the receiving phone keeps everything it has, and conflicts are shown.
- Bad: merging needs stable IDs, change times, matching rules and a conflict screen.

### Option B – Export of one person, restored by replacing that person's data

- Good: no conflict rules, close to ADR 0004.
- Bad: it doesn't fit the forgotten phone, because importing one workout would replace the person's whole history. Shared records such as machines and plans have no clear owner to replace.

### Option C – Send the full backup and merge it

- Good: only one file type.
- Bad: every other person's data leaves the phone too. A merge would also make the full restore of ADR 0004 complicated.

## Decision

We use **Option A**.

### Record IDs and change times

Every record of every type gets:

- **`id`**: a UUID v4, made when the record is created. `pumpen-web` creates it with `crypto.randomUUID()` and hands it to `pumpen-core` through an `IdSource` port. `pumpen-core` stores it in the newtype `RecordId`. Tests use a deterministic `IdSource`.
- **`updated_at`**: the UTC time of the last change, set through a `Clock` port. A soft delete sets `deleted_at` and `updated_at`.

Both are part of the first record format, so no migration is needed.

### Transfer files

Two new JSON files, written and delivered like the backup in ADR 0004: the same header with its own `format` value, the same record format and `format_version`, and the share sheet with text and download fallbacks. Both always hold exactly one person.

| File | Name | Content |
| --- | --- | --- |
| Workout file | `pumpen-workout-YYYY-MM-DD-{person}.json` | One workout of one person: their sets, their current machine settings for the machines used, and the exercises, machines, gyms and plan the workout refers to. The other participants appear by **name only**, without IDs and without their sets. |
| Profile file | `pumpen-profile-YYYY-MM-DD-{person}.json` | The person (ID and name), their machine settings, the machines they have used with how each was identified (QR content or machine number), the gyms of those machines, the plans they have used and the exercises all of these refer to. No sets and no body metrics. |

### Import

1. The user picks a file. pumpen checks the header like ADR 0004: older versions are converted, newer ones are rejected. It then shows what the file contains.
2. **Matching.** Each item in the file is matched to a local item, in this order, or added as new:

   | Item | Match order |
   | --- | --- |
   | Person | 1. same `id`. 2. Otherwise pumpen asks which local person to merge into, or to create a new one. |
   | Gym | Same as person. |
   | Machine | 1. same `id`. 2. same identification: the QR content, or the machine number in the matched gym. 3. a local machine in the same gym for the same type of exercise, if there is exactly one. 4. Otherwise new. |
   | Exercise | 1. same `id`. 2. a local exercise of the same type, if there is exactly one. 3. Otherwise new. |
   | Workout, set, plan, machine setting | Same `id`, otherwise new. |

   Every match is stored as an alias of the local record, so the next import matches by `id` directly. "Exactly one" keeps variations apart: "Lat pulldown, wide grip" and "Lat pulldown, narrow grip" are both lat pulldowns, so neither is picked automatically.
3. **Merging.** Records only in the file are added. Records only on the phone stay. A record that is on both sides with different content is a **conflict**.
4. **Conflicts.** pumpen lists each conflict with both versions and their change times. The user picks per conflict, or for all at once: **newer wins**, **file wins** or **phone wins**. A deletion counts as a change.
5. **Safety.** Like a restore in ADR 0004: pumpen first exports the current data, then copies the stores to the backup database, and applies the merge in one go. If it fails, nothing changes.

### What stays as it is

- The **full backup** of ADR 0004 is still restored by replacing all data and is never merged. The 7-day reminder only counts full backups; transfer files are not backups.
- The **sets CSV** of ADR 0004 gets a person column.

### Placement

Building and reading the files, conversion, matching, conflict detection and the three bulk rules are pure functions in `pumpen-core`. `crypto.randomUUID()`, the file picker, sharing and the dialogs (which person, conflicts) are in `pumpen-web` ([ADR 0001](0001-rust-core-with-leptos-ui.md)).

## Consequences

- Positive: a partner's workout reaches their phone without retyping.
- Positive: a partner can train on another phone with their own machine settings, machines and plans.
- Positive: a file never carries another person's sets, and an import never drops data without the user seeing it.
- Negative: "newer wins" trusts both phones' clocks. A wrong clock lets the wrong change win; the conflict list shows the times, so the user can override.
- Negative: until the matching dialog exists, an unclear machine or exercise is added as new and shows up twice in lists and progress.
- Negative: pumpen needs iOS Safari 15.4+ for `crypto.randomUUID()`, up from 14 in ADR 0004.
- Negative: two more file formats share `format_version` with the backup, so their conversion steps are kept forever too.
- Negative: every import starts with an automatic full export, one extra step.
- Follow-up:
  - A matching dialog to link unclear machines and exercises by hand, and to fix wrong aliases.
  - R10 (data model) adds gyms, aliases, `id` and `updated_at` to the entity types.
  - Tasks: record IDs and change times; workout file; profile file; import with matching and conflict list; person column in the CSV.

## Enforcement

- **Automated:** `cargo test` in `pumpen-core`:
  - one fixture per file kind and `format_version`, imported into a phone state with existing data;
  - each step of the matching order, including "exactly one" with two variations of the same type;
  - each bulk rule (newer, file, phone) and deletions as changes;
  - a workout file of a shared workout contains no other person's `id` or sets.
- **Review:** the [Definition of Done](../definition-of-done.md) data-safety items. A reviewer checks that every new record type has `id` and `updated_at`, and that a change to the record format bumps `format_version` for all three file kinds.

## Sources

- <https://developer.mozilla.org/en-US/docs/Web/API/Crypto/randomUUID> (accessed 2026-12-11): "generate a v4 UUID using a cryptographically secure random number generator"; "available only in secure contexts (HTTPS)"
- <https://github.com/mdn/browser-compat-data/blob/main/api/Crypto.json> (accessed 2026-12-11): `randomUUID` in Safari 15.4 (Safari on iOS mirrors it) and Chrome 92 (Chrome for Android mirrors it)
- <https://docs.rs/web-sys/latest/web_sys/struct.Crypto.html> (accessed 2026-12-11): `Crypto::random_uuid`
