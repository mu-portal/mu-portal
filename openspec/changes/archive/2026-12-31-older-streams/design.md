# Design

## Context

- The streams of a line come from `RuleState::route` in `crates/mu-core/src/rules.rs` when the session gets the line. The journal file stores them in the column `streams`, and the hash of the event covers them.
- A read, a search, a subscription and a backup take the streams from the stored event. The clients put a line into a pane by the streams of its event.
- One session task for each world appends all events of that world. The session holds the captures of the rules and the guard that turns a slow rule off.
- The journal file is an SQLite file of the format 4. `rusqlite_migration` moves an older file, and a copy of the old file stays.
- The decision page "The path of a line" gives the model: the record holds the line as the game sent it, and the streams are a view. Each decision below follows it.

## Goals / Non-Goals

**Goals:**

- The streams of each line are what the rules in use give, for a replay, a live event and a search.
- A read costs no match of a rule, whatever its start.
- The stored event holds only what mu cannot find out again.

**Non-Goals:**

- A view that hides or rewrites a line, and each reaction.
- Metadata of a script, and metadata in the messages for the clients.
- Downgrade of a journal file.

## Decisions

### D1: The event holds metadata, and no streams

`Metadata` in `crates/mu-core/src/metadata.rs` holds a `BTreeMap<String, String>`. Its constructor checks the form of each key, the 64 characters of a key and the 4096 bytes of all keys and values. It refuses, and it never cuts. A second constructor gives `mu.reply` = `player_names`, and no other code of mu writes a key that starts with `mu.`. A restore and a read of the file use the checked constructor, through a deserializer that refuses a key that is there two times. The constructor accepts an unknown key with the prefix `mu.`, because a later build can write one.

`NewEvent` and `Event` get the field `metadata`. `Event.streams` stays, but a read fills it: `mu.reply` = `player_names` gives `__player_names`, else the row of D3 gives the streams, else the event has `main`. So the messages for the clients do not change. An event with another value of `mu.reply` has `main`, and no rule judges it. One function in the same file gives the metadata of old streams. The migration, its comparison and the restore of an older backup call it.

The alternative was a column `reply` with a truth value. The owner chose metadata, so the next fact needs no new format.

### D2: The format 5 and the chain V3

The table `events` gets the column `metadata`, a JSON object as text or NULL, in the place of `streams`. `Chain::V3` has the genesis tag `mu-journal-v3`. The hash covers the count of the keys and then each key and each value in the order of the bytes, each with its length before it. So two different tables never give the same bytes. The hash covers no stream. `serde_json` reads and writes the column, and `mu-core` depends on it for that.

### D3: A table beside the events holds the streams

Two tables join the file, outside of the chain and of the backup, as `line_index` is:

- `line_streams(seq INTEGER PRIMARY KEY, streams TEXT NOT NULL)` has a row only for a line whose streams are not exactly `main`.
- `stream_rules(world_key BLOB PRIMARY KEY, rules BLOB NOT NULL)` has the fingerprint of the rules that built the rows of a world. A world with no row has no rules, and each of its lines has `main`.

The row `streams_version` of `meta` holds a ULID, the version of the streams. `MemoryJournal` holds the same three things in memory.

`append` gets the streams in `NewEvent`, and writes them with the event in one transaction. `Journal` gets three functions. `set_streams(world, change)` writes the rows that differ and the fingerprint in one transaction, and a new version if the world holds a line of the game. `stream_rules(world)` gives the fingerprint, or none. `stream_versions()` gives the channel of D7. Each read joins `line_streams`. `Opened` gives the version under the lock of the read.

The alternative was a match at each read. A read that starts inside a capture then has to go back to the start of the capture, which has no limit, and a search pays the match again at each call.

### D4: The fingerprint of the rules

The fingerprint is a SHA-256 over a number for the version of the judgement, `match_kib`, and the rules that `Rules::deciding` gives for the stream templates, in the order of the check. Of each rule it has the `pattern`, `until`, `lines`, stream templates and `stop`, each with its length before it. A rule with only a color or `ic` is not in it, a `stop` after the last rule with a stream is not in it, and a name is not in it. If no rule has a stream, the fingerprint does not have `match_kib`. If the code that judges a line changes its results, the author raises the number. Review alone enforces that.

