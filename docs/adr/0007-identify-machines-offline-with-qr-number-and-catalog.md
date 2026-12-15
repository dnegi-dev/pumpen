# 0007 – Identify machines offline: QR decoded in Rust, machine number per gym, small built-in catalog

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | R4, R5 and R7 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | 1 and 4 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — (refines the machine matching of [ADR 0006](0006-send-workouts-and-profiles-between-phones.md): a QR text is matched within its gym, like a machine number) |

## Context

pumpen finds a machine by scanning its QR code or by typing its number ([overview, section 6.2](../architecture/overview.md#62-machine-identification)). It also uses the machine's data to make creating plans easy (quality goal 4).

What is on the owner's machines: a manufacturer QR code that opens the maker's website, a machine number, and a name plate with maker and model. The makers are Technogym and gym80, in gyms of one chain.

What the platform offers, checked on 2026-12-11:

- **`BarcodeDetector`:** Safari supports it only behind a preference flag, and iOS follows Safari, so it is not usable on iPhones. Chrome for Android supports it from version 83. `web-sys` has no binding for it.
- **Live camera (`getUserMedia`) in an installed iPhone web app** has two open WebKit bugs:
  - The picture freezes (bug 275527, status NEW). It was last reproduced on iOS 18.1.1.
  - On iOS 26, the camera permission only lasts until the app is closed (bug 327237, NEW).
- **Photo via `<input type="file" accept="image/*" capture="environment">`:** iOS Safari 10+ and Chrome for Android 25+. On iOS, the attribute doesn't force the camera: a chooser appears first.
- **Pixels into Rust:**
  - `createImageBitmap` is available from Safari 15.
  - `web-sys` 0.3.107 marks `CanvasRenderingContext2d::get_image_data` as unstable, so a typed call needs `--cfg=web_sys_unstable_apis`. That flag was tried and dropped (task #36): `pumpen-web` calls `get_image_data` through `js_sys::Reflect` and sets no cfg flag.
- **`rqrr` 0.11.0** (2026-09-02, (MIT OR Apache-2.0) AND ISC) is a pure-Rust QR decoder. With default features off it has no `image` dependency and reads a greyscale buffer. A test build on 2026-12-11:
  - decoded a generated QR code natively;
  - built for `wasm32-unknown-unknown`;
  - came to 242 KB of wasm on its own (103 KB gzipped, `opt-level = "z"`, LTO).
- **Other Rust decoders:**
  - `quircs`: last release 2025-10-20, so none in the last 12 months.
  - `bardecoder`: last release 2023, and it needs `image`.
  - `rxing`: pulls in `image`, `rayon` and `chrono` by default.
  - `zedbar`: LGPL-3.0.
- **What maker QR codes contain:**
  - Life Fitness publishes Cybex's QR links: an instruction-video URL with a numeric ID (`…/virtualCoach/video.aspx?s=6`). That ID names the model, not the single machine, and the link now redirects to a general brand page.
  - Precor's codes open short instruction videos.
  - No published format was found for Technogym or gym80.

## Decision drivers

1. **Fast at the machine** (quality goal 1): scan or type, then go straight to the exercise.
2. **Works on iPhones**, in the installed app too.
3. **Offline only** (the owner's choice): pumpen never fetches anything from a QR link.
4. **Little setup** (quality goal 4): a known machine fills in maker, model, type of exercise and weight list.
5. **Rust only, small, and maintained:** a crate with a release in the last 12 months ([ADR 0001](0001-rust-core-with-leptos-ui.md), [ADR 0002](0002-pin-dependencies-and-cache-in-ci.md)).

## Options considered

### Option A – Live camera with photo fallback, decoded in Rust with `rqrr`

- Good: fast when the camera works. A photo still works when the live camera freezes or permission is refused.
- Good: the same Rust decoder on iPhone and Android, testable without a browser.
- Bad: two capture paths to build. About 100 KB more download.

### Option B – Photo only

- Good: one simple path with no live-camera bugs.
- Bad: two or three extra taps on every scan.

### Option C – Live camera only

- Good: one path, and the fastest.
- Bad: if the camera freezes on an iPhone, only typing the number is left.

### Option D – `BarcodeDetector`, or a JavaScript QR library

- Bad: `BarcodeDetector` doesn't work on iPhones. A JavaScript library breaks "Rust only".

For the machine data, reading the maker's page was ruled out by the offline-only choice. A full catalog of both makers before v1 was ruled out as too much research and upkeep.

## Decision

We use **Option A**, with a small built-in catalog.

### Scanning

1. **Scan** opens an in-app view of the rear camera. pumpen-web turns frames into greyscale pixels, and `pumpen-core` decodes them with `rqrr` until a code is found.
2. If the camera doesn't start, permission is refused or no frames arrive, pumpen switches to a **photo**: the file input with `capture="environment"`, then `createImageBitmap`, then the same decoder.
3. **Typing the machine number** is always offered next to the scan.

`rqrr` is added to `pumpen-core` as `rqrr = { version = "=0.11.0", default-features = false }`. This ADR is its crate ADR. `pumpen-web` calls `get_image_data` through `js_sys::Reflect`; no cfg flag is set (the first plan, `web_sys_unstable_apis`, was dropped in task #36 because the global cfg changed other web-sys types).

Update, task [#120](../tasks/0120-scanner-zxing-wasm.md): the web adapter reads codes with the vendored `zxing-wasm` first, because `rqrr` could not read a light-on-dark gym80 sticker. `rqrr` stays in `pumpen-core` as the fallback when the ZXing files cannot load, with a second pass on inverted pixels.

### Identification

- A machine belongs to one gym ([ADR 0006](0006-send-workouts-and-profiles-between-phones.md)). It has one or more **identifiers**:
  - a **QR text**, stored exactly as decoded, without surrounding spaces;
  - a **machine number**, compared without surrounding spaces and ignoring case.
- Both are matched **within the active gym**, because a maker's code can name the model rather than the single machine.
- When something is scanned or typed, pumpen looks it up in this order:
  1. A machine in the active gym with this identifier opens its exercise.
  2. If the QR text belongs to a machine in another gym, a new machine is created from that one: maker, model, exercise and weight list.
  3. If the text matches the catalog, a new machine is created and filled in.
  4. Otherwise the user **links it once**: they pick an existing machine or create one.
- pumpen never opens or fetches a QR link.

### Catalog

- `pumpen-core` contains a small offline catalog as Rust tables:
  - makers, starting with Technogym and gym80;
  - models with name, type of exercise and default weight list (the first source of defaults in [ADR 0005](0005-weights-as-integer-grams.md));
  - QR patterns, once a maker's format is known.
- It grows by PR. To help with that, the machine screen shows the raw QR text, and it can be copied.

### Name plate

When a machine is created, the user picks the maker and types the model or picks it from the catalog. The machine's name defaults to "Maker Model". A catalog model fills in the type of exercise and the weight list.

### Active gym

When a workout starts, pumpen chooses the gym:

1. **By location**, if allowed: one position fix, and a saved gym close by is chosen.
2. Otherwise, or if none is near, the user **picks the gym before the workout**. The last used gym is listed first.

A gym's position is saved when the user confirms that gym while a position is available. The position never leaves the phone. The distance limit is set in the task spec.

### Placement

These are pure functions in `pumpen-core`: decoding, identifier normalization, the lookup order, the catalog, and choosing the gym from a position. Camera, photo input, canvas and location are in `pumpen-web` ([ADR 0001](0001-rust-core-with-leptos-ui.md)).

## Consequences

- Positive: scanning works on iPhone and Android, offline and in Rust only.
- Positive: a catalog machine sets itself up. A code already known from another gym of the chain fills in the new machine.
- Negative: on iPhones the live camera may freeze or ask for permission at every start. The photo fallback costs two or three taps.
- Negative: about 100 KB more to download. This is measured for `rqrr` alone, so the real cost in the app may differ.
- Negative: until a maker's QR format is in the catalog, each machine is linked by hand once.
- Negative: `get_image_data` is an unstable `web-sys` API, called through `js_sys::Reflect` without a cfg flag, so a `web-sys` update can change the method and the call breaks at run time, not at build time.
- Negative: the location permission may be asked on every start in the installed iPhone app; this was not checked. Picking the gym stays one tap.
- Follow-up:
  - The owner records real QR texts from Technogym and gym80 machines, and they go into the catalog.
  - Tasks: decoder and lookup in `pumpen-core`; scan screen with camera and photo; catalog; choosing the gym by location or by picking.

## Enforcement

- **Automated:**
  - `cargo test` decodes generated QR images and real photo fixtures once there are some.
  - Tests cover each step of the lookup order, matching within the gym, and that each catalog pattern matches its example text.
  - The `trunk build` CI check proves that `rqrr` builds for wasm32.
- **Review:** no code fetches or opens a QR link, `pumpen-core` doesn't depend on the `image` crate, and `rqrr` stays pinned exactly.
- **Phone check:** the owner scans a Technogym code and a gym80 code in the installed app on an iPhone and on Android ([Definition of Done](../definition-of-done.md), section 5).

## Sources

- <https://github.com/mdn/browser-compat-data/blob/main/api/BarcodeDetector.json> (accessed 2026-12-11): Safari 17 only with the "Shape Detection API" preference; `safari_ios` mirrors Safari; Chrome for Android 83
- <https://bugs.webkit.org/show_bug.cgi?id=275527> (accessed 2026-12-11): status NEW, modified 2025-05-22; "reproduce the same issue on iOS 18.1.1"
- <https://bugs.webkit.org/show_bug.cgi?id=327237> (accessed 2026-12-11): status NEW, reported 2026-10-12; in a Home Screen web app the permission "only lasts for the current launch"
- <https://github.com/mdn/browser-compat-data/blob/main/html/elements/input.json> (accessed 2026-12-11): `capture` in Safari on iOS 10, Chrome for Android 25
- <https://github.com/Fyrd/caniuse/blob/main/features-json/html-media-capture.json> (accessed 2026-12-11, via the collector): iOS note "Does not support the capture attribute used to force capture straight from the device's camera"
- <https://github.com/mdn/browser-compat-data/blob/main/api/_globals/createImageBitmap.json> (accessed 2026-12-11): Safari 15
- <https://docs.rs/web-sys/0.3.107/web_sys/struct.CanvasRenderingContext2d.html> (accessed 2026-12-11): `get_image_data` "is unstable and requires --cfg=web_sys_unstable_apis"
- <https://crates.io/crates/rqrr> (accessed 2026-12-11): 0.11.0, released 2026-09-02, (MIT OR Apache-2.0) AND ISC; `quircs`, `bardecoder`, `rxing` and `zedbar` from their crates.io pages, same day
- <https://go.lifefitness.com/qr-codes> (accessed 2026-12-11): "Cybex created this series of QR codes to link to product instructional videos"; example link `virtualCoach/video.aspx?s=6`, which redirects to the Cybex brand page
- <https://www.fittechglobal.com/fit-tech-features/Advertisement-promotion-Precor-Promotion/28813> (accessed 2026-12-11, via the collector): Precor "QR codes that enable members to view short instruction videos"
