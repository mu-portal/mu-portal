# Proposal

## Why

The GitHub issue #416 tracks this change, and the change closes it. At the start and after a Reset, the client reads the journal from its first event and draws the whole screen after each event. The user sees the log of the whole evening scroll past. On a journal of 5,658 events, the client used 46 seconds of CPU time in its first four minutes.

The default journal is a file with no limit that outlives a restart of the server. So each start of the client takes longer than the one before.

## What Changes

- The client reads the replay of the journal with no draw, and draws its layout once at the live point. The live point is the last event that the journal held when the stream started. This time is the catch-up.
- A catch-up of 100 milliseconds or more shows a box in the middle of an empty screen. The box has the title `loading the journal`, a progress bar and a count such as `1500 of 5658 events`.
- During the catch-up, only the entry `quit` acts, with its two presses. The box shows the hint of the first press. Each other key, each paste and each mouse event does nothing. The client still reads all of them, so the input buffer of the terminal does not fill.
- A Reset in the middle of a session uses the same catch-up as the start.
- A stream that ends during the catch-up does not end it. The box shows `disconnected`, and the catch-up goes on after the resume.
- The client library gives the oldest and the last sequence number with a Reset, and the last sequence number with a resume. After a change of the journal, it reports the Reset only when the stream from event 1 is open. So the Reset always names the journal that the client then reads.

The server and the API do not change. The first message of each stream already carries these numbers.

## Not in this change

- No read of the newest lines first, with older lines on a scroll. This is #428. The measurement in design.md shows no need for it at 100,000 events.
- No fix for a mouse report that splits after its ESC. This is #473. This change makes the case rarer at the start of the client, and it does not remove the cause.
- No change to how the client draws live events. After the live point, it draws after each event, as now.
- No catch-up for a resume with no Reset. The client draws each event of the gap as it comes, as now.
- No configuration field, no new entry and no new theme part.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `terminal-client`: new requirements for the catch-up: one draw at the live point, the box, the input, the end of an edit on the screen, a lost stream and a resume with no Reset. The requirement "The client follows the server" says where `disconnected` shows during a catch-up.
- `event-journal`: the requirement "A client resumes without a gap" says when the client drops its events. A new scenario tells which journal a Reset names if the journal changes two times in a row.

## Choices the owner will notice

The owner chose these on 2026-12-11 in #416, and on 2026-12-12 in clarify.md:

- Only `quit` acts during the catch-up, and typed text is lost.
- A paste during the catch-up is lost, and the mouse does nothing.
- The box is alone on the screen, with a frame, a bar and the count. The tabs, the editor and the statusline do not show.

Claude chose these:

- The box shows only after 100 milliseconds, and the client draws it again every 100 milliseconds. A shorter catch-up shows no box, so a small journal gives no flash. Until the box shows, the screen keeps its last frame, such as `listing worlds`, and keys already do nothing.
- The count is the count of events of all worlds, not of lines or of one world.
- A world can send events during the catch-up. They come after the live point on the same stream, so they do not move the end of the catch-up. The client then draws them one by one, as any live event.
- A journal with no event gives no catch-up. The client draws its layout at once.
- With the server lost in the middle of a catch-up, the box stays with `disconnected` until the server is back. The lines that the client already read do not show in that time. Two presses of Ctrl+C leave.
- A catch-up in the middle of a session closes an open modal, and ends arrange mode and a drag of a border with no save. This is what a screen under the minimum does. A notice says that arrange mode or the drag ended. A quit that waits for its second press is cancelled at the start and at the end of the catch-up. The text of each editor and the history stay.
- A key sequence bound to `quit` acts during the catch-up. On a screen under the minimum it does not, as now, and the row of that screen shows in place of the box.
- The box uses the theme parts `modal`, `modal-frame`, `modal-title` and `notice-warning`.
- Untested: the time of a catch-up. A task measures it one time, and no test reads a clock.

## Where this differs from the convention of the field

- A shell keeps the keys that the user types while a program is busy, and acts on them later. Here the keys typed during the catch-up are lost, because the user cannot see where they go.
- The box follows the list of commands of this client, as the owner chose in clarify.md. It follows no program that the page `contributing/tui-style.md` names. It differs from the list of commands in two points: no layout shows around it, and it holds a bar.

## Impact

- `crates/mu-client/src/lib.rs`: the fields of `ClientEvent::Reset` and `ClientEvent::Resumed`, and the order of the Reset and the second subscribe.
- `crates/mu-tui`: the state of the catch-up, the event loop, the key, paste and mouse handlers, and the box.
- `crates/mu-cli/tests`: tests on the built binary, and a relay that stops at a given text.
- `docs/src/content/docs/guides/client.md`: a new part about the catch-up.
- `docs/src/content/docs/architecture/terminal-client.mdx`: a new part about the replay.
- `docs/src/content/docs/contributing/tui-style.md`: the box, with the theme parts that it takes.
- No new dependency. The bar is a widget of `ratatui`.
