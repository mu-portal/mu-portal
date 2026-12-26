---
title: Install
description: Install mu with Homebrew, with mise, from a file of a release or from the source, and update or remove it.
sidebar:
  order: 1
---

This page puts `mu` on your machine. `mu` is one program that holds the server and the client. A release has a program for macOS on Apple silicon, and for Linux on x86-64 and on arm64. For another system, [build `mu` from the source](#build-from-the-source).

:::note
The project publishes test versions only. The commands for Homebrew work from the first final version on, and so does the command for mise that names no version. Until then, [build `mu` from the source](#build-from-the-source). The project removes a test version after its test, so the release page can be empty.
:::

Choose one of these ways, and use only that one. With two of them, you have two programs with the name `mu`, and the order of your `PATH` decides which one runs. The command `which -a mu` lists all of them.

## Homebrew

You need [Homebrew](https://brew.sh). It works on macOS and on Linux. The last command shows that `mu` runs:

```bash
brew install --cask mu-portal/tap/mu-portal
mu version
```

The first command gets `mu` from the tap of the project. A tap is a list of programs outside the main list of Homebrew.

To update `mu`:

```bash
brew update
brew upgrade --cask mu-portal
mu server restart
```

The last command makes a running server use the new version. If no server runs, skip it. If a world is connected, the command changes nothing and names the world. The guide [The server process](/guides/server/#stop-and-restart-live-worlds) tells what to do then.

To remove `mu`, stop the server first:

```bash
mu server stop
brew uninstall --cask mu-portal
brew untap mu-portal/tap
```

### If you have the mail tool mu

Homebrew also has a mail tool with the name `mu`. If you have it, Homebrew installs `mu` of this project and does not link it, so the command `mu` still starts the mail tool. Homebrew says so at the end of the install. To use `mu` of this project, run this command:

```bash
brew unlink mu && brew link --cask mu-portal
```

The mail tool stays installed, but its commands are no longer on your `PATH`. To go back, run `brew unlink --cask mu-portal && brew link mu`.

## mise

[mise](https://mise.jdx.dev) installs tools for developers. To install `mu` for all your directories:

```bash
mise use -g github:mu-portal/mu-portal
mu version
```

If the shell does not find `mu`, [activate mise](https://mise.jdx.dev/getting-started.html) in your shell.

To update `mu`, stop the server first and start it again after the update. A server that you started with `mise` keeps the path of the old version, so `mu server restart` starts that version again:

```bash
mu server stop
mise upgrade github:mu-portal/mu-portal
mu server start
```

If a world is connected, `mu server stop` changes nothing and names the world. Add `--force` to end its session.

To remove `mu`:

```bash
mu server stop
mise unuse -g github:mu-portal/mu-portal
mise uninstall --all github:mu-portal/mu-portal
```

## Take a test version

A test version tests the release itself. It can be older than these pages. If a command of a page fails with a test version, build `mu` from the source.

mise hides the test versions, so name the one that you want. The [release page](https://github.com/mu-portal/mu-portal/releases) lists them. If it lists none, build `mu` from the source. Write the version in the place of `<version>`, with no `v` in front:

```bash
mise use -g github:mu-portal/mu-portal@<version>
```

`mise upgrade` does not change a version that you named. To get another one, stop the server, run the command with the new version, and start the server again. Homebrew gets no test version.

## Take a file of a release

The [release page](https://github.com/mu-portal/mu-portal/releases) has an installer package for macOS and an archive for each system. The guide [Check a download](/guides/check-a-download/) tells which file is for your system, and how to install and remove `mu` with it. It also tells how to check that the file comes from the project.

## Build from the source

You need `git`, a C compiler and [`mise`](https://mise.jdx.dev). On macOS, the Command Line Tools of Xcode hold `git` and the compiler. `mise` installs Rust and each other tool of the project. Run these commands:

```bash
git clone https://github.com/mu-portal/mu-portal.git
cd mu-portal
mise trust
mise install
mise run build
```

`mise trust` lets `mise` read the file `mise.toml` of the project, which names the tools and the tasks. The last command builds `mu` and puts it at `target/local/mu`.

On macOS, if your Keychain has a signing identity, the build also signs the program. A signed build can read all Keychain items of mu, so read the code before you build it. The page [Build and test](/contributing/build/#build-a-mu-to-use) tells more about the build.

### Put the built mu on your PATH

The next pages write `mu`. To run the built program by that name, link it into a directory of your `PATH`. Run these commands in the root of the repository:

```bash
mkdir -p ~/.local/bin
ln -sf "$PWD/target/local/mu" ~/.local/bin/mu
mu version
```

`mu version` prints the version and the build. If the shell does not find `mu`, add `~/.local/bin` to your `PATH`. The link names the built file, so a later `mise run build` also changes the `mu` that you run. If a `mu` is already at `~/.local/bin/mu`, the link replaces it.

The next page is [First run](/start/first-run/).
