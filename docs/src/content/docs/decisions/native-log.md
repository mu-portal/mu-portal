---
title: Native log
description: A Mac app shows the log of a world in a TextKit 2 text view over a Rust core with a UniFFI binding. The view holds a window of lines, and the core holds the rest.
sidebar:
  order: 32
---

## Decision

The native log and the shared core hold. A Mac app can show the log of one world from the Rust core through a generated Swift binding. It has the speed and the column alignment of daily play.

The core is a Rust library with a binding that UniFFI 0.33 makes from proc macros. It connects to the server over the Unix socket with `mu-client`. It gives the app three things:

- `snapshot()`: the revision, the world and the panes, with no line text.
- `lines(pane, before, n)`: a page of lines, each with its text, its style runs and the cell width of each grapheme that is not ASCII.
- A listener with the changes `LinesAppended` and `Invalidated`. The core gathers new lines for 16 ms before it sends them.

The core converts SGR (Select Graphic Rendition, the escape codes of color and style) to style runs with the rules of the terminal client. The app does not parse escape codes.

The app shows the log in an `NSTextView` with TextKit 2, in an `NSScrollView`. These rules apply:

- The text view holds a window of at most 20,000 lines. When the reader scrolls near the top, the app asks the core for the page before it. One text storage of every line does not hold at one million lines.
- The scroll view draws the background, not the text view. A text view that draws its own background takes about 230 MB of graphics memory for about a second after each jump to the end.
- Each grapheme takes the cells that the width rule of mu gives it. The app uses the `unicode-width` value, which is the rule of mu in a terminal that measures grapheme clusters. The core sends the cells of each grapheme that is not ASCII. The app adds a kern to each UTF-16 unit of that grapheme. The grapheme then takes its cells times the advance of the monospace font.
- An image line is a text attachment of a fixed size: its rows times the line height, and its columns times the cell. The copy text of an image line is its URL, as in the terminal client.

If TextKit 2 fails a measure later, there are two fallbacks, in this order:

1. A grid that the app draws with Core Text. The app owns the layout of each row and draws only the rows on the screen. Core Text still shapes the text and draws the glyphs on the CPU. The app must build the selection, the copy, the accessibility of each row and the hit test of links.
2. A Metal renderer with a glyph atlas. The app draws each glyph once into a texture, and the GPU draws each cell from it. The app must then build by hand everything that the text system gives today:

   - the selection and the copy
   - VoiceOver and the other accessibility
   - the hit test and the cursor of links
   - the text size and Dynamic Type
   - the font fallback for emoji and CJK
   - the shaping of combining marks and joined emoji
   - the find bar, the services menu and the input of text

   The spike did not build this renderer.

The measurements do not call for either fallback. At 1000 lines a second, most of the frame goes to text layout on the CPU. The next part is the raster of glyphs into the bitmap of a layer, also on the CPU. The GPU only composites, and that takes 2% of a frame. A Metal renderer moves the raster to the GPU, but the layout and the shaping stay on the CPU.

## Reason

All numbers come from a MacBook Pro with an M4 Max and a 120 Hz display, on macOS 27.2.1. Each run starts its own `mu server` with the test environment of the project and a fake world. The journal holds recorded game text from the telnet fixtures of `mu-core` and invented chatter. One line in five is recorded text.

### The core alone

The core reads the last 2000 lines first and then the rest of the history in the background.

| Lines in the journal | Last 2000 lines | Full history | Memory (RSS) | One page of 200 lines | All pages of 1000 lines |
|---|---|---|---|---|---|
| 10,000 | 14 ms | 23 ms | 12 MB | 0.18 ms | 4 ms |
| 100,000 | 6 ms | 169 ms | 24 MB | 0.17 ms | 41 ms |
| 1,000,000 | 8 ms | 1.9 s | 140 MB | 0.15 ms | 369 ms |

At one million lines, the core holds 83 MB of text. A later core reads pages from the server and holds less.

### Time to the first screen and memory

The first screen is the time from the start of the process to the first frame with the last lines. Memory is the physical footprint of the app.

