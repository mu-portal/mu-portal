# Design

## Context

The server gives each client the same events, and it keeps no state about a client. The core in `mu-model` marks a world as unseen in `crates/mu-model/src/server.rs`, and a visit to the world clears the mark in `crates/mu-model/src/state/session.rs`. So each client has marks of its own, and a new client marks each world whose loaded lines count as news.

Since the changes api-listener and device-pairing, each service of the API needs one scope, and a caller over iroh is a paired device with a key, a name and a scope. A caller on the Unix socket is the owner and has no device. The first draft of this change is older than both.

This design says "current world" for the world in play. The glossary keeps "focus" for the place where the keys go. "Position" means the read position of one stream of one world: the number of an event. "Host record" means the record of a client on the Unix socket.

## Goals / Non-Goals

**Goals:**

- A line that the person saw on one client gives no mark on another one, and none after a restart.
- A line that nobody looked at keeps its mark, also if some client had it on its screen.
- The server knows for each device whether it is attached, when it was used, and its current world.
- An agent with the scope `read` cannot change what counts as seen for the person.
- A later change can add a surface name (#751), read the position of one device (#11) or follow a device, with no new kind of call.

**Non-Goals:**

- A count of unseen lines, and a mark inside a pane.
- A client that follows another one.
- Any use of the position of one device.

## Decisions

### D1: One state in memory, in the server

A new module `crates/mu-server/src/presence.rs` holds the state under one lock, as `crates/mu-server/src/devices/registry.rs` does for the connections. The state has these parts:

- each record by its key (D3), with the time of the last use, the current world and the positions of the device
- each open client: its record, the time of its last use and its current world
- the positions of the person
- the id of the journal, and a revision that goes up with each change

The memory is the truth while the server runs. The file (D5) is a copy for the next start, so a slow disk never delays a report. The state is in `mu-server` and not in `mu-core`, because no game session and no script needs it.

The record shows the values of the attached client that was used last. When a client leaves, the record takes the values of the next one. The time of the last use never goes back. The last client leaves its values in the record.

The alternative is one entry for each client in the API. The owner chose one record for each device. The open clients stay apart in memory, so #751 can show them later.

### D2: Three calls and one longer answer

| Call | Service | Scope | Form |
|---|---|---|---|
| `WatchPresence` | `ViewService` | `read` | One request, a stream of answers |
| `ReportPresence` | `PlayService` | `play` | A stream of requests, one answer at the end |
| `ForgetDevices` | `DeviceService` | host only | One request, one answer |
| `ListDevices`, which exists | `DeviceService` | host only | New fields of `Device` |

The policy decides by service, so `crates/mu-server/src/access/policy.cedar` does not change.

- `ReportPresenceRequest` holds `device`, `journal_id`, `used_ago_ms`, an optional `current_world`, and a list of positions with `world`, `stream` and `seq`. A message holds the whole state except the positions, and only the positions that changed since the message before. The first message of a call, and the first one with another journal id, holds each position that the client knows.
- `WatchPresenceResponse` holds `journal_id`, a flag `whole`, each record, and the positions of the person that changed. With `whole`, the reader drops the positions that it had. The first message is whole, and so is a message after a rename, a restore or another journal id. Each message holds every record that exists, so a reader sees that a record went. A record in this message has no key hash.
- `Device` gets `on_host`, `attached`, `last_used_ms` and `current_world`. The field `connected` goes, and its number is reserved.
- `ForgetDevicesRequest` holds exact names. The answer holds the names that went and the names that are attached now.

The stream of `WatchPresence` waits on a `tokio::sync::watch` channel that holds the revision, as `watch_stream` of `crates/mu-server/src/service.rs` does. Each position keeps the revision of its last change. A message holds what is newer than the message before. So a slow reader gets the last state and no backlog. The stream also waits for the next pairing, because a pairing can give a record another name and changes no revision. The server sends at most one message each second to one reader, except the first one and a whole one.

The alternative is a call for each report, with the open `WatchPresence` as the sign that a device is attached. A reading call would then change state, and an agent with the scope `read` would attach. A time limit in the place of an open call needs a clock on both sides and a report on a schedule, also from a phone that sleeps.

### D3: The key of a record

A record of a paired device has the hash of its key as the key. A host record has the device name that the client sends. The two kinds are apart in the state and in the file, so one name can have one record of each kind.

`Caller` in `crates/mu-server/src/access.rs` gets the key hash beside the name. The handler of `ReportPresence` reads the caller first. For a paired device it ignores the field `device`. For a caller on the host it checks the field with `DeviceName::new`, and a bad name ends the call with `invalid_argument`. This is the rule that #788 asks for: the identity comes from the connection and never from a request.

A record of a paired device stores no name. The name comes from the device file at each read. So a pairing with a new name keeps the record.

`revoke_device` removes the record directly after `Registry::revoke` removed the device from its file, and before the wait for the end of the connections. Both steps are in the first poll of the call, so the record also goes if the caller of the revoke leaves. The record takes its clients with it, so a later report on an open call changes nothing, and a new call finds no paired device. The guard of a call that ends later finds no record and makes none. If the same key pairs again before the removal or while the revoke waits, its record stays. The removal asks for the pairing under the lock of the presence, as the first report does. At the start, the server removes each record whose hash the device file does not hold. This repairs a crash between the two steps. If the device file does not open, the server removes nothing.

### D4: The life of a report call

`report_presence` waits for the first report, attaches the client, and then reads one report after the other. It ends when the client ends its stream, when the connection breaks, or when the server stops. A guard with `Drop` removes the client, as `Registered` in `crates/mu-server/src/devices/registry.rs` frees a connection. The same code runs for each kind of end, also when the web server drops the handler.

A client whose network died stays attached until iroh ends the connection after `SILENCE_MAX` of `crates/mu-identity/src/endpoint.rs`, 15 seconds. On the Unix socket the end comes at once.

The library sets no time limit for such a call, and the client gives none. `RestoreJournal` is the one call of this form today, on both kinds of transport.

A report with a value that the server cannot use does not end the call, because the client could not repair it and would open the call again without end. The server drops the value and takes the rest.

### D5: The file

The file is `<journal>.presence`, beside `<journal>.devices`. `device_file` in `crates/mu-cli/src/server.rs` becomes one function that takes the suffix, and gives the path of both files. `crates/mu-server/src/presence/store.rs` opens it with `private_file` of `mu-identity`, with a `Kind` of its own: the `application_id` is the bytes `mups`, which no other file of `mu` has, and `rusqlite_migration` runs one migration, the format 1.

```sql
CREATE TABLE IF NOT EXISTS journal (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    journal_id TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS records (
    kind TEXT NOT NULL,
    key TEXT NOT NULL,
    last_used_ms INTEGER NOT NULL,
    current_world TEXT,
    PRIMARY KEY (kind, key)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS positions (
    kind TEXT NOT NULL,
    key TEXT NOT NULL,
    world TEXT NOT NULL,
    stream TEXT NOT NULL,
    seq INTEGER NOT NULL,
    PRIMARY KEY (kind, key, world, stream)
) STRICT, WITHOUT ROWID;
```

`kind` is `host` with the device name, `paired` with the key hash in hex, or `person` with an empty key. Only `positions` holds `person`.

One task writes. It wakes at a change, waits up to one second, takes the changed rows under the lock, and writes them in one transaction on a blocking thread. It writes one more time at the stop of the server, after the last report call ended. After a failed write it warns one time, keeps the rows, and tries again at the next change. The next good write ends the state of the warning. If another process locks the file, a write waits 500 milliseconds for it, also a write that must open the file first. The open at the start waits 5 seconds, because the presence stays in memory if that open fails. The stop can wait for two writes, and `mu server stop` waits 5 seconds for the whole stop.

The server opens the file at the start if it exists, and makes it at the first report. An error of the open gives one warning with the path and a run in memory. The server never replaces the file, as with the device file. A journal in memory gives a presence in memory.

The alternative is a table of the journal. The journal has a hash chain, and each change of its format writes the whole file again. A lost presence costs only marks, so it does not belong into that file. The picture file replaces a damaged file, because each picture comes back from its host. A position does not come back, so this file keeps its bytes.

### D6: The rules of a position

- A report raises the position of its device and that of the person, and lowers none.
- The server drops a position for a world that `Portal` does not have, for a number past `Journal::last`, for another journal id than `Journal::journal_id`, for a bad stream name, and for a new stream past 256 streams of the world. The limit holds for the person and for each device.
- A rename moves the rows of the old id to the new id. It also changes the current world of each record and of each open client. The store refuses a rename to an id whose events the journal holds, so the new id has no rows in almost each case. A journal in memory forgets old events, so rows of the new id can be left there. The rename deletes them first, because the higher number of the two would hide lines that nobody saw.
- `rename_world` of `crates/mu-server/src/service.rs` gives the rename of the presence to the rename of the store, which runs in a task of its own. So both happen if the caller leaves. The store runs it after the journal took the new id and before the engine gets the world. Until then, the server drops a report about the new id, so the rename never lowers a position that a client just reported. A refused rename changes no presence. A crash between the two leaves the old id, and only marks come back.
- An age is a number with no sign, and the client reports 0 if its clock went back. The server subtracts with a lower limit of 0, the start of 1970.
- A removed world keeps its rows. The journal gives one number to each event of all worlds and never uses a number again, so an old row is lower than each new line. A later world with the same id is safe.
- At the start, and after `restore_journal`, the server compares the journal id. Another id drops each position. The same id drops each position past the last event, for an old copy of the journal file. The check at the start runs before `Portal::start`, because a session can record an event at once.

### D7: What the core counts as seen

A new module `crates/mu-model/src/state/sight.rs` holds this state. It gets four inputs from the client: the panes that show their newest row, the focus of the window, a use, and the rules of D11. The functions of `Core` are `shows(panes)`, `window_focus(has)` and `used()`. The scroll position stays in the client.

For each world, the core keeps one entry for each set of streams that a counted event had. A counted event is a line of the game, a prompt with visible text, a custom event, an echo of a script, or a lost connection, if an output of the client shows it. Prompts have entries of their own, because an output of several worlds shows none. An entry holds the numbers of its unseen events, the last event and the last event that is news. The world holds the last event that the person visited.

Looking happens when a line comes, when the visible panes change, when the window gets the focus, when a use comes, and when the rules change. If the rules allow it, the core takes each visible pane and each entry whose streams that pane shows. `route` of `crates/mu-model/src/state.rs` decides which pane shows a set of streams. For a tab of a stream, the stream must be in the set. A tab of persons shows no entry. Each of these entries then has no unseen event.

The position of a stream of a seen entry is the lowest first unseen number of all entries with this stream, minus 1. With no unseen event, it is the highest last number of these entries. The core does not report the number 0. The core computes these positions again when the positions of the person come, also when no pane counts at that moment. The line that held a position back can be one that another client showed. So a position never passes an unseen line that another output of this client shows. The core reports a position only if it went up.

The core keeps the last positions of the person with the id of their journal. The stream of the presence and the stream of the events do not wait for each other. So the positions can come before the journal, or between two lines of the load. The core uses them for the journal with the same id only, at three times: when they come, when the event stream gives the id of a journal, and when a line comes. A line that a position covers never counts as unseen. A position that is lower than the last event of an entry removes only the numbers up to it. So the first unseen event is always a real one, and the reported position is as high as it can be.

When the event stream gives another journal id, the core drops each entry, each position that it reported and each visit. So the next report starts from nothing, and lower numbers count again. A Reset with the same id keeps them. If the journal is an old copy, the core drops each entry, each reported position and each position of the person past its end. The new positions of the person come on another stream, so without this an old one could cover a new line.

When a world leaves the list of the worlds, the core drops its entries and the positions that it reported for it. Another world can get the id through a rename, and an old position would then hide unread lines of that world on each device. If the world had news, it keeps the mark until the next visit, because the core no longer knows which lines gave it.

If the clock of the client goes back, the core sets a last use that is in the future to the new time. So the idle time still ends.

A lost connection that no output shows has an entry that each visible pane of its world covers.

The core keeps at most 256 entries for each world. A new one past that takes the place of the entry with the lowest last number.

While the journal loads, the client draws no pane, so nothing counts as seen before the load ends.

### D8: The mark

A world has the mark if one entry has an unseen event, its last news is not before that event, and its last news is after the last visit. A returned text, and news of a world that left the list, set a flag of their own. A visit sets the last visit to the last event of the world, at its start and at its end, and clears the flag. The current world never has the mark. `is_news` of `crates/mu-model/src/server.rs` stays as it is and decides which event is news, with the quiet streams.

A visit changes no position. So the mark goes on this client, and each other device keeps it.

### D9: The calls of the client

`crates/mu-client/src/presence.rs` holds both streams. The watch uses the function `watch` of `crates/mu-client/src/events.rs`, which becomes generic over the message. The reports use `Reopen` of the same file.

The driver in `crates/mu-model/src/drive.rs` puts the state of the core into a `tokio::sync::watch` channel. The stream of the requests reads the latest value, so a slow connection never builds a queue. It sends a message at once if the last one is a second old or more. Else it waits for that second. If only the time of the last use changed, it waits until the last message is 10 seconds old. It computes the age of the last use at the send.

After `permission_denied`, the reports stop for the life of the core, with no notice. Each other end opens the call again with the waits of `backoff`. The first message then holds each position, so a lost message costs nothing.

### D10: The terminal client

`crates/mu-tui/src/screen.rs` turns on `DecPrivateModeCode::FocusTracking` after the probe of the terminal read its answers, because a terminal can send its state at once. It turns the mode off where it ends the bracketed paste, also in the restore of the panic hook.

`crates/mu-tui/src/update.rs` handles `FocusIn` and `FocusOut`. A key, a mouse event, a paste and `FocusIn` call `used`. An answer of the terminal can come as keys, so a key counts only after `on_key` found that it is no part of an answer. After each frame, `crates/mu-tui/src/run.rs` compares the list of the drawn panes with no scroll anchor with the last list, and calls `shows` if it changed. A pane behind another one of its stack is not drawn. A pane that the search view covers, also in part, does not count as drawn. A dialog over a part of the screen changes nothing.

Only `mu client` runs a core with a driver, so no other verb attaches.

### D11: The rules in the client configuration

`ClientLayer` in `crates/mu-config/src/layer.rs` gets the table `seen` with `idle-minutes` and `terminal-focus`. The layers merge as each other field does. `GetClientConfigResponse` gets a message with both values, and `mu config show` prints both with their source. `crates/mu-model/src/configure.rs` gives them to D7. A new configuration also starts a look, so a rule that a person turns off counts the visible lines at once.

The table is in the client configuration and not in `server.toml`, because a person can want another time on a phone than on a desk.

### D12: The verbs

`crates/mu-cli/src/device_verb.rs` prints the list of the spec `device-pairing`. The columns keep their order, and the new column of the current world goes before the hash.

`mu device forget` reads the list, picks the host records with the patterns, prints them, asks, and calls `ForgetDevices` with the exact names. So the person removes what they saw, and no record that came later. The server keeps an attached record, and the verb names it.

- The pattern is a new type `DevicePattern` in `crates/mu-config/src/names.rs`. It uses `wildmatch`, as `WorldPattern` in `crates/mu-config/src/world_id.rs` does. A pattern with a character that no device name has is a usage error.
- The question uses the functions of `crates/mu-cli/src/pair_verb.rs`. They move to `crates/mu-cli/src/question.rs`, so both verbs read an answer in one way.
- The help names the quotes around a pattern, because a shell reads `*` first.

### D13: Telemetry

- `WatchPresence` and `ForgetDevices` get the span of each API call. `ReportPresence` gets the same span, which ends after the first report: `traced` runs only the read and the check of that report, so an error of it marks the span. The rest of the call has no span, because a span of many hours reaches the collector only at its end.
- The gauge `mu.presence.attached` counts the attached clients. The sum `mu.presence.reports` counts the reports. Neither has an attribute.
- The failed open and the failed write of the file give a warning with the path. A failed write can hold no value, because the text of SQLite holds none.
- The telemetry and the log never hold a position, a current world, a time of the last use or the device name of a client on the host. They would show when and where a person plays. The one name is `mu.device` of a paired device, which each of its calls has today.
- The client makes no span for the reports.

### D14: Documentation

A new decision page `docs/src/content/docs/decisions/presence.md` holds the reasons: one position of the person, what counts as seen, the file, and who can read the records. The page Server and clients loses the sentence that the server keeps no state about a client. The target architecture gets the presence as built. Its planned verb `mu presence` goes, and `mu device` shows the presence.

### Enforcement

| Rule | Enforced by |
|---|---|
| Each call has its scope | `each_call_has_the_scope_of_the_spec` reads each served call |
| A caller with the scope `read` moves no position | The policy, and `a_device_with_the_scope_read_reports_nothing` |
| Only the core decides what counts as seen | `crates/mu-cli/tests/workspace_boundary.rs` and the interface of `Core` |
| The formats of the file | A test with a file of the format 1 in the test data |
| No presence in the telemetry | A test that reads each byte of the export and the log |
| The wording "current world" | Review alone |

## Risks / Trade-offs

- [A terminal reports no focus, and the person is away] → The idle rule still ends the counting after 10 minutes. The guide names the option of tmux.
- [The idle time is too short for a person who only reads] → `idle-minutes` changes it, or 0 turns it off. A key counts the visible lines at once.
- [A report each second from each client] → A report is small, holds only changes, and nothing goes out while nothing changes.
- [The state grows with the count of device names] → The owner chose no limit. Only a client on the Unix socket makes a new name, and it is the owner. `mu device forget --all` removes them.
- [A paired device with the scope `read` sees when and where the person plays] → It reads each line of each world already. The records show no key hash. The decision page says it.
- [A client of a later API opens the calls on this server] → Out of scope: a client and a server of two APIs do not talk to each other.

## Migration Plan

1. The migration: none. The file is new and has the format 1. No stored value changes its form. A server with no file starts with no records.
2. The library: `rusqlite_migration`, through `private_file`. The next format adds one migration to the list.
3. The copy: none, because the change writes nothing into the journal.
4. The test with old data: `crates/mu-server/tests/data/presence-format-1.db` (new) and a test that opens it. Each later build runs this test.

The server and each client must have the same build, as with each change of the API. An older build ignores the file. A downgrade is not supported.

## Requirement map

| Requirement | Decision |
|---|---|
| The calls that need the scope read | D2 |
| The calls that need the scope play | D2 |
| The calls that only the host can make | D2 |
| The table seen sets when a line counts as seen | D11 |
| The fields of a client layer | D11 |
| When a line counts as seen | D7, D10 |
| The lines that a pane shows | D7 |
| A read position stops before an unseen line | D7 |
| The position of the person clears the mark | D7, D8 |
| A visit clears the mark on one client | D8 |
| A lost connection that no output shows | D7 |
| The core reports its presence | D9 |
| The core goes on with no presence | D9 |
| Another journal clears the positions | D2, D7 |
| A shown line gives the unseen mark | D8 |
| A lost connection gives the unseen mark | D8 |
| An attached client gets a new configuration | D1 |
| A line of mu device list shows the presence | D2, D12 |
| mu device list shows the paired devices | D2, D12 |
| A device is attached while a client reports | D2, D4 |
| The record holds the last use and the current world | D1 |
| The clock of the server gives the time of the last use | D2, D9 |
| The connection identifies a paired device | D3 |
| A read position only goes forward | D6 |
| The server ignores a position that it cannot use | D4, D6 |
| A world has the positions of at most 256 streams | D6 |
| WatchPresence gives the records and the positions | D2 |
| The presence survives a restart | D5 |
| A presence file that the server cannot use | D5 |
| The positions belong to one journal | D6 |
| A renamed world keeps its positions | D6 |
| A revoke removes the record of the device | D3 |
| mu device forget removes records of the host | D12 |
| mu device forget asks first | D12 |
| mu device forget names what it cannot remove | D2, D12 |
| Metrics of the presence | D13 |
| The span of a report ends early | D13 |
| The telemetry holds no presence | D13 |
| The client reads the focus of its window | D10 |
| Only a drawn pane at its newest row counts | D10 |
| The tab of a world marks unseen news | D8, D10 |

## Reuse

- `crates/mu-identity/src/private_file.rs` opens the file, with the mode, the format and the rule to keep the bytes.
- `crates/mu-server/src/devices/store.rs` and `crates/mu-server/src/devices/registry.rs` are the pattern for `crates/mu-server/src/presence/store.rs` (new) and `crates/mu-server/src/presence.rs` (new).
- The stream of the records follows `watch_stream` in `crates/mu-server/src/service.rs`, and the stop follows `crates/mu-server/src/serve.rs`.
- `crates/mu-client/src/presence.rs` (new) uses `watch`, `Reopen` and `backoff` of `crates/mu-client/src/events.rs`.
- `crates/mu-model/src/state/sight.rs` (new) uses `route` of `crates/mu-model/src/state.rs` and the tabs of `crates/mu-model/src/state/tabs.rs`.
- `DevicePattern` uses `wildmatch`, as `crates/mu-config/src/world_id.rs` does.
- `device_file` of `crates/mu-cli/src/server.rs` gives the path of both files beside the journal.
- The question moves from `crates/mu-cli/src/pair_verb.rs` to `crates/mu-cli/src/question.rs` (new).
- The events of the focus come from `termina`, which `crates/mu-tui/Cargo.toml` names already.
- The tests use `crates/mu-server/src/test_api.rs`, `crates/mu-model/tests/support/mod.rs`, `crates/mu-cli/tests/support/process.rs` and `crates/mu-cli/tests/support/pairing.rs`.

## Invariants

- I1: A position of the person never goes back within one journal. Enforced: `crates/mu-server/src/presence.rs`. Test: `a_position_only_goes_forward`.
- I2: A caller with the scope `read` changes no record and no position. Enforced: `crates/mu-server/src/access/policy.cedar`. Test: `a_device_with_the_scope_read_reports_nothing`.
- I3: A paired device writes only its own record. Enforced: `crates/mu-server/src/presence/api.rs`. Test: `a_paired_device_cannot_name_another_one`.
- I4: A position never passes a line that an output of the reporting client shows and that is unseen there. Enforced: `crates/mu-model/src/state/sight.rs`. Test: `a_position_stops_before_an_unseen_line` and the property `no_position_passes_an_unseen_line`.
- I5: A `typed` event changes no position. Enforced: `crates/mu-model/src/server.rs`. Test: `a_typed_text_moves_no_position`.
- I6: After a revoke, no record of the device exists, unless its key paired again. Enforced: `crates/mu-server/src/devices/api.rs`. Test: `a_revoke_removes_the_record`, `a_revoke_whose_caller_leaves`, `a_pairing_during_a_revoke_keeps_its_record` and `a_pairing_before_the_record_goes_keeps_its_record`.
- I7: The server never replaces a presence file that it cannot open. Enforced: `crates/mu-identity/src/private_file.rs`. Test: `a_damaged_presence_file_keeps_its_bytes`.
- I8: No position is past the last event of the journal. Enforced: `crates/mu-server/src/presence.rs` and `crates/mu-model/src/state/sight.rs`. Test: `the_last_event_and_the_one_after_it`, `an_old_copy_of_the_journal` and `a_line_after_an_old_copy_of_the_journal`.
- I9: `mu device forget` removes no attached client and no paired device. Enforced: `crates/mu-server/src/presence.rs`. Test: `a_client_attaches_during_the_question` and `forget_names_a_paired_device`.
- I10: The export and the log hold no position and no name of a client on the host. Enforced: `crates/mu-server/src/presence/api.rs`. Test: `a_report_leaves_no_trace_in_the_export`, and `a_report_leaves_no_trace_in_the_log` for the log at the level `debug`.

## Not covered

- A line that the layout of the client hides counts as seen when the person sees a later line of the same stream. The core cannot tell a line that a person hid from one that they did not notice.
- A pane that comes back to its newest row counts each line above it as seen, also those that scrolled past. Each marker of a chat works in this way.
- A person who sits in front of the window and touches nothing for the idle time. The next key counts the lines.
- A terminal that reports its focus wrongly, and tmux without `focus-events`. Rex on macOS reports nothing when the person changes to another session of Rex, so only the idle rule ends the counting there.
- A tab of persons counts nothing. A tab of `all` or a visit clears the mark.
- More than 256 sets of streams in one world on one client. The oldest set goes, and its mark goes with it.
- More than 256 streams in one world. The later streams have no position, so each client keeps its own mark for them. A paired device with the scope `play` can fill them with names that no world uses, and a revoke keeps the positions of the person. Such a device can mark each line as read in any case.
- Two renames, `a` to `b` and `c` to `a`, while a client has no connection. It never sees that `a` left the list, so its first report can hide unread lines of the new `a`.
- A position that the server drops while its world or its journal is away for a moment. The client sends it again when it goes up, or when the call opens again.
- A client on the host that attaches and leaves again while `mu device forget` waits for the answer. Its record goes, and the next use makes a new one. The positions of the person stay.
- A line that comes between a scroll key and the end of the next frame. It counts as seen, because the core learns of the visible panes after each frame.
- A pane of two rows with a title and a prompt. It has no row for a line, and its lines count as seen, because the prompt is its newest row.
- A world that leaves the list with the mark and comes back. It keeps the mark until the next visit, also after the person read its lines on another client, and after another journal.
- A device file that the server cannot read while it runs. `WatchPresence` then leaves out the records of the paired devices, because the file holds their names.
- A client that reports its current world while a rename of that world runs. Its record has no current world until its next report.
- A new configuration that adds a stream to a visible output. The older lines of that stream count as seen, although the pane does not hold them.
- Two running servers with copies of one data directory. Each one writes its own file.
- A copy of the journal without the file `.presence`. The marks start again.
- A presence file that the server cannot write until it stops. A record that `mu device forget` removed comes back at the next start, and so does the one of a revoked device whose key paired again. A renamed world has its positions under the old id, so its marks come back. The warning of the server names the file.
- A crash can lose the last second. The clients report each position again when they reconnect.
- A client that connects a moment after another one read a line can show the mark for up to two seconds.
- `mu doctor` does not name the file. The warning of the server does.
- Two real machines and a real terminal that reports its focus have no test. The task 7.1 tries them by hand, with Rex. Nobody tries tmux.
