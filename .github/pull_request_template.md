## What this changes

<!-- Describe the change in a few sentences. -->

## Links

- Closes #
<!-- Name the issue of the change. An archive or a follow-up to merged work writes "Part of #<number>" instead. Only a trivial fix writes "Closes: none" and the reason. -->
- OpenSpec change:
<!-- A change that a user can see has a note from "changie new". If the title is feat, fix, perf or has "!" before the colon, and the change needs no note, add the line "Changelog: none, <reason>". -->
<!-- CI checks a pull request on macOS only if a changed file needs it. If yours can differ there for another reason, add the line "Check on macOS: yes". -->

## Checks

- [ ] The tests of what changed pass. The page `docs/src/content/docs/contributing/build.md` names the task for each file.
- [ ] A change note is in `.changes/unreleased/`, for a change that a user can see.
- [ ] `mise run docs:check` passes, for a change to `docs/` or `architecture/`.
- [ ] The architecture model is up to date, for a change to the architecture.
