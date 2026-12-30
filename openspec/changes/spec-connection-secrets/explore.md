---
name: spec-connection-secrets
mode: short
status: adopted
recall: done
---
# Exploration: spec-connection-secrets

## Problem

Question: Which requirements and scenarios of the six specs of issue #1110 do not match the merged code, and what do they have to say?

Why: Six follow-up issues changed code and left the spec text as it was. A reader of the specs gets a wrong answer.

If nothing is done: The next change builds on requirements that are not true.

- K1: No behavior changes. The code decides what is true. (Sean, 2026-12-30)
- K2: Each scenario stands alone, with its values. (Sean, 2026-12-30)
- K3: No spec text changes without a yes of Sean. (Sean, 2026-12-30)
- K4: No text about the password mask of #465. (Sean, 2026-12-29, engram ys1302jpzy)

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | The error of a connect still names the `op://` reference. | The draft text of #613 is true and goes into the change. | tested | `SecretError` in `crates/mu-core/src/secret.rs`, and a trial of the binary on 2026-12-30 | none: the code shows it |
| A2 | A `CHARSET` request with no answer stays open with no time limit. | The spec needs the limit. | tested | `request_charset` in `crates/mu-core/src/framer.rs` returns while `asked` is set | none: the code shows it |
| A3 | A reload prints the failed read on stderr with exit status 0, and says if the server tries again. | The new requirement of world-sessions is wrong. | tested | `reload` in `crates/mu-cli/src/config_verb.rs`, and a trial of the binary on 2026-12-30 | none: the code shows it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What happens to the draft of #613 that takes the reference out of the error? | It stays out, because the code names the reference. #613 stays open for it. | operator | no | no | yes |
| C2 | Does a `CHARSET` request with no answer get a time limit? | No. The code has none. | operator | no | no | yes |
| C3 | Which texts change? | The 29 rows of the table that the operator read on 2026-12-30, with no edit. | operator | no | no | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | Only spec texts and tests change |
| adds | no | The tests use the helpers that exist |
| hard | no | A later change can edit a spec text again |
| visible | no | mu does the same as before |
| breaks | no | No behavior changes |

## Not yet specified

None.
