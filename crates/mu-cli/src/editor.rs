//! The editor of the person: it opens a text in a file of its own and gives the changed text.

use std::ffi::{OsStr, OsString};
use std::fs::Permissions;
use std::io::{self, Write as _};
use std::os::unix::fs::PermissionsExt as _;
use std::process::Command;

use tempfile::{NamedTempFile, TempPath};

/// The editor when no variable names one.
const DEFAULT: &str = "vi";

/// A text that the person changed, with its file. The file goes with a drop of this value.
struct Changed {
    text: String,
    file: TempPath,
}

/// The line that says whether the settings of `name` changed.
pub(crate) fn saved_line(name: &str, changed: bool) -> String {
    let what = if changed { "saved" } else { "not changed" };
    format!("{name}: {what}\n")
}

/// Opens `settings`, the settings of `name`, in the editor of the person, and gives a changed text to
/// `save`. Gives the line that says what happened.
///
/// # Errors
///
/// The text of the editor or of `save`. It names the file that keeps a changed text.
pub(crate) async fn edit_settings(
    name: &str,
    settings: Option<&str>,
    save: impl AsyncFnOnce(&str) -> Result<(), String>,
) -> Result<String, String> {
    // The editor of the person takes as long as it takes, and the tasks of the connection go on
    // meanwhile.
    let edited = tokio::task::block_in_place(|| edit(settings.unwrap_or_default()))?;
    let Some(changed) = edited else {
        return Ok(saved_line(name, false));
    };
    match save(&changed.text).await {
        Ok(()) => Ok(saved_line(name, true)),
        Err(error) => Err(kept(changed.file, &error)),
    }
}

/// Opens `text` in the editor of `VISUAL`, then of `EDITOR`, then in `vi`, and waits for its end.
/// Gives none if the person changed nothing.
///
/// # Errors
///
/// The text of a file or an editor that fails. If the person changed the text, the file stays, and
/// the error names it.
fn edit(text: &str) -> Result<Option<Changed>, String> {
    let file = file_of(text).map_err(|error| format!("no file for the editor: {error}"))?;
    let editor = ["VISUAL", "EDITOR"]
        .into_iter()
        .filter_map(std::env::var_os)
        .find(|editor| !editor.is_empty())
        .unwrap_or_else(|| DEFAULT.into());
    let ended = run(&editor, file.as_ref());
    // An editor can put a new file in the place of the old one, so the read is by the path.
    let bytes = match std::fs::read(&file) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let gone = || "the editor removed its file, so nothing is saved".to_owned();
            return Err(ended.err().unwrap_or_else(gone));
        }
        Err(error) => return Err(kept(file, &format!("the text of the editor: {error}"))),
    };
    let is_changed = bytes != text.as_bytes();
    match ended {
        Err(error) if is_changed => Err(kept(file, &error)),
        Err(error) => Err(error),
        Ok(()) if is_changed => match String::from_utf8(bytes) {
            Ok(text) => Ok(Some(Changed { text, file })),
            Err(error) => Err(kept(file, &format!("the text of the editor: {error}"))),
        },
        Ok(()) => Ok(None),
    }
}

/// A new file that holds `text` and that only this user can read.
fn file_of(text: &str) -> io::Result<TempPath> {
    let mut file: NamedTempFile = tempfile::Builder::new()
        .prefix("mu-")
        .suffix(".toml")
        .tempfile()?;
    file.write_all(text.as_bytes())?;
    Ok(file.into_temp_path())
}

/// Runs `editor` on `file` to its end. A shell reads `editor`, because it can hold arguments.
fn run(editor: &OsStr, file: &OsStr) -> Result<(), String> {
    let name = editor.to_string_lossy();
    let mut script = OsString::from(editor);
    script.push(" \"$1\"");
    let status = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("mu")
        .arg(file)
        .status()
        .map_err(|error| format!("the editor {name} does not start: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("the editor {name} ended with {status}"))
    }
}

/// Keeps `file`, and gives `error` with its place. Only this user can read the file, also if the
/// editor made it with another mode.
fn kept(file: TempPath, error: &str) -> String {
    let path = file.to_path_buf();
    let private = std::fs::set_permissions(&path, Permissions::from_mode(0o600));
    match file.keep() {
        Ok(path) => {
            let path = path.display();
            match private {
                Ok(()) => format!("{error}. Your text is in {path}"),
                Err(open) => format!("{error}. Your text in {path} can be open to others: {open}"),
            }
        }
        Err(failed) => format!(
            "{error}. Your text in {} does not stay: {}",
            path.display(),
            failed.error
        ),
    }
}
