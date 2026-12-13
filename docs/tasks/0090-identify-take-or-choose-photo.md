# 0090 – Identify: take or choose a photo of the QR code from the scan step

| Field | Value |
| --- | --- |
| Issue | #90 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [#40](0040-screen-identify-machine.md) |

## Goal

While scanning a machine, the user can also take a picture, or pick one from the gallery, instead of aiming the live camera.

## Context

- **Release:** wave 8 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Files you own:** `crates/pumpen-web/src/screens/identify.rs` only. `PhotoStep` and `decode_photo` already exist; today the photo path shows only when the live camera cannot start, and its file input forces the camera (`capture="environment"`).
- Use only existing `pumpen-ui` components. If `FileInput` has no way to drop `capture`, add an optional prop in `input.rs` (this one file is allowed; keep the default as today).

## Contract

- `ScanStep` gets a second button "Photo" next to "Cancel" that stops the live camera and opens `PhotoStep`.
- `PhotoStep` lets the system offer both the camera and the gallery: no `capture` attribute. Its text says "Take or choose a photo of the QR code."
- A code found in the picture continues like a live scan. No code found shows the existing error and stays on `PhotoStep`; "Back" returns to the live scan.

## Acceptance criteria

1. **Given** the scan step, **when** "Photo" is tapped, **then** the live camera stops and the photo step opens. Check: phone
2. **Given** the photo step, **when** the user takes a picture of a QR code or picks one from the gallery, **then** the machine is identified as after a live scan. Check: phone
3. **Given** a picture without a QR code, **when** it is chosen, **then** a message says so and the user can try again, type the number, or go back. Check: phone
4. **Given** the live camera is denied, **when** the screen opens, **then** the photo step is shown directly, as today. Check: phone
5. **Given** the camera is stopped when leaving the scan step, **when** the screen is left by any route, **then** no camera light stays on. Check: phone

## Out of scope

- Reading several codes from one picture and any change to the decoder.

## Deviations

- `FileInput` already has an optional `capture` prop, so `input.rs` is unchanged: the photo step simply leaves `capture` out.
- The photo button's label is "Photo" (it was "Take photo"), because it now offers camera and gallery.
- Added a flag `camera_failed`: when the live camera could not start, "Back" in the photo step goes to the number field instead of the live scan, otherwise Back would retry the camera and land in the photo step again in a loop. In all other cases Back returns to the live scan, as the contract says.
- Not tried on a phone: checked in headless Chromium (fake camera, fake file input) that "Photo" ends the camera track, the file input has no `capture`, a picture without a code shows the error and stays on the photo step, and a picture of a QR code continues like a live scan. The "Back" route and a denied camera were not exercised in the browser.
