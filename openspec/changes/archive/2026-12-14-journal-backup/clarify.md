# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

## Questions

### Q1: Which file format does a backup use?

**Answer:** JSON Lines, with a JSON Schema file that defines the lines.

### Q2: How does `mu journal backup` reach the events while the server runs and holds the journal file?

**Answer:** Through the server. A new streaming API call sends each event, so the backup works with a remote server and while the user plays.

### Q3: Does a restore make an exact copy of the journal, or does it import the events into a journal with new numbers?

**Answer:** An exact copy, with the same journal id, numbers, hashes and origins. The requester named this change "backup and restore". An import into an empty or a full journal is the separate issue #575, and the import of the logs of other clients is #576.

### Q4: A server that starts on an empty journal connects its autoconnect worlds and records events at once. How does a restore get a journal with no events?

**Answer:** A restore needs a journal with no events. The server gets the flag `--wait-for-restore`, which holds each connect until a restore ends.
