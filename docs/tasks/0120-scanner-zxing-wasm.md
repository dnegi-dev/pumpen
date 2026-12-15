# 0120 – Scanner: read QR codes with ZXing (inverted, rotated, more accurate)

| Field | Value |
| --- | --- |
| Issue | #120 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [#27](0027-core-qr-decoder.md), [#90](0090-scan-photo-button.md) |

## Goal

The scanner reads codes the current decoder misses, without the owner doing anything: light-on-dark (inverted) codes, rotated or tilted codes, and Micro-QR. Live camera and photo both use it.

## Context

- The owner could not scan the QR code on a gym80 machine (a normal QR with light modules on a black sticker). The current decoder `rqrr` returned nothing for that photo. Decoding it inverted, or with `zxing-wasm` 3.1.9 as it is, returns `https://gym80.de/de/uebungsausfuehrung/3040-rudermaschine-video/` (checked in Node with the owner's photo).
- `zxing-wasm` is MIT licensed and wraps ZXing-C++. Its reader-only build is about 1.04 MiB of wasm. It reads `QRCode` and `MicroQRCode` and reports `isInverted`.
- Trunk builds with no npm step, so the library is vendored: the pinned reader build (JS glue and wasm) is committed under `crates/pumpen-web/assets/zxing/` with a short `README.md` that names the exact version, the license, the source URL and the SHA-256 of each file. Nothing is fetched at runtime from another site.
- The app must work with no network in the gym: the files are copied by Trunk, loaded lazily on the first scan, and listed in the service worker's cache.
- Files: `pumpen-web` (a new `platform/zxing.rs` adapter, the camera and photo adapters that call the decoder, `index.html` copy rule, `assets/sw.js` cache list) and `pumpen-core/src/qr.rs` only to keep the `rqrr` decoder as the fallback. Keep the decoder choice in one place.

## Contract

- A function `decode(frame) -> Option<String>` in the web adapter that tries ZXing first (formats `QRCode` and `MicroQRCode`, `tryHarder` for photos, a faster setting for live frames) and, if the library cannot load, falls back to `rqrr` with a first pass as is and a second pass with every pixel inverted.
- The existing callers keep their behaviour: the same text for the same code, none when no code is found.

## Acceptance criteria

1. **Given** the gym80 sticker, **when** scanned with the camera or the photo button, **then** the machine is identified by the link text. Check: phone
2. **Given** a normal QR, **when** scanned, **then** the same text as before. Check: phone
3. **Given** the app is installed and the phone has no network, **when** a code is scanned, **then** it is read. Check: phone
4. **Given** the ZXing files cannot be loaded, **when** a normal QR is scanned, **then** the `rqrr` fallback still reads it and the inverted second pass reads an inverted one. Check: test (the fallback in `pumpen-core`)
5. **Given** the repository, **when** CI runs, **then** `assets/zxing/README.md` names the version and the hashes match the committed files. Check: test
6. **Given** the first scan, **when** the library loads, **then** the camera view stays responsive and a short "loading" state is shown. Check: phone

## Out of scope

- A catalog entry or QR pattern for gym80 (no verified source; the text is a link per exercise page), reading other barcode formats, changing the scan screens' layout.

## Deviations

- The JS glue is the package's `dist/iife/reader/index.js` (a single classic script that defines the global `ZXingWASM`), stored as `zxing_reader.iife.js`. The ES build imports a second file and would need a module loader. The package `LICENSE` is committed next to it.
- The hash test lives in `crates/pumpen-web/src/platform/zxing.rs` and needs `sha2 =0.10.9` as a dev-dependency of `pumpen-web` (already in `Cargo.lock`, test builds only, not in the app). No crate ADR: it ships nowhere.
- `ADR 0001` gets a new row in its exceptions table for the vendored JavaScript, and `ADR 0007` a short update note.
- The `rqrr` decoder with the inverted second pass stays `pumpen_core::qr::decode_qr`. The decoder choice (ZXing first, `rqrr` when ZXing cannot load) is in `platform/zxing.rs::decode`; `camera.rs` and `image.rs` call it with `Mode::Live` and `Mode::Photo`.
- `ScanSession::start` preloads the library in the background, so it arrives while the camera opens and the camera view never waits on it. The identify screen keeps its existing "Loading" step until the camera starts. A separate "reading" hint after the camera is shown would need a change in `screens/identify.rs`, which belongs to tasks #116-#118 and was left alone.
