# Change notes

Changie owns this directory. The page `docs/src/content/docs/contributing/changelog.md` holds the rules, and this file does not replace it. Read the page before you add or change a file here.

These rules MUST hold:

- Add a note with `changie new`. Do not write a note file by hand, and add no field that Changie does not write.
- A note is a record of one change, in the words of its time. After its pull request merges, do not edit it to give it a newer name, a newer term or the wording of the glossary. This holds for a note in `unreleased/` and for a version file such as `v0.1.0.md`.
- A search that finds an old word in a note is not a finding to fix. The note of the later change says what changed.
- Correct a merged note only if it was wrong when it was written, such as a wrong fact or Markdown that does not show. Give the reason in the commit message.
- Do not edit `CHANGELOG.md` in the root by hand. `changie merge` writes it.
- Run `changie batch` and `changie merge` only in the release steps of the page.
- A file in `unreleased/` holds one note, and its name ends in `.yaml`. `mise run lint:changes` checks the notes.

This file and `CLAUDE.md` are for agents. Changie does not read them.
