# Proposal

## Why

A game often sends a URL. The terminal client captures the mouse, and it wraps a long URL over rows, so the terminal cannot find the URL alone. A player must select and copy it. The decision page for the terminal client names hyperlinks as a required feature.

Issue #646 tracks this change, in Phase 2. The change closes no other issue.

## What Changes

- The client marks each `http` and `https` URL in the lines of an output pane as a link of the terminal, with the escape sequence OSC 8. Each row that holds a part of the URL has the link of the whole URL.
- A link has a style of its own, from the new theme part `link`.
- A picture that the client draws carries the link of its URL.
- The guide of the client says how to open a link, and its theme table gets the part `link`.

## Choices that the owner notices

- Only the terminal opens a link, for example with Cmd and a click in Ghostty and Rex. A plain click on a link does what it does today. The client starts no program and opens no URL.
- Only `http` and `https` make a link. Another scheme, an e-mail address and a name such as `example.com` with no scheme stay plain text.
- A URL is plain text if its encoded form is longer than 1,900 bytes. Ghostty reads at most 2,048 bytes of one sequence.
- The client looks for URLs in the first 8 KiB of a line, as the server does for pictures.
- A URL that holds a control character stays plain text.
- Each line of an output pane can hold a link: a line of a game, a line that the player sent, a line of the system and the unfinished line. A modal, a tab and the statusline hold none.
- The built-in style of a link is an underline and the color `#56b6c2`. A color or an attribute that the game set stays. A picture gets no style.
- No setting turns the links off. A layer can take the style away.
- No key opens a link.

Not tested: Cmd and a click in a real terminal with this build. The tests read the bytes that the client writes.

## Differences from the convention of the field

BeipMU opens a link with a plain click. Here the terminal opens it, so the client starts no program with a text from a game.

## Not in this change

- A key that opens or copies the last URL of a pane. Issue #947 holds it.
- A link from a Pueblo or MXP tag, and the OSC 8 sequence of a game. The client drops such a sequence, as today.
- One finder for the client and the server. The server keeps its own code, with the same library and the same limits. Issue #948 holds the merge of both.
- The Mac app.

## Documentation

The change adds no command, no verb and no word of the dictionary. The guide `docs/src/content/docs/guides/client.md` gets the links and the theme part. The change gets one change note of the kind Added.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `output-pane`: new requirements for the links of a line and of a picture.
- `terminal-client`: the rule that no text sends a sequence to the terminal now names the links that the client writes.
- `client-theme`: the new part `link`, and the rule for the styles of a game.

## Impact

`mu-model` gets a finder of URLs, with the libraries `linkify` and `url`, which the workspace has. `mu-config` gets the theme part. `mu-tui` gets the draw of a link and a backend that writes the sequence. The API, `crates/mu-model/src/edge.rs`, the server and the stored data do not change.
