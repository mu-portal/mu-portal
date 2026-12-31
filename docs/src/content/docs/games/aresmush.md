---
title: AresMUSH
description: How to add a world on an AresMUSH game, what the type aresmush does for it, and what the test on a live game checks.
sidebar:
  order: 2
---

This page is for a game that runs an AresMUSH server. It tells how to add a world on such a game, what `mu` does for it, and what the project tests on a live game.

## Add a world

Give `mu world add` the type `aresmush`:

```bash
mu world add alpha/aria --host ares.example.org --port 4201 --type aresmush --login-name Aria
```

The page [Your first world](/start/first-world/) describes each part of the command, the password and the first connection.

## What the type sets

The type `aresmush` holds the values that an AresMUSH server needs, so you set none of them yourself.

| Value | What the type sets |
|---|---|
| Login line | `connect`, your login name and your password |
| Line break in a pose of several lines | `%r` |
| Anti-idle command | `keepalive` |
| Quit command | `quit` in any case |

The type sets no encoding. The world uses UTF-8, the default of `mu`, unless another file of your configuration sets one, as the part [The layers](/guides/configuration/#the-layers) says.

The type sets the anti-idle command only. The server sends no anti-idle line until you set `anti_idle.mode` to `"idle"`, as the part [Connect, keepalive, anti-idle and reconnect](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) says.

If you send `quit` and the game closes the connection, the world stays down and does not connect again by itself.

A game file can set each value of the table again. The part [Types and extends](/guides/configuration/#types-and-extends) tells how.

## Pages and channels

The type has a line rule for pages and a line rule for channels. A page that you receive or send starts with `<PM> (to`, and it gets the stream `pages`. A line of a channel starts with the name of the channel between `<` and `>`, and it gets a stream with that name, such as `chan-public`. Each line also stays in the stream `main`. So if your layout has no pane for these streams, you lose no line. Some lines start like a channel line and are none, such as the OOC talk of a room, which starts with `<OOC>`. The part [The line rules of the built-in types](/guides/configuration/#the-line-rules-of-the-built-in-types) names them.

`mu world match` shows the streams of a line. It needs no connection to the game:

```text
$ printf '%s\n' '<PM> (to Aria) Bob says, "hi"' '<Public> Bob says, "Hello."' | mu world match alpha/aria
pages,main	<PM> (to Aria) Bob says, "hi"
chan-public,main	<Public> Bob says, "Hello."
```

To give the pages and each channel a pane of their own, read [An output for each channel](/guides/layouts/#an-output-for-each-channel).

## IC lines

The [IC lines](/guides/configuration/#ic-lines) of the search view leave out the OOC talk of a room, which starts with `<OOC>`. They also leave out the notices `Bob has connected.` and `Bob has disconnected.`, also with ` here` before the period. A roll with `<FS3>` and a combat message with `<FS3Combat>` stay. The answer to a command is no IC line. The scene commands of the type are `"`, `:`, `;`, `\`, `'`, `>`, `say`, `pose`, `emit`, `ooc` and `scene/emit`, so what they show in the room stays. If your game has another pose command, add it to `ic.commands`.

## The commands that you type

You can type a page with commas between the names, as on TinyMUX. The type holds one script that joins the names with spaces before the game gets the line. The script reads `p` and `page` only. After `pm` or `tell`, put spaces between the names yourself. `mu world input` shows what the game gets:

```text
$ printf '%s\n' 'p Bob,Ann=hi' | mu world input alpha/aria
p Bob Ann=hi
```

If a name of the list has a space, the script refuses the page. The game gets nothing, and the client shows the reason and the line:

```text
$ printf '%s\n' 'p Ann Lee,Bob=hi' | mu world input alpha/aria
mu world: warning: AresMUSH has no name with a space.: p Ann Lee,Bob=hi
```

A line that is no page with `p` or `page` goes to the game as you typed it. The part [The commands of the built-in types](/guides/configuration/#the-commands-of-the-built-in-types) tells how to turn the script off and how to replace it.

## Names and quotes

The client completes the name of a player after `p`, `page`, `pm` or `tell`. The type tells `mu` how an AresMUSH game writes a page, and how it answers `who`. The part [The names of players](/guides/configuration/#the-names-of-players) describes these values.

A quote sends lines of the log back to the game. The type sets no prefix for a quote. So the game reads each quoted line as a command, until you set a prefix in the game file. The part [Quotes of the log](/guides/configuration/#quotes-of-the-log) tells how, and it tells what an escape table protects you from.

## What the live test checks

The project has a test that starts a real AresMUSH server in a container and connects a world of the type `aresmush` to it. The folder `crates/mu-server/tests/games/aresmush` of the source holds the image of the server, and its `Dockerfile` names the version that the test builds. The test checks these things:

- The login line logs the character in. The game of the test then shows its terms of service. After the line `tos/agree`, `look` shows the start room.
- A line with accents, symbols, Japanese characters and an emoji comes back from the game with each character.
- The game answers `emit`, `@emit` and a pose that starts with `:`.
- The test pages a list of names with a comma. The answer of the game shows that it got the names with spaces between them.
- The game sends no line with text in answer to the anti-idle line.
- After `quit`, the game closes the connection.
- The telnet engine reports no protocol error.

The test logs in one character, and AresMUSH refuses a page to yourself alone. So the test does not check a page that arrives, its stream or its sender. It also does not check the lines of a channel, the answer to `who`, a quote, a pose of several lines or the refusal of a name with a space. If your game writes a page, a channel line or the answer to `who` in another form, set a rule or a pattern of your own in its game file.

The part [Test against real games](/contributing/build/#test-against-real-games) tells how to run the test.
