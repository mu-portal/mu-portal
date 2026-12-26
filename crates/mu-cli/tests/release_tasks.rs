//! The scripts of the tasks of a release in `mise.toml`, with stand-ins for the tools that they
//! call and for `mu`. No test reaches GitHub, Apple or a server of `mu`, and none signs a file.

use std::fs;
use std::ops::Deref;
use std::os::unix::fs::PermissionsExt as _;
use std::path::PathBuf;
use std::process::Output;

use serde_json::{Value as Json, json};

mod support;

use support::{
    PACKAGE_IDENTIFIER, SIGNING_IDENTIFIER, StandIns, fails_naming, repo_file, run_script, stderr,
    task_script,
};

/// The commit of the release, and another one.
const COMMIT: &str = "3f9a1c2b4d5e6f708192a3b4c5d6e7f8091a2b3c";
const OTHER_COMMIT: &str = "91c0ffee5d4e3f2a1b0c9d8e7f6a5b4c3d2e1f00";

const FINAL: &str = "v0.2.0";
const TEST_VERSION: &str = "v0.2.0-rc.1";

/// The scripts that answer the questions of the gate: the commit of the tag, the place of the
/// commit relative to `main`, the results of `ci-ok`, and the script of the Rust check.
#[derive(Clone, Copy)]
struct Answers<'a> {
    refs: &'a str,
    place: &'a str,
    checks: &'a str,
    rust: &'a str,
}

/// A commit of `main` with a passed check, and no tag yet.
const GOOD: Answers = Answers {
    refs: "true",
    place: "echo identical",
    checks: "echo success",
    rust: "true",
};

