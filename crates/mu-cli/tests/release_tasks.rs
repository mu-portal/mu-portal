//! The scripts of the tasks `release:gate`, `release:start` and `release:verify` in `mise.toml`,
//! with stand-ins for `gh`, `git`, `readelf` and `mu`. No test reaches GitHub or a server of `mu`.

use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::Output;

mod support;

use support::{StandIns, fails_naming, run_script, task_script};

/// The commit of the release, and another one.
const COMMIT: &str = "3f9a1c2b4d5e6f708192a3b4c5d6e7f8091a2b3c";
const OTHER_COMMIT: &str = "91c0ffee5d4e3f2a1b0c9d8e7f6a5b4c3d2e1f00";

const FINAL: &str = "v0.2.0";
const TEST_VERSION: &str = "v0.2.0-rc.1";

/// The scripts that answer the questions of the gate: the commit of the tag, the place of the
/// commit relative to `main`, and the results of `ci-ok`.
#[derive(Clone, Copy)]
struct Answers<'a> {
    refs: &'a str,
    place: &'a str,
    checks: &'a str,
}

/// A commit of `main` with a passed check, and no tag yet.
const GOOD: Answers = Answers {
    refs: "true",
    place: "echo identical",
    checks: "echo success",
};

fn gate(tag: &str, answers: Answers) -> (StandIns, Output) {
    let Answers {
        refs,
        place,
        checks,
    } = answers;
    let tools = StandIns::new();
    tools.file("bin/git", refs);
    tools.file(
        "bin/gh",
        &format!(
            "case \"$2\" in\n  repos/owner/name/compare/main...{COMMIT}) {place} ;;\n  repos/owner/name/commits/{COMMIT}/check-runs?*) {checks} ;;\n  *) exit 98 ;;\nesac"
        ),
    );
    let output = tools.run(
        &task_script("release:gate"),
        &[
            ("RELEASE_TAG", tag),
            ("RELEASE_COMMIT", COMMIT),
            ("GITHUB_REPOSITORY", "owner/name"),
        ],
    );
    (tools, output)
}

#[test]
fn a_checked_commit_of_main() {
    for place in ["echo identical", "echo behind"] {
        let (_, output) = gate(FINAL, Answers { place, ..GOOD });
        assert!(output.status.success(), "{place}: {output:?}");
    }
}

#[test]
fn a_commit_outside_main() {
    for place in ["echo ahead", "echo diverged"] {
        let (_, output) = gate(FINAL, Answers { place, ..GOOD });
        fails_naming(&output, &["A final version comes from main"]);
    }
}

#[test]
fn a_check_that_did_not_pass() {
    for checks in [
        "echo failure",
        "echo cancelled",
        "echo in_progress",
        "true",
        "printf 'success\\nfailure\\n'",
    ] {
        let (_, output) = gate(FINAL, Answers { checks, ..GOOD });
        fails_naming(&output, &["ci-ok"]);
    }
}

/// A question can fail after it printed a good answer, so each bad script prints one first.
#[test]
fn gate_fails_with_no_answer() {
    for answers in [
        Answers {
            refs: "exit 1",
            ..GOOD
        },
        Answers {
            place: "echo identical; exit 1",
            ..GOOD
        },
        Answers {
            checks: "echo success; exit 1",
            ..GOOD
        },
        Answers {
            place: "true",
            ..GOOD
        },
    ] {
        let (_, output) = gate(FINAL, answers);
        assert!(!output.status.success(), "{output:?}");
    }
}

#[test]
fn a_dry_run() {
    let (tools, output) = gate("dry-run", GOOD);
    assert!(output.status.success(), "{output:?}");
    assert!(tools.calls("gh").is_empty() && tools.calls("git").is_empty());
}

