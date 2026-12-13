# 0091 – First start: enter the gym's address to set its position

| Field | Value |
| --- | --- |
| Issue | #91 |
| Related | [#39](0039-screen-first-start-wizard.md), [#25](0025-core-people-gyms-exercises.md), [ADR 0011](../adr/0011-web-platform-crates.md) |

## Goal

At the gym step of the first start the user can type an address (or a place name) and the app finds the position from it. The position is what picks the right gym later, so it works also when the phone's own location is denied or the user is not at the gym yet.

## Context

- **Release:** wave 8 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Files you own:** a new `pumpen-core/src/geocode.rs` (add `pub mod geocode;` to `lib.rs`, the one allowed edit), a new `pumpen-web/src/platform/geocode.rs` (one line in `platform/mod.rs`), and `pumpen-web/src/screens/first_start.rs`.
- Today the gym step saves the gym with the position from the phone (`platform/geo.rs`); a refused fix saves it without a position.
- **A browser cannot turn an address into a position by itself.** This task uses the public OpenStreetMap search service Nominatim (`https://nominatim.openstreetmap.org/search?format=jsonv2&limit=1&q=…`). Its usage policy allows at most one request per second and asks for a clear identification; a request from a browser sends the page's origin, which identifies the app. ⚠️ Unverified: re-read the current policy before building, and the service's CORS headers by a real request from the page.
- **Privacy:** the typed text goes to a third party. So nothing is sent while typing; only a tap on "Find position" sends one request, and the screen says so next to the button ("Sends this address to OpenStreetMap."). The text of the privacy notice (task [#94](0094-privacy-notice-and-imprint.md)) names this service.

## Contract

- `pumpen_core::geocode::parse_search_response(json: &str) -> Result<Option<GeoPoint>, GeocodeError>`: reads the first hit's `lat` and `lon` (strings in the response), rejects out-of-range values, returns `None` for an empty list. Pure and tested natively with real response samples, empty, malformed and out-of-range input.
- `platform::geocode::find_position(address: &str) -> Result<Option<GeoPoint>, GeocodeError>`: one `fetch`, a 10 s timeout, no retry; errors for offline, timeout and HTTP failure.
- The gym step shows an address field, a button "Find position" and the result as text ("Position found" or "Nothing found, try a more exact address"). The existing "use my location" behaviour stays; a found position from the address wins over the phone fix if both exist.
- The address text is kept on the `Gym` only if the core `Gym` already has a field for it; otherwise it is not stored.

## Acceptance criteria

1. **Given** an address, **when** "Find position" is tapped with a connection, **then** the position is found and saved with the gym. Check: phone
2. **Given** a response sample, **when** parsed, **then** the right position is returned; an empty list gives `None`; a bad or out-of-range value gives an error. Check: test
3. **Given** no connection, a timeout or no hit, **when** the button is tapped, **then** a clear message is shown, nothing is lost, and the gym can still be saved without a position. Check: phone
4. **Given** the user types, **when** no button is tapped, **then** no request is sent. Check: phone (network panel) and review
5. **Given** Start workout, **when** the saved position is near the gym, **then** the gym is chosen by position as before. Check: phone
6. **Given** two taps within one second, **when** they happen, **then** only one request is sent. Check: test or review

## Out of scope

- Address search for gyms added later (there is no gym edit screen in v0.1), map display, autocomplete, and any other geocoding service.

## Deviations

- Verified before building: Nominatim's usage policy (absolute maximum of one request per second, a valid HTTP Referer or User-Agent identifying the app, no client-side autocomplete) and its CORS header (`access-control-allow-origin: *` on a real GET with an `Origin` header). The button-only design keeps to both.
- `pumpen-core` also exports `may_request` and `MIN_REQUEST_GAP_MS`, a pure one-per-second check that the screen uses and the tests cover (criterion 6).
- `crates/pumpen-web/Cargo.toml` gains the `web-sys` features `AbortController`, `AbortSignal`, `RequestInit` and `Response` for the timeout and the `fetch`. No new crate.
- The address is not stored: the core `Gym` has no field for it. Editing the address text clears an earlier result, so a stale position is never saved.
