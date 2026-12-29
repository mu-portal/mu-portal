---
title: The server file and telemetry
description: Send the traces and metrics of mu server to an OpenTelemetry collector with server.toml or the standard OTEL variables.
sidebar:
  order: 4
---

This guide shows how to send the traces and metrics of `mu server` to a collector. A collector is a service that receives OpenTelemetry data over OTLP, the OpenTelemetry protocol. Without a collector, the server sends nothing and writes no line about telemetry.

## The server file

The file `server.toml` holds the configuration of the server. It goes at the top level of the configuration directory, next to `global.toml`. The guide [The configuration files](/guides/configuration/) tells where that directory is. `server.toml` makes no world, and `mu world` ignores it.

The table `[telemetry]` holds the configuration of the telemetry:

```toml
# server.toml
[telemetry]
endpoint = "http://127.0.0.1:4318"
protocol = "http/protobuf"
certificate = "/etc/mu/collector-ca.pem"
```

| Field | Meaning |
|---|---|
| `endpoint` | The base URL of the collector, with the scheme `http` or `https` |
| `protocol` | `http/protobuf` or `grpc`. The default is `http/protobuf` |
| `certificate` | A PEM file of the authorities to trust beside the roots of the system. A relative path starts at the configuration directory |

Each field is optional. The server reads the file once, at the start, before it opens its socket. `mu config reload` does not apply a change to `server.toml`. It prints a line that says that the change applies at the restart of the server. An unknown table, an unknown field, or a value of the wrong type stops the start. So does an endpoint that is not a URL, or a scheme other than `http` and `https`. So does a base URL with a query, or any endpoint with a fragment, a user or a password. The error names `server.toml` and the field, and the exit status is 1.

With `http/protobuf`, the server sends the traces to `v1/traces` and the metrics to `v1/metrics` under the base URL. One trailing slash does not change the result. With `grpc`, the base URL is the address of the gRPC services, and the server adds no path. A gRPC endpoint that a signal uses can hold no path other than `/`, and no query. Such an endpoint stops the start.

## The variables

The server also reads these standard variables. A variable that is set wins over the field of `server.toml`. An empty variable counts as unset.

| Variable | Meaning |
|---|---|
| `OTEL_SDK_DISABLED` | `true`, in any case, turns the export off. Then the server reads no other telemetry variable and no value of `server.toml`. An unknown field still stops the start. A value other than `true`, `false` or empty changes nothing. If the server exports a signal, it writes a warning that names the variable |
| `OTEL_EXPORTER_OTLP_ENDPOINT` | The base URL of both signals, the same as `endpoint` |
| `OTEL_EXPORTER_OTLP_TRACES_ENDPOINT` | The full URL of the traces. The server adds no path |
| `OTEL_EXPORTER_OTLP_METRICS_ENDPOINT` | The full URL of the metrics. The server adds no path |
| `OTEL_EXPORTER_OTLP_PROTOCOL` | The protocol of both signals, the same as `protocol` |
| `OTEL_EXPORTER_OTLP_TRACES_PROTOCOL` | The protocol of the traces |
| `OTEL_EXPORTER_OTLP_METRICS_PROTOCOL` | The protocol of the metrics |
| `OTEL_EXPORTER_OTLP_CERTIFICATE` | The certificate file, the same as `certificate` |
| `OTEL_SERVICE_NAME` | The value of `service.name`. The default is `mu` |

For each signal, the server picks the endpoint in this order:

1. The variable of the signal, as it is.
2. `OTEL_EXPORTER_OTLP_ENDPOINT`, with the path of the signal.
3. The field `endpoint`, with the path of the signal.

If a signal has no endpoint, the server does not export it. The protocol follows the same order: the variable of the signal, then `OTEL_EXPORTER_OTLP_PROTOCOL`, then the field `protocol`.

Each endpoint variable follows the rules of the field. A bad value stops the start, and the error names the variable. A variable that is not UTF-8 also stops the start, except `OTEL_EXPORTER_OTLP_CERTIFICATE`, which is a path. The server reads the protocol and the certificate file only while the export is on.

## TLS

The scheme decides TLS. `https` uses TLS, and `http` does not. The server trusts the roots of the system and the authorities of the certificate file. A certificate file that cannot be read, that holds no PEM certificate, or that holds a certificate that does not parse stops the start.

