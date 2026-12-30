# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
