# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: BeipMU does not verify TLS certificates by default, and mu always does. What does the import do for a TLS game whose certificate fails verification?

**Answer:** Ask to pin it. The import connects once to each such game, shows the certificate
fingerprint and asks yes or no. On yes it writes the pin.