| Lines | Storage of the text view | First screen | Footprint at the end | Load of all lines into the view | Jump to the end |
|---|---|---|---|---|---|
| 10,000 | Window | 315 ms | 31 MB | not needed | not needed |
| 10,000 | All lines, in pages | 324 ms | 42 MB | 51 ms | 1 ms |
| 100,000 | Window | 250 ms | 46 MB | not needed | not needed |
| 100,000 | All lines, in pages | 308 ms | 94 MB | 933 ms | 1 ms |
| 100,000 | All lines, in one call | 305 ms | 142 MB | 291 ms | 2 ms |
| 1,000,000 | Window | 269 ms | 160 MB | not needed | not needed |
| 1,000,000 | All lines, in pages | 279 ms | 1.9 GB | 85 s | 25 to 52 s |

The window storage holds at every size. Most of its memory at one million lines is the text of the core. The storage of all lines fails at one million lines. An earlier run with one call for all lines took 49 s and 5.7 GB.

The first screen does not depend on the size of the journal, because the core reads the last lines first.

### Frame time while lines arrive

The feed sends lines to the fake world at 10, 100 and 1000 lines a second for 10 seconds. "At the bottom" follows the new lines. "Scrolled back" holds the view still, in the middle of the history. If a frame takes more than 1.5 times the frame time of the display (8.3 ms), it is late.

The journal held 100,000 lines, and one million lines for the last two rows. "Main thread" is the time of the main thread for each change. "Latency" is the time from the send of a line to the frame that shows it.

| Storage | Lines a second | Position | Late frames | Longest frame | Main thread, median and max | Latency, median and p95 | CPU of the app |
|---|---|---|---|---|---|---|---|
| Window | 10 | At the bottom | 0.6% | 17.7 ms | 1.4 and 1.9 ms | 21 and 22 ms | 4% |
| Window | 10 | Scrolled back | 0.2% | 18.9 ms | 0.5 and 1.1 ms | 20 and 21 ms | 3% |
| Window | 100 | At the bottom | 3.6% | 35.6 ms | 1.5 and 6.3 ms | 18 and 22 ms | 21% |
| Window | 100 | Scrolled back | 0% | 8.3 ms | 0.5 and 1.6 ms | 18 and 21 ms | 14% |
| Window | 1000 | At the bottom | 6.8% | 18.8 ms | 1.8 and 5.0 ms | 19 and 22 ms | 32% |
| Window | 1000 | Scrolled back | 0% | 8.3 ms | 0.3 and 0.6 ms | 17 and 20 ms | 10% |
| All lines | 10 | At the bottom | 1.0% | 16.7 ms | 1.4 and 2.8 ms | 21 and 22 ms | 4% |
| All lines | 10 | Scrolled back | 0.2% | 39.0 ms | 0.3 and 0.7 ms | 20 and 21 ms | 2% |
| All lines | 100 | At the bottom | 1.1% | 16.7 ms | 0.7 and 2.2 ms | 17 and 21 ms | 12% |
| All lines | 100 | Scrolled back | 0.3% | 16.7 ms | 0.6 and 1.6 ms | 17 and 21 ms | 13% |
| All lines | 1000 | At the bottom | 15.0% | 22.6 ms | 1.8 and 6.5 ms | 19 and 24 ms | 37% |
| All lines | 1000 | Scrolled back | 1.4% | 16.7 ms | 0.7 and 2.3 ms | 18 and 21 ms | 16% |
| Window, 1M lines | 1000 | At the bottom | 6.9% | 16.7 ms | 1.7 and 2.3 ms | 19 and 22 ms | 29% |
| Window, 1M lines | 1000 | Scrolled back | 0% | 8.3 ms | 0.3 and 0.8 ms | 17 and 20 ms | 9% |

At 1000 lines a second, a late frame took at most 22.6 ms, about two frames of the display. So the log still moves at about 60 frames a second or more. At 10 and 100 lines a second, a few single frames took up to 39 ms. The core holds new lines for 16 ms, and that wait is most of the latency. While the view is scrolled back, it did not move in any run. The window storage gives fewer late frames than the storage of all lines.

No line was lost or came twice in any run.

### Where the frame time goes

Apple's Core Animation Programming Guide (chapter "Core Animation Basics") states the split. A view draws its content once into a bitmap, the backing store, with the CPU on the main thread. The graphics hardware then composites the cached bitmaps. `NSTextLayoutFragment.draw(at:in:)` draws a fragment into a Core Graphics context, so the glyph raster of TextKit 2 is CPU work.

The `sample` tool recorded the stacks of the main thread, one sample each millisecond for 4 seconds. A script sorts each sample by the frames on its stack, into these parts:

