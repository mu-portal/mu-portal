# Proposal

## Why

The code of four follow-up issues is merged, but some spec texts of the terminal client do not say what `mu` does. A reader of those specs gets a wrong or incomplete answer. Issue #1129 tracks this change.

## What Changes

- `output-pane`: the requirement about a resize names the time divider at the top of a pane as its exception, and says that a pane goes to the bottom when all rows to the newest line fit. The requirement about time dividers says the same (#898).
- `output-pane`: the scenario of a link that the game sends uses a host under `example.org`, as the rule for stored data asks (#958).
- `layout-editing`: the requirement about the second save of a taken layout name keeps its text, and a new requirement says what a choice and a save do before the warning shows (#647).
- `input-editor`: the scenario title that says Ctrl+R changes nothing says what the scenario shows (#472).
- `input-editor`: the requirement says what Ctrl+U does with a selection. At the start of a line it does nothing, and issue #1139 holds that bug.
- **BREAKING** for the name of a requirement only: "The editing keys follow readline" becomes "The keys that delete and undo follow readline", because OpenSpec cannot rename one scenario. No behavior breaks.

The change closes #898 and #958. It is a part of #647, which keeps the items about the read of the layout file, and a part of #472, which keeps the text in the spec `client-overlay`.

Not in this change:

- A change of behavior.
- The text of #472 in the spec `client-overlay`, because another planned change edits that file.
- A new text for the layout warning. The warning says `Do the same again to replace it` also when the same change once more gives the warning again.
- The time of a notice and the hung stream of #535 and #366.

The owner sees no difference in use: no key, default, limit or refusal changes. The change differs from no convention of the field.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `output-pane`: a resize with a time divider at the top, and the host of a link example.
- `layout-editing`: a choice of a layout between a save and its warning.
- `input-editor`: Ctrl+U with a selection, and the name of one scenario.

## Impact

Spec texts and tests. No change to the code of `mu`, an API or a dependency.
