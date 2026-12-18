# Design

## Context

See proposal.md for the motivation. These facts of the code shape the approach:

- `Store::write` in `crates/mu-server/src/store.rs` runs each write of a layout and of a choice under one lock, and then reads the directory again, also after a failed work. It gives the work the last loaded configuration, and not the present files.
- `put_layout` writes the file as a whole with a rename. It has two callers, `save_layout` and `edit_layout`. No other code writes a layout file.
- The store already has `digest`, the first 16 hex digits of a SHA-256. The store hash and the revision of a configuration come from it.
- The core gives an `Effect::SaveLayout` or an `Effect::UseLayout` for each change. `Calls::perform` runs each effect in a task of its own, so two calls in a row can reach the server in the wrong order. This comes from a read of the code. No test shows it.
- `Input::LayoutSaved` gives only a text for an error. `From<ConnectError>` in `crates/mu-client/src/error.rs` drops the details of an error.
- `State::apply` does nothing for a configuration with the revision of the last one, except that it takes the store hash.
- `LayoutSet` keeps the layouts of the last configuration in `served`, and `restore` puts them back.

In this document, "the core" is `mu-model` inside one client, and "the server" is the `mu` server. A "write" is a save of a layout or a choice of a layout. The "version" is the one of a layout file. `LayoutId` is not a version: it is a counter of one client for what its screen shows.

## Goals / Non-Goals

**Goals:**

- No call of the API can replace a layout file that the caller did not name by its version, or ask to replace.
- Two quick changes of one client both land, with no refusal.
- The core holds the whole rule, so the later Mac app gets it with no code of its own.

**Non-Goals:**

- A merge of two contents.
- A check for the device file. Its write changes one field in the present text of the file.

## Decisions

### D1: The version is the digest of the bytes of the file

The version of a layout file is `digest` of its bytes. A missing file and a built-in layout have none, and the API sends an empty text for that. No real digest is empty.

Nothing stores the version, so the format of no file changes, and the change needs no migration. A hand edit gives a new version with no help of the server, also one that changes only a comment. A bad file has a version too.

The server and `mu-client` each get a type `LayoutVersion` around the text, because an identity is a type here. `mu-server` links no client crate, so the two cannot share one.

Alternatives:

- A number in the layout file. It changes stored data, and a hand edit does not count it up.
- A counter in the memory of the server. It starts again with the server, and it misses a hand edit.
- The time of the last change of the file. Two writes can have one time, and a copy can keep an old one.
- The revision or the store hash. A change of another file then refuses the save.

### D2: The messages

| Message | New field |
|---|---|
| `NamedLayout` | `string version = 5` |
| `GetClientConfigResponse` | `string layout_version = 18`, the version of `layout` |
| `SaveLayoutRequest` | `string base_version = 5`, empty if no file may exist |
| `SaveLayoutResponse` | `string version = 1` |
| `EditLayoutRequest` | `bool replace_existing = 12` |
| `EditLayoutResponse` | `string version = 4` |
| `LayoutConflict` (new) | `string name = 1`, `string version = 2`, empty if no file exists |

`GetClientConfig` and `ListLayouts` read the version from the loaded bytes, so the version and the plan of one reply belong together.

An empty `base_version` means "no file may exist", and not "no check". So a caller that forgets the field, or a client from before this change, can make a new layout and can never replace one.

`UseLayout` gets no version. It sets one name, and the last choice wins on purpose. `EditLayout` gets none, because the server reads the content that it changes under the same lock.

### D3: The server compares directly before the write

`write.rs` gets a function that reads the target by the link rules of `resolved`: none for a missing file, the bytes for a regular file, and the errors of today for a link to nothing and for a link to something else. It looks at the kind of the file before it opens it, so a FIFO gives `is no regular file, so the server does not write it` and does not block. Each other error of the read, such as a missing right, is an error of the call, and never counts as a missing file. The rename needs no right to read the file, so without this rule a save with no version replaces a file that the server cannot read. If a directory on the path is a file, it gives none, and `ensure_dirs` then gives its error of today.

`put_layout` takes the base version, reads the file, compares, and only then calls `ensure_dirs` and `write_whole`. It gives the version of the bytes that it wrote. It stays the only writer of a layout file, so no caller can leave the check out.