fn gate(tag: &str, answers: Answers) -> (StandIns, Output) {
    let Answers {
        refs,
        place,
        checks,
        rust,
    } = answers;
    let tools = StandIns::new();
    // Another question gets no answer, so a test sees a wrong one.
    tools.file(
        "bin/git",
        &format!(
            "[ \"$*\" = 'ls-remote origin refs/tags/{tag} refs/tags/{tag}^{{}}' ] || exit 98\n{refs}"
        ),
    );
    tools.file(
        "bin/gh",
        &format!(
            "case \"$*\" in\n  'api repos/owner/name/compare/main...{COMMIT} --jq .status') {place} ;;\n  'api repos/owner/name/commits/{COMMIT}/check-runs?check_name=ci-ok&filter=latest --jq .check_runs[] | .conclusion // .status') {checks} ;;\n  *) exit 98 ;;\nesac"
        ),
    );
    tools.file(
        "bin/uv",
        &format!("[ \"$*\" = 'run --script scripts/rust_check.py' ] || exit 98\n{rust}"),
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

#[test]
fn the_gate_needs_the_rust_check() {
    let refused = Answers {
        rust: "exit 1",
        ..GOOD
    };
    let (tools, output) = gate(FINAL, refused);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(tools.calls("uv").len(), 1);

    let (tools, output) = gate(TEST_VERSION, refused);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(tools.calls("uv").len(), 0, "no question");
}

/// A question can fail after it gave a good answer, so the answer alone proves nothing. For the
/// tag, the good answer is empty. The last case is a question that passes with no answer.
#[test]
fn gate_fails_with_no_answer() {
    for (questions, answers) in [
        (
            0,
            Answers {
                refs: "exit 1",
                ..GOOD
            },
        ),
        (
            1,
            Answers {
                place: "echo identical; exit 1",
                ..GOOD
            },
        ),
        (
            2,
            Answers {
                checks: "echo success; exit 1",
                ..GOOD
            },
        ),
        (
            1,
            Answers {
                place: "true",
                ..GOOD
            },
        ),
    ] {
        let (tools, output) = gate(FINAL, answers);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert_eq!(tools.calls("gh").len(), questions, "no later question");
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
            // git also answers with a longer name that ends in the same way.
            format!("printf '{OTHER_COMMIT}\\trefs/tags/x/refs/tags/{tag}\\n'"),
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

/// Answers as `gh workflow run` does, with the address of the run.
const RUN_ADDRESS: &str = "echo https://github.com/owner/name/actions/runs/4217";

/// Runs `release:start` for a test version. `start` answers `gh workflow run`, `watch` answers
/// `gh run watch`, `result` gives the result of the run, and `commit` gives its commit.
fn start(start: &str, watch: &str, result: &str, commit: &str) -> (StandIns, Output) {
    let tools = StandIns::new();
    tools.file("bin/sleep", "true");
    tools.file(
        "bin/gh",
        &format!(
            "case \"$1 $2 $5\" in\n  'workflow run '*) {start} ;;\n  'run watch '*) {watch} ;;\n  'run view conclusion') {result} ;;\n  'run view headSha') {commit} ;;\n  *) exit 98 ;;\nesac"
        ),
    );
    let output = tools.run(
        &task_script("release:start"),
        &[
            ("RELEASE_TAG", TEST_VERSION),
            ("RELEASE_REF", TEST_VERSION),
            ("RELEASE_COMMIT", COMMIT),
        ],
    );
    (tools, output)
}

#[test]
fn a_tag_starts_the_workflow() {
    let (tools, output) = start(RUN_ADDRESS, "true", "exit 98", &format!("echo {COMMIT}"));
    assert!(output.status.success(), "{output:?}");
    let calls = tools.calls("gh");
    assert_eq!(calls.len(), 3, "a start, a wait and a question: {calls:?}");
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
    assert_eq!(
        calls[2],
        [
            "run", "view", "4217", "--json", "headSha", "--jq", ".headSha"
        ]
    );
}

#[test]
fn a_run_of_another_commit() {
    let other = "b".repeat(40);
    let (_tools, output) = start(RUN_ADDRESS, "true", "exit 98", &format!("echo {other}"));
    fails_naming(&output, &[&other, COMMIT]);
    for answer in ["true", "exit 1", &format!("echo {COMMIT}; exit 1")] {
        let (_tools, output) = start(RUN_ADDRESS, "true", "exit 98", answer);
        assert!(!output.status.success(), "{answer}: {output:?}");
    }
}

#[test]
fn the_release_workflow_fails() {
    for result in ["failure", "cancelled"] {
        let (tools, output) = start(
            RUN_ADDRESS,
            "exit 1",
            &format!("echo {result}"),
            &format!("echo {COMMIT}"),
        );
        fails_naming(&output, &["can still go out"]);
        assert_eq!(
            tools.calls("gh").len(),
            3,
            "{result}: a start, a wait and a question"
        );
    }
}

/// `gh run watch` stops at the first request that fails.
#[test]
fn a_wait_that_breaks_off() {
    let first_fails = "[ -e waited ] || { touch waited; exit 1; }";
    for (watch, result, waits) in [
        (first_fails, "echo", 2),
        (first_fails, "exit 1", 2),
        ("exit 1", "echo success", 1),
    ] {
        let (tools, output) = start(RUN_ADDRESS, watch, result, &format!("echo {COMMIT}"));
        assert!(output.status.success(), "{watch}, {result}: {output:?}");
        let calls = tools.calls("gh");
        let count = |verb: &str| calls.iter().filter(|call| call[1] == verb).count();
        assert_eq!(count("watch"), waits, "{watch}, {result}: {calls:?}");
        assert_eq!(calls[0][0], "workflow");
        assert_eq!(count("run"), 1, "{watch}, {result}: one start");
    }
}

#[test]
fn github_does_not_answer() {
    for result in ["echo", "exit 1"] {
        let (_tools, output) = start(RUN_ADDRESS, "exit 1", result, &format!("echo {COMMIT}"));
        fails_naming(&output, &["can still go out"]);
    }
}

#[test]
fn no_run_to_wait_for() {
    for answer in [
        "exit 1",
        "true",
        "echo started",
        "echo https://github.com/owner/name/actions/runs/4217; exit 1",
    ] {
        let (tools, output) = start(answer, "true", "exit 98", &format!("echo {COMMIT}"));
        fails_naming(&output, &["can still go out"]);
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

/// Answers each server verb as a stop that worked.
const GOOD_SERVER: &str = "echo stopped";

/// The one call of `mu` before a server starts.
const FACTS_CALL: [[&str; 2]; 1] = [["version", "--verbose"]];

const LICENSES_FILE: &str = "THIRD-PARTY-LICENSES.txt";

/// The lines of the license texts that `release:verify` asks for.
const NAMED_PARTS: &str = "- luau0-src 0.24.1
== The license files of the crates
== The standard library of Rust
== musl
== The C++ library of LLVM
";

/// The files that the package installs.
const PACKED: [&str; 5] = [
    "usr/local/bin/mu",
    "usr/local/share/doc/mu-portal/CHANGELOG.md",
    "usr/local/share/doc/mu-portal/LICENSE",
    "usr/local/share/doc/mu-portal/README.md",
    "usr/local/share/doc/mu-portal/THIRD-PARTY-LICENSES.txt",
];

/// What `codesign` prints for a signature of a release.
const GOOD_SIGNATURE: &str = "Identifier=io.github.mu-portal.mu-portal
CodeDirectory v=20500 size=111166 flags=0x10000(runtime) hashes=3468+2 location=embedded
";

/// The stand-ins for the tools of macOS. Each one finds a good file.
const MACOS_CHECKS: [(&str, &str); 4] = [
    ("codesign", "[ \"$1\" != --display ] || cat signature >&2"),
    (
        "pkgutil",
        r#"case "$1" in
  --expand-full) cp -R package "$3" ;;
  *) echo "1. Developer ID Installer: Example Person (ABCDE12345)" ;;
esac"#,
    ),
    ("xcrun", "true"),
    ("spctl", "true"),
];

/// The content of an archive of a release, whose `mu` is a stand-in.
struct Archive {
    tools: StandIns,
    target: &'static str,
}

impl Archive {
    /// An archive for `target` whose `mu` prints `facts` and runs `server` for a server verb. The
    /// stand-in for `readelf` finds no program interpreter.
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
        fs::write(content.join(LICENSES_FILE), NAMED_PARTS).expect("a file");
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
        write(&archive.tools, "signature", GOOD_SIGNATURE);
        for (tool, script) in MACOS_CHECKS {
            archive.tools.file(&format!("bin/{tool}"), script);
        }
        archive
    }

    fn good(target: &'static str) -> Self {
        Self::new(target, &good_facts(target), GOOD_SERVER)
    }

    fn name(&self) -> String {
        format!("mu-portal-{}", self.target)
    }

    /// The directory that the archive packs.
    fn content(&self) -> PathBuf {
        self.tools.path().join("target/distrib").join(self.name())
    }

    /// Packs the archive, with each file beside its directory, and writes its checksum.
    fn pack(self) -> Packed {
        let script = format!(
            "tar -czf {0}.tar.gz * && shasum -a 256 -b {0}.tar.gz > {0}.tar.gz.sha256",
            self.name()
        );
        // With this variable, the tar of macOS adds no file for the attributes of a file.
        let env = [("PATH", "/usr/bin:/bin"), ("COPYFILE_DISABLE", "1")];
        let output = run_script(&script, &self.tools.path().join("target/distrib"), &env);
        assert!(output.status.success(), "{output:?}");
        if self.target == MACOS {
            self.pack_package();
        }
        Packed(self)
    }

    /// Writes a package with its checksum, and the files that the stand-in for `pkgutil` unpacks.
    fn pack_package(&self) {
        for file in ["Distribution", "mu.pkg/Bom", "mu.pkg/PackageInfo"] {
            write(&self.tools, &format!("package/{file}"), file);
        }
        for file in PACKED {
            let to = self.packed(file);
            fs::create_dir_all(to.parent().expect("a parent")).expect("a directory");
            let from = self.content().join(to.file_name().expect("a name"));
            if from.exists() {
                fs::copy(from, to).expect("a file");
            }
        }
        // macOS adds such a file for the attributes of another one.
        write(&self.tools, "package/mu.pkg/Payload/usr/local/bin/._mu", "");
        let script = "echo package > mu-portal-aarch64-apple-darwin.pkg && shasum -a 256 -b mu-portal-aarch64-apple-darwin.pkg > mu-portal-aarch64-apple-darwin.pkg.sha256";
        let env = [("PATH", "/usr/bin:/bin")];
        let output = run_script(script, &self.tools.path().join("target/distrib"), &env);
        assert!(output.status.success(), "{output:?}");
    }

    /// The path of a file that the package installs.
    fn packed(&self, file: &str) -> PathBuf {
        self.tools.path().join("package/mu.pkg/Payload").join(file)
    }
}

/// An archive with its checksum, which the script of the task can check.
struct Packed(Archive);

impl Deref for Packed {
    type Target = Archive;

    fn deref(&self) -> &Archive {
        &self.0
    }
}

impl Packed {
    /// Runs the script of the task on the archive.
    fn verify(&self, env: &[(&str, &str)]) -> Output {
        let mut all = vec![
            ("RELEASE_TAG", FINAL),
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
            .expect("the script called mu")
            .lines()
            .map(|line| line.split('|').map(str::to_owned).collect())
            .collect()
    }

    /// Whether the script started `mu`.
    fn started(&self) -> bool {
        self.tools.path().join("mu-calls").exists()
    }

    /// The verb of each call of `mu server`.
    fn server_verbs(&self) -> Vec<String> {
        self.calls()
            .iter()
            .filter(|call| call[0] == "server")
            .map(|call| call[1].clone())
            .collect()
    }
}

/// Asserts that no output holds the name of a certificate. The log of a release is public.
#[track_caller]
fn names_nobody(output: &Output) {
    let words = support::stdout(output) + &stderr(output);
    for name in ["Example Person", "ABCDE12345"] {
        assert!(!words.contains(name), "{output:?}");
    }
}

#[test]
fn a_good_archive() {
    for target in TARGETS {
        let archive = Archive::good(target).pack();
        let output = archive.verify(&[]);
        assert!(output.status.success(), "{target}: {output:?}");
        assert_eq!(archive.server_verbs(), ["start", "status", "stop"]);
        names_nobody(&output);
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

    for file in ["README.md", "CHANGELOG.md", "LICENSE", LICENSES_FILE, "mu"] {
        let reason = format!("The file {file} of the archive is missing");
        let missing = Archive::good(MACOS);
        fs::remove_file(missing.content().join(file)).expect("a file");
        fails_naming(&missing.pack().verify(&[]), &[&reason]);

        let empty = Archive::good(MACOS);
        fs::write(empty.content().join(file), "").expect("a file");
        fails_naming(&empty.pack().verify(&[]), &[&reason, "is empty"]);
    }

    let other = Archive::good(MACOS).pack();
    let sums = other
        .content()
        .with_file_name(other.name() + ".tar.gz.sha256");
    let text = fs::read_to_string(&sums).expect("the checksum");
    let renamed = text.replace(&other.name(), "another");
    fs::write(&sums, renamed).expect("the checksum");
    fails_naming(&other.verify(&[]), &["names another file"]);

    let more = Archive::good(MACOS);
    fs::write(more.content().join("install.sh"), "").expect("a file");
    fails_naming(&more.pack().verify(&[]), &["exactly", "install.sh"]);

    let beside = Archive::good(MACOS);
    fs::write(beside.content().with_file_name("install.sh"), "").expect("a file");
    fails_naming(&beside.pack().verify(&[]), &["exactly", "install.sh"]);
}

#[test]
fn a_wrong_build() {
    for (good, wrong, field) in [
        ("mu 0.2.0", "mu 0.1.0", "version"),
        ("3f9a1c2\n", "91c0ffe\n", "commit"),
        ("3f9a1c2\n", "3f9a1c2 (dirty)\n", "commit"),
        ("3f9a1c2\n", "3f9\n", "commit"),
        ("commit:      3f9a1c2\n", "", "commit"),
        (MACOS, LINUX, "target"),
        ("release\n", "debug\n", "profile"),
        ("ci\n", "local\n", "builder"),
    ] {
        let facts = good_facts(MACOS).replacen(good, wrong, 1);
        let archive = Archive::new(MACOS, &facts, GOOD_SERVER).pack();
        fails_naming(&archive.verify(&[]), &[&format!("The {field} of mu")]);
        assert_eq!(archive.calls(), FACTS_CALL, "{wrong}: no server");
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

    // The first script fails after a good answer, and the second one passes with no answer.
    for script in ["echo LOAD; exit 1", "true"] {
        let unread = Archive::good(LINUX).pack();
        unread.tools.file("bin/readelf", script);
        let output = unread.verify(&[]);
        assert_eq!(output.status.code(), Some(1), "{script}: {output:?}");
        assert_eq!(unread.calls(), FACTS_CALL, "{script}: no server");
    }
}

#[test]
fn a_server_that_does_not_work() {
    for verb in ["start", "status", "stop"] {
        // A server writes its log beside its socket.
        let server = format!(
            "[ \"$2\" != start ] || echo 'the reason' > \"$(dirname \"${{4#unix://}}\")/server.log\"\n[ \"$2\" != {verb} ] && {GOOD_SERVER}"
        );
        let archive = Archive::new(MACOS, &good_facts(MACOS), &server).pack();
        // The directory goes away, so the output has the log.
        fails_naming(&archive.verify(&[]), &["the reason"]);
        // A server that started does not stay behind.
        let verbs = archive.server_verbs();
        assert_eq!(verbs.last().map(String::as_str), Some("stop"), "{verb}");
    }

    let gone = Archive::new(MACOS, &good_facts(MACOS), "echo no server runs").pack();
    fails_naming(&gone.verify(&[]), &["did not run until its stop"]);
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

/// The crates of the program in the tests of the license texts and of the SBOM.
const CRATES: &str = "luau0-src 0.24.1+luau748\nmu-cli 0.2.0\nserde 1.0.2\n";

/// A directory with the settings of a release, `CRATES` as the list of the crates for `target`,
/// and the stand-ins.
fn packaging(target: &str) -> StandIns {
    let tools = StandIns::new();
    for file in [
        "packaging/licenses/about.toml",
        "packaging/licenses/about.hbs",
        "packaging/sbom/filter.jq",
    ] {
        write(&tools, file, &repo_file(file));
    }
    write(&tools, &format!("target/crates/{target}.txt"), CRATES);
    tools
}

/// Writes a file and its directory.
fn write(tools: &StandIns, relative: &str, text: &str) {
    let path = tools.path().join(relative);
    fs::create_dir_all(path.parent().expect("a parent")).expect("a directory");
    fs::write(path, text).expect("a file");
}

/// The lists of `cargo tree` hold a tool of the build, a repeated crate and an empty line.
#[test]
fn the_crates_of_the_program() {
    let tools = StandIns::new();
    tools.file(
        "bin/cargo",
        r#"case "$*" in
  *normal,build,no-proc-macro) printf 'mu-cli v0.2.0 (/work/mu)\ncc v1.2.0\nluau0-src v0.24.1+luau748\n' ;;
  *normal,no-proc-macro) printf 'mu-cli v0.2.0 (/work/mu)\nserde v1.0.2\n\nserde v1.0.2 (*)\n' ;;
  *) exit 98 ;;
esac"#,
    );
    let output = tools.run(&task_script("release:crates"), &[("RELEASE_TARGET", LINUX)]);
    assert!(output.status.success(), "{output:?}");
    let list = tools.path().join(format!("target/crates/{LINUX}.txt"));
    assert_eq!(fs::read_to_string(list).expect("the list"), CRATES);
    for call in tools.calls("cargo") {
        assert!(
            call.join(" ").contains(&format!("--target {LINUX}")),
            "{call:?}"
        );
    }

    // The first list can come out whole before the command fails.
    tools.file("bin/cargo", "echo 'mu-cli v0.2.0'; exit 1");
    let output = tools.run(&task_script("release:crates"), &[("RELEASE_TARGET", LINUX)]);
    assert!(!output.status.success(), "{output:?}");
}

/// What the tool for the license texts writes for `CRATES`.
const LICENSE_TEXTS: &str = "== MIT License (MIT)\n\n- luau0-src 0.24.1+luau748\n- mu-cli 0.2.0\n- serde 1.0.2\n\nPermission\n";

/// The parts of the program that are no crate, with the place of each text.
const PARTS: [(&str, &str); 6] = [
    (
        "The standard library of Rust",
        "rust/share/doc/rust/COPYRIGHT-library.html",
    ),
    ("musl", "zig/lib/libc/musl/COPYRIGHT"),
    ("The C++ library of LLVM", "zig/lib/libcxx/LICENSE.TXT"),
    ("The C++ runtime of LLVM", "zig/lib/libcxxabi/LICENSE.TXT"),
    ("The unwinder of LLVM", "zig/lib/libunwind/LICENSE.TXT"),
    ("The runtime of zig", "zig/LICENSE"),
];

/// The files that the crates of `CRATES` bring. Only the first ones hold a license or a notice.
const CRATE_FILES: [(&str, &str); 9] = [
    ("luau0-src/LICENSE", "Copyright of luau"),
    ("luau0-src/luau/lua_LICENSE.txt", "Copyright of Lua"),
    ("serde/LICENSE-MIT", "Copyright of luau"),
    ("serde/NOTICE", "A notice of serde"),
    ("serde/src/THIRD_PARTY", "Other code in serde"),
    ("serde/src/license.rs", "code"),
    ("serde/README.md", "a readme"),
    ("serde/.github/LICENSE", "a hidden file"),
    ("cc/LICENSE", "a tool of the build"),
];

/// Runs `release:licenses` with `script` after the tool wrote `texts`, and with no text for the
/// parts in `without`. Gives the output and the file.
fn licenses(target: &str, texts: &str, script: &str, without: &[&str]) -> (Output, Option<String>) {
    let tools = packaging(target);
    let root = tools.path().display().to_string();
    write(&tools, "texts", texts);
    write(&tools, "target/licenses/THIRD-PARTY-LICENSES.txt", "old");
    for (name, path) in PARTS {
        if !without.contains(&name) {
            write(
                &tools,
                path,
                &format!("<p>The text of {name} &#38; more</p>\n"),
            );
        }
    }
    for (file, text) in CRATE_FILES {
        write(&tools, &format!("crates/{file}"), &format!("{text}\n"));
    }
    let place = |name: &str, version: &str| {
        json!({
            "name": name,
            "version": version,
            "manifest_path": format!("{root}/crates/{name}/Cargo.toml"),
        })
    };
    let mut packages = vec![
        place("luau0-src", "0.24.1+luau748"),
        place("mu-cli", "0.2.0"),
        place("serde", "1.0.2"),
        place("cc", "1.2.0"),
    ];
    packages.retain(|package| !without.iter().any(|name| package["name"] == *name));
    fs::create_dir_all(tools.path().join("crates/mu-cli")).expect("a directory");
    let metadata = json!({ "packages": packages });
    write(&tools, "metadata", &metadata.to_string());
    tools.file(
        "bin/cargo",
        &format!(
            "case \"$1\" in\n  fetch) exit 0 ;;\n  metadata) cat metadata; exit 0 ;;\nesac\nwhile [ \"$1\" != --output-file ]; do shift; done\ncp '{root}/texts' \"$2\"\n{script}"
        ),
    );
    tools.file("bin/rustc", &format!("echo '{root}/rust'"));
    tools.file(
        "bin/zig",
        &format!("printf '.{{\\n    .lib_dir = \"{root}/zig/lib\",\\n}}\\n'"),
    );
    let output = tools.run(
        &task_script("release:licenses"),
        &[("RELEASE_TARGET", target)],
    );
    let calls = tools.calls("cargo");
    let call = calls.get(1).expect("the call of cargo about").join(" ");
    let target = format!("--target {target}");
    // Without `--offline`, a service gives some of the texts.
    for word in ["--offline", "--fail", &target] {
        assert!(call.contains(word), "{call}");
    }
    let file = fs::read_to_string(
        tools
            .path()
            .join("target/licenses/THIRD-PARTY-LICENSES.txt"),
    );
    (output, file.ok())
}

#[test]
fn the_license_texts_hold_each_part() {
    for (target, parts) in [(MACOS, &PARTS[..1]), (LINUX, &PARTS[..])] {
        let (output, file) = licenses(target, LICENSE_TEXTS, "true", &[]);
        assert!(output.status.success(), "{target}: {output:?}");
        let file = file.expect("the file");
        assert!(file.starts_with(LICENSE_TEXTS), "{file}");
        for (name, _) in PARTS {
            let held = file.contains(&format!("\n== {name}\n\n"));
            let expected = parts.iter().any(|(part, _)| *part == name);
            assert_eq!(held, expected, "{target}: {name}");
        }
        // The text of Rust is a page, and the file is plain text.
        assert!(file.contains("\nThe text of The standard library of Rust & more\n"));
    }
}

/// The tool for the texts knows no notice, and it replaces a file that it does not know.
#[test]
fn the_license_texts_hold_the_files_of_the_crates() {
    let (output, file) = licenses(MACOS, LICENSE_TEXTS, "true", &[]);
    assert!(output.status.success(), "{output:?}");
    let file = file.expect("the file");
    let (_, part) = file
        .split_once("== The license files of the crates\n\n")
        .expect("the part");
    let (part, _) = part.split_once("== ").expect("the next part");
    assert_eq!(
        part,
        "- luau0-src 0.24.1+luau748: LICENSE
- serde 1.0.2: LICENSE-MIT

Copyright of luau


- luau0-src 0.24.1+luau748: luau/lua_LICENSE.txt

Copyright of Lua


- serde 1.0.2: NOTICE

A notice of serde


- serde 1.0.2: src/THIRD_PARTY

Other code in serde


"
    );

    let (output, file) = licenses(MACOS, LICENSE_TEXTS, "true", &["serde"]);
    fails_naming(&output, &["no directory of serde 1.0.2"]);
    assert!(file.is_none(), "no file");
}

/// Runs `release:build` with stand-ins for `dist` and `mise`. `dist` makes one of the two files
/// that it lists, and runs `script` first.
fn build(script: &str) -> (StandIns, Output) {
    let tools = StandIns::new();
    write(&tools, "target/upload/old", "");
    tools.file(
        "bin/dist",
        &format!(
            r#"{script}
case "$1" in
  build) mkdir -p target/distrib; echo archive > target/distrib/a.tar.gz; echo '{{"made":1}}' ;;
  *) [ "$(cat "$3")" = '{{"made":1}}' ] && printf 'target/distrib/a.tar.gz\ntarget/distrib/b\n' ;;
esac"#
        ),
    );
    tools.file(
        "bin/mise",
        &format!("mkdir -p target/distrib; echo SBOM > target/distrib/mu-portal-{LINUX}.cdx.json"),
    );
    let env = [("RELEASE_TARGET", LINUX), ("RELEASE_VERSION", FINAL)];
    let output = tools.run(&task_script("release:build"), &env);
    (tools, output)
}

#[test]
fn the_build_uploads_its_files() {
    let (tools, output) = build("mkdir -p target/distrib; echo checksum > target/distrib/b");
    assert!(output.status.success(), "{output:?}");
    let list = "cd target/upload && for file in *; do echo \"$file: $(cat \"$file\")\"; done";
    let list = run_script(list, tools.path(), &[("PATH", "/usr/bin:/bin")]);
    assert_eq!(
        support::stdout(&list),
        format!(
            "a.tar.gz: archive\nb: checksum\nmu-portal-{LINUX}.cdx.json: SBOM\n{LINUX}-dist-manifest.json: {{\"made\":1}}\n"
        )
    );
    let target = format!("--target={LINUX}");
    assert_eq!(
        tools.calls("dist")[0],
        [
            "build",
            "--artifacts=local",
            &target,
            "--tag=v0.2.0",
            "--output-format=json"
        ]
    );
    assert_eq!(tools.calls("mise"), [["run", "release:sbom"]]);

    // `dist` lists a file that is not there, or fails.
    for script in ["true", "[ \"$1\" != build ] || exit 1"] {
        let (_, output) = build(script);
        assert!(!output.status.success(), "{script}: {output:?}");
    }
}

#[test]
fn a_crate_with_no_license_text() {
    let (output, file) = licenses(MACOS, LICENSE_TEXTS, "exit 1", &[]);
    assert!(!output.status.success() && file.is_none(), "{output:?}");

    let without_luau = LICENSE_TEXTS.replace("- luau0-src 0.24.1+luau748\n", "");
    let other_release = LICENSE_TEXTS.replace("serde 1.0.2", "serde 1.0.3");
    for (texts, name) in [
        (without_luau.as_str(), "luau0-src 0.24.1+luau748"),
        (other_release.as_str(), "serde 1.0.2"),
    ] {
        let (output, file) = licenses(MACOS, texts, "true", &[]);
        fails_naming(&output, &[name]);
        assert!(file.is_none(), "no file");
    }

    let no_text = "This license has no text.";
    assert!(repo_file("packaging/licenses/about.hbs").contains(no_text));
    let empty = LICENSE_TEXTS.replace("Permission", no_text);
    fails_naming(&licenses(MACOS, &empty, "true", &[]).0, &["has no text"]);

    for (name, _) in PARTS {
        let (output, file) = licenses(LINUX, LICENSE_TEXTS, "true", &[name]);
        fails_naming(&output, &[name]);
        assert!(file.is_none(), "no file");
    }
}

/// An entry of the SBOM tool for a crate from the registry.
fn component(name: &str, version: &str) -> Json {
    json!({
        "bom-ref": format!("registry+https://example.com#{name}@{version}"),
        "name": name,
        "version": version,
        "purl": format!("pkg:cargo/{name}@{version}"),
        "licenses": [{ "expression": "MIT" }],
    })
}

/// The SBOM of the tool for `CRATES`, with a tool of the build, another release of a crate, and
/// the path of the checkout, `@ROOT@`, at each place where the tool writes it.
fn raw_sbom() -> Json {
    let root = "path+file://@ROOT@/crates/mu-cli#0.2.0";
    let mut own = component("mu-core", "0.2.0");
    own["bom-ref"] = json!("path+file://@ROOT@/crates/mu-core#0.2.0");
    own["purl"] = json!("pkg:cargo/mu-core@0.2.0?download_url=file://../mu-core");
    let (serde, old, luau, cc) = (
        component("serde", "1.0.2"),
        component("serde", "0.9.0"),
        component("luau0-src", "0.24.1+luau748"),
        component("cc", "1.2.0"),
    );
    json!({
        "metadata": { "component": { "bom-ref": root, "name": "mu", "version": "0.2.0" } },
        "dependencies": [
            { "ref": root, "dependsOn": [own["bom-ref"], serde["bom-ref"], old["bom-ref"]] },
            { "ref": own["bom-ref"], "dependsOn": [luau["bom-ref"], cc["bom-ref"]] },
            { "ref": cc["bom-ref"] },
            { "ref": serde["bom-ref"] },
        ],
        "components": [own, serde, old, luau, cc],
    })
}

/// Runs `release:sbom` with `raw` as the answer of the tool. Gives the output and the SBOM.
fn sbom(raw: &Json) -> (Output, Option<String>) {
    let tools = packaging(MACOS);
    write(
        &tools,
        &format!("target/crates/{MACOS}.txt"),
        &CRATES.replace("serde", "mu-core 0.2.0\nserde"),
    );
    // The shell gives the path with each link followed, as `$PWD` has it in a checkout.
    let root = fs::canonicalize(tools.path()).expect("the path");
    let text = raw
        .to_string()
        .replace("@ROOT@", &root.display().to_string());
    write(&tools, "raw", &text);
    fs::create_dir_all(tools.path().join("crates/mu-cli")).expect("a directory");
    tools.file(
        "bin/cargo-cyclonedx",
        "cp raw crates/mu-cli/mu_bin.cdx.json",
    );
    let output = tools.run(&task_script("release:sbom"), &[("RELEASE_TARGET", MACOS)]);
    let left = tools.path().join("crates/mu-cli/mu_bin.cdx.json");
    assert!(!left.exists(), "no file stays in the tree");
    let file = tools
        .path()
        .join(format!("target/distrib/mu-portal-{MACOS}.cdx.json"));
    (output, fs::read_to_string(file).ok())
}

#[test]
fn only_the_crates_of_the_binary() {
    let (output, file) = sbom(&raw_sbom());
    assert!(output.status.success(), "{output:?}");
    let file = file.expect("the SBOM");
    let made: Json = serde_json::from_str(&file).expect("JSON");
    let entries = made["components"].as_array().expect("the crates");
    let named: Vec<String> = entries
        .iter()
        .map(|entry| format!("{} {}", entry["name"], entry["version"]).replace('"', ""))
        .collect();
    assert_eq!(
        named,
        ["mu-core 0.2.0", "serde 1.0.2", "luau0-src 0.24.1+luau748"]
    );
    let dependencies = made["dependencies"].to_string();
    assert!(!dependencies.contains("#cc@") && !dependencies.contains("serde@0.9.0"));
    assert_eq!(made["dependencies"].as_array().map(Vec::len), Some(3));
}

#[test]
fn a_crate_is_missing_from_the_sbom() {
    let mut short = raw_sbom();
    short["components"]
        .as_array_mut()
        .expect("a list")
        .remove(3);
    let (output, file) = sbom(&short);
    fails_naming(&output, &["luau0-src 0.24.1+luau748"]);
    assert!(file.is_none(), "no file");

    for licenses in [json!([]), Json::Null] {
        let mut bare = raw_sbom();
        bare["components"][1]["licenses"] = licenses;
        let (output, file) = sbom(&bare);
        fails_naming(&output, &["no license", "serde 1.0.2"]);
        assert!(file.is_none(), "no file");
    }
}

#[test]
fn no_path_of_the_machine() {
    let (output, file) = sbom(&raw_sbom());
    assert!(output.status.success(), "{output:?}");
    let file = file.expect("the SBOM");
    assert!(!file.contains("file://"), "{file}");
    // The references still fit each other.
    let made: Json = serde_json::from_str(&file).expect("JSON");
    let root = "path+crates/mu-cli#0.2.0";
    assert_eq!(made["metadata"]["component"]["bom-ref"], root);
    assert_eq!(made["dependencies"][0]["ref"], root);
    let own = &made["components"][0]["bom-ref"];
    assert_eq!(made["dependencies"][0]["dependsOn"][0], *own);
    assert_eq!(made["dependencies"][1]["ref"], *own);
    assert_eq!(made["components"][0]["purl"], "pkg:cargo/mu-core@0.2.0");

    let mut other = raw_sbom();
    other["components"][1]["description"] = json!("built in @ROOT@");
    let (output, file) = sbom(&other);
    fails_naming(&output, &["a path of this machine"]);
    assert!(file.is_none(), "no file");
}

#[test]
fn the_check_refuses_a_wrong_signature() {
    // The tool, the words of the call that fails, and the file in the message.
    for (tool, call, name) in [
        ("codesign", "*'certificate leaf['*", "mu has no signature"),
        ("codesign", "*'=notarized'*", "no ticket for mu"),
        ("pkgutil", "--check-signature*", "apple-darwin.pkg"),
        ("xcrun", "'stapler validate '*", "apple-darwin.pkg"),
        ("spctl", "'--assess --type install '*", "apple-darwin.pkg"),
    ] {
        let archive = Archive::good(MACOS).pack();
        let good = MACOS_CHECKS.iter().find(|(good, _)| *good == tool);
        let (_, good) = good.expect("a stand-in");
        let script = format!("case \"$*\" in {call}) exit 3 ;; esac\n{good}");
        archive.tools.file(&format!("bin/{tool}"), &script);
        fails_naming(&archive.verify(&[]), &[name]);
        assert!(!archive.started(), "{call}: mu does not start");

        // A dry run has no certificate, so it asks for none of these.
        let dry_run = archive.verify(&[("RELEASE_TAG", "dry-run")]);
        assert!(dry_run.status.success(), "{call}: {dry_run:?}");
    }

    for tag in [FINAL, "dry-run"] {
        for (call, reason) in [
            ("'--verify --strict /'*", "The signature of mu is wrong"),
            ("'--display '*", "The signature of mu cannot be read"),
        ] {
            let broken = Archive::good(MACOS).pack();
            let script = format!(
                "case \"$*\" in {call}) exit 1 ;; esac\n{}",
                MACOS_CHECKS[0].1
            );
            broken.tools.file("bin/codesign", &script);
            fails_naming(&broken.verify(&[("RELEASE_TAG", tag)]), &[reason]);
            assert!(!broken.started(), "{call}: mu does not start");
        }
        for (good, wrong, reason) in [
            (SIGNING_IDENTIFIER, "mu-1234", "The identifier of mu"),
            ("(runtime)", "(adhoc)", "hardened runtime"),
            ("(runtime)", "(adhoc,no-runtime)", "hardened runtime"),
            ("CodeDirectory", "Other", "hardened runtime"),
        ] {
            let archive = Archive::good(MACOS).pack();
            let signature = GOOD_SIGNATURE.replacen(good, wrong, 1);
            write(&archive.tools, "signature", &signature);
            fails_naming(&archive.verify(&[("RELEASE_TAG", tag)]), &[reason]);
            assert!(!archive.started(), "{wrong}: mu does not start");
        }
    }
}

/// Without the requirement, `codesign` accepts a signature that has no certificate.
#[test]
fn verify_refuses_an_unsigned_release() {
    let requirement = format!(
        "=identifier \"{SIGNING_IDENTIFIER}\" and anchor apple generic and certificate 1[field.1.2.840.113635.100.6.2.6] exists and certificate leaf[field.1.2.840.113635.100.6.1.13] exists"
    );
    let archive = Archive::good(MACOS).pack();
    assert!(archive.verify(&[]).status.success());
    let calls = archive.tools.calls("codesign");
    let asked: Vec<&[String]> = calls
        .iter()
        .filter(|call| call.contains(&"--test-requirement".to_owned()))
        .map(|call| &call[..call.len() - 1])
        .collect();
    assert_eq!(
        asked,
        [
            ["--verify", "--strict", "--test-requirement", &requirement],
            [
                "--verify",
                "--check-notarization",
                "--test-requirement",
                "=notarized"
            ],
        ]
    );

    // The answers of macOS for a program with a signature that has no certificate.
    let unsigned = Archive::good(MACOS).pack();
    write(
        &unsigned.tools,
        "signature",
        &GOOD_SIGNATURE.replace("(runtime)", "(adhoc,runtime)"),
    );
    unsigned.tools.file(
        "bin/codesign",
        "case \"$*\" in *--test-requirement*) exit 3 ;; --display*) cat signature >&2 ;; esac",
    );
    let dry_run = unsigned.verify(&[("RELEASE_TAG", "dry-run")]);
    assert!(dry_run.status.success(), "{dry_run:?}");
    for tag in [FINAL, TEST_VERSION] {
        let output = unsigned.verify(&[("RELEASE_TAG", tag)]);
        fails_naming(&output, &["Developer ID Application"]);
    }
}

#[test]
fn the_check_gets_no_tag() {
    for target in TARGETS {
        for tag in ["", "Dry-Run", "dry-run ", "main"] {
            let archive = Archive::good(target).pack();
            let output = archive.verify(&[("RELEASE_TAG", tag)]);
            assert!(!output.status.success(), "{tag}: {output:?}");
            assert!(!archive.started(), "{tag}: mu does not start");
        }
        let archive = Archive::good(target).pack();
        let facts = [
            ("RELEASE_TARGET", target),
            ("RELEASE_COMMIT", COMMIT),
            ("RELEASE_VERSION", FINAL),
        ];
        let output = archive.tools.run(&task_script("release:verify"), &facts);
        assert!(!output.status.success(), "{output:?}");
        assert!(stderr(&output).contains("RELEASE_TAG"), "{output:?}");
    }
}

#[test]
fn the_package_holds_another_program() {
    type Change = fn(&Archive);
    let changes: [(Change, &str); 5] = [
        (
            |archive| fs::write(archive.packed(PACKED[0]), "another").expect("a file"),
            "is not the one",
        ),
        (
            |archive| {
                let mode = fs::Permissions::from_mode(0o644);
                fs::set_permissions(archive.packed(PACKED[0]), mode).expect("a mode");
            },
            "cannot be started",
        ),
        (
            |archive| write(&archive.tools, "package/mu.pkg/Scripts/postinstall", ""),
            "exactly its files",
        ),
        (
            |archive| fs::remove_file(archive.packed(PACKED[4])).expect("a file"),
            "exactly its files",
        ),
        (
            |archive| archive.tools.file("bin/pkgutil", "exit 1"),
            "cannot be unpacked",
        ),
    ];
    for (change, reason) in changes {
        let archive = Archive::good(MACOS).pack();
        change(&archive);
        for tag in [FINAL, "dry-run"] {
            let output = archive.verify(&[("RELEASE_TAG", tag)]);
            fails_naming(&output, &["mu-portal-aarch64-apple-darwin.pkg", reason]);
        }
        assert!(!archive.started(), "{reason}: mu does not start");
    }
}

#[test]
fn the_checksum_of_the_package_is_wrong() {
    let name = "mu-portal-aarch64-apple-darwin.pkg";
    let sums = format!("target/distrib/{name}.sha256");
    let differs = Archive::good(MACOS).pack();
    write(&differs.tools, &format!("target/distrib/{name}"), "changed");
    let other = Archive::good(MACOS).pack();
    write(&other.tools, &sums, "0123 *another.pkg\n");
    let missing = Archive::good(MACOS).pack();
    fs::remove_file(missing.tools.path().join(&sums)).expect("a file");
    for archive in [differs, other, missing] {
        fails_naming(&archive.verify(&[]), &["checksum", name]);
    }
}

#[test]
fn the_texts_name_the_bundled_code() {
    for (target, line, name) in [
        (MACOS, "- luau0-src 0.24.1\n", "luau0-src"),
        (LINUX, "- luau0-src 0.24.1\n", "luau0-src"),
        (
            MACOS,
            "== The standard library of Rust\n",
            "The standard library of Rust",
        ),
        (
            MACOS,
            "== The license files of the crates\n",
            "The license files of the crates",
        ),
        (LINUX, "== musl\n", "musl"),
        (
            LINUX,
            "== The C++ library of LLVM\n",
            "The C++ library of LLVM",
        ),
    ] {
        let archive = Archive::good(target);
        let texts = NAMED_PARTS.replace(line, "");
        fs::write(archive.content().join(LICENSES_FILE), texts).expect("a file");
        fails_naming(&archive.pack().verify(&[]), &["leave out", name]);
    }
    // The program for macOS holds neither musl nor this C++ library.
    let macos = Archive::good(MACOS);
    let (texts, _) = NAMED_PARTS.split_once("== musl").expect("the parts");
    fs::write(macos.content().join(LICENSES_FILE), texts).expect("a file");
    let output = macos.pack().verify(&[]);
    assert!(output.status.success(), "{output:?}");
}

/// The names of the two certificates of an invented person.
const APPLICATION: &str = "Developer ID Application: Example Person (ABCDE12345)";
const INSTALLER: &str = "Developer ID Installer: Example Person (ABCDE12345)";

/// The variables of a release. The two files are `the certificates` and the start
/// of a private key in base64.
const RELEASE_ENV: [(&str, &str); 8] = [
    ("RELEASE_TAG", "v0.2.0-rc.2"),
    ("RELEASE_VERSION", "v0.2.0-rc.2"),
    ("GITHUB_REF", "refs/tags/v0.2.0-rc.2"),
    ("MACOS_CERTIFICATES", "dGhlIGNlcnRpZmljYXRlcw=="),
    ("MACOS_CERTIFICATES_PASSWORD", "the password"),
    (
        "MACOS_NOTARY_KEY",
        "LS0tLS1CRUdJTiBQUklWQVRFIEtFWS0tLS0tCnRoZSBrZXkK", // gitleaks:allow
    ),
    ("MACOS_NOTARY_KEY_ID", "the key id"),
    ("MACOS_NOTARY_ISSUER_ID", "the issuer"),
];

/// The variables of a dry run, with no secret.
const DRY_RUN_ENV: [(&str, &str); 3] = [
    ("RELEASE_TAG", "dry-run"),
    ("RELEASE_VERSION", FINAL),
    ("GITHUB_REF", "refs/heads/release-signing"),
];

/// The stand-ins for the tools of the signature. `codesign` and the ticket add a word to the file,
/// so the order of the steps shows in it.
const SIGNING_TOOLS: [(&str, &str); 7] = [
    ("sleep", "true"),
    ("openssl", "echo 0a1b2c"),
    (
        "security",
        r#"case "$1" in
  create-keychain) : > "$4" ;;
  delete-keychain) rm "$2" ;;
  import) cat "$2" > imported ;;
  list-keychains) [ "$#" -gt 3 ] || printf '    "/Users/example person/login.keychain-db"\n' ;;
  find-identity) if [ "$2" = -v ]; then cat identities; else cat refused; fi ;;
