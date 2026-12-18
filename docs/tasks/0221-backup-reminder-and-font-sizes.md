# 0221 – Settings: backup reminder interval and more font sizes

| Field | Value |
| --- | --- |
| Issue | #221 |
| Related | [0045](0045-screen-backup-and-restore.md), [0028](0028-core-backup-and-csv-formats.md), [0140](0140-navigation-redesign.md) |

## Goal

The owner can switch the backup reminder off or choose how often it shows, and can pick from more font sizes, smaller and larger than today.

## Context

The reminder banner on Home (`screens/reminder.rs`) shows when there is data and the last JSON export is missing or over 7 days old (`needs_reminder` in `pumpen-core/src/backup.rs`, constant `REMINDER_AFTER_MS`). There is no setting for it. The UI size is `UiScale` in `pumpen-core/src/logging.rs` with the steps 85, 100, 115, 130 and 150 percent, shown in Settings → Display (`screens/settings.rs`, `save_ui_scale`). `restore_ui_scale` in `pumpen-ui/src/layout.rs` already accepts 50 to 200 percent.

## Design

- **Reminder setting:** `AppSettings.backup_reminder: BackupReminder` with serde default. Values: `Off`, `Days3`, `Days7` (default, today's behaviour), `Days14`, `Days30`. No format version change, because old data loads with the default.
- `needs_reminder` takes the chosen interval: `Off` is never due, otherwise due when no export exists or the last one is older than the interval.
- **Settings:** a row "Backup reminder" in the Backup group, with the current value as its text ("Off", "Every 7 days"). It uses the same pattern as "Rest reminder" ([0199](0199-workout-last-time-and-timers.md)): a `Choice` with one option per value.
- **Font sizes:** `UiScale::STEPS` becomes 70, 85, 100, 115, 130, 150, 175 and 200 percent. Settings shows all of them; the default stays 100. The helper functions (`steps`, `step_index`, `clamped`) follow the new list. A saved value that is no longer a step is snapped to the nearest one.

## Acceptance criteria

1. **Given** the reminder set to Off, **when** Home opens with data and no export, **then** no banner shows. Check: test (`needs_reminder`) and phone
2. **Given** an interval of N days, **when** the last export is older than N days, **then** the banner shows; **when** it is younger, **then** not. Check: test
3. **Given** an existing install, **when** the app updates, **then** the reminder is "Every 7 days" and behaves as before. Check: test (default) and phone
4. **Given** Settings, **when** the owner picks another interval, **then** it is saved and the row shows it. Check: phone
5. **Given** Settings → Display, **when** the owner picks 70 % or 200 %, **then** the whole UI scales at once, and the choice survives a restart. Check: phone
6. **Given** a saved size that is not in the list, **when** the app starts, **then** the nearest step is used. Check: test
7. **Given** the largest size, **when** Settings, Home and the workout are open, **then** nothing is cut off or overlaps; what does not fit scrolls. Check: phone

## Out of scope

- A free size slider or a separate text-only size.
- Changing what the banner says or its action.

## Deviations

- The row and chips read "Off", "3 days", "7 days", "14 days", "30 days" instead of "Every N days": "Every 7 days" was cut off in the row at 100 %. The dialog text says what the interval means.
- The row sits in the Data group (next to "Backup and restore"), which is the backup group in Settings.
- `pumpen-ui` `menu.rs`: at 200 % a long row title overlapped the value. The title now breaks inside a word when it must, and the value gives way first (it can disappear entirely at 200 % on a 390 px phone).
- `BackupReminder` lives in `pumpen-core/src/backup.rs` (next to `needs_reminder`); `logging.rs` imports it.