| Base | File | Result | Code |
|---|---|---|---|
| none | missing | written | |
| none | exists | `a layout named mine exists` | `already_exists` |
| a version | same version | written | |
| a version | another version | `the layout mine changed first, so nothing is saved` | `failed_precondition` |
| a version | missing | `the layout mine is gone, so nothing is saved` | `failed_precondition` |

`WriteError` gets the variant `Conflict` with the name, the version of the existing file and the kind of the conflict. `write_status` in `crates/mu-server/src/service.rs` gives it one of the two codes, and adds a `LayoutConflict` as a detail of the error.

`save_layout` still makes every other check first, so a conflict comes before any write, and the device file stays.

The reload after a failed work stays. So after a refusal the server serves the hand edit that caused it, and the next `GetClientConfig` gives it.

Alternative: the code `aborted` for a failed check. The proposal says why it is not used.

### D4: An edit reads its file from the disk

`edit_layout` asks `BuiltIn::named` first. For another name, it reads the file with the function of D3 and checks it with `layout_state`, under the lock. A bad file gives its notice, and a missing one gives the error of an unknown layout. It then saves with the version of the bytes that it read.

For a built-in layout, the target is a new name. Without `replace_existing`, the base is none. With it, the base is the version that the target has now, read under the same lock. So `put_layout` has no path with no check.

The commands of `mu layout` that change a layout share `EditArgs`, so the flag `--replace` goes there. If the call ends with `already_exists`, the verb adds `. Use --replace to replace it` to the error. The server does not name a flag of the command line. `remote::call` gives only a text today, so the verb maps the error inside the call, before that text.

### D5: The client library gives the conflict a type

`PortalClient::save_layout` takes an `Option<&LayoutVersion>` as the base, and gives the new `LayoutVersion`. Its error is a new `SaveError` with two variants: `Conflict` with the version of the existing file, if there is one, and the message of the server, and `Call` with a `ClientError`. Only this call has a detail, so `ClientError` does not change.

The call reads the detail before `PortalClient::call` turns the `ConnectError` into a `ClientError`. A detail is the name of the message type and the base64 text of its bytes. `mu-client` names `base64` for it, which the workspace already has. A detail that does not decode gives `Call`, and the save then fails like any other one.

These facts about the details of `connectrpc` come from a read of the source of the pinned version 0.10.0. Task 1.1 reads its documentation before the work depends on them.

### D6: The core sends one write at a time

A new part of the state, `LayoutWrites` in `crates/mu-model/src/state/layout_writes.rs`, holds the write that runs and a queue of the ones that wait. `layouts.rs` gives each write to it in place of the effect. It releases the next write when the result of the last one comes. The order in `Calls::perform` then does not matter, because never more than one write is out.

The screen still shows each change at once.

`LayoutSet` gets the known version of each layout name. A configuration sets it when the core takes the layout, and a save that the server took sets it. Nothing else does. A layout that the core refuses as bad leaves the known version as it is, because the screen keeps the old content. A conflict leaves it too, because its version stands for a content that the core does not have yet. So a version and its content stay together.

Each save carries a mark from the moment of the change, before `show_as` puts a new name on the screen:

- Shown: its name is the one of the layout that was on the screen. The change started from that content.
- New: its name is another one. That is a change of a built-in layout, or `/layout save` with another name.

The mark stays with the save. The screen can show the new name or another world when the save goes out, so the core does not ask the screen again. Only the version is looked up when the save goes out:

- A shown save takes the known version of its name. So the second of two quick saves takes the version of the first answer.
- A new save takes none, or the version of D8. That holds also if the core knows a version of that name, such as from the entry of another world or from a layout that was on the screen before.

The second of two quick changes of a built-in layout is a shown save, because the first one put the new name on the screen.

When the server took a save, the core also puts its layout, its name and its choice into `served`. So `restore` after a later refusal gives the newest state that the server confirmed. `save_as` also gives the new layout to each other entry with that name, because the known version now stands for the new content.

The effect `SaveLayout` gets the field `base`. `Input::LayoutSaved` carries `Result<Option<LayoutVersion>, LayoutError>`. The version is there after a save and not after a choice. `LayoutError` is `Conflict` with the existing version and the reason, or `Failed` with a text.

Alternative: one task in `calls.rs` that makes the calls of a queue in order. The second save then needs the version of the first answer, which only the core can connect with a name. A refusal also has to drop what waits.

### D7: After a refusal, the saves that wait go away

The saves that wait started from a screen that the server refused. They cannot land: their base is old, or it stands for a content without the refused change. So the core drops them, gives one warning, ends an edit, restores the layouts and goes on with the choices that wait. A choice names a layout and not a content, so it stays right.