esac"#,
    ),
    (
        "codesign",
        r#"echo "a signature by $*" >&2; for file; do :; done; printf ' signed' >> "$file""#,
    ),
    (
        "pkgbuild",
        r#"cp -R "$2" packed; for file; do :; done; echo component > "$file""#,
    ),
    (
        "productbuild",
        r#"echo "a signature by $*"; for file; do :; done; printf package > "$file""#,
    ),
    (
        "xcrun",
        r#"case "$1 $2" in
  '--find notarytool' | '--find stapler') ;;
  'notarytool submit') cat "$3" > sent; echo '{"id":"0123","status":"Accepted"}' ;;
  'stapler staple') printf ' ticket' >> "$3" ;;
  *) exit 98 ;;
esac"#,
    ),
];

/// The files of the macOS build, with the stand-ins for the tools of the signature.
struct Signing(StandIns);

impl Signing {
    fn new() -> Self {
        let signing = Self(StandIns::new());
        let name = format!("mu-portal-{MACOS}");
        for file in ["README.md", "CHANGELOG.md", "LICENSE", LICENSES_FILE, "mu"] {
            write(&signing.0, &format!("target/unsigned/{name}/{file}"), file);
        }
        let script = format!("tar -czf {name}.tar.gz {name} && rm -r {name}");
        let built = signing.0.path().join("target/unsigned");
        let env = [("PATH", "/usr/bin:/bin"), ("COPYFILE_DISABLE", "1")];
        let output = run_script(&script, &built, &env);
        assert!(output.status.success(), "{output:?}");
        for (file, text) in [
            (format!("{name}.pkg"), "the package of dist"),
            (format!("{name}.cdx.json"), "the SBOM"),
        ] {
            write(&signing.0, &format!("target/unsigned/{file}"), text);
        }
        signing.manifest(&[&format!("{name}.tar.gz"), &format!("{name}.pkg")]);
        write(
            &signing.0,
            "packaging/macos/distribution.xml",
            &repo_file("packaging/macos/distribution.xml"),
        );
        fs::create_dir(signing.0.path().join("tmp")).expect("a directory");
        signing.identities(&[APPLICATION, INSTALLER]);
        write(&signing.0, "refused", "");
        for (tool, script) in SIGNING_TOOLS {
            signing.0.file(&format!("bin/{tool}"), script);
        }
        signing
    }

