# 0145 – Plans list screen, wizard opens a new or saved plan

| Field | Value |
| --- | --- |
| Issue | #145 |
| Related | [0140](0140-navigation-redesign.md) (design, sections named below), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [0142](0142-ui-menu-components.md) |

## Goal

Plans has its own list screen; the wizard opens a new or a saved plan, and step 0 keeps only the name.

## Context

Design: 0140, section "Plans". Needs 0142 and runs after 0144 in chain A (shared `nav.rs`, `app.rs`, `screens/mod.rs`). Add `Screen::Plans` and `screens/plans.rs`; change `screens/plan.rs`. Next is New plan; a row opens the wizard at step 1 with that plan. Delete plan becomes a red row on the first step of an opened plan, with the existing Dialog. Model: Sonnet.

## Acceptance criteria

1. **Given** saved plans, **when** Plans opens, **then** a list shows each with its exercise count and a chevron. Check: phone
2. **Given** the list, **when** New plan is tapped, **then** an empty wizard starts at the name step. Check: phone
3. **Given** a plan row, **when** tapped, **then** the wizard opens that plan at step 1. Check: phone
4. **Given** an opened plan, **when** Delete plan is tapped, **then** a Dialog asks before it is deleted. Check: phone
5. **Given** no plans, **when** Plans opens, **then** an empty state explains it and Next is New plan. Check: phone

## Out of scope

- Changing how plans are built or stored.

## Deviations

- `screens/home.rs` changes one line: the Plans tile opens `Screen::Plans` instead of the wizard, so the new screen is reachable before task #146 reworks Home.
- The wizard learns which plan to open through `plan::start_new` / `plan::start_with` (a thread-local read once on mount), not through a `Screen` payload, so `Screen::PlanWizard` stays as it is.
- Save and Delete plan show a toast ("Saved", "Plan deleted") and go back to the Plans list instead of a banner on the wizard.
- Not verified: the flow through the Identify screen (camera) to add an exercise; the draft handling for it is unchanged.