A refused choice changed nothing on the screen. The core gives its warning, and keeps the layouts, an edit and the queue.

| Result of a save | Warning |
|---|---|
| Conflict, the save has the mark "shown", and a file exists | `the layout mine changed on the server first, so this change is not saved` |
| Conflict, the save has the mark "new", and a file exists | `a layout named laptop exists. Do the same again to replace it, or use /layout save <name>` |
| Each other one | `the server did not take the change of the layout: ` and the reason, as today |

The mark is the one of D6, and not what the screen shows when the result comes.

The core does not make the change again by itself. It can have another meaning on the new layout, and the user does not see that it was made twice.

### D8: The same save again is the confirmation

After the second row of the table in D7, `LayoutWrites` keeps one value: the name, the plan and the choice of the refused save, and the version of the file that exists. The next write takes the value out. If it is a save with the same name, plan and choice, its base is the kept version. If not, the value is gone. So the second try replaces exactly the content that the user was warned about. If that content changed in between, the server refuses again, and the core keeps the newer version and warns again.

The client already has this form for a quit, with `press ctrl+c again to quit`.

The value holds all that a question on the screen needs: the name, and the save to send for a yes. A later change can put it into the snapshot and add a call for the answer, with no change of the server.

Alternatives:

- A question box now. It needs a new part of the snapshot, new keys and a rule for each client. The owner left it for later.
- A time limit for the second try. The version already stops a replace of another content, and a limit surprises a slow reader.

### D9: No configuration applies while a write is out

Today, the configuration of a first save can come while the second one runs, and it takes the second change off the screen. With a version, the next change then starts from the wrong screen. So the core holds the configuration while a write runs or waits.

A reply can also be older than the write: the core asked for it before the write went out. `LayoutWrites` counts the calls for the configuration that are out. When it releases a write, it marks all of them as old. While an old call is out, the core still holds. Replies can come in any order, so the core starts no new call before the last old one came back.

While the core holds, it drops each reply and each failure of such a call with no notice, and a new store hash or the end of a wait starts no call. When the hold ends, the core asks for the configuration once. That holds after a save that the server took and after a refusal.

After a save that the server took, the core owes the screen one configuration. It applies the next one also with the revision of the last one. `ConfigFollow` also forgets the hash that the client applied last, so the configuration counts as stale until the next one applies. Then each store hash starts a call, and a failed call is tried again after the waits of today. Otherwise a change that another device took back stays on the screen, because the revision and the hash are the old ones again.

A call has a time limit of 30 seconds, so the hold ends also if the server does not answer.

Alternative: a number in `Effect::FetchConfig` that comes back with the reply. It names the old replies exactly, but each client that drives the core then has to carry it.

### D10: The documentation

- `docs/src/content/docs/guides/layouts.md`: what a refused save says, the confirmation, the flag `--replace`, and that a line is better named by the id of its block than by its number if two people change one layout.
- `docs/src/content/docs/decisions/client-layers.md`: one row in the table of rules. The core sends one write of a layout at a time and holds the configuration while one is out. The tests of D6 and D9 enforce it.
- `docs/src/content/docs/decisions/configuration-ownership.md`: a section about a write of a layout, with the version, the reason for no lease, and the rule that a later write of another file can use too.
- `docs/src/content/docs/architecture/server-and-clients.mdx` and the view `layoutSave` of `architecture/views.c4`: the version goes with the save and comes back with the answer.

No page names an issue.

### D11: No new signal and no migration

The change adds no entry, no exit and no seam. The span of each call already records the code of an error, so a conflict shows there as `already_exists` or `failed_precondition`. The change stores nothing new, so it needs no migration. It builds no planned part of the architecture.

## Risks / Trade-offs

- [A formatter or a sync tool writes the same layout file again with other bytes] → The next change is refused once, the client gets the new version, and the second try lands. That is better than a lost edit.
- [The user repeats a refused change by habit, and replaces a layout by accident] → The warning names the layout and says what the repeat does. Another change in between ends it.
- [An error in the count of the calls holds the configuration for good] → Each call of the core gives exactly one input, also after the time limit, and a panic of a call ends the client. The property test of I4 runs random orders.
- [One more call for the configuration after each save] → The call goes over a local socket, and only after a save.
- [Two clients from two builds] → One binary holds both sides. The proposal names the old client on a new server.