    /// Writes the manifest of the build, with a checksum for each of `files`.
    fn manifest(&self, files: &[&str]) {
        let mut artifacts = json!({ "other": { "name": "other" } });
        for file in files {
            artifacts[*file] = json!({ "name": file, "checksums": { "sha256": "old" } });
        }
        let manifest = json!({ "dist_version": "1", "artifacts": artifacts });
        let path = format!("target/unsigned/{MACOS}-dist-manifest.json");
        write(&self.0, &path, &manifest.to_string());
    }

    /// Writes what `security find-identity` prints for the certificates `names`.
    fn identities(&self, names: &[&str]) {
        let mut lines: Vec<String> = (1..)
            .zip(names)
            .map(|(number, name)| format!("  {number}) 0123456789ABCDEF \"{name}\""))
            .collect();
        lines.push(format!("     {} valid identities found\n", names.len()));
        write(&self.0, "identities", &lines.join("\n"));
    }

    /// Lets the call of `tool` fail whose arguments fit the shell pattern `call`.
    fn failing(self, tool: &str, call: &str) -> Self {
        let good = SIGNING_TOOLS.iter().find(|(good, _)| *good == tool);
        let (_, good) = good.expect("a stand-in");
        let script = format!("case \"$*\" in {call}) exit 1 ;; esac\n{good}");
        self.0.file(&format!("bin/{tool}"), &script);
        self
    }

