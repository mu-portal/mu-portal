---
title: Where the server runs
description: Linux or macOS, in a container or not, always on.
sidebar:
  order: 6
---

## Decision

The server runs on Linux and on macOS, in a container or as a plain process. It can run on a laptop, on a home machine or on a cloud container service. The cloud service must keep one instance running at all times.

The server reads and writes secrets through one interface. The stores behind it are environment variables, the macOS Keychain and 1Password with a service account. The server never asks a person for a secret, because a person can be far from the machine of the server.

A client on another machine reaches the server over iroh, so the host needs no open port and no VPN. The decision [iroh](/decisions/iroh/) gives the reason. To pair a device, the owner needs a shell on the host. A container needs a volume for the data directory, because the keys of the server and the paired devices are in a file beside the journal.

## Reason

A game connection is a long-lived TCP connection. A platform that stops an idle process drops that connection, so a function platform does not fit the server. Linux and macOS are both first-class because the owner uses both.

## Source

The first exploration. The OpenSpec change `project-foundation` recorded it.