#[test]
fn a_test_version() {
    let outside = Answers {
        place: "echo diverged",
        checks: "echo failure",
        ..GOOD
    };
    let (_, output) = gate(TEST_VERSION, outside);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_tag_on_another_commit() {
    for tag in [FINAL, TEST_VERSION] {
        // A tag that is an object of its own has a second line, which names the commit.
        let line =
            |object: &str, mark: &str| format!("printf '{object}\\trefs/tags/{tag}{mark}\\n'");
        let object = line(OTHER_COMMIT, "");
        for refs in [
            line(OTHER_COMMIT, ""),
            format!("{}; {}", line(COMMIT, ""), line(OTHER_COMMIT, "^{}")),
        ] {
            let (_, output) = gate(
                tag,
                Answers {
                    refs: &refs,
                    ..GOOD
                },
            );
            fails_naming(&output, &[tag, OTHER_COMMIT]);
        }
        for refs in [
            line(COMMIT, ""),
            format!("{object}; {}", line(COMMIT, "^{}")),
        ] {
            let (_, output) = gate(
                tag,
                Answers {
                    refs: &refs,
                    ..GOOD
                },
            );
            assert!(output.status.success(), "{refs}: {output:?}");
        }
    }
}

#[test]
fn a_tag_that_is_no_version() {
    for tag in [
        "v2",
        "0.2.0",
        "v0.2.0-",
        "v0.2.0+1",
        "",
        "v0.2.0\nv0.2.0",
        "main",
    ] {
        let (_, output) = gate(tag, GOOD);
        fails_naming(&output, &["v<version>"]);
    }
}

/// What `gh workflow run` prints.
const RUN_ADDRESS: &str = "echo https://github.com/owner/name/actions/runs/4217";

/// Runs `release:start` for a test version. `start` answers `gh workflow run`, and `watch`
/// answers `gh run watch`.
fn start(start: &str, watch: &str) -> (StandIns, Output) {
    let tools = StandIns::new();
    tools.file(
        "bin/gh",
        &format!(
            "case \"$1 $2\" in\n  'workflow run') {start} ;;\n  'run watch') {watch} ;;\n  *) exit 98 ;;\nesac"
        ),
    );
    let output = tools.run(
        &task_script("release:start"),
        &[("RELEASE_TAG", TEST_VERSION), ("RELEASE_REF", TEST_VERSION)],
    );
    (tools, output)
}

#[test]
fn a_tag_starts_the_workflow() {
    let (tools, output) = start(RUN_ADDRESS, "true");
    assert!(output.status.success(), "{output:?}");
    let calls = tools.calls("gh");
    assert_eq!(calls.len(), 2, "one start and one wait: {calls:?}");
    assert_eq!(
        calls[0],
        [
            "workflow",
            "run",
            "release.yml",
            "--ref=v0.2.0-rc.1",
            "-f",
            "tag=v0.2.0-rc.1",
        ]
    );
    assert_eq!(calls[1][..4], ["run", "watch", "4217", "--exit-status"]);
}

#[test]
fn the_release_workflow_fails() {
    let (_, output) = start(RUN_ADDRESS, "exit 1");
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn no_run_to_wait_for() {
    for answer in [
        "exit 1",
        "true",
        "echo started",
        "echo https://github.com/owner/name/actions/runs/4217; exit 1",
    ] {
        let (tools, output) = start(answer, "true");
        assert!(!output.status.success(), "{answer}: {output:?}");
        assert_eq!(tools.calls("gh").len(), 1, "{answer}: no wait");
    }
}

const MACOS: &str = "aarch64-apple-darwin";
const LINUX: &str = "x86_64-unknown-linux-musl";
const TARGETS: [&str; 2] = [MACOS, LINUX];

/// What `mu version --verbose` prints for a good build of the release.
fn good_facts(target: &str) -> String {
    format!(
        "mu 0.2.0
commit:      3f9a1c2
commit date: 2026-01-02
built:       2026-01-02T03:04:05Z
by:          ci
profile:     release
target:      {target}
rustc:       1.90.0
"
    )
}

/// An archive of a release, whose `mu` is a stand-in.
struct Archive {
    tools: StandIns,
    target: &'static str,
}

impl Archive {
    /// An archive for `target` whose `mu` prints `facts` and runs `server` for a server verb. The
    /// `readelf` of the host finds no program interpreter.
    fn new(target: &'static str, facts: &str, server: &str) -> Self {
        let archive = Self {
            tools: StandIns::new(),
            target,
        };
        let content = archive.content();
        fs::create_dir_all(&content).expect("a directory");
        for file in ["README.md", "CHANGELOG.md", "LICENSE"] {
            fs::write(content.join(file), file).expect("a file");
        }
        // The script gives `mu` an empty environment, so the paths are in the text.
        let log = archive.tools.path().join("mu-calls");
        let environment = archive.tools.path().join("mu-environment");
        let mu = format!(
            "#!/bin/sh\n(IFS='|'; echo \"$*\") >> '{}' || exit 97\nenv >> '{}' || exit 97\nif [ \"$1\" = version ]; then\ncat <<'FACTS'\n{facts}FACTS\nexit 0\nfi\n{server}\n",
            log.display(),
            environment.display()
        );
        fs::write(content.join("mu"), mu).expect("a stand-in");
        fs::set_permissions(content.join("mu"), fs::Permissions::from_mode(0o755)).expect("a mode");
        archive.tools.file("bin/readelf", "echo LOAD");
        archive
    }

    fn good(target: &'static str) -> Self {
        Self::new(target, &good_facts(target), "true")
    }

    fn name(&self) -> String {
        format!("mu-portal-{}", self.target)
    }

    /// The directory that the archive packs.
    fn content(&self) -> PathBuf {
        self.tools.path().join("target/distrib").join(self.name())
    }

    /// Packs the archive, with each file beside its directory, and writes its checksum.
    fn pack(self) -> Self {
        let script = format!(
            "tar -czf {0}.tar.gz * && shasum -a 256 -b {0}.tar.gz > {0}.tar.gz.sha256",
            self.name()
        );
        // With this variable, the tar of macOS adds no file for the attributes of a file.
        let env = [("PATH", "/usr/bin:/bin"), ("COPYFILE_DISABLE", "1")];
        let output = run_script(&script, &self.tools.path().join("target/distrib"), &env);
        assert!(output.status.success(), "{output:?}");
        self
    }

    /// Runs the script of the task on the packed archive.
    fn verify(&self, env: &[(&str, &str)]) -> Output {
        let mut all = vec![
            ("RELEASE_TARGET", self.target),
            ("RELEASE_COMMIT", COMMIT),
            ("RELEASE_VERSION", FINAL),
        ];
        all.extend_from_slice(env);
        self.tools.run(&task_script("release:verify"), &all)
    }

    /// The arguments of each call of the stand-in for `mu`.
    fn calls(&self) -> Vec<Vec<String>> {
        fs::read_to_string(self.tools.path().join("mu-calls"))
            .unwrap_or_default()
            .lines()
            .map(|line| line.split('|').map(str::to_owned).collect())
            .collect()
    }

    /// The first two arguments of each call of a server verb.
    fn server_verbs(&self) -> Vec<String> {
        self.calls()
            .iter()
            .filter(|call| call[0] == "server")
            .map(|call| call[1].clone())
            .collect()
    }
}

#[test]
fn a_good_archive() {
    for target in TARGETS {
        let archive = Archive::good(target).pack();
        let output = archive.verify(&[]);
        assert!(output.status.success(), "{target}: {output:?}");
        assert_eq!(archive.server_verbs(), ["start", "status", "stop"]);
    }
}

#[test]
fn a_bad_archive() {
    let changed = Archive::good(MACOS).pack();
    let path = changed.content().with_file_name(changed.name() + ".tar.gz");
    let mut bytes = fs::read(&path).expect("the archive");
    bytes.push(0);
    fs::write(&path, bytes).expect("the archive");
    fails_naming(&changed.verify(&[]), &["checksum"]);

    let missing = Archive::good(MACOS);
    fs::remove_file(missing.content().join("LICENSE")).expect("a file");
    fails_naming(&missing.pack().verify(&[]), &["other files"]);

    let more = Archive::good(MACOS);
    fs::write(more.content().join("install.sh"), "").expect("a file");
    fails_naming(&more.pack().verify(&[]), &["other files", "install.sh"]);

    let beside = Archive::good(MACOS);
    fs::write(beside.content().with_file_name("install.sh"), "").expect("a file");
    fails_naming(&beside.pack().verify(&[]), &["other files", "install.sh"]);
}

#[test]
fn a_wrong_build() {
    for (good, wrong, field) in [
        ("mu 0.2.0", "mu 0.1.0", "version"),
        ("3f9a1c2\n", "91c0ffe\n", "commit"),
        ("3f9a1c2\n", "3f9a1c2 (dirty)\n", "commit"),
        ("commit:      3f9a1c2\n", "", "commit"),
        (MACOS, LINUX, "target"),
        ("release\n", "debug\n", "profile"),
        ("ci\n", "local\n", "builder"),
    ] {
        let facts = good_facts(MACOS).replacen(good, wrong, 1);
        let archive = Archive::new(MACOS, &facts, "true").pack();
        fails_naming(&archive.verify(&[]), &[&format!("The {field} of mu")]);
        assert!(archive.server_verbs().is_empty(), "{wrong}: no server");
    }
}

#[test]
fn a_linux_binary_that_is_not_static() {
    let interpreter = |target| {
        let archive = Archive::good(target).pack();
        archive.tools.file("bin/readelf", "echo INTERP");
        archive.verify(&[])
    };
    fails_naming(&interpreter(LINUX), &["not static"]);
    let macos = interpreter(MACOS);
    assert!(macos.status.success(), "{macos:?}");

    let unread = Archive::good(LINUX).pack();
    unread.tools.file("bin/readelf", "echo LOAD; exit 1");
    let output = unread.verify(&[]);
    assert!(!output.status.success(), "{output:?}");
}

#[test]
fn a_server_that_does_not_work() {
    for verb in ["start", "status", "stop"] {
        let server = format!("[ \"$2\" != {verb} ]");
        let archive = Archive::new(MACOS, &good_facts(MACOS), &server).pack();
        let output = archive.verify(&[]);
        assert!(!output.status.success(), "{verb}: {output:?}");
        // A server that started does not stay behind.
        let verbs = archive.server_verbs();
        assert_eq!(verbs.last().map(String::as_str), Some("stop"), "{verb}");
    }
}

#[test]
fn verify_names_its_own_server() {
    let archive = Archive::good(MACOS).pack();
    let output = archive.verify(&[
        ("HOME", "/outside/home"),
        ("MU_SOCKET", "/outside/socket"),
        ("MU_SERVER", "unix:///outside/server"),
        ("MU_CONFIG", "/outside/config"),
        ("MU_JOURNAL_FILE", "/outside/journal"),
        ("XDG_DATA_HOME", "/outside/data"),
        ("XDG_CACHE_HOME", "/outside/cache"),
        ("XDG_CONFIG_HOME", "/outside/settings"),
    ]);
    assert!(output.status.success(), "{output:?}");

    let calls = archive.calls();
    let servers: Vec<_> = calls.iter().filter(|call| call[0] == "server").collect();
    let Some(work) = servers[0][3]
        .strip_prefix("unix://")
        .and_then(|socket| socket.strip_suffix("/s.sock"))
    else {
        panic!("the start names a socket: {servers:?}");
    };
    assert!(work.starts_with("/tmp/mu."), "{work}");
    for call in &servers {
        assert_eq!(call[2..4], ["--server", &format!("unix://{work}/s.sock")]);
    }
    assert_eq!(servers[0][4..], ["--config", &format!("{work}/config")]);

    let environment = fs::read_to_string(archive.tools.path().join("mu-environment"))
        .expect("the environment of the calls");
    assert!(!environment.contains("/outside"), "{environment}");
    let homes = environment.lines().filter(|line| line.starts_with("HOME="));
    let homes: Vec<&str> = homes.collect();
    assert_eq!(homes, vec![format!("HOME={work}/home"); calls.len()]);
}
