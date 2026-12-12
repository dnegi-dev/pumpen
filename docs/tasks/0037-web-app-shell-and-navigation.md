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

none
