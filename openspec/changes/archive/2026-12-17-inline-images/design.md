# Design

## Context

See proposal.md for the motivation. These facts of the code shape the approach:

- `event_stream` in `crates/mu-server/src/service.rs` adds `player_names` and `listed_names` to each event while it sends the event. The journal does not hold them. The settings for this come from `Portal::names`, so a reload reaches each later event.
- `Journal::read` gives the events from a number on. For a number that the journal dropped, it starts at the oldest event that it holds.
- The core of a client runs its calls through `Effect` and `Call` in `crates/mu-model`. A line gets a number that no other line gets later, and a line cannot go in between two old lines.
- The core keeps the returned texts until the client takes them with `take_returned`, and the part `Returned` says that there are some.
- The terminal client makes its core before the probe of the terminal, and it starts the driver after the probe. No event comes before the driver starts.
- `PaneState` keeps `images` by line, and only `push_image` fills it. `Effect::TransmitImage` exists, and nothing returns it.
- `kitty::transmit` sends `q=2`, which hides each error. Termina gives a graphics answer as keys, and `LateReplies` drops such keys while it waits for the probe.
- `mu` refuses the MXP option of telnet, it has no code for Pueblo, and it records a GMCP message and does nothing else with it.

In this document, "the core" is `mu-model` inside one client, and "the server" is the `mu` server. A "picture" is the file behind a URL, and an "image line" is the line of a pane that shows it.

## Goals / Non-Goals

**Goals:**

- A person who can write game text can make the server send at most one `GET`, and one more for each of up to 3 redirects, only to public `https` hosts, and nothing to the network of the player.
- The client gives the terminal only bytes that the server wrote itself.
- A native client can use the same field, call, lines and answers.
- A later change can add Pueblo, MXP or GMCP as one more source of URLs, with no change of the fetch or of the clients.

**Non-Goals:**

- To hide the player from the host of a picture. The host sees the address of the server. That is why the default is off.
- A general proxy for clients.

## Decisions

### D1: The server finds the URLs and names them in the event

`Event` gets the field `repeated string image_urls = 11`. The server fills it while it sends an event, as it does for `player_names`. So the journal does not change, and a reload and a replay both use the setting of the moment.

Only an event of the kind `LINE` from the game gets URLs. An event whose streams are all streams of `mu`, such as a row of the hidden list, gets none.

One function, `images::of_event`, takes the whole event with its kind, source, streams and text. Both `event_stream` and `GetImage` call it, so a call can never use a URL that the event did not name.

It gives the text to `images::find`. This one works on the visible text of `mu_core::rules::plain`, which the line rules use too. It takes the first 8 KiB of it, at the end of a character. If the text was cut, a link that touches the cut is left out, because its end is not known. `linkify` with `LinkKind::Url` finds the links and leaves out the punctuation around them. The crate `url` parses each link, and one function `allowed` decides: the scheme `https`, a host, no user name, no password, the port of the rules, and at most 2048 bytes. Then the path has to end in one of the five extensions. The event holds the link as the text has it.

Alternatives:

- Each client finds the URLs. Then each client needs the same rules, and the server still has to check them.
- A line rule or a Lua function marks the line. The user then has to write a rule before the first picture shows. It can come later as a second source.
- Each `https` link is a candidate, and the server asks the host for the type. A `GET` or `HEAD` of any link can act, for example on a login link with one use, so the extension comes first.
- The server fetches at once and names only real pictures. Then a line waits for a download, or a second event has to follow. A game could also make the server fetch at any time.

### D2: One call gives a picture, and the event is the permission

`rpc GetImage(GetImageRequest) returns (GetImageResponse)` takes `uint64 seq` and `string url`. The server reads one event from `seq` on and gives `not_found` if its number is not `seq`. Then it runs `images::of_event` on it again, and goes on only if the URL is in the result. So a client cannot use the server to fetch any other URL, and a number that names another event after a restore of the journal gives `not_found`.

The answer holds one of two messages:

- `Image`: `content_id` (the SHA-256 of the PNG as hex), `width`, `height` and `png`.
- `ImageFailure`: `reason`, a text for the user, and `can_retry`.

`can_retry` is true for each cause that can pass: a limit of the server, the time limit, a name that does not resolve, a lost or refused connection, and the status 429 or 5xx. It is false for a refused address or redirect, each other status, a file that is too large or no picture, a picture with too many pixels, a certificate that the server refuses, a host with no TLS that the server takes, a host name that no certificate can hold, an answer that breaks the rules of HTTP, and a server that has no HTTP client. A TLS alert of the host counts as a refused connection.