### D5: The session judges the older lines

A pass over the older lines of a world runs in its session task, because no other task appends to that world. So no line comes between the pass and the next live line. The pass has its own judge: the rules, `match_kib` and a new `RuleState`.

1. It reads the world in pages of 1000 events with `Journal::read_world`, in `spawn_blocking`, and holds no lock between two pages.
2. It gives each event to `RuleState::take`, the one function that says what an event does to the captures. A `Disconnected` event ends each capture. A `Connected` event does so only if no `Disconnected` event came since the last `Connected` event, which means that a kill ended the server. A line with `mu.reply` and an event that is no line change nothing. Each other line gets its streams from `RuleState::route`. An end of the captures turns no rule on and forgets no reported error.
3. It collects the lines whose streams differ from the ones they have.
4. It gives these lines to the observer of D8, and then calls `Journal::set_streams`.
5. The session takes the new judge with its open capture, and turns each rule on again.

The live path calls `RuleState::take` for the same events, so a live line and a pass give the same streams. A live connect also turns each rule on again, as today.

A pass runs at the start of a session, after a replace with another fingerprint, and at the release after a restore. After a replace with an equal fingerprint and other rules, no pass runs. The session then moves each capture to the new name of its rule, by the place of the rule in the fingerprint, and turns each rule on again. No pass runs if the new fingerprint is equal to the stored one and to the one of the judge in use. So an equal stored fingerprint gives no pass at the start. If the journal fails, the session keeps its old judge, the log gets an error, and the reload reports a notice. The settle step of D6 tells each failure one time. It compares the stored fingerprint again at each call, so the next change of the worlds tries again. After a failed pass, the stored fingerprint can be another one than the one of the judge in use. The session then stores a fingerprint that no rules have before it records its next event. So a later start with either set of rules judges the lines again.

The slow guard of a pass is `MatchGuard` with its limit of 250 ms. A rule that it turns off stays off to the end of the pass, and step 5 turns it on. The pass writes one log warning for each rule. It builds the warning from the world, the name of the rule and the `ErrorKind`, and never from `RuleError::text`, because the text of a bad name comes from the line.

### D6: A settle step ends each change of the worlds

`Portal::settle_streams` waits until each listed session finished its pass. Then it clears each world that has a row in `stream_rules` and is not listed. It gives the cleared lines to the observer of D8 before the commit, as a pass does. If the world still has a session, that session clears it and goes on with no rules. The store calls it at the end of a reload, an add, a remove and a rename, and `serve` calls it before the listener serves.

A rename takes the world out and adds it again under its new name. The world keeps its id, and the settle step comes after the add. So its rows and its fingerprint stay, and a rename judges no line. If a rename fails and leaves the world out, the settle step clears it as any other world.

### D7: The version of the streams reaches each reader

`set_streams` gives a new version if the world holds a line. The journal has a watch channel with the version. A guard on it holds the announcement back during one change of the store and during the release of a restore, so a reload of many worlds resets a client one time. If a caller has no guard, each commit announces at once.

`Hello` gets `streams_version = 5`, from the same lock as the first page. `SubscribeResponse` gets the arm `streams_changed = 3` with the new version. The stream of a subscriber marks the value of the watch channel as seen before it reads the first page, and it looks at the channel before its next event. Only an announcement after that mark counts. If its version differs from the one of the `Hello`, the stream sends the message and ends. So a stream that opens while the guard holds an announcement back does not end for the older version in the channel. An older client ignores the unknown arm, sees the end, and connects again.

### D8: The presence raises positions before the commit

`mu-core` gets the trait `StreamObserver` with one function: the world id and the changed lines, each with its number, its old streams and its new streams. `mu-server` implements it for `Presence`. For the person and each device, it finds the highest changed line that was read by the old streams, for each new stream, and raises the position with `Inner::raise`. It compares each line with the positions from before the change, and it never lowers one. The rule that says whether a line was read moves from `Person::read` of `mu-model` into `read_up_to` of `crates/mu-config/src/stream.rs`, and both crates call it. The positions go up before the commit, so no reader sees new streams with old positions.

