<!-- markdownlint-disable-file MD041 -->
## Summary

-

## Task

<!-- If this PR finishes a task, write "Closes #NNNN" and link its spec in docs/tasks/.
     Otherwise write "none": only the automated checks apply, so delete the checklist below. -->

## Definition of Done

<!-- See docs/definition-of-done.md. Tick each item or write "N/A – reason". -->

- [ ] Automated checks green (markdownlint; once there is Rust code: fmt, clippy, test, trunk build)
- [ ] Tests: a bug fix adds a test that failed before; a new domain rule has unit tests
- [ ] `pumpen-core` has no browser or UI dependency
- [ ] No JavaScript file or npm dependency beyond the ADR 0001 exceptions
- [ ] New crate → its own ADR; every dependency pinned exactly (action SHA, `=x.y.z`, exact tool versions)
- [ ] Storage change → migration, test that old data loads, export/import still work with old files
- [ ] ADR and AGENTS.md updated where affected
- [ ] Spec's "Deviations" section filled in; this PR says `Closes #NNNN`

## Try on the phone

<!-- What the owner should try on iPhone and Android after deploy, or "nothing visible". -->