- Layout: TextKit 2, Core Text and the font parser.
- Draw: the backing-store update and the glyph raster of Core Graphics.
- Commit: the Core Animation transaction.
- Core: the Rust core.
- Edit: the edit of the text storage.

Each row is a second run of the same scenario with `sample` attached, because `sample` slows the app. "Busy" is the share of the samples in which the main thread did work. The other columns split the busy samples.

| Storage | Lines a second | Position | Busy | Layout | Draw | Commit | Core | Edit | Other |
|---|---|---|---|---|---|---|---|---|---|
| Window | 10 | At the bottom | 5% | 31% | 13% | 18% | 12% | 0% | 27% |
| Window | 100 | At the bottom | 15% | 44% | 21% | 17% | 13% | 1% | 5% |
| Window | 100 | Scrolled back | 10% | 67% | 11% | 11% | 1% | 1% | 9% |
| Window | 1000 | At the bottom | 45% | 48% | 31% | 15% | 3% | 1% | 2% |
| Window | 1000 | Scrolled back | 7% | 54% | 16% | 12% | 5% | 2% | 11% |
| All lines | 10 | At the bottom | 6% | 28% | 12% | 20% | 9% | 0% | 30% |
| All lines | 10 | Scrolled back | 2% | 50% | 6% | 14% | 0% | 2% | 28% |
| All lines | 100 | At the bottom | 13% | 41% | 25% | 16% | 6% | 1% | 11% |
| All lines | 100 | Scrolled back | 11% | 63% | 12% | 13% | 1% | 0% | 10% |
| All lines | 1000 | At the bottom | 38% | 49% | 33% | 14% | 3% | 0% | 2% |
| All lines | 1000 | Scrolled back | 8% | 71% | 12% | 10% | 2% | 1% | 4% |

The window storage at 10 lines a second, scrolled back, had no busy sample.

Layout and draw together take 70% to 80% of the busy time at 1000 lines a second. Both run on the CPU. The commit hands the layers to the render server, and the core takes 3%.

The glyph raster runs in `ripc_DrawGlyphs` and `A8_mark` of Core Graphics, inside `CABackingStoreUpdate_`. That is CPU work.

A later run on the same machine measured the load of the GPU. The driver of the GPU reports how busy the GPU is, in whole percent, for the whole machine. The command `run.sh gpu` reads that value about 4 times a second, for 6 seconds. It reads before each scenario, during it, and after the last one. The storage was the window, and the view was at the bottom.

| State | Mean | Highest reading |
|---|---|---|
| Idle, before 10 lines a second | 1.4% | 30% |
| 10 lines a second | 0% | 0% |
| Idle, before 100 lines a second | 0.5% | 6% |
| 100 lines a second | 0% | 0% |
| Idle, before 1000 lines a second | 0.2% | 6% |
| 1000 lines a second | 0.3% | 6% |
| Idle, after | 0% | 0% |
| Control: a blur with Core Image on Metal | 29.8% | 31% |

The log adds no load that the counter can show. The readings during a scenario are in the range of the idle readings, and each mean is under 2%. The control shows that the counter reacts, because a known GPU load reads about 30%. The idle peaks come from other programs on the machine.

The counter has two limits. It counts in whole percent, and it covers every program. So it gives an upper bound, and it gives no share of a frame for the app alone.

An Instruments trace with the template "Animation Hitches" gives that share. It recorded about 6 seconds of the window storage at 1000 lines a second, at the bottom. For each frame of the display, it holds three times:

| Part of a frame | Where it runs | Frames | Median | 95th percentile | Longest |
|---|---|---|---|---|---|
| The update of the app, with its commit | The CPU, in the app | 320 | 6.7 ms | 10.0 ms | 12.4 ms |
| The preparation of the render | The CPU, in the render server | 447 | 2.5 ms | 3.8 ms | 23.9 ms |
| The render | The GPU | 441 | 0.2 ms | 0.5 ms | 1.2 ms |

A frame of the display is 8.3 ms long. The GPU takes 0.2 ms of it, which is 2%. Over the whole trace, the GPU worked for 106 ms, which is 1.7% of the time. No frame used an offscreen pass.

Instruments found 18 hitches in the trace. Each one was 1 or 2 frames long, and together they took 183 ms. It names the update of the app or the preparation of the render as the possible cause of each one, and never the GPU. So a Metal renderer has almost nothing to win on the GPU side. The time is in the update of the app, which is the layout and the raster on the CPU.

This trace needs Xcode 27.2. Instruments of an Xcode 27.0 beta did not start its service on macOS 27.2.1, with developer mode on.

