# 0144 – Settings as a hub with sub-pages, Backup under Data

| Field | Value |
| --- | --- |
| Issue | #144 |
| Related | [0140](0140-navigation-redesign.md) (design, sections named below), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0093](0093-settings-screen.md), [0142](0142-ui-menu-components.md) |

## Goal

Settings becomes a hub with the groups For the person, App, Data and About, and Backup and restore is reachable there instead of on Home.

## Context

Design: 0140, section "Settings (hub)". Needs 0142 and runs after 0143 in chain A (shared `nav.rs`, `app.rs`). Add `Screen::SettingsPart(SettingsPart)`; sub-pages Hold time, Display (appearance, size, motion), Navigation (one caption for the selected option). Settings that apply at once have no Next. The group For the person is hidden without a person. Delete all data keeps its typed-DELETE Dialog and the Export a backup first link. The build number moves to the About footer. The Backup screen stays as it is and gets a row under Data. Model: Sonnet.

## Acceptance criteria

1. **Given** Settings, **when** it opens, **then** it shows the groups For the person, App, Data and About with summaries. Check: phone
2. **Given** the Display sub-page, **when** a choice changes, **then** it applies at once and the hub summary updates. Check: phone
3. **Given** Data, **when** Backup and restore is tapped, **then** the Backup screen opens, and Back returns to Settings. Check: phone
4. **Given** Delete all data, **when** tapped, **then** the existing Dialog asks first. Check: phone
5. **Given** no person exists, **when** Settings opens, **then** the For the person group is hidden. Check: phone

## Out of scope

- Changing what any setting does.
- Managing people and gyms.

## Deviations

- "Delete all data" is a red row inside the Data group (as in the design's tree), not in a group of its own.
- The hub reads the appearance and size from storage when it opens, so the summary shows them after a quick Back only once the save has finished (a few milliseconds).
- Not verified: the hidden For the person group without a person (the first start always creates one before Settings can be opened); the code only renders the group when a person is active.
