# Proposal

## Why

The server keeps no state about a client. So no client knows what the person saw on another client, or which world has the focus there. A second screen shows lines as new that the person read on the first one. Later clients on other devices need the same facts. #539 tracks this change.

## What Changes

- The server keeps a presence record for each device name. A presence record holds what the server knows about the use of one device.
- The record holds four things: whether a client of the device is attached, the time of its last activity, its world in focus, and its read cursors.
- A read cursor is the sequence number of the last event that the person saw. A device has one cursor for each world and stream.
- The API gets one call that reports these values, and one stream that carries the record of each device.
- The client core reports the focus, the activity and the cursors of its device. It moves a cursor only while a pane shows its newest row. The scroll position stays in each client, so the client tells the core which pane shows its newest row.
- The mark `*` of a world with a line that the user did not see comes from the cursors of all devices. The client core gives the mark in its snapshot, as it does today.
- A new verb, `mu presence`, prints the record of each device.

What you notice:

- When you read the lines of a world on one client, the mark `*` of that world goes away on each client.
- A client that starts again shows the marks that the cursors give. Today a new client shows no mark.
- `mu presence` prints one line for each device: its name, attached or the time of its last activity, and its world in focus.
- `mu presence forget <device>` removes the record of a device that is not attached. The server refuses it for an attached device.
- A device counts as attached while one of its clients holds the stream of the records open.
- Two clients with one device name share one record. The focus of that record is the focus that came last.
- A cursor never moves back. The server ignores a report with a lower number.
- The server refuses a report for an unknown world, and a cursor past the last event of the journal.
- A client sends at most one report each second.
- The server keeps at most 64 records. At that limit, a new device replaces the record with the oldest activity that is not attached.
- The records are in the file of the journal, so they stay across a restart of the server. With a journal in memory, they are in memory.
- A new journal id drops each cursor. A cursor older than the oldest event of the journal counts as that event.
- The terminal client does not know whether you look at the terminal. A pane that shows its newest row counts as seen.
- The segment `idle` of the statusline does not change. It is the time since the last send.

Differs from the convention of the field: a chat service keeps one read marker for each person and conversation. Here each device has its own cursor for each world and stream. The read state of the person is the highest cursor of any device.

Not tested: two clients on two machines. Each test runs its clients on one machine, through the Unix socket.

Not in this change:

- A count of the lines that the person did not see, and a mark at the first such line in a pane.
- A client that follows the focus of another device. That is the next change, and it reads the focus from this record.
- A scope that stops a caller from moving a cursor (#296). Until then, each caller of the socket is the owner.
- A surface name under the device name, for two windows of one device.
- A choice of where a notification goes (#11), and the sync of a draft (#378).
- A report of the focus of the terminal itself.
- An idle function of a script that reads the activity of a device.

## Capabilities

### New Capabilities

- `device-presence`: the presence record of each device, the call that reports it, the stream that carries it, and the verb `mu presence`.

### Modified Capabilities

- `client-model`: the core reports the focus, the activity and the cursors of its device. The mark of a world with a line that the user did not see comes from the cursors.
- `terminal-client`: the client tells the core which pane shows its newest row.

## Impact

- `crates/mu-proto`: one call and one stream in `portal.proto`.
- `crates/mu-core`: the store of the records, beside the journal.
- `crates/mu-server`: the handlers of the two calls.
- `crates/mu-client`: the call and the stream of the records.
- `crates/mu-model`: the reports, the stream of the records, the cursors and the mark.
- `crates/mu-tui`: it tells the core which pane shows its newest row. It draws the mark as today.
- `crates/mu-cli`: the verb `mu presence`.
- The page "Server and clients", which says that the server keeps no state about a client, and a new decision page.
- No new dependency.
