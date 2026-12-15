# 0120 – Scanner: read QR codes with light modules on a dark background

| Field | Value |
| --- | --- |
| Issue | #120 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [#27](0027-core-qr-decoder.md), [#90](0090-scan-photo-button.md) |

## Goal

The scanner also reads QR codes that are printed inverted (light modules on a dark sticker), such as the code on the gym80 rowing machine.

## Context

- The owner could not scan the QR code on a gym80 machine. The photo shows a normal QR (three finder squares) on a black sticker with light modules.
- Decoding that photo with the pixels inverted gives `https://gym80.de/de/uebungsausfuehrung/3040-rudermaschine-video/`. Decoding it as it is gives nothing (checked with OpenCV, not with `rqrr`).
- `rqrr` expects dark modules on a light background. The fix is to try the inverted pixels when the first pass finds no code.
- Files: `pumpen-core/src/qr.rs` only. The camera and photo adapters already hand over greyscale pixels.

## Contract

- The existing decode function keeps its name and signature. It first tries the pixels as they are, then, only if nothing was found, a copy with every pixel inverted (`255 - v`).
- A normal code is decoded in one pass, as before.

## Acceptance criteria

1. **Given** a generated QR with light modules on a dark background, **when** it is decoded, **then** the text is returned. Check: test
2. **Given** a normal QR, **when** it is decoded, **then** the text is returned and the inverted pass is not needed. Check: test
3. **Given** pixels without a QR, **when** decoded, **then** none is found. Check: test
4. **Given** the gym80 sticker, **when** scanned with the camera or the photo button, **then** the machine is identified by that text. Check: phone

## Out of scope

- Micro-QR and other formats, a different decoder library, a catalog entry or QR pattern for gym80 (no verified source; the text is a link per exercise page).

## Deviations

none
