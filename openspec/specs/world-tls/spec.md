# world-tls Specification

## Purpose

Defines how a world with `tls.enabled = true` reaches its game over TLS. It covers the handshake and the trust in the roots of the system or in the pin of the world. It also covers the name check and the refusal of a certificate.

## Requirements

### Requirement: A TLS world connects over TLS
WHEN a world with `tls.enabled = true` connects, the server SHALL open a TCP connection to its `host` and `port`. It SHALL then finish a TLS 1.2 or TLS 1.3 handshake before the first byte of the telnet protocol. The connect time of 10 seconds SHALL cover the TCP connect and the handshake. IF the handshake fails for a cause other than a refused certificate, THEN the connect SHALL count as a failed connect.

#### Scenario: A TLS world connects
- **GIVEN** a fake game over TLS on `127.0.0.1`, with a self-signed certificate for `127.0.0.1`
- **AND** a configured world `alpha/aria` on its port with `tls.enabled = true` and `tls.pin` set to the fingerprint of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`, then sends `hello`
- **THEN** the stream holds a connect event for `alpha/aria`
- **AND** the stream then holds a game event with the text `You say, "hello"`

#### Scenario: A handshake that does not end
- **GIVEN** a test listens on `127.0.0.1`, accepts each connection and sends nothing, and a configured world `alpha/aria` with `tls.enabled = true` on its port and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** within 11 seconds the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`
- **AND** `ListWorlds` then returns `alpha/aria` in the state `reconnecting`

#### Scenario: A game with only TLS 1.1
- **GIVEN** a test on `127.0.0.1` that answers each ClientHello with a `protocol_version` alert, and a configured world `alpha/aria` with `tls.enabled = true` on its port and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`
- **AND** `ListWorlds` then returns `alpha/aria` in the state `reconnecting`

### Requirement: The handshake names the host
WHERE the `host` of a TLS world is a DNS name, the handshake SHALL send it as the server name. WHERE the `host` is an IP address, the handshake SHALL send no server name.

#### Scenario: A DNS name
- **GIVEN** a fake game over TLS on `127.0.0.1` with a certificate for `localhost`, and a configured world `alpha/aria` with `host = "localhost"` and `tls.enabled = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the fake game reads the server name `localhost`

#### Scenario: An IP address
- **GIVEN** a fake game over TLS on `127.0.0.1` with a certificate for `127.0.0.1`, and a configured world `alpha/aria` with `host = "127.0.0.1"` and `tls.enabled = true`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the fake game reads no server name

### Requirement: The handshake prefers a post-quantum key exchange
WHEN the game offers the key exchange group `X25519MLKEM768`, the handshake SHALL use it.

#### Scenario: A game that offers X25519MLKEM768
- **GIVEN** a fake game over TLS 1.3 that offers `X25519MLKEM768` and `X25519`, and a configured world `alpha/aria` with `tls.enabled = true` on its port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the fake game reads the key exchange group `X25519MLKEM768`

#### Scenario: A game that offers only X25519
- **GIVEN** a fake game over TLS 1.3 that offers only `X25519`
- **AND** a configured world `alpha/aria` on its port with `tls.enabled = true` and the pin of the certificate of the game
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

### Requirement: A world with no pin trusts the roots of the system
WHILE a TLS world has no `tls.pin`, the server SHALL accept a certificate that the trusted roots accept for the `host`. It SHALL accept no other certificate. The server SHALL use the trust store of the system as its trusted roots.

#### Scenario: A certificate of a trusted authority
- **GIVEN** an engine whose trusted roots are a test authority, and a fake game over TLS with a certificate for `127.0.0.1` that the authority signs
- **WHEN** the world of the game, with no pin, connects
- **THEN** the journal holds a connect event for the world

### Requirement: A certificate that the roots reject shows its fingerprint
A fallback cause is an unknown issuer, a certificate that signs itself, a wrong key purpose, the dates, or a signature that no certificate with the issuer name made. IF the roots reject the certificate of a world with no pin only for fallback causes, and its name matches, THEN the server SHALL refuse it. The disconnect event SHALL name the `host:port`, the cause and the line `pin = "<fingerprint>"`. The fingerprint SHALL be the SHA-256 of the certificate in upper-case hex pairs joined by `:`.

