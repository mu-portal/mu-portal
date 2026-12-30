//! The migration of the configuration files: an ordered list of named steps, each of which
//! finds an old form by the content of a file and edits its text with `toml_edit`. A run keeps
//! the old bytes beside each file as `<file>.before-<step>`, and a failed run puts back each
//! file that it changed.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::Path;

use mu_core::world::{
    DirSnapshot, SCRIPTS_DIR, SERVER_FILE, SnapEntry, WorldLoad, is_under_clients,
};
use toml_edit::DocumentMut;

use crate::store::{client_error, is_layer_path, is_layout_path};
use crate::write::{Replaced, read_whole, replace_whole, write_copy, write_whole};

mod command_names;
mod key_arguments;
mod output_worlds;

pub use command_names::COMMAND_NAMES;
pub use key_arguments::KEY_ARGUMENTS;
pub use output_worlds::OUTPUT_WORLDS;

/// The kind of configuration file that a step reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    /// A file of the worlds: `global.toml`, a game or a character.
    World,
    /// The file `server.toml`.
    Server,
    /// A client layer under `clients/`.
    ClientLayer,
    /// A layout file under `clients/layouts/`.
    Layout,
}

impl FileKind {
    /// The kind of the file at `path`, a path of the snapshot, or none for a file that no step
    /// reads.
    #[must_use]
    pub fn of(path: &str) -> Option<Self> {
        if path == SERVER_FILE {
            Some(Self::Server)
        } else if is_layout_path(path) {
            Some(Self::Layout)
        } else if is_under_clients(path) {
            is_layer_path(path).then_some(Self::ClientLayer)
        } else if path.to_ascii_lowercase().ends_with(".toml")
            && !path.starts_with(&format!("{SCRIPTS_DIR}/"))
        {
            Some(Self::World)
        } else {
            None
        }
    }
}

/// One migration of a configuration file.
#[derive(Clone, Copy, Debug)]
pub struct Step {
    /// The name of the step, in lower case letters, digits and `-`. It names the copy of a file
    /// and each line of output. A step that a release shipped keeps its name.
    pub name: &'static str,
    /// The kind of file that the step reads.
    pub kind: FileKind,
    /// Whether a file is in the old form that the step moves.
    pub find: fn(&DocumentMut) -> bool,
    /// Moves the old form of a file to the new one. It gives the same text for the same input.
    pub apply: fn(&mut DocumentMut),
    /// The text of a file in the old form, which the test of the step migrates.
    pub sample: &'static str,
}

/// The steps that the build ships, in the order in which they run.
pub const STEPS: &[Step] = &[COMMAND_NAMES, OUTPUT_WORLDS, KEY_ARGUMENTS];

/// The check of a file of the kind `server.toml`, as the start and each reload run it.
pub type ServerFileCheck<'a> = &'a dyn Fn(Option<&SnapEntry>) -> Result<(), String>;

/// The suffix of a copy of a file before `step`.
#[must_use]
pub fn copy_suffix(step: &str) -> String {
    format!(".before-{step}")
}

/// Whether `name` is a step name: lower case letters, digits and `-`, and not empty.
#[must_use]
pub fn is_step_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

/// Checks the names of a list of steps.
///
/// # Errors
///
/// The text of each bad name: an empty one, one outside the rule, and one that comes twice.
pub fn check_names<'a>(names: impl IntoIterator<Item = &'a str>) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    let mut bad = Vec::new();
    for name in names {
        if !is_step_name(name) {
            bad.push(format!("{name:?} is no step name"));
        } else if !seen.insert(name) {
            bad.push(format!("{name:?} comes twice"));
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(bad.join(", "))
    }
}

/// The names of the steps of `steps` that find an old form in `text`, the text of the file at
/// `path`. A text that is no TOML matches no step.
#[must_use]
pub fn old_forms(steps: &[Step], path: &str, text: &str) -> Vec<&'static str> {
    let Some(kind) = FileKind::of(path) else {
        return Vec::new();
    };
    let Ok(file) = text.parse::<DocumentMut>() else {
        return Vec::new();
    };
    steps
        .iter()
        .filter(|step| step.kind == kind && (step.find)(&file))
        .map(|step| step.name)
        .collect()
}

/// The text that the notice of a bad file ends with when a step matches it.
#[must_use]
pub fn old_form_text(names: &[&str]) -> String {
    let steps = names.join(", ");
    format!("old form, step {steps}: run mu migrate --apply")
}

