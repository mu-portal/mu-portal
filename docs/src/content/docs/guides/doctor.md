---
title: Check and migrate
description: Find what is wrong with an installation with mu doctor, and move old files to the format of a new build with mu migrate.
sidebar:
  order: 10
---

This guide shows two verbs. `mu doctor` finds what is wrong with your installation of mu. `mu migrate` moves the journal file and the configuration files to the format of the build that you run. Neither verb starts a server.

## Which files the verbs look at

If a server answers on the socket, both verbs look at the files of that server. These are its configuration directory and its journal file. They ignore the variables that name the paths, such as `MU_CONFIG`. If you give a flag on the command line that names another path than the server uses, the verb stops with the exit status 2 and names both paths.

If no server answers, the verbs choose the paths as `mu server` does: from `--config`, `--journal-file` and `--journal-kind`, then from their variables, then the default paths.

## mu doctor

`mu doctor` runs five checks in this order, and prints one line for each finding. A line starts with the name of the check, then `ok`, `note` or `problem`, then the text:

```text
journal: ok: /home/aria/.local/share/mu/journal.db: format 5
pictures: ok: /home/aria/.cache/mu/images.db: current
configuration: problem: characters/alpha/aria.toml: port: must be from 1 to 65535; no command fixes it: edit the file
socket: ok: /run/user/1000/mu: private, mode 0700
server: note: no server runs on /run/user/1000/mu/mu.sock
```

Each `problem` line names the command that fixes it, or says that no command fixes it.

| Check | What it reports |
|---|---|
| `journal` | The format of the journal file. A current file, a missing file and a journal in memory are `ok`. A file of an older format is a `problem` that names `mu migrate --apply`. A file of a later format, or a file that is not a journal, is a `problem` that no command fixes. |
| `pictures` | The state of the file of the pictures. It is never a `problem`, because the server replaces a damaged file or a file of a later format. |
| `configuration` | One `problem` for each file that does not load, with the reason that the server gives. A bad file does not hide another. A file in an old form names its step and `mu migrate --apply`. |
| `socket` | The directory of the socket. A directory that another user owns, or that gives access to other users, is a `problem`. |
| `server` | Whether the server runs the same build as `mu`. Another build is a `problem` that names `mu server restart`. Something that listens on the socket and does not answer is a `problem` too. |

`mu doctor` writes no file, makes no directory and changes no mode. If no line is a `problem`, the exit status is 0. If a line is a `problem`, it is 1. A usage error gives the status 2.

### The fix mode

`mu doctor --fix` runs each fix that it can, then runs the checks again and prints the lines of the second run. It runs two fixes:

1. The pending migrations, as `mu migrate --apply` runs them.
2. The mode 0700 on a socket directory that you own and that gives access to other users.

A fix that fails prints its error, and the next fix still runs. The exit status comes from the second run. If a problem stays, the status is 1.

## mu migrate

With no flag, `mu migrate` only lists what waits: one line for each journal file and each configuration file in an old form. It then prints a line that says that it wrote nothing. If nothing waits, it prints `nothing to migrate`.

```text
/home/aria/.local/share/mu/journal.db: journal format 4 to format 5
nothing written: run mu migrate --apply to write
```

`mu migrate --apply` runs each migration. If each migration ran, the exit status is 0. If one failed, it is 1.

### The journal

The migration of the journal file takes the lock of the file, as the server does at the open of the file. If another process holds the lock, the verb names the file and the lock, changes nothing and exits with the status 1. A server that runs holds a current journal, so the verb has nothing to do for it.

The migration checks the old file first, and keeps a copy of it as `<file>.format-<n>`, where `<n>` is the old format.

A move from the format 3 or an older one removes each prompt of a game with no visible text. A prompt of only a color code is an example. If the move removes one, the line of the migration names the count:

```text
/home/aria/.local/share/mu/journal.db: journal format 3 to format 5, removed 3 prompts with no visible text, copy /home/aria/.local/share/mu/journal.db.format-3
```

The other events stay, but they get new numbers, and the journal gets a new journal id. So each client reads the journal again from its start. The copy still holds the removed prompts.

### The configuration files

If a server runs, the server writes its own configuration directory and then reads it again. If no server runs, the verb writes the files itself.

The step `command-names` writes the new name of each entry of the client into the key bindings of each client layer. The page [Command names](/decisions/command-names/) lists the old names with their new names.

The step `output-worlds` writes `worlds = ["*"]` in place of `all_worlds = true` in each table of an output of a layout file, and removes `all_worlds = false`. The guide [Layouts](/guides/layouts/#an-output-of-a-set-of-worlds) describes the field `worlds`.

The step `key-arguments` writes three new values into the key bindings of each client layer. It writes `world-switch <n>` for `world-switch-<n>`, with a number from 1 to 9, `pane-tab-next` for `tab-next`, and `pane-tab-send` for `tab-send`. It changes no key and no other value. The guide [The client configuration](/guides/client/#a-binding-with-an-argument) describes a binding with an argument.

Before a step changes a file, the run keeps the text before the step as `<file>.before-<step>`, beside the file, such as `clients/layouts/mine.toml.before-output-worlds`. mu never deletes these copies. The server and `mu config reload` do not read them.

If a step gives a file that does not load, or you edit a file during the run, the run fails. It then puts back each file that it changed and removes each copy that it made, so the directory is as before the run.

### Put the files back

`mu migrate --restore` lists the files that it can put back from their copies. `mu migrate --restore --apply` puts them back. If nothing has a copy, it prints `nothing to restore`.

The restore puts back only a file that still holds what the migration wrote. If you edited the file after the migration, the restore names it and leaves it as it is, and the exit status is 1. You can still copy the old text from its `<file>.before-<step>` copy by hand.
