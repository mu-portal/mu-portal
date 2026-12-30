# Spec Delta

## MODIFIED Requirements

### Requirement: A certificate that the roots reject shows its fingerprint
A fallback cause is an unknown issuer, a certificate that signs itself, a wrong key purpose, the dates, or a root with the same name and another key. IF the roots reject the certificate of a world with no pin only for fallback causes, and its name matches, THEN the server SHALL refuse it. The disconnect event SHALL name the `host:port`, the cause and the line `pin = "<fingerprint>"`. The fingerprint SHALL be the SHA-256 of the certificate in upper-case hex pairs joined by `:`.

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

### Requirement: A root with the name of the certificate and another key is a fallback cause
IF a trusted root has the subject of the certificate of a game and another key, and the roots reject the certificate only because the key of that root did not sign it, THEN the server SHALL treat the rejection as a fallback cause. This SHALL hold for a root key of the kind of the certificate key and for a root key of another kind. The disconnect event of a world with no pin SHALL name the cause as `no certificate with the name of its issuer signed it`.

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