## Requirement map

| Requirement | Decision |
|---|---|
| Each layout has a version | D1, D2 |
| A save names the version that it started from | D1, D2, D3, D5 |
| An edit starts from the file | D4 |
| An edit replaces another layout only on request | D2, D4 |
| SaveLayout writes a layout file | D2, D3 |
| EditLayout refuses what it cannot save | D4 |
| A change of an older layout is not saved | D6, D7 |
| A new layout with a taken name waits for a confirmation | D3, D7 |
| The same save again replaces the layout | D8 |
| A choice that fails changes nothing on the screen | D7 |
| The saves of one client go in their order | D6, D7 |
| Each finished change saves the layout | D6, D7 |
| A failed save puts the layout of the server back | D6, D7 |
| The layout commands choose and name a layout | D7, D8 |
| No configuration applies while a save runs | D9 |

## Reuse

- The version: `digest` in `crates/mu-server/src/store.rs`.
- The type `LayoutVersion` of the client: the form of `StoreHash` in `crates/mu-client/src/config.rs`.
- The read before the write: `resolved` in `crates/mu-server/src/write.rs`, and the check of a file by `layout_state` in `crates/mu-server/src/store.rs`.
- The detail of the error: `ErrorDetail::from_message` and `ConnectError::with_detail` of `connectrpc`, and `base64`, which `crates/mu-tui/Cargo.toml` already names.
- The queue of the writes: `crates/mu-model/src/state/layout_writes.rs` (new), beside `crates/mu-model/src/state/layout_set.rs`.
- The flag `--replace`: `EditArgs` in `crates/mu-cli/src/layout_verb.rs`.
- The tests of the core: the helper `Rig` in `crates/mu-model/tests/support/mod.rs`, the random inputs of `crates/mu-model/tests/changes.rs`, and the file `crates/mu-model/tests/layout_writes.rs` (new).
- The tests of the server: `crates/mu-server/tests/store.rs` and `crates/mu-cli/tests/layout.rs`. The tests of the running client: `after_save` in `crates/mu-cli/tests/client.rs`.

## Invariants

- I1: A layout file that exists changes only by a write that names its present version. Enforced: `crates/mu-server/src/store.rs`. Test: `a_save_with_no_version_replaces_nothing`.
- I2: Of two saves from one version with two contents, exactly one lands. Enforced: `crates/mu-server/src/store.rs`. Test: `two_saves_at_the_same_time`.
- I3: A client has at most one write of a layout out, and its writes go out in the order of the user. Enforced: `crates/mu-model/src/state/layout_writes.rs`. Test: `the_layout_writes_go_one_after_the_other`.
- I4: No configuration applies while a write runs or waits, and the core asks for one after the last write ends. Enforced: `crates/mu-model/src/state/layout_writes.rs`. Test: `no_configuration_applies_while_a_write_is_out`.
- I5: A save that the server refuses for its version writes no file. Enforced: `crates/mu-server/src/store.rs`. Test: `a_refused_version_leaves_the_device_file`.
- I6: A save that lands replaces only the content that its change started from, or the content that a warning named. Enforced: `crates/mu-model/src/state/layout_writes.rs`. Test: `each_save_names_the_version_of_its_content`.
- I7: The interface of the core still holds only owned values. Enforced: `crates/mu-cli/tests/source_rules.rs`. Test: `the_interface_of_mu_model_holds_owned_values`.

## Not covered

- A hand edit in the moment between the read of the server and its rename. No lock stops an editor. The moment is as short as one write of a small file.
- A save with no answer in 30 seconds. The server can still do it later. The next configuration then shows it, and the warning already says that the server can have the change or not.
- A save of a new layout that writes the layout file and then fails on the device file. The warning says that the layout file is written. The same change again finds that file and asks for the confirmation, although the client wrote it. The confirmation then lands the change. `mu layout` needs `--replace` in the same case.
- `UseLayout` for a file that the server did not reload. It is refused as an unknown layout, as today.
- Two clients with one device name that both choose a layout. The last choice wins.
- A line number in `mu layout insert`, `edit` and `delete` after a change of the plan by another person. The owner decided it, and the guide names the way with an id.
- An edit of the layout that starts in the moment between a save and its configuration. The configuration ends it, as today.
- A client that closes while a write waits. The waiting writes are lost. Today a write that is out can be lost in the same way.
- A client from before this change on a new server. It can make a new layout, and each save over a file is refused with the text of the server.
