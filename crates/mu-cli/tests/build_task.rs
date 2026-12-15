//! The script of the task `build` in `mise.toml`, with stand-ins for `cargo`, `uname`, `security`
//! and `codesign`. No test builds `mu`, reads a keychain or uses a signing key.

use std::fs;
use std::path::Path;
use std::process::Output;
use std::time::SystemTime;

mod support;

use support::{StandIns, stderr, task_script};

/// The code identity of `mu`, in a local build and in a released build. Another value takes the
/// access from each Keychain item that a signed build made.
const SIGNING_IDENTIFIER: &str = "io.github.mu-portal.mu-portal";

/// What `security find-identity` prints for one certificate of an invented person.
const ONE_IDENTITY: &str =
    r#"echo '  1) 0123 "Developer ID Application: Example Person (ABCDE12345)"'"#;

/// What `security find-identity` prints with no certificate.
const NO_IDENTITY: &str = "echo '     0 valid identities found'";

/// Writes `new` as the built `mu`, at the place where cargo puts it.
const CARGO: &str = r#"
while [ "$1" != --target-dir ]; do shift; done
out="$2/${CARGO_BUILD_TARGET:+$CARGO_BUILD_TARGET/}debug"
mkdir -p "$out" && printf new > "$out/mu""#;

/// Adds ` signed` to the file that it signs, the last argument.
const CODESIGN: &str = r#"for file; do :; done; printf ' signed' >> "$file""#;

/// A workspace with an older `mu` in place, and the stand-ins on its `PATH`. By default, the host
/// is a Mac with one identity.
struct Workspace(StandIns);