    fn sign(&self, env: &[(&str, &str)]) -> Output {
        let temporary = self.0.path().join("tmp").display().to_string();
        let mut all = vec![("TMPDIR", temporary.as_str())];
        all.extend_from_slice(env);
        self.0.run(&task_script("release:sign"), &all)
    }

    /// The file `file` of the upload, or `None` without an upload.
    fn uploaded(&self, file: &str) -> Option<String> {
        fs::read_to_string(self.0.path().join("target/upload").join(file)).ok()
    }

    /// Asserts that nothing is ready for the upload.
    #[track_caller]
    fn uploads_nothing(&self) {
        assert!(!self.0.path().join("target/upload").exists(), "no upload");
    }

    /// Asserts that the working directory is gone, and the keychain with it.
    #[track_caller]
    fn left_nothing(&self) {
        let left = fs::read_dir(self.0.path().join("tmp")).expect("the directory");
        let left: Vec<_> = left.map(|entry| entry.expect("a file").path()).collect();
        assert!(left.is_empty(), "{left:?}");
        let calls = self.0.calls("security");
        let of = |verb: &str| -> Vec<String> {
            calls
                .iter()
                .filter(|call| call[0] == verb)
                .map(|call| call[call.len() - 1].clone())
                .collect()
        };
        assert_eq!(of("create-keychain"), of("delete-keychain"));
    }
}

