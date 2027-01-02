//! Records the build for `mu version`: the commit, the times, the compiler, the target, the
//! profile, and `ci` or `local`. With `MU_NO_COMMIT_STAMP` set, it records no commit and no time, so
//! a new commit alone does not build `mu` again.

use std::process::Command;

use vergen_gitcl::{Build, Cargo, Emitter, Gitcl, Rustc};

#[path = "build/commit_inputs.rs"]
mod commit_inputs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=CI");
    let by = if std::env::var_os("CI").is_some() {
        "ci"
    } else {
        "local"
    };
    println!("cargo:rustc-env=MU_BUILT_BY={by}");
    println!("cargo:rustc-env=MU_PROFILE={}", std::env::var("PROFILE")?);
    let mut emitter = Emitter::default();
    emitter
        .add_instructions(&Cargo::builder().target_triple(true).build())?
        .add_instructions(&Rustc::builder().semver(true).build())?;

    println!("cargo:rerun-if-env-changed=MU_NO_COMMIT_STAMP");
    if std::env::var_os("MU_NO_COMMIT_STAMP").is_none() {
        emitter
            .add_instructions(&Build::builder().build_timestamp(true).build())?
            .add_instructions(
                &Gitcl::builder()
                    .sha(true)
                    .dirty(false)
                    .commit_date(true)
                    .build(),
            )?;
        watch_commit();
    }
    emitter.emit()?;
    Ok(())
}

/// Tells Cargo to run this script again when `HEAD` gets another commit. `vergen` names the
/// `HEAD` file. It names the file of the branch only if that file exists in the git directory of
/// the worktree. So a commit on a branch in a linked worktree, or on a branch that is only in
/// `packed-refs`, changes no file that it names.
///
/// If git fails, Cargo shows a warning and the build goes on. The commands read the repository
/// that the commands of `vergen` read: git runs in the same directory, and this script removes
/// no variable that names a repository.
fn watch_commit() {
    match commit_inputs::commit_inputs(|| Command::new("git")) {
        Ok(inputs) => {
            for input in inputs {
                println!("cargo:rerun-if-changed={}", input.display());
            }
        }
        Err(error) => {
            let error = error.replace('\n', " ");
            println!(
                "cargo:warning=a later build can keep this version stamp, because the build cannot watch the commit of `HEAD`: {error}"
            );
        }
    }
}
