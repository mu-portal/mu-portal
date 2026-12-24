---
title: mu-portal
description: A client and server for MU* text games.
template: splash
hero:
  tagline: A client and server for MU* text games.
  image:
    alt: A lit doorway in a stone arch, drawn as pixel art
    file: ../../assets/brand/hero.png
  actions:
    - text: First run
      link: /start/first-run/
      icon: right-arrow
---

mu-portal is a client for MU* text games: MUSH, MUX, AresMUSH and Evennia games. It takes its keyboard-first style from TinyFugue, and it takes features from MUSHclient and BeipMU.

## Status

The project publishes test versions only. For daily use, you build `mu` from the source, and `CHANGELOG.md` in the repository lists what changed in each version. The repository builds one binary, `mu`. `mu server` holds the game connections and owns the [configuration directory](/guides/configuration/). A configured world connects to its game over plain TCP, or over TLS with `enabled = true` in its table `tls`.

`mu client` is a terminal client that attaches to the server. It gets its keys, its theme and its layout from the server. It shows notices in an alert bar. It opens the help and the list of commands in a modal. It completes a command while you type it. `mu world` lists, shows, adds and removes the configured worlds. `mu config` shows the client configuration and reloads the configuration directory, worlds included, and `mu layout` shows, chooses and changes the layouts.

The page [Install](/start/install/) tells how to build `mu`. The page [First run](/start/first-run/) starts the server with two fake worlds and attaches the client. The [client guide](/guides/client/) and the [layouts guide](/guides/layouts/) show how to change the client.

## Shape

- One program, `mu`, carries every function as a verb.
- One server holds every game connection for one person.
- Zero to many clients attach to that server at the same time, for example a laptop, a phone and a tablet.
- A client reaches the server only through the API.

## Where to read next

- [Decisions](/decisions/server-centered/) records each project-wide decision and its reason.
- [Architecture](/architecture/system-context/) shows the system as diagrams.
- [Contributing](/contributing/build/) explains how to build, test and change the project.
