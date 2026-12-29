//! The step `key-arguments`: each binding of a client layer whose value named an entry of a place
//! or an entry of a tab by its old name gets the new value that `KEY_ARGUMENT_VALUES` gives it.

use mu_config::KEY_ARGUMENT_VALUES;

use super::command_names::{holds_old_value, replace_values};
use super::{FileKind, Step};

/// The step that writes `world-switch <n>` for `world-switch-<n>` with a place from 1 to 9,
/// `pane-tab-next` for `tab-next`, and `pane-tab-send` for `tab-send`.
pub const KEY_ARGUMENTS: Step = Step {
    name: "key-arguments",
    kind: FileKind::ClientLayer,
    find: |file| holds_old_value(file, KEY_ARGUMENT_VALUES),
    apply: |file| replace_values(file, KEY_ARGUMENT_VALUES),
    sample: SAMPLE,
};

/// A layer with a comment, an entry of a place on a key and on a leader sequence, the two old
/// names of the entries of a tab, and a `[world-layouts]` value that is an old value, which the
/// step leaves.
const SAMPLE: &str = r#"# my keys
[keys]
"alt+2" = "world-switch-2" # the second world
"leader g 3" = "world-switch-3"
"f7" = "tab-next"
"f9" = "tab-send"

[world-layouts]
"alpha/aria" = "tab-next"
"#;
