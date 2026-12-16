# 0146 – Home: three tiles with counts and a Settings row

| Field | Value |
| --- | --- |
| Issue | #146 |
| Related | [0140](0140-navigation-redesign.md) (design, sections named below), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0144](0144-settings-hub-and-subpages.md), [0145](0145-plans-list-screen.md) |

## Goal

Home shows the hero tile Start workout, the tiles Machines and Plans with counts, and one Settings row; Backup and the build caption are gone from Home.

## Context

Design: 0140, section "Home". Needs 0144 (Backup reachable from Settings) and 0145 (Plans tile opens the list). Uses the `Tile` detail line and a `MenuRow` from 0142. File: `screens/home.rs`. The reminder banner keeps its Export action. Last task of chain A. Model: Haiku.

## Acceptance criteria

1. **Given** Home, **when** it opens, **then** it shows Start workout, Machines and Plans tiles and a Settings row, no Backup tile and no build caption. Check: phone
2. **Given** machines and plans exist, **when** Home opens, **then** the tiles show their counts; with none they show No machines yet and No plans yet. Check: phone
3. **Given** the Plans tile, **when** tapped, **then** the plans list opens. Check: phone

## Out of scope

- Anything outside Home.

## Deviations

- The Plans tile already opened the list from task #145 (one line there); this task adds the counts.
- Counts stay empty until the lists are read (a few milliseconds), then read like "2 machines" or "No plans yet".
