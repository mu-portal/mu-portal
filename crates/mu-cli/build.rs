//! Records the build for `mu version`: the commit, the times, the compiler, the target, the
//! profile, and `ci` or `local`.

use std::path::Path;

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
    Emitter::default()
        .add_instructions(&Build::builder().build_timestamp(true).build())?
        .add_instructions(&Cargo::builder().target_triple(true).build())?
        .add_instructions(&Rustc::builder().semver(true).build())?
        .add_instructions(
            &Gitcl::builder()
                .sha(true)
                .dirty(false)
                .commit_date(true)
                .build(),
        )?
        .emit()?;
    watch_commit();
    Ok(())
}

/// Tells Cargo to run this script again when `HEAD` gets another commit. `vergen` names the
/// `HEAD` file, and the file of the branch only where the worktree has one of its own. So a
/// commit in a linked worktree, or on a branch that is in `packed-refs`, changes no file that
/// it names.
fn watch_commit() {
    match commit_inputs::commit_inputs(Path::new(".")) {
        Ok(inputs) => {
            for input in inputs {
                println!("cargo:rerun-if-changed={}", input.display());
            }
        }
        Err(error) => {
            let error = error.replace('\n', " ");
            println!("cargo:warning=`mu version` can name an older commit: {error}");
        }
    }
}