After the start, the old streams are the rows of the file, so a change of the rules while the server was stopped has the same effect.

### D9: The client reads again with no loss

`Position` and `Cursor` in `crates/mu-client/src/events.rs` hold the version of the streams. A `Hello` resumes only with the same journal, the same version and enough events. At the message `streams_changed`, the client opens the stream again from event 1 with no wait and counts no loss. `ClientEvent::Reset` gets the field `cause`, which is `Journal` or `Streams`, and the field `streams_version`, because a client builds a `Position` from the event.

For the cause `Streams`, `on_client` in `crates/mu-model/src/server.rs` clears and fills the panes of the worlds with the steps of today. It does not end an edit of the layout, it returns no waiting text, and it adds no notice. The lines of the client itself stay in the panes, before the lines of the journal. `Snapshot.loads` counts only the loads that a Reset started, so arrange mode and an open modal stay. A drag of a border stays too, so `mouse_event` in `crates/mu-tui/src/update.rs` takes the release of the left button also during a load, before each other gate. That release keeps a border that moved. It is no click, and it drops no block of arrange mode. If the server goes away before the client opened the stream again, the client reports that loss, because the end of the older stream was none. `Sight` in `crates/mu-model/src/state/sight.rs` drops its entries for each world, because it keeps them by their streams, and the replay builds them again. Its visits, its kept marks and the positions stay. The rest of the state stays, because the numbers of the events still mean the same events.

### D10: The hook on a line from the game goes

`Hook::on_game_line`, `run_game_hooks`, `RuleState::hooked` and the streams of `HookAction::Change` go. No Lua script reached them. The hooks for a line of the player and for the anti-idle command stay.

### D11: The migration to the format 5

- Migration: one more step in `migrations_with` of `crates/mu-core/src/journal/migrate.rs`. The SQL of the step makes the new table `events_5` and the two tables beside it. The hook runs after the SQL in the same transaction. It copies each row with the chain V3, drops the old table and renames the new one to `events`. An error of the hook rolls all of it back. `Rekey` moves a chain to V3 for this step and for the restore of the versions 1 and 2. A line with the one stream `__player_names` gets `mu.reply`. Streams of a file that are not `main` become rows of `line_streams`, and each world gets a row in `stream_rules` with a value that no fingerprint has. So the first pass has the old streams for D8, and it judges each line.
- Library: `rusqlite_migration`, with `M::up_with_hook` as the older steps use it.
- Copy: the file `<file>.format-<n>` stays, as today.
- Test with old data: the files of the formats 1 to 4 in `crates/mu-cli/tests/fixtures/`.

The digest that compares the old file with the new one covers the id, the origin, the world, the kind, the source, the text, the time, the depth and the metadata that the old streams give. A file whose first event is not event 1 keeps its anchor hash.

### D12: The version 3 of a backup

The server writes the version 3 with `metadata` and no `streams`. A restore checks a line of the versions 1 and 2 with their chains, which cover the streams, and then writes the chain V3. A new file `journal-backup-v3.schema.json` holds the schema. `StoredEvent` of the API gets `metadata` and keeps `streams` for the older versions. A restore writes no row into `line_streams`, because it clears the positions, and the release judges each world.

### D13: What enforces each rule

Tests enforce each requirement. `journal::contract` tests the new functions of `Journal` for its two shipped implementations, `FileJournal` and `MemoryJournal`. The trait `StreamObserver` is at a seam between `mu-core` and `mu-server`. Its two shipped implementations are `Presence` and the unit type for a portal with no presence, and one contract test runs on both. Review alone enforces that a change of the judgement raises the number of D4.

### D14: Telemetry

A pass writes one log line at the level info with the world, the count of its lines, the count of the changed lines and the time. A pass that has nothing to do writes none. The pass runs no more than one time for each change of the rules, so a metric gives nothing that the log line does not give. The live path gets no span, because it runs for each line. The span of a migration names the format 5.

### D15: The model and the pages

The view `targetLinePath` and the pages of the proposal change with the code. The model already shows the state after the merge.

## Risks / Trade-offs

