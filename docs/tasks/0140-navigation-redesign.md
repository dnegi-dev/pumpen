# 0140 – Navigation redesign: a clear hierarchy with submenus

| Field | Value |
| --- | --- |
| Issue | #140 |
| Related | [ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md), [ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md), [ADR 0012](../adr/0012-tap-bar-outside-the-workout.md), [#129](0129-machines-manage-scanned-machines.md), [#130](0130-machines-scan-submenu-with-name.md), [#93](0093-settings-screen.md), [#75](0075-ui-icons-and-tile-home.md) |

## Goal

The owner finds every function in at most three taps from Home, along one predictable pattern: a hub screen shows a grouped list of rows with a short summary, a row opens a focused sub-page, and the bar's Next saves it. Long flat pages (Machine, Settings) become hubs with submenus. This task is the design only; the follow-up tasks below implement it.

## Context

The app is a mobile-first PWA used at the gym with one hand. Every screen except the workout has the `BottomBar` with Back and Next, plain taps ([ADR 0012](../adr/0012-tap-bar-outside-the-workout.md)); the workout keeps the magic button ([ADR 0009](../adr/0009-swipe-workout-with-magic-button-and-avatar-carousel.md)). Screens only combine `pumpen-ui` components ([ADR 0010](../adr/0010-generic-ui-components-in-pumpen-ui.md)). Navigation is a history stack in `nav.rs`; `navigate` pushes, `replace` swaps, `back` pops, and the screen change slides ([#106](0106-screen-slide-transition.md)).

### Current navigation map

| Screen (`Screen::…`) | Reached from | Bar Back | Bar Next | Content |
| --- | --- | --- | --- | --- |
| `FirstStart` | first launch (no person) | wizard step back | Next / Finish, then `replace(Home)` | 4-step wizard, link to Privacy |
| `Home` | start, `replace` after finish/first start | hidden | none | banners, 5 tiles (Start workout wide, Machines, Plans, Backup, Settings), build caption |
| `StartWorkout` | Home tile | history | "Start workout" | gym, avatar carousel, plan |
| `Workout(id)` | StartWorkout, or app start with an open workout | magic button only | magic button only | sets; "Add a machine" opens `Identify(Pick)`; finish `replace(Home)` |
| `Machines` | Home tile | history | "Scan" | flat list (title name, subtitle gym), plus a second "Scan a machine" button |
| `ScanSetup` | Machines (bar and button) | history | "Start" | name field, plus a second "Start" button |
| `Identify(Open/Pick)` | ScanSetup; Workout and PlanWizard (Pick) | history, or back to the link choices | "Look up" on the input step | one screen with internal steps: pick gym, input, scanning, photo, link, new machine; a found machine `replace`s to `Machine(id)` |
| `Machine(id)` | Machines row, Identify | history | none | one long page: title, make and model; Name + Save + Remove machine; QR text and numbers with Copy; Exercises (rows with an inline measure choice, add existing, new exercise + measure); Weights (current, kg/lb, enter or generate, two save buttons); Setting fields (rows with Rename and Remove buttons, add form with kind, options, from/to); per-exercise toggle |
| `PlanWizard` | Home "Plans" | step back, then history | Next / Save | step 0 mixes "Plan name" with the list of saved plans (open, Delete); steps 1–3 build the plan |
| `Backup` | Home tile, Settings delete dialog, reminder banner | history | none | export, CSV, restore, clean up |
| `Settings` | Home tile | history | none | one long page: Hold time (per person), Appearance, Size, Navigation (three captions), Motion, About (Privacy, Imprint), Danger zone, build caption |
| `Privacy`, `Imprint` | Settings, FirstStart | history | none | text |

### Problems found

1. **Machine is one long flat page.** Five editing areas, five always-open forms and about fifteen buttons sit on one scroll. The destructive "Remove machine" sits right under the name's Save. Every area has its own in-page Save, none uses the bar's Next, and the bar shows only Back.
2. **Fake and cramped rows.** Exercise rows have an empty `on_press` (they look tappable and do nothing) and squeeze a three-option measure choice into the row's trailing slot. Setting-field rows carry two buttons each.
3. **Duplicate primary actions.** Machines has "Scan" on the bar and a "Scan a machine" button; ScanSetup has "Start" twice. Two controls for one action make the bar's role unclear.
4. **Plans has no list screen.** The Home tile opens a wizard whose first step mixes "name a new plan" with "your saved plans"; opening a saved plan jumps into step 1, and the only hint is the subtitle "tap to open".
5. **Settings is one long flat page** that mixes per-person (Hold time) and app-wide choices, three long captions for Navigation, legal links and Delete all data.
6. **Home weighs rare and frequent actions the same.** Backup (rare) is a top-level tile next to Machines and Plans; the build caption is shown on Home and Settings.
7. **No visual cue for drill-in.** A row that opens a page, a row that does nothing and a button that acts all look alike; there is no chevron and no summary value.
8. **Machines list repeats the gym** in every subtitle instead of grouping by gym.
9. **Saved feedback is a persistent `Banner`** at the top of the page, often out of view when the Save button was at the bottom.

## Inspiration

Only sources opened while writing this spec are listed. Claims from screenshot catalogs are captions of screens, not official docs.

| Source | Pattern | Why it fits pumpen |
| --- | --- | --- |
| [Apple HIG – Lists and tables](https://developer.apple.com/design/human-interface-guidelines/lists-and-tables.md) | "iOS Settings uses a hierarchy of lists"; a disclosure indicator (chevron) marks a row that drills in; grouped style separates groups with headers and footers | Machine and Settings become grouped lists of rows with chevrons, one level per page |
| [Apple HIG – Disclosure controls](https://developer.apple.com/design/human-interface-guidelines/disclosure-controls.md) | "hide details until they're relevant"; the most-used controls on top, advanced ones hidden by default | Rare forms (add a field, generate weights) fold away behind a labelled disclosure |
| [Apple HIG – Tab bars](https://developer.apple.com/design/human-interface-guidelines/tab-bars.md) | "Use a tab bar to support navigation, not to provide actions"; fewer tabs are easier | Confirms the bar holds Back/Next only; we add no tab bar, Home stays the hub |
| [Android – Layout and navigation patterns](https://developer.android.com/design/ui/mobile/guides/layout-and-content/layout-and-nav-patterns) | nav bar for 3–5 same-level destinations; one FAB-level primary action at a time; rare actions in an overflow menu | Home keeps 3–4 destinations; one primary action per screen (the bar's Next); rare actions at the bottom of a hub |
| [Hevy on screensdesign](https://screensdesign.com/apps/hevy-workout-tracker-gym-log/?vs=212387) | exercise detail split into Summary, History, How to; settings as separate grouped list screens (Account, Preferences, Data, About) | Split by task, not by data field; Data and About as their own Settings groups |
| [Strong on screensdesign](https://screensdesign.com/apps/strong-workout-tracker-gym-log/) | exercise detail as tabs (About, History, Charts, Records); a separate exercise editor with an archive button and a confirmation; settings in categorised sections (General, Appearance, Log Workout, Units) | Editing a record lives in its own focused screen; removal is one clearly separated action that asks first |
| [Cycling Weekly – Strava navigation](https://www.cyclingweekly.com/news/product-news/a-new-look-for-strava-app-with-updates-to-the-navigation-bar-498270) | merged Profile and Training into one "You" area "to make it easier for athletes to find and use the features they want" | Merge scattered personal items (hold time, display, backup) into one Settings hub with groups |
| [9to5Mac – Gentler Streak update](https://9to5mac.com/2025/03/18/gentler-streak-update-health/) | reorganised because users were not finding health metrics; the info that matters most moved up | Put a summary value on each row, so the hub answers "what is set?" without opening it |

Not verified: the exact current tab layouts of Strong, Hevy, Fitbod and Apple Fitness (official help pages returned 403 or had no text), so this spec does not rely on them.

## Design

### Principles

1. **Hub and spoke.** A hub is a grouped list; each row has an icon, a title, a muted summary value and a chevron. A row opens one sub-page with one job. No page holds more than one form.
2. **One primary action per screen, on the bar.** Next is that action ("Save", "Scan", "Start", "New plan"). In-page duplicates go. Sub-pages with a form put Save on Next and return to the hub after saving.
3. **Actions look different from navigation.** Drill-in rows have a chevron; an action row (Copy, Delete) has no chevron; a destructive row is red, sits alone in the last group of the hub and asks in a `Dialog` (ADR 0012).
4. **Shallow.** At most three levels below Home (Home → Machines → Machine → Weights). Rare forms fold away inside the page instead of adding a level.
5. **Context without breadcrumbs.** A sub-page's title carries a small overline with its parent (for example "Leg press" above "Weights").
6. **Feedback where the eye is.** "Saved" appears as a short toast above the bar and fades, instead of a banner at the top.

### Information architecture

```text
Home
├── Start workout (hero) → Start workout → Workout            unchanged (ADR 0009)
├── Machines  "12 machines"
│   └── Machines list, grouped by gym              Next: Scan
│       ├── Scan setup                             Next: Start → Identify
│       └── Machine (hub)                          Next: none
│           ├── Details      name, maker, model    Next: Save
│           ├── Exercises    list + add            Next: none (rows act)
│           ├── Weights      list or generator     Next: Save
│           ├── Settings     fields + per-exercise Next: none (rows act)
│           ├── Codes        QR text and numbers   Next: none (rows copy)
│           └── Remove machine (danger row, Dialog)
├── Plans  "3 plans"
│   └── Plans list                                 Next: New plan
│       └── Plan wizard (new or opened plan)       Next: Next / Save
└── Settings (hub)                                 Next: none
    ├── For {person}: Hold time  "600 ms"          sub-page
    ├── App: Display  "Auto · 100 %"               sub-page (Appearance, Size, Motion)
    ├── App: Navigation  "Bar"                     sub-page (choice + one caption per option)
    ├── Data: Backup and restore                   → Backup screen (moved from Home)
    ├── Data: Delete all data (danger row, Dialog)
    └── About: Privacy notice, Imprint, build number in the footer
```

First start, Identify, Start workout and Workout keep their flows. Identify keeps its internal steps (out of scope).

### Per-screen changes

**Home.** Four entries instead of five: the wide hero tile "Start workout", tiles "Machines" and "Plans" with a small count ("12 machines", "No plans yet"), and a single row "Settings" with a gear and a chevron below the grid. Backup moves to Settings → Data (the reminder banner keeps its Export action). The build caption leaves Home.

**Machines.** One `MenuGroup` per gym, the gym name as its header; rows show the machine name, maker and model as summary, and a chevron. The in-page "Scan a machine" button goes; the bar's "Scan" stays. An empty list shows `EmptyState` with the action "Scan a machine" (the one place without a list, so the action is not a duplicate on a full page). Scan setup loses its second "Start" button.

**Machine (hub).** Title with make and model as overline. Rows, each with icon, summary and chevron:

| Row | Summary example | Sub-page |
| --- | --- | --- |
| Details | "Technogym · Selection 700" | Name, maker, model fields; Next "Save"; name rules unchanged (`rename_machine`) |
| Exercises | "Leg press, Calf raise" or "None yet" | Rows of linked exercises with their measure as summary. Tapping a row opens a `Dialog` "How is Leg press measured?" with the choice and the existing warning text, buttons Cancel / Change. Below, a row "Add an existing exercise" (opens a `Dialog` with the choice) and a disclosure "New exercise" with the name field, measure choice and "Create and add" |
| Weights | "5–100 kg, 20 steps" | The current list on top; a choice "Enter" / "Generate" (today's `WeightMode`) shows one form; Next "Save" saves the shown form; kg/lb stays |
| Settings | "Seat, Back rest · per exercise" | The toggle "Settings are per exercise only" on top; rows of fields with their kind as summary; tapping a row opens a `Dialog` with the name field and the buttons Cancel, Remove (red, asks again) and Save; a disclosure "Add a field" holds today's add form |
| Codes | "1 QR text, 1 number" | Read-only rows; tapping a QR row copies it and shows the toast (today's `copied_notice`) |
| Remove machine | — | Red row in its own last group; the existing `Dialog` |

**Sub-page rules.** Back with unsaved edits on a Save page asks in a `Dialog` "Discard changes?" (Discard / Keep editing); without edits it goes back at once. The system back cannot be blocked on the web, so it discards without asking. After Save the page goes back to the hub and shows the toast "Saved". The hub summaries read the stored machine, so they update after the save.

**Plans.** New `Screen::Plans`: a list of saved plans (summary "5 exercises", chevron); Next "New plan" opens the wizard empty; a row opens the wizard at step 1 with that plan. "Delete plan" becomes a red row on the wizard's first step when an existing plan is open, with the existing `Dialog`. The wizard's step 0 keeps only the name.

**Settings (hub).** Groups and rows as in the tree. Choices that apply at once (appearance, size, motion, navigation, hold time) need no Save, so their sub-pages have no Next. The Navigation sub-page shows one caption under the choice for the selected option only. Hold time keeps its fallback text when no person exists (the group "For {person}" is hidden then). The build number moves to the footer of the About group. "Delete all data" keeps its typed-DELETE `Dialog` and its "Export a backup first" link.

**Workout, Start workout, First start, Identify.** No change in this redesign. The workout keeps ADR 0009.

### New generic components in `pumpen-ui`

No domain words in names, props or built-in text (ADR 0010).

| Component | Module | Props (sketch) | Notes |
| --- | --- | --- | --- |
| `MenuGroup` | `menu.rs` (new) | `header: Option<String>`, `footer: Option<String>`, children | Inset rounded surface, hairline separators between rows |
| `MenuRow` | `menu.rs` | `title`, `value: Option<Signal<String>>`, `icon: Option<IconName>`, `on_press`, `tone: RowTone { Normal, Danger }`, `chevron: bool` (default true) | At least 56 px high, the whole row is one button; value muted and truncated with an ellipsis; Danger is red text, no chevron |
| `Disclosure` | `menu.rs` | `label`, `open: RwSignal<bool>`, children | Header row with a rotating chevron; content mounts only when open; `aria-expanded` |
| `Toast` | `feedback.rs` | `message: Signal<Option<String>>`, `duration_ms` | Above the bar and the magic button, below the `Dialog` layer; `role="status"`; fades after the duration |
| `PageTitle` | `text.rs` | `title`, `overline: Option<String>` | Level-1 heading with a small caption above it |
| `Tile` detail | `icon.rs` | new optional `detail: Signal<String>` | Small muted line under the label |
| Icons | `icon.rs` | `ChevronRight`, `Pencil`, `Sliders`, `Tag`, `Copy`, `Trash`, `Timer`, `Palette`, `Info`, `Plates` (a stack of discs) | Shape names, 24 px grid like the existing ones |

`ListItem` stays for lists whose rows carry trailing buttons; new hub screens use `MenuRow`.

### Visual and motion polish

Within the tokens of [#73](0073-ui-design-tokens-and-theme.md) and the motion of [#74](0074-ui-motion.md):

- Groups use the card surface and radius; 24 px between groups; group headers in caption style, uppercase off (sentence case).
- Row press: background tint for 120 ms; the chevron nudges 2 px to the right on press. No motion with `prefers-reduced-motion` or Motion "Off".
- Drill-in uses the existing forward slide, Back and Save-then-back the back slide; a `Dialog` fades and scales from 96 %.
- Disclosure: content height animates 160 ms; the chevron turns 90°.
- Toast: slides up 8 px and fades in, stays 2 s, fades out.
- Danger rows: red text on the normal surface, never a red filled block, so a stray tap is not drawn to them.
- Dark mode and the size setting ([#104](0104-settings-dark-mode.md), [#105](0105-settings-ui-scale.md)) apply unchanged, because all sizes use the existing tokens.

### ADR impact

No ADR change is needed. The design keeps ADR 0009 for the workout, the bar with Back/Next and plain taps of ADR 0012 (Next stays "labelled by what it does"), and the `Dialog` before deleting or overwriting. "Discard changes?" is a design rule of this spec, not a new safety rule: it protects typed input, not stored data.

## Follow-up tasks

Proposed issues, in order. Tasks that share files form one chain (one worker, one PR each, the next starts after the previous merged).

| # | Title | Files touched | Depends on | Model | Chain |
| --- | --- | --- | --- | --- | --- |
| T1 | UI: menu group, menu row, disclosure, toast, page title, tile detail, icons | `pumpen-ui/src/menu.rs` (new), `feedback.rs`, `text.rs`, `icon.rs`, `lib.rs`, `style.rs` | — | Sonnet | alone, first |
| T2 | Machine screen as a hub with sub-pages | `nav.rs` (`Screen::MachinePart(RecordId, MachinePart)`), `app.rs`, `screens/mod.rs`, `screens/machine.rs` split into `screens/machine/{mod,details,exercises,weights,fields,codes}.rs` | T1 | Sonnet | A |
| T3 | Settings as a hub with sub-pages, Backup under Data | `nav.rs` (`Screen::SettingsPart(SettingsPart)`), `app.rs`, `screens/settings.rs` | T1, after T2 | Sonnet | A |
| T4 | Plans list screen, wizard opens new or saved plan | `nav.rs` (`Screen::Plans`), `app.rs`, `screens/mod.rs`, `screens/plans.rs` (new), `screens/plan.rs` | T1, after T3 | Sonnet | A |
| T5 | Home: three tiles with counts and a Settings row | `screens/home.rs` | T1, T3 (Backup must be reachable from Settings first), T4 (Plans tile opens the list) | Haiku | A, last |
| T6 | Machines list grouped by gym, no duplicate scan buttons | `screens/machines.rs`, `screens/scan_setup.rs` | T1 | Haiku | B, parallel to chain A |

Chain A shares `nav.rs`, `app.rs` and `screens/mod.rs`, so it runs on one worker: T2 → T3 → T4 → T5. T6 shares no file with chain A and can run on a second worker once T1 is merged.

## Acceptance criteria

These apply to the follow-up tasks together; each follow-up copies its own.

1. **Given** Home, **when** it opens, **then** it shows "Start workout", "Machines" and "Plans" as tiles and "Settings" as a row, and no Backup tile. Check: phone
2. **Given** a machine, **when** it is opened, **then** it shows the rows Details, Exercises, Weights, Settings, Codes, each with a summary and a chevron, and a red "Remove machine" row last. Check: phone
3. **Given** the Weights sub-page with a changed list, **when** Next "Save" is tapped, **then** the list is saved, the hub shows the new summary and a "Saved" toast appears and fades. Check: phone
4. **Given** a Save sub-page with unsaved edits, **when** the bar's Back is tapped, **then** a `Dialog` "Discard changes?" asks, and Keep editing changes nothing. Check: phone
5. **Given** an exercise row on the Exercises sub-page, **when** it is tapped, **then** a `Dialog` offers the measure choice, and Cancel changes nothing. Check: phone
6. **Given** "Remove machine" or "Delete all data", **when** tapped, **then** the existing `Dialog` asks before anything is deleted. Check: phone
7. **Given** Machines with machines in two gyms, **when** it opens, **then** they are grouped under the gym names, and the only scan action is the bar's "Scan". Check: phone
8. **Given** Plans with saved plans, **when** it opens, **then** a list shows them, Next "New plan" starts an empty wizard and a row opens that plan. Check: phone
9. **Given** Settings, **when** it opens, **then** it shows the groups For the person, App, Data and About, and Backup is reachable under Data. Check: phone
10. **Given** any new screen, **when** the system back is used, **then** it returns to the screen before, like the bar's Back. Check: test (history) and phone
11. **Given** the new `pumpen-ui` components, **when** their tests run, **then** they contain no domain words, the toast sits below the dialog layer and above the bar, and a row is at least 48 px high. Check: test
12. **Given** the workout, **when** it is used after the redesign, **then** it behaves exactly as before (magic button, held moves). Check: phone

## Out of scope

- Changing the workout, Start workout, First start or Identify flows.
- A bottom tab bar, search in lists, exercise history or charts.
- Screens to manage people and gyms after the first start (a gap noticed while mapping; a separate idea for the owner).
- Creating the follow-up issues; the owner decides which to open.

## Deviations

none
