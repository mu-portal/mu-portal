# Agent instructions

mu-portal is one Rust binary, `mu`, with a server and terminal clients for MUSH games. The rules of the project are in the Contributing pages, `docs/src/content/docs/contributing/`. Read the page before work depends on its rules. This file does not restate them.

## Where things live

- OpenSpec holds the content of the work: `openspec/specs/` and `openspec/changes/`. The file `openspec/config.yaml` holds the context and the rules of each artifact.
- The GitHub Project "mu-portal" holds the status. The page `contributing/openspec.md` states what sets each status, and which labels and milestones an issue gets.
- `.changes/` holds the change notes, and Changie builds `CHANGELOG.md` from it. The page `contributing/changelog.md` states the versions and the release steps.
- `mise.toml` holds the check commands. `mise run check` runs every check of the Rust workspace.

## Skills to load

- Before you write or change prose in a spec, an OpenSpec artifact or a page, load the skill `simple-english`.
- Before you write, change or review Rust code, load the skill `rust-best-practices`.

## Tracking duties

- Each issue that you open gets a kind or type label. If it serves a phase, it also gets the milestone of that phase.
- Each pull request names its issue with `Closes #<number>`. An archive or a follow-up to merged work writes `Part of #<number>` instead. Only a trivial fix, such as a typo, writes `Closes: none` and the reason.
- A pull request with a change that a user can see adds a change note with `changie new`. The page `contributing/changelog.md` says which work needs none.
- The page `contributing/review.md` says which pull request gets the label `review-ready`, and when. The label starts a review that can cost money, so read the page before you add it.
- After you archive a change, run the project skill `tracking-audit` and repair each gap with the owner's consent.

## Project skills

- `tracking-audit`: audit and repair the board, the labels, the milestones and the OpenSpec folders.
- `brand-compliance`: check a branch against the brand rubric, for the brand files, the colors, the name and the voice.
- The `openspec-*` skills come from the OpenSpec CLI. Do not edit them by hand. `openspec update` writes them again.