Only an error that the server knows as a lost or refused connection allows another try: the connection did not open, `hyper` says that it ended before the whole answer came, or the error of the system is one of an ended connection. Each error that the server does not know is final. `reqwest` gives its errors with the one of `hyper` inside, so `mu-server` names `hyper` too, which is already in the build.

The server makes its client one time in a run, so a server with no client stays without one until the next start. The server still keeps the failure of a host for 10 minutes, so a client that asks each minute causes one request in 10 minutes.

A wrong use is an error of the call: `not_found` for an event or URL that the server does not know, and `failed_precondition` for `images.mode = "off"`. Everything that the host or the file causes is an `ImageFailure`.

A call does not hold up the stop of the server. The host chooses how long a fetch takes, and the stop waits for each open call. So a stop ends the call with `unavailable`, as it ends each stream.

The size is in pixels. A cell of a terminal and a point of a window differ for each client, so the server cannot give rows and columns.

A PNG of 960 by 960 pixels with 4 channels holds at most 3.7 MB, and the limit of a message is 4 MiB. The test of the worst case covers this.

### D3: The server does the fetch, and only for a call

The fetch is in `mu-server`, because `mu-core` has no wire format and no API. The server has each journal event, it is the one place with one cache for all clients, and a client without a network of its own can show pictures too.

The fetch starts with a call, and the client calls only for a line on the screen. So a busy channel costs nothing while nobody looks, and a replay of the journal causes no burst.

The trade: the host learns when the player looks at the line, and a picture that the host removed before that moment is lost. The alternative is a fetch at the arrival. It hides the moment of the look, but then each person who can write a line makes the server call a host at a moment that this person chooses, also when no client runs.

### D4: The setting is `images.mode`

The table follows `anti_idle.mode` in the layers: `ImagesFields { mode: Option<ImagesMode> }` with `Off` and `Fetch`. A text value leaves room for a later mode. Each layer of the user can set it, a shared plugin layer cannot, and no built-in type does. `Settings` and `Published` carry the value, and `Portal::images(world)` gives it, as `Portal::names` does. So `apply_live` applies a reload with no new connect.

The default is `off`. A fetch tells the address of the server to a host that another player can choose, and the player has to agree to that one time. One line in `global.toml` turns it on for each world.

### D5: A fetch has one set of rules

`images::Rules` holds the list of the refused addresses, the port and the roots for TLS. `Rules::public()` is the only constructor outside the tests: port 443, the roots of the system, and the refused networks. The tests of the module make rules with the port, the address and the root of a local TLS server. No flag, file or environment variable changes the rules.

The crate `reqwest-ssrf-guard` gives the address check. `Acl::new().deny_local_network()` refuses the private, loopback, link-local, shared, multicast and reserved networks, and the IPv6 forms that hold an IPv4 address. The rules add `198.18.0.0/15`, the three documentation networks, `2001:db8::/32`, `168.63.129.16/32`, `192.88.99.0/24`, `2001::/23`, and `3fff::/20`, which the crate leaves open. They also refuse each IPv6 address outside `2000::/3`, because that is the one block with public addresses. The only exception is `64:ff9b::/96`, the prefix of NAT64. The crate checks the IPv4 address in it. The workspace pins the crate to one exact version, with its default features only.

The check runs at three places:

1. Before the request, `allowed` and `Acl::validate_url` check the URL. This covers an address in the URL.
2. `Acl` is the DNS resolver of the `reqwest` client. It drops each refused address of an answer and fails if none is left. `reqwest` connects to the addresses that the resolver gave, so a second DNS answer cannot change the target.
3. A redirect policy of our own runs `allowed` and `validate_url` for each target and stops after 3 redirects. The policy of the crate follows 10 redirects, so the client does not use it.

The client also has `no_proxy()`, because a proxy does its own DNS and so goes around the check. It has `https_only(true)`, `referer(false)`, the user agent `mu`, no cookie store and no decompression. Each fetch makes a new connection (`pool_max_idle_per_host(0)`).

The crate is young and has one maintainer, and it fixed two holes in its last release. So the first task is a security review of the pinned version. If the review fails, the task stops and the owner chooses between `http-acl-reqwest` and a small resolver on `ipnet` in our code. The test `each_refused_network` names each network, so they hold for each of the three.

Alternatives:

- Our own list of networks. The standard library has no stable `is_global`, and the IPv6 forms are easy to miss.
- The network rules of the operating system, such as a proxy or a sandbox. `mu` is one binary that a player starts, so it cannot ask for that.

### D6: The limits of time, size and number

