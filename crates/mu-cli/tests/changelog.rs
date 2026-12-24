//! The change notes: the tasks `lint:changes` and `lint:change-note` of `mise.toml`. The tests
//! take changie and yq from `PATH`, so run them with `mise run test`.

use std::ffi::OsString;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use proptest::prelude::*;
use proptest::test_runner::Config;

mod support;

use support::{TreeCopy, repo_root, run_script, stderr, stdout, task_script};

const UNRELEASED: &str = ".changes/unreleased";

// The header and the one version file of a made-up project. `CHANGELOG` is exactly what
// `changie merge` writes from them, with each blank line.
const HEADER: &str = "# Changelog\n";
const VERSION: &str = "## v0.1.0 - 2026-01-02\n### Added\n* The first version.\n";
const CHANGELOG: &str =
    "# Changelog\n\n\n## v0.1.0 - 2026-01-02\n### Added\n* The first version.\n";

/// A made-up tree with the configuration of Changie and no unreleased note.
fn notes_tree() -> TreeCopy {
    TreeCopy::of_files(repo_root(), &[".changie.yaml"])
        .append_file(&Path::new(UNRELEASED).join(".gitkeep"), "")
        .append_file(Path::new(".changes/header.tpl.md"), HEADER)
        .append_file(Path::new(".changes/v0.1.0.md"), VERSION)
        .append_file(Path::new("CHANGELOG.md"), CHANGELOG)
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