If the server does not trust the certificate of the collector, it exports nothing and serves as usual. It writes two lines to stderr for each failed export: a warning from the exporter and an error from the processor of the signal.

## A slow collector

The export runs apart from the worlds, with a bounded queue. If the collector is slow or absent, the server drops data, and the worlds do not wait. The server writes two lines to stderr for each failed export, and one line at the first drop. Each export request has a limit of ten seconds. At the stop, the server waits at most five seconds for the export of both signals. If the export does not finish in that time, the server writes a line to stderr and exits.

## The connections of a world

The decision page [Telemetry](/decisions/telemetry/) lists each span and metric. Each span and each metric of the server that names a world carries two fields. `mu.world.name` holds the name of the world, such as `alpha/aria`. `mu.world.id` holds the id of the world, a text of 26 characters. `mu world rename` changes the name and keeps the id, so a query that groups by `mu.world.id` follows one world across a rename. The span of a client call for a world that exists holds the same two fields, so a query finds the calls of a client and of the server for one world. The span of a client call that names a world by its name alone, such as an add, holds only `mu.world.name`. To see the id of each world, run `mu world list --json`. An earlier version had the one field `mu.world`, which held the name. That field is gone: change a query that reads `mu.world` so that it reads `mu.world.name`.

The span `world.connection` covers one connection of a world, or one attempt to connect. At its end, it carries `mu.connection.end`, which tells why the connection ended:

| Value | Meaning | Span status |
|---|---|---|
| `connect_failed` | The connect failed | `ERROR` |
| `timeout` | The connect took more than 10 seconds | `ERROR` |
| `lost` | A read or a write failed | `ERROR` |
| `journal` | The journal failed to record an event, and the world disconnected | `ERROR` |
| `closed` | The game closed the connection | none |
| `player` | A player or a script disconnected the world | none |
| `stopped` | The server stopped | none |

The sum `mu.keepalive.sent` counts each keepalive NOP that a world sends, with the two fields of the world. The sum `mu.anti_idle.sent` counts each anti-idle line that the game of a world gets, with the same two fields. The sum `mu.prompts.dropped` counts each prompt with no visible text that the server drops, with the same two fields. Many games send such a prompt to keep the connection open, so a slow and steady growth is normal. A sudden growth means that the game now sends many prompts that the screen shows as empty. If a prompt that you expect is missing at the same time, report it as a bug, because the server dropped a text that it must keep.

The sum `mu.journal.failures` counts each failed try to record an event, and the sum `mu.journal.halts` counts each world that the journal disconnected. Both carry the two fields of the world. While a world waits for its next attempt to connect, the gauge `mu.world.state` gives 1 for the state `reconnecting`. A `command` span whose command fails has the status `ERROR`.

## What the server does not support

The server does not support these features. Some of them can have an effect through the OpenTelemetry library, but `mu` does not test them. The server sets its own request limit, so the timeout variables have no effect on either protocol:

- The protocol `http/json`. The server refuses it at the start.
- `OTEL_EXPORTER_OTLP_INSECURE`. The scheme decides TLS.
- Client certificates, and the certificate variables of one signal.
- Headers, the timeout variables, compression, samplers, the batch variables, `OTEL_TRACES_EXPORTER` and `OTEL_METRICS_EXPORTER`.
- The OTLP logs signal. The log lines stay on stderr, at the level `WARN`.
- A reload of `server.toml` while the server runs. To apply a change, run `mu server restart`.

The OpenTelemetry library can ignore the value of a variable at the start, for example `OTEL_EXPORTER_OTLP_COMPRESSION=gzip`. For the compression and the temporality, the server then writes a warning to stderr that names the variable and the value. The library ignores a bad value of another variable that it reads itself, for example `OTEL_BSP_MAX_QUEUE_SIZE`, and writes no line.

The OpenTelemetry library reads the header variables itself, for example `OTEL_EXPORTER_OTLP_HEADERS`, and it sends the headers with each export. Over `http`, the headers travel in clear text. If a header holds a token, use an `https` endpoint. The server refuses a URL with a user or a password, so put a token in a header.

The HTTP exporter uses the proxy variables `HTTP_PROXY`, `HTTPS_PROXY` and `ALL_PROXY`. To send the export past the proxy, add the host of the collector to `NO_PROXY`. The gRPC exporter uses no proxy.
