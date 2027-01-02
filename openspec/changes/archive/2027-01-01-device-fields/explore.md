---
name: device-fields
mode: short
status: adopted
recall: done
---
# Exploration: device-fields

## Problem

Question: How does a person or a program read, set and remove one setting of a device, without opening its whole settings file?

Why: `mu device edit` opens the whole file in an editor. So a script cannot change one setting, and a person must know the TOML form.

If nothing is done: each change of one setting goes through the editor, and a later client has no call for one setting.

- K1: The name of a device changes only with `mu device rename`.
- K2: The server checks the result before it writes, and it keeps the comments and the other fields.
- K3: `mu config show` stays as it is.

## Assumptions

| id | assumption | if false | status | evidence | memory |
|---|---|---|---|---|---|
| A1 | `mu config show` already prints a path for each setting, such as `seen.idle-minutes` and `theme.<part>.<field>`, so the verbs need no new names | the verbs need names of their own | tested | `FIELD_PATHS` and `keyed_path` in `crates/mu-config/src/layer.rs`, `KeyContext::path` in `entries.rs`, `render` in `config_verb.rs` | none: the code holds it |
| A2 | The server can change one field and keep each other line | the change needs an editor of TOML | tested | `edit_field` in `crates/mu-server/src/write.rs` does it for one or two path parts and for text values only. `theme` and `keys.modal` need three parts, and the other fields need booleans, numbers and lists | none: the code holds it |
| A3 | Each list field holds only fixed names with no comma | a list with commas is ambiguous | tested | `Segment` and the editor counts are closed sets of names | none: the code holds it |
| A4 | The server does not know the OS of a device | `get` could choose the OS layer by itself | tested | the device record holds no OS, and `mu config show` takes `--os` | none: the code holds it |

## Choices

| id | question | answer | decided | hard | notice | shown |
|---|---|---|---|---|---|---|
| C1 | How does a person type a field and a value? | The path that `mu config show` prints, and a value with no TOML quotes. A list takes commas, such as `world,state` | operator | no | yes | yes |
| C2 | What does `get` print? | Only the value, in the form that `set` takes. `--json` adds the source. `--os` and `--kind` have the defaults of `mu config show` | operator | no | yes | yes |
| C3 | What do `set` and `unset` print? | `<name>: saved`, or `<name>: not changed` with exit status 0. `set` names each surface of the device that has its own value, and it refuses a layout that does not exist | operator | no | yes | yes |
| C4 | Does `mu surface` get the three verbs? | Yes, in this change | operator | no | yes | yes |

## Triggers

| trigger | answer | reason |
|---|---|---|
| stores | no | the settings file keeps its format and its field names |
| adds | no | the repository uses `toml_edit` already |
| hard | no | the verbs and the calls are new, and no stored data depends on them |
| visible | yes | the operator types these verbs |
| breaks | no | no verb and no call changes |

## Walkthrough

The server runs on the host `desk`. The device `laptop` is paired and has the surface `chat`. `clients/global.toml` holds `echo = "show"`.

1. `mu device get laptop echo` prints `show`.
2. `mu device set laptop echo hide` prints `laptop: saved`. A client that runs on `laptop` hides the echo lines with no restart.
3. `mu device get laptop echo --json` prints an object with the field, the value `hide` and the source, which is the settings file of `laptop`.
4. `mu device set laptop echo hide` again prints `laptop: not changed`.
5. `mu surface set laptop#chat statusline.left world,state` prints `laptop#chat: saved`.
6. `mu device set laptop statusline.left world` prints `laptop: saved` and `chat keeps its own statusline.left`.
7. `mu device set laptop echo loud` fails, names `echo`, and writes nothing.
8. `mu device unset laptop echo` prints `laptop: saved`, and `mu device get laptop echo` prints `show` again.
9. `mu device get laptop keys.ctrl+y` for a key that no layer binds prints nothing to stdout and exits with status 1.

## Attack

| check | looked at | found |
|---|---|---|
| premise | A1 to A4, `KeySequence::parse` in crates/mu-config/src/key.rs | O1 |
| old-data | `edit_field`, `remove_line` and `set_text` in crates/mu-server/src/write.rs | O2, O3 |
| evidence | C1 to C4 and the yes of the operator on 2027-01-01 | none |
| cells | C1 to C4 | none |
| undecided | The walkthrough, and `render` in crates/mu-cli/src/config_verb.rs | O4 |
| unasked | C4 and the part "Not in this change" of issue 1162 | none |
| prior-art | No search, because the trigger adds is no | none |
| contradiction | K2 and C3 | none |

## Objections

| id | against | claim | answer | evidence | shown |
|---|---|---|---|---|---|
| O1 | C1 | One key can have two spellings, such as `ctrl+.` and `ctrl+period`. A `set` by text writes a second entry, and the check of the layer then refuses it | fixed | The verbs find a binding by the key that its name parses to, and keep the spelling in the file | yes |
| O2 | K2 | `edit_field` puts a new value in the place of the old one, so a comment at the end of that line goes | fixed | `set` keeps the spaces and the comment around the value, as `set_text` does | yes |
| O3 | K2 | `edit_field` removes an entry with the comment lines above it, and an empty table with its header | fixed | `unset` keeps the comment lines and the header, as `remove_line` does | yes |
| O4 | C2 | No choice says what `get` does for a field that no layer sets, such as a key with no binding | fixed | It prints nothing to stdout, says so on stderr and exits with status 1. The table of requirements shows it to the operator | yes |

## Not yet specified

None.
