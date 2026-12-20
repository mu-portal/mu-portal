# Clarify

The ask is the `goal` of `.openspec.yaml`, in the requester's words.

The exploration in `explore.md` holds the earlier decisions of the owner: the four checks (C1), the fix through the server or in the process of the verb (C2), the names (C3), the exception for TOML files (C4), the journal (C5), the start with an old form (C6), the scope (C7), the failure and the restore (C8) and the dry run (C9). These questions settle what it left open.

## Questions

### Q1: Does `mu doctor` start a server, and is a server that does not run a problem?

**Answer:** `mu doctor` and `mu migrate` never start a server, because an old world file can stop the start and the verbs must still work then. A server that does not run is reported as a fact and is no problem. A running server of another build than `mu` is a problem, and its line says to restart the server.

### Q2: Does `mu migrate --restore` write without `--apply`?

**Answer:** No. `mu migrate --restore` lists the files that it would put back, and `mu migrate --restore --apply` puts them back. Each write of the verb needs `--apply`.

### Q3: Which configuration directory and journal file do the verbs look at?

**Answer:** When a server answers on the socket, the verbs take the configuration directory and the journal file that the server reports. With no server, they take `--config` and `--journal-file`, then the environment and the defaults, as `mu server` does. A flag that names another directory or file than the running server uses is a usage error with exit status 2, and the error names both.
