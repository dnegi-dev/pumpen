# 0037 – App shell: state, navigation with history, magic button on every screen, home and stubs

| Field | Value |
| --- | --- |
| Issue | #37 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md), [ADR 0001](../adr/0001-rust-core-with-leptos-ui.md) |

## Goal

The app starts, opens the database, shows the home screen with the magic button on every screen, goes back with the magic button or the system back, and every other screen has a stub that its task replaces.

## Context

- **Release:** v0.1, wave 3 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#21](./0021-ui-layout-components.md), [#32](./0032-ui-magic-button.md), [#29](./0029-web-indexeddb-adapter.md), [#30](./0030-web-platform-adapters.md), [#22](./0022-pwa-shell-and-pages-deploy.md). Start only when these are merged.
- **Files you own:** `pumpen-web/src/main.rs`, `pumpen-web/src/app.rs`, `pumpen-web/src/nav.rs`, `pumpen-web/src/state.rs`, `pumpen-web/src/screens/mod.rs`, `pumpen-web/src/screens/home.rs`, stub files of the other screens. Edit no other task's file and not `lib.rs`; add a dependency line to your crate's `Cargo.toml` only if the scaffold did not declare it, pinned exactly.
- Screens use only `pumpen-ui` components, no HTML tags in `view!` ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)). No swipe handler exists outside `pumpen-ui`.
- [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), "System back and screen edges": every change of screen adds a history entry, so the system back goes back one pumpen screen and lands where the magic button's left move would. System back acts at once; the magic button's back move is held. If the system closes the app, pumpen reopens on the running workout.
- This task creates the contract that all screen tasks use. The screen tasks run in parallel afterwards, so the registry and the stubs must be complete here.
- The first-start redirect: no live person → first-start screen. A workout without `ended_at` → the workout screen.

## Contract

- `state.rs`: `AppState` provided through Leptos context with `Database`, `Repository` getters per record type, `BrowserClock`, `BrowserIdSource`, and signals for the `active_person`, the `hold_time` (the active person's, default 2000 ms) and the `active_workout`.
- `nav.rs`: `enum Screen { Home, FirstStart, Identify(IdentifyIntent), Machine(RecordId), StartWorkout, Workout(RecordId), PlanWizard, Backup }` with `navigate(Screen)` (pushes a history entry), `back()`, a `popstate` listener, and `use_moves(Vec<MoveSpec>, on_move)`: a screen registers what each direction of the magic button does; the shell owns the single `MagicButton` and always maps Left to back unless a screen overrides Left's label.
- `screens/*.rs`: one file per screen with `pub fn View() -> impl IntoView`. In this task all except `home.rs` are stubs that show the screen name with `Heading` and register Left = back.
- `screens/home.rs`: a `List` with Start workout, Machines, Plans and Backup entries; a `ReminderBanner` placed on top (from `screens/reminder.rs`, a stub that renders nothing until the backup screens task); the update banner from `pwa::update_available()` with an action calling `apply_update()`.

## Acceptance criteria

1. **Given** a fresh install, **when** the app opens, **then** it shows the first-start stub; with a person in the database it shows Home. Check: phone
2. **Given** a workout without `ended_at` in the database, **when** the app is opened, **then** it opens that workout's screen. Check: phone
3. **Given** any screen, **when** the magic button is dragged left and held, **then** the app goes back one screen; the system back gesture goes back the same screen without the hold. Check: phone
4. **Given** Home, **when** a list entry is tapped, **then** the stub screen opens and a history entry is added. Check: phone
5. **Given** a new app version is installed, **when** the update is available, **then** the banner shows and its action reloads into the new version. Check: phone
6. **Given** `pumpen-web/src/screens` and `app.rs`, **when** they are searched for HTML tags in `view!`, **then** none found. Check: review
7. **Given** the magic button, **when** it is shown on the stubs, **then** its legend names Back for Left; other directions are absent. Check: phone

## Out of scope

- The content of any screen except Home.
- The reminder banner logic (backup screens task).
- Storage migrations beyond calling the adapter.

## Deviations

- **`IdentifyIntent`** is `Open` (open the identified machine) and `Pick` (return the machine to the caller). The spec names the type but not its variants; task #40 uses it as is.
- **`nav::replace(Screen)`** is added beside `navigate` and `back`: it swaps the current screen without a history entry, for example first start to Home. Also `nav::use_back_move()` (Left = Back, nothing else), which every stub calls.
- **Back at the first screen:** when nothing lies behind the current screen (the app opened on it, for example on the running workout), the back move goes to Home instead of leaving the app. At that depth Home itself offers no moves.
- **`AppState` repositories:** the generic `repository::<T>()` plus getters for the record types that exist in `pumpen-core` today (`people`, `gyms`, `exercises`, `machine_settings`). Machines, plans, workouts and sets have no record type on `main` yet; their tasks add a getter call with `repository::<T>()`, not a change to `state.rs`. `db` is held in a `StoredValue` (read it with `db()`), because Leptos context needs `Send + Sync`.
- **Running workout** is found in the raw `workouts` store (live record without `ended_at`, newest `updated_at`), because the `Workout` type is not on `main` yet (#35). Replace it with the typed repository when that lands.
- **Active person** at start is the first live person; the screens that switch people call `AppState::set_active_person`, which also sets `hold_time`.
- **`reminder.rs`** (task #45's file) got a stub `ReminderBanner` that renders nothing, as the spec asks, so Home compiles.
- **`pwa.rs` (task #22):** its update signal is created on first use and is then owned by the screen that read it first, so it was disposed with Home and the system back panicked. `main.rs` now creates it before the first screen. A fix inside `pwa.rs` (create it without an owner) is the clean solution, left to #22's owner.
- **`storage/mod.rs`:** its `#![allow(dead_code, unused_imports)]` (task #29) cannot be removed yet. The shell uses `Database::open`, `export_all` and `repository`, but `close`, `replace_all` (backup screens, #45), `force_next_write_failure` and an import in `database.rs` are still unused, so clippy fails without it. Remove it when #45 is merged.
- **`dead_code` allows:** `nav.rs` and `state.rs` carry a module-level `#![allow(dead_code)]` because the screen tasks use parts of the contract that the shell does not. Remove them in the last screen task.
