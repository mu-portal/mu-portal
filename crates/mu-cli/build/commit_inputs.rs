//! The files of git that change when `HEAD` gets another commit.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The paths that Cargo must watch, so that the build script runs again after `HEAD` of the
/// repository of `dir` gets another commit.
///
/// They are the `HEAD` file of the worktree and, for a branch, its file and `packed-refs`. A
/// linked worktree keeps the last two in the git directory of the main worktree. Each path
/// exists, because Cargo runs the script at each build for a path that does not.
///
/// The paths are those of the `files` format of git references.
///
/// # Errors
///
/// Returns the message of git if `dir` is in no repository, or the error of the start if `git`
/// does not run.
pub fn commit_inputs(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let head = git_path(dir, "HEAD")?;
    // A detached `HEAD` holds the commit in its own file.
    let Some(branch) = branch_of_head(dir)? else {
        return Ok(vec![head]);
    };
    let file = git_path(dir, &branch)?;
    // A branch that is only in `packed-refs` gets its file at its next commit, at or below the
    // nearest directory that exists.
    let file_or_dir = file.ancestors().find(|path| path.exists());
    let packed = git_path(dir, "packed-refs")?;
    let packed = packed.exists().then_some(packed);
    Ok([Some(head), file_or_dir.map(Path::to_owned), packed]
        .into_iter()
        .flatten()
        .collect())
}

/// The full name of the branch of `HEAD`, or `None` if `HEAD` is detached.
fn branch_of_head(dir: &Path) -> Result<Option<String>, String> {
    let output = git(dir, &["symbolic-ref", "--quiet", "HEAD"])?;
    // With `--quiet`, status 1 is a `HEAD` that names no branch.
    if output.status.code() == Some(1) {
        return Ok(None);
    }
    one_line(&output).map(Some)
}

/// The absolute path of a file of the git directory, which git takes from the common directory
/// for a file that the worktrees share.
fn git_path(dir: &Path, name: &str) -> Result<PathBuf, String> {
    let args = ["rev-parse", "--path-format=absolute", "--git-path", name];
    one_line(&git(dir, &args)?).map(PathBuf::from)
}

fn git(dir: &Path, args: &[&str]) -> Result<Output, String> {
    let mut git = Command::new("git");
    // A git hook sets these, and they name a repository for each directory.
    for name in ["GIT_DIR", "GIT_COMMON_DIR", "GIT_WORK_TREE"] {
        git.env_remove(name);
    }
    git.current_dir(dir)
        .args(args)
        .output()
        .map_err(|error| format!("git did not start: {error}"))
}

/// The output of a git command that passed, without the end of the line.
fn one_line(output: &Output) -> Result<String, String> {
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "git failed ({}): {}",
            output.status,
            message.trim()
        ));
    }
    let line = str::from_utf8(&output.stdout)
        .map_err(|error| format!("git gave a path that is not UTF-8: {error}"))?;
    Ok(line.trim_end_matches('\n').to_owned())
}