#### Scenario: A self-signed certificate with no pin
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `127.0.0.1`
- **AND** a configured world `alpha/aria` with `tls.enabled = true` on its port and no pin
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed: 127.0.0.1:<port>:` and contains `pin = "<fingerprint>"`
- **AND** `ListWorlds` returns `alpha/aria` in the state `disconnected`

#### Scenario: The form of the fingerprint
- **GIVEN** a self-signed certificate whose `openssl x509 -fingerprint -sha256` value is `<value>`, and a world with no pin
- **WHEN** the world connects to a game with that certificate
- **THEN** the text of the disconnect event contains `pin = "<value>"`, in upper-case hex pairs joined by `:`

### Requirement: A pinned world trusts only the pinned certificate
WHILE a TLS world has a `tls.pin`, the server SHALL accept only a certificate whose SHA-256 fingerprint equals the pin, in either case of the hex digits. This SHALL hold also for a certificate that the roots accept. IF the fingerprint differs from the pin, THEN the server SHALL refuse the certificate. Its disconnect event SHALL name the `host:port`, the pin and the fingerprint.

#### Scenario: An expired self-signed certificate
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `127.0.0.1` that expired a day ago
- **AND** a configured world `alpha/aria` on its port with `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

#### Scenario: A pin in lower case
- **GIVEN** a fake game over TLS with a self-signed certificate, and a world whose `tls.pin` is the fingerprint of the certificate in lower case
- **WHEN** the world connects
- **THEN** the stream holds a connect event for the world

#### Scenario: A pin in the game file
- **GIVEN** a fake game over TLS with a self-signed certificate, and `games/alpha.toml` that sets the pin of the certificate
- **AND** the worlds `alpha/aria` and `alpha/ash` with no pin in their character files
- **WHEN** `alpha/aria` connects, and then `alpha/ash` connects
- **THEN** the stream holds a connect event for each world

#### Scenario: A changed certificate
- **GIVEN** a world `alpha/aria` with the pin of a self-signed certificate, and its game now shows another self-signed certificate for the same name
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:` and contains the pin and the new fingerprint

#### Scenario: A trusted certificate that is not the pinned one
- **GIVEN** an engine whose trusted roots are a test authority, and a game with a certificate that the authority signs
- **AND** the world of the game has a pin of another certificate
- **WHEN** the world connects
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:` and contains the pin and the fingerprint of the certificate

#### Scenario: A pinned certificate with a broken name constraint
- **GIVEN** an engine whose trusted roots are a test authority whose name constraints exclude `127.0.0.0/8`
- **AND** a game on `127.0.0.1` with a certificate that the authority signs
- **AND** the world of the game has the pin of that certificate
- **WHEN** the world connects
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:`

### Requirement: The name of a certificate matches the host
IF the name of a certificate does not match the `host` of the world, THEN the server SHALL refuse the certificate. This rule SHALL also hold for a pinned certificate. A DNS name or an IP address among the subject alternative names SHALL match. IF the certificate has no subject alternative name of the kind of the `host`, THEN its common name SHALL match instead.

#### Scenario: A certificate for another name
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `other.example.org`
- **AND** a configured world `alpha/aria` with `host = "127.0.0.1"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:` and contains `other.example.org`

#### Scenario: A certificate for another name with no pin
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate for `other.example.org`, and a world with `host = "127.0.0.1"` and no pin
- **WHEN** the world connects
- **THEN** the text of the disconnect event contains `other.example.org` and does not contain `pin = `

#### Scenario: A certificate with only a common name
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `localhost`
- **AND** the certificate has no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

#### Scenario: A common name for another host
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `other.example.org`
- **AND** the certificate has no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`

