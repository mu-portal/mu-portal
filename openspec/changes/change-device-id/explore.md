---
name: change-device-id
mode: full
status: adopted
recall: done
---
# Exploration: change-device-id

## Problem

Question: How does each device get an id from the server that never changes, and how does a person give a device a new name with no loss of its settings, its record and its read positions?

Why: The decision Surfaces says that stored data points to a device by its id. A device has only a name or a key today, so a rename is impossible and the surfaces (#751) have nothing to point to. Issue #906 tracks the work.

If nothing is done: #751 and then #449 cannot start. A person who wants another name for a device loses its record and must move its layer file by hand.

- K1: A device gets its id from the server: a paired device at its pairing, and a client on the host at the first use of its name. (issue #906, Ask 1)
- K2: The id is a ULID, written as 26 characters in upper case. A person sees it only in `--json` output, and no command takes it. (Sean, 2026-12-26, decisions/ids-and-names.md)
- K3: The presence file and the device file name a device by its id. Each change ships a migration with `rusqlite_migration`, a copy first, and a test with an old file. (issue #906, Ask 3; contributing/stored-data.md)
- K4: A presence record never expires. The migration keeps each record. (Sean, 2026-12-23, engram 2xweg14rp0)
- K5: A client reads its server URL and its device name from flags and the environment only, and keeps no local file for them. (engram 0fzj45d1v6, decisions/configuration-ownership.md)
- K6: The change must allow #751: two fields hold the id of the device and the id of the surface, and a person sees `device#surface`. (issue #906)
- K7: Only the host of the server pairs or removes a device. (Sean, 2026-12-16, engram 3e5pmvsepk)
- K8: Read a column by its name. (rule nqxggcyg05)

## Parts

- The id: when a device gets it, and which file holds it.
- The two migrations: the device file and the presence file.
- The rename: the verb, the call, the layer file, and a client that still sends the old name.
- The two names of a paired device.
- The API and the `--json` output.
- The pages and the glossary.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | The presence file is in format 2. Its key of a record and of a position is `(kind, key)`: `host` and the device name, `paired` and the hex hash of the key, `person` and an empty text. | crates/mu-server/src/presence/store.rs:51, crates/mu-server/src/presence/store.rs:395 |
| F2 | The device file is in format 1. Its key of a device is the hash of the key, and the name is unique among the paired devices only. A client on the host has no row. | crates/mu-server/src/devices/store.rs:15 |
| F3 | The device file exists only after the first pairing. The presence file exists after the first report. | openspec/specs/device-pairing/spec.md:227, openspec/specs/device-presence/spec.md:150 |
| F4 | `device_of` reads each column by its name. This open point of the issue is done already. | crates/mu-server/src/devices/store.rs:259 |
| F5 | A client takes its device name from `--device`, then `MU_DEVICE`, then the host name. The server cannot tell from a request which of the three it was. | crates/mu-cli/src/bootstrap.rs:179, crates/mu-proto/proto/mu/v1/portal.proto:412 |
| F6 | A paired device sends its own device name in GetClientConfig, SaveLayout, UseLayout and EditLayout, and the server uses that name for the layer. Only the presence takes the device from the connection. | crates/mu-server/src/service.rs:1439, crates/mu-server/src/service.rs:1768, crates/mu-server/src/presence/api.rs:102 |
| F7 | The guide Layouts tells a person to run a second terminal client with `--device side`, so that it gets a layer and a layout of its own. | docs/src/content/docs/guides/layouts.md:438 |
| F8 | A paired device and a client on the host can have the same name. They have two records and share one layer file. `revoke` acts only on the paired one and `forget` only on the one on the host. | openspec/specs/device-presence/spec.md:64, openspec/specs/device-pairing/spec.md:313 |
| F9 | The configuration names a device only by the path `clients/devices/<name>.toml`. A layout that a client made from a built-in one has the name `<device>` or `<device>.<game>.<character>`, but it is a layout with a name of its own. | crates/mu-server/src/store.rs:363, crates/mu-config/src/world_name.rs:431 |
| F10 | A pairing with a name that another key has is refused, and `mu join` offers another name. The same key keeps its record and takes the new name. | openspec/specs/device-pairing/spec.md:144, openspec/specs/device-presence/spec.md:69 |
| F11 | A revoke removes the row, the record and the copies, and it leaves the layer file `clients/devices/<name>.toml`. | crates/mu-server/src/devices/registry.rs:225, crates/mu-server/src/devices/api.rs:150 |
| F12 | At the start, the server drops the record of a paired device that the device file does not hold. If it cannot read the device file, it drops none. | openspec/specs/device-presence/spec.md:203 |
| F13 | A rename of a world refuses a connected world, because the engine holds the world by its name. The presence state holds a device by a key in memory, and no engine holds it. | crates/mu-server/src/store/rename.rs:148, crates/mu-server/src/presence.rs:35 |
| F14 | `mu device list` has no `--json`. `mu world list --json` prints one array of objects. | crates/mu-cli/src/device_verb.rs:36, crates/mu-cli/src/world.rs:172 |
| F15 | The client core holds the device name from its start and builds the name of a new layout from it. | crates/mu-model/src/state.rs:124, crates/mu-model/src/layouts.rs:178 |

## Assumptions

<!-- A1, A2. The status is open, tested, accepted or broken. The memory is the id of the engram record, or none: <reason> -->

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A person does not need to find the settings file of a device by its file name. | A person edits a wrong file or finds none. | accepted | The operator chose the id after the cost of an unreadable name was stated. mu device edit opens the file. | none: the proposal and the decision page will hold it |
| A2 | A client on the server socket runs on the host. | A client behind a forwarded socket counts as the host. | accepted | The operator stated it. The case of a forwarded socket was named to the operator. | none: the glossary will hold it |
| A3 | No user needs the old records of the devices. | A person loses the last use and the current world of each device until its next report. | accepted | The operator is the only user and said yes to the loss. | none: it concerns one migration |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | What picks the settings file of a device? | Its id: clients/devices/<id>.toml. A rename moves no file. | operator | yes | yes | yes |
| C2 | Which device is a client on the server socket? | The host. All clients on the socket are surfaces of that one device, and no client sends a device name. | operator | yes | yes | yes |
| C3 | What happens to a second terminal with settings of its own (--device side) before the surfaces exist? | The gap is accepted: --device and MU_DEVICE go, and #751 follows directly after #906. | operator | no | yes | yes |
| C4 | What happens to the settings files that exist? | They stay in place, and the server does not use them. A notice names the new path of the file of a device. The person moves the file one time. No step of mu migrate moves it. | operator | yes | yes | yes |
| C5 | How does a person manage devices? | With list, show, edit, get, set and rename in the CLI, and with the same operations in the client later. Pairing in the client comes later too. | operator | no | yes | yes |
| C6 | Does mu keep code for old device names or old forms? | No lasting code. The project has one user today, so no alias of an old name is kept. | operator | no | no | yes |
| C7 | What does the presence migration keep? | The read positions of the person. It drops the old records of the devices. This replaces K4 for this migration. Until #751 the server keeps one record for each device, by its id. | operator | yes | yes | yes |
| C8 | Can two devices have the same name? | No. A pairing and a rename refuse a name that another device has, the host included. | operator | yes | yes | yes |
| C9 | What does this change leave out? | get, set and unset (#1162), devices in the client (#1163), pairing in the client and a new key for a device that exists (#1164). | operator | no | yes | yes |
| C10 | Who can revoke a device? | The host and each paired device with the scope owner, because a server can run only on a remote machine or in a container. This replaces K7 for a revoke. | operator | yes | yes | yes |
| C11 | Where does --device stay? | In mu join, for the name at the pairing, and in mu config show, for the device to look at. mu client --device and MU_DEVICE go. | operator | no | yes | yes |
| C12 | What does a revoke do with the settings file? | It deletes the file, and the verb says so before it asks for the confirmation. | operator | yes | yes | yes |
| C13 | Can a person rename a device while its client runs? | Yes. No connection closes, and the client gets the new name at once. A layout that has the old name in its own name keeps it. | operator | no | yes | yes |
| C14 | Can a device revoke itself? | No. So nobody removes the last owner device of a remote server by mistake. | operator | no | yes | yes |
| C15 | When does the host become a device? | When a client first runs on it. A server in a container then lists no device that nobody uses. | operator | no | yes | yes |
| C16 | Does this change ask for a second factor? | No. #1165 decides that, with device keys first and a one-time code second. | operator | no | yes | yes |
| C17 | Which name does the host get when a paired device has the host name? | The host name with -2, or the next free number. A person can rename it. | agent | no | yes | yes |
| C18 | What does mu config show print with no --device, and with an unknown name? | The settings of the device of the caller. For an unknown name, the shared settings and one line on stderr. | agent | no | yes | yes |
| C19 | What does a client on the host get when the server cannot read the device file? | The shared settings, and the server logs one warning. | agent | no | yes | yes |
| C20 | Which device does mu layout use change? | The device of the caller. The flag --device goes. | agent | no | yes | yes |
| C21 | Which file holds the id and the name of the host? | The device file. The first client on the host makes it, if no pairing did. A host alone does not start iroh. | agent | no | no | yes |

## Options

<!-- Two rows or more for each choice with hard: yes. One of them does not take for granted what the others do. depends on holds assumption ids, or none -->

| choice | option | depends on | source |
|---|---|---|---|
| C1 | The file has the id of the device. A rename changes one name and no file. About 50 requirements in 11 specs get a new text one time. | A1 | the operator, asked twice, the second time with this cost |
| C1 | The file has the name of the device. A rename also moves the file, and the server repairs a rename that stopped between the two steps. | none | crates/mu-server/src/store/rename.rs |
| C2 | The socket means the host, and no client sends a name. | A2 | the operator |
| C2 | The client keeps its id in a local file and sends it. | none | the conversation |
| C2 | The server remembers old names, and the client sends a name. | none | the conversation |
| C4 | A notice names the new path, and the person moves the file. | A1 | the operator |
| C4 | A step of mu migrate moves the file. It needs a second kind of step and of restore, which stay for good. | A1 | crates/mu-server/src/migrate.rs |
| C7 | Keep the read positions of the person, and drop the records of the devices. | A3 | the operator |
| C7 | Merge the records of the host names into one record of the host. | none | the conversation |
| C8 | Each name belongs to one device. | none | the operator |
| C8 | A paired device and the host can share a name, and a flag picks one. | none | openspec/specs/device-pairing/spec.md:313 |
| C10 | Each device with the scope owner can revoke another device. | none | the operator |
| C10 | Only the host can revoke. A server with no shell on its host then has no revoke. | none | decisions/pairing.md |
| C12 | The revoke deletes the settings file. | A1 | the operator |
| C12 | The file stays, and nothing uses it again. | none | crates/mu-server/src/devices/registry.rs:225 |

## Stored names

<!-- N1, N2. Each thing whose name or key is stored, and what happens for each event. "not supported: <reason>" is an answer -->

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The id of a device, in the device file, the presence file and the file name of its settings | It stays | It stays | A copied key file of a device is the same device | not supported: no command merges two devices | A device that pairs with a new key gets a new id |
| N2 | The name of a device, in the device file only | The one row changes | not supported: a device does not move to another server | A name in use is refused | not supported: no command merges two devices | A revoked name is free, and the new device has another id |

## Prior art

<!-- P1, P2. The verdict is adopt, wrap, borrow, build or not-searched. A source is an https link that was opened -->

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | An id that never changes, a migration of a SQLite file, and an edit of a TOML file that keeps comments | not-searched |  |  | The repository has all three: ulid, rusqlite_migration and the TOML edit of UseLayout. The change adds no dependency and no new pattern. |

## Walkthrough

<!-- One real session of use from its first command, as a list, with each visible thing -->

- The person starts `mu client` on the machine `desk`. The server makes the host a device with an id and the name `desk`.
- `mu device list` shows `desk` with the scope owner and as attached.
- `mu device edit desk` opens the settings of the host in the editor. The person writes `echo = "hide"` and saves. The client uses it at once.
- `mu device rename desk attic` prints `desk: renamed to attic`. The client stays connected, and the settings stay.
- The person pairs a laptop with `mu pair` and `mu join`. The name `attic` is refused for it, because the host has it, so it becomes `laptop`.
- On the laptop, `mu device show attic` prints the name, the scope, the last use and the settings of the host.
- On the laptop, `mu device revoke laptop` is refused, because it is the device itself. On the host, the same verb names the settings that it deletes, asks, and removes the device.

## Risks

<!-- R1, R2. The outcome is tested, designed-out or accepted -->

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A stolen owner device revokes the other devices. | accepted | The operator chose C10. A shell on the host pairs again, and #1165 decides a second factor. |
| R2 | Another lane changes client-layout or layout-editing at the same time. | accepted | On 2026-12-30 no open pull request changes these specs. A merge of origin/main before each push shows a conflict. |
| R3 | Two terminals on the host share one layout until #751. | accepted | The operator accepted the gap in C3. |

## Attack

<!-- The session attacks its own record. looked at names the rows and files that you read for the check. found is none, or ids of ## Objections -->

| check | looked at | found |
|---|---|---|
| premise | C1, C2, C8, A1, A2, N1, N2, crates/mu-server/src/access.rs | O1 |
| old-data | C4, C7, crates/mu-server/src/migrate.rs, crates/mu-server/src/presence/store.rs | O3 |
| evidence | A1 to A3, R1 to R3, and the answers of the operator to C1 to C16 | none |
| cells | C1 to C21 | none |
| undecided | Walkthrough, Parts, R1 to R3, crates/mu-server/src/devices/registry.rs | O2 |
| unasked | Problem, C5, C9, #906 | none |
| prior-art | P1, Cargo.toml | none |
| contradiction | K1 to K8 against C1 to C21. C7 replaces K4 and C10 replaces K7, as their rows say. C2 replaces K1 for a client on the host. | none |

## Objections

<!-- O1, O2. What the attack found. A point that a builder can settle alone is no objection. against is a row id. The answer is fixed, refuted or accepted. shown is yes or no -->

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C8 | A paired device can have the host name before the host is a device, so the host gets no name. | fixed | C17 gives a free name. | yes |
| O2 | C2 | A server that cannot read its device file has no id for the host, so the client on the host cannot start. | fixed | C19 gives the shared settings. | yes |
| O3 | C4 | A step of mu migrate reads one file and does not know the devices, so it cannot find the id. | fixed | C4 has no step. The operator accepted a notice and one move by hand. | yes |

## Not yet specified

<!-- What is still open, as a list. None. when nothing is -->
None.

