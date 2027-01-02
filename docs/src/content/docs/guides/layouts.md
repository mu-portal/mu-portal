---
title: The layout of the client
description: Arrange the screen of mu client with blocks, short sentences and named layouts.
sidebar:
  order: 6
---

This guide shows how to choose and write the layout of `mu client`. The layout says which parts of the screen show, and where.

## The blocks

A block is one part of the screen. mu has four kinds of block:

| Block | Shows | How many in one layout |
|---|---|---|
| `tabs` | One tab for each world | None or one |
| `output` | Lines of text | Up to eight |
| `editor` | The text that you type | One to four |
| `statusline` | One row of facts about the current world | None or one |

Each block has a name. The default name is the kind of the block, with one exception: the default name of `output` is `main`. So the line `output` makes the block `main`, and other lines name it as `main`. A second `output` or a second `editor` needs its own name, which you set with `as`: `output as notices`. mu turns each upper-case letter of a name to lower case.

A layout holds at most one `output` with the name `main`, and the parser refuses a second one. A layout can leave out `main`, but it always holds at least one `output` that shows the stream `notices` of every world: an output with no `worlds`, or one whose `worlds` holds `*`. A layout without such an output is bad, and the client refuses a change that removes the last one. The section [A second screen](#a-second-screen) shows a layout with no `main`.

## The sentences

A layout is a plan: a list of lines in order. Each line is one sentence that places one block. A sentence says where a block is, and not what it shows. The section [Several outputs](#several-outputs) describes the streams of an output.

- The first line is one block. It takes the whole screen.
- Each later line places a new block next to an anchor. The anchor is the name of a block of an earlier line.

| Sentence | Result |
|---|---|
| `tabs above main` | The tabs take the top of the pane of `main` |
| `editor below main` | The editor takes the bottom of it |
| `output as notices right of main` | A second output takes the right part of it |
| `output as side left of main` | A second output takes the left part of it |
| `statusline at bottom` | The statusline takes the whole bottom edge of the screen. The other edges are `top`, `left` and `right` |
| `output as channels with notices` | The two outputs share one pane as a stack. A pane tab row shows a tab for each |
| `output as notices right of main and editor` | The new block stands beside two neighbors |

A line splits only the pane that its anchor has at that point. So the order of the lines decides the shape, and the same lines in another order can give another screen.

## Sizes

A size goes after a comma at the end of a sentence.

| Size | Meaning |
|---|---|
| `30%` | A percent of the split, from `10%` to `90%` |
| `12` | A count of columns or rows |
| `max 3` | For an editor only: the most rows that it grows to. The default is 8 |

Only a placed block takes a size. The side of its anchor shares the rest. The first line takes no percent and no count. `tabs` and `statusline` always take one row.

An editor takes one row for each row of its text, so its rows take only a `max`. Left or right of another block, or at the left or right edge, an editor also takes a width. To give it both, write the width first: `editor as scratch right of editor, 37%, max 3`.

A pane of `output` keeps at least 2 rows and 10 columns while the terminal has room. An editor whose line gives a width keeps at least 10 columns too. The client needs a screen of at least 40 columns and 8 rows, as the guide [The client configuration](/guides/client/) describes.

## The built-in layout

mu ships one layout, `default`. The command `mu layout plan-show <name>` prints the numbered lines of a layout and a picture of it.

```text
$ mu layout plan-show default
1. output
2. tabs above main
3. editor below main
4. statusline below editor
quiet = ["sent"]
┌──────────────────────────────────────┐
│ tabs                                 │
├──────────────────────────────────────┤
│ main                                 │
│                                      │
│                                      │
│                                      │
├──────────────────────────────────────┤
│ editor                               │
├──────────────────────────────────────┤
│ statusline                           │
└──────────────────────────────────────┘
```

On the screen, a thin rule lies between each two panes, and the rules meet with joins such as `┬` and `┴`. No rule lies on the outer edge of the screen, except below a [bound editor](#an-editor-for-the-pages) at the bottom edge. In a terminal of 80 columns and 24 rows, `default` puts the tabs on row 1 and the output on rows 3 to 20. The editor is on row 22, and the statusline is on row 24. Rows 2, 21 and 23 are rules. In a terminal that is too short for each rule, a pane keeps its rows and the rule above it does not show.

`mu layout list` prints every layout that the server has.

## Choose a layout

The field `layout` of a client layer names the layout. The guide [The client configuration](/guides/client/) describes the layers.

```toml
# clients/global.toml
layout = "evening"
```

If you change the file while the server runs, run `mu config reload`. Each attached client then draws the new layout. The text in the editor and the scroll position of each pane stay.

## Write your own layout

A layout of your own is a file `clients/layouts/<name>.toml` in the configuration directory of the server. It holds the field `place`, with the lines of the plan. It can also hold the field `quiet`, the tables of its outputs and the tables `[editors.<name>]` of its [bound editors](#an-editor-for-the-pages).

```toml
# clients/layouts/evening.toml
place = [
  "output",
  "tabs above main",
  "editor below main",
  "statusline below editor",
  "output as notices right of main and editor, 33%",
  "output as channels with notices",
]
```

```text
$ mu layout plan-show evening
1. output
2. tabs above main
3. editor below main
4. statusline below editor
5. output as notices right of main and editor, 33%
6. output as channels with notices
┌──────────────────────────────────────┐
│ tabs                                 │
├─────────────────────────┬────────────┤
│ main                    │ notices + c│
│                         │            │
│                         │            │
│                         │            │
├─────────────────────────┤            │
│ editor                  │            │
├─────────────────────────┴────────────┤
│ statusline                           │
└──────────────────────────────────────┘
```

The name of the file follows the rule of a device name. A file cannot have the name of a built-in layout.

If a layout file is bad, the server skips it and writes one notice. The notice names the file and the reason, with the line or the field that is wrong. A layer that names that layout gets `default`.

The echo of each line that you send is in the stream `sent`. `default` shows that stream in no pane, and its field `quiet = ["sent"]` stops the notice about it. To see the echo, add an output for `sent`, as [Quiet streams](#quiet-streams) shows.

## Several outputs

A stream is a named set of lines. The lines of a world are in the stream `main`, and the notices of the client are in the stream `notices`. The line rules of the server send a line of a game to other streams. The guide [The configuration](/guides/configuration/#line-rules) describes the rules.

A layout file says what an output shows in a table `[outputs.<block>]`, where `<block>` is the name of the output. A table has four fields, and each of them is optional:

| Field | Meaning | Without it |
|---|---|---|
| `show` | The patterns of the streams that the output shows | The stream with the name of the output. `main` shows `main` and `notices` |
| `omit` | The patterns of the streams that the output leaves out | No stream is left out |
| `worlds` | The patterns of the worlds whose streams the output shows, in one pane. `main` cannot set it | The current world |
| `group` | `stream` or `player`: the output puts its lines in [tabs](#tabs-of-a-group), one for each stream or for each set of other persons | No tabs |

- A pattern is a glob: `*` matches any text and `?` matches one character. It has the characters of a stream name, `*` and `?`, at most 64 of them, and it starts with no digit. It cannot be a word of the sentences.
- A pattern of `worlds` matches the whole name of a world, such as `alpha/aria`. `*` matches any text, `/` too, and `?` matches one character. It has the characters of a world name, `*` and `?`, at most 129 of them. A pattern with no `*` and no `?` is a whole world name. mu turns each upper-case letter to lower case. A pattern that matches no world is no error.
- A list holds at most 32 patterns, and `show` and `worlds` at least one.
- `omit` wins over `show`. A line that has a stream of `omit` does not show in that output, also if another of its streams matches `show`.
- A table stays when its output is hidden, and applies again when a line places that name. A table of a name that no line places has no effect. A layout holds at most 32 tables.
- A line shows in each output that shows it, and one time in each such output. A line stays in the outputs where it arrived. An output that you add later starts with the new lines only. If a changed line rule moves [older lines](/guides/configuration/#older-lines), the client fills each output again from the journal.
- A prompt of a world shows as the unfinished last line of each output of that world that shows its stream, which is `main`. An output with `worlds` shows no prompt, because the worlds share it.
- A prompt stays the last line of an output until something answers it. These things remove it: a line of the game or of a script in that output, the echo of a line that you send if that output shows the echo, and a connect or a disconnect of the world. A newer prompt replaces it. A notice, a system line such as a login, and an anti-idle line do not remove it. They show above it.
- If no output of the layout of a world shows a line, the client shows one notice for each stream of the line that no `show` matches. If `show` matches each of them, the notice names each stream that an `omit` matches. The notice names the stream and the world, and goes to the notices of that world. A quiet stream gets none. The client shows no other such notice for that stream and that world. It remembers at most 256 pairs of a stream and a world, and forgets the oldest pair past that limit. A forgotten pair gets the notice again. When the client reads another journal, it forgets every pair, so the replay of the journal shows the notice again. A changed line rule forgets no pair. The line stays in the journal of the server.

If a layout has its own output for `notices`, give `main` the table `show = ["main"]`. Without it, `main` shows the notices too. For example, this layout file puts the notices beside the output, and its notices show only in the pane of `notices`. Its field `quiet` keeps the echo quiet, as in `default`:

```toml
# clients/layouts/sidebar.toml
place = [
  "output",
  "tabs above main",
  "editor below main",
  "statusline below editor",
  "output as notices right of main, 30%",
]
quiet = ["sent"]

[outputs.main]
show = ["main"]
```

### An output for each channel

An output that shows the streams of a rule is a spawn. This example shows each channel and each page of a game in a pane of its own. The [line rules of the built-in types](/guides/configuration/#the-line-rules-of-the-built-in-types) name the streams, so you write no rule. Each such line also stays in `main`.

The layout places one output for the channels and one for the pages, and their tables name the streams:

```toml
# clients/layouts/spawns.toml
place = [
  "output",
  "tabs above main",
  "editor below main",
  "output as comms right of main, 40%",
  "output as pages below comms",
  "output as notices with comms",
]
quiet = ["sent"]

[outputs.main]
show = ["main"]

[outputs.comms]
show = ["chan-*"]
omit = ["chan-ooc"]

[outputs.pages]
worlds = ["*"]
```

The pane of `comms` shows each channel except `chan-ooc`. The lines of `chan-ooc` show in `main` alone, so they give no notice. The pane of `pages` shows the pages of every world. The pane of `notices` shares one pane with `comms` as a stack.

### An output of a set of worlds

An output with `worlds` shows its streams for each world that one of its patterns matches, in one pane. The pane keeps its lines when another world becomes the current world. `worlds = ["*"]` matches every world. This example shows the channels of the two worlds `alpha/aria` and `beta/bryn` in one pane, and the channels of each other world in no pane:

```toml
# clients/layouts/two.toml
place = [
  "output",
  "editor below main",
  "output as comms right of main, 40%",
]

[outputs.comms]
show = ["chan-*"]
worlds = ["alpha/aria", "beta/bryn"]
```

To show every world of the game `alpha` and the world `beta/bryn`, write `worlds = ["alpha/*", "beta/bryn"]`.

While the pane shows its newest line, its lines can count as seen, also those of a world that is not the current world. The page [The client configuration](/guides/client/#when-a-line-counts-as-seen) gives the rules. A line that counts as seen gives no `*` to the tab of its world. It also gives none on your other clients, unless this device has the scope `read`.

Each line in such an output starts with its owner and `: `, in dim text, also if the list matches one world. The owner of a line of a world is the name of the world, such as `alpha/aria: `. The owner of a notice is the world that the notice is about.

A [time divider](/guides/client/#time-dividers) in such an output compares each line with the line above it, also if the two lines are of different worlds. The row of a reconnect names its world.

A notice that is about no world shows in each output with `worlds` that shows the stream `notices`, whatever its patterns, with the owner `client`. The output that shows the notices of every world has no `worlds`, or a `worlds` that holds `*`, so a layout with one notices output cannot give it the list `["alpha/*"]`.

A line of a world goes only to the outputs that the layout of that world names. Each name and list has its own pane: if two layouts give the name `comms` two different lists, the screen has two panes of `comms`, and each world shows the pane of its own layout. If the current world has a layout with no such output, the pane does not show.

### A list that names a renamed world

`mu world rename` writes the new name of the world into each list `worlds` that names the world. It does not change a pattern with `*` or `?`. So an output with `worlds = ["alpha/*"]` stops showing the world `alpha/aria` after you rename it to `beta/bryn`. For each such output that a line of its layout places, the command prints a line on stderr with the layout file, the output and the pattern that matched the old name. The rename itself is complete. To show the world in that output again, add the new name to its list.

A client that runs during the rename opens a new pane for a list that changed, because each list has its own pane. The new pane starts empty and shows the lines that arrive after the rename. To get the earlier lines back, quit the client and start it again.

### Tabs of a group

An output with `group` puts its lines in tabs. The first tab is `all`, and it shows each line of the output, as an output with no `group` does. Each other tab shows only the lines of one key, in the order of their arrival:

- With `group = "stream"`, the key is a stream. A line shows in the tab of each of its streams that the output shows. The name of the tab is the name of the stream, such as `chan-public`.
- With `group = "player"`, the key is the set of the other persons of a page, as the page patterns of the world find them. The guide [The configuration](/guides/configuration/#the-names-of-players) describes the page patterns. The order of the names and their case do not change the key, and the tab keeps the spelling of its first line. The name of the tab joins the names with `+`, such as `Jo Ann+Bob`. A line that names no other person, such as a whisper, shows only in `all`.

A tab comes with the first line of its key. In an output with `worlds`, the world is part of the key, so one person in two worlds has two tabs. The name of such a tab starts with the character part of the world name and `:`, such as `aria:Bob`. A notice of the client shows only in `all`.

The pane of an output with `group` always has a pane tab row, also when it is the one output on the screen. The pane tab row shows the names of the blocks of the pane, then ` | `, then the name of each tab. The name of the tab that shows is in square brackets:

```text
[pages] | all [Bob] Jo Ann+Bob
```

A click on the name of a tab shows that tab. Two commands step through the tabs with a key:

- `pane-tab-next` shows the next tab. Its default keys are Alt+period and `leader t n`. After the last tab, it shows `all` again.
- `pane-tab-prev` shows the tab before. Its default keys are Alt+comma and `leader t p`. Before `all`, it shows the last tab.

With no name, both commands take the pane that has [the scroll keys](/guides/client/#the-scroll-of-a-pane). If that pane has no tabs of a group, they take the first pane that has them, in the order of the lines of the plan. For example, a plan has the panes `main`, `chat` and `dm` in this order, and only `chat` and `dm` have a group. While `main` has the scroll keys, Alt+period steps the tabs of `chat`. Press Alt+S until the name `dm` shows in reverse, and Alt+period then steps the tabs of `dm`.

To step the tabs of one pane at all times, give the name of its block, such as `/pane-tab-next dm`. The scroll keys then stay where they are. The part [A binding with an argument](/guides/client/#a-binding-with-an-argument) shows a pair of keys for such a pane. A step with a name changes nothing and gives a warning in each of these cases:

- No block of the layout on the screen has the name.
- The block is behind another block of its stack.
- The block has no group.

`pane-next` steps only the blocks of a stack, never a tab.

A pane keeps at most 32 tabs beside `all`. A line whose key gets no tab past that limit shows only in `all` and in the other tabs of its keys. The tabs of a pane stay until the client stops, or the layout on the screen loses the output of the pane or changes its `group`, `show`, `omit` or `worlds`. Then the pane drops each tab but `all`, with its lines, and later lines make new tabs. Another change keeps the tabs, such as a new size or an editor that you bind. The rule is the same for `/output-set`, for `/layout-use` and for a current world with another layout. A new client makes the tabs from the lines that it loads from the journal.

`/output-set pages group player` sets the field, and `/output-set pages group none` removes it. `mu layout output-set` takes the same values with the flag `--group`.

#### Reply from a tab

`pane-tab-send <text>` sends a page to the persons of the tab that shows. If the editor with the input focus is [bound to an output](#an-editor-for-the-pages), it takes the tab in front of that output. If not, it takes the tab in front of the one pane on the screen with `group = "player"`. It puts the names and the text into the page form of the world of the tab. Then it sends the result to that world as a typed line. The page form is the key `names.reply` of the world, such as `page {names}={text}`. mu joins the names with `, `. The guide [The configuration](/guides/configuration/#the-names-of-players) describes the key. For example, with the tab `Bob` in front, `/pane-tab-send see you` sends `page Bob=see you`. An input script of the world can still change the line, as for each typed line.

`pane-tab-send` sends nothing, gives a warning that names the reason and keeps the text in the editor in each of these cases:

- It has no text.
- No pane on the screen has an output with `group = "player"` in front, or two such panes are on the screen and the editor with the input focus is not bound.
- The tab `all` is in front.
- The world of the tab is no longer in the list of the worlds.
- The world of the tab has no page form, because its `names.reply` is empty.
- The tab on the screen changed before the command arrived.

This example puts the pages of every world beside `main`, with one tab for each person:

```toml
# clients/layouts/talk.toml
place = [
  "output",
  "tabs above main",
  "editor below main",
  "statusline below editor",
  "output as pages right of main, 40%",
]
quiet = ["sent"]

[outputs.pages]
show = ["pages"]
worlds = ["*"]
group = "player"
```

Run `/layout-use talk`. When Bob pages you, the pane tab row of the pane shows `[pages] | [all] aria:Bob`. Press `leader t n` to show the tab `aria:Bob`, then type `/pane-tab-send hi` to page Bob from the world of the tab. To type to the tab in front with no command, give the pane [its own editor](#an-editor-for-the-pages).

### A layout file of an older build

An older build wrote `all_worlds = true` in place of `worlds = ["*"]`. The client skips a layout file with `all_worlds`, and the notice of the server, `mu layout list` and `mu doctor` name the step `output-worlds`. Run `mu migrate --apply` to move the file. It writes `worlds = ["*"]` in place of `all_worlds = true`, removes `all_worlds = false`, and keeps the old text as `<file>.before-output-worlds`. The guide [mu doctor](/guides/doctor/) describes the migration.

With more than one `output` on the screen, each pane of outputs shows a pane tab row with the name of each of its blocks. The name in square brackets is the block that shows. A pane whose output has `group` shows its pane tab row in each case, with its tabs after ` | `.

## Several editors

A layout can hold up to four editors. One editor has the input focus, and the terminal cursor is in it. The key Alt+E gives the input focus to the next editor. A click in an editor gives it the input focus too.

```toml
# clients/layouts/wide.toml
place = [
  "output",
  "editor below main",
  "editor as scratch right of editor",
]
```

```text
$ mu layout plan-show wide
1. output
2. editor below main
3. editor as scratch right of editor
┌──────────────────────────────────────┐
│ main                                 │
│                                      │
│                                      │
│                                      │
│                                      │
│                                      │
│                                      │
│                                      │
├───────────────────┬──────────────────┤
│ editor            │ scratch          │
└───────────────────┴──────────────────┘
```

Each editor keeps one text for each world. Enter sends the text of the editor with the input focus to the current world. The editors of a world share its input history. An editor that is bound to an output works in another way, as [An editor for the pages](#an-editor-for-the-pages) says. Editors side by side take the rows of the tallest one.

Editors with no width share the row in equal parts. To change that, drag the rule between them, or write a width, such as `editor as scratch right of editor, 37%`. In arrange mode, pick `scratch` and press `>` or `<`. The editor `editor` stands below `main`, so its line takes no width. It gets the columns that `scratch` leaves.

### An editor for the pages

You can bind an editor to an output whose `group` is `player`. The target of the editor is then the pane tab in front of that output, and a send key in the editor sends a page to the persons of that tab, in the world of that tab. When another tab comes to the front, the target changes with it. The output stays the target while another block of its stack hides it.

```toml
# clients/layouts/reply.toml
place = [
  "output",
  "editor below main",
  "output as pages right of main, 40%",
  "editor as reply below pages",
]

[outputs.pages]
show = ["pages"]
worlds = ["*"]
group = "player"

[editors.reply]
to = "pages"
```

In the client, `/editor-set reply to pages` writes that table, and `/editor-set reply to none` removes it. The command changes nothing, and the client says why, if the layout has no editor of that name, or no output of that name with `group = "player"`. In a layout file, the table `[editors.<name>]` holds only the field `to`.

The client writes the page command of the game around your text. With the tab of Bob in front:

| You type | The client sends |
|---|---|
| `yes, one moment` | `page Bob=yes, one moment` |
| `:jumps up and down` | `page Bob=:jumps up and down` |
| `p joe=hi` | `p joe=hi` |
| `//me waves` | `page Bob=/me waves` |

- A text that starts with `p` or `page`, a space, one or more names and `=` on its first line goes as you typed it.
- A text that starts with one `/` is a client command.
- The key Enter sends the whole text as one page, with the line break of the world between two lines.
- The key Alt+Enter sends one page for each line, and no page for a blank line. On the tab `all`, and for a page command, each of those pages goes to the names of the first line.

With the tab `all` in front, or with no tab yet, there is no person to send to. To start a page, type the names, `=` and the text, such as `Jo=meet at the inn`, with a comma between two names.

The editor has no target when no line of the layout places its output, or when the tab in front is the tab of a stream. An output that several worlds share can hold such a tab. A send key then sends nothing, the client says `no target`, and your text stays in the editor. A send key also sends nothing if the world has no page command, or if another tab came to the front just before you pressed it.

Each conversation has its own unsent text and its own history. When you step to the tab of another person, the editor shows what you typed for that person. Up, Down and the history search take only the texts of the conversation in front. While a bound editor has the input focus and its output shows, Alt+. and Alt+, step the tabs of that output. If another block hides the output, the keys take a pane as [Tabs of a group](#tabs-of-a-group) says, and the editor still sends to the tab in front of the hidden output.

### Which panes give rows to an editor

An editor that grows first takes rows from the outputs with no size above and below it. In this layout, the editor is as wide as the screen, so `main` and `chat` both get shorter:

```toml
place = [
  "output",
  "editor below main",
  "output as chat right of main, 37%",
]
```

To let `chat` keep its rows, place it beside `main` and the editor together. The editor is then only as wide as `main`:

```toml
place = [
  "output",
  "editor below main",
  "output as chat right of main and editor, 37%",
]
```

A pane with a size below the editor gives rows next. A pane with a size above the editor keeps its rows, and so does another editor above it. If too few rows are left, the editor stops growing and scrolls its text.

If no pane of the column can take the spare rows, the last pane takes them. An editor there can be higher than its `max`.

## A layout for one world

The table `[world-layouts]` of a client layer gives a world or a game its own layout. The key is a world name or the name of a game.

```toml
# clients/global.toml
layout = "default"

[world-layouts]
"alpha/aria" = "sidebar"
alpha = "evening"
```

The client draws the layout of the current world. It takes the entry of the world name. With no such entry, it takes the entry of the game. With neither, it takes the field `layout`. So the screen can change when the current world changes.

If an entry names a layout that does not exist, the entry does not apply, and a notice names it.

## Quiet streams

The field `quiet` of a layout names its quiet streams: the streams that never give the notice of a stream with no output, and never give the `*` mark of a world tab.

```toml
quiet = ["sent", "chan-*"]
```

- The patterns follow the rules of `show`. An empty list, or no field, makes no stream quiet.
- A quiet stream that no output shows gives no notice, and the client does not remember its pair. Its lines show in no pane, and they stay in the journal of the server.
- An output that shows a quiet stream shows its lines as usual. But those lines give no `*` mark to the tab of their world. A line that is also in a stream that is not quiet gives the mark, if an output shows it. The guide [The client configuration](/guides/client/#the-unseen-mark) lists the events that give the mark.

For example, this layout shows the echo of your sends beside the output, and keeps the channels quiet:

```toml
# clients/layouts/echo.toml
place = [
  "output",
  "tabs above main",
  "editor below main",
  "statusline below editor",
  "output as sent right of main",
]
quiet = ["chan-*"]

[outputs.sent]
show = ["sent"]
```

The table says that the output `sent` shows the stream `sent`. An output with no table shows the stream of its name, so here the table only makes the stream visible to a reader of the file.

The command `/block-place output as sent right of main` adds the same pane to the layout on the screen. The command `/quiet-set chan-*` sets the quiet streams.

## A second screen

A second client of the same person can show other streams than the first one. For example, one terminal shows the game, and a terminal beside it shows only the pages and the channels. The second client can run on the same machine as another [surface](/guides/client/#the-surfaces-of-a-device), or on another [device](/guides/devices/). Write a layout with no `main`:

```toml
# clients/layouts/side.toml
place = ["output as side", "editor below side"]
quiet = ["*"]

[outputs.side]
show = ["pages", "chan-*", "notices"]
```

Then run `mu config reload`, and start the second client with `mu client --surface side`. In that client, run `/layout-use side`. The surface keeps the layout, so it shows it again at the next start. The output `side` shows the pages, the channels and the notices of the current world. The table `[outputs.side]` is necessary, because the output `main` is not there to show the notices.

The lines of the stream `main` show in no pane of this layout. So each world gives the notice of a stream with no output for `main`, one time, as for any other stream. The field `quiet = ["*"]` makes each stream quiet and stops that notice. If you want the notice for other streams, write `quiet = ["main"]`.

The pane of a world is the pane that the scroll keys move by default, that the alert bar covers, and that returns to the bottom after you send a line. With no world, it also shows the hint. In a layout with `main`, it is the pane of `main`. In a layout with no `main`, it is the pane of the output on the lowest-numbered output line of the plan, here `side`. If that output is in a stack, it is the pane of the block in front of the stack. Alt+S gives the scroll keys to the next output pane, as the part [The scroll of a pane](/guides/client/#the-scroll-of-a-pane) describes. The alert bar and the return to the bottom stay with the pane of the world.

An entry of `[world-layouts]` in `clients/global.toml` beats the field `layout` of each later layer, on each surface. So if `global.toml` gives the world `alpha/aria` or the game `alpha` its own layout, the second screen shows that layout for that world, and not `side`. An entry in the settings of the surface beats an entry of `global.toml`. So to keep `side` on the second screen, write an entry for each one of `global.toml`:

- For an entry of a world, switch to that world on the second screen and run `/layout-use-world side`.
- For an entry of a game, such as `alpha`, run `mu layout use side --game alpha --surface side` in a shell. The last word is the name of the surface.
- If a world has an entry of its own, that entry still comes before the entry of its game.

## Change the layout in the client

You can change the layout while the client runs. The screen shows each change at once, and the client saves it on the server.

A command that chooses a layout changes only the [surface](/guides/client/#the-surfaces-of-a-device) of your client. The other surfaces of the device keep their choices. But more than one surface can use the same layout file. So if a command changes that file, such as `/layout-save` with the name of an existing layout, the change shows on each surface that uses it. The part [Where a change is saved](#where-a-change-is-saved) says more. To choose a layout for each surface of a device, use [`mu layout`](#change-a-layout-from-the-shell).

| Command | Result |
|---|---|
| `/block-place <sentence>` | Puts a block on the screen. A block that is on the screen moves, and its table stays |
| `/block-hide <block>` | Takes a block off the screen. The last editor stays |
| `/block-size <block> <size>` | Sets one size of a block: a percent, a count or a `max`. An editor keeps its other size. The size `fill` removes each size of the block |
| `/block-rename <block> <name>` | Gives a block a new name. See [Name a block](#name-a-block) |
| `/output-set <block>` | Shows the table of an output |
| `/output-set <block> show <patterns>` | Sets the streams that the output shows. With no pattern, it gives the default again |
| `/output-set <block> omit <patterns>` | Sets the streams that the output leaves out. With no pattern, it leaves out none |
| `/output-set <block> worlds <patterns>` | Shows the worlds that the patterns match in one pane. Commas or spaces split the patterns |
| `/output-set <block> worlds all` or `worlds current` | Shows every world in one pane, or only the current world |
| `/editor-set <editor> to <output>` | Binds an editor to an output of pages. See [An editor for the pages](#an-editor-for-the-pages) |
| `/editor-set <editor> to none` | Unbinds an editor |
| `/quiet-set <patterns>` | Sets the quiet streams. `/quiet-set` shows them, and `/quiet-set -` empties the list |
| `/plan-show` | Shows the numbered lines of the layout, its quiet streams and its tables |
| `/plan-insert <number> <sentence>` | Puts a line at that number |
| `/plan-edit <line> <sentence>` | Replaces a line. The line is a number or the name of its block |
| `/plan-delete <line>` | Removes a line |
| `/layout-use <name>` | Sets the layout of this surface |
| `/layout-use-world <name>` | Sets the layout of the current world on this surface |
| `/layout-forget` | Removes the layout of the current world from the settings of this surface, so another layout of the settings shows. If only the settings of the device hold the layout, the command changes nothing, and a warning names `mu layout forget` |
| `/layout-save <name>` | Saves the layout on the screen under a new name |
| `/layout-list` | Shows the name of each layout |

Commas or spaces separate the patterns of `/output-set` and `/quiet-set`.

No command in the client removes the layout that `/layout-use` chose. To show the layout of the device again, run `mu surface unset <name> layout` in a shell. An entry of `[world-layouts]` in the same settings still gives its world or its game another layout, so remove that entry too, for example with `mu surface unset <name> world-layouts.alpha/aria`. `/layout-forget` removes the entry of the current world.

The layout on the screen can change just before you press Enter, for example because another client saved it. A command that changes or saves the layout then changes nothing, because its line numbers and its blocks belong to the old layout. A notice says `the layout on the screen changed first, so this command changed nothing`. Your command stays in the editor. Look at the new layout, correct the command if it needs it, and press Enter again. `/layout-use` names its layout, so it always runs.

Two entries take no argument and have no single key. `pane-next` shows the next block of a stack, and `layout-next` uses the next layout in the order of the names. Neither has a default single key. The sequences `leader p n` and `leader l n` run them, and `[keys]` can bind other keys to them.

The mouse changes sizes:

- Drag a rule between two panes. A rule between two columns moves left or right, and a rule between two rows moves up or down. The rule under the mouse lights up if a drag can move it.
- Drag the pane tab row of a pane up or down, if the pane is below another pane.
- Click a name in a pane tab row to show that block of a stack.

A drag inside a pane still selects text. A size from a drag is a whole percent, from 10% to 90%.

### Name a block

A block has one name. To change it, run `/block-rename <block> <name>`, such as `/block-rename main-2 channels`, or use [arrange mode](#say-what-a-pane-shows-and-name-it). The block keeps its lines, its tabs and its text, and each line of the plan that named it now has the new name. An output with no `show` that has a name that mu gave, such as `main-2`, shows the streams of its new name. Each other output keeps the streams that it showed. A name that another block has, or a text that is no name, changes nothing, and the client says why. If the layout holds a table of the new name that no block uses, the client tells you which table stays. A bound editor stays bound when you rename it or its output.

### Arrange mode

Alt+L, or the command `/arrange-start`, starts arrange mode. In the mode you move, stack, add, hide and resize the blocks, with the keys or with the mouse. Typed text does not reach the editor, and the editor keeps its text. The client saves nothing before you press Ctrl+S. Enter does not save, and the last row then names the key that does.

Each pane shows a frame in a color of its own, and its text is dim. Two panes that touch have two colors, while one of the six colors is free. The frame covers the outer cells of the pane, so no pane moves or changes its size when the mode starts. A pane with fewer than three rows or five columns has no frame.

Each pane shows the mark of its block in its center. The mark is the key that picks the block, in uppercase. By default the marks are the letters from `a` to `z` without `h`, `j`, `k`, `l` and `w`, in the order of the screen. A large pane shows a large mark, and a small pane shows the mark as a badge of one row. A stack shows the mark of each of its blocks in its pane tab row, before the name of the block. The 22nd block and each later block have no default key, so they have no mark. You can still click such a block.

This picture shows the mode after the key `c` picked the block `notices`:

```text
[◀lp▲a/aria] beta/bryn                 A  ◆                                ▼  ▶
───────────────────────────────────────────────────────┬────────────────────────
[main]                                                 │[notices]
┌──────────────────────────▲──────────────────────────┐│┏━━━━━━━━━━▲━━━━━━━━━━━┓
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
│                      ▀██▀▀█▄                        ││┃        ▄█▀▀█▄        ┃
◀                       ██▄▄█▀                        ▶│◀       ██             ┃
│                       ██  ██                        ││┃       ▀█▄  ▄▄        ┃
│                      ▀▀▀▀▀▀   ◆                     ││┃         ▀▀▀▀         ┃
│                                                     ││┃    shows notices     ┃
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
│                                                     ││┃                      ┃
└──────────────────────────▼──────────────────────────┘│┗━━━━━━━━━━▼━━━━━━━━━━━┛
───────────────────────────────────────────────────────┴────────────────────────
 ◀  ▲                                  D  ◆                                ▼  ▶
────────────────────────────────────────────────────────────────────────────────
a◀ph▲/aria                             E  ◆                                ▼  ▶
 C notices  h/j/k/l move · , name · . shows · ; omits · - hide · esc drop
```

The frame of the picked pane has heavy lines, and the mark of the picked block is reversed. In a stack, that is the mark of the block in the pane tab row, if another block is in front. If you name a second block, its frame has double lines.

#### Move a block with the keys

A move takes two keys or three.

- With two keys, press the mark of a block, then `h`, `j`, `k` or `l`. The block moves left, down, up or right, past the pane that touches it on that side. If no pane is on that side, the last row says so.
- With three keys, press the mark of a block, then the mark of a second block, then `h`, `j`, `k` or `l`. The first block goes to that side of the second block. The key `=` puts the first block in the pane of the second block, as a stack.

The arrow keys do what `h`, `j`, `k` and `l` do.

| Key | Result |
|---|---|
| A mark | Picks that block. With a block picked, it names the second block |
| `h`, `j`, `k`, `l` or an arrow | Moves the picked block left, down, up or right, past its neighbor or beside the second block |
| `=` | Puts the picked block in the pane of the second block, as a stack |
| `>` and `<` | Make the picked block 5 percent larger or smaller |
| `-` | Hides the picked block |
| `,` | Opens a line for a new name of the picked block |
| `.` | Opens a line for the streams that the picked output shows |
| `;` | Opens a line for the streams that the picked output leaves out |
| `'` | Opens a box that lists the [streams that no pane shows](#streams-that-no-pane-shows) |
| `w` | Opens a line for a name under which to save the layout |
| `+` | Lists the blocks that the layout can take. A mark of the list picks one. A new block needs a second block before it moves, and it stays picked once it is placed |
| Ctrl+Z | Takes back the last change of the mode |
| Ctrl+S | Saves the layout and leaves the mode |
| Esc | Drops the pick. With no pick, it restores the layout and leaves the mode |

These are the default keys. The table `[keys.arrange]` of a client layer changes them. The guide [The client configuration](/guides/client/) describes the table and its entries.

#### Say what a pane shows, and name it

To name a pane, pick its block, press `,`, type the name and press Enter. To say what an output shows, pick it and press `.`. The line starts with the patterns that the output has now. Type the patterns, such as `chan-*`, with spaces or commas between them, and press Enter. An empty line gives the default again. The row lists the streams of the lines that this client got, and Tab completes the last pattern from that list. A new block must be placed before it can take a name or patterns.

To say what an output leaves out, pick it and press `;`. This line works as the line of `.` does. An empty line leaves out nothing. A stream that the output leaves out does not show there, also if the output shows it by a pattern such as `*`.

While you have an output picked, the mode writes its patterns below its mark. One row starts with `shows`. If the output leaves out a stream, a second row starts with `omits`. A pane that is too small for each row shows none of them.

To save the layout under another name, press `w`, type the name and press Enter. The mode ends, and the client saves the layout as `/layout-save <name>` does. If another layout has that name, the line stays open and the client says so, and you lose nothing. To write over that layout, save under another name and use `/layout-save`.

While a line is open, each key that types a character goes into it. Enter accepts the text. Esc closes only the line. Ctrl+S accepts the text and then saves. A text that the client refuses keeps the line open and shows the reason.

#### Streams that no pane shows

A change of the panes can leave a stream with no pane. While there is such a stream, arrange mode names it in the row above the last row, and the panes get one row less:

```text
 No pane shows: chan-public, pages · ' list
```

The row counts the names that do not fit, as `+2`. It knows the streams of the lines that this client got for the [current world](/glossary/#current-world), and it remembers the last 256 sets of streams. It also names a stream that an output leaves out by name before a line of it came. A [quiet stream](#quiet-streams) is never in the row.

Press `'`, or click the row, to open the box `not shown`. It has one line for each stream, with the reason: `main omits it`, or `no pane shows it`. The box changes nothing, and it takes a new stream while it is open. A long name of a stream is cut, so that the reason stays. On a narrow screen, a reason with a long name of an output is cut too. Esc closes it, and arrange mode goes on. With no such stream, `'` writes `each stream shows in a pane` in the last row.

#### Move a block with the mouse

A click in a pane picks the block in front of it. A click on a mark or a name in a pane tab row picks that block. A click in the pane of the picked block ends the pick, and a click in another pane picks the block of that pane.

While a block is picked, each pane shows touch points:

- The arrows `▲`, `▼`, `◀` and `▶` are in the middle of the four sides of a frame. A pane with no frame shows them in its first row, if it has 18 columns or more. A click on an arrow of another pane places the picked block on that side of the block of that pane. The picked pane shows an arrow only on a side with a neighbor, and a click on it moves the block past that neighbor.
- The stack point `◆` is two cells after the mark of each other pane. A click on it puts the picked block in that pane, as a stack.

A click on the cell beside a touch point, in the same row, counts as a click on the point. When the mouse is over a touch point, the point is reversed, and so is the part of the screen where the block lands.

You can also drag a block onto another block. The drag moves the block in front of the pane where it starts. A drag that starts on a name of a pane tab row moves that block, if the pane tab row has no rule above it. A release near an edge places the block on that side, and a release in the middle makes a stack. The part where the block lands is reversed while the button is down.

A drag of a rule, a divider or a pane tab row changes a size in the mode too. The rule under the mouse lights up. If you press a key of the mode during the drag, the drag ends at that size. The mode saves the new size only when you press Ctrl+S. Ctrl+Z takes the whole drag back, and Esc restores the size with the rest of the layout.

If you start the mode while you drag a border outside it, the drag ends first. The client saves the size on the screen, and the mode starts from that layout.

#### The last row

The last row names the state and the keys that work now. It starts with a label: `ARRANGE` and the name of the layout with no pick, `ADD` for the list of blocks, or the mark and the name of the picked block. With a second block, the label names both blocks, such as `D editor → B main`. Then come the parts, each with its keys and a word:

```text
 ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel
```

After the first change, the row also shows the part `ctrl+z undo`. If a block of the screen has a pick slot with no key, the row names the entry of the first such slot, such as `arrange-pick-2 no key`. On a narrow screen the row drops parts, and it keeps the parts of save and cancel. With no pick, it drops the undo part first and then the name of the layout. With a pick, it drops `mark onto` first.

A click on a part runs it. So `add`, `undo`, `save` and `cancel` work with the mouse alone, and a click on a block of the list of `+` picks that block. In a part with several keys, such as `</> size`, click the key that you want.

If the layout rules refuse a change, the screen stays, and the last row shows the reason until the next key or click. If the configuration changes while arrange mode is on, the mode ends with no save.

### Where a change is saved

- If the layout on the screen is one of your own layouts, the change goes into that file. Each world that uses the layout gets the change.
- If the layout is built in, the change makes a new layout. On the surface `default`, it has the name of the device, such as `desk`. On another surface, it has the name of the device and the name of the surface, such as `desk-chat`. The settings of the surface then name it.
- If an entry of `[world-layouts]` chose the built-in layout, the key of the entry follows with a dot before each part. Only that entry then names the new layout. For an entry of a world, the name is such as `desk.alpha.aria` or `desk-chat.alpha.aria`, and the other worlds keep their screen. For an entry of a game, the name is such as `desk.alpha`. The change then shows in each world of that game on this surface that has no entry of its own.

A layout file can serve more than one surface. If two surfaces use the layout `evening`, a change of its blocks shows on both of them.

If the new name is not a good layout name, the client does not save, and a notice tells you to use `/layout-save <name>`. That happens for a name of more than 64 characters, and for a device with the name of a built-in layout.

If the server refuses a save, a notice gives the reason, and the screen goes back to the layout that the server holds.

### A layout that changed first

Another client, `mu layout` or an editor can change a layout file after your client read it. The client names the version of the layout that your change started from. If the file holds another version, the server does not save your change. So your change never takes away a change that you did not see.

The notice says `the layout evening changed on the server first, so this change is not saved`, with the name of your layout. The screen then shows the layout of the server. Look at it, and make your change again if you still want it.

If the layout file is gone, the server does not make it again, and a notice says so.

### A name that is taken

A change of a built-in layout and `/layout-save <name>` make a new layout. If a layout with that name exists, the server does not replace it. The notice says `a layout named evening exists. Do the same again to replace it, or use /layout-save <name>`.

Make the same change again to replace the existing layout. The client asks again if you make another change or choose another layout first, or if the existing layout changed after the notice.

A layout file, or a file with the settings of a device or of a surface, can be a symbolic link to a regular file. A save then writes the linked file and keeps the link. The server refuses a save through a link to anything else.

A line of a plan has at most 256 characters, and names an anchor only once.

## Change a layout from the shell

The verb `mu layout` changes a layout on a running server. A script or an agent uses the same commands. Each attached client draws the result.

| Command | Result |
|---|---|
| `mu layout list` | Each layout with its picture |
| `mu layout plan-show <name>` | The numbered lines of one layout, its quiet streams and tables, and its picture |
| `mu layout use <name>` | Sets the layout of this device |
| `mu layout use <name> --world <world>` | Sets the layout of one world on this device. `--game <game>` sets it for a game |
| `mu layout forget --world <world>` | Removes the layout of one world. `--game <game>` removes it for a game |
| `mu layout block-place <layout> "<sentence>"` | Puts a block on the screen, or moves it |
| `mu layout block-hide <layout> <block>` | Takes a block off the screen |
| `mu layout block-size <layout> <block> <size>` | Sets the size of a block |
| `mu layout block-rename <layout> <block> <name>` | Gives a block a new name. A client that shows the layout keeps the lines of the block |
| `mu layout plan-insert <layout> <number> "<sentence>"` | Puts a line at that number |
| `mu layout plan-edit <layout> <line> "<sentence>"` | Replaces a line. The line is a number or the name of its block |
| `mu layout plan-delete <layout> <line>` | Removes a line |
| `mu layout output-set <layout> <block>` | Sets the table of an output with `--show <patterns>`, `--omit <patterns>` and `--worlds`, which takes patterns, `all` or `current`. It needs at least one of them. An empty `--show` or `--omit` resets its field, and an empty `--worlds` is an error |
| `mu layout quiet-set <layout> <patterns>` | Sets the quiet streams. `-` empties the list |
| `mu layout block-list <name>` | Each block with its rectangle and what it shows. `--json` prints one JSON document. Each entry holds the name of its block under `name` and the kind of its block under `kind`. The other keys are `line`, `x`, `y`, `width`, `height`, `front` and `data_source`. `x` and `y` count from 0 |

For example, `mu layout output-set sidebar comms --show 'chan-*,pages'` sets the streams of the output `comms`.

Each command takes `--server` as `mu client` does. No command starts a server.

A command that chooses a layout writes the choice into the settings of the device where you run it, so it applies to each surface of that device. A surface that holds the same choice in its own settings keeps it, and the command prints one line for it, such as `chat keeps its own layout`. With `--world` or `--game`, the choice is the entry of that world or that game, and an entry comes before the field `layout` of a surface. So the entry also applies on a surface that sets only `layout`, and the command prints no line for that surface. To choose the layout of one surface, add `--surface <name>`:

```bash
mu layout use side --surface chat
```

The surface must be one of the device where you run the command. If the device has no surface with that name, the command changes nothing and exits with status 1.

You cannot change a built-in layout. A change of one saves a new layout with the name of the device, and the settings of that device then name it. With `--world`, the new layout has the name `<device>.<game>.<character>`, and only the entry of that world names it. With `--surface`, the new layout gets the name that a change in that client gives it, and the settings of the surface name it.

If a layout with the new name exists, the command changes nothing and exits with an error. Add `--replace` to replace that layout. The flag has no effect on a change of one of your own layouts, because that change goes into the same file.

The server reads the layout file again before each change. So a change from the shell keeps what you wrote into the file by hand, also with no `mu config reload`.

If two people or two scripts change one layout, name a line by the name of its block and not by its number. Another change can move the lines, and the number then names another line. The name still names the same block.

A change keeps your other lines where it can. If no change of one line gives the screen, mu writes the whole plan again and says so. Each block keeps its name.

`mu layout block-list` tells a caller with no screen where each block is. With the layout file `sidebar` of the section [Several outputs](#several-outputs):

```text
$ mu layout block-list sidebar
1. main (output): column 1, row 3, 55 by 18: the stream main of the current world
2. tabs (tabs): column 1, row 1, 80 by 1: one tab for each world of the server
3. editor (editor): column 1, row 22, 80 by 1: the text that the player types for the current world
4. statusline (statusline): column 1, row 24, 80 by 1: the segments of the current world
5. notices (output): column 57, row 3, 24 by 18: the stream notices of the current world
```

An agent cannot see the live screen of a client: the current world, the block in front of a stack, and the scroll position.
