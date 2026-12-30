---
name: scan-workflows
mode: short
status: adopted
recall: done
---
# Exploration: scan-workflows

## Problem

Question: how does the project find a security fault in a workflow before the workflow reaches main?

Why: actionlint finds errors of syntax and of types. It does not find an action with no pinned commit, a stored credential or a permission that is too wide. Two Rust tests look for two of these faults, and they need a Rust build.

If nothing is done: only a reader of the pull request finds such a fault, and the two Rust tests stay.

- K1: the words of the requirement are those that the operator approved.
- K2: nobody edits release.yml by hand, because dist writes it.
- K3: no Rust test goes away in this change. The next change of issue 1131 removes them.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | the scan needs no network | the hook fails without a connection | tested | zizmor 1.33.1 with --offline on a copy of the workflows ran each audit that this change relies on | none: no choice is hard to undo |
| A2 | the checkouts of games.yml, release-start.yml and release-verify.yml work with no stored credential | a release or a game run stops | tested | the only git command that contacts the server after them is git ls-remote for a tag, in release:gate; an anonymous git ls-remote of the public repository gave the tags and exit code 0 | none: no choice is hard to undo |
| A3 | the planned settings leave no finding | the task fails on main | tested | a copy with the three edits, two inline comments and the settings file gave no finding and exit code 0 | none: no choice is hard to undo |
| A4 | the scan finds an action with no pinned commit | the next change removes a test with no replacement | tested | the same copy with checkout@v7 gave error[unpinned-uses] | none: no choice is hard to undo |
| A5 | zizmor finds .github/zizmor.yml by itself | the ignored findings come back | tested | the same copy without the file gave the findings of release.yml again | none: no choice is hard to undo |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | does the project use zizmor | yes, in the task lint:actions and as its own pull request | operator | no | yes | yes |
| C2 | what happens to the findings of the workflows of the project | three checkouts store no credential; two findings get an ignore comment and a reason in the workflow | operator | no | no | yes |
| C3 | what happens to the findings of release.yml | the settings file ignores three audits for the whole file, because line numbers move each time dist writes it | agent | no | no | no |
| C4 | which findings fail the task | each one, of any severity, as zizmor does by default | agent | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the change stores no name, key or format |
| adds | yes | zizmor is a new tool of the project |
| hard | no | one revert removes the tool and its settings |
| visible | yes | a commit that edits a workflow can fail with a finding |
| breaks | no | A2 shows that no later step needs the credential that goes away |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | find security faults in GitHub Actions workflows | adopt | zizmor in Context7: settings file, ignore rules, exit codes | https://github.com/zizmorcore/zizmor/blob/main/docs/usage.md https://github.com/zizmorcore/zizmor/blob/main/docs/configuration.md | MIT license, releases in active use, in the registry of mise, and the probe of A3 and A4 shows the behavior |

## Walkthrough

A contributor adds a step with uses: some/action@v2 to a workflow and commits. The hook before the commit runs lint:actions. actionlint passes, and then zizmor prints error[unpinned-uses] with the file and the line. The commit stops. The contributor pins the commit of the action and commits again. In CI, the job hooks runs the same task.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A5, C1 to C4 | none |
| old-data | the change stores no data | none |
| evidence | the probe copy, mise.toml release:gate, the approval of the operator for C1 and C2 | none |
| cells | C3 and C4, which one line of a file undoes | none |
| undecided | the walkthrough; C4 decides which findings stop a commit | none |
| unasked | C2, which the operator approved with the pull request | none |
| prior-art | P1 and its two pages | none |
| contradiction | K2 against C3; K3 against A4 | none |

## Objections

None.

## Not yet specified

None.