#### Scenario: A common name that a subject alternative name hides
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `localhost`
- **AND** the only subject alternative name of the certificate is the DNS name `other.example.org`
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:`

### Requirement: A refused certificate ends the connect
IF the server refuses the certificate of a game, THEN the connect SHALL fail. Its disconnect event SHALL start with `the connect failed:` and name the `host:port` and the cause. The world SHALL go to the state `disconnected` and SHALL NOT reconnect, with any reconnect mode. IF the roots reject a certificate for a cause that is not a fallback cause, THEN the server SHALL refuse it. A pin SHALL NOT change this.

#### Scenario: No reconnect after a refusal
- **GIVEN** a fake game over TLS with a self-signed certificate for `other.example.org`, and a configured world `alpha/aria` with `host = "127.0.0.1"`, `tls.enabled = true` and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no second connection within `reconnect.initial` plus one second

#### Scenario: A revoked certificate
- **GIVEN** an engine whose trusted roots are a test authority that reports the certificate of the game as revoked
- **WHEN** the world of the game, with no pin, connects
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:` and names the revocation

#### Scenario: A pinned certificate that is revoked and expired
- **GIVEN** an engine whose trusted roots are a test authority that reports the certificate of the game as revoked
- **AND** the certificate expired a day ago, and the world of the game has its pin
- **WHEN** the world connects
- **THEN** the journal holds a disconnect event whose text starts with `the connect failed:` and names the revocation

### Requirement: Only macOS errors with no name are fallback causes
On macOS, an error of the roots that rustls does not name SHALL be a fallback cause. On another system, such an error SHALL refuse the certificate, unless it is a wrong key purpose.

#### Scenario: An error with no name
- **GIVEN** the roots reject a certificate with an error that rustls does not name, and that is not a wrong key purpose
- **WHEN** the verifier classifies the error
- **THEN** the error is a fallback cause on macOS, and on no other system

#### Scenario: A wrong key purpose
- **GIVEN** the roots reject a certificate for a wrong key purpose, with or without a name of rustls for the error
- **WHEN** the verifier classifies the error
- **THEN** the error is a fallback cause

### Requirement: A system with no roots refuses each TLS world
IF the roots of the system do not load, THEN the server SHALL log a warning at its start. The server SHALL then refuse the connect of each TLS world, also with a pin, and the world SHALL NOT reconnect.

#### Scenario: No roots
- **GIVEN** a TLS transport whose roots did not load, and a game with the pinned certificate
- **WHEN** the transport connects
- **THEN** the connect fails with a refused certificate whose text names the `host:port` and the reason

### Requirement: A certificate of version 1 is refused
The server SHALL refuse a certificate of X.509 version 1, also with its pin. The disconnect event SHALL say that the server does not support X.509 version 1.

#### Scenario: A version 1 certificate that the roots reject
- **GIVEN** a game with a self-signed certificate of X.509 version 1, and a world with its pin
- **WHEN** the world connects
- **THEN** the refusal contains `X.509 version 1`

#### Scenario: A version 1 certificate that the roots accept
- **GIVEN** roots that accept each certificate, a game with a self-signed certificate of X.509 version 1, and a world with its pin
- **WHEN** the world connects
- **THEN** the refusal contains `X.509 version 1`

### Requirement: A pin has the form of a fingerprint
The value of `tls.pin` SHALL be 32 pairs of hex digits joined by `:`, in either case. Another value SHALL be an error of the configuration that names the file and `tls.pin`. The error SHALL show the value. IF the value contains `=`, THEN the error SHALL tell the user to keep only the text after the last `=`.

#### Scenario: A short pin
- **GIVEN** the game `alpha` sets `tls.pin = "AB:CD"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `tls.pin`
- **AND** the exit status is 1

#### Scenario: The bad value is shown
- **GIVEN** the game `alpha` sets `tls.pin = "AB:CD"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `"AB:CD"`

#### Scenario: A pin with the prefix of openssl
- **GIVEN** the game `alpha` sets `tls.pin` to `sha256 Fingerprint=` followed by a valid fingerprint
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `sha256 Fingerprint=` and tells the user to keep only the text after `=`
- **AND** the exit status is 1

### Requirement: A TLS close without close_notify is a close
IF a TLS game ends the TCP connection without a TLS `close_notify`, THEN the server SHALL end the connection as a close of the game, the same as for a plain TCP game. The disconnect event SHALL read `the game closed the connection`. The span of the connection SHALL end with `closed` and with no status `error`.