A second check times each phase of a change in the app, with signposts of the subsystem `io.github.mu-portal.native-log-spike`. At 1000 lines a second, these were the median times of a change. The edit of the text storage took 1.7 ms, and the layout of the viewport took 0.8 ms. The draw took 0.5 ms, and the commit took 1.9 ms. The timer forces each phase at once, so that run had 34% late frames. The sample above has no such effect.

### Alignment of the recorded tables

The scenario draws the probe and test graphemes of the character width spike in a table with bars, in three fonts. It asks TextKit 2 for the x position of each bar and compares it with the expected column times the advance of the font.

| Font | Rows | Rows with a bar off its column, no kern | With the kern |
|---|---|---|---|
| JetBrains Mono 13 | 54 | 35, by up to 7.8 pt | 0 |
| Menlo 13 | 54 | 35, by up to 8.0 pt | 0 |
| SF Mono 13 | 54 | 33, by up to 10.1 pt | 0 |

The emoji font draws an emoji 17 pt wide at 13 pt, two cells are 15.6 pt. The CJK fonts draw a character 13 pt wide. So without the kern, each wide grapheme moves the rest of its row.

### The render check of ANSI and emoji

A fixed corpus of invented lines holds each case. The scenario checks each one by program against the rules of the terminal client.

Columns. Each case puts one grapheme between box-drawing borders. The scenario compares the x position of each grapheme with its expected column, from `unicode-width`. The cases are these:

- ASCII, a single emoji, and a run of two emoji
- VS15 and VS16 on a text character and on an emoji
- a ZWJ family, a skin tone, a flag and a keycap
- CJK, kana and Hangul
- combining marks and ambiguous-width characters
- box-drawing borders, block characters, and a mix

| Font | Graphemes off their column, no kern | Rows with a border off, no kern | Graphemes off, with the kern | Rows with a border off, with the kern |
|---|---|---|---|---|
| JetBrains Mono | 222 | 12 of 18 | 14 | 0 |
| Menlo | 222 | 12 of 18 | 14 | 0 |
| SF Mono | 206 | 11 of 18 | 13 | 0 |

With the kern, every border lines up. The 14 graphemes that are still off sit right after a wide grapheme. Each one is off by 0.7 to 2.6 pt, at most a third of a cell. The grapheme after it is on its column again.

The kern must go on every UTF-16 unit of the grapheme. The spike also put the kern on the last unit only, and on the first unit only. Each choice moved the borders of 9 or 10 rows, by up to 250 pt.

The fallback fonts change no line height. Apple Color Emoji, PingFang and Hiragino give the same line height as the monospace font in all 18 rows. A fixed line height, set with the paragraph style, changed nothing.

Colors and styles. The corpus has 68 cases:

- the 16 colors, as text and as background
- ten of the 256 colors, as text and as background
- truecolor, in the semicolon form and the colon form
- bold, dim, italic, underline, reverse and strikethrough
- four combinations, and reverse with colors
- a reset in the middle of a line

The scenario looks at each part of each line. It reads the foreground, the background, the font traits, the underline and the strikethrough from the text storage. It compares them with the values of the client theme. All 68 cases match.

The client theme of the app maps the 16 colors to the brand palette. The palette has no cyan, so the spike uses the mean of green and blue. With the brand background, the named colors give a contrast of 5.9 to 16.7, except black (1.4) and bright black (3.2).

The owner compared the app with the terminal client, side by side on one server, with the command `run.sh look`. The owner accepted the look of the colors, the styles and the tables. The comparison showed three differences:

- The 16 named colors differ, as expected. The terminal picks its own colors, and the app uses the brand palette.
- The colors of the 256-color table also differ. The terminal of the owner draws its own colors for that table, and the app uses the standard values.
- In the app, the default text on a bright background is hard to read, because the bright colors of the brand palette are pale. Black text on the dark background is also hard to read.

The third difference is a fact for the choice of the 16 colors of the app.

### A table of 120 columns in a narrow window

The window was 600 pt wide, about 73 columns at 13 pt.

| Mode | Lines of the table that wrap | Font |
|---|---|---|
| Wrap | 14 of 14 | 13 pt |
| Shrink the pane | 0 of 14 | 7.9 pt for all lines |
| Shrink only the wide lines | 0 of 14 | 7.9 pt for the table, 13 pt for the rest |
| Sideways scroll | 0 of 14 | 13 pt |

