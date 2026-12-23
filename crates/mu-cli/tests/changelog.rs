//! The change notes: the tasks `lint:changes` and `lint:change-note` of `mise.toml`, and the
//! configuration of Changie in `.changie.yaml`. The tests take changie and yq from `PATH`, so
//! run them with `mise run test`.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use cargo_metadata::semver::Version;
use proptest::prelude::*;
use proptest::test_runner::Config;

mod support;

use support::{
    TreeCopy, files_under, repo_file, repo_root, run_script, stderr, stdout, task_script,
};

const UNRELEASED: &str = ".changes/unreleased";

/// The kinds of the configuration of Changie.
fn kinds() -> Vec<String> {
    let config: serde_json::Value =
        serde_saphyr::from_str(&repo_file(".changie.yaml")).expect("the text is YAML");
    config["kinds"]
        .as_array()
        .expect("a list of kinds")
        .iter()
        .map(|kind| kind["label"].as_str().expect("a label").to_owned())
        .collect()
}

/// A copy of the files of Changie, with no unreleased note.
fn notes_tree() -> TreeCopy {
    let root = repo_root();
    let mut files: Vec<PathBuf> = [".changie.yaml", "CHANGELOG.md", "Cargo.toml"]
        .map(PathBuf::from)
        .into();
    for file in files_under(&root.join(".changes")) {
        let file = file.strip_prefix(root).expect("a file of the repository");
        if file.extension().is_none_or(|extension| extension != "yaml") {
            files.push(file.to_owned());
        }
    }
    TreeCopy::of_files(root, &files)
}

fn with_note(tree: TreeCopy, name: &str, text: &str) -> TreeCopy {
    tree.append_file(&Path::new(UNRELEASED).join(name), text)
}

fn note(kind: &str) -> String {
    format!("kind: {kind}\nbody: A change.\n")
}

/// The environment of a script: the tools of the caller, and nothing of the user's settings.
fn tool_env(home: &Path) -> Vec<(&'static str, OsString)> {
    vec![
        ("PATH", std::env::var_os("PATH").expect("a PATH")),
        ("HOME", home.into()),
        ("GIT_CONFIG_NOSYSTEM", "1".into()),
    ]
}

fn lint_changes(tree: &TreeCopy) -> Output {
    run_script(
        &task_script("lint:changes"),
        tree.root(),
        &tool_env(tree.root()),
    )
}

fn changie(tree: &TreeCopy, args: &[&str]) -> String {
    let output = Command::new("changie")
        .args(args)
        .current_dir(tree.root())
        .env_clear()
        .envs(tool_env(tree.root()))
        .output()
        .expect("changie runs");
    assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    stdout(&output).trim().to_owned()
}

