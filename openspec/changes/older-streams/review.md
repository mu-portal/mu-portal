---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T18:49:37+00:00
head: 8129af624560bd50d509ac51ed2432aaea9dc3fe
round: 2
next_id: 23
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
| The streams of older lines follow the rules in use. | goal | The rules in use decide the streams of each line; A change of the rules judges each line again; A read inside a capture gives the same streams; An older line records no script error; A slow rule is off for the rest of the older lines; A change of the streams keeps what was read |
| The rules in use decide the streams of each line, also of each older line. After a change of the rules, the server judges the lines of the world again. | what-changes | The rules in use decide the streams of each line; A change of the rules judges each line again; A read inside a capture gives the same streams; An older line records no script error; A slow rule is off for the rest of the older lines; Each rule that matches applies; Each event carries its streams; A change of the streams keeps what was read |
| An open client reads its lines again at once after such a change, and each pane goes to its newest line. | what-changes | The first message names the version of the streams; Another version of the streams resets the client; A client resumes without a gap; A change of the streams is no loss; The event stream starts from a position; A change of the streams fills the panes again |
| BREAKING: The journal gets the format 5, and a backup gets the version 3. An older build cannot read them. An event no longer holds its streams. It holds metadata, which is a small table of texts for a fact that mu cannot find out again. | what-changes | An event holds metadata; An unknown key of the metadata stays; Each event of the file is chained by a hash; The journal file keeps each event across a restart; The check of a restart reads the journal file; Each world of the journal has an id; The reply of a hidden command goes to an internal stream; The move to the format 5 takes the streams out; The server moves an older journal file to the current format; A migration keeps a copy of the old file; The server reports a migration; The move of a file before the format 4 removes each prompt with no visible text; A move that removes a prompt gives the journal a new id; A move that loses another event fails; A restore reads a version 1 backup; A restore reads a version 2 backup; The header of a backup names the journal; An event line holds each field of the event; The repository defines the lines of a backup with a JSON Schema; A restored journal has the identity of its backup; A restore refuses a backup that fails its check; mu migrate lists and writes nothing; mu migrate --apply runs each pending migration; A span for a migration of the journal |
| A table beside the events holds the streams under the rules in use. It is no part of the hash chain and of a backup, because the server can build it again. | what-changes | Each event carries its streams; Each event of the file is chained by a hash; An event line holds each field of the event |
| BREAKING: A script can no longer change, drop or move a line from the game before the journal records it. This changes only the Rust interface, because the Lua scripts of a user never had this function. The hooks for the lines of the player stay. | what-changes | The journal holds each line as the game sent it; A hook can change a line from the player; A hook can refuse a line from the player; Only mu writes an internal stream; Each rule that matches applies |
| The new decision page "The path of a line" says where each kind of work on a line belongs: before the game, in the record, in the view, or in a reaction. | what-changes | none |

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
| 1 | plan | pass | 563196507096114e4d404321310b276b038e42b6 | a5b81ebe4a0041212f9ac9818ffdec98976170f1978823febdd1d2147fb039da | 64292d2e31ff | changes-requested | 22 | 0 | 0 | 0 |  |
| 2 | plan | check | 8129af624560bd50d509ac51ed2432aaea9dc3fe | 46f542ba7d3974c6d5869416b7ccb73e276b741631b92ece2e836527b9888df2 | 771e10f40f6f | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/line-rules/spec.md","Requirement: A change of the rules judges each line again"],"WHEN a reload changes the line rules of a world, the server SHALL turn each rule on again and SHALL judge each line of the world by the new rules"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | A reload that renames a rule, or adds only a color, changes the line rules but keeps the fingerprint, so no pass runs. A rule that is off then stays off, and an open capture of a renamed rule is lost, because RuleState keys each capture by the name of its rule. |
| R-2 | 1 | 1 | blocker | in-change | next-change | ["artifact",["specs/journal-migration/spec.md","Requirement: The server moves an older journal file to the current format"],"The current format of a journal file SHALL be the format 5."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | pap-10: The delta of journal-migration leaves out the requirement `A journal file of a format that is too new stops the start`. Its one scenario refuses a file of the format 5 and names the format 4 as the format of the build, which is false after the change.; pap-9: The delta of journal-migration leaves out the requirement `A move names the count of the removed prompts`. Two of its scenarios expect `format 4` as the new format in the line about the move, and after the change the line names the format 5. |
| R-3 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The new decision page \\"The path of a line\\" says where each kind of work on a line belongs"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No read check carries the new decision page "The path of a line". Task 9.1 only says to read the page against the code, and its one read check is about guides/configuration.md. |
| R-4 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The first message names the version of the streams"],"WHEN the version changes, the server SHALL end each open stream after a message that names the new version."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | While the guard of D7 holds the announcement back, a new stream gets the new version in its Hello and still sees the old one in the watch channel. The two differ, so the stream names the old version and ends. The client opens again with no wait, and this repeats until the guard drops. |
| R-5 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The first message names the version of the streams"],"Any other change of the configuration SHALL keep the version, and so SHALL a restart of the server."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  | severity? should-fix 0.68 | pap-5: The fingerprint holds match_kib, so a change of only match_kib gives a new version of the streams. The requirement gives a new version only for a change of the rules and for a world that joins or leaves, and says that any other change keeps it. A world with no rule that decides a stream also gets a new version, though no stream can change.; ped-9: The spec and D4 disagree on `match_kib`. The spec lets only a change of the rules, or of the listed worlds, give another version, and D4 puts `match_kib` into the fingerprint, so its change does too. The planned fingerprint tests change only fields of a rule, so neither answer has a test. |
| R-6 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/device-presence/spec.md","Requirement: A change of the streams keeps what was read"],"the server SHALL set the position of each stream of that world to the number of its last line that was read before the change, if the position is lower"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D8 raises a position only from the lines whose streams changed, but the requirement sets each stream of the world to its last read line. With main at 50, no position for pages, the unchanged line 45 in pages and main, and line 40 that moves to pages, the requirement gives pages 45 and D8 gives 40. |
| R-7 | 1 | 1 | blocker | in-change | next-change | ["artifact",["proposal.md","What Changes"],"The journal gets the format 5, and a backup gets the version 3."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  | severity? should-fix 0.62 | The format 5 changes what mu doctor reports, but no delta spec modifies installation-doctor. After the archive, that spec still says that a file of the format 4 is current, that the format 5 is a later format, and that --fix gives the format 4. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The session judges the older lines"],"`MatchGuard::judge_quietly` gives them with no text of a line."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | pap-4: D5 says that MatchGuard::judge_quietly keeps the text of a line out of the errors. It covers only the errors of a match. The error of a bad name comes from RuleState::apply, and its text holds the name that the capture took from the line, so the warning can hold a part of the line.; ped-2: A warning about a bad name holds text of the line. `judge_quietly` removes only the text of a panic, but the bad-name error of the rules prints the name that the capture of the line gave. The planned scenario looks for `hi` and `yo` only, so it passes while the log holds `chan-role.play`.; pfi-6: The named reuse does not fit: `RuleState::route` calls `MatchGuard::judge`, not `judge_quietly`, and its bad-name error quotes the capture from the line. So the pass cannot get warnings with no line text from the two named pieces as they are. |
| R-9 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D9: The client reads again with no loss"],"The rest of the state stays, because the numbers of the events still mean the same events."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D9 keeps the rest of the client state because the numbers still mean the same events, but the unseen lines in sight.rs are grouped by their streams. For the same journal, follow_journal keeps the groups of the old streams. If another client reads a moved line in its new stream, the old group is not covered, so this client keeps the mark of the world. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D7: The version of the streams reaches each reader"],"If the version differs from the one of its `Hello`, the stream sends the message and ends."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | A stream that opens while D7 holds the announcement back has the new version in its Hello and the old one in the watch channel. D7 then ends it with a message that names the old version, and the client opens again with no wait, so it loops until the reload or the release ends. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","6. The judgement of the older lines"],"Verify with `cargo nextest run -p mu-core -p mu-cli --locked -E 'test(/hidden_reply\|of_a_reply\|a_reply_of_a_world\|internal_stream\|typed_reply/)'`"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | The command of task 6.5 runs only `mu-core` and `mu-cli`, so it does not run the client scenarios of its requirement. The tests of the `*` mark and of the missing notice are in `mu-tui`. The task can pass with the wildcard and the exact-name scenarios broken. |
| R-12 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The fingerprint of the rules"],"A rule with only a color or `ic` is not in it, and a name is not in it."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | A reload that changes a rule but not the fingerprint has no planned effect on the open capture. The session keys a capture by the name of its rule, so a new name of the rule loses the capture, no pass repairs it, and the next line gets `main`. A new color today resets every capture through `same_tables`. |
| R-13 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D5: The session judges the older lines"],"It resets the captures at each `Connected` and `Disconnected` event."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No test has a connect or a disconnect between the slow match and the end of the pass. The pass resets the captures at these events, and the one reset of `RuleState` also turns each rule on and forgets the reported errors. So a slow rule can run again in each old session and log a warning each time, and the planned test passes. |
| R-14 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: A settle step ends each change of the worlds"],"Then it clears each world that has a row in `stream_rules` and is not listed."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | The settle step clears the streams of a world that left the configuration, and the design does not give these changes to the observer. A read line of `pages` then goes to `main` with no raise. If the world joins again with a rule for another stream, that line becomes unread. |
| R-15 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D12: The version 3 of a backup"],"the release judges each world"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No planned test proves the pass at the release after a restore. The restore scenarios expect `main` with no rule that names the line, so they also pass if the release judges nothing and each restored line stays in `main`. |
| R-16 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/event-journal/spec.md","Requirement: The first message names the version of the streams"],"So SHALL a world that joins or leaves the configuration, if the journal holds a line of it."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | No scenario and no task tests the version of the streams when a world joins or leaves the configuration. Both sides of the condition need a test: a world with a line gives a new version, and a world with no line keeps it. The hard case is a world whose lines all stay in `main`, because no row changes there. |
| R-17 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D1: The event holds metadata, and no streams"],"holds a `BTreeMap<String, String>`. Its constructor checks the form of each key, the 64 characters of a key and the 4096 bytes"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | Nothing refuses a repeated key of the metadata. The checked constructor gets a `BTreeMap`, and serde fills it from a JSON object by keeping the last value. So a version 3 backup line with one key two times restores with one value cut, if the hash matches the last value. |
| R-18 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","Reuse"],"The step of the migration follows the step to the format 4 in `crates/mu-core/src/journal/migrate.rs`."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D11 and D12 plan a move to the chain V3 and do not name `Rekey`, the one type that moves a chain for both the migration and the restore. Reuse names the step to the format 4, which changes no table. The closest step is the one to the format 2. |
| R-19 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D11: The migration to the format 5"],"A line with the one stream `__player_names` gets `mu.reply`."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | The rule that turns old streams into metadata is planned in the migration (D11, its rows and its digest) and again in the restore of the versions 1 and 2 (D12), with no one function named. The spec requires the two to agree. |
| R-20 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The session judges the older lines"],"It resets the captures at each `Connected` and `Disconnected` event. It skips an event that is no line, and a line with `mu.reply`."] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D5 writes the rule for what a journal event does to the captures twice: the live session resets in `open` and `down`, and the pass resets and skips on event kinds and `mu.reply` itself. The 1 million line example would need a third loop. |
| R-21 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D8: The presence raises positions before the commit"],"For the person and each device, it finds the highest changed line that was read by the old streams"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D8 writes a second copy, in `mu-server`, of the rule that says whether a line was read. `Person::read` in `mu-model` holds it, and `mu-server` does not depend on `mu-model`. The Reuse row names only `Inner::raise`. |
| R-22 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D4: The fingerprint of the rules"],"and each rule that can change a stream, in the order of the check"] | fixed | 9936c2bd6764c1e656868529ca21be2f8692d1a7 | 1 |  |  | D4 selects the rules of the fingerprint itself and does not name `Rules::deciding`, which already selects, for styles and IC lines, each rule with an action and each `stop` rule before the last one. A `stop` rule after the last stream rule can change no stream. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/older-streams/.openspec.yaml | 2781f74400c366dd94157929b627d95172854480 |  |
| openspec/changes/older-streams/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |  |
| openspec/changes/older-streams/design.md | cef8ebaafe7da7b1afebdb1d53ed68876b0e3770 |  |
| openspec/changes/older-streams/explore.md | 6db893e734864ba1f0356e336cc4a5e8d7aed751 |  |
| openspec/changes/older-streams/proposal.md | e0f97ee15f30206ac7b21aeb38a7102ec102dea9 |  |
| openspec/changes/older-streams/specs/client-connection/spec.md | e031543f9fe1498760f7d688eb258fdbed88c4dc |  |
| openspec/changes/older-streams/specs/client-model/spec.md | a5f6f5ea3470a6d89db2abc82adb02af823616a0 |  |
| openspec/changes/older-streams/specs/data-migration/spec.md | c7b09a759fa5c36f973d4b79874e9a656c8e15e1 |  |
| openspec/changes/older-streams/specs/device-presence/spec.md | 93de1d0de20c54adbd59f2c03dc6fe1ee6f1efa5 |  |
| openspec/changes/older-streams/specs/event-journal/spec.md | de8d89a39b901ccf7b465b459b4b5ab069045fdd |  |
| openspec/changes/older-streams/specs/installation-doctor/spec.md | 77b7b4dd6992dd9cd05325512379ba85432228bd |  |
| openspec/changes/older-streams/specs/journal-backup/spec.md | b00dfe248d50d55f0cec4f5a9c676d05df0310fa |  |
| openspec/changes/older-streams/specs/journal-migration/spec.md | 1621d3182e1b12ae6d1a926867f969f5995f8191 |  |
| openspec/changes/older-streams/specs/line-rules/spec.md | e572b66f237a0b095a4686fbdda0e7df9c8cc524 |  |
| openspec/changes/older-streams/specs/player-names/spec.md | e356d2d46fdf5f632d8c8b6d29811de166aeff02 |  |
| openspec/changes/older-streams/specs/telemetry/spec.md | 95f1cc3be9dcb1a10107e4b7831cb1b20d05995b |  |
| openspec/changes/older-streams/specs/world-sessions/spec.md | ddca90731e221d4aba47d57537419ef44c50e147 |  |
| openspec/changes/older-streams/tasks.md | sha256:ee0c0eca1ae192673386fbaa507ea4ff5debd28ad6bbfb9b97ed20c5dd5904d4 |  |
