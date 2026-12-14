//! The files of git that change when `HEAD` gets another commit.

use std::path::PathBuf;
use std::process::{Command, Output};

/// The paths that Cargo must watch, so that the build script runs again after `HEAD` gets
/// another commit. `git` makes one git command for the repository to read.
///
/// With the `files` format of git references, they are the `HEAD` file of the worktree and, for
/// a branch, the file of the branch. A branch that is only in `packed-refs` has no file, and the
/// nearest directory above that file takes its place. With the `reftable` format, they are the
/// list of tables of the worktree and the list that the worktrees share. A linked worktree keeps
/// the file of the branch and the shared list in the git directory of the main worktree.
///
/// Each path exists, because Cargo runs the script at each build for a path that does not.
///
/// # Errors
///
/// Returns an error if git does not start, if a git command fails, as it does outside a
/// repository, or if the answer of git is not one line of UTF-8.
pub fn commit_inputs(git: impl Fn() -> Command) -> Result<Vec<PathBuf>, String> {
    let absolute = |args: &[&str]| {
        let mut git = git();
        one_line(git.args(["rev-parse", "--path-format=absolute"]).args(args)).map(PathBuf::from)
    };
    if one_line(git().args(["rev-parse", "--show-ref-format"]))? == "reftable" {
        // Each change of a reference writes a list of tables: the list of the worktree for
        // `HEAD`, and the shared list for a branch.
        let list = "reftable/tables.list";
        let shared = absolute(&["--git-common-dir"])?.join(list);
        return Ok(vec![absolute(&["--git-path", list])?, shared]);
    }
    let head = absolute(&["--git-path", "HEAD"])?;
    // A detached `HEAD` holds the commit in its own file.
    let Some(branch) = branch_of_head(git())? else {
        return Ok(vec![head]);
    };
    let file = absolute(&["--git-path", &branch])?;
    // A branch that is only in `packed-refs` has no file. Its next commit makes the file in the
    // nearest directory that exists, or in a new directory below it.
    let file_or_dir = file.ancestors().find(|path| path.exists()).unwrap_or(&file);
    Ok(vec![head, file_or_dir.to_owned()])
}

/// The full name of the branch of `HEAD`, or `None` if `HEAD` is detached.
fn branch_of_head(mut git: Command) -> Result<Option<String>, String> {
    let git = git.args(["symbolic-ref", "--quiet", "HEAD"]);
    let output = run(git)?;
    // With `--quiet`, status 1 is a `HEAD` that names no branch.
    if output.status.code() == Some(1) {
        return Ok(None);
    }
    line_of(git, &output).map(Some)
}

fn run(git: &mut Command) -> Result<Output, String> {
    git.output()
        .map_err(|error| format!("git did not start: {error}"))
}

/// The answer of a git command that gives one line.
fn one_line(git: &mut Command) -> Result<String, String> {
    let output = run(git)?;
    line_of(git, &output)
}

/// The one line of the output of a git command that passed, without the end of the line. An
/// answer of more lines is an error, because git prints an option that it does not know as a
/// line of its own.
fn line_of(git: &Command, output: &Output) -> Result<String, String> {
    let args: Vec<_> = git.get_args().map(|arg| arg.to_string_lossy()).collect();
    let command = format!("`git {}`", args.join(" "));
    if !output.status.success() {
        let message = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{command} failed ({}): {}",
            output.status,
            message.trim()
        ));
    }
    let text = str::from_utf8(&output.stdout)
        .map_err(|error| format!("the answer of {command} is not UTF-8: {error}"))?;
    let line = text.strip_suffix('\n').unwrap_or(text);
    if line.is_empty() || line.contains('\n') {
        return Err(format!("the answer of {command} is not one line: {text:?}"));
    }
    Ok(line.to_owned())
}
