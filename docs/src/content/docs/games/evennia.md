---
title: Evennia
description: How to add a world on an Evennia game, what the type evennia does for it, and what the test on a live game checks.
sidebar:
  order: 3
---

This page is for a game that runs an Evennia server. It tells how to add a world on such a game, what `mu` does for it, and what the project tests on a live game.

## Add a world

Give `mu world add` the type `evennia`:

```bash
mu world add alpha/aria --host evennia.example.org --port 4000 --type evennia --login-name Aria
```

The page [Your first world](/start/first-world/) describes each part of the command, the password and the first connection.

## What the type sets

The type `evennia` holds the values that an Evennia server needs, so you set none of them yourself.

| Value | What the type sets |
|---|---|
| Login line | `connect`, your login name and your password |
| Line break in a pose of several lines | `\|/` |
| Anti-idle command | `idle` |
| Quit command | `quit` in any case |

The type sets no encoding. The world uses UTF-8, the default of `mu`, unless another file of your configuration sets one, as the part [The layers](/guides/configuration/#the-layers) says.

The type sets the anti-idle command only. The server sends no anti-idle line until you set `anti_idle.mode` to `"idle"`, as the part [Connect, keepalive, anti-idle and reconnect](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) says. On Evennia, `idle` keeps the connection active, but other players still see your idle time grow.

If you send `quit` and the game closes the connection, the world stays down and does not connect again by itself.

A game file can set each value of the table again. The part [Types and extends](/guides/configuration/#types-and-extends) tells how.

## Pages and channels

The type has a line rule for pages and a line rule for channels. A page that you receive or send gets the stream `pages`. A line of a channel starts with the name of the channel between `[` and `]`, and it gets a stream with that name, such as `chan-public`. Each line also stays in the stream `main`. So if your layout has no pane for these streams, you lose no line.

`mu world match` shows the streams of a line. It needs no connection to the game:

```text
$ printf '%s\n' 'Account Bob pages: hi' "You paged Bob with: 'hi'" '[Public] Bob: Hello.' | mu world match alpha/aria
pages,main	Account Bob pages: hi
pages,main	You paged Bob with: 'hi'
chan-public,main	[Public] Bob: Hello.
```

The part [The line rules of the built-in types](/guides/configuration/#the-line-rules-of-the-built-in-types) lists each page format that the rule knows. To give the pages and each channel a pane of their own, read [An output for each channel](/guides/layouts/#an-output-for-each-channel).

## IC lines

The [IC lines](/guides/configuration/#ic-lines) of the search view leave out the notice of a connect or a disconnect, such as `Bob has entered the game.` The answer to a command is no IC line. The scene commands of the type are `"`, `'`, `:`, `say`, `pose`, `emote`, `emit` and `@emit`, so what they show in the room stays. If your game has another pose command, add it to `ic.commands`.

## The commands that you type

You can type a page, a whisper and a pose in the form of TinyMUX. The type holds three scripts that write each one in the form that Evennia reads:

- A page becomes `page`, the names with commas, ` = ` and the text.
- A whisper becomes `whisper`, the names with commas, ` = ` and the text.
- A pose that starts with `;` before `'`, `,` or `:` starts with `:` for the game. In a page, the mark `;` of a pose becomes `:` too. A pose with `;` before another character goes to the game as you typed it, and Evennia has no command `;`.

`mu world input` shows what the game gets for a line:

```text
$ printf '%s\n' 'p Bob Ann=hi' 'p Bob=:waves.' ";'s hat falls." 'w Bob=psst' | mu world input alpha/aria
page Bob,Ann = hi
page Bob = :waves.
:'s hat falls.
whisper Bob = psst
```

Evennia has no pose in a whisper, so the script refuses such a line. The game gets nothing, and the client shows the reason and the line:

```text
$ printf '%s\n' 'w Bob=:waves.' | mu world input alpha/aria
mu world: warning: Evennia has no pose in a whisper.: w Bob=:waves.
```

The type has no script for `emit`, so an emit goes to the game as you typed it. The part [The commands of the built-in types](/guides/configuration/#the-commands-of-the-built-in-types) shows a script for a game that reads an emit in another form. It also tells how to turn a script off and how to replace it.

## Names and quotes

The client completes the name of a player in a page or a whisper. The type tells `mu` how an Evennia game writes a page and a whisper, and how it answers `who`. The part [The names of players](/guides/configuration/#the-names-of-players) describes these values.

A quote sends lines of the log back to the game. The type sets no prefix for a quote. So the game reads each quoted line as a command, until you set a prefix in the game file. The part [Quotes of the log](/guides/configuration/#quotes-of-the-log) tells how, and it tells what an escape table protects you from.

## What the live test checks

The project has a test that starts a real Evennia server in a container and connects a world of the type `evennia` to it. The folder `crates/mu-server/tests/games/evennia` of the source holds the image of the server, and its `Dockerfile` names the version that the test builds. The test checks these things:

- The login line logs the account in, and `look` shows the start room.
- A line with accents, symbols, Japanese characters and an emoji comes back from the game with each character.
- The game answers `emit` and `@emit`.
- A pose that starts with `;'s` arrives with the name directly before `'s`.
- A page with a pose arrives as a pose, with `:` and with `;` as its mark. A page with no name goes to the account of the last page.
- A page and a whisper come back from the game, and `mu` finds the sender of each one. The page gets the streams `pages` and `main`, and the whisper gets `main` alone.
- `mu` refuses a whisper with a pose, and the game does not get the line. The pose after it arrives.
- The game sends no line with text in answer to the anti-idle line.
- After `quit`, the game closes the connection.
- The telnet engine reports no protocol error.

The test does not check the lines of a channel, the answer to `who`, a quote, a list of names with commas or a pose of several lines. If your game writes a page, a channel line or the answer to `who` in another form, set a rule or a pattern of your own in its game file.

The part [Test against real games](/contributing/build/#test-against-real-games) tells how to run the test.