/// Runs each step of `steps` twice on its sample, each time on a fresh document, and compares the
/// texts. A restore needs a step to give the same text for the same input.
///
/// # Errors
///
/// The name of each step that gives two texts, or whose sample is no TOML or not in its old form.
pub fn same_text_twice(steps: &[Step]) -> Result<(), String> {
    let mut bad = Vec::new();
    for step in steps {
        let once = applied(step, step.sample);
        let twice = applied(step, step.sample);
        match (once, twice) {
            (Some(once), Some(twice)) if once == twice => {}
            _ => bad.push(step.name),
        }
    }
    if bad.is_empty() {
        Ok(())
    } else {
        Err(format!("steps that give another text: {}", bad.join(", ")))
    }
}

/// The text of `text` after `step`, or none for a text that is no TOML or that the step does not
/// match.
fn applied(step: &Step, text: &str) -> Option<String> {
    let mut file: DocumentMut = text.parse().ok()?;
    if !(step.find)(&file) {
        return None;
    }
    (step.apply)(&mut file);
    Some(file.to_string())
}

/// One file of a plan: its path in the directory, its bytes, and the steps that it needs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Planned {
    /// The path of the file in the directory.
    pub path: String,
    /// The names of the steps, in the order of the list.
    pub steps: Vec<&'static str>,
    bytes: Vec<u8>,
}

/// The files that a run of `steps` changes in `snapshot`, in the order of their paths. It writes
/// nothing.
#[must_use]
pub fn plan(snapshot: &DirSnapshot, steps: &[Step]) -> Vec<Planned> {
    snapshot
        .entries()
        .filter_map(|(path, entry)| {
            let SnapEntry::File(bytes) = entry else {
                return None;
            };
            let text = std::str::from_utf8(bytes).ok()?;
            let names = chain(steps, path, text);
            (!names.is_empty()).then(|| Planned {
                path: path.to_owned(),
                steps: names,
                bytes: bytes.clone(),
            })
        })
        .collect()
}

/// The names of the steps that run on `text`, the text of the file at `path`, in the order of
/// the list. Each step after the first finds its form in the text that the steps before it gave,
/// so a step runs here only when a later step of the same kind has to read its text.
fn chain(steps: &[Step], path: &str, text: &str) -> Vec<&'static str> {
    let Some(kind) = FileKind::of(path) else {
        return Vec::new();
    };
    let Ok(mut file) = text.parse::<DocumentMut>() else {
        return Vec::new();
    };
    let ours: Vec<&Step> = steps.iter().filter(|step| step.kind == kind).collect();
    let mut names = Vec::new();
    for (index, step) in ours.iter().enumerate() {
        if (step.find)(&file) {
            names.push(step.name);
            if index + 1 < ours.len() {
                (step.apply)(&mut file);
            }
        }
    }
    names
}

/// One file that a run changed, with the copies that it holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Migrated {
    /// The path of the file in the directory.
    pub path: String,
    /// The names of the steps that ran on it.
    pub steps: Vec<String>,
    /// The paths of its copies in the directory, one for each step.
    pub copies: Vec<String>,
}

/// The error of a run: the file where it failed, the reason, each file that the undo could not
/// put back, and each copy of the run that the undo could not remove.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MigrateError {
    /// The path of the file where the run failed.
    pub path: String,
    /// The reason.
    pub reason: String,
    /// Each file that is not back.
    pub not_back: Vec<NotBack>,
    /// Each copy of the run that is still there, with the reason.
    pub copies_left: Vec<(String, String)>,
}

/// A file that the undo of a failed run could not put back.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotBack {
    /// The path of the file in the directory.
    pub path: String,
    /// The path of the copy of its text before the run: the copy of its first step.
    pub copy: String,
    /// Why the write of the file failed.
    pub reason: String,
}

impl fmt::Display for MigrateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.reason)?;
        for file in &self.not_back {
            write!(
                f,
                "; {} is not back ({}), its old text is in {}",
                file.path, file.reason, file.copy
            )?;
        }
        for (copy, reason) in &self.copies_left {
            write!(f, "; the copy {copy} is still there ({reason})")?;
        }
        Ok(())
    }
}

impl std::error::Error for MigrateError {}

/// What a run changed, so that a failure can put it back.
#[derive(Default)]
struct Undo {
    /// Each changed file, with its bytes before the run and the copy of its first step.
    files: Vec<(String, Vec<u8>, String)>,
    /// Each copy that the run wrote.
    copies: Vec<String>,
}

