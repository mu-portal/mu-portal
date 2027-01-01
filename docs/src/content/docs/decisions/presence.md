---
title: Presence
description: The server knows which devices are attached and what the person saw, so each client shows the same unseen marks.
sidebar:
  order: 39
---

## Decision

The server keeps a presence record for each device. A record tells whether a client of the device is attached, when the person last used it, and its current world. It also holds the same three values for each [surface](/decisions/surfaces/) of the device, and a read position of the device for each world and stream. A read position is the number of the last event that the person saw there.

The server also keeps the read positions of the person. Each one is the highest position that any device reported, and it never goes back. Each client takes its unseen marks from them. So a world that you read on one client loses its `*` on the others, and a client that starts again does not mark what you read before.

### When a line counts as seen

A line counts as seen when all of these are true:

- A pane holds the line and shows its newest row. A pane that is scrolled back, or that is behind another pane of its stack, does not count.
- The terminal window has the focus.
- The person used the client in the last 10 minutes. A key, a mouse action, a paste and the return to the window are a use.

The table [`[seen]`](/guides/client/#when-a-line-counts-as-seen) of the client configuration changes the last two rules.

A position never passes a line that another output of the same client shows and that is still unseen there. The client core in `mu-model` decides all of this, so each later client follows the same rules.

A visit to a world clears its mark on that client alone. If no pane showed the unseen line, the other devices keep the mark.

### A line that moves to another stream

A change of the line rules can move an older line to another stream, as [The path of a line](/decisions/path-of-a-line/) tells. A line that was read before the change must not become news. So the server raises the position of each new stream to the number of the highest line that moved there and was read. It does this for the person and for each device, before a client can see the new streams. It never lowers a position.

A line was read if one of its old streams had a position that was not lower than the number of the line. A line that was not read raises nothing.

### The connection names the device, and the report names the surface

A client opens the call `ReportPresence` and keeps it open. The device is attached while such a call is open, so the server needs no time limit and no regular sign of life. If the network of a paired device fails, the device shows as attached for about 15 seconds more, until its connection ends.

No report says which device it comes from, because the server knows it from the connection. A paired device is the one that proved its key. A client on the Unix socket is a client of the host, which is one device. If two clients run on one device, its record holds the current world that one of them reported last.

A report names its surface by the id. The server takes a report only for a surface of the device of the connection. So the record of a surface holds the values of the one client that runs it, and the next start of the client takes its current world from there.

The record belongs to the [id](/decisions/ids-and-names/#the-id-of-a-device) of the device, so a rename keeps it. A paired device cannot write the record of another device.

### Who can read the records

A client with the scope `read` can read each record and each position of the person. So it sees which devices are attached, when they were used, and their current worlds. It can already read each line of each world, so this shows it little more. A record that it reads holds no key hash.

A client with the scope `read` cannot report and runs no surface. So an agent that only watches marks nothing as seen.

### The file

The records are in the file `<journal>.presence`, beside the journal. The page [Stored data](/contributing/stored-data/#the-presence-file) gives its format. A person removes the record of a device with `mu device revoke`, and the one of a surface with `mu surface remove`. After a remove of a surface, the read positions stay, because they belong to the device and to the person. A start of the server also removes the record of a device or of a surface that is not in the device file. No record goes by its age. The host is one device, so it has one record, and nothing has to remove old records of the host.

### A world in the presence

The server keeps the current world of a device and of a surface, and the world of a position, by the [id](/decisions/ids-and-names/#the-id-of-a-world) of the world, in memory and in the file. A report of a client names a world by its id: its current world, and the world of each position. A report with no current world says so with a value of its own, so the server can tell it from a report that says nothing. The server ignores an id that it does not list. An answer gives the name that the journal holds for the id, and the id beside it.

- A rename of a world does not change the presence file. The positions and the current worlds stay with the world, and each reader gets the new name at once.
- A removed world keeps its positions, while the journal holds its id. If you add a world with the same name again, it has the same id, so its positions are back.
- A value with an id that the journal does not hold goes, and its record stays. This is the current world of a record, or a position. It happens after a start with another journal, and after a restore of a backup that holds the world with another id. A rename can also take the name of a removed world that has no event, and that world then has no id.
- After such a loss, a record has no current world until a client of its device reports again. The time of the last use stays.

## Reason

A person has several screens, and before this decision each one had marks of its own. A second screen marked a world that the person read on the first one. A client that started again marked each world that had lines.

The person has one position, because a person who read a line on one device does not want to see it as new on another one. The position of each device is kept too, because a later choice, such as the device for an alert, needs it.

A line on a screen that nobody looks at is not a line that a person saw. A terminal can stay open on a desk for days. So a drawn line is not enough, and the focus of the window and the last use count too.

The file stands beside the journal, and not inside it. The journal has a chain of hashes over its events, and a change of its format writes the whole file again. A lost presence costs only some marks, so it does not belong in that file.

## Alternatives

| Alternative | Why not |
|---|---|
| The highest position of the device alone | The marks of two devices then never agree |
| Each drawn line counts as seen | A terminal that stays open clears the marks of the device that the person uses |
| Opening a world counts as reading it | A line can be in no pane, or above the rows on the screen, and its mark would go everywhere |
| One call for each report | The server then needs a time limit to know that a client left |
| A table in the journal | Each change of its format writes the journal again |
| Records that go after some days | A person who comes back after a long time finds the old marks again |

## Cost

- A person who reads for more than 10 minutes and touches nothing gets marks on the other clients. The next key clears them.
- A terminal that reports no focus counts as a window with the focus. In tmux, the option `focus-events` must be on.
- Rex on macOS reports no focus when the person changes to another session of Rex. The client then counts new lines as seen until the idle time ends.
- A tab of persons counts no line as seen, because it shows only a part of its stream. The tab `all` does.
- A line that the layout hides counts as seen when the person sees a later line of the same stream.
- If an unread line moves to a stream with a newer line that was read, it counts as read. One position for each stream cannot say otherwise.
- A crash of the server can lose the last second. The clients report their positions again when they reconnect.

## What a person tried by hand

The tests run on one machine and send the bytes of a focus report. So the finished program also ran on two Macs in Rex, with a server, a journal and two small games of its own. One Mac ran the server and the client `desk`. At that time, each device name on the host was a device of its own. The other one was paired as `laptop` over iroh.

| Step | Result |
|---|---|
| A new line in a world that no client showed | Both clients marked the world |
| The laptop opened that world | The mark on `desk` was gone about one second later |
| Another tab of Rex had the focus on the Mac of `desk` | A new line stayed unseen, and the return to the tab cleared its mark |
| The owner left the tab of `desk` two times | New lines stayed unseen each time, and the return cleared the mark |
| Nobody used `desk` for ten minutes, and its tab kept the focus | A new line stayed unseen, and the next key cleared its mark |
| `idle-minutes` of one device changed to 30 and back to 1, each time with `mu config reload` | The client that ran took each new value |
| `mu device list` while each client ran, and after one had left | It showed `attached` for each running client, and the time of the last use for the one that had left |
| `mu device revoke laptop` | The laptop left the list, and its client told that the server does not accept it. No mark came back on `desk` |

The trial also found the gap of Rex on macOS that [Cost](#cost) names. Nobody tried tmux or another terminal.

## Source

The OpenSpec change `presence` built it. The OpenSpec change `change-device-id` gave each record the id of its device. The OpenSpec change `surfaces` added the surfaces.
