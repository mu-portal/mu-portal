---
title: Internal streams
description: The prefix __ marks a stream that only mu writes, and an internal stream shows only in an output that names it.
sidebar:
  order: 29
---

## Decision

An internal stream is a stream that only mu writes, for its own work. Four rules hold for each internal stream.

1. Its name starts with `__`, the character `_` two times. An example is `__player_names`, for the list of players that mu asks a game for.
2. A line rule cannot send a line to it. A name with the prefix there is an error.
3. It is quiet. If no output shows it, the client gives no notice.
4. A pattern with a wildcard does not match it. An output shows it only by its full name, as in the line `output as names right of main` with the table `[outputs.names]` `show = ["__player_names"]`.

The lines of an internal stream stay in the journal, as all other lines do.

The streams `sent` and `notices` are older than this decision. Only the client writes them. They keep their names, because a layout can show each one in an output of the same name, such as `output as notices`.

The one internal stream today is `__player_names`. The [metadata](/decisions/journal-storage/) of a line says that the line answers the command of mu for the list of players, and mu then puts the line there. No line rule runs on it.

## Reason

mu can ask a game for data that the player did not ask for, such as the list of players for the completion of names. The reply must not show in `main`. It must also not go away, because a wrong pattern can take a line that belongs to the player. A stream of its own solves both: the line stays in the journal, and an output can show it.

A stream name of a rule holds only letters, digits, `-` and `_`, and it starts with a letter. So no rule of a player has a name with the prefix today. A new internal stream can never take the name of a stream in use.

An output with `show = ["*"]` asks for the text of the game. The work of mu is not part of that text, so a wildcard leaves it out.

## Consequences

- A new internal stream needs no list of reserved names. The prefix is enough.
- A layout must accept the prefix in a name of `show`, `omit` and `quiet`. A rule must still refuse it.
- If a pattern of mu is wrong, the player can open an output for the internal stream and read the lines there.
