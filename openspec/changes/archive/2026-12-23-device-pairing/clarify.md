# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words. The owner answered these questions on 2026-12-22. explore.md holds each choice with its options.

## Questions

### Q1: Is this one change, and which way in comes first?

**Answer:** Two changes. The owner refused a pairing that needs SSH, and asked for a pairing through an endpoint with no host name and a QR code. So iroh comes first, with the keys, the store, `mu pair`, the far terminal client, the list and the revoke. The next change adds direct TLS on `127.0.0.1:6874`, with a flag, a variable and a table of `server.toml`.

### Q2: Which relays does the server use?

**Answer:** The public relays of n0, only after the first `mu pair`, and until no paired device is left. The owner wants to make a relay of their own the default later, or to turn relays off entirely.

### Q3: What does each side store, and where?

**Answer:** The client has one protected pairing file, which the act of pairing writes. The agent chose the same form for the server, showed it to the owner, and got no objection: one file beside the journal.

### Q4: What are the steps of a pairing, and which scope does a device get?

**Answer:** A QR code and a link on the host, `mu join` on the other device, six digits that both screens show, and a yes on the host. The link works for one device and five minutes. The scope is `play`, unless `--scope` names another one.

The plan review asked two more things about the names, and the owner answered on 2026-12-22. The name of the server is the device name of its host. If that name is not usable, `mu` makes a random name of two words with a hyphen, and the person confirms it. If the name of a device is in use, `mu` says so, offers such a name in the same way, and the person confirms it. The link stays open meanwhile.

### Q5: What does a machine that joined a server do with no `--server`, and which verbs work there?

**Answer:** The client verbs use the joined server. With two or more, `mu` names them and asks for `--server`. Each verb that only calls the API works. The verbs about the host act on the host only.
