//! The paths that the build script of `mu-cli` tells Cargo to watch, so that `mu version` names
//! the commit of the build. Each test makes its own repository in a temporary directory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use tempfile::TempDir;

#[path = "../build/commit_inputs.rs"]
mod commit_inputs;

use commit_inputs::commit_inputs;

/// A repository with one commit on `main`, in the directory `main`.
struct Repo(TempDir);

impl Repo {
    fn new() -> Self {
        let repo = Self(tempfile::tempdir().expect("a directory"));
        git(
            repo.0.path(),
            &["init", "--quiet", "--initial-branch=main", "main"],
        );
        commit(&repo.main());
        repo
    }

    /// The main worktree.
    fn main(&self) -> PathBuf {
        self.0.path().join("main")
    }

    /// Adds a linked worktree on the new branch `side`.
    fn linked(&self) -> PathBuf {
        let linked = self.0.path().join("linked");
        let path = linked.to_str().expect("a UTF-8 path");
        git(
            &self.main(),
            &["worktree", "add", "--quiet", "-b", "side", path],
        );
        linked
    }
}

/// Runs git in `dir`. No variable of the developer or of a git hook reaches it, so it reads the
/// repository of `dir` and no configuration of the machine.
fn git(dir: &Path, args: &[&str]) {
    let mut git = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            git.env_remove(name);
        }
    }
    let output = git
        .current_dir(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "A Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "A Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .output()
        .expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn commit(dir: &Path) {
    git(dir, &["commit", "--quiet", "--allow-empty", "-m", "next"]);
}

/// Moves each branch into `packed-refs`, as `git gc` does.
fn pack(dir: &Path) {
    git(dir, &["pack-refs", "--all"]);
}

fn watched(dir: &Path) -> Vec<PathBuf> {
    commit_inputs(dir).expect("git reads the repository")
}

/// What a watcher can see of each path: the text of a file, or of each file below a directory.
fn seen(paths: &[PathBuf]) -> Vec<String> {
    paths
        .iter()
        .flat_map(|path| files_at(path))
        .map(|file| {
            let text = fs::read_to_string(&file).expect("a watched file is text");
            format!("{}: {text}", file.display())
        })
        .collect()
}

/// The path itself, or each file below it if it is a directory, in the order of the names.
fn files_at(path: &Path) -> Vec<PathBuf> {
    if !path.is_dir() {
        return vec![path.to_owned()];
    }
    let mut entries: Vec<PathBuf> = fs::read_dir(path)
        .expect("a directory")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    entries.sort();
    entries.iter().flat_map(|entry| files_at(entry)).collect()
}

/// Makes sure that a commit in `dir` changes a path that the build script watches.
fn assert_commit_is_seen(dir: &Path) {
    let inputs = watched(dir);
    let before = seen(&inputs);
    commit(dir);
    assert_ne!(before, seen(&inputs), "{inputs:?}");
}

#[test]
fn commit_in_the_main_worktree_changes_a_watched_path() {
    let repo = Repo::new();
    assert_commit_is_seen(&repo.main());
}

#[test]
fn commit_in_a_linked_worktree_changes_a_watched_path() {
    let repo = Repo::new();
    assert_commit_is_seen(&repo.linked());
}

#[test]
fn commit_on_a_packed_branch_changes_a_watched_path() {
    let repo = Repo::new();
    pack(&repo.main());
    assert_commit_is_seen(&repo.main());
}

#[test]
fn commit_on_a_packed_branch_of_a_linked_worktree_changes_a_watched_path() {
    let repo = Repo::new();
    let linked = repo.linked();
    pack(&linked);
    assert_commit_is_seen(&linked);
}

#[test]
fn commit_on_a_detached_head_changes_a_watched_path() {
    let repo = Repo::new();
    git(&repo.main(), &["checkout", "--quiet", "--detach"]);
    assert_commit_is_seen(&repo.main());
}

#[test]
fn switch_to_another_branch_changes_a_watched_path() {
    let repo = Repo::new();
    let inputs = watched(&repo.main());
    let before = seen(&inputs);
    git(&repo.main(), &["checkout", "--quiet", "-b", "other"]);
    assert_ne!(before, seen(&inputs), "{inputs:?}");
}

/// A commit in one worktree does not build `mu` again in each other worktree.
#[test]
fn commit_on_another_branch_changes_no_watched_path() {
    let repo = Repo::new();
    let inputs = watched(&repo.linked());
    let before = seen(&inputs);
    commit(&repo.main());
    assert_eq!(before, seen(&inputs), "{inputs:?}");
}

/// Cargo runs the build script at each build for a watched path that does not exist.
#[test]
fn each_watched_path_of_a_packed_branch_exists() {
    let repo = Repo::new();
    let linked = repo.linked();
    pack(&linked);
    let missing: Vec<PathBuf> = watched(&linked)
        .into_iter()
        .filter(|path| !path.exists())
        .collect();
    assert_eq!(missing, Vec::<PathBuf>::new());
}

#[test]
fn directory_in_no_repository_is_an_error() {
    let dir = tempfile::tempdir().expect("a directory");
    let error = commit_inputs(dir.path()).expect_err("git finds no repository");
    assert!(error.starts_with("git failed"), "{error}");
}
