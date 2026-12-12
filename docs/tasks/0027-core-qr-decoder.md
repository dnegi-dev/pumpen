# 0027 – QR decoding from greyscale pixels with rqrr

| Field | Value |
| --- | --- |
| Issue | #27 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) |

## Goal

A greyscale camera frame or photo can be decoded to the QR text in pure Rust, natively testable, so scanning needs no browser API.

## Context

- **Release:** v0.1, wave 2 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#19](./0019-core-kernel.md). Start only when these are merged.
- **Files you own:** `pumpen-core/src/qr.rs`, `pumpen-core/tests/fixtures/`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md): `pumpen-web` turns frames into greyscale pixels and `pumpen-core` decodes them with `rqrr` until a code is found. `rqrr = { version = "=0.11.0", default-features = false }` is already declared by the scaffold task; [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) is its crate ADR.
- Do not add a QR *encoder* crate or an image crate. Create the test fixtures once outside the repo (for example with the `qrencode` command line tool and an image converter) and commit them as raw greyscale bytes next to the tests, with the size in the file name (`hello_240x240.gray`).

## Contract

- `GrayImage { width: u32, height: u32, pixels: Vec<u8> }` with `GrayImage::new(width, height, pixels) -> Result<_, QrError>` (the buffer length must equal `width × height`).
- `rgba_to_gray(width, height, rgba: &[u8]) -> Result<GrayImage, QrError>`: integer luma `(77·R + 150·G + 43·B) >> 8`; alpha is ignored; the buffer length must be `4 × width × height`.
- `decode_qr(&GrayImage) -> Option<String>`: the first decodable code, trimmed. A frame without a code, a blank frame and a tiny image return `None` and never panic.

## Acceptance criteria

1. **Given** a fixture with the text `PUMPEN-TEST-001`, **when** `decode_qr` runs, **then** it returns exactly that text. Check: test
2. **Given** the same code rotated by 90° and scaled to half size, and with mild noise, **when** decoded, **then** the text is returned for each fixture. Check: test
3. **Given** a blank white image and an image with no code, **when** decoded, **then** `None`. Check: test
4. **Given** a pixel buffer of the wrong length, **when** `GrayImage::new` and `rgba_to_gray` run, **then** an error, no panic. Check: test
5. **Given** an RGBA pixel of pure red, green, blue and white, **when** `rgba_to_gray` runs, **then** luma values 76, 149, 42 and 255 (integer formula). Check: test
6. **Given** a 1×1 and a 0×0 image, **when** decoded, **then** `None` or an error, no panic. Check: test

## Out of scope

- Camera frames, canvas and `get_image_data` (camera and image task).
- Generating QR codes.

## Deviations

- **White clamps to 255.** The weights add up to 270, so the formula gives 268 for a white pixel, which does not fit a byte. `rgba_to_gray` clamps the result to 255, which is what acceptance criterion 5 asks for. Other values are unchanged.
- **Empty text is no code.** If a code decodes to text that is empty after trimming, `decode_qr` treats it as no code and looks at the next grid. The spec does not say this.
- **Error type.** `QrError` has two variants, `BufferLength` and `TooLarge` (the size overflows `usize`). The spec named only the type.
- **Fixtures.** Generated once outside the repo with the `qrcode` Python package and Pillow; the generator is not committed. One extra fixture (`pumpen_test_001_padded_240x240.gray`, text with spaces around it) tests the trimming in the contract.
