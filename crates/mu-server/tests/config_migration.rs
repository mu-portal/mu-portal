//! The migration of the configuration files, with steps of the test.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use mu_core::world::DirSnapshot;
use mu_server::migrate::{self, FileKind, MigrateError, Migrated, Step, same_text_twice};
use toml_edit::{DocumentMut, Key, value};

/// Moves the entry `old` of the root table to the key `new`, with its comments and its value.
fn rename(file: &mut DocumentMut, old: &str, new: &str) {
    if let Some((key, item)) = file.remove_entry(old) {
        let renamed = Key::new(new).with_leaf_decor(key.leaf_decor().clone());
        file.insert_formatted(&renamed, item);
    }
}

/// Sets the string value at `key`, with the comments around the old value.
fn set(file: &mut DocumentMut, key: &str, text: &str) {
    if let Some(old) = file.get_mut(key).and_then(toml_edit::Item::as_value_mut) {
        let decor = old.decor().clone();
        *old = text.into();
        *old.decor_mut() = decor;
    } else {
        file[key] = value(text);
    }
}

fn has_echo_mode(file: &DocumentMut) -> bool {
    file.contains_key("echo_mode")
}

const ECHO_MODE: Step = Step {
    name: "echo-mode",
    kind: FileKind::ClientLayer,
    find: has_echo_mode,
    apply: |file| rename(file, "echo_mode", "echo"),
    sample: "echo_mode = \"hide\"\n",
};

const ECHO_SHOW: Step = Step {
    name: "echo-show",
    kind: FileKind::ClientLayer,
    find: |file| file.get("echo").and_then(toml_edit::Item::as_str) == Some("visible"),
    apply: |file| set(file, "echo", "show"),
    sample: "echo = \"visible\"\n",
};

const BAD_ECHO: Step = Step {
    name: "bad-echo",
    kind: FileKind::ClientLayer,
    find: has_echo_mode,
    apply: |file| {
        rename(file, "echo_mode", "echo");
        set(file, "echo", "loud");
    },
    sample: "echo_mode = \"hide\"\n",
};

/// The file that the step `edit-during` changes while it runs.
static EDITED: OnceLock<PathBuf> = OnceLock::new();

const EDIT_DURING: Step = Step {
    name: "edit-during",
    kind: FileKind::ClientLayer,
    find: has_echo_mode,
    apply: |file| {
        if let Some(path) = EDITED.get() {
            fs::write(path, "echo_mode = \"show\"\n").unwrap();
        }
        rename(file, "echo_mode", "echo");
    },
    sample: "echo_mode = \"hide\"\n",
};

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn read(root: &Path, path: &str) -> String {
    fs::read_to_string(root.join(path)).unwrap()
}

/// Each file under `root`, with its bytes.
fn files(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut found = BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                found.insert(path.clone(), fs::read(&path).unwrap());
            }
        }
    }
    found
}

fn migrate(root: &Path, steps: &[Step]) -> Result<Vec<Migrated>, MigrateError> {
    let snapshot = DirSnapshot::take(root).unwrap();
    migrate::run(root, &snapshot, steps, &|_| Ok(()))
}

/// Gives `dir` the mode `mode`, and fails the test if this process can still make a file in it,
/// as root can.
fn no_new_file(dir: &Path, mode: u32) {
    fs::set_permissions(dir, fs::Permissions::from_mode(mode)).unwrap();
    let probe = dir.join("probe");
    if fs::write(&probe, "").is_ok() {
        let _ = fs::remove_file(probe);
        panic!("the test runs as a user that can write to a directory of the mode {mode:o}");
    }
}

#[test]
fn a_file_in_an_old_form() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    write(root, "clients/devices/laptop.toml", "echo = \"show\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(read(root, "clients/global.toml"), "echo = \"hide\"\n");
    assert_eq!(
        read(root, "clients/devices/laptop.toml"),
        "echo = \"show\"\n"
    );
}

#[test]
fn two_steps_on_one_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"visible\"\n");
    migrate(root, &[ECHO_MODE, ECHO_SHOW]).unwrap();
    assert_eq!(read(root, "clients/global.toml"), "echo = \"show\"\n");
    assert!(root.join("clients/global.toml.before-echo-mode").exists());
    assert!(root.join("clients/global.toml.before-echo-show").exists());
}

#[test]
fn a_file_of_another_kind() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "server.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(read(root, "server.toml"), "echo_mode = \"hide\"\n");
    assert!(!root.join("server.toml.before-echo-mode").exists());
}

#[test]
fn a_comment_stays() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(
        root,
        "clients/global.toml",
        "# my echo\necho_mode = \"hide\"  # quiet\n\n[keys]\n\"alt+n\" = \"focus-next\"\n",
    );
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(
        read(root, "clients/global.toml"),
        "# my echo\necho = \"hide\"  # quiet\n\n[keys]\n\"alt+n\" = \"focus-next\"\n"
    );
}

#[test]
fn each_step_gives_the_same_text_twice() {
    assert_eq!(same_text_twice(&[ECHO_MODE, ECHO_SHOW, BAD_ECHO]), Ok(()));
}

