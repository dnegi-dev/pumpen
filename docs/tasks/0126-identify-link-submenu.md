# 0126 – Identify: linking a code to a machine becomes a submenu

| Field | Value |
| --- | --- |
| Issue | #126 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [#40](0040-screen-identify-machine.md) |

## Goal

After scanning a code nobody knows, the owner sees two clear choices instead of a long list of machines that link on one tap: "Link to an existing machine" and "Make a new machine". The list is a submenu, so a stray tap cannot link a code to the wrong machine.

## Context

- Today the step shows the heading "Link it to a machine you have" with every machine of the gym as a tappable row, and below it the whole new-machine form. The owner finds the rows misleading: a tap links at once, and nothing says what is about to happen.
- Files: `pumpen-web/src/screens/identify.rs` only (`LinkStep`). No new `pumpen-ui` component: use `Button`, `List`, `ListItem`, `Heading`, `Text`, and `Dialog` as already imported.

## Contract

- The step shows the code (`describe_identifier`) and, if the gym has machines, a button "Link to an existing machine". A second button "Make a new machine" shows the new-machine form (the current form, unchanged). With no machines in the gym only the form is shown, as today.
- "Link to an existing machine" opens a sub-step with a heading "Which machine is this code for?", the machine list and "Back". It follows ADR 0012: the bottom bar's Back returns to the two choices.
- Tapping a machine in that list asks in a `Dialog` ("Link this code to the machine?") with Link and Cancel. Link runs the existing link logic (`link_identifier`), with the existing error texts (for example when the code is already linked elsewhere).

## Acceptance criteria

1. **Given** an unknown code and a gym with machines, **when** the step opens, **then** the owner sees the code, "Link to an existing machine" and "Make a new machine", and no machine list and no form. Check: phone
2. **Given** that step, **when** "Link to an existing machine" is tapped, **then** the machine list shows, and Back returns to the two choices. Check: phone
3. **Given** the list, **when** a machine is tapped, **then** a `Dialog` asks first, and Link saves the code on that machine. Check: phone
4. **Given** the dialog, **when** Cancel is chosen, **then** nothing is saved. Check: phone
5. **Given** a gym with no machines, **when** the step opens, **then** only the new-machine form shows. Check: phone

## Out of scope

- Changing the new-machine form, the core linking rules, other identify steps.

## Deviations

none
