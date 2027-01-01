---
title: Telemetry
description: The engine speaks tracing, and mu server exports its spans and metrics over OTLP on threads of its own.
sidebar:
  order: 21
---

## Decision

The engine makes its spans and metric events with `tracing` alone. `mu-core` and `mu-server` take no OpenTelemetry crate. `mu server` adds the layers of `tracing-opentelemetry`, which turn the spans and the events into OpenTelemetry data.

A filter on the two OpenTelemetry layers passes only the targets `mu_core`, `mu_server`, `mu_cli`, `mu_client`, `mu_identity`, `mu_remote` and `mu::metrics`. Thus the events of the libraries, for example `h2`, `hyper` and `reqwest`, never become span events or metrics. The metric events use the target `mu::metrics`.

### Transports and TLS

The server exports over OTLP with the protocol `http/protobuf` or `grpc`. The HTTP exporter uses a blocking `reqwest` client that the server builds itself. The gRPC exporter uses `tonic`.

Both transports use rustls with the crypto provider `aws-lc-rs`. The server installs `aws-lc-rs` as the default provider of the process before it builds a client. Each transport trusts the roots of the system and the authorities of the certificate file. The scheme of the endpoint decides TLS.

### Threads

The batch processor of the spans and the reader of the metrics each run on a thread of their own, with a bounded queue. A full queue drops new data. The gRPC exporter needs a tokio runtime, so it gets its own current-thread runtime on the thread `mu-telemetry`. No telemetry task runs on a worker of the engine.

At the stop, each provider shuts down on a helper thread of its own, so a slow trace export does not delay the last metrics. The server waits at most five seconds for both. A failed or late stop writes a line to stderr. Then the server stops the `mu-telemetry` runtime and exits.

### Names

| Name | Kind | Attributes |
|---|---|---|
| `mu.v1.<service>/<method>` | span | `rpc.system`, `rpc.service`, `rpc.method`, `mu.listener`, `mu.scope`, `mu.device`, `mu.world.name`, `mu.world.id`, `rpc.connect_rpc.error_code`, `mu.search.examined`, `mu.search.matches`, `mu.search.indexed` |
| `command` | span | `mu.world.name`, `mu.world.id`, `mu.command`, `mu.origin`, `mu.depth` |
| `world.connection` | span | `mu.world.name`, `mu.world.id`, `mu.connection.end` |
| `journal.migration` | span | `mu.journal.format.from`, `mu.journal.format.to` |
| `config.migration` | span | `mu.config.migration.files`, `mu.config.migration.restore` |
| `mu.pairing` | span | `mu.pairing.outcome` |
| `mu.device.handshake` | span | `mu.handshake.outcome` |
| `mu.pairings` | sum | `mu.pairing.outcome` |
| `mu.device.handshakes` | sum | `mu.handshake.outcome` |
| `mu.devices.connected` | gauge | none |
| `mu.presence.attached` | gauge | none |
| `mu.presence.reports` | sum | none |
| `image.fetch` | span | `mu.world.name`, `mu.world.id`, `mu.image.result` |
| `mu.image.fetches` | sum | `mu.world.name`, `mu.world.id`, `mu.image.result` |
| `mu.journal.events` | sum | `mu.world.name`, `mu.world.id`, `mu.event.kind` |
| `mu.journal.failures` | sum | `mu.world.name`, `mu.world.id` |
| `mu.journal.halts` | sum | `mu.world.name`, `mu.world.id` |
| `mu.subscriber.lag` | histogram | none |
| `mu.subscriber.lagged` | sum | none |
| `mu.commands.dropped` | sum | `mu.world.name`, `mu.world.id`, `mu.drop.reason` |
| `mu.prompts.dropped` | sum | `mu.world.name`, `mu.world.id` |
| `mu.script.errors` | sum | `mu.world.name`, `mu.world.id`, `mu.script.error.kind` |
| `mu.keepalive.sent` | sum | `mu.world.name`, `mu.world.id` |
| `mu.anti_idle.sent` | sum | `mu.world.name`, `mu.world.id` |
| `mu.world.state` | gauge | `mu.world.name`, `mu.world.id`, `mu.world.state.name` |
| `mu.v1.<service>/<method>` of a client | span of the kind client | `rpc.system`, `rpc.service`, `rpc.method`, `mu.world.name`, `mu.world.id`, `rpc.connect_rpc.error_code` |
| `transport.open` | span | `mu.transport` |
| `mu.client.stream.losses` | sum | `mu.stream.end` |
| `mu.client.calls.no_answer` | sum | `rpc.method` |
| `mu.client.changes` | sum | `mu.change` |
| `mu.client.listener.duration` | histogram | none |
| `mu.client.drafts` | sum | `mu.draft.outcome` |

