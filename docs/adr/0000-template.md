# NNNN – {Decision as a short statement}

<!--
How to use this template
- Copy it to docs/adr/NNNN-short-kebab-title.md. NNNN is the next free 4-digit number.
- The title states the decision, not the question: "Store data in IndexedDB", not "Storage".
- Record one decision per ADR. Write what a reader needs to know a year from now about why.
- Accepted ADRs are not changed in substance. To change a decision, write a new ADR and set
  this one to "Superseded by NNNN".
- Delete these comments when done.
-->

| Field | Value |
| --- | --- |
| Status | Proposed · Accepted · Rejected · Deprecated · Superseded by [NNNN](NNNN-title.md) |
| Date | YYYY-MM-DD (date of the last status change) |
| Deciders | {names} |
| Resolves | R{n} from the [overview](../architecture/overview.md#7-risks-and-open-decisions), or — |
| Quality goals | {numbers from [overview section 4](../architecture/overview.md#4-quality-goals), e.g. 1, 3} |
| Supersedes | [NNNN](NNNN-title.md), or — |

## Context

<!-- The situation and the problem that forces a decision. Facts and constraints only,
     no solution yet. Link the overview sections this depends on. -->

## Decision drivers

<!-- The criteria the options are judged by, most important first.
     Usually quality goals and constraints from the overview. -->

1. …

## Options considered

<!-- At least two real options. The chosen one is one of them. -->

### Option A – {name}

- Good: …
- Bad: …

### Option B – {name}

- Good: …
- Bad: …

## Decision

<!-- "We use {option} because {the drivers it satisfies best}." One short paragraph.
     If it isn't obvious from the options, say in one line why each other option lost. -->

## Consequences

<!-- What gets easier, what gets harder, and which follow-up work or ADRs this creates. -->

- Positive: …
- Negative: …
- Follow-up: …

## Enforcement

<!-- Required. How a violation of this decision gets noticed. Use one or more:
     - Automated: architecture test, lint rule or CI check, with its path
       (e.g. tests/architecture/test_{rule})
     - Review: a checklist item in docs/definition-of-done.md
     - Not enforceable: give the reason -->

- …

## Sources

<!-- Optional. Facts the decision depends on that can change over time (browser support,
     library versions, platform limits): link and access date. Delete this section if there are none. -->

- {URL} (accessed YYYY-MM-DD): {what it shows}