| Limit | Value | Reason |
|---|---|---|
| Wait for a free place | 5 s | The client waits at most 30 s for a call |
| Connect | 5 s | |
| One fetch, with redirects, read and decode | 20 s | 5 s and 20 s stay below 30 s |
| Body | 8 MiB, counted while it comes | `Content-Length` can lie, so it only ends a fetch early |
| Fetches at the same time | 4, a `Semaphore` | |
| Fetches of a world | 30 at once and then one each 2 seconds, a `governor` limiter | One screen full of pictures fits. A window of exactly one minute would need code of our own |
| Decodes at the same time | 1, a `Semaphore` whose place goes into the task of the decode | Bounds the memory, also after a caller went away |

The place comes first and the limiter second, so a fetch that gets no place takes nothing from the limit of the world. `TokioClock` of `crates/mu-core/src/session.rs` becomes public, and the limiter uses it. So a test can move the time.

### D7: The server decodes, makes smaller and writes again

The crate `image` with only the features `png`, `jpeg`, `gif` and `webp` does this in `spawn_blocking`:

1. `ImageReader::with_guessed_format` reads the type from the bytes. The header `Content-Type` and the extension have no effect.
2. `total_bytes()` of the decoder gives the size from the header of the file. More than 128 MiB ends here. `Limits::max_alloc` gets 128 MiB too. With `into_decoder`, it counts only the buffers that a decoder needs beside the picture, so a GIF of exactly 128 MiB still decodes.
3. The decode gives the first frame.
4. A picture over 960 by 960 pixels gets smaller with its proportions, and no side gets under 1 pixel. This uses `thumbnail`, because `resize` first makes a copy with 16 bytes for each pixel that can be larger than the picture.
5. The orientation tag turns the small picture. The box is a square, so the result is the same as a turn before step 4, and it needs no second large buffer.
6. The PNG encoder writes 8-bit RGBA or RGB.

The decoder of WebP takes no limit, so a check of the sizes in the file comes before step 2. A chunk that names more bytes than the file has gives `not-a-picture`. A lossy frame of more than 128 MiB gives `too-many-pixels`, also inside a small picture.

So a terminal never gets a byte of the file, and the metadata of a photo goes away. A panic of a decoder ends only its task and gives the result `not-a-picture`.

The alternative is to pass the file on. Kitty takes only PNG, so most files need a decode anyway, and a decoder of a terminal would then read bytes of a stranger.

### D8: The cache has a fixed part in memory and a fixed part on the disk

A read looks in the memory, then in the file, and then it asks the host. A picture from the host goes into both. So the memory has one size, whatever the games send, and the file holds the rest.

`moka` has no disk part of its own. Its load function on a miss is the place where the file comes in. The server writes a new picture into the file at once, and not when the memory drops it, so a crash loses nothing.

Memory: `moka::future::Cache` with the URL as the key and 32 MiB as the limit. The weight is the bytes of the PNG, the URL and the reason. The cache uses `EvictionPolicy::lru()`. The default of `moka` is TinyLFU, which can refuse a new picture and keep an older one. `moka` removes entries a moment after an insert, so the code runs its pending tasks after each insert. Concurrent calls for one URL join one load, and the load is the look into the file and then the fetch. A failure lives only here, for 10 minutes. A refusal by the limiter or the places is never kept, because then no host was asked.

Disk: one SQLite file with the crates of the journal, `rusqlite` and `rusqlite_migration`. It has two tables:

| Table | Columns |
|---|---|
| `pictures` | `content_id` (key), `png`, `width`, `height`, `used_ms` |
| `urls` | `url` (key), `content_id`, `fetched_ms`, `used_ms` |

So the file keeps a picture by its content, as the issue asks, and two URLs with the same picture take its space one time. One transaction adds a picture and drops the ones past 512 MiB or 10000 URLs, the oldest `used_ms` first. A picture with no URL goes too.

Each use counts in the file, also one that the memory answers: the server then sets `used_ms` of the URL and of the picture before it answers. Without this, the picture that the players use the most would look the oldest in the file. A client asks only one time for a picture that it holds, so these writes are few.

An entry in memory holds the `fetched_ms` of its row, and a load from the file does not change it. Each hit, in memory or in the file, compares it with the time of the call. A picture that is 30 days old or older counts as a miss, so the server fetches it again. The open of the file and each transaction that adds a picture also delete the URLs of that age, and then the pictures with no URL.

SQLite uses the free pages again, so the file does not grow past the limit and the overhead of the pages. The limit of the URLs is there because a game can send one small picture at many URLs.

A read compares the SHA-256 of the bytes with the content id. A row that does not match goes away, and the server fetches again. So a terminal gets only bytes that the server wrote, also after a fault of the disk.

