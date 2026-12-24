# Proposal

## Why

The server keeps no state about a client. So no client knows what the person saw on another client, or which world is the current one there. A second screen shows a world as unseen after the person read it on the first one, and a client that starts again marks each world that has lines. A device on another machine can attach now, so a person has these screens. #539 tracks this change.

## What Changes

- The server keeps a presence record for each device. It holds whether a client of the device is attached, the time of its last use, its current world, and a read position for each world and stream.
- The server also keeps the read position of the person for each world and stream. It is the highest position that any device reported, and it never goes back. The mark `*` uses it.
- `ViewService` gets the call `WatchPresence`, a stream of the records and of the positions of the person. It needs the scope `read`.
- `PlayService` gets the call `ReportPresence`, one open call for each client, with a stream of reports. It needs the scope `play`. A device is attached while such a call is open.
- `DeviceService` gets the call `ForgetDevices`, and `ListDevices` also gives the presence. Both work only on the host.
- A line counts as seen when a pane that shows its newest row holds it, the terminal window has the focus, and the client was used in the last 10 minutes. The table `[seen]` of the client configuration changes both rules.
- The records are in a file of their own beside the journal, `<journal>.presence`.
- **BREAKING**: `mu device list` also shows the clients on the host. It prints `attached`, the time of the last use or `not attached` in the place of `connected` and `not connected`. It also shows the current world. With nothing to list, it prints `no devices`.
- A new verb, `mu device forget`, removes the records of old clients on the host.

## Capabilities

### New Capabilities

- `device-presence`: the presence record of each device, the read positions, the calls that report and give them, the file that keeps them, and the verb `mu device forget`.

### Modified Capabilities

- `client-model`: the core decides which lines the person saw, reports it, and takes the mark of a world from the position of the person.
- `terminal-client`: the client tells the core which panes show their newest row, whether its window has the focus, and when the person used it.
- `client-config`: a client layer can hold the table `[seen]`.
- `config-store`: the sentence that the server keeps no state about a client goes.
- `api-access`: the tables of the calls get the three new calls.
- `device-pairing`: `mu device list` shows the presence, and a revoke removes the record.
- `telemetry`: two metrics of the presence, the end of the span of a report, and what the telemetry never holds.

## Impact

- `crates/mu-proto`: three calls, and new fields of `Device` and of `GetClientConfigResponse`, in `portal.proto`. A client and a server from before and after this change cannot talk to each other.
- `crates/mu-server`: a module `presence` with the state, the file and the handlers. The rename of a world, the restore of the journal and the revoke of a device call it. The caller of a paired device also carries the hash of its key.
- `crates/mu-client`: the two streams of the presence, which open again after a loss.
- `crates/mu-model`: what the person saw, the reports, and the mark.
- `crates/mu-tui`: the report of the focus of the window, the panes that show their newest row, and the time of the last use.
- `crates/mu-config`: the table `[seen]` and the pattern of a device name.
- `crates/mu-cli`: `mu device list`, `mu device forget` and `mu config show`.
- Documentation: the page Server and clients, the target architecture with its model and its overview picture, a new decision page Presence, the decision pages API access, Telemetry and Command names, the guides Client, First run, Layouts and Devices, the glossary, and the page Stored data.
- The dictionary of the commands in code does not change, because it holds only the entries of `mu client`, and this change adds none. The command reference does not change for the same reason. The page Command names gets `mu device forget`. The glossary gets "attached" and "read position".
- No new dependency.

## Choices the owner will notice

- When you read a world on one client, its `*` goes on each other client within about two seconds. The same holds for the loss of a connection.
- A line in the current world can give `*` on your other clients, because nobody looked at this one: its window has no focus, or nobody used it for 10 minutes.
- A key, a mouse action, a paste and the return to the window count as a use. After one of them, each visible line counts as seen at once.
- `[seen]` holds `idle-minutes`, a whole number from 0 to 1440 with the default 10, and `terminal-focus`, true by default. The number 0 turns the idle rule off, and `false` turns the focus rule off. A layer for all clients, a kind, an OS or a device can hold the table.
- A terminal that does not report its focus counts as a window with the focus. In tmux, the option `focus-events` must be on.
- A visit to a world clears its `*` on this client. If no pane showed the unseen line, each other device keeps the mark, and so does this client after a restart.
- A line that you see in an output of several worlds counts as seen. Today it still gives `*`.
- A line that your layout hides counts as seen when you see a later line of the same stream.
- A tab of persons counts no line as seen. The tab `all` of the same pane does.
- `mu device list` prints one line for each device: the name, the scope or `host`, the day of the pairing, `attached` or the last use, the current world, and the start of the key hash.
- A machine with a client on the host and a paired device of the same name gives two lines.
- Two terminals with one device name share one record. Its current world is the one of the terminal that you used last.
- Only `mu client` attaches. Another verb, such as `mu world list`, does not count.
- A device whose network fails shows as attached for about 15 seconds.
- `mu device forget <pattern>…` takes names and patterns with `*` and `?`, and `--all` takes each client on the host. It shows the matches and asks. `--yes` skips the question. It never removes an attached client or a paired device. If a pattern names one of them, or nothing, the verb still removes the other matches, says what stays, and exits with status 1.
- The server has no limit for the count of records, and no record goes by its age.
- `mu device revoke` removes the record of the device and keeps your read positions. `mu leave` tells the server nothing, so the record stays until a revoke.
- A device with the scope `read` sees which devices are attached, when they were used and their current worlds. It attaches nothing and marks nothing as seen for you. On its own screen its marks still go when it shows a line.
- A renamed world keeps its read positions. After a restore of the journal, each read position starts again, and each client marks its worlds as a first client does today.
- A backup of the journal does not hold the presence. If you move the journal, move the file `.presence` with it.
- If the server cannot read `<journal>.presence`, it writes one warning, leaves the file as it is, and keeps the presence of this run in memory. With a journal in memory, the presence is in memory too.
- A crash of the server can lose the last second of the presence.
- A client sends at most one report each second. If only the time of the last use changed, it waits 10 seconds.
- The server keeps the positions of at most 256 streams for each world.
- The segment `idle` of the statusline does not change. It is the time since the last send.
- Tried by hand only: two real machines and the focus report of Rex. Untested: tmux. The tests attach a paired client over iroh and a client on the Unix socket, both on one machine, and they send the bytes of a focus report.

## Not in this change

- A client that follows the current world of another device. That is the next change, and it reads the current world from this record.
- A count of the lines that the person did not see, and a mark at the first such line in a pane.
- Any use of the read position of one device, such as the choice of the device for a notification (#11).
- A surface name under the device name, for two windows of one device (#751). The server already tracks each open client, so a later field of the report can carry the name.
- The sync of a draft (#378).
- A function of a script that reads the presence.
- The access of an agent (#175) and the hardening for paired devices (#788). The change takes the identity of a device from its connection, as both need.
- A line of `mu doctor` for the new file. It has its first format, so no migration exists yet.

## Where this differs from the convention of the field

- A chat service keeps one read marker for each person and conversation. Here each device also has its own position, and a conversation is a stream of a world.
- A chat client often counts a conversation as read when it opens. Here a pane must show the line in a window with the focus and a recent use.
- A chat service shows a device as away after some minutes. Here a device is attached or not, and the list shows the time of the last use.
- A tool with a list of sessions often drops old ones by age. Here only the person removes a record.
