# 0241 – No panic after "Finish" in the first-start wizard

| Field | Value |
| --- | --- |
| Issue | #241 |
| Related | the single-gym step of the wizard, `crates/pumpen-web/src/screens/first_start.rs` |

## Goal

Pressing "Finish" on the last step of the first-start wizard takes the owner to Home without a wasm panic, and the first tap on Exercises afterwards works too. No reload is needed.

## Context

- Four workers saw this independently in headless Chromium at 390 x 844. The messages differ: "RefCell already borrowed", "reactive value already disposed" and "unreachable". A reload fixes it. It was not seen on a real phone, and nobody checked whether it also happens on `main` before the recent changes.
- Leading hypothesis (not proven): `Wizard::run` starts a task with `spawn_local`, the task ends in `finish()`, which calls `replace(Screen::Home)`. That unmounts the wizard view and disposes its signals. After `action(...)` returns, `run` calls `wizard.busy.set(false)` on a signal that is already disposed. A write to a disposed signal panics, and one panic leaves the runtime in a state where the next action fails with "already borrowed" or "unreachable".
- A second candidate: `finish()` writes `self.gym` and `self.state.single_gym` and then navigates, while an effect that reads them runs in the same turn.
- The code that decides this is in `first_start.rs` (`Wizard::run`, `Wizard::finish`) and `nav.rs` (`replace`). Keep the change as small as the root cause allows.

## Acceptance criteria

1. **Given** a fresh database, **when** the wizard is run to the end in headless Chromium (390 x 844) and "Finish" is pressed, **then** the browser console shows no panic and Home is shown. Check: browser check, with the console recorded.
2. **Given** the screen after Finish, **when** Exercises is tapped for the first time, **then** it opens without a panic. Check: browser check.
3. **Given** the steps in 1, **when** the wizard is run once with "Always the same gym" and once with a position request refused, **then** both end the same way. Check: browser check.
4. **Given** the fix, **when** the same steps run on the commit before it, **then** the panic is shown there (the check proves the fix and not a lucky run). Check: browser check, both runs written into the PR.
5. The root cause is named in the PR text, with the console message it explains. If the hypothesis above is wrong, the PR says what was found instead.
6. If a pure helper can hold the logic that was wrong (for example the order of "set busy" and "navigate"), it has a unit test. Check: test.

## Out of scope

- Other panics that cannot be reproduced.
- A real phone test (the owner does it after deploy).
- Changes to the steps, texts or look of the wizard.

## Deviations

- No unit test (criterion 6): the fix is one flag that `run` reads; there is no pure logic worth a helper. The browser runs in the PR cover it.
- The hypothesis was half right. The write `busy.set(false)` after `finish()` does not panic by itself (a write to a disposed signal is a no-op). It queues the bar's render effects while the signals are still alive; the unmount then disposes them, and the queued effects read the disposed signals.