impl Workspace {
    fn new() -> Self {
        let workspace = Self(StandIns::new());
        for dir in ["target/local", "target/debug"] {
            fs::create_dir_all(workspace.path().join(dir)).expect("a directory");
        }
        fs::write(workspace.path().join("target/local/mu"), "old").expect("the older mu");
        workspace
            .tool("cargo", CARGO)
            .tool("uname", "echo Darwin")
            .tool("security", ONE_IDENTITY)
            .tool("codesign", CODESIGN)
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    /// Puts a stand-in for a tool in place. It writes its name and its arguments to `calls`.
    fn tool(self, name: &str, script: &str) -> Self {
        self.0.file(&format!("bin/{name}"), script);
        self
    }

    /// Runs the script of the task.
    fn build(&self, env: &[(&str, &str)]) -> Output {
        let script = task_script("build");
        // A path to a tool goes past its stand-in, to the real signing key.
        assert!(
            !script.contains("/bin/") && !script.contains("xcrun"),
            "the script calls each tool by its name"
        );
        self.0.run(&script, env)
    }

    /// The text of `target/local/mu`.
    fn placed(&self) -> String {
        fs::read_to_string(self.path().join("target/local/mu")).expect("a mu in place")
    }

    /// The modification time of `target/local/mu`.
    fn placed_at(&self) -> SystemTime {
        fs::metadata(self.path().join("target/local/mu"))
            .and_then(|meta| meta.modified())
            .expect("a time")
    }

    /// The arguments of each call of a stand-in.
    fn calls(&self, name: &str) -> Vec<Vec<String>> {
        self.0.calls(name)
    }

    /// The names of the files in `target/local`.
    fn local_files(&self) -> Vec<String> {
        fs::read_dir(self.path().join("target/local"))
            .expect("the directory is readable")
            .map(|entry| {
                let entry = entry.expect("an entry is readable");
                entry.file_name().to_string_lossy().into_owned()
            })
            .collect()
    }
}

#[test]
fn build_task_builds_signs_and_places_mu() {
    let workspace = Workspace::new();
    let output = workspace.build(&[]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(workspace.placed(), "new signed");
    assert_eq!(workspace.local_files(), ["mu"]);
    let cargo = workspace.calls("cargo");
    assert_eq!(cargo.len(), 1);
    assert_eq!(cargo[0][..4], ["build", "-p", "mu-cli", "--locked"]);
}

#[test]
fn build_task_signs_with_the_identifier() {
    let workspace = Workspace::new();
    workspace.build(&[]);

    let calls = workspace.calls("codesign");
    assert_eq!(calls.len(), 1, "one signature: {calls:?}");
    let (file, options) = calls[0].split_last().expect("a file");
    assert_eq!(
        options,
        [
            "--force",
            "--sign",
            "Developer ID Application",
            "--identifier",
            SIGNING_IDENTIFIER,
            "--options",
            "runtime",
            "--timestamp=none",
        ]
    );
    assert_ne!(file, "target/local/mu", "the task signs a copy");
}

#[test]
fn build_task_takes_the_identity_from_outside() {
    for (value, identity) in [("", "Developer ID Application"), ("AB12", "AB12")] {
        let workspace = Workspace::new();
        let output = workspace.build(&[("MU_SIGN_IDENTITY", value)]);

        assert!(output.status.success(), "{output:?}");
        let calls = workspace.calls("codesign");
        assert_eq!(calls[0][1..3], ["--sign", identity], "{value:?}");
    }
}

#[test]
fn build_task_keeps_the_older_mu_after_a_failure() {
    for (tool, script) in [
        ("cargo", "printf stale > target/debug/mu; exit 1"),
        ("cargo", ":"),
        ("security", "exit 1"),
        ("codesign", "exit 1"),
    ] {
        let workspace = Workspace::new().tool(tool, script);
        let output = workspace.build(&[]);

        assert!(!output.status.success(), "{tool} {script}: {output:?}");
        assert_eq!(workspace.placed(), "old", "{tool} {script}");
        assert_eq!(workspace.local_files(), ["mu"], "{tool} {script}");
    }
}

#[test]
fn build_task_reports_an_unsigned_build() {
    let linux = Workspace::new().tool("uname", "echo Linux");
    let no_identity = Workspace::new().tool("security", NO_IDENTITY);
    let turned_off = Workspace::new();
    for (workspace, identity, reason) in [
        (linux, "", "on macOS only"),
        (no_identity, "", "no signing identity"),
        (turned_off, "-", "no signing identity"),
    ] {
        let output = workspace.build(&[("MU_SIGN_IDENTITY", identity)]);

        assert!(output.status.success(), "{output:?}");
        assert_eq!(workspace.placed(), "new", "{reason}");
        assert_eq!(workspace.calls("codesign"), Vec::<Vec<String>>::new());
        let message = stderr(&output);
        assert!(message.contains("mu is not signed"), "{message}");
        assert!(message.contains(reason), "{message}");
    }
}

#[test]
fn build_task_places_the_mu_that_cargo_built() {
    for (variable, value) in [
        ("CARGO_BUILD_TARGET", "other-target"),
        ("CARGO_TARGET_DIR", "other-dir"),
    ] {
        let workspace = Workspace::new();
        fs::write(workspace.path().join("target/debug/mu"), "stale").expect("a stale build");
        let output = workspace.build(&[(variable, value)]);

        assert!(output.status.success(), "{output:?}");
        assert_eq!(workspace.placed(), "new signed", "{variable}");
    }
}

#[test]
fn build_task_leaves_an_unchanged_build() {
    let workspace = Workspace::new();
    assert!(workspace.build(&[]).status.success());
    let first = workspace.placed_at();

    let output = workspace.build(&[]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(workspace.calls("codesign").len(), 1, "no second signature");
    assert_eq!(workspace.placed(), "new signed");
    assert_eq!(workspace.placed_at(), first);
    assert_eq!(workspace.local_files(), ["mu"]);
    assert!(stderr(&output).contains("target/local/mu is up to date"));
}

#[test]
fn build_task_places_a_changed_build() {
    type Step = fn(Workspace) -> Workspace;
    let same: Step = |workspace| workspace;
    let other_build: Step =
        |workspace| workspace.tool("cargo", &CARGO.replace("printf new", "printf other"));
    let no_identity: Step = |workspace| workspace.tool("security", NO_IDENTITY);
    let one_identity: Step = |workspace| workspace.tool("security", ONE_IDENTITY);
    let edited: Step = |workspace| {
        fs::write(workspace.path().join("target/local/mu"), "edited").expect("an edit");
        workspace
    };
    let removed: Step = |workspace| {
        fs::remove_file(workspace.path().join("target/local/mu")).expect("a removal");
        workspace
    };
    // Each case: a step before the first run, a change after it, the identity of the second run
    // and the file that it places.
    for (case, before, change, identity, placed) in [
        ("another build", same, other_build, "", "other signed"),
        ("another identity", same, same, "AB12", "new signed"),
        (
            "an identity found later",
            no_identity,
            one_identity,
            "",
            "new signed",
        ),
        ("an edited file", same, edited, "", "new signed"),
        ("a removed file", same, removed, "", "new signed"),
    ] {
        let workspace = before(Workspace::new());
        let first = workspace.build(&[]);
        assert!(first.status.success(), "{case}: {first:?}");
        let signed = workspace.calls("codesign").len();

        let workspace = change(workspace);
        let output = workspace.build(&[("MU_SIGN_IDENTITY", identity)]);

        assert!(output.status.success(), "{case}: {output:?}");
        assert_eq!(workspace.calls("codesign").len(), signed + 1, "{case}");
        assert_eq!(workspace.placed(), placed, "{case}");
    }
}

#[test]
fn build_task_stops_on_a_failed_checksum() {
    let workspace = Workspace::new();
    assert!(workspace.build(&[]).status.success());

    let workspace = workspace
        .tool("cargo", &CARGO.replace("printf new", "printf other"))
        .tool("cksum", "exit 1");
    let output = workspace.build(&[]);

    assert!(!output.status.success(), "{output:?}");
    assert_eq!(workspace.placed(), "new signed");
    assert_eq!(workspace.local_files(), ["mu"]);
}

#[test]
fn build_task_warns_on_a_failed_stamp() {
    let workspace = Workspace::new();
    fs::create_dir_all(workspace.path().join("target/local-mu.stamp"))
        .expect("a directory in the way");

    let output = workspace.build(&[]);

    assert!(output.status.success(), "{output:?}");
    assert_eq!(workspace.placed(), "new signed");
    assert!(stderr(&output).contains("stamp of this build cannot be written"));
    let again = workspace.build(&[]);
    assert!(again.status.success(), "{again:?}");
    assert_eq!(
        workspace.calls("codesign").len(),
        2,
        "the next run builds again"
    );
}