/// The calls of `tool` with the working directory of the script as `WORK`.
fn calls_in_work(signing: &Signing, tool: &str) -> Vec<Vec<String>> {
    let temporary = signing.0.path().join("tmp").display().to_string();
    let word = |word: &String| match word.strip_prefix(&temporary) {
        // The name of the working directory differs in each run.
        Some(rest) => {
            let (_, rest) = rest[1..].split_once('/').expect("a path in the directory");
            format!("WORK/{rest}")
        }
        None => word.clone(),
    };
    let calls = signing.0.calls(tool);
    calls
        .iter()
        .map(|call| call.iter().map(word).collect())
        .collect()
}

#[test]
fn a_release_signs_the_program() {
    let signing = Signing::new();
    let output = signing.sign(&RELEASE_ENV);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(
        calls_in_work(&signing, "codesign"),
        [[
            "--force",
            "--identifier",
            SIGNING_IDENTIFIER,
            "--options",
            "runtime",
            "--sign",
            APPLICATION,
            "--keychain",
            "WORK/release.keychain-db",
            "--timestamp",
            "WORK/archive/mu-portal-aarch64-apple-darwin/mu",
        ]]
    );
    let imported = fs::read_to_string(signing.0.path().join("imported"));
    assert_eq!(imported.expect("the certificates"), "the certificates");
    // codesign finds the chain of a certificate only through this list.
    let lists = calls_in_work(&signing, "security");
    let lists: Vec<_> = lists.iter().filter(|call| call.len() > 4).collect();
    assert!(
        lists.iter().any(|call| **call
            == [
                "list-keychains",
                "-d",
                "user",
                "-s",
                "WORK/release.keychain-db",
                "/Users/example person/login.keychain-db",
            ]),
        "{lists:?}"
    );

    // The other words of the tools stay in the log.
    names_nobody(&output);
    let log = stderr(&output);
    for kind in ["Application", "Installer"] {
        let held = log
            .lines()
            .any(|line| line.ends_with(&format!("Developer ID {kind}")));
        assert!(held, "{log}");
    }
    let mise = repo_file("mise.toml");
    for kind in ["Developer ID Application: ", "Developer ID Installer: "] {
        for (at, _) in mise.match_indices(kind) {
            let next = mise[at + kind.len()..].chars().next();
            assert!(!next.is_some_and(char::is_alphanumeric), "a name");
        }
    }
    let script = task_script("release:sign");
    let words = script.split(|c: char| !c.is_ascii_alphanumeric());
    for word in words {
        let team = word.len() == 10 && word.chars().any(|c| c.is_ascii_digit());
        let hash = word.len() == 40 && word.chars().all(|c| c.is_ascii_hexdigit());
        assert!(!team && !hash, "{word}");
    }
}

#[test]
fn a_dry_run_signs_with_no_certificate() {
    let with_secrets = [&RELEASE_ENV[..], &DRY_RUN_ENV[..]].concat();
    for env in [&DRY_RUN_ENV[..], &with_secrets] {
        let signing = Signing::new();
        let output = signing.sign(env);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            calls_in_work(&signing, "codesign"),
            [[
                "--force",
                "--identifier",
                SIGNING_IDENTIFIER,
                "--options",
                "runtime",
                "--sign",
                "-",
                "WORK/archive/mu-portal-aarch64-apple-darwin/mu",
            ]]
        );
        assert!(signing.0.calls("security").is_empty(), "no keychain");
        let xcrun = [["--find", "notarytool"], ["--find", "stapler"]];
        assert_eq!(signing.0.calls("xcrun"), xcrun, "nothing for Apple");
        let packages = signing.0.calls("productbuild");
        assert!(!packages[0].contains(&"--sign".to_owned()), "{packages:?}");
        signing.left_nothing();
    }
}

/// The build runs code of the dependencies, and the package is public.
#[test]
fn a_link_in_the_files_of_the_build() {
    let name = format!("mu-portal-{MACOS}");
    let in_archive = |link: &str| {
        format!("tar -xzf {name}.tar.gz && {link} && tar -czf {name}.tar.gz {name} && rm -r {name}")
    };
    for script in [
        in_archive(&format!("ln -sf ../../certificates.p12 {name}/README.md")),
        in_archive(&format!("ln -s ../../notary.p8 {name}/more")),
        in_archive(&format!("mv {name} real && ln -s real {name}")),
        format!("ln -sf /etc/hosts {name}.cdx.json"),
    ] {
        for env in [&RELEASE_ENV[..], &DRY_RUN_ENV[..]] {
            let signing = Signing::new();
            let built = signing.0.path().join("target/unsigned");
            let path = [("PATH", "/usr/bin:/bin"), ("COPYFILE_DISABLE", "1")];
            let output = run_script(&script, &built, &path);
            assert!(output.status.success(), "{script}: {output:?}");

            let output = signing.sign(env);
            assert!(!output.status.success(), "{script}: {output:?}");
            let error = stderr(&output);
            assert!(error.contains("hold a link"), "{script}: {error}");
            assert!(signing.0.calls("security").is_empty(), "{script}");
            assert!(signing.0.calls("codesign").is_empty(), "{script}");
            signing.uploads_nothing();
            signing.left_nothing();
        }
    }
}

#[test]
fn a_secret_is_missing() {
    let secrets = RELEASE_ENV
        .iter()
        .map(|(name, _)| *name)
        .filter(|name| name.starts_with("MACOS_"));
    for name in secrets {
        let mut unset = RELEASE_ENV.to_vec();
        unset.retain(|(other, _)| *other != name);
        let empty = [&RELEASE_ENV[..], &[(name, "")]].concat();
        for env in [unset, empty] {
            let signing = Signing::new();
            let output = signing.sign(&env);
            assert!(!output.status.success(), "{name}: {output:?}");
            let error = stderr(&output);
            assert!(error.contains(&format!("{name}:")), "{name}: {error}");
            assert!(signing.0.calls("codesign").is_empty(), "{name}");
            signing.uploads_nothing();
        }
    }
}

/// The base64 of macOS leaves out a wrong character with no error.
/// The last value is right base64, because the base64 of Linux refuses each other text.
#[test]
fn a_secret_in_the_wrong_form() {
    for (name, value, reason) in [
        ("MACOS_CERTIFICATES", "not base64!", "is not in base64"),
        (
            "MACOS_NOTARY_KEY",
            "-----BEGIN PRIVATE KEY-----\nthe key\n",
            "is not in base64",
        ),
        (
            "MACOS_NOTARY_KEY",
            "anVzdCBhIHBhc3N3b3Jk",
            "does not hold a private key",
        ),
    ] {
        let signing = Signing::new();
        let env = [&RELEASE_ENV[..], &[(name, value)]].concat();
        let output = signing.sign(&env);
        assert!(!output.status.success(), "{value}: {output:?}");
        let error = stderr(&output);
        assert!(error.contains(&format!("{name} {reason}")), "{error}");
        assert!(!error.contains(value), "{error}");
        assert!(signing.0.calls("codesign").is_empty(), "{value}");
        signing.left_nothing();
        signing.uploads_nothing();
    }
}

