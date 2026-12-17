# Proposal

## Why

Games send the URLs of pictures. For example, the reply to `+finger` can hold a line with the URL of a portrait. The output pane can draw an image line, but no released code makes one, so the player has to open a browser.

The change is tracked by issue #13. Issue #414 is a part of it.

## What Changes

- The server finds the URLs of pictures in the lines of a game and names them in the event of the line. The text of the line does not change.
- A new call, `GetImage`, gives one picture. The server fetches it one time, checks it, makes it smaller, and gives the same bytes to each client.
- A client that draws pictures gets an image line directly under the text line.
- The terminal client asks for a picture when its line comes on the screen. It shows the picture in place of the URL of the image line.
- The client reads the errors of the terminal. If the terminal refuses a picture, the image line shows its URL and the reason. This closes the two review items of issue #13: QUAL-23 (nothing sends a picture) and QUAL-15 (an error of the terminal stays hidden).
- Each fetch of a picture gives a span and a count for the telemetry, with the world and the result. No signal and no log line holds the URL or the host.

What you notice:

| Choice | Value |
|---|---|
| Key | `images.mode`, in `global.toml`, a type, a game or a character: `"off"` or `"fetch"` |
| Default | `"off"`. With it, no event names a picture, and the server fetches nothing |
| Which URLs | `https` only, port 443 only, no user name or password in the URL, at most 2048 bytes, and a path that ends in `.png`, `.jpg`, `.jpeg`, `.gif` or `.webp` |
| Per line | The first 4 such URLs in the first 8 KiB of the line |
| When | The server fetches only when a client asks, and the terminal client asks only for a line on the screen. So a replay of the journal fetches nothing by itself |
| Address | The host of the picture sees the address of the machine of the server, and not the one of each device. It can also see when you looked |
| Refused | A private, local or reserved address, also after DNS or a redirect. More than 3 redirects |
| Limits of a fetch | 8 MiB, 20 seconds, and 4 at the same time. A world can start 30 at once, and then one more each 2 seconds |
| Limits of a picture | 128 MiB after the decode. PNG, JPEG, GIF and WebP only, by the content of the file. Only the first frame of an animation shows |
| Size | At most 960 by 960 pixels from the server, and at most 40 columns by 20 rows on the screen. A small picture is not made larger |
| Cache | Two parts, each with a fixed size: 32 MiB in the memory of the server, and 512 MiB in the file `mu/images.db` under `XDG_CACHE_HOME`. The picture that nobody used for the longest time goes first. After 30 days the server never gives a kept picture again. It fetches the picture again, and it deletes the old one at the next start or with the next new picture. A failure stays 10 minutes, and only in memory |
| Cache file | The server makes it with the first picture, and only your user can read it. You can delete it while the server is stopped. No flag or key changes its place or its size |
| Terminal | At most 64 pictures at a time, also on one screen. A line past that shows its URL. The client deletes the pictures when it quits |
| No kitty graphics | No image line and no fetch. The text line still holds its URL |
| A failure | The image line shows the URL and the reason. The client asks again after a minute only if the reason can pass, such as a limit, a lost connection or a busy host |

Differs from the issue: its comment proposes that the server fetches each picture when the line comes, and that the event holds the size in rows and columns. Here the server fetches when a client asks. So no line waits for a download, the journal keeps its format, and a game cannot cause a fetch while no client looks. The size is in pixels, because each client has its own cell size.

Differs from the convention of the field:

- BeipMU shows a picture with no question. mu asks the player to turn it on, because another player can choose the host that gets the address. Mail programs do the same with remote pictures.
- A `http` URL gets no picture. Most clients take both.
- The kitty documentation hides each reply of the terminal. The client asks for the errors.

Not in this change:

- Pictures through Pueblo, MXP or GMCP. mu has no part for Pueblo, it refuses MXP, and it only records a GMCP message. Issues #640, #641 and #642 track them.
- A line rule or a Lua function that marks another URL as a picture.
- A list of allowed hosts, a command to open one picture, and a setting for the size.
- Animation, sound and video.
- Pictures in a backup of the journal.
- A native client. It can use the same event, call and lines later.

Not tested: no automatic test fetches from a public host. No test shows the whole path in one run of the released binary, because the binary refuses the local test host. A person checks a picture in a real terminal by hand.

## Capabilities

### New Capabilities

- `image-fetch`: which URLs of a line are pictures, the call that gives a picture, the fetch with its safety rules, the limits, and the cache in memory and on the disk.

### Modified Capabilities

- `world-config`: the table `images` with its default and its values.
- `client-model`: the kind of an image line, its place under the text line, and the request for a picture.
- `output-pane`: an image line shows its URL until the terminal holds the picture, and after a failure.
- `terminal-client`: when the client asks, the size on the screen, the errors of the terminal and the number of pictures.
- `telemetry`: a span and a metric for a fetch.
- `developer-workflow`: the two new sub-models in the list of the rule for private fields.

## Impact

- Code: `crates/mu-server` (the finder, the fetch, the cache and the call), `crates/mu-core` (the setting), `crates/mu-proto` (one field and one call), `crates/mu-client`, `crates/mu-model` and `crates/mu-tui`.
- Dependencies of `mu-server`: `image`, `linkify`, `moka` and `reqwest-ssrf-guard` are new. `reqwest`, `rusqlite`, `rusqlite_migration`, `rustls`, `url`, `governor` and `hex` are already in the workspace, and `hyper` is already in the build.
- The API gets a field and a call. An old client ignores the field. No call changes.
- The cache file is a new kind of stored data. No present file changes its format, so this change moves no data.
- The target architecture has a proposed part "Image cache". This change builds it, so the model and the pictures change.
