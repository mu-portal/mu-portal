---
name: presence
mode: short
status: adopted
recall: done
---
# Exploration: presence

## Problem

Question: What does the server keep about each device, so that a person who plays on two screens sees each new line one time, and a later client can know where the person is?

Why: The server keeps no state about a client (issue #539). A second screen shows a world as unseen after the person read it on the first one. The next changes of the theme "surfaces" need the same facts: a client that follows another one, and the choice of the device for a notification (#11).

If nothing is done: Each client keeps its own marks. A person clears each mark one time for each screen, and again after each start of a client.

- K1: The terminal client and later clients use the one interface of `mu-model`. The scroll position stays in each client (owner, engram k8z6psssy9).
- K2: A stored format has a version from the start, and an existing library runs its migrations (engram emdksk4pxe).
- K3: Each service of the API needs one scope: `read`, `play` or `owner` (spec api-access).
- K4: An agent with the scope `read` must not mark a line as read (#175).
- K5: A read position counts lines of output only. A `typed` event is no line that a person can miss (#539).
- K6: Following the current world of another device is the next change (owner).
- K7: The word "focus" means only the place where the keys go. The world in play is the current world (glossary).

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A client that starts today shows `*` for each other world with a line that an output shows. | The draft is right that a new client shows no mark, and the change adds marks. | tested | A throwaway program gave the core one game line in each of three worlds. The two worlds that were not current got the mark. | none: the spec client-model states it |
| A2 | A terminal can tell the client that its window got or lost the focus, and the input library reads it. | The rule of the terminal focus cannot work. | tested | The source of `termina` has the mode `FocusTracking` and the events `FocusIn` and `FocusOut`. A terminal that sends none counts as focused. | none: the design states it |
| A3 | A call with a stream of requests can stay open as long as a client runs, and the server learns when it ends. | The life of the call cannot say that a client is attached. | tested | The source of `connectrpc` 0.10.0 sets no time limit, and `RestoreJournal` uses such a call today. iroh ends a silent connection after 15 seconds (`crates/mu-identity/src/endpoint.rs`). | none: the design states it |
| A4 | A sequence number of the journal is never used two times in one journal, also after a world is removed and made again. | An old position hides a new line. | tested | `crates/mu-core/src/journal/migrate.rs` holds one table of events with one number for all worlds. A new journal gets a new id. | none: the design states it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Whose read position does the server keep? | One for the person and one for each device, for each world and stream. The mark uses the position of the person, which never goes back. | operator | yes | yes | yes |
| C2 | When does a line count as seen? | When its pane shows its newest row, the terminal window has the focus, and the client was used within the idle time. | operator | no | yes | yes |
| C3 | Can a person change the two rules of C2? | Yes. The table `[seen]` of the client configuration has `idle-minutes`, 10 by default and 0 for off, and `terminal-focus`, true by default. A layer of a kind, an OS or a device can set them. | operator | no | yes | yes |
| C4 | What does a visit to a world do to lines that no pane showed? | It clears the mark on this client only. The other devices keep it, and so does this client after a restart. | operator | no | yes | yes |
| C5 | Where does a person see the devices? | In `mu device list`, with the paired devices and the clients on the host. There is no verb `mu presence`. | operator | no | yes | yes |
| C6 | What is a record? | One for each device. Two clients of one device share it, and its current world is the one of the client that was used last. | operator | yes | yes | yes |
| C7 | How does an old record go? | Only by `mu device forget`, with patterns or `--all`, after a question. There is no limit of the count and no time limit. | operator | no | yes | yes |
| C8 | Which calls carry the presence? | `ViewService.WatchPresence` with the scope `read`, and `PlayService.ReportPresence` with the scope `play`, one open call for each client. A device is attached while such a call is open. | agent | yes | no | yes |
| C9 | What does a device with the scope `read` do? | It reads the records, also which devices are attached and their current worlds. It reports nothing, so it is never attached and marks nothing as seen for the person. | agent | no | yes | yes |
| C10 | Where do the records live? | In a file of their own beside the journal, `<journal>.presence`. With a journal in memory they are in memory. | agent | yes | yes | yes |
| C11 | What happens to a file that the server cannot read? | It keeps its bytes, the server writes one warning, and the records of this run are in memory. | agent | no | yes | yes |
| C12 | What identifies a paired device? | The hash of its key, from the connection and never from the request. A client on the Unix socket has only the device name that it sends. The two kinds never share a record. | agent | yes | no | yes |
| C13 | What do `mu device revoke` and `mu leave` do to a record? | A revoke deletes the record and keeps the position of the person. `mu leave` tells the server nothing, so the record stays until a revoke. | agent | no | yes | yes |
| C14 | Does a line in an output of several worlds count as seen? | Yes, if that pane shows its newest row. Today such a line gives the mark. | agent | no | yes | yes |
| C15 | Does the return to the terminal window count as a use? | Yes, as a key, a mouse action and a paste do. | agent | no | yes | yes |
| C16 | What does the change leave out? | A count of unseen lines, a mark at the first unseen line, a client that follows another one, a surface name (#751), the choice of the device for a notification (#11), the sync of a draft (#378), and any use of the position of one device. | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | yes | A new file with names of devices, worlds and streams |
| adds | yes | A state for each device in the server, and the first call that stays open with a stream of requests |
| hard | yes | C1, C6, C8, C10 and C12 |
| visible | yes | The marks, `mu device list`, `mu device forget` and the table `[seen]` |
| breaks | yes | The output of `mu device list` changes, and so does the mark of a line in an output of several worlds |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The device name of a client on the host | The new name gets a new record. The old one stays until `mu device forget` | A client on another machine is a paired device, see N2 | Two clients with one name share the record | not supported: a record has no value of its own that a person must keep | The old record goes on |
| N2 | The key hash of a paired device | A pairing with a new name keeps the key, so it keeps the record | The pairing file can move, and it is then the same device | Two copies are one device and one record | not supported: each device has its own key | A new key is a new device with a new record. A revoke deletes the old one |
| N3 | The id of a world | `RenameWorld` moves the positions to the new id, and drops positions that the new id had | none: a world does not move between journals | none: `mu` copies no world | not supported: a rename to an id in use is refused | The old positions stay. They are lower than each new number, so they hide nothing |
| N4 | The name of a stream | A script or a line rule writes a new name. The new stream has no position, so its next line is unseen | none: a stream has no place | none: a stream has no copy | none: `mu` merges no streams | The position goes on, and it is lower than each new number |
| N5 | The id of the journal | none: an id has no name | The file `.presence` moves with the journal | A copy keeps its id. At the start, the server drops each position past the last event | not supported: one file belongs to one journal | A restore gives the journal of the server another id, and each position goes |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | One read state for several clients of one person | borrow | read marker sync multiple clients, last seen line per buffer, displayed state synchronization | https://ircv3.net/specs/extensions/read-marker https://xmpp.org/extensions/xep-0490.html https://github.com/quassel/quassel/blob/c63fc1ee/src/common/buffersyncer.cpp | All three keep one marker for each person and conversation that only moves forward. The IRC text says that a client must not count a line while its window has no focus or the person is idle. The code is for other protocols |
| P2 | One state for each device beside it | borrow | per device last seen bouncer | https://github.com/ergochat/ergo/blob/v2.11.1/irc/client.go | It keeps a time for each device and writes with a delay. It limits the count of devices, which C7 does not |
| P3 | A small SQLite file with a version | adopt | rusqlite_migration user_version | https://docs.rs/rusqlite_migration | The repository uses the library and `private_file` for the device file. No new dependency |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | One position for the person, and one for each device | A4 | The answer of the owner |
| C1 | Only positions of devices, and the mark takes the highest | A4 | The draft of 2026-12-20. A revoke then brings marks back |
| C1 | One position for the person alone | none | P1. A later notification cannot know what the phone showed |
| C6 | One record for each device | none | The answer of the owner |
| C6 | One record for each open client | none | It needs a surface name, which #751 asks for later |
| C8 | One open call with a stream of reports | A3 | `RestoreJournal` in `crates/mu-server/src/service.rs` |
| C8 | One call for each report, and the open `WatchPresence` means attached | none | The draft. A reading call then changes state, and a `read` caller would be attached |
| C8 | One call for each report, with a time limit for each device | none | The clock and the count of the calls then decide who is attached |
| C10 | A file beside the journal | none | `crates/mu-server/src/devices/store.rs` |
| C10 | A table of the journal | none | The draft. Each change of its format then writes the whole journal again |
| C12 | The key hash for a paired device, the name for a client on the host | none | `crates/mu-server/src/access.rs` |
| C12 | The device name for both | none | The draft. A paired device could then take the record of the host |

## Walkthrough

1. The person plays on the machine `desk`. The world `alpha/aria` is the current world, and the tabs show `[alpha/aria] beta/bryn*`.
2. They walk to `laptop`, which is paired. The laptop shows `[alpha/aria] beta/bryn*` too.
3. On the laptop they press Alt+Right and read the lines of `beta/bryn`. The laptop shows `alpha/aria [beta/bryn]`. Within two seconds the tab of `beta/bryn` on `desk` has no `*`.
4. New lines come to `alpha/aria`. The client on `desk` still shows that world, but nobody touched it for 10 minutes. So the laptop shows `alpha/aria*`.
5. On the host, `mu device list` prints:

   ```text
   desk    host  -           last used 2026-12-23 14:02  alpha/aria  -
   laptop  play  2026-12-22  attached                    beta/bryn   3f9a61c07be2d418
   ```

6. Old test names fill the list. The person runs `mu device forget 'test-*'`:

   ```text
   test-1  last used 2026-12-20 09:14
   test-2  last used 2026-12-20 09:31
   Forget these 2 devices? [y/N] y
   test-1: forgotten
   test-2: forgotten
   ```

7. The person wants 30 minutes on the tablet only. They write `[seen]` with `idle-minutes = 30` into `clients/devices/tablet.toml` and run `mu config reload`.
8. The laptop is sold. `mu device revoke laptop` removes it from the list. No mark comes back.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A line counts as seen while nobody looks. | designed-out | C2 and C3: a window with no focus and a client with no use for 10 minutes count nothing |
| R2 | An old copy of the journal has lower numbers than the stored positions, so new lines look seen. | designed-out | N5: the server drops each position past the last event at its start |
| R3 | A position passes an older unseen line of the same stream that another output shows. | designed-out | The core stops the position of a stream before the first unseen line of that stream |
| R4 | A device whose network died shows as attached. | accepted | The owner saw it in the list of choices: iroh ends the connection after about 15 seconds |
| R5 | A crash loses the reports of the last second. | accepted | The next report of the client holds each position again, so only a mark can come back |

## Attack

| check | looked at | found |
|---|---|---|
| premise | C1 to C16, A1 to A4, N1 to N5 | O1 |
| old-data | N1 to N5, C10, `crates/mu-server/src/devices/store.rs` | none |
| evidence | A1 to A4, and the answers of the owner on 2026-12-23 | none |
| cells | The columns hard and notice of C1 to C16 | none |
| undecided | The walkthrough and R1 to R5 | O2 |
| unasked | The choices against issue #539 | O3 |
| prior-art | P1 to P3 and their sources | none |
| contradiction | K1 to K7 against C1 to C16 | O4 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | A rename to an id with left positions could take the higher one and hide lines that nobody saw. | fixed | N3: the positions of the old id replace those of the new one | yes |
| O2 | C8 | A client reports for a world that another client just removed, and a refusal would make it try again without end. | fixed | The server ignores an entry that it cannot use, and the call goes on | yes |
| O3 | C3 | The issue does not ask for settings. | refuted | The owner asked for both rules and for settings on 2026-12-23 | yes |
| O4 | C5 | The issue names a verb for the presence, and K7 forbids the word focus for a world. | fixed | The owner chose `mu device list`, and the list says current world | yes |

## Not yet specified

None.
