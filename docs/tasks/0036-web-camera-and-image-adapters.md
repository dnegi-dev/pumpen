# 0036 – Camera and image adapters: live QR scanning, photo fallback, avatar photo scaling

| Field | Value |
| --- | --- |
| Issue | #36 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) |

## Goal

A live camera view can scan QR codes, falls back to a photo when the camera does not work, and a picked or captured photo can be scaled down to a 256 px avatar.

## Context

- **Release:** v0.1, wave 3 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#18](./0018-workspace-scaffold.md), [#27](./0027-core-qr-decoder.md). Start only when these are merged.
- **Files you own:** `pumpen-ui/src/camera.rs`, `pumpen-web/src/platform/camera.rs`, `pumpen-web/src/platform/image.rs`, `.cargo/config.toml`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md): Scan opens an in-app view of the rear camera. `pumpen-web` turns frames into greyscale pixels with `rgba_to_gray` from the QR task and `decode_qr` decodes them until a code is found. If the camera does not start, permission is refused or no frames arrive, switch to a photo (`<input type="file" capture="environment">` → `createImageBitmap` → same decoder).
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md): `get_image_data` needs `--cfg=web_sys_unstable_apis`. This task adds it in `.cargo/config.toml` for the wasm target and keeps the CI jobs working.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md): an avatar photo is scaled down to a 256 px square JPEG and stored as a data URL. Center-crop to a square first.
- Installed iOS PWAs have open WebKit camera bugs ([ADR 0001](../adr/0001-rust-core-with-leptos-ui.md)). The photo fallback is part of the feature, not a nice-to-have. The live view needs `playsinline` and `muted`.
- The `<video>` element is a generic `pumpen-ui` component (`camera.rs`) so screens need no tag.

## Contract

- `VideoView(on_ready: Callback<web_sys::HtmlVideoElement>)` in `pumpen-ui` (muted, `playsinline`, fills its parent).
- `ScanSession::start(video: &HtmlVideoElement) -> Result<ScanSession, CameraError>` (rear camera, `CameraError { Denied, NoCamera, NoFrames }`), `next_code(&self) -> Option<String>` (grab a frame at about 8 frames per second, decode, return the text once found), `stop()` (always releases the stream, also on drop).
- `decode_photo(&File) -> Result<Option<String>, ImageError>` (photo fallback).
- `scale_to_square_jpeg(&File, size: u32 /* 256 */) -> Result<String, ImageError>` returning a `data:image/jpeg;base64,…` URL.

## Acceptance criteria

1. **Given** an Android phone and an iPhone in the installed app, **when** `ScanSession` runs on a machine QR code, **then** the text is returned within a few seconds in normal light. Check: phone
2. **Given** camera permission refused, **when** `ScanSession::start` runs, **then** `CameraError::Denied`, the screen can switch to the photo path. Check: phone
3. **Given** a photo of a QR code, **when** `decode_photo` runs, **then** the text is returned; a photo without a code returns `None`. Check: phone
4. **Given** `stop()` or leaving the screen, **when** it runs, **then** the camera light goes off. Check: phone
5. **Given** a 3000×4000 portrait photo, **when** `scale_to_square_jpeg` runs, **then** a 256×256 centered crop as JPEG data URL, well under 100 kB. Check: phone
6. **Given** `cargo clippy` and `trunk build --release` with the new cfg flag, **when** they run in CI, **then** they pass. Check: test (CI)

## Out of scope

- The scan screen and what to do with the text (identify screen).
- Image editing or a crop UI.
- Barcode formats other than QR.

## Deviations

- **`next_code` is `async`.** It waits between frames (about 8 per second) and loops until a code is found or `stop()` is called, so it returns a future. Callers `await` it. The contract's `next_code(&self) -> Option<String>` is kept otherwise; it returns `None` only after `stop()`. Affects the identify screen (#40).
- **`ScanSession::start` waits for the first frame.** It returns `CameraError::NoFrames` after 3 s without a frame and releases the stream. A camera that freezes after start is not detected. Not in the contract.
- **No `web_sys_unstable_apis` cfg.** A global cfg (`.cargo/config.toml`) turned several web-sys integer types into `f64` and made existing `as f64` casts in `pumpen-ui` fail clippy. `get_image_data` is instead called through `js_sys::Reflect` in `platform/image.rs`, so no cfg and no `.cargo/config.toml` is needed.
- **Media element properties go through `js_sys::Reflect`** (`muted`, `srcObject`, `readyState`). Their web-sys methods need the `HtmlMediaElement` feature, which `pumpen-web/Cargo.toml` does not enable. That file is not this task's, so the feature is not added here. A later task may add it and switch to the methods.
- **Where the contract types live.** `CameraError` is in `platform/camera.rs`. `ImageError` (`Unreadable`, `Browser`) and `decode_photo` / `scale_to_square_jpeg` are in `platform/image.rs`. The image module also exports `pub(crate)` canvas helpers for the camera module.
- **Sizes chosen:** live frames are scaled so the longer side is at most 800 px before decoding. A photo for `decode_photo` is scaled to at most 1600 px on its longer side. `scale_to_square_jpeg` fills transparent areas with white, because JPEG has no alpha.
- **Clippy on `main` fails in files this task does not own.** `carousel.rs`, `input.rs` and `magic_button.rs` (`unnecessary_cast`, `useless_conversion`) fail `cargo clippy -D warnings` with Rust 1.100.1. This PR leaves them unchanged. The owners of those tasks need to fix them before the `clippy` CI job goes green.