#[test]
fn the_copy_of_a_migrated_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    let file = root.join("clients/global.toml");
    fs::set_permissions(&file, fs::Permissions::from_mode(0o640)).unwrap();
    migrate(root, &[ECHO_MODE]).unwrap();
    let copy = root.join("clients/global.toml.before-echo-mode");
    assert_eq!(fs::read_to_string(&copy).unwrap(), "echo_mode = \"hide\"\n");
    assert_eq!(
        fs::metadata(&copy).unwrap().permissions().mode() & 0o777,
        0o640
    );
}

#[test]
fn a_copy_of_other_bytes_stops_the_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    write(root, "clients/global.toml.before-echo-mode", "keep");
    let error = migrate(root, &[ECHO_MODE]).unwrap_err();
    assert!(
        error
            .to_string()
            .contains("clients/global.toml.before-echo-mode")
    );
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"hide\"\n");
    assert_eq!(read(root, "clients/global.toml.before-echo-mode"), "keep");
}

#[test]
fn an_equal_copy_lets_the_run_go_on() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    write(
        root,
        "clients/global.toml.before-echo-mode",
        "echo_mode = \"hide\"\n",
    );
    migrate(root, &[ECHO_MODE]).unwrap();
    assert_eq!(read(root, "clients/global.toml"), "echo = \"hide\"\n");
}

#[test]
fn a_step_that_gives_a_bad_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    let error = migrate(root, &[BAD_ECHO]).unwrap_err().to_string();
    assert!(error.contains("clients/global.toml"), "{error}");
    assert!(error.contains("echo"), "{error}");
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"hide\"\n");
    assert!(!root.join("clients/global.toml.before-bad-echo").exists());
}

/// The directory of the scenarios of a failed run: the second file cannot get its copy.
fn failing_dir(root: &Path) {
    write(
        root,
        "clients/devices/laptop.toml",
        "echo_mode = \"show\"\n",
    );
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
}

#[test]
fn a_failed_run_puts_back_each_file() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    failing_dir(root);
    no_new_file(&root.join("clients"), 0o500);
    let error = migrate(root, &[ECHO_MODE]);
    fs::set_permissions(root.join("clients"), fs::Permissions::from_mode(0o700)).unwrap();
    let error = error.unwrap_err();
    assert_eq!(error.path, "clients/global.toml");
    assert_eq!(
        read(root, "clients/devices/laptop.toml"),
        "echo_mode = \"show\"\n"
    );
    assert!(
        !root
            .join("clients/devices/laptop.toml.before-echo-mode")
            .exists()
    );
}

#[test]
fn a_failed_run_keeps_an_earlier_copy() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    failing_dir(root);
    write(
        root,
        "clients/devices/laptop.toml.before-echo-mode",
        "echo_mode = \"show\"\n",
    );
    no_new_file(&root.join("clients"), 0o500);
    let result = migrate(root, &[ECHO_MODE]);
    fs::set_permissions(root.join("clients"), fs::Permissions::from_mode(0o700)).unwrap();
    assert!(result.is_err());
    assert_eq!(
        read(root, "clients/devices/laptop.toml.before-echo-mode"),
        "echo_mode = \"show\"\n"
    );
}

#[test]
fn a_hand_edit_during_a_run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    EDITED.set(root.join("clients/global.toml")).unwrap();
    assert!(migrate(root, &[EDIT_DURING]).is_err());
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"show\"\n");
}

#[test]
fn a_dry_run_writes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    let before = files(root);
    let planned = migrate::plan(&DirSnapshot::take(root).unwrap(), &[ECHO_MODE]);
    assert_eq!(planned.len(), 1);
    assert_eq!(files(root), before);
}

#[test]
fn a_restore_after_a_migration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE], true).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(read(root, "clients/global.toml"), "echo_mode = \"hide\"\n");
}

#[test]
fn a_restore_with_no_apply() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE], false).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(read(root, "clients/global.toml"), "echo = \"hide\"\n");
}

#[test]
fn a_file_edited_after_the_migration() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"hide\"\n");
    migrate(root, &[ECHO_MODE]).unwrap();
    write(root, "clients/global.toml", "echo = \"show\"\n");
    let restored = migrate::restore(root, &[ECHO_MODE], true).unwrap();
    assert!(restored.files.is_empty());
    assert_eq!(restored.refused.len(), 1);
    assert_eq!(restored.refused[0].0, "clients/global.toml");
    assert_eq!(read(root, "clients/global.toml"), "echo = \"show\"\n");
}

#[test]
fn a_restore_of_two_steps() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    write(root, "clients/global.toml", "echo_mode = \"visible\"\n");
    migrate(root, &[ECHO_MODE, ECHO_SHOW]).unwrap();
    let restored = migrate::restore(root, &[ECHO_MODE, ECHO_SHOW], true).unwrap();
    assert_eq!(restored.files, ["clients/global.toml"]);
    assert_eq!(
        read(root, "clients/global.toml"),
        "echo_mode = \"visible\"\n"
    );
}
