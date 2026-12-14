//! The change notes: the tasks `lint:changes` and `lint:change-note` of `mise.toml`, and the
//! configuration of Changie in `.changie.yaml`. The tests run the tools that `mise.toml` pins.

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use proptest::prelude::*;
use proptest::test_runner::Config;

mod support;

use support::{
    TreeCopy, files_under, repo_file, repo_root, run_script, stderr, stdout, task_script,
};

const UNRELEASED: &str = ".changes/unreleased";
const KINDS: [&str; 6] = [
    "Added",
    "Changed",
    "Deprecated",
    "Removed",
    "Fixed",
    "Security",
];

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
        .output()
        .expect("changie runs");
    assert!(output.status.success(), "{args:?}: {}", stderr(&output));
    stdout(&output).trim().to_owned()
}

/// `1.2.3` or `v1.2.3` as numbers that compare.
fn version(text: &str) -> [u64; 3] {
    let parts: Vec<u64> = text
        .trim_start_matches('v')
        .split('.')
        .map(|part| part.parse().expect("a number"))
        .collect();
    parts.try_into().expect("three numbers")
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
    let tree = KINDS.iter().fold(notes_tree(), |tree, kind| {
        with_note(tree, &format!("{kind}.yaml"), &note(kind))
    });
    let [major, minor, _] = version(&changie(&tree, &["latest"]));

    changie(&tree, &["batch", "auto"]);

    let next = changie(&tree, &["latest"]);
    assert_eq!(version(&next), [major, minor + 1, 0]);
}

#[test]
fn the_changelog_holds_the_first_version() {
    let changelog = repo_file("CHANGELOG.md");
    let versions: Vec<[u64; 3]> = changelog
        .lines()
        .filter_map(|line| line.strip_prefix("## v"))
        .map(|heading| version(heading.split_whitespace().next().expect("a version")))
        .collect();

    assert!(versions.contains(&[0, 1, 0]), "{versions:?}");
    let newest = versions.into_iter().max().expect("a version");
    assert!(version(&workspace_version(&repo_file("Cargo.toml"))) >= newest);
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
    let notes = [
        ("a.yaml", "kind: Added\n"),
        ("a.yaml", "kind: Added\nbody: \"\"\n"),
        ("a.yaml", "kind: Added\nbody: null\n"),
        ("a.yaml", "kind: Added\nbody: \"   \"\n"),
        ("a.yaml", "kind: Added\nbody: |\n"),
        ("a.yaml", "kind: Other\nbody: A change.\n"),
        ("note.yml", "kind: Added\nbody: A change.\n"),
    ];
    for (name, text) in notes {
        let output = lint_changes(&with_note(notes_tree(), name, text));
        assert!(!output.status.success(), "{name}: {text:?}");
    }

    let output = lint_changes(&with_note(notes_tree(), "note.yml", &note("Added")));
    assert!(stderr(&output).contains("note.yml"), "{}", stderr(&output));

    let edited = notes_tree().append_file(Path::new("CHANGELOG.md"), "* Added by hand.\n");
    assert!(!lint_changes(&edited).status.success());
}

/// What a branch does to the notes, after a base with one note, `old.yaml`.
#[derive(Clone, Copy, Debug)]
enum Branch {
    Nothing,
    Adds,
    Edits,
    Deletes,
    BaseEdits,
}

/// A git repository with the branch `main` and a checked out branch `work`.
struct Repository(tempfile::TempDir);

impl Repository {
    fn new(branch: Branch) -> Self {
        let repository = Self(tempfile::tempdir().expect("a directory"));
        fs::create_dir_all(repository.path().join(UNRELEASED)).unwrap();
        repository.git(&["init", "--quiet", "--initial-branch=main"]);
        repository.commit("old.yaml", "kind: Added\nbody: Old.\n");
        repository.git(&["switch", "--quiet", "--create", "work"]);
        repository.commit("../../code", "work");
        match branch {
            Branch::Nothing => {}
            Branch::Adds => repository.commit("new.yaml", "kind: Added\nbody: New.\n"),
            Branch::Edits => repository.commit("old.yaml", "kind: Added\nbody: Edited.\n"),
            Branch::Deletes => {
                repository.git(&["rm", "--quiet", ".changes/unreleased/old.yaml"]);
                repository.git(&["commit", "--quiet", "--message=delete"]);
            }
            Branch::BaseEdits => {
                repository.git(&["switch", "--quiet", "main"]);
                repository.commit("old.yaml", "kind: Added\nbody: Edited on main.\n");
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

    fn commit(&self, note: &str, text: &str) {
        fs::write(self.path().join(UNRELEASED).join(note), text).unwrap();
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
    let repository = Repository::new(Branch::Nothing);
    let needs_a_note = [
        "feat(tui): x",
        "fix: x",
        "perf(core): x",
        "Feat: x",
        "refactor!: x",
        "chore(server)!: x",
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

    for (branch, passes) in [
        (Branch::Adds, true),
        (Branch::Edits, true),
        (Branch::Deletes, false),
        (Branch::BaseEdits, false),
    ] {
        let output = Repository::new(branch).lint_change_note("feat: x", "");
        assert_eq!(
            output.status.success(),
            passes,
            "{branch:?}: {}",
            stderr(&output)
        );
    }
}

/// Pieces of text that a shell reads as code when a script expands them unquoted.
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
        let repository = Repository::new(Branch::Nothing);
        let title = if marked { format!("feat: {title}") } else { title };

        let output = repository.lint_change_note(&title, &body);

        prop_assert!(!repository.path().join("pwned").exists(), "{title:?} {body:?}");
        prop_assert!(matches!(output.status.code(), Some(0 | 1)), "{output:?}");
    }
}
