# 0158 – Model field optional when scanning a new machine

| Field | Value |
| --- | --- |
| Issue | #158 |
| Related | [0143](0143-machine-hub-and-subpages.md), [0130](0130-machines-scan-submenu-with-name.md) |

## Goal

When a new machine is created from its name plate, the model can be left empty, so a machine with only a maker (or an unknown model) can be saved.

## Context

The Identify new-machine step refuses to continue unless maker and model are both filled ("Type the maker and the model from the name plate", `screens/identify.rs`). The Details sub-page of a machine already treats the model as optional (`optional_text`, `Machine.model: Option<String>`). `new_from_name_plate` in `pumpen-core/src/machine.rs` always stores `Some(model)` and names the machine `"{maker} {model}"`, which would leave a trailing space for an empty model. 💭 Assumption: the maker stays required; only the model becomes optional.

## Acceptance criteria

1. **Given** a maker and an empty model, **when** `new_from_name_plate` runs, **then** the machine has `model: None`, the name is the maker alone without trailing space, and type and weights are the defaults. Check: test
2. **Given** a maker and a model, **when** `new_from_name_plate` runs, **then** nothing changes from today. Check: test
3. **Given** the new-machine step with an empty model, **when** the owner continues, **then** the machine is created without an error. Check: phone
4. **Given** an empty maker, **when** the owner continues, **then** the existing error asks for the maker only. Check: phone
5. **Given** the Model field, **when** it is shown, **then** its label or hint says it is optional. Check: phone

## Out of scope

- Making the maker optional.
- Changing the catalog lookup for known models.

## Deviations

none
