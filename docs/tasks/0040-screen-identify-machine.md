# 0040 – Identify screen: scan or type a machine, then open, copy, fill or link it

| Field | Value |
| --- | --- |
| Issue | #40 |
| Related | [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md), [overview §6.2](../architecture/overview.md#62-machine-identification) |

## Goal

Scanning a machine's QR code or typing its number leads straight to its exercise, pre-fills a new machine when the code is known elsewhere or in the catalog, and otherwise links the code once.

## Context

- **Release:** v0.1, wave 4 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#34](./0034-core-machines-and-identification.md), [#31](./0031-ui-input-components-and-wizard.md), [#36](./0036-web-camera-and-image-adapters.md), [#37](./0037-web-app-shell-and-navigation.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/screens/identify.rs`. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- [ADR 0007](../adr/0007-identify-machines-offline-with-qr-number-and-catalog.md) and [overview §6.2](../architecture/overview.md#62-machine-identification). The lookup is the core's `identify`. This screen shows the camera, the number field and the outcome.
- Scan opens the live camera (`ScanSession`); if it fails or permission is refused, the photo path starts. Typing the machine number is always offered next to the scan.
- The screen is entered with an intent: from Home or a workout (open the machine), or from the plan wizard (pick a machine and return it). `IdentifyIntent` is defined in `nav.rs` by the shell task; use it, do not change it.
- The raw QR text is shown on the next screen and can be copied (catalog growth).
- Replace the stub `pumpen-web/src/screens/identify.rs`; do not edit other screens.

## Outcomes

- `Known` → the machine's screen (or returns the machine to the plan wizard).
- `CopyFromOtherGym` or `FromCatalog` → a confirm step showing the pre-filled name, exercise and weights; confirming saves the machine and links the code.
- `LinkOnce` → a pick step: choose an existing machine of this gym (then `link_identifier`) or create a new one from the name plate (maker from the catalog list or typed, model typed or picked from `search_models`, exercise picked or created).

## Acceptance criteria

1. **Given** a machine already linked in the active gym, **when** its QR code is scanned, **then** its screen opens within a few seconds. Check: phone
2. **Given** an unknown QR code, **when** scanned and a machine is created from the name plate, **then** scanning the same code again opens that machine. Check: phone
3. **Given** the same QR text known from another gym, **when** scanned in the active gym, **then** a pre-filled machine is offered and saved on confirm. Check: phone
4. **Given** a typed machine number that is already linked, **when** submitted, **then** the machine opens; another number links once. Check: phone
5. **Given** camera permission refused, **when** Scan is tapped, **then** the photo path opens instead of an error. Check: phone
6. **Given** airplane mode, **when** any of the above runs, **then** it works the same. Check: phone
7. **Given** `identify.rs`, **when** it is searched for HTML tags in `view!`, **then** none found. Check: review

## Out of scope

- Editing weights and setting fields of the machine (machine screen task).
- Opening or fetching a QR link (never).
- Importing a catalog.

## Deviations

- **Active gym.** The shell has no active-gym state yet (the start-workout screen, #42, owns the position and picking flow). The screen uses the gym of the running workout; with no workout it uses the only gym, or asks which gym with a list (`order_for_picking`). It does not take a position fix. When #42 stores an active gym, this lookup should read it.
- **Pick intent.** `nav.rs` has no way to return a value. For `IdentifyIntent::Pick` the screen stores the machine id and goes back; the plan wizard (#44) reads it once with `screens::identify::take_picked_machine()`. If a machine has several exercises, the wizard asks (as its spec says).
- **Intent source.** `app.rs` calls `identify::View()` without the intent, so the screen reads it from `Nav::screen()`.
- **Open intent replaces the screen.** A known machine opens with `replace`, so Back from the machine goes to where Identify was opened, not to the camera.
- **Catalog pre-fill.** The built-in catalog has no models yet, so this path is covered by core tests only. The screen creates the catalog model's exercise when the machine has none.
- **No change to other files.** No missing `pumpen-ui` component was found. The raw QR text is shown on the confirm and link steps; the copy button belongs to the machine screen (#41).
