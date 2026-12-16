# 0155 – Remove a QR code or number from a registered machine

| Field | Value |
| --- | --- |
| Issue | #155 |
| Related | [0143](0143-machine-hub-and-subpages.md), [0126](0126-identify-link-submenu.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner can remove a stored QR text or machine number from a machine again, for example after linking a wrong code, so the code can be linked to another machine or scanned as new.

## Context

A machine keeps its codes in `identifiers` (`Identifier::QrText` or `Identifier::Number`, `pumpen-core/src/machine.rs`). `link_identifier` adds one; nothing removes one. The Codes sub-page (`screens/machine/codes.rs`) lists them read-only, a tap copies the text. A code that is no longer stored is unknown on the next scan, so the link choices of [0126](0126-identify-link-submenu.md) apply again. Numbers use the same list, so the same removal applies to them (💭 assumption: the owner wants both; QR text is the stated need).

## Acceptance criteria

1. **Given** a machine with two codes, **when** one is removed, **then** `unlink_identifier` returns the machine without that code and the other stays. Check: test
2. **Given** a code the machine does not have, **when** `unlink_identifier` runs, **then** the machine is unchanged. Check: test
3. **Given** the Codes sub-page, **when** a row's remove action is used, **then** a `Dialog` asks first, naming the code, and Cancel changes nothing. Check: phone
4. **Given** the Dialog is confirmed, **when** it closes, **then** the code is gone from the list, the hub summary updates and a "Saved" toast shows. Check: phone
5. **Given** the last code is removed, **when** the Dialog opens, **then** its text warns that the machine can no longer be found by scanning. Check: phone
6. **Given** a removed code, **when** it is scanned later, **then** it counts as unknown and the link choices appear. Check: phone
7. **Given** the Codes rows, **when** read, **then** copying still works and removal is a separate control (a plain row tap never removes). Check: phone

## Out of scope

- Adding or editing codes on this page (linking stays in Identify).
- Removing a code from a machine in another gym.

## Deviations

- Added the generic `SplitMenuRow` to `pumpen-ui` (`menu.rs`): a `MenuRow` with a second icon button, because a `MenuRow` is one button and nesting buttons is invalid HTML.
- `unlink_identifier` takes `&Identifier` and compares normalized (trimmed) values.
