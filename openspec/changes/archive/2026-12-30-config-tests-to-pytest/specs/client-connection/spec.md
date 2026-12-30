# Spec Delta

## REMOVED Requirements

### Requirement: The client library names no network transport
**Reason**: The scenarios "A TLS library in the client library" and "A TLS library through another crate" go away, because their tests go away. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "The client library links no network transport" holds the same text and each other scenario.

## ADDED Requirements

### Requirement: The client library links no network transport
The crate `mu-client` SHALL depend on no crate of a network transport, such as a TLS library, a tailnet library or iroh. This SHALL hold for a crate that `mu-client` names and for a crate that comes through another crate. A network transport SHALL be a crate of its own that implements the transport of `mu-client`.

#### Scenario: The workspace as it is
- **WHEN** the boundary check reads the workspace
- **THEN** it reports no violation

#### Scenario: The client library links no transport library
- **WHEN** the link check reads the resolved graph of the workspace
- **THEN** `mu-client` links none of `rustls`, `tokio-rustls`, `hyper-rustls`, `native-tls` and `iroh`