#### Scenario: A game that drops the connection
- **GIVEN** a fake game over TLS on `127.0.0.1` that sends `hello` and then drops the TCP connection with no `close_notify`
- **AND** a configured world `alpha/aria` on its port with `tls.enabled = true`, the pin of its certificate and `reconnect.mode = "off"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a game event with the text `hello`
- **AND** the stream then holds a disconnect event for `alpha/aria` whose text is `the game closed the connection`

#### Scenario: The span of a dropped connection
- **GIVEN** a TLS world whose game drops the TCP connection with no `close_notify`
- **WHEN** the connection ends
- **THEN** the span `world.connection` ends with `mu.connection.end` equal to `closed` and no status `error`

### Requirement: A host that TLS cannot name refuses the connect
IF the `host` of a TLS world is neither a DNS name nor an IP address that a TLS handshake can name, THEN the connect SHALL fail before the TCP connect. Its disconnect event SHALL start with `the connect failed:`, name the `host:port`, and say that the host is not a valid server name for TLS. The world SHALL go to the state `disconnected` and SHALL NOT reconnect, with any reconnect mode.

#### Scenario: A host with a space
- **GIVEN** a configured world `alpha/aria` with `host = "bad host"`, `tls.enabled = true` and `reconnect.mode = "backoff"`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed: bad host:` and contains `not a valid server name`
- **AND** `ListWorlds` returns `alpha/aria` in the state `disconnected`

### Requirement: A common name matches by address or by name
WHERE the name check uses the common name, a common name SHALL match an IP address `host` when it is the text of the same address, in any form that the standard text of IP addresses allows. A common name SHALL match a DNS name `host` when the two names are equal with no regard to ASCII case and to one final dot on either name.

#### Scenario: An IPv6 address in its long form
- **GIVEN** a certificate whose common name is `0:0:0:0:0:0:0:1`, with no subject alternative name
- **WHEN** the name check runs for the host `::1`
- **THEN** the check accepts the certificate

#### Scenario: A common name with a final dot
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose common name is `localhost.`, with no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event for `alpha/aria`

#### Scenario: A host with a final dot
- **GIVEN** a certificate whose common name is `localhost`, with no subject alternative name
- **WHEN** the name check runs for the host `localhost.`
- **THEN** the check accepts the certificate

#### Scenario: Another address
- **GIVEN** a certificate whose common name is `::2`, with no subject alternative name
- **WHEN** the name check runs for the host `::1`
- **THEN** the check refuses the certificate

### Requirement: A refusal of the name check names what it cannot read
IF the name check cannot read a certificate, THEN the refusal SHALL say that the certificate does not parse and give the cause. It SHALL NOT say that the certificate is for another name. IF a common name of the certificate is not text that the server can read, THEN a refusal for the name SHALL contain `a common name that the server cannot read`.

#### Scenario: A certificate that the check cannot read
- **GIVEN** a certificate for `localhost` with an extension that is marked critical and that the server does not know
- **WHEN** the name check runs for the host `localhost`
- **THEN** the refusal contains `does not parse`
- **AND** the refusal does not contain `the certificate is for`