- [A world with a long history blocks its session during a pass] → The session reads nothing from the game in that time, and the bytes wait in the socket. The measured cost of a match is 1.05 to 7.0 microseconds for each line. The example measures a pass over 1 million lines, and the decision page gets the number.
- [The reload answers only after each pass] → That is what the requirement asks: a stream that starts after the reload uses the new rules.
- [A new version makes each client read the whole journal again] → D4 keeps the version for a change that cannot change a stream.
- [A rule moves most lines, so the table gets large] → It has one row for each line that is not only in `main`, and a commit writes only the rows that differ.
- [A crash between the raise and the write of the presence file] → The presence file is written about one second later. The raise is lost, as a report of a client is today.

## Migration Plan

The first start moves the file to the format 5 and keeps a copy. To go back, stop the server and put the copy `<file>.format-4` in the place of the file. The events after the move are then gone.

## Requirement map

| Requirement | Decision |
|---|---|
| An event holds metadata | D1, D2 |
| An unknown key of the metadata stays | D1, D2, D12 |
| The first message names the version of the streams | D4, D6, D7 |
| Another version of the streams resets the client | D7, D9 |
| Each event carries its streams | D1, D3 |
| A client resumes without a gap | D7, D9 |
| Each event of the file is chained by a hash | D2 |
| The journal file keeps each event across a restart | D1, D3 |
| The check of a restart reads the journal file | D11 |
| Each world of the journal has an id | D3, D11 |
| The rules in use decide the streams of each line | D3, D5, D6 |
| A change of the rules judges each line again | D5 |
| A change that moves no line keeps each capture | D4, D5 |
| A read inside a capture gives the same streams | D3, D5 |
| An older line records no script error | D5 |
| A slow rule is off for the rest of the older lines | D5 |
| Only mu writes an internal stream | D1, D10 |
| Each rule that matches applies | D5, D10 |
| The journal holds each line as the game sent it | D1, D10 |
| A hook can change a line from the player | D10 |
| A hook can refuse a line from the player | D10 |
| The reply of a hidden command goes to an internal stream | D1, D5 |
| A change of the streams is no loss | D7, D9 |
| The event stream starts from a position | D7, D9 |
| A change of the streams fills the panes again | D9 |
| The load of a journal gives one change for its lines | D9 |
| An edit of the layout has one owner | D9 |
| The client takes back the texts that wait when the stream ends | D9 |
| The client draws the replay of the journal once | D9 |
| A catch-up ends an edit on the screen | D9 |
| A catch-up takes only a quit and its answer | D9 |
| A change of the streams keeps what was read | D5, D8 |
| The move to the format 5 takes the streams out | D11 |
| The server moves an older journal file to the current format | D11 |
| A migration keeps a copy of the old file | D11 |
| The server reports a migration | D11, D14 |
| The move of a file before the format 4 removes each prompt with no visible text | D11 |
| A move that removes a prompt gives the journal a new id | D11 |
| A move that loses another event fails | D11 |
| A move names the count of the removed prompts | D11 |
| A journal file of a later format stops the start | D11 |
| The check of the journal reports its migration state | D11 |
| mu doctor --fix runs each fix that it can | D11 |
| A restore reads a version 1 backup | D12 |
| A restore reads a version 2 backup | D12 |
| The header of a backup names the journal | D12 |
| An event line holds each field of the event | D12 |
| The repository defines the lines of a backup with a JSON Schema | D12 |
| A restored journal has the identity of its backup | D12 |
| A restore refuses a backup that fails its check | D1, D12 |
| An encrypted backup is an age file with the lines of a plain backup | D12 |
| mu migrate lists and writes nothing | D11 |
| mu migrate --apply runs each pending migration | D11 |
| A span for a migration of the journal | D14 |

## Reuse

