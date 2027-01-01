# Proposal

## Why

A player who does not look at the client does not learn that a line with the name of the character came. The mark `*` of a world shows only inside the client, and it does not say which line came. Issue #931 tracks this change, in Phase 2, and the change closes it.

## What Changes

- A line rule gets the action `notify`. It lists the ways to tell the player about a line: `notice`, `bell` and `desktop`.
- The server finds the match one time, for a new line only, and tells each connected client.
- Each client decides if it shows the notification. It shows none for a line that the player saw.
- The client configuration gets the table `[notify]`, which turns a way off for a device.
- `mu world match` gets the flag `--notify`, which shows the ways of each line.

This rule tells the player about each line with the name of the character:

```toml
# characters/alpha/aria.toml
[rules.my-name]
pattern = '\bAria\b'
notify = ["notice", "desktop"]
```

## Choices that the owner notices

- No built-in rule has `notify`, so nothing happens until the player writes such a rule. Then each way works on each device, until a device turns it off.
- `notice` shows an info notice in the statusline for 5 seconds, whichever world is the current one. `bell` rings the bell of the terminal. `desktop` shows a notification of the desktop through the terminal.
- Each client waits 2 seconds before it notifies. If the player sees the line on any client in that time, no client notifies.
- A line counts as seen by the rules of the table `[seen]`, which exist today. So a terminal that does not report its focus gives no notification for a visible pane until the idle time ends, 10 minutes by default. tmux reports the focus only with `focus-events on`. Rex on macOS does not report a change to another session of Rex.
- A client notifies at most one time in 10 seconds for each world. The next notification shows the newest line and the count of the others, such as `(+4 more)`. It has the ways of all these lines.
- A notification holds the name of the world and the text of the line, with no color and no control character. A text over 200 characters ends with `…`.
- The line of the notice stays in an output whose `show` names the stream `notices`, in the world that sent the line. An output with `show = ["*"]` does not get it. A layout with no such output shows the notice only in the statusline, because `main` already holds the line of the game.
- If several rules match a line, it notifies one time with the ways of all of them. A rule with `until` notifies only for the first line of its capture.
- No notification comes later. A line that came while a client had no connection does not notify on that client. A change of a rule notifies for no older line.
- A desktop notification uses the sequence OSC 99 if the terminal says within 500 milliseconds at the start that it knows it, and else OSC 9. A terminal that knows neither shows nothing, and the client cannot find that out. tmux drops both and passes the bell on.
- Refusals: an unknown way, an empty list and a value that is not a text or a list of texts are errors of the rule. `--notify` does not go with `--styles`, `--names` and `--pages`.

Not tested by the change: what a real terminal and a real desktop show. The owner tries it in Rex on macOS, because no document that the work found names the sequence that it takes.

## Differences from the convention of the field

- A MUD client usually rings at once. Here a client waits 2 seconds, because several clients of one player show the same world.
- irssi has a setting for the bell in the active window, and WeeChat has a condition for it. Here the rules for a seen line decide, so that the mark of a world and a notification agree.
- Some programs choose the sequence from the name of the terminal. Here the terminal answers a query, and the client holds no list of names.

## Compatibility

The change stores nothing new in the journal and in a backup, so it needs no migration. An older client ignores the ways of a line. A client with an older server gets no ways, so it does not notify.

## Not in this change

- A notification for each line of a stream, such as each page: #1220.
- A rule that hides a line, and a trigger that sends a command: #59.
- The command `notify` of a script: #60.
- A notification on a phone: #11.
- A sound of its own, an action after a click, and a notification for an event that is no line of the game.

## Documentation

- `guides/configuration.md`: the action `notify`, and the flag `--notify` of `mu world match`.
- `guides/client.md`: the notifications, the table `[notify]`, and what tmux and Rex need.
- `decisions/path-of-a-line.mdx`: the first reaction exists.
- `architecture/target.mdx`: the state of the reaction.
- `glossary.md`: the entry Notification.
- The reference of the command line: the flag `--notify`.

The change adds no client command and no verb, so the dictionary of the commands does not change. It gets one change note of the kind Added.

## Capabilities

### New Capabilities

- `line-notifications`: which line notifies, when a client shows a notification, its text, and the three ways to show it.

### Modified Capabilities

- `line-rules`: the action `notify`, and the flag `--notify` of `mu world match`.
- `client-config`: the table `[notify]`.
- `config-store`: the defaults of the table `[notify]` with an older server.
- `client-notices`: a notice of a notification shows with each current world, and it goes to fewer outputs.
- `client-layout`: the line of such a notice goes to the world that sent the line.
- `developer-workflow`: the test of the source rules names the parts of `mu-tui` and `mu-model`, and the spec no longer lists them.

## Impact

`mu-core` reads the action and puts the ways on the live event. `mu-proto` gets one field of an event and one table of the client configuration. `mu-server` and `mu-client` pass them on. `mu-config` holds the table `[notify]`. `mu-model` holds the wait, the limit and the text, and gives each notification through its interface, so a native app can show it later. `mu-tui` asks the terminal for OSC 99 and writes the bell and the sequences. `mu-cli` gets the flag. No dependency is new.