#### Scenario: A common name in a form the server cannot read
- **GIVEN** a fake game over TLS on `127.0.0.1` with a self-signed certificate whose only common name is `localhost` as a `BMPString`, with no subject alternative name
- **AND** a configured world `alpha/aria` with `host = "localhost"`, `tls.enabled = true` and the pin of the certificate
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria` whose text starts with `the connect failed:` and contains `a common name that the server cannot read`

### Requirement: A certificate that no certificate with the name of its issuer signed has a fallback cause
IF the roots reject the certificate of a game alone only because no certificate with the name of its issuer signed it, THEN the server SHALL treat the rejection as a fallback cause. A trusted root with that name and another key gives this rejection, for a key of the kind of the signature and for a key of another kind. The disconnect event of a world with no pin SHALL name the cause as `no certificate with the name of its issuer signed it`.

#### Scenario: A pinned certificate and a root with another kind of key
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an RSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for `127.0.0.1` that has the common name `game.example.org` and an ECDSA key
- **WHEN** the world of the game, with the pin of the certificate of the game, connects
- **THEN** the world reads the first bytes that the game sends

#### Scenario: A pinned certificate and a root with the same kind of key
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an ECDSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for `127.0.0.1` that has the common name `game.example.org` and another ECDSA key
- **WHEN** the world of the game, with the pin of the certificate of the game, connects
- **THEN** the world reads the first bytes that the game sends

#### Scenario: No pin and a root with another kind of key
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an RSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for `127.0.0.1` that has the common name `game.example.org` and an ECDSA key
- **WHEN** the world of the game, with no pin, connects
- **THEN** the journal holds one disconnect event whose text starts with `the connect failed: 127.0.0.1:<port>: the roots of the system do not trust the certificate: no certificate with the name of its issuer signed it. Its SHA-256 fingerprint is <fingerprint>.` and contains `pin = "<fingerprint>"`, with the fingerprint of the certificate of the game

#### Scenario: No pin and a root with the same kind of key
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an ECDSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for `127.0.0.1` that has the common name `game.example.org` and another ECDSA key
- **WHEN** the world of the game, with no pin, connects
- **THEN** the journal holds one disconnect event whose text contains `no certificate with the name of its issuer signed it` and `pin = "<fingerprint>"`, with the fingerprint of the certificate of the game

#### Scenario: Another pin and a root with the same name
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an RSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for `127.0.0.1` that has the common name `game.example.org` and an ECDSA key
- **WHEN** the world of the game, with the pin `AB:AB:…:AB` of 32 pairs, connects
- **THEN** the journal holds one disconnect event whose text starts with `the connect failed: 127.0.0.1:<port>: the certificate is not the pinned one:` and contains the pin and the fingerprint of the certificate of the game

#### Scenario: A pinned certificate for another host and a root with the same name
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an RSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for the DNS name `other.example.org` that has the common name `game.example.org` and an ECDSA key
- **WHEN** the world of the game, with `host = "127.0.0.1"` and the pin of the certificate of the game, connects
- **THEN** the journal holds one disconnect event whose text starts with `the connect failed: 127.0.0.1:<port>:` and contains `other.example.org`

#### Scenario: An expired pinned certificate and a root with the same name
- **GIVEN** an engine whose only trusted root is a self-signed certificate with the common name `game.example.org` and an RSA key
- **AND** a fake game over TLS on `127.0.0.1` with another self-signed certificate for `127.0.0.1` that has the common name `game.example.org` and an ECDSA key, and that expired a day ago
- **WHEN** the world of the game, with the pin of the certificate of the game, connects
- **THEN** the world reads the first bytes that the game sends

### Requirement: The certificates that a game adds do not hide another cause
WHEN the roots reject the chain that a game shows because a certificate with the name of an issuer did not sign, the server SHALL ask the roots about the certificate of the game with no other certificate of the game. The answer for the certificate alone SHALL decide between a fallback cause and a refusal.

#### Scenario: A broken name constraint and an added certificate
- **GIVEN** an engine whose only trusted root is a test authority with the common name `mu test authority`, whose name constraints exclude `127.0.0.0/8`
- **AND** a fake game over TLS on `127.0.0.1` that shows a certificate for `127.0.0.1` that the authority signs, and after it a self-signed certificate of another authority with the common name `mu test authority` and another ECDSA key
- **WHEN** the world of the game, with the pin of the first certificate, connects
- **THEN** the journal holds one disconnect event whose text starts with `the connect failed: 127.0.0.1:<port>: the certificate is refused:`

#### Scenario: An expired certificate with a broken name constraint and an added certificate
- **GIVEN** an engine whose only trusted root is a test authority with the common name `mu test authority`, whose name constraints exclude `127.0.0.0/8`
- **AND** a fake game over TLS on `127.0.0.1` that shows a certificate for `127.0.0.1` that the authority signs and that expired a day ago, and after it a self-signed certificate of another authority with the common name `mu test authority` and another ECDSA key
- **WHEN** the world of the game, with the pin of the first certificate, connects
- **THEN** the journal holds one disconnect event whose text starts with `the connect failed: 127.0.0.1:<port>: the certificate is refused:`
