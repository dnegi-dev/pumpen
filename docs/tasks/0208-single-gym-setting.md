# 0208 – Setting: always the same gym

| Field | Value |
| --- | --- |
| Issue | #208 |
| Related | [0044](0044-screen-plan-wizard.md), [0140](0140-navigation-redesign.md), [0147](0147-machines-grouped-by-gym.md), [0175](0175-gyms-list-and-hub.md), [0190](0190-people-management.md), [0170 design](0170-exercise-gym-mapping-design.md) |

## Goal

An owner who always trains in one gym turns that on once, and the app never asks which gym again: no gym question when starting a workout or scanning, no location step, no gym grouping. The first-start wizard asks the question, and Settings can change it later.

## Context

Today the gym is chosen by position at the start of a workout (`screens/start.rs`: `choose_gym`, then a pick list), asked again in Identify when two or more gyms exist and no workout runs (`screens/identify.rs`, `Step::PickGym`), shown as groups in Machines ([0147](0147-machines-grouped-by-gym.md)) and managed on the Gyms screens ([0175](0175-gyms-list-and-hub.md)). The first-start wizard (`screens/first_start.rs`) has the steps Welcome, Who trains, Another person, Your gym. `AppSettings` (`pumpen-core/src/logging.rs`) holds phone-wide settings, including `last_gym`.

## Design

- **Setting:** `AppSettings.single_gym: Option<RecordId>` (serde default `None`). `Some(gym)` means "always this gym". No format version change, because the field is optional and old data loads as `None`.
- **First-start wizard:** a new step "Always the same gym?" before the gym step, with two choices: "Yes, always the same gym" and "No, I use several". Yes: the gym step asks only for a name (no location, no position request) and stores it as `single_gym`. No: the gym step is as today.
- **Settings:** under App a row "Gym" with the value "Always" plus the gym name or "Choose each time". It opens a page with a `MenuGroup`: the choice "Always the same gym", and when on, the gym that is meant (a list of gyms). Turning it on with several gyms existing asks which one is meant in a `Dialog`; the others stay stored, hidden and unused until the setting is turned off. Turning it off restores the normal behaviour.
- **When on:**
  - Starting a workout uses that gym; no position request, no gym question.
  - Identify never asks the gym question; scans and copies go to that gym.
  - Machines is one flat list without gym groups; the Gyms tile on Home and the Gyms screens ([0175](0175-gyms-list-and-hub.md)) are hidden; the one gym stays editable (rename) from the Gym page in Settings.
  - The gym adaptation ([0170 design](0170-exercise-gym-mapping-design.md)) uses that gym; "Copy from another gym" is not offered.
- **A second gym while on:** not offered; the owner turns the setting off first.

## Acceptance criteria

1. **Given** a fresh install, **when** the wizard reaches the new step, **then** "Yes, always the same gym" leads to a gym step with only a name, and "No" to today's gym step. Check: phone
2. **Given** the setting on, **when** a workout is started, **then** it starts in that gym without a position request or a gym question. Check: phone
3. **Given** the setting on and the Identify screen opened, **when** it shows its first step, **then** there is no gym question. Check: phone
4. **Given** the setting on, **when** Home and Machines are open, **then** there is no Gyms tile and no gym grouping. Check: phone
5. **Given** Settings, **when** the "Gym" row is opened and the setting is turned on with several gyms, **then** a `Dialog` asks which gym is meant and the others are hidden, not deleted. Check: phone
6. **Given** the setting turned off again, **when** Home opens, **then** the gym question, grouping and Gyms screens are back and all gyms are there. Check: phone
7. **Given** an existing install, **when** the app updates, **then** the setting is off and nothing changes. Check: phone

## Out of scope

- Merging gyms.
- Per-person gym settings.
- Changing how location-based gym choice works when the setting is off.

## Deviations

- No format version bump: `single_gym` is optional with a serde default, and a test checks that old data loads as `None`.
- `AppState` also carries `single_gym` as a signal, so Home, Machines and Start follow a change in Settings at once.
- The Gym page offers a "Rename gym" field instead of the full Gym screen; the Gyms screens are only hidden (not reachable from Home), not removed.
- Not changed: the exercise screen's gym adaptation and the machine page's "move to another gym" still list every stored gym. "Copy from another gym" is only offered on a gym's own machine list, which is unreachable while the setting is on.
- Home's machine count counts only the machines of the single gym.