#[test]
fn a_release_from_a_branch() {
    for reference in [
        "refs/heads/main",
        "refs/heads/v0.2.0-rc.2",
        "refs/tags/v0.2.0",
        "",
    ] {
        let signing = Signing::new();
        let env = [&RELEASE_ENV[..], &[("GITHUB_REF", reference)]].concat();
        fails_naming(&signing.sign(&env), &["needs its tag", reference]);
        assert!(signing.0.calls("codesign").is_empty(), "{reference}");
        signing.uploads_nothing();
    }
}

#[test]
fn a_signature_that_fails() {
    for (tool, call) in [
        ("security", "import*"),
        ("codesign", "*"),
        ("productbuild", "*"),
    ] {
        let signing = Signing::new().failing(tool, call);
        let output = signing.sign(&RELEASE_ENV);
        assert!(!output.status.success(), "{tool}: {output:?}");
        signing.uploads_nothing();
    }
}

#[test]
fn one_certificate_of_each_kind() {
    let other = "Developer ID Installer: Another Person (FGHIJ67890)";
    for (names, kind) in [
        (vec![INSTALLER], "Developer ID Application"),
        (vec![APPLICATION], "Developer ID Installer"),
        (
            vec![APPLICATION, INSTALLER, other],
            "Developer ID Installer",
        ),
        (vec![], "Developer ID Application"),
    ] {
        let signing = Signing::new();
        signing.identities(&names);
        let output = signing.sign(&RELEASE_ENV);
        fails_naming(&output, &[kind, "MACOS_CERTIFICATES"]);
        assert!(!stderr(&output).contains("Person"), "{output:?}");
        assert!(signing.0.calls("codesign").is_empty(), "{names:?}");
    }
}

#[test]
fn a_certificate_that_macos_accepts_late() {
    for early in [vec![], vec![APPLICATION], vec![INSTALLER]] {
        let signing = Signing::new();
        fs::rename(
            signing.0.path().join("identities"),
            signing.0.path().join("later"),
        )
        .expect("a file");
        signing.identities(&early);
        signing.0.file("bin/sleep", "cp later identities");
        let output = signing.sign(&RELEASE_ENV);
        assert!(output.status.success(), "{early:?}: {output:?}");
        assert_eq!(signing.0.calls("sleep"), [["2"]], "{early:?}");
        assert!(!stderr(&output).contains("Person"), "{output:?}");
    }

    // The order of the two in the list says nothing, so the script does not wait.
    let signing = Signing::new();
    signing.identities(&[INSTALLER, APPLICATION]);
    let output = signing.sign(&RELEASE_ENV);
    assert!(output.status.success(), "{output:?}");
    assert!(signing.0.calls("sleep").is_empty(), "{output:?}");
}

#[test]
fn a_certificate_that_macos_never_accepts() {
    let signing = Signing::new();
    signing.identities(&[]);
    let refused = format!("  1) 0123456789ABCDEF \"{APPLICATION}\" (CSSMERR_TP_NOT_TRUSTED)\n");
    write(&signing.0, "refused", &refused);
    let output = signing.sign(&RELEASE_ENV);
    let reason = "\"Developer ID Application\" (CSSMERR_TP_NOT_TRUSTED)";
    fails_naming(&output, &[reason, "MACOS_CERTIFICATES"]);
    assert!(!stderr(&output).contains("Person"), "{output:?}");
    assert_eq!(signing.0.calls("sleep").len(), 29);
    signing.left_nothing();
    signing.uploads_nothing();
}

#[test]
fn the_content_of_the_package() {
    for (env, version) in [(&RELEASE_ENV[..], "0.2.0-rc.2"), (&DRY_RUN_ENV, "0.2.0")] {
        let signing = Signing::new();
        let output = signing.sign(env);
        assert!(output.status.success(), "{output:?}");
        assert_eq!(
            calls_in_work(&signing, "pkgbuild"),
            [[
                "--root",
                "WORK/root",
                "--install-location",
                "/",
                "--identifier",
                PACKAGE_IDENTIFIER,
                "--version",
                version,
                "WORK/packages/mu.pkg",
            ]]
        );
        let list = "cd packed && find . ! -type d | LC_ALL=C sort";
        let list = run_script(list, signing.0.path(), &[("PATH", "/usr/bin:/bin")]);
        let list = support::stdout(&list);
        assert_eq!(
            list.lines().collect::<Vec<_>>(),
            PACKED.map(|file| format!("./{file}"))
        );
        for file in PACKED {
            let packed = signing.0.path().join("packed").join(file);
            let text = fs::read_to_string(&packed).expect("a file");
            let name = file.rsplit('/').next().expect("a name");
            let expected = if name == "mu" { "mu signed" } else { name };
            assert_eq!(text, expected);
        }
    }
}

#[test]
fn apple_accepts() {
    let signing = Signing::new();
    let output = signing.sign(&RELEASE_ENV);
    assert!(output.status.success(), "{output:?}");
    let package = "WORK/finished/mu-portal-aarch64-apple-darwin.pkg";
    assert_eq!(
        calls_in_work(&signing, "productbuild"),
        [[
            "--distribution",
            "packaging/macos/distribution.xml",
            "--package-path",
            "WORK/packages",
            "--sign",
            INSTALLER,
            "--keychain",
            "WORK/release.keychain-db",
            "--timestamp",
            package,
        ]]
    );
    let calls = calls_in_work(&signing, "xcrun");
    let submit = [
        "notarytool",
        "submit",
        package,
        "--wait",
        "--timeout",
        "30m",
        "--output-format",
        "json",
        "--key",
        "WORK/notary.p8",
        "--key-id",
        "the key id",
        "--issuer",
        "the issuer",
    ];
    assert_eq!(calls[2..], [&submit[..], &["stapler", "staple", package]]);
    let sent = fs::read_to_string(signing.0.path().join("sent"));
    assert_eq!(sent.expect("the package"), "package");
    // The checksum of the test `new_checksums` belongs to this file, with its ticket.
    let uploaded = signing.uploaded("mu-portal-aarch64-apple-darwin.pkg");
    assert_eq!(uploaded.as_deref(), Some("package ticket"));
}

/// A stand-in for `xcrun` whose request to Apple runs `submit`.
fn answering(submit: &str) -> Signing {
    let signing = Signing::new();
    signing.0.file(
        "bin/xcrun",
        &format!(
            "case \"$1 $2\" in\n  'notarytool submit') {submit} ;;\n  'notarytool log') echo \"the log of $3\" ;;\nesac"
        ),
    );
    signing
}

#[test]
fn apple_refuses() {
    for end in ["", "; exit 1"] {
        for status in ["Invalid", "Rejected"] {
            let submit = format!("echo '{{\"id\":\"0123\",\"status\":\"{status}\"}}'{end}");
            let signing = answering(&submit);
            let output = signing.sign(&RELEASE_ENV);
            fails_naming(&output, &["the log of 0123", status]);
            signing.uploads_nothing();
        }
    }
}

