## What this changes

<!-- Describe the change in a few sentences. -->

## Links

- Closes #
<!-- Name the issue of the change. An archive or a follow-up to merged work writes "Part of #<number>" instead. Only a trivial fix writes "Closes: none" and the reason. -->
- OpenSpec change:
<!-- A change that a user can see has a note from "changie new". If the title is feat, fix, perf or has "!" before the colon, and the change needs no note, add the line "Changelog: none, <reason>". -->
<!-- CI checks most pull requests on Linux only. If yours can differ on macOS, add the line "Check on macOS: yes". -->

## Checks

- [ ] `mise run check` passes.
- [ ] A change note is in `.changes/unreleased/`, for a change that a user can see.
- [ ] `mise run docs:check` passes, for a change to `docs/` or `architecture/`.
- [ ] The architecture model is up to date, for a change to the architecture.
