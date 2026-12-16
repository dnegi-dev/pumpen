# 0143 – Machine screen as a hub with sub-pages

| Field | Value |
| --- | --- |
| Issue | #143 |
| Related | [0140](0140-navigation-redesign.md) (design, sections named below), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0129](0129-machines-manage-scanned-machines.md), [0142](0142-ui-menu-components.md) |

## Goal

The Machine screen becomes a hub with the rows Details, Exercises, Weights, Settings and Codes and a red Remove machine row, each sub-page with one job.

## Context

Design: 0140, section "Machine (hub)" and "Sub-page rules". Needs the components of 0142. Add `Screen::MachinePart(RecordId, MachinePart)` in `nav.rs`, wire it in `app.rs` and `screens/mod.rs`, and split `screens/machine.rs` into `screens/machine/{mod,details,exercises,weights,fields,codes}.rs`. Keep all existing behaviour (rename rules, measure change warning, weight generation, per-exercise settings, copy, remove with Dialog); only the structure changes. Back with unsaved edits asks "Discard changes?" in a `Dialog`. Save goes back to the hub and shows the toast "Saved". Chain A with 0144, 0145, 0146 on one worker, this one first. Model: Sonnet.

## Acceptance criteria

1. **Given** a machine, **when** it opens, **then** it shows the five rows with summaries and chevrons and a red Remove machine row last. Check: phone
2. **Given** the Weights sub-page with a changed list, **when** Next Save is tapped, **then** it saves, goes back to the hub, the summary updates and a Saved toast shows. Check: phone
3. **Given** a Save sub-page with unsaved edits, **when** Back is tapped, **then** a Dialog asks Discard changes, and Keep editing changes nothing. Check: phone
4. **Given** an exercise row, **when** it is tapped, **then** a Dialog offers the measure choice with the existing warning, and Cancel changes nothing. Check: phone
5. **Given** Remove machine, **when** tapped, **then** the existing Dialog asks first. Check: phone
6. **Given** the system back on any sub-page, **when** used, **then** it returns to the previous screen. Check: test (history) and phone

## Out of scope

- Identify, Workout and the data model.
- Changing how a field, weight list or exercise is validated.

## Deviations

- Tapping a number row on Codes copies it too (the design only names QR rows), so all rows in the group behave alike.
- The toast lives in the shell (`Nav::toast_message`, `show_toast`) so "Saved" survives the step back to the hub. `PageTitle` hides an empty overline.
- Weights keeps today's choice labels "Generate" and "Enter values".
