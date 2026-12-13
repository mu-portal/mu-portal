---
name: brand-compliance
description: Check a branch of mu-portal against the brand rubric. It covers the exported brand files, the colors and the spelling of the name. It also covers the voice of the docs and of the client. Use it before a pull request that changes the brand sources, the docs pages, README.md, CONTRIBUTING.md or the notice and error text of mu. Also use it for a question about whether a change follows the brand.
---

# Brand compliance

The rules and the rubric are on the page `docs/src/content/docs/contributing/brand.md`. Read that page first. This skill applies the rubric and reports. It changes no file and posts nothing.

## 1. Run the mechanical rows

```bash
.agents/skills/brand-compliance/rubric.py --base main
```

The script runs with `uv run --script` and needs Node and the packages of `docs/`. If `docs/node_modules/` is missing, run `pnpm --dir docs install --frozen-lockfile` first. The script reads the rubric table from the page. A new row prints `needs-review (unknown row)` until `rubric.py` knows its id.

The script prints one line for each row: `pass`, `fail` or `needs-review`. Lines with an indent under a row give the details. Exit status 1 means that a row failed. Exit status 2 means that the table on the page lacks a known row, or that git cannot compare the branch with its base.

## 2. Read the judgment rows

For each row with `needs-review`, the script lists the changed files of the branch that the row covers. Read the changes of each file with `git diff main...HEAD -- <file>`. Compare them with the part "The voice" of the page.

Report each finding with its file and line, the rule of the page that it breaks, and a better text. If a file follows the rules, say so in one line.

## 3. Report

Give one table with each row of the rubric and its result. Put the details of each failed row and each finding under the table. For a failed `exports` or `colors` row, tell the author to change a source and to run `pnpm --dir docs brand:build`. The skill runs neither, and it edits no file.