The file is `mu/images.db` under `XDG_CACHE_HOME`, else `.cache/mu/images.db` under `HOME`. XDG keeps that directory for files that a user can delete. `mu-cli` gives the path to the server, as it does for the journal file. The server opens the file at the first picture, with the permissions 0600. The work runs in `spawn_blocking`. Two servers of one user can share the file, so it has no exclusive lock, and a write waits at most 1 second for the other one. A write that waits longer is left out, and the file stays in use. The picture that a read found still goes to the client. If the server replaces the file, it logs one warning with the path and the cause. With neither variable, the server has no path and works with the memory alone.

A fault of the file never stops a picture. If the bytes are no database, if a read or a write finds a damaged page, if the application id is not `0x6d75696d` (`muim`), or if the format is later than the one that the server knows, the server deletes the file with its journal files and makes a new one. It does this one time in a run, so a bad disk cannot make it do so again and again. If it cannot open or write the file, it logs one warning with the path, and works with the memory alone until the next start.

The age of a picture comes from the clock of the system, because it has to hold over a restart. The functions of the cache take the time as an argument, so a test gives it.

The peak of the memory of the whole feature in the server is then fixed: 32 MiB of cache, 4 files of 8 MiB that come in, and one decode. The decode holds a picture of at most 128 MiB, its smaller copy, and the work buffers of the decoder. The largest work buffer is the one of a progressive JPEG with four color channels. It is 8/3 of the picture, so one decode needs at most about 470 MiB, and an ordinary picture needs far less.

The four items for stored data:

1. The migration: the file is new, so no older format exists. The first format is 1, as the first entry of a list of migrations. A later format adds an entry.
2. The library is `rusqlite_migration`.
3. The journal does not change, so the server makes no copy of it.
4. No older build wrote this file, so no test can open one. The test `a_file_of_a_later_format_is_replaced` covers the other direction.

Alternatives:

- Memory alone. The owner refused it. Each restart also loses each picture, and the host can be gone by then.
- `foyer`, a crate for a cache in memory and on the disk. It is maintained and in wide use, and it would save our code for the disk. But it is built for servers that move much data, and `mu` keeps a few hundred small pictures for one player. It has no expiry by age, its disk part drops whole blocks of 16 MiB and not the picture that nobody used for the longest time, and it keeps a picture once for each URL. Its file format belongs to the library, so `rusqlite_migration` cannot move it. It also brings the C libraries of `lz4` and `zstd`, and it needs an exception in `deny.toml`, because it uses the unmaintained crate `paste` (RUSTSEC-2024-0436). The exception alone would be no reason against it.
- `cacache`, which stores files by content. It has no limit of the size and drops nothing by itself.
- The disk alone, with no part in memory. It is simpler, but calls for one URL still have to join, and the failures need a place.

### D9: The core adds the image lines and holds the answers

`Core::draw_pictures()` says that this client draws pictures. The terminal client calls it after the probe and before it starts the driver. It is not a field of `Setup`, because the core exists before the probe.

`State::on_event` adds a line of the new kind `LineKind::Image { event: u64 }` for each URL, directly after the text line and in the same panes. The text of the line is the URL. A client that draws no pictures gets no such line, because the text line already shows the URL.

`Core::ask_picture(event, url) -> bool` starts the call `GetImage`. It gives false if 4 calls run or wait, and the client then asks again later. `Core::take_pictures() -> Vec<PictureAnswer>` gives the answers and removes them, as `take_returned` does. The new part `StatePart::Pictures` says that there are some, and the field `pictures` of `Snapshot` gives their number. A `PictureAnswer` has the URL and one of two values: a picture (content id, width, height, PNG bytes) or a failure (reason, can retry). All values are owned.

The answer does not travel in a change. The terminal client drops a change when its queue is full, and it ignores a change that its snapshot already includes. A picture in such a change would be lost.

`Call::Picture` names the new call. Its deadline is the one of each call.

### D10: The terminal client holds the state of each picture

A new module `pictures.rs` of `mu-tui` has the type `Pictures`. It maps a URL to one of these states: asked, shown with an `Image`, or failed with a reason and the time of the next try. A URL that is not in the map shows its URL. The panes get it as an `Arc`, as they get `Caps`, and `rows_of` looks up the URL of an image line in it. `push_image` and the field `images` go away. The drawn line of the window, `Shown`, keeps the URL of an image line apart from its text. The lookup and the copy use that URL. In a pane of all worlds, the text has the owner in front, as each line there has. The picture has no owner, because the text line above it names the owner. The example `image-pane` and the tests use the new way.

One picture takes these steps:

