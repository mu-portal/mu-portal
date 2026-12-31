---
title: TinyMUX
description: How to add a world on a TinyMUX game, what the type tinymux does for it, and what the test on a live game checks.
sidebar:
  order: 1
---

This page is for a game that runs a TinyMUX server. It tells how to add a world on such a game, what `mu` does for it, and what the project tests on a live game.

## Add a world

Give `mu world add` the type `tinymux`:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

The page [Your first world](/start/first-world/) describes each part of the command, the password and the first connection.

## What the type sets

The type `tinymux` holds the values that a TinyMUX server needs, so you set none of them yourself.

| Value | What the type sets |
|---|---|
| Login line | `connect`, your login name and your password |
| Encoding | UTF-8 |
| Line break in a pose of several lines | `%r` |
| Anti-idle command | `@@` |
| Quit command | `quit` in any case |

`@@` is a comment on TinyMUX, so the game answers nothing. The type sets the command only. The server sends no anti-idle line until you set `anti_idle.mode` to `"idle"`, as the part [Connect, keepalive, anti-idle and reconnect](/guides/configuration/#connect-keepalive-anti-idle-and-reconnect) says.

If you send `QUIT` and the game closes the connection, the world stays down and does not connect again by itself.

Some older TinyMUX servers cannot read UTF-8. On such a game, the login works and then the game answers nothing. The part [Types and extends](/guides/configuration/#types-and-extends) tells how to set another encoding in the game file. A game file can set each other value of the table again in the same way.

## Pages and channels

The type has a line rule for pages and a line rule for channels. A page that you receive or send gets the stream `pages`. A line of a channel gets a stream with the name of the channel, such as `chan-public`. Each line also stays in the stream `main`. So if your layout has no pane for these streams, you lose no line.

`mu world match` shows the streams of a line. It needs no connection to the game:

```text
$ printf '%s\n' 'Bob pages: Are you there?' '[Public] Bob says, "Hello."' 'Bob whispers “hi”' | mu world match alpha/aria
pages,main	Bob pages: Are you there?
chan-public,main	[Public] Bob says, "Hello."
main	Bob whispers “hi”
```

A whisper is no page, so it stays in `main` alone. The part [The line rules of the built-in types](/guides/configuration/#the-line-rules-of-the-built-in-types) lists each page format that the rule knows. To give the pages and each channel a pane of their own, read [An output for each channel](/guides/layouts/#an-output-for-each-channel).

## IC lines

The [IC lines](/guides/configuration/#ic-lines) of the search view leave out the notice of a connect or a disconnect, such as `Bob has connected.` The answer to a command is no IC line. The scene commands of the type are `"`, `:`, `;`, `\`, `say`, `pose`, `emit`, `@emit`, `@nemit`, `@fsay`, `@fpose`, `@femit` and `@oemit`, so what they show in the room stays. If your game has another pose command, add it to `ic.commands`.

## The commands that you type

The type holds three scripts. They change a line that you type before the game gets it:

- `emit` becomes `@emit`.
- In a page to a list of names with commas, the script joins the names with spaces. It puts a name with a space in double quotes.
- A whisper to a list of names with commas gets the same change.

`mu world input` shows what the game gets for a line:

```text
$ printf '%s\n' 'emit The rain stops.' 'p Bob, Ann Lee=hi' | mu world input alpha/aria
@emit The rain stops.
p Bob "Ann Lee"=hi
```

The part [The commands of the built-in types](/guides/configuration/#the-commands-of-the-built-in-types) tells how to turn a script off and how to replace it.

## Names and quotes

The client completes the name of a player in a page or a whisper. The type tells `mu` how a TinyMUX game writes a page and a whisper, and how it answers `WHO`. The part [The names of players](/guides/configuration/#the-names-of-players) describes these values.

A quote sends lines of the log back to the game. On a world of this type, `mu` sends the lines with `@emit`. It joins the lines into texts of at most 3000 bytes. A line that is longer than the limit goes alone, and the game can cut it with no error. `mu` puts a `\` before each character that makes the game evaluate text. So the game shows each quoted line as text, and it runs no code that another player wrote. The part [Quotes of the log](/guides/configuration/#quotes-of-the-log) describes each value.

## What the live test checks

The project has a test that starts a real TinyMUX server in a container and connects a world of the type `tinymux` to it. The folder `crates/mu-server/tests/games/tinymux` of the source holds the image of the server, and its `Dockerfile` names the commit of TinyMUX that the test builds. The test checks these things:

- The login line logs the character in, and `look` shows the start room.
- A line with accents, symbols, Japanese characters and an emoji comes back from the game with each character.
- The game answers `emit`, `@emit` and a pose that starts with `:`.
- A page, a pose in a page, a page to a name in double quotes and a whisper come back from the game. `mu` finds the sender of each one. Each page gets the streams `pages` and `main`, and the whisper gets `main` alone.
- The test builds a quote with the values of the type, and each line comes back as it was before the escape. One line of the quote holds each character that the type escapes and a function call, and the game does not run the call. A second quote has the size of the limit.
- The game sends no line with text in answer to the anti-idle line.
- After `QUIT`, the game closes the connection.
- The telnet engine reports no protocol error.

The test does not check the lines of a channel, the answer to `WHO` or a list of names with commas. It builds the text of the quote itself, so it does not check the code that makes a quote from the log. If your game writes a page, a channel line or the answer to `WHO` in another form, set a rule or a pattern of your own in its game file.

The part [Test against real games](/contributing/build/#test-against-real-games) tells how to run the test.