A world has two fields. `mu.world.name` holds its name, which a rename changes. `mu.world.id` holds its [id](/decisions/ids-and-names/), a text of 26 characters that a rename keeps. Each span and each metric of the server that names a listed world carries both fields. The span of a client call for a world that exists carries both fields too, because a client holds the id and the name of each listed world. The span of a client call that names a world by its name alone, such as an add, carries only `mu.world.name`. No span and no metric holds the field `mu.world`.

`mu.script.error.kind` is the kind of a script error. A line rule gives `bad-name`, `too-many-streams`, `slow-match`, `slow-rule`, `engine-error` or `panicked`. A hidden list of players with no last line gives `list-cut`. A command that the engine dropped gives `depth`, `rate` or `line-break`. A Lua script gives `lua-error`, `lua-limit`, `lua-slow`, `lua-load` or `lua-log`.

For each move of a journal file to a new format, the server makes one `journal.migration` span. The two attributes are the format numbers. The span holds no path and no text of an event, and a move that fails sets the status `ERROR`.

For each migration or restore of the configuration files that writes, the server makes one `config.migration` span. `mu.config.migration.files` is the count of the files of the run, and `mu.config.migration.restore` is true for a restore. The span holds no path and no step name, and a run that fails sets the status `ERROR`. A run of `mu migrate` with no server exports no span, because only `mu server` exports telemetry.

For each pairing that `mu pair` opens, the server makes one `mu.pairing` span and adds 1 to `mu.pairings`. `mu.pairing.outcome` is `paired`, `refused` if the owner said no, or `expired` if a time limit ran out. It is `stopped` if `mu pair`, the device or the server ended first, or if the server could not store the device.

For each handshake of a device, the server makes one `mu.device.handshake` span. `mu.handshake.outcome` is `accepted`, `refused` or `timeout`, and the server adds 1 to `mu.device.handshakes`. If the connection broke before a decision, the span has the outcome `failed`, and the sum does not change. `mu.devices.connected` is the number of the paired devices with an open connection.

`mu.presence.attached` is the number of the attached clients, and `mu.presence.reports` counts the reports that the server took. A client keeps the call `ReportPresence` open as long as it runs. So the span of this call ends after the first report, and a later report makes no span. An error of the first report marks the span.

For each fetch of a picture from a host, the server makes one `image.fetch` span and adds 1 to `mu.image.fetches`. `mu.image.result` is `ok`, `blocked` for an address that is not public, `redirects`, `status`, `too-large`, `too-slow`, `not-a-picture`, `too-many-pixels` or `failed`. Each result but `ok` sets the status `ERROR`. A picture that the server keeps makes no span, and neither does a fetch that a limit of the server stops before it starts. The span and the metric hold no URL and no host, because another player can write them.

`mu-client` makes the two spans of a client, `mu.client.stream.losses` and `mu.client.calls.no_answer`. The span of a call of a client has the name and the attributes of the span of the server for the same call. It has no `mu.listener`, no `mu.scope` and no `mu.device`, because only the server knows them. A call with no answer in time sets `rpc.connect_rpc.error_code` to `deadline_exceeded`. The span of a call that gives a stream ends at the first message, because the server sends a refusal as that message. `mu.transport` is the name of the transport, `unix` or `iroh`. `mu.stream.end` is `ended` for an event stream that the server ended with no error, and else `failed`.