impl Undo {
    /// Puts back each file in the reverse order and removes each copy of the run, except the
    /// copy of a file that is not back. It gives each file that it could not put back and each
    /// copy that it could not remove.
    fn run(self, root: &Path) -> (Vec<NotBack>, Vec<(String, String)>) {
        let mut not_back = Vec::new();
        for (path, bytes, copy) in self.files.iter().rev() {
            let text = String::from_utf8_lossy(bytes);
            if let Err(reason) = write_whole(&root.join(path), path, &text) {
                not_back.push(NotBack {
                    path: path.clone(),
                    copy: copy.clone(),
                    reason: bare(path, reason),
                });
            }
        }
        let mut copies_left = Vec::new();
        for copy in &self.copies {
            if !copy_of_not_back(&not_back, copy)
                && let Err(error) = fs::remove_file(root.join(copy))
                && error.kind() != std::io::ErrorKind::NotFound
            {
                copies_left.push((copy.clone(), error.to_string()));
            }
        }
        (not_back, copies_left)
    }
}

/// The text `reason` of an error about the file at `path`, without the path in front.
fn bare(path: &str, reason: String) -> String {
    match reason.strip_prefix(&format!("{path}: ")) {
        Some(rest) => rest.to_owned(),
        None => reason,
    }
}

/// Whether `copy` is a copy of a file in `not_back`, which keeps all its copies.
fn copy_of_not_back(not_back: &[NotBack], copy: &str) -> bool {
    not_back.iter().any(|file| {
        copy.strip_prefix(&file.path)
            .is_some_and(|rest| rest.starts_with(".before-"))
    })
}

/// Runs the plan of `steps` on the directory `root`, whose snapshot is `snapshot`. It takes the
/// files in the order of their paths, keeps a copy of each file before each step, and checks the
/// new text of each file before it writes it. `server_check` checks a new `server.toml`.
///
/// # Errors
///
/// A [`MigrateError`] that names the file where the run failed. Each file that the run changed
/// is then back and each copy that it made is gone, except the ones that the error names.
pub fn run(
    root: &Path,
    snapshot: &DirSnapshot,
    steps: &[Step],
    server_check: ServerFileCheck<'_>,
) -> Result<Vec<Migrated>, MigrateError> {
    let planned = plan(snapshot, steps);
    let span = tracing::info_span!(
        "config.migration",
        mu.config.migration.files = planned.len(),
        mu.config.migration.restore = false,
        otel.status_code = tracing::field::Empty,
    );
    span.in_scope(|| {
        if let Err(reason) = check_names(steps.iter().map(|step| step.name)) {
            span.record("otel.status_code", "ERROR");
            return Err(MigrateError {
                path: "the list of steps".to_owned(),
                reason,
                not_back: Vec::new(),
                copies_left: Vec::new(),
            });
        }
        let mut undo = Undo::default();
        let mut migrated = Vec::new();
        for file in &planned {
            match migrate_file(root, snapshot, steps, server_check, file, &mut undo) {
                Ok(done) => migrated.push(done),
                Err(reason) => {
                    span.record("otel.status_code", "ERROR");
                    let (not_back, copies_left) = undo.run(root);
                    return Err(MigrateError {
                        path: file.path.clone(),
                        reason: bare(&file.path, reason),
                        not_back,
                        copies_left,
                    });
                }
            }
        }
        Ok(migrated)
    })
}

