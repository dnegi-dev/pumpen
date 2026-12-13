# 0081 – Fix: phones keep showing an old version because the service worker never changes

| Field | Value |
| --- | --- |
| Issue | #81 |
| Related | [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md), [ADR 0011](../adr/0011-web-platform-crates.md), task [#22](./0022-pwa-shell-and-pages-deploy.md) |

## Goal

After a deploy, a phone that has already opened the app gets the new version: it shows the "A new version is ready" banner, and one tap updates. The owner can see which build is running.

## Context

- **Bug found by the owner on the phone:** after tasks #39 to #45 were merged and deployed, the phone still showed only the Home list and placeholder screens. The live site serves the new build: the deployed wasm at `https://dnegi-dev.github.io/pumpen/` contains the strings of the workout, identify and backup screens. The phone runs the old build from its cache.
- **Cause:** `sw.js` is byte-identical in every deploy and names its cache `pumpen-v1`. A browser installs a new service worker only when the bytes of `sw.js` change, so no new worker is ever installed and the cache-first fetch handler keeps serving the first cached shell. The update banner of #22 never appears because it waits for a new worker. The comment in `sw.js` ("Bump CACHE to force a fresh cache") relies on a manual step that nothing does.
- **Release:** v0.1, fix. Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Files you own:** `.github/workflows/pages.yml`, `crates/pumpen-web/sw.js`, `crates/pumpen-web/src/pwa.rs` (only `register_service_worker`), `crates/pumpen-web/src/screens/home.rs` (one caption line) and `crates/pumpen-web/Trunk.toml` or `index.html` only if the build id needs them. [#72](./0072-cleanup-after-v0.1-screens.md) also edits `pwa.rs` (`update_available`): merge this task first, and rebase #72 on it.
- GitHub Pages serves `sw.js` with `Cache-Control: max-age=600`, so the browser's HTTP cache can delay the check by ten minutes unless the registration says `updateViaCache: "none"`.

## Contract

- **Stamp per deploy:** the Pages workflow replaces the cache name in `dist/sw.js` with one derived from the commit (`pumpen-<short sha>`) after `trunk build`, so every deploy has a different `sw.js`. A local `trunk build` keeps the plain `pumpen-dev` name.
- **Register without HTTP cache:** `register_service_worker` passes `updateViaCache: "none"`.
- **Check on start:** the page calls `registration.update()` when it starts and when it becomes visible again, so a phone that stays open in the background still looks for a new version.
- **Build id:** the build gets the id through an environment variable at compile time (`PUMPEN_BUILD`, set by the Pages workflow to the short commit; `dev` otherwise). Home shows it in one caption line at the bottom, so the owner can tell which build a phone runs.
- The old cache is deleted when the new worker activates (this already works through the cache name check).

## Acceptance criteria

1. **Given** two deploys from different commits, **when** their `sw.js` files are compared, **then** they differ in the cache name. Check: test (a CI step compares the stamped value with the commit) and review
2. **Given** a phone with the old version installed, **when** the new version is deployed and the app is opened, **then** the banner "A new version is ready." appears within a minute, and **when** "Update" is tapped, **then** the app reloads into the new build. Check: phone
3. **Given** the app has been open in the background, **when** it is brought to the foreground after a deploy, **then** it checks for a new version. Check: phone
4. **Given** Home, **when** it is shown, **then** one caption line shows the build id (`dev` for local builds). Check: phone
5. **Given** the app offline after an update, **when** it is opened, **then** it still starts from the new cache. Check: phone
6. **Given** `cargo clippy` and `trunk build --release`, **when** they run, **then** they pass with 0 warnings. Check: test (CI)

## Out of scope

- A first-visit update for phones that run the version before this fix: they still hold the old worker and need the cache cleared once (iOS: Settings, Safari, Advanced, Website Data, remove `dnegi-dev.github.io`, or remove the home screen icon and add it again).
- Background sync and push.

## Deviations

- `register_service_worker` calls `register` through `js_sys::Reflect` to pass `updateViaCache: "none"`, because the typed `RegistrationOptions` needs extra web-sys features and `Cargo.toml` stays unchanged.
- The stamp step replaces only the line `const CACHE = "pumpen-dev";` and fails the workflow if the stamped line is missing afterwards.
- The Pages workflow sets `PUMPEN_BUILD` through `$GITHUB_ENV` in its own step, so the `trunk build` and stamp steps share it. Cargo tracks `option_env!`, so a new value rebuilds `pumpen-web` (checked locally).
- Home shows the id as the caption `Build` followed by the id.
