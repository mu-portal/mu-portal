---
title: The configuration files
description: Configure the worlds with TOML files, and see the result with mu world.
sidebar:
  order: 2
---

This guide shows how to configure your worlds. A world is one character on one game. The configuration is a directory of TOML files. `mu server` reads it at the start, and `mu world` shows what it holds. The server owns the configuration, so `mu client` reads no file of it.

## Where the directory is

`mu server`, `mu world list`, `mu world show`, `mu world match` and `mu world input` find the directory in this order:

1. The flag `--config <dir>`.
2. The variable `MU_CONFIG`.
3. `$XDG_CONFIG_HOME/mu`.
4. `$HOME/.config/mu`.

`mu` skips a variable that is empty. It also skips an `XDG_CONFIG_HOME` or a `HOME` that is not an absolute path.

If the directory does not exist, there are no configured worlds.

If `mu client`, `mu world add`, `mu world remove`, `mu world rename` or `mu world import` starts a server, that server finds the directory by the same rule, from the environment of the command. These `mu world` commands take no `--config`: they write the directory of the server.

The directory can also hold `server.toml`, the configuration of the server, and the directory `clients/`, the configuration of the clients. Neither makes a world. The directory `scripts/` holds the Lua scripts of the worlds, and the section [Lua scripts](#lua-scripts) describes it. The guide [The server file and telemetry](/guides/telemetry/) describes `server.toml`. The guide [The client configuration](/guides/client/) describes the layers in `clients/`. Those layers hold the fields `layout`, `[tabs]`, `[statusline]` and `[world-layouts]`, and the guide [The layout of the client](/guides/layouts/) describes the layout files in `clients/layouts/`.

## The layout

The directory holds four kinds of files:

| File | What it configures |
|---|---|
| `global.toml` | Defaults for every world |
| `types/<name>.toml` | Defaults that several games share |
| `games/<game>.toml` | One game: the host, the port and the type |
| `characters/<game>/<character>.toml` | One world: a character on the game |

Each character file makes one world. Its name is `<game>/<character>`. The name of a game and the name of a character each hold 1 to 64 characters of `a` to `z`, `0` to `9` and `-`, and each starts with a letter. Any other file that ends in `.toml` is an error. The exceptions are `server.toml` at the top of the directory and the files in `clients/`. If the file system ignores case, the same name in another case is that file too.

This example configures the world `alpha/aria`:

```toml
# games/alpha.toml
extends = "tinymux"
host = "mux.example.org"
port = 4201
```

```toml
# characters/alpha/aria.toml
[login]
name = "Aria"
secret = "env:ARIA_PW"
```

## The fields

| Field | Meaning |
|---|---|
| `host`, `port` | The place to connect |
| `tls.enabled`, `tls.pin` | Whether the world uses TLS, and the one certificate that it trusts |
| `autoconnect` | Whether the world connects at the start of the server |
| `charset` | The text encoding, `utf-8` or `iso-8859-1` |
| `line_break` | The text that the game reads as a line break inside one command, such as `%r` |
| `quit_pattern` | The pattern of the line that asks the game to close the connection, such as `QUIT` |
| `columns`, `rows` | The size of the window that the game sees |
| `match_kib` | How much of a line the line rules and the name patterns see, in KiB: 8 to 32. The default is 8 |
| `login.template` | The login line, with `{login}` and `{password}` in it |
| `login.name` | The login name |
| `login.secret` | A reference to the password: `env:`, `keychain:` or `op://` |
| `keepalive.mode`, `keepalive.seconds` | Whether to send a telnet NOP that keeps the connection open, and the seconds with no write before it |
| `anti_idle.mode`, `anti_idle.command`, `anti_idle.seconds` | Whether to send a line that keeps the game from booting an idle player, the line, and the seconds with no line before it |
| `reconnect.mode`, `reconnect.initial`, `reconnect.max`, `reconnect.attempts` | Whether the world connects again after a drop, and how long it waits |
| `reconnect.secret_factor`, `reconnect.secret_max` | How long the world waits after a failed read of its password |
| `names.commands` | The commands of the game that take a list of players, such as `page` |
| `names.patterns` | The patterns that find the sender of a page or a whisper |
| `names.who` | How mu asks the game for its players, and how it reads the reply |
| `quote` | How the world takes a quote of lines of its log: the prefix, the escape table, the size limit, the wait, the header, the footer and the exclude patterns |
| `ic.commands`, `ic.answer_ms`, `ic.login_ms` | What counts as an [IC line](#ic-lines): the commands that talk or pose in a scene, and two times in milliseconds |
| `images.mode` | Whether mu shows the pictures whose URLs stand in the text of the game |
| `rules` | The line rules: one table `[rules.<name>]` for each rule |
| `disable.rules`, `disable.scripts` | The names of the inherited rules and of the inherited scripts to remove |

A password is never a value in a file. `login.secret` names a place that holds it. The guide [Secrets and passwords](/guides/secrets/) tells the forms of a reference. Each world must set a host and a port. `login.name` and `login.secret` go together. A world with neither of them logs in by hand.

## Connect, keepalive, anti-idle and reconnect

Each of these fields has a default and a range:

| Field | Default | Range |
|---|---|---|
| `autoconnect` | `false` | `true` or `false` |
| `keepalive.mode` | `"idle"` | `"idle"` or `"off"` |
| `keepalive.seconds` | `60` | 1 to 86400 |
| `anti_idle.mode` | `"off"` | `"idle"` or `"off"` |
| `anti_idle.command` | the command of the type | Text with no line break, not empty |
| `anti_idle.seconds` | `600` | 1 to 86400 |
| `reconnect.mode` | `"backoff"` | `"backoff"` or `"off"` |
| `reconnect.initial` | `1` | 1 to 3600 |
| `reconnect.max` | `60` | 1 to 86400 |
| `reconnect.attempts` | `30` | 0 to 10000 |
| `reconnect.secret_factor` | `4` | 1 to 10 |
| `reconnect.secret_max` | `600` | 1 to 86400 |
| `quit_pattern` | the pattern of the type | A regex, or empty for none |

If no file sets one of these fields, `mu world show` names the source `default` for it.

A world with `autoconnect = true` connects at the start of the server. After `mu server restart`, each world is up or down as it was before. Any other world waits for a client to ask it to connect.

A world with no `enabled = true` in its table `tls` connects over plain TCP. The login line then goes to the game with no encryption, so a host on the network path can read the password. A world with TLS on connects over TLS, which the next section describes. A wrong `host` or `port` sends the line to another service. Use a password for the game that you use nowhere else.

The keepalive keeps the connection open through a router or a proxy that closes a quiet connection. In the mode `"idle"`, the server sends a telnet NOP after `keepalive.seconds` with no write to the game. A NOP (no operation) is two bytes of the telnet protocol. The game shows nothing for it, and the scripts do not see it. In the mode `"off"`, the server sends nothing.

The anti-idle line keeps the game from booting a player who types nothing. In the mode `"idle"`, the server sends `anti_idle.command` after `anti_idle.seconds` with no line to the game. A NOP is not a line, so it does not delay the anti-idle line. The anti-idle line is a write, so it starts the keepalive time again. In the mode `"off"`, the default, the server sends no anti-idle line.

The mode `"idle"` needs a command. Each built-in type sets one, so a world needs no command of its own. A world in the mode `"idle"` whose type chain has no built-in type must set `anti_idle.command`. A command that is empty or holds a line break is an error.

The journal records each anti-idle line as an input with the origin `system`. A client shows it in the stream `sent`, as it shows the lines that you send. An anti-idle line does not mark its world with `*` in the tabs, but a reply of the game does. The scripts can change or skip the line, as [The idle function](#the-idle-function) tells.

On RhostMUSH, each read of the connection starts the idle time of the player again, and a NOP is a read. So with the keepalive on, a RhostMUSH player never looks idle to other players. To change that, set `keepalive.mode = "off"` in the game file. A RhostMUSH game can turn on its switch `null_is_idle`. The game then reads a bare `@@` as its command `idle`, which does not start the idle time again.

After a drop that the player did not ask for, the world connects again. The first wait is `reconnect.initial` seconds. Each next wait is twice as long, up to `reconnect.max` seconds. The server adds a random extra time of at most 20% of the wait. `reconnect.initial` must not be greater than `reconnect.max`.

An attempt fails unless its connection stays up for `reconnect.max` seconds. After `reconnect.attempts` failed attempts in a row, the world stops. With `reconnect.attempts = 0`, the world never stops. With `reconnect.mode = "off"`, the world does not connect again.

The server reads the password again at each attempt. A read can fail for a moment, for example when the server cannot reach 1Password. Such a read counts as a failed attempt too, but the wait after it grows faster. The first wait is `reconnect.initial` seconds. Each next wait is `reconnect.secret_factor` times as long, up to `reconnect.secret_max` seconds. With the defaults, the waits are 1, 4, 16, 64 and 256 seconds, and then 10 minutes each. The random extra time comes on top. A `reconnect.initial` that is greater than `reconnect.secret_max` is no error, and each of these waits is then `reconnect.secret_max` seconds.

The last failure sets the wait. If a connect fails after failed reads, the wait starts at `reconnect.initial` again, and the same is true the other way round. Both kinds of failure count for `reconnect.attempts`. Some failures of a read need you, such as a password that is missing. They end the attempts at once, and the guide [Secrets and passwords](/guides/secrets/#a-read-that-fails-at-a-reconnect) lists them.

If you send `QUIT` and the game closes the connection, the world stays down. The field `quit_pattern` holds the pattern of such a line, a regex as in [a line rule](#line-rules). It sees the line that the game gets, after the input functions of your scripts. If the connection ends at most 10 seconds after a line that matches, the world does not connect again. A line that the server sends on its own, such as the anti-idle line, does not count. Each built-in type sets the pattern `(?i)^quit$`, which matches `quit` in any case. To connect again after `QUIT` too, set an empty pattern:

```toml
# games/alpha.toml
quit_pattern = ""
```

If a match takes too long, the line still goes to the game, but it does not count as a quit command. The world records one script error, and the pattern stays off until the world connects again or a reload changes `quit_pattern`.

This game connects at the start of the server. It sends the anti-idle line of `tinymux` after 30 minutes with no line. Between two attempts, it waits from 5 to 300 seconds, with no limit on the attempts:

```toml
# games/alpha.toml
extends = "tinymux"
host = "mux.example.org"
port = 4201
autoconnect = true

[anti_idle]
mode = "idle"
seconds = 1800

[reconnect]
initial = 5
max = 300
attempts = 0
```

## TLS and the pin

The table `tls` of a world turns TLS on, and can pin one certificate:

```toml
# games/alpha.toml
extends = "tinymux"
host = "mux.example.org"
port = 4201

[tls]
enabled = true
pin = "3F:9A:…:C2"
```

A world with `enabled = true` connects with TLS 1.2 or TLS 1.3. A `pin` also turns TLS on when no file sets `enabled`, and the server then logs a warning. A `pin` with `enabled = false` is an error of the configuration, because the world would send its password in clear text. If the `host` is a DNS name, the handshake sends it to the game. The certificate of the game must be for the `host` of the world.

With no `pin`, the server trusts only a certificate that the roots of the system accept. A certificate from a public authority, or from an authority that you installed on the machine, connects with no more step.

Many games show a certificate that signs itself, or one that expired. The roots refuse such a certificate, so the connect fails. The disconnect event shows the SHA-256 fingerprint (a hash of the whole certificate) and the line that pins it:

```text
the connect failed: mux.example.org:4201: the roots of the system do not trust the certificate: its issuer is not known. Its SHA-256 fingerprint is 3F:9A:…:C2. Compare it with the fingerprint that the owner of the game gives. To trust only this certificate, add the line `pin = "3F:9A:…:C2"` to the table `tls` of the world
```

The cause can also read `no certificate with the name of its issuer signed it`. Then the trust store of your machine holds a certificate with the name of the issuer and another key. The package `ssl-cert` of Debian and Ubuntu writes one with the host name of the machine. A certificate that somebody changed gives the same words, so compare the fingerprint for this cause too. `mu world import` asks about the pin for this cause as for each other one.

Before you add the line, compare the fingerprint with the one that the owner of the game gives. `openssl x509 -fingerprint -sha256` prints the same form, after the text `sha256 Fingerprint=`. Copy only the part after `=`. Then run `mu config reload`.

A `pin` is 32 pairs of hex digits joined by `:`, in either case. With a `pin`, the server accepts only the certificate with that fingerprint, also when the roots trust another certificate. A pin in `games/<game>.toml` serves each character of the game. A renewed self-signed certificate has a new fingerprint, so change the `pin` after each renewal. If the game moves to a certificate that the roots accept, remove the `pin`.

The server refuses a certificate for another name, and a certificate whose fingerprint is not the `pin`. It also refuses a certificate that the system reports as revoked. macOS checks revocation by its own rules. On Linux, the server checks no revocation list. The server also refuses a certificate of X.509 version 1, even with its pin, because rustls cannot read it. Ask the owner of the game for a certificate of version 3. A refused certificate ends the connect, and the world does not connect again by itself. The text of the disconnect event names the cause.

The `host` of a TLS world must be a DNS name or an IP address. If TLS cannot name the host, the connect ends before the server opens a TCP connection. A name with a space is an example. The world then does not connect again by itself.

The name of the certificate must match the `host`. If the certificate has no subject alternative name of the kind of the host, its common name must match. A common name matches an IP address in any text form of that address. It matches a DNS name with no regard to case or to a final dot. The server refuses a certificate that it cannot read, and the disconnect event says why.

Many games end a TLS connection with no TLS `close_notify` message. The server treats that as a normal close, the same as for a plain TCP game. The disconnect event reads `the game closed the connection`.

If the roots of the system do not load, the server logs a warning at the start. Each TLS world then refuses its connect, and the world does not connect again by itself. On Linux, this happens when the system has no root certificate.

The server never writes the `pin`. You write it, and `mu world show` names the file that sets it.

## The layers

The files of one world merge in this order, from first to last:

1. `global.toml`.
2. The types, from the most general to the type that the game names.
3. The game.
4. The character.

A field takes its value from the last file that sets it. A table, such as `login`, merges field by field. Thus the game can set the login template and the character can set the name.

## Types and extends

A game must name its type with `extends`. A type in `types/` names its parent with `extends` too. The chain ends at a built-in type or at a type in `types/` with no `extends`. A built-in type sets only the quirks of its server and [its line rules](#the-line-rules-of-the-built-in-types). Examples of a quirk are the encoding, the login template, the anti-idle command, the line break and the pattern of the quit command. [The names of players](#the-names-of-players) and [the quote values](#quotes-of-the-log) are quirks too. It also holds the scripts of [the commands of the built-in types](#the-commands-of-the-built-in-types). It does not set a preference such as `columns`, so a value in `global.toml` reaches each world.

The built-in types are:

| Type | Line break | Anti-idle command | Quit pattern | Notes |
|---|---|---|---|---|
| `tinymux` | `%r` | `@@` | `(?i)^quit$` | |
| `pennmush` | `%r` | `@@` | `(?i)^quit$` | Extends `tinymux`. |
| `rhostmush` | `%r` | `@@` | `(?i)^quit$` | Extends `tinymux`. |
| `aresmush` | `%r` | `keepalive` | `(?i)^quit$` | |
| `evennia` | `\|/` | `idle` | `(?i)^quit$` | |

Each anti-idle command gives no output. `@@` is a comment on TinyMUX, PennMUSH and RhostMUSH. On Evennia, `idle` keeps the connection active, but other players still see the idle time of the player grow.

The types `pennmush` and `rhostmush` come from the documentation of those servers. No live game checked them. If a game differs, set the field in its game file.

Each built-in type reads and writes UTF-8. TinyMUX, PennMUSH and RhostMUSH offer UTF-8 when they connect, and the world accepts it. Older TinyMUX releases cannot read UTF-8 on a host where the C type `char` is unsigned, such as Linux on ARM. On such a game, the login works and then the game answers nothing. If a TinyMUX game does that, set the encoding in its game file:

```toml
charset = "iso-8859-1"
```

## The line break of a world

A pose can have several lines. The server sends it to the game as one command, and writes the `line_break` of the world in place of each line break. A built-in type sets the value for its server. A game file or a type in `types/` can set another value of 1 to 16 characters:

```toml
# games/alpha.toml
line_break = "%r%t"
```

A world with no `line_break` refuses a text of several lines. That is a world whose type chain ends at a type in `types/` that sets none.

A file in `types/` cannot have the name of a built-in type. A loop in the chain is an error. The global file and the character files cannot use `extends`.

## Rules, scripts and disable

A rule is the table `[rules.<name>]` of a layer, and the name of the table is the name of the rule. A script is a Lua file in the directory of a layer, and the name of the file without `.lua` is the name of the script. Rules and scripts do not replace each other. Each layer adds its entries to the entries of the layers before it. An entry with the name of an inherited entry replaces that entry. To remove an inherited entry, put its name in a list of the table `disable`:

```toml
# characters/alpha/aria.toml
[disable]
rules = ["hl-ooc"]
scripts = ["greet"]
```

The names of the rules and the names of the scripts are separate, so a rule and a script can have the same name. Each name in `disable` must name an inherited entry of its kind.

The table `disable` of `global.toml` acts on the built-in types. This example turns the script `mux-page` of each built-in type off, in all worlds:

```toml
# global.toml
[disable]
scripts = ["mux-page"]
```

A name in this table must name a rule or a script of a built-in type. A world whose type does not have the entry is not changed. An entry with the same name in one of your files still runs.

The rules of a world run in an order of their own. The section [Line rules](#line-rules) gives it.

## Line rules

A line rule sends a line from the game to one or more streams. It can also give the line, or a part of it, [colors and attributes](#colors-for-a-name-or-a-line), and it can [notify you](#a-notification-for-a-line) about the line. A stream is a named set of lines, and an output of the layout of the client shows the streams that it names. A line that no rule sends elsewhere is in the stream `main`.

```toml
# global.toml
[rules.friend]
pattern = '^Aria '
stream = ["friends", "main"]
```

A rule has a match part and actions:

| Field | What it does |
|---|---|
| `pattern` | A regular expression. A line that it matches gets the actions |
| `stream` | An action: a name, or a list of 1 to 8 names, for the streams of the line |
| `stop` | An action: with `true`, no later rule runs on the line. The default is `false` |
| `style` | An action: the colors and the attributes of the text that matches, or of the line |
| `ic` | An action: whether the line can be an [IC line](#ic-lines), `true` or `false`. A rule with `ic` cannot have `until` |
| `notify` | An action: the ways to [notify you](#a-notification-for-a-line) about the line. It is `notice`, `bell` or `desktop`, or a list of them |
| `until` | A regular expression that ends a capture of several lines |
| `lines` | The most lines of a capture, the first included: 1 to 1000. The default is 100. A rule with `lines` must have `until` |

A rule with no action does nothing, and mu checks none of its fields. A rule with an action must have `pattern`, and another field in it is an error.

If a name holds a dot, put it in quotes, as in `[rules."chan.public"]`. Without the quotes, TOML reads a table `public` inside the rule `chan`, and mu gives an error.

The rules run on each line from the game, in this order:

1. The rules of the character.
2. The rules of the game.
3. The rules of your types. The type that the game names comes first, and then each type that it extends.
4. The rules of `global.toml`.
5. The rules of the built-in types.

In one file, the rules run in the order of the file. A rule that replaces an inherited rule runs in the place of its own file. If `global.toml` and a built-in type have a rule with the same name, the rule of `global.toml` stays. `mu world show` lists the rules of a world in this order.

This order is for the rules alone. The fields keep the order of the layers, so a field of a built-in type still wins over a field of `global.toml`.

Each rule whose `pattern` matches applies, and the line gets the streams of all of them. So a line can be in the stream of its channel and in the stream of a friend. A line that gets no stream is in `main`. To keep a line in `main` too, add `main` to the list of `stream`.

A line has at most 8 streams. If the rules give it more, the line keeps the first 8. The server records one script error that names the rule and its first dropped name. It records no other such error for that rule until the world connects again.

If a rule with `stop = true` matches, no later rule runs on that line. The line keeps the streams of the rules before it. A rule with `stop` needs no `stream`. In this example, a page from Bob goes only to the stream `bob`, because the rules of the character run before the rules of `global.toml` and of the built-in types:

```toml
# characters/alpha/aria.toml
[rules.bob]
pattern = '^Bob pages: '
stream = "bob"
stop = true
```

```toml
# global.toml
[rules.from-bob]
pattern = '^Bob '
stream = "friends"
```

The server matches only the lines from the game. A prompt, a line that the player sends and a notice of the server are always in `main`.

A pattern has the full syntax of fancy-regex: named groups, lookahead, lookbehind, back-references and flags such as `(?i)`. Case counts unless a flag says otherwise. mu refuses a pattern that grows too large when it compiles, such as a group that calls itself two times. A pattern sees the text of the line without its color codes, as the screen shows it, and with the password of the world masked.

### Colors for a name or a line

The action `style` changes how a line of the game looks in the output panes. This rule shows the name of your character in yellow and bold, in each line of each world:

```toml
# global.toml
[rules.me]
pattern = '\bAria\b'
style = { fg = "yellow", bold = true }
```

A rule can have `style` alone, or beside `stream` and `stop`. A style changes no stream and no stored line. The table takes these fields:

| Field | What it does |
|---|---|
| `fg`, `bg` | The color of the text, and the color behind it. The values are those of [the theme](/guides/client/#the-theme): a name such as `yellow`, an integer from 0 to 255, or `#` and six hexadecimal digits. `default` is the color of the terminal |
| `bold`, `dim`, `italic`, `underline`, `reverse` | `true` turns the attribute on, and `false` turns it off |
| `reset` | With `true`, the text first loses each color and each attribute that the game gave it |
| `on` | The text that gets the style. With no `on`, it is each match in the line |

A field that you do not name stays as the game set it. So the rule `me` keeps a background that the game gave the name. With `reset = true`, only the fields of the rule count.

With no `on`, a style applies to each match of the pattern in the line. `on` takes one of these values:

- `line`: the whole line, also the part after the cut of `match_kib`.
- The name of a named group of the pattern: the text of that group in each match.

This rule colors only the name in front of a pose or of a spoken line, and not the words after it:

```toml
# characters/alpha/aria.toml
[rules.bob]
pattern = '^(?<name>Bob) (says|poses)'
style = { on = "name", fg = "#56b6c2" }
```

If two rules style the same text, the earlier rule wins each field that it sets, and the later rule gives the other fields. So the name in a line with a blue background can be yellow on blue. `reset` counts as a field too. The order is the order of the rules above.

`stop = true` ends the check for the styles too. The styles of the later rules then do not show on that line. In a rule with `until`, only the line that `pattern` matches stops the check for the styles. A rule cannot have both `style` and `until`, because a style looks at one line. To color the lines of a list, write a rule whose pattern matches each of them.

Only a line that the game sent gets a style. A prompt, a line that you sent, a line that a script writes and a line of mu keep their look. The [search view](/guides/client/#the-search-view) shows the lines as the game sent them.

On a [link](/guides/client/#links), a color of a rule wins over the color of the link. `default` and `false` do not remove the color and the underline of a link.

The server holds the rules, and each client finds the text that they style. After `mu config reload`, each client shows the new styles, also on the lines that it already shows. An older line gets the style too when you scroll back to it.

### A notification for a line

The action `notify` tells you about a new line that you did not see. This rule rings the bell and shows a notification of your desktop when a line has the name of your character:

```toml
# global.toml
[rules.me]
pattern = '\bAria\b'
notify = ["bell", "desktop"]
```

`notify` takes one of these words, or a list of them:

| Word | What it does |
|---|---|
| `notice` | The client shows the line as a [notice](/guides/client/#notices) |
| `bell` | The client rings the bell of your terminal |
| `desktop` | The client shows a notification of your desktop through your terminal |

The guide [The client configuration](/guides/client/#notifications) tells when a notification shows and why one does not show. It also tells how to turn a way off on one device.

A rule can have `notify` alone, or beside the other actions. `notify` changes no stream. If more than one rule applies to a line, the line gets the ways of all of them. A rule with `stop = true` that applies ends the check here too, so the rules after it add no way.

In a rule with `until`, only the line that `pattern` matches notifies you. The other lines of the capture do not.

Only a line that the game sends after the rule is in use can notify you. So a new rule gives no notification for an older line, also if it moves the line to another stream.

### Older lines

The line rules in use decide the streams of each line, also of a line that the journal already holds. So you can write a rule after a scene, and the older lines go into the stream of the rule too. If you remove a rule, its lines go back to `main`, unless another rule sends them elsewhere.

The server judges the older lines again after a change of a rule or of `match_kib`, and also at its start if the files changed while it did not run. The world reads nothing from the game in that time, and `mu config reload` ends after it. A change that cannot move a line, such as a new `style`, does not start this work.

After such a change, this happens in an open client:

- The client reads the lines again at once, and each pane goes to its newest line. An open search view, the text in your editor and an edit of the layout stay.
- A line that you read stays read in its new streams. A line that you did not read stays unread, with one exception: if you already read a newer line of the stream that it moves to, it counts as read.

The lines of a world that you remove go to `main`. If you add the world again under the same name, its rules apply to these lines again.

A rule can fail on an older line, for example because a match passes the backtrack limit. The server then writes one warning for the rule to its log, and records no script error in the journal. If one match on an older line takes more than 250 ms, the rule does not run on the rest of the older lines. Those lines stay as the other rules leave them until the next change of the rules, also after a restart of the server. The rule runs again on the next new line.

### Long lines and slow rules

A pattern and an `until` see only the first `match_kib` KiB of the text of a line without its color codes. A KiB is 1,024 bytes, and a character such as `é` takes 2 bytes. mu cuts the text at a character boundary, so no character is cut in two. On a longer line, `$` matches at the cut, not at the end of the line, and a word after the cut does not match. The line itself is not cut: the stream and the screen hold all of it. If a rule must see more of a line, set `match_kib` up to 32.

```toml
# characters/alpha/aria.toml
match_kib = 16
```

For the streams, the server records one script error that names the rule in each of these cases:

| Case | A `pattern` | An `until` | The rule |
|---|---|---|---|
| A match passes the backtrack limit of 1,000,000 backtracks | Counts as no match | Counts as no match, and the capture goes on | Stays on |
| The regex engine fails in another way | Counts as no match | Counts as no match, and the capture goes on | Stays on |
| One match takes more than 250 ms | Keeps the result of the match, and starts no capture | Keeps the result of the match, and the capture ends | Off until the world connects again |
| The regex engine panics | Counts as no match | The capture ends | Off until the world connects again |

In each case, the later rules still run on the line, unless the rule applies to the line and has `stop = true`. A match that passes the backtrack limit or fails, and also takes more than 250 ms, records both errors, and its rule goes off. The server records each kind of error once for each rule, until the world connects again. A rule that is off does not run. A reload that changes the rules turns each rule on again. A capture whose rule goes off ends at that line, and that line keeps the streams of the capture. `mu world match` applies the same rules, and prints each error on stderr.

mu does not stop a match in the middle. It measures the time of each match after the match ends. So the first slow match of a rule still holds up the world until it ends, and only then does the rule go off.

For the styles, each client runs the patterns itself, with limits of its own. A rule gives no style anymore in each of these cases:

- A match passes the backtrack limit, or the regex engine fails or panics.
- The matches of the rule take more than 250 ms on one line. mu measures the time after each match.
- The matches of the rule take more than 1 second on one page of a pane.
- The matches of the rule take more than 1 second on the new lines of one update of the screen.

The client then shows one warning that names the world, the rule and the cause. The streams of the rule stay as they are, and so do the styles of the other rules. The rule gives no style until the style rules of the world change or the client starts again. A connect does not turn it on, because the pane can still hold the line that failed.

### Names from the match

An entry of `stream` with `$` is a template. `$1` is the text of group 1, `$name` and `${name}` are the text of a named group, and `$$` is one `$`. A group that did not take part in the match gives an empty text. Write `${1}a` for group 1 and then `a`, because the longest name wins in `$1a`.

A stream name has 1 to 64 characters from `a` to `z`, `0` to `9`, `-` and `_`, and starts with a letter. It cannot be a word of the layout sentences, such as `with` or `above`. mu turns each upper-case letter of a name to lower case, so `chan-$1` gives `chan-public` for `[Public]`. A layout sentence is split at spaces, so mu turns each space of a name from a template into `__`. Thus `chan-$1` gives `chan-rp__requests` for `[RP Requests]`. A fixed name with a space is an error. A prefix such as `chan-` keeps the names of one rule together, and an output can show all of them with `show = ["chan-*"]` in its table.

Only the client writes the streams `notices` and `sent`. So a fixed name of a rule cannot be `notices` or `sent`, and such a rule is an error.

If a template gives a name that is not valid, such as `chan-role.play`, the rule does not add that name. The other names of the rule and the streams of the other rules stay. The names `notices` and `sent` from a template are also bad. The server records one script error that names the rule and the name. The error shows at most the first 64 bytes of the name, and `…` for the rest. The server records no other such error for that rule until the world connects again or a reload changes the line rules of the world.

### Captures of several lines

If a rule has `until`, the line that matches `pattern` starts a capture. The rule adds the same streams to each later line from the game. The first later line that matches `until` is in the capture and ends it. The line that starts a capture does not end it. A capture also ends when it holds `lines` lines, and when the world disconnects. If all names of the first line are bad, the rule starts no capture.

The other rules still run on the lines of a capture. So several captures can run at one time, and each one ends on its own. If the rule of the capture has `stop = true`, no later rule runs on its lines. If an earlier rule with `stop = true` matches a line, the capture does not see that line. The line does not count against `lines`, and cannot end the capture.

```toml
# global.toml
[rules.who]
pattern = '^Player Name'
until = 'players are connected\.$'
stream = "who"
```

### The line rules of the built-in types

Each built-in type has the rules `mux-page`, `mux-channel` and `mux-connect`. The type `aresmush` also has `mux-ooc`. The first two give pages and channel lines streams of their own, with no rule of yours. The other two say that a line is no [IC line](#ic-lines). Each rule keeps the line in `main`, so a layout with no output for those streams shows the line as before.

| Rule | A line that it takes | What it does |
|---|---|---|
| `mux-page` | A page that you receive or send | Gives the streams `pages` and `main` |
| `mux-channel` | A line of a channel | Gives the streams `chan-<name>` and `main` |
| `mux-connect` | A notice that a character connects or disconnects | Sets `ic = false` |
| `mux-ooc` | The OOC talk of a room on `aresmush` | Sets `ic = false` |

`mux-page` knows the default page format of each server:

| Type | A page that you receive | A page that you send |
|---|---|---|
| `tinymux` | `Bob pages: …`, `From afar, …` | `You paged …`, `Long distance to …`, `You page Bob.` |
| `pennmush` | `Bob pages: …`, `From afar, …` | `You paged …`, `Long distance to …` |
| `rhostmush` | `Bob(B) pages: …`, `From afar, …`, `You sense that Bob is looking for you in …` | `You paged …`, `Long distance to …`, `You notified Bob of your location.` |
| `evennia` | `Account Bob pages: …`, `From afar, …` | `You paged …`, `Long distance to …`, `To (Bob, Carol): …`, `To (Bob, Carol) you paged: …` |
| `aresmush` | `<PM> (to …` | `<PM> (to …` |

An Evennia server itself writes only `Account … pages: ` and `You paged …`. The other forms of `evennia` come from the code of a game.

A whisper, a message about an idle or absent player and a refused page are no pages.

`mux-channel` reads the name of the channel at the start of the line:

| Type | The start of a channel line |
|---|---|
| `tinymux`, `rhostmush`, `evennia` | `[Public] ` |
| `pennmush`, `aresmush` | `<Public> ` |

On `aresmush`, some lines start in this way and are no channel. `<PM> ` is a page. `<OOC> ` is the OOC talk of a room, `<FS3> ` is a roll and `<FS3Combat> ` is a combat message. Each of these last three stays in `main` alone. The rule `mux-ooc` takes the lines with `<OOC> ` out of the [IC lines](#ic-lines). A roll and a combat message can be IC lines. To leave them out, write a rule with `ic = false`.

The game writes a channel with the name `OOC`, `FS3` or `FS3Combat` in the same form. So such a channel needs a rule of your own, and that rule also takes the lines of the room.

A channel name holds 1 to 59 letters, digits, `-`, `_` and spaces, with no space first or last. Another name gets no `chan-` stream, so a connect line that names several channels stays in `main` alone. Each space adds one character to the stream. If the stream is then longer than 64 characters, the line gets none and the server records a script error.

`mux-connect` knows the notices that each server writes in the room. The whole line must be a name of 1 to 64 characters and then one of these texts:

| Type | The text after the name |
|---|---|
| `tinymux`, `rhostmush` | `has connected.`, `has reconnected.`, `has disconnected.`, `has partially disconnected.` |
| `pennmush` | The four texts of `tinymux`, and `has partially HIDDEN-disconnected.` |
| `evennia` | `has entered the game.`, `has left the game.`, and `has left the game (…).` with a reason |
| `aresmush` | `has connected.`, `has disconnected.`, `has connected here.`, `has disconnected here.` |

A line that only looks like a channel line, such as `[Weather] Rain`, gets a `chan-` stream too. In the same way, a pose that starts like a page can get `pages`. A game can change its formats. Its lines then get no stream from these rules, so write a rule of your own.

To turn a rule off, put its name in `disable.rules`. In `global.toml`, this turns it off for every world:

```toml
# global.toml
[disable]
rules = ["mux-channel"]
```

A rule of yours with the name of a built-in rule replaces the whole built-in rule, so give it its own action. With no action, it does nothing, and mu gives no error. A rule of yours with `stop = true` ends the check before the built-in rules, so the line leaves `main` if your rule does not name it. `mu world show` lists the built-in rules with the source `built-in <type>`.

### Try the rules

`mu world match` reads lines from stdin as lines from the game of one world. For each line, it prints the streams with commas between them, a tab, and the line. It prints each script error on stderr. It needs no server.

```text
$ printf '[Public] hi\nBob says, "hi"\n' | mu world match alpha/aria
chan-public,main	[Public] hi
main	Bob says, "hi"
```

A line of a channel inside a WHO list gets the streams of both rules:

```text
$ printf 'Player Name\n[Public] hi\n2 players are connected.\n' | mu world match alpha/aria
who	Player Name
who,chan-public,main	[Public] hi
who	2 players are connected.
```

With `--styles`, the command prints the styles in place of the streams. For each text that a rule styles, it prints the name of the rule and the place of the text. The place is the first character and the end. The style follows. The first character of a line has the number 0:

```text
$ printf 'Aria waves to Bob.\nBob smiles at Aria.\nhello\n' | mu world match alpha/aria --styles
me 0-4 fg=yellow bold	Aria waves to Bob.
me 14-18 fg=yellow bold	Bob smiles at Aria.
	hello
```

With `--notify`, the command prints the ways in place of the streams, in the order `notice`, `bell`, `desktop`. A line that does not notify you has no text before the tab. With the rule `me` of [A notification for a line](#a-notification-for-a-line), this is the result:

```text
$ printf 'Hi Aria\nhello\n' | mu world match alpha/aria --notify
bell,desktop	Hi Aria
	hello
```

## The names of players

The client completes [the names of players](/guides/client/#the-names-of-players) in a page or a whisper. The table `[names]` tells mu how a game writes them. A built-in type sets both lists for its server, so most games need no change. If a game has its own commands or its own page format, set them in its game file:

```toml
# games/alpha.toml
[names]
commands = ["p", "page", "w", "whisper", "+mail"]
patterns = ['^([^,:="]+?) beeps you', '^([^,:="]+?) pages: ']
```

- `commands` holds the commands whose text up to the first `=` is a list of names. A command has 1 to 32 characters, with no space, no comma, no `=` and no double quote. It does not start with `/`. The case does not matter.
- `patterns` holds regexes in the syntax of a line rule. mu tries them in order on each line from the game. The first one that matches gives the sender in its group 1.

Each list holds at most 32 texts. A list in a later layer replaces the whole list of the layers before it. So add your command or your pattern to the list of the type, as the example does. `mu world show` prints the lists in use. An empty list turns that part off.

A name has 1 to 64 characters. It holds no comma, no `=` and no double quote. It also holds none of `[`, `]`, `(`, `)`, `{`, `}`, `%`, `\` and `;`, because a game can run a text with them as code. If group 1 gives another text, the line gives no name.

A reload applies a change to an open session. If a pattern passes the limits of [Long lines and slow rules](#long-lines-and-slow-rules), it goes off until the world connects again. The server then writes one warning to its log.

`mu world match --names` shows what the patterns and the rows of the list find. For each line of stdin, it prints the name or nothing, a tab, and the line. It runs no line rule:

```text
$ printf 'Bob pages: hi\nhello\n' | mu world match alpha/aria --names
Bob	Bob pages: hi
	hello
```

### Pages and replies

Two more keys of `[names]` serve the [tabs of a group](/guides/layouts/#tabs-of-a-group). The key `pages` finds the other persons of a page, and `reply` is the page form that `pane-tab-send` writes. A built-in type sets both for its server. If a game has its own page format, set them in its game file:

```toml
# games/alpha.toml
[names]
reply = "page {names}={text}"
pages = [
  '''^(?:To \(([^)]*)\), )?([^,:="]+?) pages: ''',
  '''^You paged \(?([^)']+?)\)? with ''',
]
```

- `reply` is a text of at most 128 characters. It holds `{names}` one time and then `{text}` one time, no other `{` or `}`, and no control character. `pane-tab-send` puts the names of the tab, joined by `, `, in place of `{names}`, and its text in place of `{text}`. An empty text means that the world has no page form, so `pane-tab-send` refuses to send to it.
- `pages` holds at most 32 regexes in the syntax of a line rule, and each one has a group 1. mu tries them in order on each line from the game, and the first one that matches decides. Each group of the match that took part gives a list of names, which commas and the word ` and ` split. mu trims the spaces and leaves out your own character. At the end of a name, it also removes a text in parentheses, angle brackets or square brackets. Examples are the alias in `Bob(B)` and the mark in `Ann[Web]`. A name follows the rules of a name above.

A later layer replaces the whole value of each key. `mu world show` prints both keys with the layer that gave each. A value that breaks a rule is an error that names the file and the field. The type `tinymux` sets `reply = "page {names}={text}"`, and `pennmush` and `rhostmush` take it from `tinymux`. The types `evennia` and `aresmush` set the same form. The server finds the names of a page when it sends a line to a client, and it does not keep them in the journal.

`mu world match --pages` shows what the page patterns find. For each line of stdin, it prints the names joined by `+`, or nothing, a tab, and the line. It runs no line rule, and it cannot run together with `--names`:

```text
$ printf 'Bob pages: hi\nTo (Aria, Jo Ann), Bob pages: yes\nhello\n' | mu world match alpha/aria --pages
Bob	Bob pages: hi
Jo Ann+Bob	To (Aria, Jo Ann), Bob pages: yes
	hello
```

### The list of the players

The client also completes the names of the players that are online. The table `[names.who]` tells mu how to ask the game for them. A built-in type sets it for the stock reply of its server.

```toml
# games/alpha.toml
[names.who]
command = "WHO"
first = '^Player Name +On For +Idle'
row = '^(\S+) +\d\d:\d\d'
last = 'players? logged in'
auto = false
```

| Field | Meaning |
| --- | --- |
| `command` | The line that mu sends to the game |
| `first` | A regex that finds the first line of the reply |
| `row` | A regex whose group 1 is the name in a row |
| `last` | A regex that finds the last line of the reply |
| `auto` | Whether mu sends `command` after each login. The default is `true` |

The layers of a world together set all of `command`, `first`, `row` and `last`, or none of them. A part of them is an error. A layer can change one field. A shared plugin cannot set this table.

mu sends `command` after the login, and when you ask with [`/players-refresh`](/guides/client/#the-names-of-players). A world with no login gets the command only when you ask. You see the command in the stream `sent`. The reply goes to the stream `__player_names` and to no other stream. Line rules and scripts do not run on it. To read the reply, show that stream in an output by its exact name. A stream whose name starts with `__` belongs to mu, so a rule or a script cannot name it.

A reply ends at its last line, after 500 lines, or 10 seconds after its first line. If a hidden reply ends with no last line, the server records one script error that names `names.who.last`. If no first line comes within 10 seconds, mu stops waiting. A `command` that you type yourself shows its reply as usual.

A pattern of the list that fails goes off until the world connects again. A reload that changes the table `names.who` turns each of its patterns on again.

## Quotes of the log

The client can send lines of the log of a world back to the game. Such a send is a quote. The part [A quote of the log](/guides/client/#a-quote-of-the-log) of the client guide tells how to make one. The table `[quote]` tells mu how a world takes a quote. A built-in type sets the table for its server, so most games need no change. A game file, a type in `types/`, a character file or `global.toml` can set each field:

```toml
# games/alpha.toml
[quote]
prefix = "@emit "
max_bytes = 3000
wait_ms = 500
header = "--- replay starts ---"
footer = "--- replay ends ---"
exclude = ['^\[Public\] ', '^<OOC> ']

[quote.escape]
"%" = '\%'
"[" = '\['
"]" = '\]'
```

| Field | Meaning | Default |
| --- | --- | --- |
| `prefix` | The text that stands before each text of a quote. It has at most 64 characters and no control character | Empty |
| `escape` | A table. Each key is one character, and its value is the text that takes the place of that character in a quoted line. A value has 1 to 8 characters. The table has at most 32 entries, and no key or value holds a control character | Empty |
| `max_bytes` | The most bytes of one text of a quote, from 0 to 65536. With 0, each line is one text | 0 |
| `wait_ms` | The wait between two texts of a quote, in milliseconds, from 0 to 60000 | 1000 |
| `header` | The text that goes to the game before the lines of a quote. It has at most 256 characters and no control character | Empty |
| `footer` | The text that goes to the game after the lines of a quote. It has the same limits as `header` | Empty |
| `exclude` | Regexes in the syntax of a line rule. The list has at most 32 texts | Empty |

If `max_bytes` is above 0 and the world has a [line break](#the-line-break-of-a-world), mu joins the lines of a quote into groups. One group is one text, with the line break of the world between two lines. A text has at most `max_bytes` bytes. That count holds the prefix, the lines after the escape and each line break. A line that is longer than the limit goes alone, and mu does not cut it. Choose a value below the buffer of the game, because a game cuts a longer result with no error.

The header and the footer tell the other players where a quote starts and ends. An empty text means that the quote has none. Each one is a send of its own with the prefix before it, and mu never joins it with a group of lines. The escape table does not apply to them, because you wrote them and not another player. So the game can run code in them, such as a color code. If the `charset` of the world is `iso-8859-1`, use only characters of that set. The game gets a `?` for each other character. To turn off a header that a game file sets, set `header = ""` in the character file. To leave it out of one quote, drop it in the [review step](/guides/client/#a-quote-of-the-log).

The patterns of `exclude` name lines that are not part of the scene, such as the lines of a public channel. The search view for a quote opens on the [IC lines](#ic-lines), and a line that a pattern of `exclude` matches is none.

The table `quote` merges field by field, as each table does. But a field in a later layer replaces the whole value of the layers before it, and that holds for the table `escape` and for the list `exclude` too. So if a game needs one more entry, copy the entries of its type and add yours. `mu world show` prints the seven values in use and the file that set each one. `mu config reload` applies a change at once.

The built-in types set these values:

| Type | `prefix` | `max_bytes` | `escape` |
| --- | --- | --- | --- |
| `tinymux`, `pennmush`, `rhostmush` | `@emit ` | 3000 | `\` before each of `%`, `\`, `[`, `]`, `{`, `}`, `;`, `,`, `(`, `)`, `^` and `$` |
| `aresmush`, `evennia` | Empty | 0 | Empty |

No built-in type sets `wait_ms`, `header`, `footer` or `exclude`. On a world of `aresmush` or `evennia`, the game reads each line of a quote as a command, until you set a prefix for that game. The same is true for the header and the footer.

A prefix such as `@emit ` makes the game evaluate the text after it. Other players wrote the lines of the log. If a world has such a prefix and no escape table, the game runs the code in each quoted line as your character. A line with `[` and `]` can call a function of the game, and `%` can read a value of your character. The escape table puts a `\` before each character that starts an evaluation, so the game shows the line as its text. If you set a prefix that evaluates its text, also set the escape table that the server of that game needs. The characters of the built-in table are the list of the function `escape()` of TinyMUX.

## IC lines

An IC line is a line that is in character: a part of the scene. The [search view](/guides/client/#the-search-view) can show only the IC lines, so that you can quote a scene with no page and no reply of `WHO` in it. mu finds them each time that you search. So a change of these settings also acts on the lines that the log already holds, after `mu config reload`.

A line of the game is an IC line if all of these points are true:

- Its one stream is `main`. So a page or a channel line of the built-in rules is none.
- No pattern of [`quote.exclude`](#quotes-of-the-log) matches it.
- No line rule says `ic = false` for it.
- It is no text of a login: it did not come between a disconnect and the next connect, and it came `ic.login_ms` or later after the login.
- It is no answer to a command: it came `ic.answer_ms` or later after your last line, or that line was a scene command.
- If it has no visible text, the nearest lines with text before and after it are both IC lines.

A line that you sent is never an IC line.

### The table ic

```toml
# games/alpha.toml
[ic]
commands = ["+spose"]
answer_ms = 1000
login_ms = 2000
```

| Field | Meaning | Default |
| --- | --- | --- |
| `commands` | The scene commands: the commands that talk, pose or emit in a room. The list of one layer has at most 32 items. An item has 1 to 32 characters, no space and no control character | The list of the type |
| `answer_ms` | How long after your last line a line of the game counts as the answer to it, in milliseconds, from 0 to 10000. With 0, no line counts as an answer | 1000 |
| `login_ms` | How long after a login a line of the game counts as text of the login, in milliseconds, from 0 to 10000. With 0, no time counts. The login screen is then still not IC if the world has a stored login. With no stored login, mu records the connect before the login screen, so only this time takes the screen out | 2000 |

A scene command with no letter and no digit, such as `:`, is a mark. A line that you send matches it if the line starts with that mark. Any other scene command is a word. A line matches it if its first word is that word, in upper or lower case. A switch after the word does not matter, so `@emit/room Rain falls.` matches `@emit`.

If your game has a pose command of its own and `commands` does not name it, mu takes the pose that comes back for an answer, and leaves it out. So add the command to the list. The list of a game does not replace the list of the type, as the other lists do. The items add up over the layers, and you name only the new ones. No layer can remove an item. `mu world show` prints the whole list and each layer that gave an item.

The built-in types have these scene commands:

| Type | Scene commands |
| --- | --- |
| `tinymux`, `rhostmush` | `"`, `:`, `;`, `\`, `say`, `pose`, `emit`, `@emit`, `@nemit`, `@fsay`, `@fpose`, `@femit`, `@oemit` |
| `pennmush` | The list of `tinymux`, and `semipose`, `@nsemit`, `@remit`, `@lemit` |
| `evennia` | `"`, `'`, `:`, `say`, `pose`, `emote`, `emit`, `@emit` |
| `aresmush` | `"`, `:`, `;`, `\`, `'`, `>`, `say`, `pose`, `emit`, `ooc`, `scene/emit` |

If a world has no scene command, mu cannot tell a pose from another command. No line of that world then counts as an answer.

A pose of another player that comes within `answer_ms` after your `WHO` is also left out. If you miss a line, show the kind `game lines` in the search view, which holds each line of the game.

### A rule for the IC lines

The action `ic` of a [line rule](#line-rules) takes a line out of the IC lines, or keeps it. Some games draw a line between two poses. This rule takes that line out:

```toml
# games/alpha.toml
[rules.pose-separator]
pattern = '^-{5,}$'
ic = false
```

The rules run in their usual order, and the first rule with `ic` that matches decides. A rule with `stop = true` that matches ends the check. So a rule with `ic = true` keeps a line that a later rule takes out:

```toml
# characters/alpha/aria.toml
[rules.dice]
pattern = '^<OOC> Bob rolls'
ic = true
```

`ic = true` wins only against a later rule. It does not bring back a line that `quote.exclude` names, the text of a login or the answer to a command. A rule with `ic` and no other action changes no stream and no color.

A search runs these patterns, not the arrival of a line. If a match fails, it counts as no match. If one match takes more than 250 ms, the server records an error, and the pattern is off for the rest of that call of the search.

## Pictures

A line of a game can hold the URL of a picture. The client can show the picture under the line, in a terminal that supports the kitty graphics protocol. This is off until you turn it on. To turn it on for all worlds, add this table to `global.toml`:

```toml
# global.toml
[images]
mode = "fetch"
```

| `images.mode` | Meaning |
|---|---|
| `"off"` | The default. The server asks no host for a picture, and the line shows only its text |
| `"fetch"` | The server gets a picture when a client shows its line |

You can set the mode in the file of a type, a game or a character too. A shared plugin cannot set it. `mu config reload` applies a change at once, also to the lines that a client reads again.

Think about these points before you turn it on:

- Another player can write the URL. The host of the picture sees the network address of the machine where your server runs, and the moment when you first look at the line.
- The server refuses a private, a local and a reserved address. It cannot see that a public address belongs to a machine in your own network. Such a machine can get a request if it answers `https` on port 443 with a certificate that your system trusts.

The server takes only an `https` URL on port 443 with no user name and no password, and the path must end in `.png`, `.jpg`, `.jpeg`, `.gif` or `.webp`. It takes the first 4 such URLs of a line. The guide [The server process](/guides/server/) tells where the server keeps the pictures.

## Lua scripts

A script is a file of Luau source text. Luau is a dialect of Lua that comes from Lua 5.1. It has one number type, no bit operators and no `goto`, and it adds `continue` and `+=`. A script changes, drops or refuses a line of input before the game gets it. The scripts of a layer are the files of one directory:

| Directory | The layer |
|---|---|
| `scripts/global/` | Every world |
| `scripts/types/<name>/` | The type `types/<name>.toml` |
| `scripts/games/<game>/` | The game `games/<game>.toml` |
| `scripts/characters/<game>/<character>/` | The world `<game>/<character>` |

The name of a script file is the name of the script and then `.lua`. A name holds 1 to 64 characters of `a` to `z`, `0` to `9`, `-` and `_`. The server ignores a file whose name starts with `.` and a file that does not end in `.lua`. A Lua file with any other name is an error, and so is a Lua file of a type, a game or a character that has no TOML file. `scripts/global/` needs no `global.toml`.

This script sends each line that starts with `((` as an out-of-character line:

```lua
-- scripts/global/ooc.lua
mu.on_input(function(line, origin)
    if line:sub(1, 2) == "((" then
        return "ooc " .. line
    end
end)
```

### The input function

The server runs the text of a script once when the world loads it. A script calls `mu.on_input` one time at most, with its input function. The server calls that function with each line that a client or a handler sends to the world. It also gives the origin of the line: `player`, `script` or `system`. The login line, a keepalive NOP and an anti-idle line do not go to the input functions.

The value that the function returns decides what happens to the line:

| Value | What happens |
|---|---|
| Nothing, or `nil` | The line goes on as it is |
| A string | The line goes on with that text |
| `false` | The server drops the line. The game does not get it, and no client sees it |
| `mu.refuse(text)` | The server refuses the line. The game does not get it, and each client shows `text` and the line |

Any other value is an error of the script.

### The idle function

A script calls `mu.on_idle` one time at most, with its idle function. A script can have an input function, an idle function, or both. When the anti-idle time of a world ends, the server calls the idle functions with `anti_idle.command`. They run in the run order of the input functions, and each function gets the text that the function before it gave. The value that the last function gives decides the anti-idle line:

| Value | What happens |
|---|---|
| Nothing, or `nil` | The line goes on as it is |
| A string that is not empty | The line goes on with that text |
| `false`, or an empty string | The server skips the line this time |
| `mu.refuse(text)` | The server sends no line, and records a script error |

Any other value is an error of the script.

If no line goes out, for a skip, a refusal or an error, the anti-idle time still starts again. So the next try comes after `anti_idle.seconds`. A skip with `false`, a refusal or an error ends the run. An empty string does not end the run: the next function gets the empty string.

### The run order

The scripts of the character run first, then the scripts of the game, then the scripts of `scripts/global/`. The scripts of the types run last, from the type of the game to the last type of its chain. In one directory, the scripts run in the byte order of their file names, so `10-a.lua` runs before `9-b.lua`. Each function gets the text that the function before it gave. A drop, a refusal or an error ends the run for that line. A script that replaces an inherited script runs in the place of that script.

### What a script can use

A script gets the Lua libraries `string`, `table`, `math` and `utf8`, and the base functions that read no file and load no code. It does not get `os`, `debug`, `coroutine`, `bit32`, `buffer`, `vector`, `getfenv`, `setfenv` or `loadstring`. Each script has its own global names, so one script cannot read or change the names of another.

The function `require` takes the name of a built-in module, such as `require("@mu/mux")`, and returns the module. The binary holds each built-in module. `require` does not read a file of the configuration directory. Each script gets its own copy of a module, and the text of a module runs once for that script. A module runs under the limits of the script that loads it.

The table `mu` holds the functions of the server:

| Name | What it is |
|---|---|
| `mu.on_input(function)` | Registers the input function of the script |
| `mu.on_idle(function)` | Registers the idle function of the script |
| `mu.refuse(text)` | The value that refuses a line |
| `mu.world` | The world: `name`, `id`, `game`, `character`, `types` and `login`. `name` is the name of the world, such as `alpha/aria`. `id` is the id of the world, a text of 26 characters that never changes. In an earlier version, `id` held the name, so a script that read `mu.world.id` for the name now reads `mu.world.name`. In `mu world input` and `mu world match`, which ask no server, `id` holds 26 zeros. `types` lists the type chain. `login` is the login name, or `nil` |
| `mu.time()` | The time of the server, in seconds since the Unix epoch |
| `mu.log.debug(text)`, `mu.log.info(text)` | Writes a line to the log of the server. `print` does what `mu.log.info` does |
| `mu.log.warn(text)`, `mu.log.error(text)` | Records a script error with the name of the script and the text, which each client shows |

The server cuts a log text and the text of a refusal at 1024 characters. One call of an input function writes 100 log lines at most. The server then records one warning and drops the rest. A script never gets a password.

### Limits and errors

Each script has the same limits, also a script that you wrote:

- One call of an input function or an idle function runs 1,000,000 steps at most. A step is one turn of a loop, one call or one return of a function, or one try of a pattern match. `pcall` does not end the stop.
- One call of a function runs for 1 second at most. The server reads the clock once in each 256 steps. A library function that runs with no step, such as `table.sort` on a large table, runs to its end.
- The Lua values of the scripts of one world together use 16 MiB of memory at most.
- A call of more than 250 ms is slow.

If a function ends with an error, the server holds the line: the game does not get it. The server records one script error that names the script, the place of the error and the held line, and the script stays on. If a call passes the step limit, the time limit or the memory limit, the server also holds the line, and turns the script off. If a call is slow, its result stands for that line, and the server turns the script off. A script that is off does not run, and the other scripts do. When a script is off, both its input function and its idle function are off. So a script that is off does not change or skip the anti-idle line, and the server sends `anti_idle.command` as it is. It is on again when the world connects again, or when a reload loads the scripts of the world again.

If a function returns text with a line break, the server drops the line and records a script error.

If a script does not load at the start of the server, for example because of a syntax error, the server leaves that script out. It records a script error that names the file and the line, and the other scripts of the world run.

### Try the scripts

`mu world input` reads lines from stdin as lines of input for one world, with the origin `player`. It runs the scripts on each line, and prints each line that the game gets on stdout. It prints each refusal, each script error and each log line on stderr. It needs no server. If a script does not load, the exit status is 1.

```text
$ printf '((brb\nlook\n' | mu world input alpha/aria
ooc ((brb
look
```

`mu world input --idle` reads no stdin. It runs the idle functions once on `anti_idle.command` of the world, whatever the mode of `anti_idle`, and prints the line that the game gets. For a skip, it prints nothing. If the world has no anti-idle command, it prints an error, and the exit status is 1.

```text
$ mu world input alpha/aria --idle
@@
```

On a terminal, both commands show each control character of a line, except a tab, as the character U+FFFD. So an escape sequence in a line cannot change what the terminal shows. In a pipe or a file, the output holds the exact text of each line.

### A saved script

The server watches `scripts/` of the configuration directory. When you save a script, the server waits until the file had no change for 300 ms. It then makes a pass. A pass reads the directory and loads the scripts of each world whose scripts changed, as `mu config reload` does. You do not run a command. The connection stays open, and each script starts new, so a value that a script kept is gone.

Each world whose scripts a pass applies records one system line in its journal: `scripts changed, applied`. Each client shows the line in the panes of the world. `mu config reload` records the same line for each world whose scripts it applies. A world whose scripts did not change records nothing, and keeps the values of its scripts.

If a script does not load, the world keeps each script as it was. The world records a script error that names the file and the line, and the server writes a warning to its log. The world records no system line. After you fix the script and save it, the next pass applies it.

A pass changes only the scripts. The scripts come from the files as they are at the pass, so a changed `extends`, `disable` or login name applies to the scripts too. A pass does not add or remove a world, or apply another value of a world. It does not change the configuration of a client, or report a change of `server.toml`. Those changes wait for `mu config reload`. If the files of a world are bad at a pass, the world keeps its scripts. The next `mu config reload` names the bad file. A pass does not change a fake world.

A change of a TOML file starts no pass. A save of any file under `scripts/` starts one, also a temporary file of an editor. A pass that finds no changed script does nothing. A script that does not load records its error once: a pass does not load the same text again, but `mu config reload` does. If a file under `scripts/` is bad, for example a script name that is not valid, a pass writes the error to the server log once.

The system can miss a change on a network disk or in a container mount. It does not see a change behind a symbolic link under `scripts/`. If you work there, run `mu config reload` after a save. If the watcher cannot start, for example because the configuration directory does not exist, the server writes one warning and serves on. `mu config reload` then still applies a changed script.

The watcher does not start if another user can write the configuration directory or its `scripts/`. This is the case if the group or others have write access, or if the directory belongs to another user who is not root. The warning names the directory. To repair the access, run `chmod -R go-w` on the configuration directory. If it belongs to another user, change its owner with `chown` first. Then restart the server.

The server makes this check one time, at its start. It does not check the directories and files under `scripts/`. So keep the write access to all of them for yourself.

To turn the watcher off, start the server with `--script-watch off`, as [The server process](/guides/server/) tells.

### The commands of the built-in types

You type page, whisper, pose and emit in their TinyMUX form on each game. The built-in types hold scripts that rewrite these forms into the forms that their games read:

| Type | Script | What it does |
|---|---|---|
| `tinymux` | `mux-emit` | Changes `emit` to `@emit` |
| `tinymux` | `mux-page` | For a page with a comma in its list, joins the names with spaces, and puts a name with a space in double quotes |
| `tinymux` | `mux-whisper` | Does the same for a whisper |
| `rhostmush` | `mux-emit` | Changes one or two `\` to `\\`, and `emit` to `@emit`. It replaces `mux-emit` of `tinymux` |
| `rhostmush` | `mux-page` | For a page with a comma in its list, joins the names with commas, and puts a name with a space in double quotes. It replaces `mux-page` of `tinymux` |
| `aresmush` | `mux-page` | Joins the names of a page with spaces. It refuses a page to a name with a space |
| `evennia` | `mux-pose` | Changes `;` to `:` before `'`, `,` or `:` |
| `evennia` | `mux-page` | Writes `page`, the names with commas, ` = ` and the text. It changes the mark `;` to `:`. It writes `p ;text`, with no name, as `page :text`, which Evennia sends to the last people that you paged. So `page ;)` with no name is sent as a pose |
| `evennia` | `mux-whisper` | Writes `whisper`, the names with commas, ` = ` and the text. It refuses a whisper with a pose |

`pennmush` and `rhostmush` extend `tinymux`, so they also get the scripts of `tinymux`. A script rewrites only a clear form, and each other line goes on as you typed it. The one exception is `p ;text` on `evennia`, which its row above names:

- A page is `p` or `page` in any case, one or more spaces, a list of names, `=` and the text. A whisper is the same with `w` or `whisper`. A command word with a switch, such as `page/noeval`, is not a clear form.
- If the list of names holds a comma, the names are split at each comma. If not, they are split at each run of spaces.
- If the text starts with `:` or `;` after its spaces, that character is the mark of a pose.
- A pose starts with `:` or `;`.
- An emit starts with one or two `\`, or with `emit` or `@emit` in any case and a space.

To turn a script of a type off for one game, put its name in `disable.scripts` of the game file. To turn it off for all worlds, use `global.toml`. To change what it does, add a script with the same name to a layer. Your script runs in its place. A script reads the forms with the module `@mu/mux`:

| Function | What it returns for a clear form |
|---|---|
| `mux.page(line)`, `mux.whisper(line)` | A table with `command`, the word as typed, `names`, a list, `mark`, `:`, `;` or `nil`, and `text` |
| `mux.pose(line)` | A table with `mark` and `text` |
| `mux.emit(line)` | A table with `form`, which is `\`, `emit` or `@emit`, and `text` |
| `mux.join(names, separator, quote)` | The names joined by `separator`. If `quote` is true, a name with a space is in double quotes |

For a line that is not a clear form, each of the first four functions returns `nil`.

Some Evennia games read an emit as `\\` and a space. The game `alpha` extends `evennia`, which has no emit script. This game script gives `alpha` one:

```lua
-- scripts/games/alpha/mux-emit.lua
local mux = require("@mu/mux")

mu.on_input(function(line)
    local emit = mux.emit(line)
    if emit and emit.form == "\\" then
        return "\\\\ " .. emit.text
    end
end)
```

```text
$ printf '%s\n' '\hi' 'p Bob Ann=hi' | mu world input alpha/aria
\\ hi
page Bob,Ann = hi
```

## See the result

To list the configured worlds, run:

```bash
mu world list
```

The verb reads the files and prints the name of each world, one on each line. It needs no server.

Each world also has an id, which `mu` gives it and which never changes. To see the ids, run the verb with `--json`:

```bash
mu world list --json
```

With this flag the verb does not read the files. It asks the running server, so it needs one, and it takes the flag `--server` as the other verbs do. If no server answers, it prints one error and stops with the exit status 1. The output is one JSON array, in the order of the names. Each entry holds three keys:

| Key | What it holds |
|---|---|
| `name` | The name of the world, such as `alpha/aria` |
| `id` | The id of the world, a text of 26 characters. `mu world rename` keeps it |
| `state` | `connecting`, `connected`, `reconnecting` or `disconnected` |

```json
[
  {
    "name": "alpha/aria",
    "id": "01JG3ZK0A1B2C3D4E5F6G7H8J9",
    "state": "connected"
  }
]
```

No command takes an id. Each command names a world by its name.

To see one world after the merge, run:

```bash
mu world show alpha/aria
```

The output is TOML. A comment after each field names the file that set it, or `default`. A comment above each rule and each script names its file. The rules and the scripts are in their run order. `mu world show` does not read the password.

If a file has an error, `mu world list`, `mu world show` and `mu server` print the file, the field and the problem, and stop with the exit status 1.

## Add and remove a world

To add a world, run `mu world add` with its name. For a new game, give the host, the port and the type:

```bash
mu world add alpha/aria --host mux.example.org --port 4201 --type tinymux --login-name Aria
```

The server checks the new world with every check of `mu world list` before it writes. Then it writes `games/alpha.toml` and `characters/alpha/aria.toml`, and applies the new world at once. The command prints each path that it wrote, then `alpha/aria: added`. If a check fails, the server writes no file, and the command prints the file and the field and exits with status 1. The add never writes over a file that is there.

If the game file exists, the add does not change it, and a second character needs no game flag. If you give a game flag, it must equal the value that the world already gets. To change a value of a game, edit its file.

`--tls` writes `enabled = true` in the table `tls` of a new game, and `--tls=false` writes `enabled = false`. With `--login-name` and no `--secret`, the command asks for the password, and the server stores it. `--secret` takes a secret reference such as `env:ARIA_PW`, never the password, and the command then asks nothing. `--secret` needs `--login-name`. A world with neither of them logs in by hand. The guide [Secrets and passwords](/guides/secrets/) tells where the server stores a password.

To remove a world, run:

```bash
mu world remove alpha/aria
```

The server deletes `characters/alpha/aria.toml`, and keeps the game file. It also deletes the item of the password that it stored for the world. If the character file is a link, the server deletes the link and keeps the file that it names. The server also deletes the directory `scripts/characters/alpha/aria` with each script in it. If that directory is a link, the server deletes the link and keeps the directory that it names. To keep the scripts of a character, copy them before the remove. The command prints a line of the table of the next section.

`mu world remove` needs a world that the server lists. For a name that the server does not list, the command prints `<name>: the server lists no world of this name`, exits with status 1, and deletes nothing. A character file with an error is such a case, because the server does not list its world. A file that you wrote and that no reload applied is another one. For such a file, correct the file and run `mu config reload`, and then run the remove. You can also delete `characters/alpha/aria.toml` and the scripts directory of the character by hand.

If nothing listens on the socket, both commands start a server, as `mu client` does. An add or a remove applies only its own world. A change of another file waits for `mu config reload`. Neither command can add or remove a fake world. If the files changed but the server cannot apply the world, the command writes the notice to stderr and exits with status 1.

## Rename a world

To give a world a new name, disconnect it and run:

```bash
mu world rename alpha/aria beta/bryn
```

The command prints `alpha/aria: renamed to beta/bryn`. The world keeps these parts:

- The character file. The server writes `characters/beta/bryn.toml` with the same text, and deletes `characters/alpha/aria.toml`.
- The scripts of the character. The server moves `scripts/characters/alpha/aria` to `scripts/characters/beta/bryn`.
- The password that the server stored. The server stores a new item for the new name, writes its reference into the character file, and deletes the old item. A reference to a secret that you keep stays as it is.
- The layout entries. In each client layer file, the entry of `alpha/aria` in `[world-layouts]` gets the key `beta/bryn`. The entry replaces an older entry of `beta/bryn`. An entry of a game stays.
- The lists of worlds in the layout files. In each file of `clients/layouts`, a pattern of a list `worlds` that is `alpha/aria` becomes `beta/bryn`. A pattern with `*` or `?` stays, and so does each comment. The page [Layouts](/guides/layouts/#a-list-that-names-a-renamed-world) says what this means for an output.
- The key bindings. In each client layer file, a binding such as `world-switch alpha/aria` becomes `world-switch beta/bryn`. The same is true for `world-connect`, `world-disconnect` and `players-refresh`. A binding of another entry stays, also if its text holds the name. So `output-set main worlds alpha/aria` keeps the old name, and you write the new name by hand.
- The history. The journal gives each stored event of the world under the new name.

If the game of the new name has no game file, the server copies the game file of the old game. It also copies the directory `scripts/games/alpha` to `scripts/games/beta`. The command then prints the path of the new game file first. The old game file and its scripts stay.

If the game of the new name has a game file, the server writes no game file and copies no script. The world must then get the same host, the same port and the same TLS value as before.

The renamed world enters the engine as an added world does, so a world with `autoconnect` connects. A world that you add later with the old name starts with no history.

If nothing listens on the socket, the command starts a server, as `mu world add` does. A rename applies only its own world. A change of another file waits for `mu config reload`.

### What a rename refuses

A refused rename changes nothing. The command names the world or the path on stderr and exits with status 1. The server refuses a rename in each of these cases:

- The world is connecting or connected, or it waits to connect again. Disconnect it first.
- The old name is no world of a character file, or it is a fake world.
- The new name equals the old name, or a world has the new name.
- A file or a directory is at a path that the rename writes, such as `characters/beta/bryn.toml` or `scripts/characters/beta/bryn`.
- A path that the rename moves or copies is a symbolic link. These paths are the character file, its scripts directory, the game file and the scripts directory of the game.
- The game of the new name gives another host, another port or another TLS value. The TLS value is `tls.enabled` and `tls.pin`.
- A client layer file does not read as TOML.
- A layout file does not load, also if no client uses that layout. For a file in an old form, the error names `mu migrate --apply`.
- The server cannot read the directory `clients`, or one of its directories `devices`, `surfaces`, `kinds`, `os` and `layouts`.
- The journal holds the history of an earlier world with the new name. That history stays with the earlier world.
- The server must move an item of a password, and it has no store for passwords or cannot read the password.
- The secret is a 1Password reference, and the server cannot ask 1Password whether it made the item. The server asks with `op item get`.
- The server waits for a restore of the journal.

### A rename that does not finish

The rename runs its steps in this order:

1. It stores the new item of the password.
2. It copies the game file and the scripts of the game, for a new game.
3. It writes the new character file.
4. It moves the scripts of the character.
5. It writes the new name into the client files: the layout entries, the key bindings and the lists of worlds of the layout files.
6. It gives the journal the new name.
7. It deletes the old character file, applies the new world, and deletes the old item of the password.

If one of the steps 1 to 6 fails, the server undoes each step before it. The error names the step that failed. If an undo also fails, the error names each path and each reference that the server left. If the server cannot add the world again, the error says so, and the server does not list the world. `mu config reload` then adds it.

If you change a client file that names the world while the rename runs, step 5 fails and the file keeps your change. Run the rename again. If you change such a file after step 5 and step 6 fails, the file also keeps your change, and the error names it. It then holds the new name of the world, unless your change removed it.

The server checks each of these files directly before it writes the file. If you save a change in the short time between the check and the write, the change is lost, and no message says so.

After step 6, the rename stays. If a part of step 7 fails, the command prints the line of the rename, writes a notice to stderr and exits with status 1. The notice names what the server left: the old character file or the old item. Delete it by hand. If the old character file stays, `mu config reload` adds the old world again.

A crash of the server or of the machine runs no undo. This table gives the repair, where `<old>` and `<new>` are the two names:

| The server stopped after | What you find | Repair |
|---|---|---|
| Step 1 | An extra item of `<new>` in the secret store | Delete the item in the secret store |
| Step 2 or step 3 | Both character files, and the scripts at `<old>` | Run `mu world remove <new>` |
| Step 4 or step 5 | Both character files, and the scripts at `<new>` | Move the scripts directory back to `<old>`, then run `mu world remove <new>` |
| Step 6 | Both character files, and the history at `<new>` | Run `mu world remove <old>` |
| Step 7 | Only `<new>`, and the old item of the password | Delete the old item in the secret store |

In the row for step 4 or step 5, move the scripts first, because `mu world remove` deletes the scripts directory of the world that it removes. A crash in step 5 or after it can also leave `<new>` in some files under `clients/`. If you go back to `<old>`, write `<old>` again in the tables `[world-layouts]`, in the key bindings and in the lists `worlds` of these files.

## Import the worlds of BeipMU

`mu world import beipmu` reads the configuration file of BeipMU and adds one world for each character. The file of BeipMU is `Config.txt`, in the folder of BeipMU. The command reads the file on the machine where you run it, and the server gets the worlds. So a [device](/guides/devices/) with the scope `owner` can also run it.

First, look at the worlds that the file gives:

```bash
mu world import beipmu Config.txt --dry-run
```

The command then reaches no server and writes nothing. It prints one line for each world, with its address, its character set and whether it has a login, such as `alpha-mush/aria: mux.example.org:4201, iso-8859-1, login`. Then add the worlds:

```bash
mu world import beipmu Config.txt
```

The server adds each world as `mu world add` does, and stores each password in [its secret store](/guides/secrets/). The command writes no password into a file and prints none. BeipMU keeps its passwords as plain text in `Config.txt`, so keep that file private.

The name of a server gives the game, and the name of a character gives the character. Each is in lowercase, and each run of characters that are not ASCII letters or digits is one `-`. So `Liberation MUSH` gives `liberation-mush`, and `J'onn` gives `j-onn`.

Two names can give the same part of a world name, for example `Aria` and `aria`, or `Ben Reilly` and `ben-reilly`. The first in the order of the file keeps the part, and the next get `-2`, `-3` and so on. This applies to the games of the whole file and to the characters of one server. If you change the order in BeipMU, a character can get another name on a later import.

To import only some worlds, give `--include` and `--exclude`. Each takes a regex that matches the world name as the command prints it, such as `alpha-mush/aria`. The regex has the syntax of the [line rules](#line-rules), matches anywhere in the name, and does not look at case. Use `^` and `$` to anchor it. You can give each flag more than once. With no `--include`, the import takes every world. If `--include` and `--exclude` both match a world, `--exclude` wins. For example, BeipMU names a new character `Unnamed`, and this command leaves out each such character:

```bash
mu world import beipmu Config.txt --exclude '/unnamed$'
```

The command prints how many worlds the filter left out, and names each pattern that matches no world. A world that the filter leaves out gets no line of output. The filter changes no name. If the match of a pattern fails, for example because it takes too long, the command says so. The failure counts as no match for `--include` and as a match for `--exclude`. The notes about a server and the counts of triggers and other entries are about the whole file. So they also include the worlds that the filter leaves out.

The import takes these settings:

| BeipMU | mu |
|---|---|
| `Host` | `host` and `port` |
| `TLS` | `tls.enabled` |
| `Encoding` | `charset`: `utf-8` for UTF-8, else `iso-8859-1` |
| `Connect` and `Password` | `login.name`, `login.template` and `login.secret` |
| `IdleEnabled`, `IdleTimeout`, `IdleString` | `anti_idle` in the mode `idle` |
| `ConnectAtStartup` | `autoconnect` |

Each new game extends the type `tinymux`. To use another type, give `--type`. To change the type of one game later, edit its file.

The login comes from the connect string. The import takes a line of a connect word and the placeholders, such as `connect %NAME% %PASSWORD%`. It also takes a line of three words, such as `connect Aria <password>`. The connect words are `connect`, `conn`, `con`, `co`, `cd` and `ch`. For any other connect string, the world has no login, and it logs in by hand. The command names each such world and the reason. The import cannot read the connect string, or it is empty. Or the character has no name or no stored password, or no line has a form that mu can take. If the import does not take an anti-idle line, the command also says why. The import cannot read the line, or it is empty, has a line break or holds the password. Or its time is no number or over 1440 minutes. No message shows a value from the file. It also names each setting that it does not take, and counts the triggers, aliases, keyboard macros and puppets.

BeipMU does not check certificates by default, and mu always does. For a TLS game whose certificate the roots of the system reject, the command shows the fingerprint and asks. Compare the fingerprint with the one that the owner of the game gives. Type `y` or `yes` to pin it. With any other answer, the command writes no pin, and the world cannot connect until you [pin the certificate](#tls-and-the-pin).

The import changes no world that exists. If you add a character in BeipMU later, run the command again. For a game that exists, its host, port and TLS must agree with the file, and its type, character set and pin stay. If a server has no store for passwords, the command adds nothing.

## A change while the server runs

To make the server apply a change of its worlds, run:

```bash
mu config reload
```

The command applies the client layers and the worlds. It prints one line on stdout for each world that it changed:

| Line | What happened |
|---|---|
| `<world>: added` | The world is new. With `autoconnect = true`, it connects. Otherwise it waits for a client to ask it to connect |
| `<world>: changed, applied` | No value waits. The world keeps its open session |
| `<world>: changed, applied, port applies at the next connect` | The open session takes the other new values now. The named values wait for the next connect, which you ask for or which the reconnect makes. Only `host`, `port`, `tls` and `login` can wait |
| `<world>: changed, port applies at the next connect` | Only values that wait changed |
| `<world>: scripts changed, applied` | The scripts of the world changed, and each one loaded. The open session runs them from its next line on |
| `<world>: removed` | The character file is gone, and the world left the list. A connect or a wait of it stopped |
| `<world>: removed, stays until it disconnects` | The character file is gone, and the world is connected. It does not reconnect, and it leaves the list when it disconnects |

A world with the same values and the same scripts gets no line. A value that moves to another file of the same world is no change.

A changed script does not wait for a connect, and with the watcher on, a saved script needs no reload. The section [A saved script](#a-saved-script) tells how. The server loads the scripts of the world again, and each script starts new, so a value that a script kept is gone. If one script does not load, the world keeps each script as it was. The command writes one line to stderr that names the world, the file and the line of the error, and exits with status 1. The world also records a script error, and the other changes of the reload apply. A new world with a script that does not load starts without that script, and the command reports it in the same way.

The open session takes each new value at once, except `host`, `port`, `tls` and `login`. A world with no connection and no connect takes all of them at once, so its line names none. The world records one system line in its journal, `settings changed, applied`, for the values that it takes at once.

Some new values act on an open connection as follows:

- A change of a line rule moves the [older lines](#older-lines) too, and turns each rule on again. An open capture goes on if the new rules start it too.
- A change of the table `names.who` turns each pattern of the list on again.
- A change of a `style` shows in each client at once, also on the lines that a pane already holds.
- A new `keepalive` or `anti_idle` time counts from the reload.
- With `reconnect.mode = "off"`, a world that waits to reconnect, or that reads its password for an attempt, stops.
- A new `columns` or `rows` value goes to a game that asked for the window size.
- A new `charset` applies to the next line. If the game supports the change, mu also asks it to use the set. If the game refuses, mu keeps the new set and records the refusal.

A reload never closes a session. It connects a disconnected world only when a new world sets `autoconnect = true`, or when a change turns `autoconnect` from off to on. So a world that you disconnected by hand stays disconnected.

If a file of a world is bad, the world keeps its last good values. The server adds no new world that takes values from that file. The other worlds apply. A bad `global.toml` holds back each world. A file or a directory that the server cannot read removes no world. The command writes one line to stderr for each bad file and exits with status 1. Each client shows a notice for each bad world file, until a reload finds the file good. If a world that the reload connects refuses the connect, for example because its secret is missing, the command writes a line to stderr that names the world. That line does not change the exit status.

A reload does not change a fake world. If a new world has the name of a fake world, the server ignores it, and the command says so.

A save of a layout does not apply a change of a world. Only `mu config reload`, `mu world add`, `mu world remove` and `mu world rename` do, and the last three apply only their own world.

The server reads `server.toml` once, at its start. If that file changed, `mu config reload` prints a line that says that the change applies at the restart of the server. To apply it, run `mu server restart`. A restart does not apply a changed `autoconnect`, as [The server process](/guides/server/) tells.