/// Runs the steps of `file`, and adds to `undo` the file and each copy that it writes.
fn migrate_file(
    root: &Path,
    snapshot: &DirSnapshot,
    steps: &[Step],
    server_check: ServerFileCheck<'_>,
    file: &Planned,
    undo: &mut Undo,
) -> Result<Migrated, String> {
    let target = root.join(&file.path);
    let read = read_whole(&target, &file.path)?;
    if read.as_deref() != Some(file.bytes.as_slice()) {
        return Err("the file changed after the plan".to_owned());
    }
    let mut text = String::from_utf8(file.bytes.clone()).map_err(|error| error.to_string())?;
    let mut before = Vec::new();
    for name in &file.steps {
        let step = steps
            .iter()
            .find(|step| step.name == *name)
            .ok_or_else(|| format!("no step {name}"))?;
        let mut document: DocumentMut = text
            .parse()
            .map_err(|_| format!("the text before the step {name} is no TOML"))?;
        (step.apply)(&mut document);
        before.push((*name, std::mem::replace(&mut text, document.to_string())));
    }
    check_load(snapshot, server_check, &file.path, &text).map_err(|reason| {
        // The user never wrote the new value, so the reason names the old one too.
        let old_text = before.first().map_or("", |(_, old)| old.as_str());
        match command_names::replaced_value(old_text, &text, &reason) {
            Some((old, new)) => format!("{reason} (the file holds {old}, whose new form is {new})"),
            None => reason,
        }
    })?;
    let mode = fs::metadata(&target)
        .map_err(|error| error.to_string())?
        .permissions();
    let mut copies = Vec::new();
    for (name, old) in &before {
        let copy = format!("{}{}", file.path, copy_suffix(name));
        match fs::read(root.join(&copy)) {
            Ok(existing) if existing == old.as_bytes() => {}
            Ok(_) => return Err(format!("{copy} holds other bytes, so it stays as it is")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                write_copy(&root.join(&copy), &copy, old, mode.clone())?;
                undo.copies.push(copy.clone());
            }
            Err(error) => return Err(format!("{copy}: {error}")),
        }
        copies.push(copy);
    }
    if replace_whole(&target, &file.path, &file.bytes, &text)? != Replaced::Written {
        return Err("the file changed during the run".to_owned());
    }
    let first = copies.first().cloned().unwrap_or_default();
    undo.files
        .push((file.path.clone(), file.bytes.clone(), first));
    Ok(Migrated {
        path: file.path.clone(),
        steps: file.steps.iter().map(|step| (*step).to_owned()).collect(),
        copies,
    })
}

/// Checks that `text` loads as the file at `path` of its kind.
fn check_load(
    snapshot: &DirSnapshot,
    server_check: ServerFileCheck<'_>,
    path: &str,
    text: &str,
) -> Result<(), String> {
    let entry = SnapEntry::File(text.as_bytes().to_vec());
    match FileKind::of(path) {
        Some(FileKind::ClientLayer | FileKind::Layout) => {
            client_error(path, &entry).map_or(Ok(()), Err)
        }
        Some(FileKind::Server) => server_check(Some(&entry)),
        Some(FileKind::World) => {
            let changed = snapshot.with_file(path, text.as_bytes().to_vec());
            let load = WorldLoad::of(&changed);
            load.errors()
                .iter()
                .find(|error| error.path() == path)
                .map_or(Ok(()), |error| Err(error.to_string()))
        }
        None => Err("no step reads this file".to_owned()),
    }
}

/// What a migration call did: the files of a run, or what a restore found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// The files that a run changed.
    Migrated(Vec<Migrated>),
    /// What a restore did.
    Restored(Restored),
}

/// What a restore found: each file that it puts back, and each file that it leaves with the
/// reason.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Restored {
    /// The path of each file that the restore puts back, in the order of the paths.
    pub files: Vec<String>,
    /// The path of each file that the restore leaves, with the reason, which does not name the
    /// path.
    pub refused: Vec<(String, String)>,
}

/// Puts back each file of `root` that has a copy `<file>.before-<step>` of a step of `steps`.
/// For one file, it takes the copies from the last step of the list to the first, and puts a
/// copy back only if the step, run on the copy, gives the present bytes of the file. It takes the
/// files from a snapshot of `root`, and looks for each copy beside its file on the disk, because
/// the snapshot leaves the copies out. With no `apply`, it writes nothing. It keeps each copy.
///
/// # Errors
///
/// The text of a bad list of steps, or of an error of the read of the directory.
pub fn restore(root: &Path, steps: &[Step], apply: bool) -> Result<Restored, String> {
    check_names(steps.iter().map(|step| step.name))?;
    let copies = copies_in(root, steps)?;
    // A restore with no apply writes nothing, so it makes no span.
    let span = if apply {
        tracing::info_span!(
            "config.migration",
            mu.config.migration.files = copies.len(),
            mu.config.migration.restore = true,
            otel.status_code = tracing::field::Empty,
        )
    } else {
        tracing::Span::none()
    };
    let _entered = span.enter();
    let mut restored = Restored::default();
    for (path, found) in copies {
        match restored_text(root, steps, &path, &found) {
            Ok(text) => {
                if apply && let Err(reason) = write_whole(&root.join(&path), &path, &text) {
                    let reason = bare(&path, reason);
                    restored.refused.push((path, reason));
                    continue;
                }
                restored.files.push(path);
            }
            Err(reason) => restored.refused.push((path, reason)),
        }
    }
    if !restored.refused.is_empty() {
        span.record("otel.status_code", "ERROR");
    }
    Ok(restored)
}

