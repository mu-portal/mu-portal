# Proposal

## Why

The server writes a layout save over whatever the file holds, so the last of two writers wins with no warning. Two devices that change one layout at nearly the same time lose the change of the first one. A hand edit that the server did not reload yet is lost too. Two terminal clients can share a layout today, so this does not wait for the Mac app.

The change is tracked by issue #626. It comes directly after `command-targets` (#620), and before the Mac app (#555).

## What Changes

- Each layout file has a version, which comes from its content. Each reply of the API that holds a layout holds its version: `GetClientConfig`, `ListLayouts` and `EditLayout`. The reply of `SaveLayout` holds the version of the file that it wrote.
- **BREAKING** for a caller of the API: `SaveLayout` names the version that it started from, or no version for a new layout. If the file holds another version, the server refuses the save and writes nothing. So a save with no version no longer replaces a layout.
- `EditLayout` starts from the file and not from the last loaded configuration. So it keeps a hand edit that the server did not reload.
- `EditLayout` of a built-in layout no longer replaces a layout that has the new name, unless the request says so. The commands of `mu layout` that change a layout get the flag `--replace`.
- A client sends its saves and its choices of a layout one after the other. Each save names the version that the save before it gave. While one runs or waits, the client applies no configuration, so its own older save does not take back a newer change.
- The client asks for a confirmation before a save replaces a layout that it did not start from. You confirm with the same change again.

What you notice:

- If another device or an editor changed the layout first, your change is not saved. The warning is `the layout mine changed on the server first, so this change is not saved`, and the screen shows the layout of the server. You make the change again.
- A change of the layout `default` on the device `laptop` makes the layout `laptop`, as today. If a layout `laptop` exists, nothing is saved now. The warning is `a layout named laptop exists. Do the same again to replace it, or use /layout save <name>`. Today the old layout is lost with no word, also with only one client.
- `/layout save evening` does the same if another layout named `evening` exists. If `evening` is the layout on the screen, the command saves it with no question.
- "The same" means the same name and the same content, so a drag has to end at the same size. Another change or choice of a layout in between, or a new version of the layout that exists, asks again. No time limit ends it.
- `mu layout hide default tabs` with a layout `laptop` ends with exit status 1 and names the flag `--replace`.
- If a save is refused, each change that you made after it and that still waits is dropped too. One warning comes, and the screen shows the layout of the server. A choice that waits, such as `/layout use`, still goes.
- If the server refuses `/layout use`, the warning comes as today, but the layout on the screen and an arrange mode stay as they are. The command changed nothing on the screen.
- A configuration of another device shows a moment later if your own save still runs. If the server does not answer, that takes up to 30 seconds, the limit of a call.
- A client from before this change cannot save over a layout on a new server. Start it again after the update.

Differs from the issue: the issue leaves open what a new layout with a taken name does. The owner chose the confirmation.

Differs from the convention of the field: an HTTP API usually carries such a version in the headers `ETag` and `If-Match`. Here it is a field of the message, as the revision of a configuration is. The usual code for a failed check of a version is `aborted`. Here it is `failed_precondition`, because the client library counts `aborted` as a failed call and not as a refusal, and because the client does not try again by itself.

Not in this change:

- A version for a line number in `mu layout insert`, `edit` and `delete`. The command prints the new plan, and a line can also be named by the id of its block. The guide says so.
- A version for `UseLayout`. It sets one name, it sends back nothing that the client read before, and the server edits the present text of the device file.
- A question on the screen, with a key for yes and one for no. The design leaves room for it.
- A merge of two changes, and a second try of a refused change by the client itself.
- A lease. It misses a hand edit, and a client that wakes up after its lease still needs a version.
- The edit of a world. #346 uses the same rule when it adds `EditWorld`.

Not tested: no test covers a native client, because none exists. No test covers an older client on a new server.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config-store`: a layout has a version, `SaveLayout` checks it, and `EditLayout` starts from the file and does not replace another layout.
- `layout-editing`: what the client does if a save is refused, the confirmation, and the order of the saves.
- `client-model`: the core applies no configuration while a save runs or waits.

## Impact

- API: new fields in `GetClientConfigResponse`, `NamedLayout`, `SaveLayoutRequest`, `SaveLayoutResponse`, `EditLayoutRequest` and `EditLayoutResponse`, and one new message for the detail of an error, in `crates/mu-proto/proto/mu/v1/portal.proto`.
- Code: `crates/mu-server` (the store and the service), `crates/mu-client` (the calls), `crates/mu-model` (the layouts, the calls and the configuration) and `crates/mu-cli/src/layout_verb.rs`.
- Dependency: `mu-client` names `base64`, which the workspace already has.
- Documentation: `docs/src/content/docs/guides/layouts.md`, `docs/src/content/docs/architecture/server-and-clients.mdx`, `docs/src/content/docs/decisions/client-layers.md` and `docs/src/content/docs/decisions/configuration-ownership.md`.
- No change of the stored data, so no migration. No change of an edge between two crates of the workspace.