#[test]
fn no_answer_from_apple() {
    for submit in [
        "exit 1",
        "true",
        "echo no JSON",
        "echo '{\"id\":\"0123\"}'",
        "echo '{\"id\":\"0123\",\"status\":\"In Progress\"}'; exit 1",
        "echo '{\"id\":\"0123\",\"status\":\"Accepted\"}'; exit 1",
    ] {
        let signing = answering(submit);
        let output = signing.sign(&RELEASE_ENV);
        fails_naming(&output, &["Apple did not accept"]);
        // The owner can ask Apple for a request later with its number.
        let numbered = submit.contains("0123");
        assert_eq!(stderr(&output).contains(r#"{"id":"0123""#), numbered);
        signing.uploads_nothing();
    }
}

#[test]
fn a_dry_run_asks_for_the_tools_only() {
    for tool in ["notarytool", "stapler"] {
        let signing = Signing::new().failing("xcrun", &format!("'--find {tool}'"));
        fails_naming(&signing.sign(&DRY_RUN_ENV), &[tool]);
        signing.uploads_nothing();
    }
}

#[test]
fn the_signing_leaves_nothing_behind() {
    let good = Signing::new();
    let output = good.sign(&RELEASE_ENV);
    assert!(output.status.success(), "{output:?}");
    assert_eq!(good.0.calls("security")[0][0], "create-keychain");
    good.left_nothing();

    for (tool, call) in [
        ("openssl", "*"),
        ("security", "create-keychain*"),
        ("security", "set-keychain-settings*"),
        ("security", "unlock-keychain*"),
        ("security", "import*"),
        ("security", "set-key-partition-list*"),
        ("security", "'list-keychains -d user'"),
        ("security", "'list-keychains -d user -s '*"),
        ("security", "find-identity*"),
        ("codesign", "*"),
        ("pkgbuild", "*"),
        ("productbuild", "*"),
        ("xcrun", "'notarytool submit '*"),
        ("xcrun", "'stapler staple '*"),
    ] {
        let signing = Signing::new().failing(tool, call);
        let output = signing.sign(&RELEASE_ENV);
        assert!(!output.status.success(), "{tool} {call}: {output:?}");
        signing.left_nothing();
        signing.uploads_nothing();
    }

    // GitHub stops the script while it waits for Apple. Its request ends only by a signal.
    let request = "mkfifo no-end; kill -TERM $PPID; exec cat no-end";
    let cancelled = answering(request);
    let output = cancelled.sign(&RELEASE_ENV);
    assert!(!output.status.success(), "{output:?}");
    cancelled.left_nothing();
    cancelled.uploads_nothing();

    // The files go away, even if macOS does not delete the keychain.
    let stuck = Signing::new().failing("security", "delete-keychain*");
    let output = stuck.sign(&RELEASE_ENV);
    assert!(output.status.success(), "{output:?}");
    stuck.left_nothing();
}

#[test]
fn new_checksums() {
    let archive = format!("mu-portal-{MACOS}.tar.gz");
    let package = format!("mu-portal-{MACOS}.pkg");
    for env in [&RELEASE_ENV[..], &DRY_RUN_ENV] {
        let signing = Signing::new();
        let output = signing.sign(env);
        assert!(output.status.success(), "{output:?}");
        let check = format!(
            "shasum -a 256 -c {archive}.sha256 {package}.sha256 && tar -xzf {archive} && cd mu-portal-{MACOS} && find . ! -type d | LC_ALL=C sort && cat CHANGELOG.md LICENSE README.md {LICENSES_FILE} mu"
        );
        let upload = signing.0.path().join("target/upload");
        let output = run_script(&check, &upload, &[("PATH", "/usr/bin:/bin")]);
        assert_eq!(
            support::stdout(&output),
            format!(
                "{archive}: OK\n{package}: OK\n./CHANGELOG.md\n./LICENSE\n./README.md\n./{LICENSES_FILE}\n./mu\nCHANGELOG.mdLICENSEREADME.md{LICENSES_FILE}mu signed"
            )
        );
        let manifest = signing.uploaded(&format!("{MACOS}-dist-manifest.json"));
        let manifest: Json = serde_json::from_str(&manifest.expect("a file")).expect("JSON");
        for file in [&archive, &package] {
            let sums = signing.uploaded(&format!("{file}.sha256")).expect("a file");
            let sum = manifest["artifacts"][file]["checksums"]["sha256"].as_str();
            assert_eq!(sums, format!("{} *{file}\n", sum.expect("a checksum")));
        }
        assert_eq!(manifest["artifacts"]["other"], json!({ "name": "other" }));
        let sbom = signing.uploaded(&format!("mu-portal-{MACOS}.cdx.json"));
        assert_eq!(sbom.as_deref(), Some("the SBOM"));
    }

    for (held, missing) in [(&archive, &package), (&package, &archive)] {
        let signing = Signing::new();
        signing.manifest(&[held]);
        fails_naming(&signing.sign(&DRY_RUN_ENV), &["no checksum", missing]);
        signing.uploads_nothing();
    }
}

/// The files of a release that get a proof, in the order of their names.
const PROVED: [&str; 7] = [
    "mu-portal-aarch64-apple-darwin.cdx.json",
    "mu-portal-aarch64-apple-darwin.pkg",
    "mu-portal-aarch64-apple-darwin.tar.gz",
    "mu-portal-aarch64-unknown-linux-musl.cdx.json",
    "mu-portal-aarch64-unknown-linux-musl.tar.gz",
    "mu-portal-x86_64-unknown-linux-musl.cdx.json",
    "mu-portal-x86_64-unknown-linux-musl.tar.gz",
];

/// The path of `file` in the upload of its own build.
fn uploaded_path(file: &str) -> String {
    let target = file.strip_prefix("mu-portal-").expect("a file of a build");
    let (target, _) = target.split_once('.').expect("an ending");
    format!("target/uploads/artifacts-build-local-{target}/{file}")
}

/// The uploads of the plan and of three builds, and a stand-in for `cosign` that runs `script`
/// first.
fn builds(script: &str) -> StandIns {
    let tools = StandIns::new();
    for file in PROVED {
        write(&tools, &uploaded_path(file), file);
        if !file.ends_with(".cdx.json") {
            write(&tools, &uploaded_path(&format!("{file}.sha256")), "");
        }
    }
    for target in [
        MACOS,
        "x86_64-unknown-linux-musl",
        "aarch64-unknown-linux-musl",
    ] {
        let upload = format!("target/uploads/artifacts-build-local-{target}");
        write(
            &tools,
            &format!("{upload}/{target}-dist-manifest.json"),
            "{}",
        );
    }
    let plan = "target/uploads/artifacts-plan-dist-manifest/plan-dist-manifest.json";
    write(&tools, plan, "{}");
    tools.file(
        "bin/cosign",
        &format!("{script}\n[ \"$1\" != sign-blob ] || echo proof > \"$4\""),
    );
    tools
}

fn prove(tools: &StandIns) -> Output {
    prove_with(tools, &[], &[])
}

/// Runs `release:prove` with the files `more` in the plan and the variables `env`.
fn prove_with(tools: &StandIns, more: &[&str], env: &[(&str, &str)]) -> Output {
    let mut artifacts = vec!["sha256.sum".to_owned()];
    artifacts.extend(more.iter().map(|file| (*file).to_owned()));
    for file in PROVED.iter().filter(|file| !file.ends_with(".cdx.json")) {
        artifacts.extend([(*file).to_owned(), format!("{file}.sha256")]);
    }
    let plan = json!({ "releases": [{ "app_name": "mu-portal", "artifacts": artifacts }] });
    let plan = plan.to_string();
    let mut all = vec![
        ("RELEASE_TAG", "v0.2.0-rc.2"),
        ("RELEASE_PLAN", plan.as_str()),
        ("GITHUB_REPOSITORY", "mu-portal/mu-portal"),
        ("GITHUB_REF", "refs/tags/v0.2.0-rc.2"),
    ];
    all.extend_from_slice(env);
    tools.run(&task_script("release:prove"), &all)
}

#[test]
fn each_file_gets_a_signature() {
    let tools = builds("");
    let output = prove(&tools);
    assert!(output.status.success(), "{output:?}");
    let calls = tools.calls("cosign");
    assert_eq!(calls.len(), 2 * PROVED.len());
    for (pair, file) in calls.chunks(2).zip(PROVED) {
        let path = format!("target/distrib/{file}");
        let bundle = &pair[0][3];
        assert!(bundle.ends_with(&format!("/{file}.sigstore.json")));
        assert_eq!(pair[0], ["sign-blob", "--yes", "--bundle", bundle, &path]);
        let identity = "https://github.com/mu-portal/mu-portal/.github/workflows/release-build.yml@refs/tags/v0.2.0-rc.2";
        assert_eq!(
            pair[1],
            [
                "verify-blob",
                "--bundle",
                bundle,
                "--certificate-identity",
                identity,
                "--certificate-oidc-issuer",
                "https://token.actions.githubusercontent.com",
                &path,
            ]
        );
    }
    let proofs = fs::read_dir(tools.path().join("target/proofs")).expect("the proofs");
    let mut proofs: Vec<_> = proofs
        .map(|entry| entry.expect("a file").file_name().into_string())
        .map(|name| name.expect("a name in UTF-8"))
        .collect();
    proofs.sort_unstable();
    assert_eq!(proofs, PROVED.map(|file| format!("{file}.sigstore.json")));
}

/// A user trusts a signature that names a version tag.
#[test]
fn no_proof_for_a_dry_run_on_a_tag() {
    let tools = builds("");
    let output = prove_with(&tools, &[], &[("RELEASE_TAG", "dry-run")]);
    fails_naming(&output, &["dry run", "refs/tags/v0.2.0-rc.2"]);
    assert!(tools.calls("cosign").is_empty(), "no proof");

    let branch = [
        ("RELEASE_TAG", "dry-run"),
        ("GITHUB_REF", "refs/heads/main"),
    ];
    let output = prove_with(&builds(""), &[], &branch);
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn a_proof_that_fails() {
    for verb in ["sign-blob", "verify-blob"] {
        for file in [PROVED[0], PROVED[6]] {
            let tools = builds(&format!(
                "case \"$*\" in \"{verb} \"*'/{file}') exit 1 ;; esac"
            ));
            fails_naming(&prove(&tools), &[file]);
            assert!(!tools.path().join("target/proofs").exists(), "no proofs");
        }
    }
}

#[test]
fn a_file_is_missing() {
    for file in PROVED {
        let tools = builds("");
        fs::remove_file(tools.path().join(uploaded_path(file))).expect("a file");
        fails_naming(&prove(&tools), &[file]);
        assert!(tools.calls("cosign").is_empty(), "{file}: no proof");
    }
    // The plan holds a file that the task cannot place in an upload.
    let tools = builds("");
    fails_naming(
        &prove_with(&tools, &["source.tar.gz"], &[]),
        &["source.tar.gz"],
    );
    assert!(tools.calls("cosign").is_empty(), "no proof");
}

/// The publishing merges the uploads by the names of the files.
#[test]
fn a_file_in_the_wrong_upload() {
    let linux = "artifacts-build-local-x86_64-unknown-linux-musl";
    for (upload, file) in [
        (linux, "other.tar.gz"),
        (linux, "mu-portal-aarch64-apple-darwin.pkg"),
        (linux, "mu-portal-aarch64-apple-darwin.pkg.sha256"),
        (linux, "aarch64-apple-darwin-dist-manifest.json"),
        ("artifacts-more", "mu-portal-aarch64-apple-darwin.pkg"),
        ("artifacts-plan-dist-manifest", "sha256.sum"),
    ] {
        let tools = builds("");
        write(&tools, &format!("target/uploads/{upload}/{file}"), "");
        fails_naming(&prove(&tools), &[&format!("{upload}/{file}")]);
        assert!(tools.calls("cosign").is_empty(), "{file}: no proof");
        assert!(!tools.path().join("target/distrib").exists(), "{file}");
    }
}