/// The text of the file at `path` after its copies of the steps `found` are put back, or the
/// reason that the file stays.
fn restored_text(
    root: &Path,
    steps: &[Step],
    path: &str,
    found: &BTreeSet<&'static str>,
) -> Result<String, String> {
    let mut present = fs::read_to_string(root.join(path)).map_err(|error| format!("{error}"))?;
    for step in steps.iter().rev().filter(|step| found.contains(step.name)) {
        let copy = format!("{path}{}", copy_suffix(step.name));
        let old =
            fs::read_to_string(root.join(&copy)).map_err(|error| format!("{copy}: {error}"))?;
        if applied(step, &old).as_deref() != Some(present.as_str()) {
            return Err(format!(
                "it no longer holds what the step {} wrote from {copy}",
                step.name
            ));
        }
        present = old;
    }
    Ok(present)
}

/// Each file of `root` with a copy of a step of `steps`, with the names of those steps, in the
/// order of the paths. A copy of a step that is not in the list, or of a file that no step
/// reads, does not count.
fn copies_in(
    root: &Path,
    steps: &[Step],
) -> Result<std::collections::BTreeMap<String, BTreeSet<&'static str>>, String> {
    // The files come from the snapshot, so a link, a loop and the case of a top-level name
    // follow the rules of the run of a migration. Each copy lies beside its file.
    let snapshot = DirSnapshot::take(root).map_err(|error| error.to_string())?;
    let mut found: std::collections::BTreeMap<String, BTreeSet<&'static str>> =
        std::collections::BTreeMap::new();
    for (file, entry) in snapshot.entries() {
        if !matches!(entry, SnapEntry::File(_)) {
            continue;
        }
        for step in steps {
            if FileKind::of(file) == Some(step.kind)
                && root
                    .join(format!("{file}{}", copy_suffix(step.name)))
                    .is_file()
            {
                found.entry(file.to_owned()).or_default().insert(step.name);
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_names_of_the_steps() {
        let bad = check_names(["echo", "echo", "Echo", ""]).unwrap_err();
        assert_eq!(
            bad,
            r#""echo" comes twice, "Echo" is no step name, "" is no step name"#
        );
        assert_eq!(check_names(STEPS.iter().map(|step| step.name)), Ok(()));
    }

    const STEP: Step = Step {
        name: "step",
        kind: FileKind::ClientLayer,
        find: |_| true,
        apply: |_| {},
        sample: "",
    };

    #[test]
    fn a_bad_list_of_steps_runs_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let snapshot = DirSnapshot::take(dir.path()).unwrap();
        let error = run(dir.path(), &snapshot, &[STEP, STEP], &|_| Ok(())).unwrap_err();
        assert_eq!(error.reason, r#""step" comes twice"#);
        assert_eq!(
            restore(dir.path(), &[STEP, STEP], false).unwrap_err(),
            r#""step" comes twice"#
        );
    }

    #[test]
    fn an_undo_that_cannot_write_a_file() {
        let dir = tempfile::tempdir().unwrap();
        // A directory in place of a copy, so the undo cannot remove it.
        fs::create_dir(dir.path().join("b.toml.before-one")).unwrap();
        let undo = Undo {
            files: vec![(
                "gone/a.toml".to_owned(),
                b"old".to_vec(),
                "gone/a.toml.before-one".to_owned(),
            )],
            copies: vec![
                "gone/a.toml.before-two".to_owned(),
                "b.toml.before-one".to_owned(),
                "c.toml.before-one".to_owned(),
            ],
        };
        let (not_back, copies_left) = undo.run(dir.path());
        let [file] = not_back.as_slice() else {
            panic!("{not_back:?}");
        };
        assert_eq!(file.path, "gone/a.toml");
        assert_eq!(file.copy, "gone/a.toml.before-one");
        assert!(
            !file.reason.is_empty() && !file.reason.starts_with("gone/a.toml"),
            "{}",
            file.reason
        );
        let [(copy, reason)] = copies_left.as_slice() else {
            panic!("{copies_left:?}");
        };
        assert_eq!(copy, "b.toml.before-one");
        assert_ne!(reason, "");
    }

    #[test]
    fn the_steps_run_in_their_order() {
        let names: Vec<&str> = STEPS.iter().map(|step| step.name).collect();
        assert_eq!(names, ["command-names", "output-worlds", "key-arguments"]);
    }

    #[test]
    fn the_steps_give_the_same_text_twice() {
        assert_eq!(same_text_twice(STEPS), Ok(()));
    }
}
