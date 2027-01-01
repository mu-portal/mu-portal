---
name: surfaces
mode: full
status: adopted
recall: done
---
# Exploration: surfaces

## Problem

Question: How does the server know each window of a device as a surface with its own layout and its own current world? The issue is #751.

Why: Two terminals on one device share one layout, because the choice of a layout is stored for the device. The presence also shows only one current world for the device.

If nothing is done: A second screen with other streams must be another device, and #449 has no place for the world tabs of one surface.

- K1: An id comes from the system and never changes. A name can change. (decisions/ids-and-names.md)
- K2: Stored data and the API hold the id of the device and the id of the surface as two fields. (#751)
- K3: A surface with a name lasts. A surface with no name goes when the person closes it. (decisions/surfaces.md)
- K4: The read positions belong to the person and never go with a surface. (decisions/presence.md)
- K5: A later change must be able to list and control the surfaces of another device. (#751)
- K6: Only the server writes the configuration. (decisions/configuration-ownership.md)

## Parts

- The names and the ids: the device file holds the surfaces of each device.
- The start: `mu client` opens `default`, and `--surface <name>` opens another one.
- The settings: a client layer for one surface, after the layer of the device.
- The presence: the last use and the current world of each surface, and which one runs.
- The verbs `mu surface list`, `show`, `rename`, `edit` and `remove`.
- The layout commands of the client write to the settings of the surface.
- The pages: glossary, Surfaces, Devices, Layouts, the client configuration, Presence, Stored data.

## Facts

<!-- F1, F2. The source is a path, a command or a link -->

| id | fact | source |
|---|---|---|
| F1 | `/layout-use` writes the layout to the settings of the device, so each client on that device changes | crates/mu-server/src/store.rs, `use_layout`; docs guides/layouts.md |
| F2 | The guide says that a second screen with other streams must be another device | docs/src/content/docs/guides/layouts.md, line 438 |
| F3 | The presence keeps one record for each device, and in memory one entry for each open call of a client | crates/mu-server/src/presence.rs, `Record` and `Client` |
| F4 | The presence file is in format 3 and names a device by its id | crates/mu-server/src/presence/store.rs |
| F5 | A terminal client keeps no file of its own except the drafts | docs/src/content/docs/contributing/stored-data.md |
| F6 | `ClientArgs` has only `--server` | crates/mu-cli/src/client.rs |
| F8 | At its start, the current world of a client is the first world of the list | crates/mu-model/src/state/session.rs, `next_shown` |
| F9 | A client with the scope `read` can call only the `ViewService`. It cannot report its presence or write a layout | crates/mu-server/src/access/policy.cedar |
| F10 | A change of a built-in layout makes a new layout with the name of the device, and the settings of the device then name it | docs/src/content/docs/guides/client.md, line 626 |
| F11 | Each layout is one file that every client can use, so an edit of it changes each client that shows it | docs/src/content/docs/guides/layouts.md |
| F12 | A client is attached while its call `ReportPresence` is open, and the server keeps that in memory only | crates/mu-server/src/presence.rs, `Attached` |
| F7 | The owner set the model of a surface on 2026-12-26 | engram j0qmtktww5 |

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | A person starts each lasting terminal client with a name, or uses `default` | A second plain `mu client` fails and the person must type a name | accepted | The operator gave the example with three names and a failing fourth start on 2026-12-31 | none: the choice C1 of the change records it |
| A2 | The end of the call `ReportPresence` tells the server that a client is gone | A dead client keeps its surface in use | tested | F12 and the spec device-presence, requirement "A device is attached while a client reports" | none: the spec holds it |
| A3 | A ULID that the server makes is unique | Two surfaces share one record | tested | decisions/ids-and-names.md, "The form of an id"; the devices use the same form | none: the page holds it |

## Choices

<!-- C1, C2. A thing that the change leaves out is a choice too. decided is operator or agent. hard (hard to undo), notice (the operator notices it in use) and shown (the operator saw it) are yes or no -->

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | Which surface does `mu client` with no name open? | The surface `default` of the device. It has an id, settings and a last current world, like each other surface. So each terminal client has a name | operator | yes | yes | yes |
| C2 | How does a person start another surface? | `mu client --surface <name>`. The first use of a name makes the surface, and a notice says so. A later start with the name gets the same surface | operator | no | yes | yes |
| C3 | What happens at a second start of a surface that runs, `default` included? | It fails and says that the surface is in use. Clients with different names run at the same time on one device | operator | no | yes | yes |
| C4 | Where does `/layout-use` write? | Always to the settings of the surface that runs it. The settings of the device hold what its surfaces share. `mu layout use` in a shell still writes to the device | operator | yes | yes | yes |
| C5 | What does a surface restore at its next start? | Its layout and its current world. If the world is gone, the first world. The block with the input focus waits for #907 | operator | no | yes | yes |
| C6 | Which verbs? | `mu surface list`, `show`, `rename`, `edit` and `remove`. `desk` is a surface of this device, `laptop#desk` one of another device. A remove fails while the surface runs. The commands inside the client come later | operator | no | yes | yes |
| C7 | Where are the settings of a surface? | `clients/surfaces/<id of the device>/<id of the surface>.toml`. A revoke deletes the directory of the device | operator | yes | no | yes |
| C8 | Where are the id and the name of a surface? | In the device file. The last use and the current world are in the presence file. Both files get a migration | operator | yes | no | yes |
| C9 | Does this change build surfaces with no name? | No. They wait for the windows of the Mac app | operator | no | no | yes |
| C10 | What happens if two surfaces use one layout file and one of them changes it? | Both show the change, as today. `/layout-save <name>` gives a surface a layout of its own | operator | no | yes | yes |
| C11 | Which name does a new layout get that comes from a built-in layout? | `<device>` for the surface `default`, and `<device>-<surface>` for each other surface | operator | no | yes | yes |
| C12 | What if a client comes back after a lost connection and another client took its surface? | The client that comes back ends with the message that the surface is in use. Its unsent text stays as a draft | operator | no | yes | yes |
| C13 | What does a device with the scope `read` get? | No surfaces. `mu client` works with the settings of the device, any number of times. `--surface` fails and names the scope | operator | no | yes | yes |
| C14 | Does a rename or a remove also work for `default`? | Yes. The next `mu client` with no name then makes a new `default` | agent | no | yes | yes |
| C15 | What do `/layout-use-world` and `/layout-forget` change? | The settings of the surface, as `/layout-use` does | agent | no | yes | yes |
| C16 | What do the layout verbs of a shell change? | With `--surface <name>`, the settings of that surface. Without it, the settings of the device as today, and the verb prints which surfaces keep a layout of their own. `mu layout forget`, `mu config show` and the verbs that edit a built-in layout take the flag too | operator | no | yes | yes |

## Options

| choice | option | depends on | source |
|---|---|---|---|
| C1 | `mu client` opens `default` (chosen) | A1 | the operator, 2026-12-31 |
| C1 | `mu client` opens a surface with no name that uses the settings of the device | none | decisions/surfaces.md |
| C1 | `mu client` opens the surface that was used last | A2 | the session, 2026-12-31 |
| C4 | The layout commands write to the surface (chosen) | A1 | the operator, 2026-12-31 |
| C4 | The layout commands write to the device, and only an edit by hand changes a surface | none | F1 |
| C7 | A file for each surface under the id of its device (chosen) | A3 | the operator, 2026-12-31 |
| C7 | A table `[surfaces.<name>]` in the settings of the device | none | the form of `[world-layouts]` |
| C8 | The names in the device file (chosen) | A3 | the operator, 2026-12-31 |
| C8 | The names in the presence file | A2 | F4. A presence file that fails then loses the names |

## Stored names

| id | name | renamed | moved | copied | merged | made again |
|---|---|---|---|---|---|---|
| N1 | The name of a surface, in the device file | Only the name changes | not supported: a surface stays on its device | not supported: no verb copies a surface | not supported: a name belongs to one surface of a device | A new id, with no settings and no last world |
| N2 | The id of a device, in the path of the settings and in both files | The id stays | not supported: an id never changes | not supported: an id never changes | not supported: an id never changes | A revoke deletes the surfaces. A new pairing gets a new id and no surfaces |
| N3 | The id of the current world, in the presence file | The id stays | not supported: a world does not move | not supported: no verb copies a world | not supported: no verb merges worlds | An add with the same name gives the same id. For an id that is gone, the surface shows the first world |
| N4 | The name of a layout, in the settings of a surface | not supported: no verb renames a layout | not supported: no verb moves a layout | `/layout-save` writes a new file, and the settings then name it | not supported: no verb merges layouts | A file with the same name applies again |
| N5 | The name of a world, in `[world-layouts]` of a surface | `mu world rename` writes the new name into this layer too | not supported: a world does not move | not supported: no verb copies a world | not supported: no verb merges worlds | The entry applies again |

## Prior art

| id | problem | verdict | queries | sources | reason |
|---|---|---|---|---|---|
| P1 | Open a named screen, or make it if it does not exist | borrow | terminal multiplexer attach or create named session | https://man.openbsd.org/tmux.1 | `new-session -A` attaches if the name exists and makes it if not. `--surface` does the same |
| P2 | A name that stays in use after a crash | build | named profile or instance lock, stale lock after crash or lost connection | https://man.openbsd.org/tmux.1 | A mark in a file can stay after a crash. The server has the open call of each client, so it needs no mark in a file |

## Walkthrough

The device is `laptop`, with the worlds `alpha/aria` and `beta/bryn`.

1. `mu client` opens `default`. It shows the layout that the settings of the device name, and the world `alpha/aria`.
2. In a second terminal, `mu client --surface chat` shows the notice `new surface chat` and the same layout.
3. `/layout-use side` in `chat` changes only `chat`. The first terminal stays as it is.
4. In a third terminal, `mu client` fails: `the surface default is in use on this device. Start another one with mu client --surface <name>`.
5. `mu surface list` prints the two surfaces, both `attached`, with their current worlds.
6. The person switches `chat` to `beta/bryn` and quits. The next `mu client --surface chat` shows `side` and `beta/bryn`, with no notice.
7. `mu surface rename chat pages` renames it. `mu surface remove pages` asks one question and deletes it with its settings.

## Risks

| id | risk | outcome | evidence |
|---|---|---|---|
| R1 | A typing error in `--surface` makes a surface that nobody wants | accepted | The operator accepted C2 with this risk. The notice shows it, and `mu surface remove` deletes it |
| R2 | An old build and a new build of the client and the server | designed-out | A request with no surface gets the text about different builds, as the id of a device does |
| R3 | The migration of the device file or of the presence file loses data | designed-out | Both files have a migration list, a copy before the move and a test with old data (docs contributing/stored-data.md) |
| R4 | A client starts again while the server still holds its old connection | accepted | The operator accepted C3 with the wait of about 15 seconds for a paired device |

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A3, C1, C4, C7, C8, N1 to N5 | none |
| old-data | F1, F4, C4, C15 and the spec layout-editing, requirement "The layout-use-world and layout-forget commands set the layout of one world" | O2 |
| evidence | A1 to A3, R1, R4 and the answers of the operator on 2026-12-31 | none |
| cells | C1 to C16 | none |
| undecided | The walkthrough, the parts, and docs/src/content/docs/guides/layouts.md, "Change a layout from the shell" | O1 |
| unasked | The parts and the asks 1 to 7 of #751 | none |
| prior-art | P1, P2 and https://man.openbsd.org/tmux.1 | none |
| contradiction | C1, C9 and K3 | O3 |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C4 | `mu layout use` in a shell changes nothing on a surface that has its own layout, and nobody tells the person | fixed | C16, with the yes of the operator on 2026-12-31 | yes |
| O2 | C15 | An entry of `[world-layouts]` that an older build wrote is in the settings of the device, so `/layout-forget` in a surface cannot remove it | accepted | The operator accepted it on 2026-12-31. `mu layout forget --world <world>` removes it, and the notice names that verb | yes |
| O3 | C9 | K3 says that a surface with no name goes when the person closes it, and this change builds no such surface | accepted | The operator agreed on 2026-12-31 that it waits for the windows of the Mac app | yes |

## Not yet specified

None.
