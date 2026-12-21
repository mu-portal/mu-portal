---
verdict: approve
phase: plan
reviewed_at: 2026-12-21T15:39:20+00:00
head: 361c648f0d3ba0342f6ca5b5c9447454f0a013e5
round: 3
next_id: 17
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
| The panes should pick up a highlight | goal | Arrange mode frames each pane; Arrange mode dims the text of the panes; Arrange mode has theme parts |
| ideally with their letter centered and in a bold noticable color | goal | The mark of a pane shows in its center; Arrange mode marks each block; The built-in styles of the arrange parts; An arrange part adds to the style under it |
| Leverage colors for visual separation | goal | Each pane of arrange mode has a color; Arrange mode has theme parts; The built-in styles of the arrange parts |
| keep movements off the arrows and use vim keys | goal | The default keys of arrange mode; The default marks skip the movement letters; A movement key moves a picked block past its neighbor; The marks and the last row show the keys of the arrange keymap |
| set directional 'touch points' for mouse use around the the borders | goal | A picked block shows arrows on each pane; A picked block shows a stack point on each other pane; A click on a touch point moves the picked block; The touch point under the mouse lights; A click in arrange mode picks a block; Arrange mode moves a block with a drag |
| In arrange mode, each pane shows a frame in a color of its own, the text of the pane dims, and the mark of the pane shows in its center. | what-changes | Arrange mode frames each pane; Arrange mode dims the text of the panes; The mark of a pane shows in its center; Arrange mode marks each block; A stack shows the mark of each block in its title row; An arrange part adds to the style under it |
| If the pane has the room, the mark is a large letter of 8 by 4 cells. A smaller pane shows a bold reversed badge. | what-changes | The mark of a pane shows in its center; A stack shows the mark of each block in its title row; The built-in styles of the arrange parts |
| Six new theme parts give the colors of the panes. If another color is free, a pane never has the color of a pane that touches it. | what-changes | Each pane of arrange mode has a color; Arrange mode has theme parts; The built-in styles of the arrange parts |
| The picked pane has a heavy frame and a reversed mark. The second block has a double frame. | what-changes | Arrange mode frames each pane; The mark of a pane shows in its center; The built-in styles of the arrange parts; An arrange part adds to the style under it |
| The keys `h`, `j`, `k` and `l` move a block. The arrow keys stay bound to the same entries as a second key. | what-changes | The default keys of arrange mode; The marks and the last row show the keys of the arrange keymap |
| The marks skip the letters `h`, `j`, `k` and `l`. The 22 other letters are the default marks. A layout holds at most 14 blocks, so each block has a mark. | what-changes | The default marks skip the movement letters; The marks and the last row show the keys of the arrange keymap; The default keys of arrange mode |
| With one block picked, a movement key moves that block past its neighbor on that side. With a second block picked, it places the first block on that side of the second, as before. | what-changes | A movement key moves a picked block past its neighbor; A new block needs a second block; The default keys of arrange mode |
| A click picks a block. After a pick, each pane shows touch points: an arrow on each side and a stack point. A click on one moves or stacks the picked block. | what-changes | A click in arrange mode picks a block; A picked block shows arrows on each pane; A picked block shows a stack point on each other pane; A click on a touch point moves the picked block; The touch point under the mouse lights; Arrange mode moves a block with a drag |
| A border moves in arrange mode, as it does outside the mode. The change is one step of the undo list of the mode. | what-changes | A border moves in arrange mode; Arrange mode moves a block with a drag |
| A click on a part of the last row runs the entry of that part. | what-changes | A click on the last row runs its entry |
| The last row has a style, a shorter text, and a part for undo. It fits a screen of 80 columns, and it drops parts on a narrower screen. | what-changes | The last row of arrange mode names the state and its keys; The last row shows the undo, the list of blocks and a refused change; The last row of arrange mode fits the screen; The last row names a pick slot with no key; A wheel step names a mark or a part that has no key; The marks and the last row show the keys of the arrange keymap; An arrange part adds to the style under it |
| If a drag of a border is on at the start of the mode, the drag ends first, as a release ends it. | what-changes | The start of arrange mode ends a drag of a border |
| A `[keys.arrange]` table that leaves no key to leave the mode is refused, and the mode uses its default keys. | what-changes | An arrange keymap with no key to leave the mode is refused |
| The crate `tui-big-text` draws the large letter. | what-changes | The mark of a pane shows in its center |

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
| 1 | plan | pass | 5154dc6f8fc13bec54a18f5e59eaa043073e6f69 | 190316b87bf55a558cfc57a6aa1091e5a47cd190af9fa841cdabb9486d144f1a | 0500a2e54622 | changes-requested | 16 | 0 | 0 | 0 |  |
| 2 | plan | check | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | bc2377e733d025ec33b7a068159d86df162b874922bbec720c07badb0d5e229e | 97b943bad38b | approve | 0 | 0 | 0 | 0 |  |
| 3 | plan | check | 361c648f0d3ba0342f6ca5b5c9447454f0a013e5 | 1e53df461d683204df69e6e416620ace075dcdf1d5449183c5dc36ddab94ebad | 97b943bad38b | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode dims the text of the panes"],"The cells of a frame, of a mark and of a touch point SHALL NOT have that style."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | D11 adds arrange-content (dim) to each cell of a pane before it draws the frames, the marks and the points, and a ratatui style only adds modifiers, so those cells stay dim against the requirement. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: A click in arrange mode picks a block"],"A click on the mark or the name of a block in a title row SHALL pick that block."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  | severity? blocker 0.72 | pap-2: D7 ends every press on a border as a resize, but a title row below another pane is a border press, so a click on a name in that title row never picks its block, against C12 and the requirement.; ped-8: A press on a title row below a rule is a press on a border, because it moves the rule above it. D7 ends a press on a border as a resize, so a still click on a name in that title row picks nothing. The only planned test, a_click_on_a_name_of_a_stack, uses a stack in row 1, which has no border above it. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["tasks.md","8. The borders in the mode"],"Make `start_arrange` of `crates/mu-tui/src/model/edits.rs` end a drag of a border with the code of a release"] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | Task 8.2 and I6 put the end of the drag in Edits::start_arrange, which cannot save; Model::start_arrange calls begin_edit first, which reuses the open drag edit, so no save happens and Esc returns the old size. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I9: The last row is never wider than the screen."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | I9 says the last row is never wider than the screen, but a label with a block id of up to 64 characters, or the floor that Not covered lists, makes the kept parts wider than the screen. The property test the_last_row_fits_each_width has no stated domain: if it reads the Buffer it always passes, because the buffer clips; if it reads the Overlay over all ids it fails. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The last row of arrange mode fits the screen"],"IF the last row is wider than the screen, THEN the client SHALL drop whole parts until the row fits."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | No planned test puts the screen width equal to the width of the row. The row with no pick is 53 columns, and the tests use 40, 60 and 80 columns. So a fit that drops a part at exactly 53 columns passes every planned test, and so does a fit that drops too much, because I9 asserts only an upper bound. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode frames each pane"],"the client SHALL draw a frame over the outer cells of each pane that has at least 3 rows and 5 columns below its title row."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | A frame needs 3 rows below a title row, and a pane of text can have 2 rows. Every unframed pane in the planned tests has 1 row, so a check that frames a 2-row pane passes all of them. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The mark of a pane shows in its center"],"IF the pane has a frame, at least 6 rows, 8 columns for each character of the mark and 4 more, and a mark of printable ASCII characters only, THEN the mark SHALL be large"] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | The large mark needs 6 rows and 8 columns per character plus 4. The planned tests use an output of 17 rows and 80 columns, or panes far below the limit. No test sits at 6 rows or 12 columns, or one under them, though a pane can have 10 columns. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A border moves in arrange mode"],"IF the mode ends during the drag, THEN the drag SHALL end too, and a later report of the mouse SHALL change nothing."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | Esc ends the mode through take_arrange, which leaves the drag of a border in Edits. The only planned test of a mode that ends during a drag is enter_during_a_drag, and esc_restores_the_size runs after the release. If Esc during a drag keeps the drag, the next report moves the border again, and the release outside the mode saves it. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: Each pane of arrange mode has a color"],"a pane SHALL take the part of its turn: 1 to 6, then 1 again."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | The search for the next free part has to wrap from arrange-pane-6 back to arrange-pane-1. In every planned color test the search starts at part 1, so it never passes 6. An off-by-one in the wrap could index a seventh part or skip part 1, and no planned test would catch it. |
| R-10 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"I4: A pick slot is a number from 1 to `PICK_SLOTS`."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | I4 limits Slot to the range 1 to PICK_SLOTS, but its test only compares PICK_SLOTS with the count of the pick entries. No task checks a Slot of 0 or of PICK_SLOTS + 1, so a constructor that accepts 0 passes the test. That brings back the bug of #275, where saturating_sub maps slot 0 to block 1. |
| R-11 | 1 | 1 | should-fix | in-change | next-change | ["path","crates/mu-cli/tests/workspace_boundary.rs",178] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  | severity? blocker 0.75 | The crate dependency allowlist is the source of the dependency rules, but no task adds tui-big-text to the mu-tui row, so the boundary test fails when the crate lands. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D3: One model of the overlay, for the draw and for the mouse"],"as `title_cells` and `click_title` do today in two files"] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | The rejected alternative of D3 cites title_cells and click_title as two copies of one geometry, but click_title reads title_cells of geometry.rs, as the Reuse section itself says. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Reuse"],"The frame uses the widget `Block` of ratatui, as the box of a modal does in `crates/mu-tui/src/modal.rs`."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | Reuse says the box of a modal uses Block in modal.rs, but modal.rs imports no widget; the bordered Block is in list_frame of view.rs. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D8: A border in the mode, and the start of the mode during a drag"],"The end of the mode, by `arrange-save`, by `arrange-cancel` or by a new configuration, drops a drag that is on."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | D8 says a new configuration ends the mode, but configure only rebuilds the keymaps and the theme; the other ends of the mode go through Edits::end, which already drops a drag. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"Test: `a_click_on_each_shown_point_acts_on_it` in `crates/mu-tui/tests/arrange.rs`."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  |  | I1 is a claim over every screen size and pick, but its test only enumerates the built-in layouts at fixed sizes. The geometry of the points moves with the size: the middle of a side, the center of a badge and the room for a stack point. |
| R-16 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: A click on a touch point moves the picked block"],"WHEN the user clicks an arrow or a stack point, or a cell beside it in its row inside its pane, the client SHALL change the layout."] | fixed | 354cefc479a6d9db2463b5975e926a4e0cacaf89 | 1 |  | severity? should-fix 0.63 | Hit cells of two touch points can overlap. Take a framed pane of 3 rows and 10 columns: the badge is in columns 4 to 6 of row 2 and ◆ is in column 8, while ▶ is in column 10 of row 2. Column 9 is then a hit cell of both. No scenario and no entry of Not covered says which one acts, and the I1 test clicks only the cells of the points. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/arrange-mode/.openspec.yaml | 58d5fe17c60c88c195f2d80f0d2937e801450aeb |  |
| openspec/changes/arrange-mode/clarify.md | c6ac4cf45f91b3518b16afdde15f0b8bc6ca64f0 |  |
| openspec/changes/arrange-mode/design.md | 62fc2f3a196abf72f8df21a3bade438f236e417d |  |
| openspec/changes/arrange-mode/explore.md | c49fee5516267f0a67c861f231a82dfe187c18ef |  |
| openspec/changes/arrange-mode/proposal.md | 3eb0006e0bf1cd18d30ab0f0cca5de37c83eedf0 |  |
| openspec/changes/arrange-mode/specs/client-config/spec.md | 97c13b24fb15a6c1ccd6a1e3f514c33f0511cfb8 |  |
| openspec/changes/arrange-mode/specs/client-theme/spec.md | d6594a843b06289e89bbc130986f0b23f02f85f9 |  |
| openspec/changes/arrange-mode/specs/layout-editing/spec.md | ac6b921c9a7cd48b1ae334ec8f8f2cd752181b6b |  |
| openspec/changes/arrange-mode/tasks.md | sha256:6b96e5d659fbad379b34ace90c34d21cdc6233c2e934e8fdad53664020c394df |  |