- `crates/mu-core/src/metadata.rs` (new) follows the checked type `Streams` of `crates/mu-config/src/stream.rs`.
- The tables beside the events follow `line_index` in `crates/mu-core/src/journal/file.rs`, which the same transaction writes.
- The step of the migration follows `FORMAT_2`, `rekey_rows` and `Rekey` in `crates/mu-core/src/journal/migrate.rs`, because the step to the format 2 also writes a new chain.
- The fingerprint uses `Rules::deciding` of `crates/mu-core/src/rules.rs`, as the styles and the IC rules do.
- The pass uses `RuleState::route` of `crates/mu-core/src/rules.rs` and `MatchGuard` of `crates/mu-config/src/pattern.rs`.
- The wait for the sessions follows `Portal::settings_wait` in `crates/mu-core/src/portal.rs`.
- The settle step runs in the changes of `crates/mu-server/src/store.rs`, `crates/mu-server/src/store/worlds.rs` and `crates/mu-server/src/store/rename.rs`.
- The raise uses `Inner::raise` in `crates/mu-server/src/presence.rs`, and the read test of `crates/mu-model/src/state/sight.rs` moves to `crates/mu-config/src/stream.rs`.
- The version in the client follows the journal id in `crates/mu-client/src/events.rs`.
- The contract tests extend `crates/mu-core/src/journal/contract.rs`.
- `crates/mu-cli/schemas/journal-backup-v3.schema.json` (new) follows `crates/mu-cli/schemas/journal-backup-v2.schema.json`.
- The measurement extends `crates/mu-core/examples/ic_search_cost.rs`.

## Invariants

- I1: For the same rules, a live line and a pass give the same streams, if no match is slow. Enforced: `crates/mu-core/src/rules.rs`. Test: `a_pass_gives_the_streams_of_the_live_lines`, a property test over lines, connects and disconnects.
- I2: The streams of an event do not depend on the start of a read or of a search. Enforced: `crates/mu-core/src/journal.rs` and `crates/mu-core/src/journal/file.rs`. Test: `each_read_gives_the_same_streams`.
- I3: The rows of a world, its fingerprint and the version change together or not at all. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_failed_change_of_the_streams_changes_nothing`.
- I4: A change of the streams changes no event, no hash and no number. Enforced: `crates/mu-core/src/journal/file.rs`. Test: `a_change_of_the_streams_keeps_the_chain`.
- I5: A pass lowers no position. Enforced: `crates/mu-server/src/presence.rs`. Test: `a_change_of_the_streams_lowers_no_position`.
- I6: No stream of a subscriber goes on past a new version. Enforced: `crates/mu-server/src/service.rs`. Test: `a_new_version_ends_each_open_stream`.

- I7: A warning about an older line holds no text of the line. Enforced: `crates/mu-core/src/judge.rs`. Test: `a_bad_name_in_older_lines`.
- I8: Two different tables of metadata never give the same bytes for the hash. Enforced: `crates/mu-core/src/metadata.rs`. Test: `each_table_has_its_own_bytes`, a property test.

## Not covered

- A server that a kill ended during a capture. The journal then has no disconnect, so a later pass gives the lines of the next login screen to the capture until the next connect or the end of the capture. The live lines went by a new capture state. A disconnect that the journal could not record does the same.
- A commit that fails after the raise of the positions. The positions stay up, and the streams stay old. The next pass raises them to the same numbers.
- A person or a device with 256 streams in one world. The presence takes no more, so a line that moves into one more stream can show as unread.
- An unread line that moves into a stream with a newer read line counts as read. The owner accepted it.
- A rule that a slow match turned off on live lines. The lines after it keep `main` until the rules change.
- A search that runs during the commit of a pass can give lines of the old and of the new streams. The next search does not.
- A rule that a slow match turned off in a pass. The older lines that the rule did not reach stay as they are until the rules change, also after a restart. The owner accepted it.
- A restore whose pass fails. `mu journal restore` reports success, and only the log of the server has the error. The next `mu config reload` tries the pass again. The owner accepted it.
- A pattern that fails at the backtrack limit in less than 250 ms on each line. The guard does not turn it off, so a pass over many such lines takes long. The owner wants a follow-up issue for it.
- A person who can edit the journal file can change the table `line_streams`, and so hide a line. The hash chain does not cover that table, so the check of the start passes. The chain has no secret key, so that person can also change an event and compute the chain again. The owner accepted it.
- A change of the rules that moves very many lines. The server holds each moved line in memory and writes all of them in one transaction, and no other world records an event during the write. The write took 0.6 seconds for 1 million lines. The use of memory is not measured. The owner accepted it and wants a follow-up issue for it.
- A report of a read line that comes just after the raise of the positions. A line that moved can then stay unread until the person reads its new stream.
