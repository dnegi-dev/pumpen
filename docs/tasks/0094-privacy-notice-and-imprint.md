# 0094 – Privacy notice and imprint pages

| Field | Value |
| --- | --- |
| Issue | #94 |
| Related | [#93](0093-settings-screen.md), [#91](0091-first-start-gym-address.md), [ADR 0003](../adr/0003-indexeddb-records-saved-immediately.md) |

## Goal

The app has a Privacy notice and an Imprint that a user can always find, and the places where data leaves the phone say so before it happens.

## Context

- **Release:** wave 10 of the [plan](v0.1-plan.md). Read [AGENTS.md](../../AGENTS.md) and the [Definition of Done](../definition-of-done.md) first.
- **Depends on:** [#93](0093-settings-screen.md) (a place to link from) and [#91](0091-first-start-gym-address.md) (the address search).
- **The texts are the owner's, not the agent's.** This task builds the screens and links with clearly marked placeholder text that the owner replaces. Do not invent a name, address or e-mail, and write nothing that sounds like legal advice. ⚠️ Whether an imprint is required at all for a private, non-commercial app depends on the owner's situation and country: the owner decides, and the screen can simply be removed.
- **What the privacy notice must be able to say (facts of the app):** all workout data lives on the phone (IndexedDB) and is not sent anywhere; no accounts, no tracking, no analytics, no cookies; the page is hosted on GitHub Pages, so GitHub sees the IP address when the page loads; the optional address search sends the typed address to OpenStreetMap (Nominatim); the phone's location, camera and photos are used on the phone only and only after the user agrees in the system dialog; sharing and backup files go where the user sends them.
- **Files you own:** new `pumpen-web/src/screens/legal.rs` (one line in `screens/mod.rs`), the `Screen` enum, routing in `nav.rs` and `app.rs`, `settings.rs` (links) and `first_start.rs` (one link line). The texts are Rust string consts in `legal.rs`, so they work offline.

## Contract

- Two screens, `Privacy` and `Imprint`, each a `Page` with headings and text built from existing components, with the placeholder text above and the line "Replace this text before you share the app." visible only while a placeholder is present.
- Where they are linked: Settings has a section "About" with "Privacy notice" and "Imprint"; the first-start welcome step has a small text link to the privacy notice at its end; the address search from #91 shows "Sends this address to OpenStreetMap." and a link to the notice.
- The README names the two screens, so people see them before opening the app.

## Acceptance criteria

1. **Given** Settings, **when** "Privacy notice" or "Imprint" is tapped, **then** the screen opens and Back returns. Check: phone
2. **Given** the first start, **when** the welcome step is shown, **then** a link to the privacy notice is visible without scrolling on a 390 px wide phone. Check: phone
3. **Given** the offline phone, **when** the pages are opened, **then** they work. Check: phone
4. **Given** the texts, **when** read, **then** they contain only the app's facts listed above plus clearly marked placeholders, and no invented personal data. Check: review
5. **Given** the address search, **when** it is shown, **then** the notice about the request is shown before the tap. Check: phone

## Out of scope

- The actual legal wording and any consent banner (the app sets no cookies and uses no tracking, so there is nothing to consent to besides the system dialogs).

## Deviations

None from the contract. Notes: the texts are one `Block` list per page in `legal.rs`; the "Replace this text" line shows while any paragraph contains a `[` placeholder. The first-start link is a plain button at the end of the welcome text, and the address search has the same link under "Sends this address to OpenStreetMap.".