The scroll to the right edge took 0.15 ms. A wrapped table cannot be read. Sideways scroll keeps the size of the text, and a shrink of the wide lines keeps all of the table on the screen.

### Image lines

The log of one million lines holds 33 image lines of 3 to 6 rows. The app draws a local test image for each one. It fetches nothing. The scenario scrolls up by 40 pt each frame for 300 frames, past the image lines of the tail, and then down again.

| Images | Direction | Frames | Late frames | Content jumps | Changes of the document height | Moves of the scroll bar against the scroll |
|---|---|---|---|---|---|---|
| Shown | Up | 300 | 0 | 0 | 275 | 8 |
| Shown | Down | 300 | 0 | 0 | 0 | 0 |
| Not shown | Up | 300 | 0 | 0 | 274 | 4 |
| Not shown | Down | 300 | 0 | 0 | 0 | 0 |

The scroll passed four image lines on the way up. A content jump is a move of the top line by more than 1 pt away from the scroll step. No run had one. The view scrolls up into rows that TextKit 2 did not lay out before. At nearly every frame, TextKit 2 then corrects its estimate of the document height. The scroll bar then moves back a little, 8 times with the images and 4 times without them. The image lines add to this effect, but they do not cause it.

The scenario selected five lines, with an image line in the middle, and copied them. The copy held the five lines, with the URL in place of the image. It held no object replacement character.

### VoiceOver, a first look

The scenario asks the accessibility of the text view the same questions that VoiceOver asks: the role, the line of a character, the text and the frame of a line, and the attributes of a row.

| Storage | Lines in the view | Line of a character | Frame of a range | Peak footprint |
|---|---|---|---|---|
| Window | 2,000 of 10,000 | 92 ms | 0.08 ms | 39 MB |
| Window | 2,000 of 1,000,000 | 95 ms | 0.10 ms | 168 MB |
| All lines | 100,000 | 4.6 s | 17.5 ms | 591 MB |

The role is a text area with the label "Log of the world". The text of a row is the text of the line, with no escape code. Its attributes hold the font and the color. The window storage keeps each answer short. With all lines in the view, the first question takes 4.6 s.

The owner then used VoiceOver itself, with speech, on a log of 10,000 lines. The command was `run.sh app 10000 hold`. The owner reported that VoiceOver worked. The report names no single kind of row, so it is a pass for the log as a whole.

### The binding

UniFFI 0.33 made the Swift binding from proc macros, with no interface file. A Swift class takes the listener as a callback interface. The core calls it on its own thread, and the app moves each change to the main thread. The binding added no measurable time: the listener took 0.05 to 0.1 ms for each change.

## Not tested

These were out of the time limit:

- The core on iOS and iPadOS, and the app in the iOS Simulator.
- A live game, a long session of hours, and the memory of the app after hours of lines.
- Selection, find and copy over many pages of the window storage.
- Text scaling. The app has a fixed font size.
- Links in the log.
- The real bytes of an image, its decode and its cache.
- The trim of the lines above an image line in the window storage.
- A move of the scroll bar while the window storage loads a page at the top. The content does not jump. If TextKit 2 corrects its estimate of the height, the scroll bar moves back a little.
- The East Asian width of ambiguous characters. The app uses the narrow width.
- The colors of the client theme in a terminal with its own palette. The terminal client sends the 16 colors as palette indices, so the terminal picks the color. The app picks the brand colors.

## Source

The spike of issue 544, in pull request 553. The code is `spikes/native-log`, with the Rust core in `src`, the Swift app in `app` and the results in `results`. The script `spikes/native-log/run.sh` makes each result again:

- `run.sh build` builds `mu`, the core, the binding and the app. The app has an ad hoc signature.
- `run.sh all` runs every measurement of this page and writes the files in `results`.
- `run.sh app <lines> <scenario>` runs one scenario: `open`, `rate`, `align`, `wide`, `sgr`, `render`, `images` or `a11y`.
- `run.sh look` shows the app and the terminal client side by side, at the end of the same journal.
- `run.sh gpu` reads how busy the GPU of the whole machine is: idle, during the rate scenario and under a known load.
- `run.sh trace <template>` records an Instruments trace, with developer mode on. With the template "Animation Hitches", the script `hitches.py` also writes the times of each frame to `results/hitches.json`.

The command `cargo test -p native-log` in `spikes/` checks the corpus and the SGR conversion of the core.
