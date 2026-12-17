# 0190 – Manage people in Settings and when starting a workout

| Field | Value |
| --- | --- |
| Issue | #190 |
| Related | [0140](0140-navigation-redesign.md), [0144](0144-settings-hub-and-subpages.md), [0162](0162-workout-types.md), [ADR 0008](../adr/0008-typed-machine-settings-and-workout-participants.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md) |

## Goal

The owner adds, edits and removes the people who train on this phone after the first start, in one place under Settings, and can add a person right where the workout is started.

## Context

People are only created in the first-start wizard (`screens/first_start.rs`, steps person, "Another person?", gym) and by restoring a backup. Afterwards there is no screen to change a name, color or photo, add a late arrival or remove someone who left. `Person` (`pumpen-core/src/person.rs`) has name, aliases, color, photo and hold time; `Person::next_free_color` already ignores deleted people. The Settings hub ([0144](0144-settings-hub-and-subpages.md)) shows "For (name)" with Hold time for the active person. The Start screen (`screens/start.rs`) shows the carousel of people and the group of today.

## Design

- **Settings hub:** a new group "People" above "App" with one row "People" and the count as value ("3"). It opens the people list.
- **People list:** a `MenuGroup` with one row per person (avatar, name; the active person is marked "Active"), then "Add a person". Tapping a person opens that person's page.
- **Person page:** rows Name, Color, Photo, Hold time, each opening a `Dialog` or the existing pickers as the first-start person step does; "Make active" when the person is not the active one; a red "Remove person" at the end.
- **Add a person:** a small flow with name, color (next free color suggested) and an optional photo, reusing the pieces of the first-start person step; Back leaves without saving.
- **Remove:** a `Dialog` names the person and says that past workouts keep their entries. Soft delete. The last remaining person cannot be removed (the row is hidden then). If the removed person is the active one, the first remaining person becomes active.
- **At the start of a workout:** below the carousel on the Start screen a plain row "People" opens the same people list; Back returns to Start with the carousel refreshed and the group of today unchanged for people who still exist. A person added there is not in the group of today until the owner turns them on.
- The "For (name)" group in Settings stays; its Hold time row moves into the person page and the group is removed, so there is one place for everything about a person. 💭 Assumption: moving it is fine, because the active person is one tap away.

## Acceptance criteria

1. **Given** Settings, **when** it opens, **then** a "People" row with the count is shown and opens the list; the old "For (name)" group is gone. Check: phone
2. **Given** the list, **when** "Add a person" is used with a name, **then** the person is saved with the next free color and appears in the list and on the Start screen carousel. Check: phone
3. **Given** a person's page, **when** name, color, photo or hold time is changed, **then** it is saved and shown at once, also in the workout carousel. Check: phone
4. **Given** a person who is not active, **when** "Make active" is tapped, **then** they are the active person (hold time and Settings follow). Check: phone
5. **Given** "Remove person", **when** confirmed in the `Dialog`, **then** the person is soft deleted, gone from list and carousel, and their past workouts still show their name. Check: phone
6. **Given** only one person, **when** the page opens, **then** there is no "Remove person". Check: phone
7. **Given** the Start screen, **when** "People" is tapped and a person is added, **then** Back returns to Start with that person in the carousel, not in today's group. Check: phone
8. **Given** a running workout, **when** people change in Settings, **then** the running workout keeps its participants (it uses the snapshot taken at the start). Check: phone

## Out of scope

- Aliases, sharing a person between phones, login or passwords.
- Merging two people.
- Per-person statistics or history views.

## Deviations

- The People list has no bar action; "Add a person" is a row in the list, as designed. The new-person form uses the bar (Back, Add).
- Each person-page row (Name, Color, Photo, Hold time) opens its own `Dialog` that saves at once; Hold time keeps its steps and typed value from the old Settings page and saves on every change.
- `MenuRow` got an optional `leading` view (a round picture) in `pumpen-ui`, for the avatar in the list.
- Today's group on Start is now kept in `AppState.today_group` so it survives the visit to the people list; it is cleared when a workout starts.
- The workout screen now loads removed people who are participants of that workout, so a running workout keeps its participants after a removal.
- The old `SettingsPart::HoldTime` page was removed together with the "For (name)" group.
