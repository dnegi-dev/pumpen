# 0137 – Bug: the scan engine must not hang or fail silently

| Field | Value |
| --- | --- |
| Issue | #137 |
| Related | [#120](0120-scanner-zxing-wasm.md), [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) |

## Goal

Scanning a QR code works on the owner's phone again, and when the ZXing engine cannot start the basic `rqrr` reader takes over within seconds. The owner can see which engine is running.

## Context

- The owner reports that the QR scanner stopped working on the phone after the ZXing change (#120). Whether it is the live camera, the photo button or both is not known yet.
- Not reproducible here: in headless Chromium at 390 px, built from `main` (including #136), both the photo button and the live camera (a fake camera showing the gym80 sticker) read `https://gym80.de/de/uebungsausfuehrung/3040-rudermaschine-video/` and show "This code is new here." The phone is an iPhone or Android with a different browser engine; a WebKit run was not possible here.
- A likely cause on a phone is a ZXing load that neither succeeds nor fails: `platform/zxing.rs` awaits the library promise without a limit, so `decode` never returns and the `rqrr` fallback is never reached. This is a hypothesis, not a finding.
- Files: `pumpen-web/src/platform/zxing.rs`, and one caption in `pumpen-web/src/screens/identify.rs` (the scan and photo steps). Nothing else.

## Contract

- Loading the library (script and wasm preparation) gets a time limit of 5 seconds. On a timeout or an error the load counts as failed for the rest of the page's life, and `decode` uses the `rqrr` reader (as is, then inverted) from then on.
- A single `readBarcodes` call gets a limit of 3 seconds for a live frame and 10 seconds for a photo. When it runs out, that frame falls back to `rqrr`.
- A small caption in the scan and photo steps names the engine in use: "Reader: ZXing" or "Reader: basic (ZXing could not start)". It is a plain `Text` caption; no new `pumpen-ui` component.
- Errors are written to the console with a short reason (timeout, script error, wasm error), so a remote debugging session can read them.

## Acceptance criteria

1. **Given** a ZXing load that never completes, **when** a code is scanned, **then** after at most 5 seconds the `rqrr` reader reads a normal code and the caption says "basic". Check: phone
2. **Given** the ZXing files are missing (blocked), **when** a normal code is scanned, **then** it is read by `rqrr` and the caption says "basic". Check: phone
3. **Given** working files, **when** the gym80 sticker is scanned live or by photo, **then** it is read and the caption says "ZXing". Check: phone
4. **Given** the engine choice, **when** the timeout helper gets a promise that never settles, **then** it returns the failure value after the limit. Check: test (the timeout logic as a function that takes a duration, in a native-testable form)
5. **Given** the caption, **when** the owner reports a scan problem, **then** the caption text tells which reader ran. Check: phone

## Out of scope

- Changing the decoder library, the camera code, the vendored files, Micro-QR.

## Deviations

- The `console` feature of `web-sys` is enabled (an existing pinned crate, no new dependency) to write the failure reasons to the console.
- A failed or timed-out `readBarcodes` call on one frame falls back to `rqrr` for that frame only; the caption stays on "ZXing" because the engine itself loaded.
- The `rqrr` fallback does not read the inverted gym80 sticker (light on dark) in the browser tests here; only the ZXing engine does. That is the expected limit of the basic reader.
