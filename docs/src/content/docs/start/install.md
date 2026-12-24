---
title: Install
description: Build mu from the source and put it on your PATH, or take a test version.
sidebar:
  order: 1
---

This page puts `mu` on your machine. `mu` is one program that holds the server and the client. The project builds and tests it on macOS and on Linux.

The project publishes test versions only. For daily use, build `mu` from the source.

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

## Put mu on your PATH

The next pages write `mu`. To run the built program by that name, link it into a directory of your `PATH`. Run these commands in the root of the repository:

```bash
mkdir -p ~/.local/bin
ln -sf "$PWD/target/local/mu" ~/.local/bin/mu
mu version
```

`mu version` prints the version and the build. If the shell does not find `mu`, add `~/.local/bin` to your `PATH`. The link names the built file, so a later `mise run build` also changes the `mu` that you run. If a `mu` is already at `~/.local/bin/mu`, the link replaces it.

## Take a test version

A test version has files for macOS on Apple silicon, and for Linux on x86-64 and on arm64. The files are on the [release page](https://github.com/mu-portal/mu-portal/releases) of the project. The guide [Check a download](/guides/check-a-download/) tells which file is for your system and how to install `mu` from it. It also tells how to check that the file comes from the project.

A test version can be older than these pages. If a command of a page fails with a test version, build `mu` from the source.

The next page is [First run](/start/first-run/).
