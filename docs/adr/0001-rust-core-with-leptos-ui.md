# 0001 – Build pumpen in Rust: a pure domain crate and a Leptos UI, compiled to WebAssembly

| Field | Value |
| --- | --- |
| Status | Accepted |
| Date | 2026-12-11 |
| Deciders | dnegi-dev |
| Resolves | R1 from the [overview](../architecture/overview.md#7-risks-and-open-decisions) |
| Quality goals | 1, 2, 3 from [overview section 4](../architecture/overview.md#4-quality-goals) |
| Supersedes | — |

## Context

pumpen is a PWA that is installed on iOS and Android phones and served as static files from GitHub Pages. It has no backend, and all data stays in the browser ([overview, section 5](../architecture/overview.md#5-constraints)). No code exists yet, and every later decision depends on the language and UI framework.

- Most of the code will be written by AI agents and reviewed by the owner.
- The owner can read Rust, Go, Dart/Flutter and Python, but not TypeScript.
- The owner's top priority is a clean split between the UI and the workout logic. The code must be easy to extend while keeping the core fast: navigation, the interface, and workout tracking.
- Other options came up and were not shortlisted: Flutter Web, TypeScript with React, and TypeScript with Svelte/Solid as the only language.

## Decision drivers

1. **Clean separation** of the domain logic (workouts, plans, PRs) from the UI and the browser
2. **Fast core**: quick start and instant response when navigating and logging a set (quality goals 1–3)
3. **Owner can review all code**: one language the owner already reads
4. **Rust only**: no JavaScript libraries (owner's decision)
5. **Fits the constraints**: static files on GitHub Pages, runs in iOS Safari and Android Chrome, works offline
6. **Suits AI agents**: documented, actively maintained tools with stable APIs

## Options considered

### Option A – Rust domain crate + Leptos UI

- Good: one language and toolchain (Cargo, Trunk), and the owner can review everything.
- Good: the separation is enforced by the crate graph. The domain crate does not depend on Leptos or browser crates, so it cannot import them.
- Good: the Leptos book has an official guide for client-side builds with Trunk and deployment to GitHub Pages.
- Good: very active project. Stable 0.8.23 was released 2026-10-31, and 0.9.0-rc2 on 2026-12-04.
- Bad: pre-1.0. The 0.9 release brings semver-breaking changes.
- Bad: no built-in swipe-gesture API (only raw touch and pointer events), and no official PWA guide.
- Bad: AI agents have seen fewer examples than for JS frameworks, and Leptos APIs changed between versions.

### Option B – Rust domain crate + Dioxus UI

- Good: same language benefits as A, and also targets desktop and mobile.
- Bad: the GitHub Pages publishing guide was only found for Dioxus 0.5. Current stable is 0.7.10, and 0.8 is in alpha (0.8.0-alpha.4, 2026-11-27).
- Bad: conflicting reports on bundle size (the project claims under 50 kB; a user reported 287 kB in 2023).

### Option C – Rust domain crate + TypeScript UI (Svelte or Solid) via wasm-bindgen

- Good: mature JS libraries for swipe, charts and QR, and AI agents write TypeScript very fluently.
- Bad: the owner would review TypeScript, a language they don't read.
- Bad: it breaks the owner's "Rust only" rule, because the UI layer itself is JavaScript.
- Bad: two languages and a hand-maintained type boundary between them. 1Password names this boundary, together with binary size, as a pain point of its React + Rust/WASM split. The common serialization crate `serde-wasm-bindgen` has had no release since 2024-02-27.

### Option D – Whole UI in Rust on a canvas (egui/eframe)

- Good: the official template ships GitHub Pages deployment and an offline service worker.
- Bad: it draws on a canvas, so it doesn't look or feel like a native web page. There is an open issue that on iOS Safari a text field doesn't always open the on-screen keyboard.

## Decision

We build pumpen as a Rust Cargo workspace with two crates, using **Leptos 0.8 (stable)** for the UI and **Trunk** to produce static files for GitHub Pages:

```text
crates/
  pumpen-core/  domain model, use cases and ports (traits); pure Rust
  pumpen-web/   Leptos UI and browser adapters (storage, camera, file export)
                that implement the core's ports; Trunk entry point
```

- `pumpen-web` depends on `pumpen-core`, never the other way round.
- `pumpen-core` depends on no crate that touches the browser or the UI: no `leptos`, `web-sys`, `js-sys`, `wasm-bindgen` or `gloo-*`. It builds and is tested natively with `cargo test`, without a browser.
- **Rust only:** all source code is Rust. No JavaScript or npm libraries, and no non-Rust source file except the exceptions below.

### Exceptions to "Rust only"

The owner accepted these on 2026-12-11. They exist because the web platform requires them, not for convenience. Any other non-Rust source file needs a new ADR.

| File | Why it can't be Rust | Limits |
| --- | --- | --- |
| `index.html` | Browsers start a web app from an HTML page. Trunk uses it as its build entry point. | Markup and Trunk directives only. No hand-written `<script>`. |
| Web app manifest (`manifest.webmanifest`) | Browsers read install data (name, icons, start URL, display mode) from a JSON manifest. | Static JSON, no logic |
| Service worker (`sw.js`) | Browsers only run a service worker from a JavaScript file. It caches the app so pumpen starts offline. | Hand-written, no imports and no npm dependencies. Caching and update logic only, never domain logic. Registered from Rust via `web-sys`. |
| JS glue generated by `wasm-bindgen`/Trunk | Browsers need JavaScript to load and start a WebAssembly module. | Generated at build time and never edited by hand |
| Vendored `zxing-wasm` reader (`crates/pumpen-web/assets/zxing/`, [task 0120](../tasks/0120-scanner-zxing-wasm.md)) | The QR decoder `rqrr` misses light-on-dark and tilted codes. ZXing-C++ reads them, and its WebAssembly build comes with a JavaScript loader. | One pinned release (3.1.9, MIT), committed unchanged with its SHA-256 in a README and checked by a test. Loaded lazily by the Rust adapter, cached by the service worker, never fetched from another site. Never edited by hand. |

Leptos wins over Dioxus (B) because its GitHub Pages path is documented for the current version. It wins over TypeScript (C) because of the owner's "Rust only" rule and review ability, and over egui (D) because of the native web feel on iOS.

## Consequences

- Positive: one language, and the domain logic is testable without a browser.
- Positive: the UI or the storage technology can be replaced without touching `pumpen-core`.
- Negative: swipe gestures, charts and QR decoding must be built in Rust or come from Rust crates. For QR, `rqrr` 0.11.0 is a candidate, but its WASM size and its accuracy on camera images are unverified.
- Negative: a migration to Leptos 0.9 is planned. It is cheaper while the codebase is small.
- Negative: AI agents need the pinned Leptos version and its docs in their instructions, because they may mix up APIs from other versions.
- Follow-up:
  - ADR on browser storage and eviction (R2). IndexedDB crates in Rust: `indexed_db_futures` 0.6.4, `idb` 0.6.5.
  - ADR on QR scanning (R4, R5). Two inputs: the `BarcodeDetector` Web API is disabled by default in iOS Safari, and camera access in installed iOS PWAs has open WebKit bugs.
  - ADR on the PWA shell: service worker, manifest and updates.
  - `AGENTS.md`: pin the Leptos version and state the crate rules.
  - Task: migrate to Leptos 0.9 once it is released as stable.

## Enforcement

- **Compiler:** `pumpen-core` cannot use UI or browser code as long as its `Cargo.toml` doesn't list those crates.
- **Review:** a [Definition of Done](../definition-of-done.md) item checks the following:
  - No new dependency in `crates/pumpen-core/Cargo.toml` touches the browser or the UI.
  - No JavaScript file or npm dependency was added beyond the [exceptions](#exceptions-to-rust-only), and the service worker still has no imports and no domain logic.
  - The Leptos version stays pinned.
- No automated architecture test, by the owner's choice: convention, rules and this ADR are enough for now.

## Sources

- <https://book.leptos.dev/deployment/csr.html> (accessed 2026-12-11): Trunk build to `dist/`, deployment to GitHub Pages with an Actions workflow
- <https://crates.io/crates/leptos> (accessed 2026-12-11): stable 0.8.23 (2026-10-31), pre-release 0.9.0-rc2 (2026-12-04)
- <https://github.com/leptos-rs/leptos/releases> (accessed 2026-12-11): 0.9.0 notes mention "a wide variety of semver-breaking changes"
- <https://docs.rs/leptos/latest/leptos/tachys/html/event/index.html> (accessed 2026-12-11): touch and pointer events, no gesture API
- <https://crates.io/crates/dioxus> (accessed 2026-12-11): stable 0.7.10, pre-release 0.8.0-alpha.4 (2026-11-27)
- <https://github.com/lynaghk/eui> (accessed 2026-12-11): 2023 user log, Dioxus "can't get lower than 287 kB WASM"; Leptos hello world 45 kB
- <https://dioxuslabs.com/learn/0.5/cookbook/publishing> (accessed 2026-12-11): GitHub Pages guide for Dioxus 0.5
- <https://github.com/emilk/eframe_template> (accessed 2026-12-11): egui template with GitHub Pages and `sw.js`
- <https://github.com/emilk/egui/issues/4500> (accessed 2026-12-11): iOS Safari on-screen keyboard issue
- <https://syntax.fm/show/776/how-1password-uses-wasm-and-rust-for-local-first-dev-with-andrew-burkhart/transcript> (accessed 2026-12-11): 1Password's React + Rust/WASM split and its pain points
- <https://crates.io/crates/serde-wasm-bindgen> (accessed 2026-12-11): last release 0.6.5 (2024-02-27)
- <https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html> (accessed 2026-12-11): `--target web` output loads directly in a page
- <https://caniuse.com/wasm> (accessed 2026-12-11): WebAssembly supported in iOS Safari since 11
- <https://caniuse.com/mdn-api_barcodedetector> (accessed 2026-12-11): `BarcodeDetector` disabled by default in iOS Safari 17–27.2
- <https://bugs.webkit.org/show_bug.cgi?id=275527> (accessed 2026-12-11): camera freezes in installed iOS PWAs, status NEW
- <https://crates.io/crates/rqrr>, <https://crates.io/crates/indexed_db_futures>, <https://crates.io/crates/idb> (accessed 2026-12-11): latest versions as cited above
