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
    /// A repository with the `files` format of references.
    fn files() -> Self {
        Self::new("--ref-format=files")
    }

    /// A repository with the `reftable` format of references.
    fn reftable() -> Self {
        Self::new("--ref-format=reftable")
    }

    fn new(format: &str) -> Self {
        let repo = Self(tempfile::tempdir().expect("a directory"));
        let init = ["init", "--quiet", "--initial-branch=main", format, "main"];
        run(repo.0.path(), &init);
        commit(&repo.main());
        repo
    }

    /// The main worktree.
    fn main(&self) -> PathBuf {
        self.0.path().join("main")
    }

    /// Adds a linked worktree on the new branch `side`.
    fn add_linked(&self) -> PathBuf {
        let linked = self.0.path().join("linked");
        let path = linked.to_str().expect("a UTF-8 path");
        run(
            &self.main(),
            &["worktree", "add", "--quiet", "-b", "side", path],
        );
        linked
    }
}

/// A git command in `dir`. No `GIT_` variable of the developer or of a git hook reaches it, and
/// it reads no global or system configuration. So it reads only the repository of `dir`.
fn git(dir: &Path) -> Command {
    let mut git = Command::new("git");
    for (name, _) in std::env::vars_os() {
        if name.as_encoded_bytes().starts_with(b"GIT_") {
            git.env_remove(name);
        }
    }
    git.current_dir(dir)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "A Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "A Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid");
    git
}

/// Runs a git command in `dir` that must pass.
fn run(dir: &Path, args: &[&str]) {
    let output = git(dir).args(args).output().expect("git starts");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn commit(dir: &Path) {
    run(dir, &["commit", "--quiet", "--allow-empty", "-m", "next"]);
}

/// Moves each branch into `packed-refs`, as `git gc` does.
fn pack(dir: &Path) {
    run(dir, &["pack-refs", "--all"]);
}

fn watched(dir: &Path) -> Vec<PathBuf> {
    commit_inputs(|| git(dir)).expect("git reads the repository")
}

/// The bytes of each watched file, or of each file below a watched directory. A change of these
/// bytes is a change that Cargo sees. Cargo compares the times of the files, so the same bytes do
/// not prove that Cargo sees no change.
fn seen(paths: &[PathBuf]) -> Vec<(PathBuf, Vec<u8>)> {
    paths
        .iter()
        .flat_map(|path| files_at(path))
        .map(|file| {
            let bytes = fs::read(&file).expect("a watched file can be read");
            (file, bytes)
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

/// Makes sure that a move of the branch of a linked worktree, done from the main worktree, changes
/// a path that the build script watches in the linked worktree.
fn assert_move_of_the_branch_is_seen(repo: &Repo) {
    let inputs = watched(&repo.add_linked());
    let before = seen(&inputs);
    commit(&repo.main());
    run(&repo.main(), &["update-ref", "refs/heads/side", "HEAD"]);
    assert_ne!(before, seen(&inputs), "{inputs:?}");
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
    let repo = Repo::files();
    assert_commit_is_seen(&repo.main());
}

#[test]
fn commit_in_a_linked_worktree_changes_a_watched_path() {
    let repo = Repo::files();
    assert_commit_is_seen(&repo.add_linked());
}

#[test]
fn commit_on_a_packed_branch_changes_a_watched_path() {
    let repo = Repo::files();
    pack(&repo.main());
    assert_commit_is_seen(&repo.main());
}

#[test]
fn commit_on_a_packed_branch_of_a_linked_worktree_changes_a_watched_path() {
    let repo = Repo::files();
    let linked = repo.add_linked();
    pack(&linked);
    assert_commit_is_seen(&linked);
}

#[test]
fn move_of_the_branch_from_another_worktree_changes_a_watched_path() {
    assert_move_of_the_branch_is_seen(&Repo::files());
}

#[test]
fn commit_on_a_detached_head_changes_a_watched_path() {
    let repo = Repo::files();
    run(&repo.main(), &["checkout", "--quiet", "--detach"]);
    assert_commit_is_seen(&repo.main());
}

#[test]
fn switch_to_another_branch_changes_a_watched_path() {
    let repo = Repo::files();
    let inputs = watched(&repo.main());
    let before = seen(&inputs);
    run(&repo.main(), &["checkout", "--quiet", "-b", "other"]);
    assert_ne!(before, seen(&inputs), "{inputs:?}");
}

/// A commit on another branch writes no watched path of a worktree whose branch has its own
/// file. A branch that is only in `packed-refs` does not have this property, because its watched
/// directory also holds the files of the other branches. Nor does the `reftable` format, which
/// has one list for all branches.
#[test]
fn commit_on_another_branch_writes_no_watched_path() {
    let repo = Repo::files();
    let inputs = watched(&repo.add_linked());
    let before = seen(&inputs);
    commit(&repo.main());
    assert_eq!(before, seen(&inputs), "{inputs:?}");
}

/// Cargo runs the build script at each build for a watched path that does not exist.
#[test]
fn each_watched_path_of_a_packed_branch_exists() {
    let repo = Repo::files();
    let linked = repo.add_linked();
    pack(&linked);
    let missing: Vec<PathBuf> = watched(&linked)
        .into_iter()
        .filter(|path| !path.exists())
        .collect();
    assert_eq!(missing, Vec::<PathBuf>::new());
}

#[test]
fn commit_in_the_main_worktree_with_reftable_changes_a_watched_path() {
    let repo = Repo::reftable();
    assert_commit_is_seen(&repo.main());
}

#[test]
fn commit_in_a_linked_worktree_with_reftable_changes_a_watched_path() {
    let repo = Repo::reftable();
    assert_commit_is_seen(&repo.add_linked());
}

#[test]
fn commit_on_a_detached_head_with_reftable_changes_a_watched_path() {
    let repo = Repo::reftable();
    let linked = repo.add_linked();
    run(&linked, &["checkout", "--quiet", "--detach"]);
    assert_commit_is_seen(&linked);
}

#[test]
fn move_of_the_branch_from_another_worktree_with_reftable_changes_a_watched_path() {
    assert_move_of_the_branch_is_seen(&Repo::reftable());
}

#[test]
fn directory_in_no_repository_is_an_error() {
    let dir = tempfile::tempdir().expect("a directory");
    let dir = dir.path().canonicalize().expect("a real path");
    // Git does not look for a repository above the temporary directory.
    let ceiling = dir.parent().expect("a parent");
    let error = commit_inputs(|| {
        let mut git = git(&dir);
        git.env("GIT_CEILING_DIRECTORIES", ceiling);
        git
    })
    .expect_err("git finds no repository");
    assert!(error.contains("failed"), "{error}");
}

/// Git prints an option that it does not know as a line before its answer. The stand-in for git
/// prints two lines for each command.
#[test]
fn answer_of_more_than_one_line_is_an_error() {
    let error = commit_inputs(|| {
        let mut two_lines = Command::new("sh");
        two_lines.args(["-c", "echo --an-option; echo a/path", "git"]);
        two_lines
    })
    .expect_err("the answer has two lines");
    assert!(error.contains("is not one line"), "{error}");
}