1. `view` notes the URLs of the image lines that the frame shows. If one of them needs a request, the loop puts `Msg::Drawn` into its queue after the frame. This message alone needs no new frame. `update` then calls `ask_picture` for each of them. If the core refuses one, the client asks for nothing more until it took an answer. The frame after that answer starts the next request. So no frame follows only from a refused request, and the loop reads its sources.
2. The change with `StatePart::Pictures` comes. `update` takes the answers at the end of each message, and not only for this change, because a full queue can drop the change and a snapshot can already include it. A message also follows a dropped change. `Model::sync` does not take them, because `view` calls it inside the draw while a journal loads, and an effect cannot run there. For a picture with a new content id, it makes an `Image` with a new id and the size of D11, and returns `Effect::TransmitImage`. The loop does each effect before the next frame, so the terminal has the picture before the placeholders.
3. With more than 64 pictures, `update` also returns `Effect::DeleteImage` for the one that a frame showed the longest time ago. The map forgets its URLs. A picture of the last frame never goes. While the last frame shows 64 pictures, the client asks for nothing, and it drops an answer that still comes. The map then forgets the URL of that answer, so a later frame with fewer pictures asks for it again. Without this rule, 65 pictures on one screen would push each other out without end. 64 pictures of 960 by 960 pixels take 236 MB in the terminal, and kitty deletes pictures over 320 MB by itself.

The ids start at 256, above the id 31 of the probe. An id is never used again in one run. So a late error names only its own picture.

The map holds at most 512 failures. The time of a retry comes from the clock of the model. One picture keeps at most 64 URLs, because a game can name the same picture at many URLs. Over that, the oldest URL that is not on the screen goes.

The type `Album` of the model holds the rest: the pictures of the terminal, the image lines of the last frame, the refused content ids and the size of a cell. The panes do not need it, so they share only `Pictures`.

When a line changes its rows, an anchor on it moves to the start of the line. A pane at the bottom has no anchor, so it stays at the bottom. An image line is one unit for a selection, so a selection end on it does not depend on its rows, and its row shows as selected as a whole.

On the normal way out, `screen::leave` writes the delete command for each picture.

### D11: The size in cells

`Album` gets the size of a cell from `screen::cell`, which the loop reads at the start and after each resize of the terminal. With none, it uses 10 by 20 pixels.

The factor is the smallest of 1, 40 columns by the width, and 20 rows by the height. Each side is then rounded up, and it is at least 1. `kitty` fits the picture into that box and keeps the proportions. 40 columns are half of a common terminal, so a picture fits into one of two panes side by side.

### D12: The client reads the errors of the terminal

This is the answer to QUAL-15. `transmit` sends `q=1` in place of `q=2`. So the terminal is silent after a success and answers an error. After the last chunk, the loop sends the query of the primary device attributes (DA1), which each terminal answers in order. An error can come only before that answer.

`LateReplies` gets two changes. It counts the answers to DA1 that still have to come, because two pictures can be on their way. It also keeps the text of a graphics answer and gives it as `Taken::Graphics`. It keeps at most 256 keys of the text and drops the rest, up to the end of the answer or the answer to DA1. Today the key 257 and the ones after it go to the editor. The update reads the id and the message with the parser in `probe.rs`. An id that the client did not send does nothing. The message loses its control characters and is cut at 64 characters.

The client keeps the content id of each refused picture with its reason until it ends, apart from the failures of D10. The same bytes would fail again, also at another URL. This set holds the last 512 of them. The client also keeps the ids of the last 64 pictures that it deleted, because the error for such a picture can come after the delete.

The row of a failed picture has the reason before the URL. A long reason loses its end, so that the URL fits into the pane. It keeps at least 40 columns.

### D13: The signals

| Name | Kind | Attributes |
|---|---|---|
| `image.fetch` | span | `mu.world`, `mu.image.result` |
| `mu.image.fetches` | sum | `mu.world`, `mu.image.result` |

The spans of `GetImage` at the server and at the client come as for each other call. The finder runs for each line, so it is a hot path and gets no span. A log line or a span never holds a URL or a host. An error of `reqwest` holds the URL, so the code maps the error to one of the results, and the text of the error goes nowhere.

The certificate check of the system logs each certificate that it refuses, and on Linux its text can name the host. So the client of the pictures wraps this check in one that runs it with no log. The check of a game world still logs.

### D14: The architecture and the pages

The part `images` of `architecture/target.c4` moves into `architecture/model.c4` as a built part, with its new text: the server fetches a picture when a client asks for it. The overview picture `target-state` shows it as built.

A new decision page `inline-images.md` states the rules of D1 to D8 and what enforces each one. The page `output-pane.md` gets the change of D10, and `telemetry.md` the rows of D13.

### D15: What mu claims of the kitty graphics protocol