/// `1.2.3`, `v1.2.3` or `v1.2.3-rc.1` as a version that compares.
fn version(text: &str) -> Version {
    let number = text.trim_start_matches('v');
    Version::parse(number).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn workspace_version(manifest: &str) -> String {
    let manifest: toml::Table = manifest.parse().expect("Cargo.toml is TOML");
    manifest["workspace"]["package"]["version"]
        .as_str()
        .expect("a version")
        .to_owned()
}

#[test]
fn a_merge_writes_the_workspace_version() {
    let dependency = "\n[workspace.dependencies.other]\nversion = \"1.0\"\n";
    let tree = notes_tree().append_file(Path::new("Cargo.toml"), dependency);
    let tree = with_note(tree, "a.yaml", &note("Fixed"));
    let manifest = tree.root().join("Cargo.toml");
    let before = fs::read_to_string(&manifest).unwrap();

    changie(&tree, &["batch", "v9.9.9"]);
    changie(&tree, &["merge"]);

    let after = fs::read_to_string(&manifest).unwrap();
    assert_eq!(workspace_version(&after), "9.9.9");
    let changed: Vec<(&str, &str)> = before
        .lines()
        .zip(after.lines())
        .filter(|(old, new)| old != new)
        .collect();
    assert_eq!(changed.len(), 1, "{changed:?}");
    assert_eq!(before.lines().count(), after.lines().count());
}

#[test]
fn no_kind_raises_the_major_number() {
    let tree = kinds().iter().fold(notes_tree(), |tree, kind| {
        with_note(tree, &format!("{kind}.yaml"), &note(kind))
    });
    let latest = version(&changie(&tree, &["latest"]));

    changie(&tree, &["batch", "auto"]);

    let next = changie(&tree, &["latest"]);
    assert_eq!(
        version(&next),
        Version::new(latest.major, latest.minor + 1, 0)
    );
}

/// The versions of the changelog, after a check that the workspace is not older than the newest.
fn released_versions(changelog: &str, manifest: &str) -> Vec<Version> {
    let versions: Vec<Version> = changelog
        .lines()
        .filter_map(|line| line.strip_prefix("## "))
        .map(|heading| {
            let heading = heading.strip_prefix('v').expect("a version with a v");
            version(heading.split_whitespace().next().expect("a version"))
        })
        .collect();

    let newest = versions.iter().max().expect("a version");
    let workspace = version(&workspace_version(manifest));
    assert!(workspace >= *newest, "{workspace} is older than {newest}");
    versions
}

#[test]
fn the_changelog_holds_the_first_version() {
    let versions = released_versions(&repo_file("CHANGELOG.md"), &repo_file("Cargo.toml"));
    assert!(versions.contains(&Version::new(0, 1, 0)), "{versions:?}");
}

/// The branch of a test version runs the tests above before its push, so they must read it.
#[test]
fn a_test_version_is_a_version_of_the_changelog() {
    let tree = with_note(notes_tree(), "a.yaml", &note("Added"));
    let test_version = "v9.9.9-rc.1";
    changie(&tree, &["batch", test_version, "--keep"]);
    changie(&tree, &["merge"]);

    let read = |file: &str| fs::read_to_string(tree.root().join(file)).unwrap();
    let manifest = read("Cargo.toml");
    let versions = released_versions(&read("CHANGELOG.md"), &manifest);
    assert!(versions.contains(&version(test_version)), "{versions:?}");
    assert_eq!(workspace_version(&manifest), "9.9.9-rc.1");
}

#[test]
fn the_notes_check_takes_a_good_tree() {
    for tree in [
        notes_tree(),
        with_note(notes_tree(), "a.yaml", &note("Added")),
    ] {
        let output = lint_changes(&tree);
        assert!(output.status.success(), "{}", stderr(&output));
    }
}

#[test]
fn the_notes_check_refuses_a_bad_tree() {
    let no_body = "cannot be read or has no body";
    let name = "the name of a change note ends in .yaml";
    let notes = [
        ("a.yaml", "kind: Added\n", no_body),
        ("a.yaml", "kind: Added\nbody: \"\"\n", no_body),
        ("a.yaml", "kind: Added\nbody: null\n", no_body),
        ("a.yaml", "kind: Added\nbody: \"   \"\n", no_body),
        ("a.yaml", "kind: Added\nbody: |\n", no_body),
        (".a.yaml", "kind: Added\n", no_body),
        (
            "a.yaml",
            "kind: Added\nbody: One.\n---\nkind: Added\nbody: Two.\n",
            "a file holds one change note",
        ),
        ("a.yaml", "kind: Other\nbody: A change.\n", "Other"),
        ("note.yml", "kind: Added\nbody: A change.\n", name),
        (".note.yml", "kind: Added\nbody: A change.\n", name),
        ("..note.yml", "kind: Added\nbody: A change.\n", name),
    ];
    for (file, text, reason) in notes {
        let output = lint_changes(&with_note(notes_tree(), file, text));
        let message = stderr(&output);
        assert!(!output.status.success(), "{file}: {text:?}");
        assert!(message.contains(reason), "{file}: {text:?}: {message}");
        assert!(
            reason != name || message.contains(file),
            "{file}: {message}"
        );
    }

    let edited = notes_tree().append_file(Path::new("CHANGELOG.md"), "* Added by hand.\n");
    let output = lint_changes(&edited);
    assert!(!output.status.success());
    assert!(
        stdout(&output).contains("Added by hand."),
        "{}",
        stdout(&output)
    );
}

/// What happens to the notes after `work` leaves `main`, which holds one note, `old.yaml`.
#[derive(Clone, Copy, Debug)]
enum History {
    Nothing,
    Adds,
    Edits,
    Deletes,
    BaseEdits,
}

/// A git repository with the branch `main` and a checked out branch `work`.
struct Repository(tempfile::TempDir);

impl Repository {
    fn new(history: History) -> Self {
        let repository = Self(tempfile::tempdir().expect("a directory"));
        fs::create_dir_all(repository.path().join(UNRELEASED)).unwrap();
        repository.git(&["init", "--quiet", "--initial-branch=main"]);
        let old = format!("{UNRELEASED}/old.yaml");
        repository.commit(&old, "kind: Added\nbody: Old.\n");
        repository.git(&["switch", "--quiet", "--create", "work"]);
        repository.commit("code", "work");
        match history {
            History::Nothing => {}
            History::Adds => repository.commit(
                &format!("{UNRELEASED}/new.yaml"),
                "kind: Added\nbody: New.\n",
            ),
            History::Edits => repository.commit(&old, "kind: Added\nbody: Edited.\n"),
            History::Deletes => {
                repository.git(&["rm", "--quiet", &old]);
                repository.git(&["commit", "--quiet", "--message=delete"]);
            }
            History::BaseEdits => {
                repository.git(&["switch", "--quiet", "main"]);
                repository.commit(&old, "kind: Added\nbody: Edited on main.\n");
                repository.git(&["switch", "--quiet", "work"]);
            }
        }
        repository
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn env(&self) -> Vec<(&'static str, OsString)> {
        let mut env = tool_env(self.path());
        for role in ["AUTHOR", "COMMITTER"] {
            let (name, email) = if role == "AUTHOR" {
                ("GIT_AUTHOR_NAME", "GIT_AUTHOR_EMAIL")
            } else {
                ("GIT_COMMITTER_NAME", "GIT_COMMITTER_EMAIL")
            };
            env.push((name, "Example Person".into()));
            env.push((email, "person@example.org".into()));
        }
        env
    }

    fn git(&self, args: &[&str]) {
        let status = Command::new("git")
            .args(args)
            .current_dir(self.path())
            // Git sets GIT_ variables for a hook, and they name the repository of the hook.
            .env_clear()
            .envs(self.env())
            .status()
            .expect("git runs");
        assert!(status.success(), "git {args:?}");
    }

    /// Commits `text` as the file `file`, a path relative to the root.
    fn commit(&self, file: &str, text: &str) {
        fs::write(self.path().join(file), text).unwrap();
        self.git(&["add", "--all"]);
        self.git(&["commit", "--quiet", "--message=change"]);
    }

    fn lint_change_note(&self, title: &str, body: &str) -> Output {
        let mut env = self.env();
        env.push(("PR_TITLE", title.into()));
        env.push(("PR_BODY", body.into()));
        env.push(("CHANGE_NOTE_BASE", "main".into()));
        run_script(&task_script("lint:change-note"), self.path(), &env)
    }
}

#[test]
fn a_change_that_a_user_sees_needs_a_note() {
    let repository = Repository::new(History::Nothing);
    let needs_a_note = [
        "feat(tui): x",
        "fix: x",
        "perf(core): x",
        "Feat: x",
        "refactor!: x",
        "chore(server)!: x",
        "feat(tui)!!: x",
    ];
    let needs_none = [
        "chore: x",
        "chore(openspec): archive a change",
        "chore(deps): update a crate",
        "fix(deps): update a crate",
        "fix(deps)!: update a crate",
        "feat(ci)!: x",
        "feat(docs): x",
        "fix(openspec): x",
        "fix(skills): x",
        "feat(spikes): x",
        "fix(test): x",
        "fix(tests): x",
        "docs: warn louder!",
        "refactor(server): x",
        "fixture: x",
    ];
    let cases = needs_a_note
        .map(|title| (title, false))
        .into_iter()
        .chain(needs_none.map(|title| (title, true)));
    for (title, passes) in cases {
        let output = repository.lint_change_note(title, "");
        assert_eq!(
            output.status.success(),
            passes,
            "{title}: {}",
            stderr(&output)
        );
    }

    // The exception of the body, also as a list item and with the line ends of a web form.
    for (body, passes) in [
        ("Changelog: none, a typo", true),
        ("- Changelog: none - a typo", true),
        ("Changelog: none (a typo)", true),
        ("Changelog: none: a typo", true),
        ("Changelog: none, `mise.toml` only", true),
        ("Changelog: none, \"ci\" only", true),
        ("Changelog: none, `<reason>`", false),
        ("Changelog: none — a typo", true),
        ("Changelog: none, <reason>", false),
        ("Changelog: none yet, the note comes later", false),
        ("text\r\nchangelog: None. A typo.\r\n", true),
        ("Changelog: none", false),
        ("Changelog: none\r\nmore text", false),
        ("Changelog: none, ", false),
        ("Changelog: nonetheless", false),
        ("Add the line Changelog: none, a typo", false),
        (
            repo_file(".github/pull_request_template.md").as_str(),
            false,
        ),
    ] {
        let output = repository.lint_change_note("feat: x", body);
        assert_eq!(output.status.success(), passes, "{body:?}");
    }

    for (history, code) in [
        (History::Adds, 0),
        (History::Edits, 0),
        (History::Deletes, 1),
        (History::BaseEdits, 1),
    ] {
        let output = Repository::new(history).lint_change_note("feat: x", "");
        assert_eq!(
            output.status.code(),
            Some(code),
            "{history:?}: {}",
            stderr(&output)
        );
    }
}

/// Pieces of text that run as code if a script evaluates them, with `eval` or `sh -c`.
fn shell_text() -> impl Strategy<Value = String> {
    const PIECES: &[&str] = &[
        "$(touch pwned)",
        "`touch pwned`",
        "; touch pwned",
        "&& touch pwned",
        "| touch pwned",
        "> pwned",
        "\"",
        "'",
        "\\",
        "\n",
        "-n ",
        "feat: ",
        "Changelog: none ",
        "!",
        " ",
        "x",
    ];
    prop::collection::vec(prop::sample::select(PIECES), 1..6).prop_map(|pieces| pieces.concat())
}

proptest! {
    #![proptest_config(Config::with_cases(32))]

    #[test]
    fn a_title_and_a_body_are_never_code(
        title in shell_text(),
        body in shell_text(),
        marked in any::<bool>(),
    ) {
        let repository = Repository::new(History::Nothing);
        let title = if marked { format!("feat: {title}") } else { title };

        let output = repository.lint_change_note(&title, &body);

        prop_assert!(!repository.path().join("pwned").exists(), "{title:?} {body:?}");
        prop_assert!(matches!(output.status.code(), Some(0 | 1)), "{output:?}");
    }
}
