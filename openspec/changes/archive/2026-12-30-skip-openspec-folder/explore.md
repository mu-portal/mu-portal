---
name: skip-openspec-folder
mode: short
status: adopted
recall: done
---
# Exploration: skip-openspec-folder

## Problem

Question: how does a change of only files under openspec/ stop starting the job rust and the push check?

Why: a change of only openspec/config.yaml runs the job rust on Linux and on macOS (pull request 1108), and no Rust test opens that file.

If nothing is done: each change of the OpenSpec configuration waits for both Rust runs, one of them on the one macOS runner.

- K1: no other new skipped path.
- K2: spec text changes only after the owner says yes.
- K3: no change to the ruleset of main, a runner setting or a repository variable.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | no Rust test opens a file under openspec/ | the job rust fails on the sparse checkout, or a change of the file breaks a test on main | tested | git grep of openspec in crates shows only strings and comments; commit ae1d5998 removed the test that read openspec/config.yaml; the design repeats the search for paths built from parts | none: no choice is hard to undo |
| A2 | the filter action excludes each file below a negated folder pattern, also a hidden file | a file under openspec/ still starts the job | tested | README and src/filter.ts of dorny/paths-filter through Context7: some-with-excludes, picomatch with dot true | none: no choice is hard to undo |
| A3 | the OpenSpec configuration is still checked when the job rust is skipped | a broken file reaches main | tested | hk.pkl steps yaml and specs, which the CI job hooks runs through hooks:check | none: no choice is hard to undo |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | which paths join the skipped paths | the folder openspec/ takes the place of openspec/changes/ and openspec/specs/ | operator | no | yes | yes |
| C2 | what happens to the entry openspec/ of scripts/rust_systems.py | remove it, because the script gets only files outside the skipped paths | agent | no | no | no |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change stores no name, key or format |
| adds | no | it widens one entry of a list that exists |
| hard | no | one revert restores the old list |
| visible | yes | a pull request of the OpenSpec configuration shows no run of the job rust |
| breaks | no | the removed build proves nothing for these files, as A1 says |

## Walkthrough

A contributor changes only openspec/config.yaml and pushes. The push hook does not run mise run check. The pull request shows the job affected, no passed job rust on either system, and a green ci-ok when the other jobs pass.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1, A3, C1 | none |
| old-data | C1; the change stores no data | none |
| evidence | A1, A2, A3, C1 against issue 1113 | none |
| cells | C1, C2 | none |
| undecided | the walkthrough; scripts/rust_check.py and earlier_rust.py read job names and results, not paths | none |
| unasked | C1, C2 | none |
| prior-art | no search, because adds is no | none |
| contradiction | C1, C2, K1 | none |

## Objections

None.

## Not yet specified

None.