| Part of the protocol | Test |
|---|---|
| Transmit and display with `a=T`, `f=100` and `U=1`, with `c` and `r` | `small_image_is_one_chunk` |
| Chunks of at most 4096 bytes with `m` | `large_image_is_chunks_of_4096` |
| `q=1` on each chunk | both tests above |
| An error answer `ESC _G i=<id>;<message> ESC \` | `an_error_of_the_terminal_shows_the_url` |
| Delete with `a=d`, `d=I` and `i` | `a_delete_names_one_picture` |
| Unicode placeholders with row and column marks and a 24-bit id | the tests of `crates/mu-tui/tests/pane.rs` |

`mu` does not claim these parts: pictures from a file or shared memory, raw pixels, compression with `o=z`, animation, image numbers with `I`, placements with a z-index or an offset, relative placements, and ids above 24 bits.

## Risks / Trade-offs

- [The host learns the address of the server and the moment of the look] → The setting is off by default, the guide says it next to the key, and the request holds nothing else.
- [A host in the network of the player can have a public IPv6 address, or the router can send its own public IPv4 address back inside] → The rules cannot see this. Only `https` on port 443 with a certificate that the system trusts for that name gets a `GET`, and the player never sees a byte that is no picture. The guide of the configuration names it.
- [The guard crate is young] → The pinned version gets a security review, our tests name each network, and the crate can be replaced behind `Rules`.
- [The cache file shows which pictures the player looked at] → Only the user of the server can read it, as with the journal, which holds the same URLs.
- [A decoder has a bug] → The crate has no C code, only four formats are on, the size is checked first, and the decode runs alone in its task. The process has no sandbox.
- [A big PNG blocks the loop of the client while it writes to a slow SSH link] → The worst case is 5 MB of base64. A photo is usually below 1.5 MB. A key waits for that time. If it hurts, a later change can ask the server for a smaller size.
- [A player behind a required proxy gets no pictures] → The reason shows in the line. A proxy would do the DNS, so the check would not hold.
- [Some DNS tools of VPN clients answer each name with an address of `198.18.0.0/15`] → Pictures fail there with the reason that the address is not public.
- [A host refuses the user agent `mu` or links from other sites] → The status shows in the line.

## Migration Plan

No present data changes, and the file `images.db` is new. The field and the call are new, so an old client works with a new server. A new client with an old server gets no URLs, so it makes no call. To go back, install the old release. An old release refuses the unknown table `images`, so remove the table first. It does not read `images.db`, so you can delete that file.

## Requirement map

| Requirement | Decision |
|---|---|
| An event names the pictures of its line | D1 |
| The pictures of one line have a limit | D1 |
| A client gets a picture by the event that names it | D2 |
| The server fetches only on a request of a client | D3 |
| A fetch reaches only a public address | D5 |
| A redirect follows the rules of the first URL | D5 |
| A request tells the host little | D5 |
| A fetch has a size limit and a time limit | D6 |
| The content decides the type | D7 |
| A picture has a size limit after the decode | D7 |
| The server gives a clean and small picture | D2, D7 |
| The server keeps a picture in memory and on the disk | D8 |
| The kept pictures have a fixed size | D8 |
| The file of the pictures is private and can go | D8 |
| The fetches of a world have a rate limit | D6, D8 |
| The server runs few fetches at the same time | D6, D8 |
| A failure says whether a later call can work | D2 |
| The images of a world are off by default | D4 |
| A shared plugin layer cannot turn on the images | D4 |
| A reload applies the images to an open session | D1, D4 |
| A span and a metric for each fetch of a picture | D13 |
| No URL of a picture in the telemetry | D13 |
| A line has a kind and no part of the theme | D9 |
| Each other change names its parts | D9 |
| A picture gets an image line under its text line | D9 |
| The core asks for a picture only when the client asks | D9 |
| The client takes each answer one time | D9 |
| An image falls back to its URL | D10 |
| A picture that comes does not move the place of the reader | D10 |
| The client asks for the pictures on the screen | D9, D10 |
| The terminal gets a picture before the frame that shows it | D10 |
| A picture has a size in cells | D11 |
| An error of the terminal shows | D12 |
| The client asks again only if that can help | D10 |
| The terminal holds few pictures | D10 |

## Reuse

- The field of the event: `player_names` in `crates/mu-server/src/convert.rs` and `event_stream` in `crates/mu-server/src/service.rs`.
- The finder, the rules, the fetch and the cache: `crates/mu-server/src/images.rs` (new) and `crates/mu-server/src/images/store.rs` (new), with the crates `linkify`, `url`, `reqwest`, `reqwest-ssrf-guard`, `image` and `moka`. The visible text comes from `plain` in `crates/mu-core/src/rules.rs`.
- The file of the pictures: `rusqlite` and `rusqlite_migration`, as `crates/mu-core/src/journal/migrate.rs` uses them, and the path as `default_journal` in `crates/mu-cli/src/journal.rs` makes it. The open code of `crates/mu-core/src/journal/file.rs` is not shared. It takes an exclusive lock, checks a hash chain, and never deletes a file that it does not know, but the cache does the opposite in each of the three.
- The limiter: `governor` with `TokioClock` of `crates/mu-core/src/session.rs`.
- The TLS provider: `crates/mu-core/src/tls.rs`.
- The setting: `AntiIdleFields` in `crates/mu-core/src/world/layer.rs`, its checks in `crates/mu-core/src/world/check.rs`, and `Portal::names` in `crates/mu-core/src/portal.rs`.
- The call of the core: `Call` in `crates/mu-model/src/calls.rs` and `Effect` in `crates/mu-model/src/input.rs`.
- The answers that wait for the client: `take_returned` in `crates/mu-model/src/core.rs`.
- The state of the pictures: `crates/mu-tui/src/pictures.rs` (new), which the panes get as they get `Caps` in `crates/mu-tui/src/pane.rs`.
- The commands of the terminal: `crates/mu-tui/src/kitty.rs`.
- The errors of the terminal: `crates/mu-tui/src/model/late_replies.rs` and the parser in `crates/mu-tui/src/probe.rs`.
- The local TLS host of the tests: the certificates of `crates/mu-fake-server/src/certificates.rs` and `axum-server`, as `crates/mu-cli/tests/support/collector.rs` uses it. Both become dev-dependencies of `mu-server`.

## Invariants

- I1: The finder gives only URLs that `allowed` accepts, at most 4, for any text. Enforced: `crates/mu-server/src/images.rs`. Test: the property test `each_found_url_is_allowed`, and `a_url_over_the_end_of_the_8_kib`.
- I2: No connection goes to a refused address. Enforced: `crates/mu-server/src/images.rs`. Test: `each_refused_network`, `a_redirect_to_a_private_address_is_refused`, `a_redirect_to_another_port_is_refused` and `the_binary_refuses_a_local_name_and_uses_no_proxy`.
- I3: The bytes of the host never reach a client. Enforced: `crates/mu-server/src/images.rs`. Test: `metadata_does_not_reach_the_client`.
- I4: No URL and no host is in a signal. Enforced: `crates/mu-server/src/images.rs`. Test: `the_url_of_a_picture_stays_out_of_the_telemetry`, `a_failed_fetch_names_no_url` and `a_refused_certificate_names_no_host`.
- I5: A frame shows placeholders only for a picture that an earlier effect sent. Enforced: `crates/mu-tui/src/model/album.rs` and `crates/mu-tui/src/run.rs`. Test: `a_picture_goes_to_the_terminal_before_its_frame`.
- I6: The terminal holds at most 64 pictures of one client. Enforced: `crates/mu-tui/src/model/album.rs`. Test: `the_picture_seen_the_longest_time_ago_goes`, `a_65th_picture_on_one_screen_makes_no_loop` and `a_dropped_answer_is_asked_again`.
- I7: The interface of the core holds only owned values. Enforced: `crates/mu-model/src/edge.rs`. Test: `the_interface_of_mu_model_holds_owned_values` in `crates/mu-cli/tests/source_rules.rs`.
- I8: A call fetches only a URL that its own event names. Enforced: `crates/mu-server/src/service.rs`. Test: `an_unknown_event_is_not_found` and `a_url_of_a_sent_line_is_not_found`.
- I9: A picture takes 1 to 40 columns and 1 to 20 rows, for any size of the picture and of a cell. Enforced: `crates/mu-tui/src/pictures.rs`. Test: the property test `each_size_fits`.
- I10: The cache never goes past its sizes, for any order of pictures, URLs and reads. Enforced: `crates/mu-server/src/images/store.rs` for the file, and `crates/mu-server/src/images.rs` for the memory. Test: the property test `the_file_stays_in_its_limits`, and `the_memory_has_a_limit`.
- I11: The cache gives no picture 30 days or more after its fetch. Enforced: `crates/mu-server/src/images/store.rs` for the file, and `crates/mu-server/src/images.rs` for the memory. Test: `a_picture_stays_thirty_days`.

## Not covered

- A clock of the system that goes back. A picture then stays longer by that time, and a new one can look like the oldest.
- A player who quits while the terminal still answers a picture. The answer can show in the shell.
- A call that joins the fetch of another world at its limit. It gets the same refusal, which says that a later call can work.
- An old picture in the file of a server that runs on and gets no new picture. The server never gives it after 30 days, but its row stays until the next start or the next new picture.
- A URL that the game broke over two lines. The server sees two lines, and neither holds the whole URL.
- A picture with no extension in its path, such as a link of a file host. A fetch of any link is not safe.
- A `http` URL. Its content can change on the way, and the request shows the URL to the network.
- A picture that the host removed before the first look, or after the cache dropped it. The line shows the status.
- The space of the file after a big cache gets small. SQLite keeps the free pages for later pictures, and the file does not shrink by itself.
- A host in the network of the player with a public address. See the risks.
- The pictures of the terminal after a panic or a kill of the client. The panic hook only restores the terminal.
- A new size of the font while a picture shows. Its cells stay, and the terminal scales the picture into them.
- A pane with fewer than 40 columns. The existing rule clips the picture at the right edge.
- A failed picture in a narrow pane, or one with a long URL. The reason keeps at least 40 columns, and the URL is cut at the right edge. The text line above has the whole URL.
- Two worlds whose lines name the same URL, where the server refuses the event of one of them, for example after its mode went off. The client keeps an answer for each URL, and it asks with the first line on the screen. So the other line shows the reason too, until the first one leaves the screen and a minute passed.
- A file that another program locks for the whole run. The server then keeps the pictures in memory, and it logs nothing.
- An error for a picture that the client deleted more than 64 pictures ago. The client can then send that picture one more time.
- A jump of the rows above the place of the reader when the client deletes an old picture. The top line stays, but the scroll bar does not count rows.
- A terminal that takes a picture and drops it later without an error. The cells are then empty.
- The time of the decode. The limit of 20 seconds answers the client, but the decode in its thread runs to its end. Only one runs at a time.
- The kitty protocol through tmux or screen. The probe finds no graphics there, so no image line shows.

## Notes of the work

The security review of task 1.1 read `reqwest-ssrf-guard` 0.3.0 (crate SHA-256 `ba9650010ac6da1846243c2228e4fcd92cad1b6eeae0b2d1e7c3ae687464c796`). It read the source and ran nothing. The verdict is: safe to use as D5 wires it. The findings are:

- Low: the crate does not refuse some special networks. D5 now adds them.
- Low: `validate_url` accepts each name and each scheme. So the safety needs `https_only(true)` and the resolver on the same client. `allowed` checks the scheme and the host first.
- Low: the crate is young and has one owner. The exact pin makes each update a decision.
- For information: a rule that allows a host goes around the check of the addresses, and an error of the crate holds the host. D5 uses no such rule, and D13 drops the text.

The facts of task 1.2 come from the documentation and the source of each version that the workspace pins:

- `reqwest`: `dns_resolver` replaces the resolver of the client, and the connection goes to the addresses that it gave. A host that is an address skips the resolver, so `validate_url` is the only check for it. `resolve` and `resolve_to_addrs` go around the resolver, so the code never calls them. `without_url` removes the URL from an error.
- `image`: `with_guessed_format` keeps the old format if it finds none, and a reader from bytes has none. `ImageReader::decode` takes the bytes of the picture from `max_alloc`, and `into_decoder` does not. `orientation` comes from the decoder before the decode. The decoders of GIF and WebP give the first frame. The decoder of JPEG takes no limit of the memory. For a progressive file it holds 2 bytes for each sample of each channel. That is 2 times the picture for three channels, and 8/3 for four channels, because the picture comes out as RGB.
- `image`: the decoder of WebP ignores `Limits`. It makes a buffer of the size that the header of the Exif chunk names, which can be 4 GiB, and it decodes a lossy frame before it compares the size of the frame with the size of the picture. In an animation, it takes the chunk after the one of the transparency as such a frame, whatever its name is. So the server walks the chunks of the file first. A walk is 8 bytes for each chunk, and no crate in the workspace gives the chunks of a file, so this is our own code.
- `image`: `thumbnail` works on whole numbers, makes no copy between, and keeps each side at 1 pixel or more. It also makes a small picture larger, so the code calls it only for a large one.
- `moka`: `or_insert_with_if` joins the calls for one key and replaces a value for which its check gives true. If the first caller goes away, the next one runs its own load. The policy is `EvictionPolicy::lru()`.
- `linkify`: a link needs a scheme, and the finder leaves out the punctuation after it.
- kitty graphics protocol (the page "Terminal graphics protocol" of the kitty documentation): `q=1` hides the answer of a success and keeps the one of an error. `d=I` deletes the pictures of one id with their data, and `d=i` can keep the data. An entry into the alternate screen clears its pictures. The page does not say what happens to them at its end, so the client deletes its own pictures. A terminal has a quota for the pictures, and it deletes old ones when a new one does not fit.
