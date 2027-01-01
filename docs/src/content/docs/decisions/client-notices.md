---
title: The notices of the client
description: Three levels of notice, a glyph leader for each kind of line, the statusline for info and an alert bar over the pane of the world for a warning or an error.
sidebar:
  order: 26
---

## Decision

A notice is a line from the client about the client itself. Four rules decide how the client shows it.

1. Each notice has one of three levels: info, warning or error. An info notice states a fact. A warning states a thing that did not happen, such as an unknown command. An error states a thing that failed and needs the player, such as a failed list of the worlds. A system line is a line about a world, such as a connect, and is not a notice.
2. Each kind of line starts with a leader glyph and takes a style of the theme. The built-in leaders are 💬 for info, 🔶 for a warning, ⛔ for an error and 🔌 for a system line. No line starts with an ASCII mark such as `-- `. The table `[theme]` sets each leader and each style, and it can set an empty leader.
3. Each notice goes to the block `notices` of its world, or to `main` with no such block. The notice of a [notification](/guides/client/#notifications) goes only to an output that names the stream `notices`, because `main` already shows the line of the game. The level picks one more place. An info notice that is not a reply shows in the segment `notice` of the statusline for 5 seconds. A warning shows in the alert bar for 10 seconds. An error shows in the alert bar until the player presses Esc, or until a newer warning or error of its world replaces it.
4. The alert bar is one row drawn over the top row of the lines of the pane of the world, which is `main` in a layout with `main`. The guide [The layout of the client](/guides/layouts/#a-second-screen) names that pane for a layout with no `main`. The alert bar takes the style of its level with reverse added. It moves no pane. The client keeps one warning or error for each world, and one for no world. A newer one replaces only the one of its own world. The alert bar shows the newer of the one of the current world and the one of no world. Nothing on it blinks or moves.

The guide [The client configuration](/guides/client/#notices) gives the times, the key and the fields of the theme.

## Reason

Before this decision, each line of the client started with `-- `, and each line looked the same. A refused send, a bad command, the text of the help and a connect all had the same mark and the same color. A player did not see that a send failed, because the line went to a block that the player did not look at.

A level gives the client a way to choose where a line shows. A fact can go away by itself. A thing that failed must stay until the player sees it. So the place follows the level, and each call site states only the level.

Helix, lazygit and Zellij show a short message in the statusline. That place suits a fact, so the client uses it for info. A warning or an error needs a place near the eyes of the player, which is the text of the game. VS Code and many web interfaces show a toast for that. The client has no floating windows yet, so the alert bar is a row drawn over the pane of the world, and the layout does not change. A row that moves the panes also moves the text under the eyes of the player.

A glyph and a color show the kind of a line at a glance, as starship and the statusline of Claude Code do. The leaders are Unicode emoji and not Nerd Font glyphs, because a Nerd Font is not on every machine. The probe of the client measures the width of an emoji on the terminal.

Only the cursor blinks, so the alert bar shows steadily and goes away once. A blink pulls the eye each second and hides nothing that a steady style does not show.

## Consequences

- The server sends no level. Each notice of the server, such as a bad layer, is a warning.
- One alert bar shows at a time. The block of the notices keeps each notice that a newer one replaced.
- A warning of one world never hides an error of another world.
- The alert bar hides the top line of the pane of the world while it shows. Esc removes the notice that shows. An older notice that it hid then shows, if its time did not end. With no notice left, the line shows again.
- The place of a notice is apart from its level and its times. A later change can show the notices in a toast and change no call site.
- The tests read the text, the color and the attributes of the cells of each state. The page [The style of the client](/contributing/tui-style/) holds the rules of the look.