`mu-model` makes the last three names. Two of them are for the changes that a client gets from its core. `mu.change` is `lines` for new lines, and `parts` for a change of another part of the screen. `mu.client.listener.duration` is the time in milliseconds that the client took for one change. These names are on the path of each line, so they are metrics and no span. `mu.client.drafts` counts each read and each write of the [file of the drafts](/contributing/stored-data/#the-file-of-the-drafts). `mu.draft.outcome` is `ok` or `error`. A client can write the file each second, so this is a metric too. No field holds a text, a name or an id.

Only the server starts the export today, so no process of a client exports the names of `mu-client` and `mu-model` yet.

The span of an API call whose request holds the id of a world has that id in `mu.world.id`, in upper case. It has `mu.world.name` only if the server lists a world for the id, so the span of a call for an unknown id holds the id and no name. The span of a remove, of a rename and of a password call holds the id of the world that the store worked on. The span of a call that names a world by its name, such as an add, has `mu.world.name`, and it has `mu.world.id` only if the server lists that world. The span of `ReportPresence` holds neither field. The span of a request that breaks a rule of the schema holds neither field too. The span of a command is a child of the span of its caller. A request to a world carries the span of its caller across the queue of the world. If the handler of an API call or the check of its scope returns an error, the span has the status `ERROR`, and `rpc.connect_rpc.error_code` has the name of the Connect error code. A call that fails outside them, such as at the deadline of its client, has no error on its span. The message of the error stays out.

`<service>` is the service of the call, such as `PlayService`. `mu.listener` is the listener that the call came through, which is `unix` for the Unix socket and `iroh` for a device on another machine. `mu.device` is the name of the paired device, and a call on the Unix socket has no such field. `mu.scope` is the scope of the caller: `read`, `play` or `owner`. The decision [API access](/decisions/api-access/) states the services and the scopes.

If the scope of a caller is too low for a call, the server refuses the call before it reads the body. The call still leaves its span, with the error code `permission_denied` and with no `mu.world.name` and no `mu.world.id`, because the world is in the body. The server also writes one warning to its log. The warning names the service, the method, the listener, the scope and the paired device, and it holds no value of the request.

A device can repeat a refused call without end, so these warnings have a limit. A window of one minute starts at the first refusal, and the server writes at most 10 warnings in it. The first warning after the window tells how many refusals wrote no line. The refused connections of devices have the same limit with a count of their own. The limit changes no span and no metric.

Only the span of the call `SearchLines` has the three `mu.search` fields. `mu.search.examined` is the count of the lines that the call examined. For the IC lines, it leaves out the events that the call read around those lines, so a slow call can have a small count. `mu.search.matches` is the count of the lines of its reply. `mu.search.indexed` is true when the index of the journal file gave the lines to examine. The query stays out.

### No text in a field

A field of a span or a metric event holds only ids, names, numbers and states. It never holds the text of a line, a template or a password. `mu.command` is the name of the variant of the command, not its text.

For the devices, the telemetry and the log hold the name of a device. The log can also hold its id, but only in the path of its settings file. The log can hold the name and the id of a surface only in a line about its settings file. They never hold a private key, an iroh key, the link of a pairing, its token, its code or the network address of a device. The server drops each line of iroh and of its network crates from stderr, because such a line can hold a key or an address. So a warning of `mu` about iroh gives no text of iroh.

For the [presence](/decisions/presence/), the telemetry and the log never hold a read position, a current world, a time of the last use, the name of the host or the name of a surface. These values show when and where a person plays. For a paired device, `mu.device` of the span is the only trace.

### New code

A change can add an entry point, an exit point or a seam. Its design then names its spans and its metrics, or it says why it needs none. An entry point is a place where a request, a command or game text enters the server or a client. An exit point is a place where data leaves it, such as a send to a game or a write to a file.

A hot path gets metrics and no span. A hot path is work that runs many times a second, such as the work for each line of a game. The rules of this page for the fields of a span and of a metric event apply to new code too.

## Reason

One seam keeps the engine free of the OpenTelemetry crates. The tests of the engine run the real layers with the in-memory exporters of the SDK.

The target filter keeps the noise of the libraries out of the export. It also stops a loop of the SDK logs back into the export.

The [TLS decision](/decisions/tls/) gives the reason for the provider. The roots of the system cover an authority that the owner already installed. The certificate file covers a private authority.

The export stays off the runtime of the engine, so a slow collector does not slow a world. The bounded stop keeps a dead collector from holding the exit.

No text in a field keeps the password and the content of the game out of the collector. A test reads each byte that the collector gets. Another test pairs two devices, and searches the export and the log for each key, link, token, code and address.

## Source

The OpenSpec change `telemetry` recorded it. The `telemetry` capability holds the requirements. The guide [The server file and telemetry](/guides/telemetry/) describes the configuration.
