---
verdict: approve
phase: plan
reviewed_at: 2026-12-24T18:07:45+00:00
head: cd776403da647f71968af43fbadf7e1448c1bb2f
round: 2
next_id: 13
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| A step of the mouse wheel over an output pane scrolls that pane. | goal | The wheel scrolls the pane under the pointer; Keys and the mouse scroll the pane |
| The scroll keys can scroll an output pane other than the pane of the world (#829). | goal | One output pane has the scroll keys; The entry scroll-next gives the scroll keys to the next output pane; The scroll keys stay with their block; Keys and the mouse scroll the pane; Keys scroll the pane to its ends |
| A step of the mouse wheel over an output pane scrolls that pane. | what-changes | The wheel scrolls the pane under the pointer; Keys and the mouse scroll the pane |
| A new command `scroll-next` gives the scroll keys to the next output pane. PageUp, PageDown, Alt+Home, Alt+End and each typed scroll command then move that pane. | what-changes | The entry scroll-next gives the scroll keys to the next output pane; One output pane has the scroll keys; The scroll keys stay with their block; Keys and the mouse scroll the pane; Keys scroll the pane to its ends; The default sequences of the panes |
| The title row shows which pane has the scroll keys. | what-changes | The title row shows the pane with the scroll keys; The scroll parts have a style; The built-in styles of the scroll parts |
| A pane that is scrolled back shows a mark when newer lines wait below. | what-changes | A scrolled pane marks the newer lines below; The scroll parts have a style; The built-in styles of the scroll parts |
| A typed scroll command, such as `/scroll-page-up`, has an effect. Today, Enter returns the pane to the bottom right after the command. | what-changes | A typed scroll command keeps the scroll position; Keys and the mouse scroll the pane |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | ce36fffb7c8086d4f07359cfe9fcdb372650d4de | fed7a45dbadcec71e6a4e5a75f292c65a5ffdc4e1b81d4958e403f30fdbef938 | 5d851e75b7ff | changes-requested | 12 | 0 | 0 | 0 |  |
| 2 | plan | check | cd776403da647f71968af43fbadf7e1448c1bb2f | d0976cae22bcad774fd12612ab44e33551e52531eb3b53172e04ea767affc6a5 | 4c36b4bbc18e | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The entry scroll-next gives the scroll keys to the next output pane"],"IF the layout has one output pane, THEN the entry SHALL change nothing."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | D3 and D4 do not say which placed pane is the pane of the world when `main` is behind another output of its stack, and each reading breaks a requirement. In a stack of `main` and `notices` with `notices` in front, `focused_pane` is the hidden pane of `main`. If the world pane is the one whose front block is the world block, as `is_world_pane` tests, Alt+S in a layout with this one output pane chooses `notices` and turns its title to reverse, so it does change something. If it is the stack that holds the world block, D4 sets the field to `None` there, the scroll keys move the hidden `main`, and no key can scroll `notices`. Invariant I2 is also false in this state, because the pane with the scroll keys is not on the screen. |
| R-2 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The wheel scrolls the pane under the pointer"],"Over each other cell, the client SHALL scroll the pane of the current world."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.88; severity? should-fix 0.77 | A wheel step over an output that got no line yet scrolls the pane of the world. The core makes the pane of an output other than the world's only at its first line, so `pane_of_block` gives None, `output_at` gives None, and D2 falls back to `focused_pane`. A `dm` pane before the first page is the common case. |
| R-3 | 1 | 1 | blocker | deviates-design | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: One output pane has the scroll keys"],"Each scroll entry that a key, a key sequence, a typed command or the list of commands runs SHALL scroll the pane that has the scroll keys."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.61; severity? should-fix 0.72 | When the chosen output got no line yet, PageUp and each other scroll entry move the pane of the world, while the title row shows the chosen name in reverse. `Model::scroll_pane` falls back to `focused_pane` when the block in front has no `PaneId`, but `scroll_place` still gives the chosen place. |
| R-4 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: scroll-next steps through the placed panes"],"in the order of `Solved::panes`, which is the order of the plan"] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | D4 says that the order of `Solved::panes` is the order of the plan, but the solver pushes the panes in the order of the tree. The order of the plan is the order of its lines, which `Layout::ids_of` gives and `editor_next` uses. With `output`, `output as chat right of main` and `output as dm right of main`, the plan order is main, chat, dm, and `Solved::panes` gives main, dm, chat. So Alt+S goes to `dm` first, against the order that the requirement states. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Invariants"],"I2: If the layout on the screen has an output, a pane on the screen has the scroll keys."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | I2 does not hold with the rule of D3. The pane of the world stays `main` when another output is in front of its stack, and the solver cuts the last panes when the screen has too little room. In both cases the default `focused_pane` is not on the screen. D3 also does not say if a stack with `main` behind `chat` is the pane of the world, so a choice of `chat` there can move the hidden `main`. The property test varies neither input. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/output-pane/spec.md","Requirement: A scrolled pane marks the newer lines below"],"the last cell of its scroll bar SHALL show `\\u2193`"] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | No task tests the mark on a scroll bar of zero rows. A pane with one row for lines gives that row to the unfinished line, so the bar has the height 0 while it still counts as shown. A write at the last cell of that bar goes to the row above, the title row, or underflows at row 0. A pane of text can have 2 rows with its title row, so a prompt in a small pane reaches this. |
| R-7 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The model holds the id of the chosen block"],"It gives `None` if no pane on the screen holds it, or if that pane is the pane of the world."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  |  | D3 puts a pane-of-the-world test in geometry::scroll_place, but view.rs already has is_world_pane for a placed pane. Neither D3 nor Reuse names it, so the plan allows a second copy of the rule. |
| R-8 | 1 | 1 | should-fix | deviates-design | drift | ["artifact",["design.md","D2: The wheel uses the lookup of the press"],"holds the lookup that `press_left` has now, and `press_left` calls it for an output"] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.93; severity? suggestion 0.64 | press_left still needs its own solved_now, pane_at and front for borders and editors. Calling output_at(column, row) for an output repeats that lookup, so it exists twice, against the goal of one function. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: scroll-next steps through the placed panes"],"It finds the pane that has the scroll keys and takes the next one, and after the last one the first."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | severity? should-fix 0.78 | D4 does not say where `scroll-next` starts when the pane that has the scroll keys is not in the list of the placed panes, such as a pane of the world that the screen cut. The pattern `editor_next` takes the place 0 then, so Alt+S skips the first output on the screen. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I1: A wheel step moves at most one pane, and never changes which pane has the scroll keys."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | severity? should-fix 0.78 | I1 says that a wheel step never changes which pane has the scroll keys. A layer can bind the wheel to `scroll-next`, and then the step changes it. The spec limits its rule to the six scroll entries, but I1 does not. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/terminal-client/spec.md","Requirement: A typed scroll command keeps the scroll position"],"WHEN the user presses Enter on a scroll command, only that command SHALL move a pane."] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | severity? should-fix 0.67 | The plan does not say what Enter does with a scroll command that the core refuses, such as `/scroll-top 3`. No entry runs, so D8 returns the pane of the world to the bottom, but the requirement reads as if only the command moves a pane. |
| R-12 | 1 | 1 | suggestion | deviates-design |  | ["artifact",["design.md","D7: The pane records its end when it leaves the bottom"],"After the render of the scroll bar, the pane writes `\\u2193` in the last cell of the bar"] | fixed | cd776403da647f71968af43fbadf7e1448c1bb2f | 1 |  | scope? in-change 0.93; severity? should-fix 0.72 | D7 writes the arrow into the buffer after the Scrollbar render. The ratatui Scrollbar that the pane already builds has an end symbol and an end style for the last cell of the bar, and D7 does not name them. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/pane-scroll/.openspec.yaml | 912f1ca80598fb926da0a0384c5476deee9c701c |  |
| openspec/changes/pane-scroll/clarify.md | ec4e33bf4b79fa3cdfbcc625c73726d789163a82 |  |
| openspec/changes/pane-scroll/design.md | 9fa4f8b46518ecff6c3ae3a765b90f26de687a43 |  |
| openspec/changes/pane-scroll/explore.md | 30544af5f51ed15f530f0e4eef19b5972b730d02 |  |
| openspec/changes/pane-scroll/proposal.md | 78d3f78ac373a252b2479e07452d8a558464ac16 |  |
| openspec/changes/pane-scroll/specs/client-theme/spec.md | 964d4f790ebb6f91e8e0afbb863836fa24a4a747 |  |
| openspec/changes/pane-scroll/specs/key-sequences/spec.md | d7c1bb5fb88678cd6405a0907dc9a81a20540cea |  |
| openspec/changes/pane-scroll/specs/output-pane/spec.md | a64efe72ae3de26f79e362579f4b49ba47403db0 |  |
| openspec/changes/pane-scroll/specs/terminal-client/spec.md | d231dbd3c6c2c38a52000b3ea55dc01e42d794f7 |  |
| openspec/changes/pane-scroll/tasks.md | sha256:cdf0f04fd7e13c680510bb22698f59eb648c3de4ef54d3d3360dcb2ae09561eb |  |
