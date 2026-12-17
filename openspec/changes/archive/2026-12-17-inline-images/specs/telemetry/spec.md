# Spec Delta

## ADDED Requirements

### Requirement: A span and a metric for each fetch of a picture
WHEN the server fetches a picture, it SHALL make one span `image.fetch` with `mu.world` and `mu.image.result`, and it SHALL add 1 to the sum `mu.image.fetches` with the same two attributes. The result SHALL be one of `ok`, `blocked`, `redirects`, `status`, `too-large`, `too-slow`, `not-a-picture`, `too-many-pixels` and `failed`. A result other than `ok` SHALL set the status `ERROR` on the span.

#### Scenario: A fetch
- **GIVEN** a server with the in-memory exporters
- **WHEN** a client asks for a picture of `alpha/aria`, and the host serves it
- **THEN** there is one span `image.fetch` with `mu.world` equal to `alpha/aria` and the result `ok`, and the sum holds 1 for it

#### Scenario: A refused address
- **WHEN** a client asks for a picture at a private address
- **THEN** the span has the result `blocked` and the status `ERROR`

#### Scenario: A kept picture
- **GIVEN** the server keeps a picture
- **WHEN** a client asks for it again
- **THEN** no new span `image.fetch` comes

### Requirement: No URL of a picture in the telemetry
No span, attribute, event, metric or log line of the server SHALL hold the URL of a picture, or the host of it.

#### Scenario: The URL stays out
- **GIVEN** a server that exports to a fake collector, and an event that names `https://10.77.88.99/marker-9c1d.png`
- **WHEN** a client calls `GetImage` for it, the fetch fails, and the server gets SIGTERM
- **THEN** no request that the collector got and no line of stderr holds `10.77.88.99` or `marker-9c1d`

#### Scenario: The URL stays out of an error of the connection
- **GIVEN** a server that exports to a fake collector, and an event that names `https://localhost/marker-9c1d.png`
- **WHEN** a client calls `GetImage` for it, the fetch fails at the name, and the server gets SIGTERM
- **THEN** no request that the collector got and no line of stderr holds `marker-9c1d`
