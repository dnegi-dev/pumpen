# 0127 – Machine screen: show each QR text once, with one copy action

| Field | Value |
| --- | --- |
| Issue | #127 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [#41](0041-screen-machine-detail-and-setup.md) |

## Goal

The section "QR text and numbers" on the Machine screen shows each QR text once and has one copy action per text that reads the same everywhere, so nothing looks duplicated.

## Context

- The owner sees "Copy QR text" more than once on the Machine screen. The screen prints one row per stored identifier, each with its own button "Copy QR text", and nothing removes identifiers that differ only by spaces. A code scanned twice, or typed once with trailing spaces, can appear twice.
- Which cause the owner saw is not known. This task removes both: duplicates and repeated labels.
- Files: `pumpen-web/src/screens/machine.rs` (`Identifiers`, `identifier_row`) only. If the cause turns out to be stored data, do not migrate it; only show it once.

## Contract

- The list shown is the machine's identifiers with duplicates removed after `Identifier::normalized()`, keeping the first of each, in the stored order.
- A QR text row shows the text and one button "Copy". With several QR texts each row keeps its own "Copy", and the section heading says what is copied ("QR text and numbers"). The notice after copying names the copied text's first 30 characters.
- Machine numbers are unchanged.

## Acceptance criteria

1. **Given** a machine with the same QR text stored twice (one with trailing spaces), **when** the Machine screen shows, **then** the text appears once with one "Copy" button. Check: test (a helper that dedupes the displayed identifiers)
2. **Given** a machine with two different QR texts, **when** shown, **then** each appears once with its own "Copy". Check: test
3. **Given** a QR text, **when** "Copy" is tapped, **then** it is on the clipboard and a notice says so. Check: phone
4. **Given** the screen, **when** the owner looks for "Copy QR text", **then** the label appears nowhere twice. Check: phone

## Out of scope

- Changing stored data, the core identifier rules, other screens.

## Deviations

none
