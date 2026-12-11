# NNNN – {Task as a short outcome}

<!--
How to use this template
1. An agent turns the owner's short idea into a GitHub issue. The issue number is the task number.
2. The agent copies this file to docs/tasks/NNNN-short-kebab-title.md, where NNNN is the
   issue number with 4 digits (issue #12 → 0012), and fills it in.
3. The spec goes in its own PR, which may auto-merge. The issue links to the spec file.
4. Work starts only after the owner adds the label `ready` to the issue.
5. One task = one PR. If the work doesn't fit in one PR, split it into several tasks.
6. The implementing PR says "Closes #NNNN" and fills in "Deviations" below.
   Merging it closes the issue. Status lives only in the issue.
Delete these comments when done.
-->

| Field | Value |
| --- | --- |
| Issue | #{n} |
| Related | {links to overview sections and ADRs}, or — |

## Goal

<!-- One or two sentences: what the user can do afterwards, and why it matters. -->

## Context

<!-- What exists today, constraints, and links to the overview and ADRs. Facts only. -->

## Acceptance criteria

<!-- Given / When / Then, one behaviour per criterion. Say how each is checked:
     "test" for domain logic (cargo test), "phone" for the owner's check after deploy. -->

1. **Given** {situation}, **when** {action}, **then** {result}. Check: {test | phone}
2. …

## Out of scope

<!-- What this task deliberately does not do, so the implementation stays small. -->

- …

## Deviations

<!-- Filled in by the implementing PR: what was done differently from this spec, and why. -->

none
