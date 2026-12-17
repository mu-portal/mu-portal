---
title: Inline images
description: The server fetches the picture of a game line when a client shows the line, checks the address, makes a clean small picture, and keeps it in a cache with a fixed size.
sidebar:
  order: 34
---

## Decision

A line of a game can hold the URL of a picture. Another player can write that line, so `mu` treats the URL and the file behind it as the work of a stranger.

The server finds the URLs, fetches the pictures and keeps them. A client draws them. The setting `images.mode` is `off` by default, because a fetch tells the host the network address of the server. The player has to agree to that one time.

### Which URLs count

The server looks at the text of each game line while it sends the event to a client. The event then names the URLs, and the journal does not change. So a reload of the configuration also counts for the lines that a client reads again.

A URL counts if it has the scheme `https`, a host, port 443, no user name, no password and at most 2048 bytes. Its path must end in `.png`, `.jpg`, `.jpeg`, `.gif` or `.webp`. The server looks at the first 8 KiB of a line and takes the first 4 URLs.

### When the server fetches

The server fetches only for the call `GetImage`. The call names an event and a URL, and the server goes on only if that event names that URL. So a client cannot use the server to fetch something else.

A client calls only for a line that is on its screen. A busy channel costs nothing while nobody looks at it, and the load of a long journal starts no fetch.

### Which address the server refuses

The server connects only to a public address. It refuses a private, loopback, link-local, shared, multicast, documentation or reserved network, and an IPv6 address that holds such an IPv4 address. For IPv6, only the block `2000::/3` and the prefix of NAT64 can be public. It checks three times:

1. It checks the URL before the request.
2. It checks each address that the DNS gives, and then connects to exactly that address. So a second DNS answer cannot change the target.
3. It checks the target of each redirect, and it follows at most 3 redirects.

The request uses no proxy, because a proxy does its own DNS. It carries the user agent `mu`, no cookie and no referrer.

The check cannot see that a public address belongs to a machine in the network of the player. That machine gets a request only if it answers `https` on port 443 with a certificate that the system trusts.

### What the server makes of the file

The bytes decide the type of the file. The header of the host and the extension have no effect. The server takes the first frame of a PNG, JPEG, GIF or WebP file, makes it fit into 960 by 960 pixels, and writes it again as a PNG file. So no client and no terminal gets a byte of the file of the host, and the metadata of a photo is gone.

### The limits

| Limit | Value |
|---|---|
| The body of a file | 8 MiB, counted while it comes |
| One fetch with its redirects and the decode | 20 seconds, of which at most 5 seconds for each connect |
| Fetches at the same time | 4, and a call waits at most 5 seconds for a place |
| Fetches of one world | 30 at once, and then one each 2 seconds |
| Decodes at the same time | 1 |
| The picture after the decode | 128 MiB. The size comes from the header of the file, before the decode |
| The cache in memory | 32 MiB |
| The cache on the disk | 512 MiB of pictures and 10000 URLs |
| The age of a kept picture | 30 days |
| A failure of a host | Kept for 10 minutes, in memory only |
| The calls of one client at the same time | 4 |
| The pictures in the terminal | 64 |
| The size on the screen | 40 columns and 20 rows |

The memory holds a fixed part of the pictures, and the disk holds the rest. The file is a cache, so the player can delete it. The server replaces a damaged file with a new one.

### What the terminal client does

After each frame, the client asks for the pictures of the image lines on the screen. Until the picture comes, the line shows its URL. After a failure, the line shows the reason and the URL. A copy of an image line always gives the URL.

The client sends a picture to the terminal before the frame that shows it, and asks the terminal to answer an error. The query of the device attributes follows each picture. Each terminal answers it in order, so the client knows when no error can come any more. If the terminal refuses a picture, the line shows the error, and the client does not send the same picture again.

If one more picture comes while the terminal holds 64, the client deletes the one that was on the screen the longest time ago. At its end, it deletes each picture that it sent.

## What enforces the rules

| Rule | What enforces it |
|---|---|
| An event names only good URLs | The tests in `crates/mu-server/src/images/tests.rs` and its submodules |
| The server fetches only for a call, and only a URL that its event names | The tests `a_line_alone_causes_no_fetch` and `an_unknown_url_is_not_found` |
| The server refuses each network that is not public | The test `each_refused_network`, which names each network, and tests with a local TLS server for the DNS and the redirects |
| No setting turns the address check off | `Rules::public()` is the only way to make the rules outside the tests of the module. A test of the binary asks for a local host and gets a refusal |
| No client gets a byte of the file of the host | The test `metadata_does_not_reach_the_client` |
| The limits of size, time and number | Tests with a local server and a clock that the test moves |
| A shared plugin cannot turn the pictures on | The check of the configuration, with a test |
| No URL and no host goes to the telemetry or the log | A test of the binary reads everything that the server sends and logs after two refused fetches. The test `a_refused_certificate_names_no_host` covers the check of the certificate |
| The screen rules do not depend on a terminal | The test of the crate graph in `crates/mu-cli/tests/workspace_boundary.rs` |
| The terminal gets a picture before its frame, and holds at most 64 | The tests in `crates/mu-tui/tests/pictures.rs`, which run the functions of the real loop |

No test contacts a host on the internet. So no test covers the path from a public host to a real terminal.

## Alternatives

| Alternative | Why not |
|---|---|
| Each client fetches the pictures | Each client then needs the address check and the decoders. The host also sees one request for each client, from the network of each device |
| The server fetches when the line arrives | It hides when the player looks. But each person who can write a line could then make the server call a host at any time, also with no client |
| The server asks the host of each link for the type | A request for any link can act, for example on a login link that works one time |
| The server passes the file on | The kitty protocol takes only PNG, so most files need a decode anyway. A decoder of the terminal would read the bytes of a stranger |
| A cache in memory alone | Each restart loses each picture, and the host can be gone by then |
| A cache library with its own disk format | Our migration library cannot move that format, and the libraries that we looked at have no limit by age or by use |

Pueblo, MXP and GMCP have their own ways to name a picture. They are not part of this decision. Each one can give its URLs to the same field of the event.
