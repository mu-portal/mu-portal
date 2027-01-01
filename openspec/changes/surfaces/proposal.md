# Proposal: surfaces

This change is tracked by issue #751.

## Why

Two terminals on one device show the same layout today, because a layout belongs to the device. A person who wants the conversation in one terminal and the channels in another one needs a second device. Also, no client knows after a restart which world it showed last. The decision page "Surfaces" says that a surface, and not a device, owns a layout and a current world. This change builds that for the terminal client.

## What Changes

- `mu client` runs the surface `default` of its device, and `mu client --surface <name>` runs another one. The first start with a name makes the surface.
- Each surface has an id from the system, a name, settings and a last current world. A rename changes only the name.
- **BREAKING** A surface runs in one client at a time. A second `mu client` on one device ends with an error that names `--surface`.
- **BREAKING** `/layout-use`, `/layout-save`, `/layout-use-world`, `/layout-forget`, `layout-next` and each save of a layout write their choice to the settings of the surface, and not to the settings of the device.
- The settings of a surface are a new last layer of the client configuration, in `clients/surfaces/<id of the device>/<id of the surface>.toml`.
- A client starts with the last current world of its surface.
- `mu surface list`, `show`, `rename`, `edit` and `remove` manage the surfaces. `<surface>` names one of this device, and `<device>#<surface>` one of another device.
- `mu layout use`, `mu layout forget`, the verbs that change a built-in layout, and `mu config show` take `--surface <name>`.
- `WatchPresence` gives the surfaces of each device.
- The device file moves to the format 3, and the presence file to the format 4. Both moves keep the data.

## Not in this change

- Commands inside the client that list, rename or remove a surface.
- `mu surface get`, `set` and `unset`. Issue #1162 brings these verbs for the settings of a device.
- A surface with no name, such as a second window of an app. It comes with the Mac app.
- The input focus of a surface. It needs the id of a block, issue #907.
- The world tabs of one surface, issue #449.
- One surface that shows another one, or that controls it.
- A pairing or a scope for one surface. A key and a scope belong to the device.

## Choices that the owner notices

- The name `default` is the surface of `mu client`. It can be renamed or removed, and the next `mu client` makes a new one.
- A start with a new name shows the notice `new surface chat`. So a typing mistake in a name makes a surface, and `mu surface remove` removes it.
- The text of the error is `the surface default is in use on this device. Start another one with mu client --surface <name>`.
- After a lost network, a paired device can wait about 15 seconds until its surface is free, because the server notices the loss only then.
- A client that comes back after a lost connection and finds its surface in use ends. Its unsent text stays as a draft.
- A name has 1 to 64 characters from `a` to `z`, `0` to `9`, `-`, `_` and `.`, as the name of a device.
- The layout that a device has today stays in the settings of the device. Each surface shows it until the person chooses another one there.
- A layout made from a built-in one has the name of the device for `default`, and `<device>-<surface>` for another surface.
- Two surfaces with one layout file both show a change of that file. `/layout-save <name>` gives a surface a layout of its own.
- `mu layout use` in a shell acts on the device. It prints each surface that keeps its own layout.
- `/layout-forget` cannot remove an entry of the device. Its notice names `mu layout forget --world <world>`.
- `mu surface remove` asks one question, and it refuses a surface that runs. The read positions stay, because they belong to the person.
- The verbs `mu surface` need the scope `owner`, as the verbs `mu device` do.
- A device with the scope `read` has no surfaces. Its `mu client` runs any number of times, with the settings of the device.
- A server of this build refuses the reports of a client of an older build. Its error says that the client and the server can be different builds.
- Untested: a server that another program kills between the write of the settings file and the end of the remove. A file that stays gets a notice at the next start.

## Where the change differs from the convention of the field

- tmux and screen let several terminals show one session. Here a second start of a surface fails, because the owner wants different screens and not one screen two times.
- `tmux new-session` with no name makes a new session each time. Here a start with no name always takes `default`, so that a restart brings the same screen back.
- `tmux new-session -A -s <name>` makes the session or takes the one that exists. `mu client --surface <name>` does the same with no flag.

## Documentation pages

- Glossary: the entry of the surface, of the device and of a client layer.
- Decision pages: Surfaces, Ids and names, Presence, Configuration ownership, Command names.
- Guides: Devices, Layouts, Client. The guide Layouts loses the sentence that a second screen must be another device.
- Command reference: `mu surface` and its verbs, and the flag `--surface`.
- Contributing: Stored data, for the new directory and the two formats.
- Architecture: the pages that name the owner of a layout, and the model of the target.
- The context of `openspec/config.yaml` already says that a surface is one running terminal client. Its text stays.

The dictionary of the commands in code gets no new word, because it holds the commands inside the client, and this change adds none. The decision page Command names gets the noun `surface` for `mu surface`.

## Capabilities

### New Capabilities

- `surfaces`: the surfaces of a device, how a client starts one, what it keeps, and the verbs `mu surface`.

### Modified Capabilities

- `api-access`: the scopes of the new calls.
- `client-bootstrap`: the client names its surface.
- `client-layout`: the source of a choice of the client.
- `client-model`: `layout-use` and `layout-next` set the layout of the surface.
- `config-store`: the layer of a surface, and the calls that write it.
- `device-management`: the settings of a surface come after the ones of the device, and the new formats.
- `device-presence`: the new format and the surfaces.
- `editor-drafts`: two clients of one machine are two surfaces.
- `entry-view`: the help text of `layout-use` names the surface.
- `layout-editing`: each layout command writes to the surface.
- `server-process`: two clients that start at the same time are two surfaces.
- `telemetry`: no name of a surface leaves the machine.

## Impact

- Code: `mu-proto` (the schema), `mu-config` (the name and the layer), `mu-server` (devices, presence, store, service, access policy), `mu-client` (the start and the reports), `mu-model` (the world at the start and the layout commands), `mu-tui` (none beyond texts), `mu-cli` (the flag and the verbs).
- Stored data: the device file, the presence file and the directory `clients/surfaces`. Each move of a file keeps a copy of the old one.
- No new dependency.
