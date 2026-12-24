//! The task `docs:pictures` in `mise.toml`, with stand-ins for `mu`, `vhs` and `ffmpeg`. The
//! test runs the command of the task, so the runner `docs/pictures/make.py` and its made-up game
//! run for real. It proves that each `mu` of a run gets an environment and files of its own,
//! whatever the environment of the caller holds. No test builds `mu` or records a picture.

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

mod support;

use support::{StandIns, repo_root, run_script, shell_quoted, stderr, task_run_list};

/// One run of the stand-in `mu`: its arguments and its environment.
struct MuRun {
    args: Vec<String>,
    env: BTreeMap<String, String>,
}

impl MuRun {
    /// The value after the flag `name`.
    fn flag(&self, name: &str) -> &str {
        let at = self
            .args
            .iter()
            .position(|arg| arg == name)
            .unwrap_or_else(|| panic!("{name} is in {:?}", self.args));
        &self.args[at + 1]
    }
}

/// A stand-in `mu` that writes each run to `record`. As `mu server`, it makes the file of its
/// socket and then waits until the runner stops it. The runner gives it no `CALLS` variable, so
/// it is not a stand-in of [`StandIns::file`].
fn stand_in_mu(path: &Path, record: &Path) {
    let script = format!(
        r#"#!/bin/sh
{{ echo "run"; for arg in "$@"; do echo "arg $arg"; done; env; echo "end"; }} >> {record}
if [ "$1" = server ]; then
  while [ $# -gt 1 ]; do
    if [ "$1" = --socket ]; then : > "$2"; fi
    shift
  done
  exec tail -f /dev/null
fi
"#,
        record = shell_quoted(&record.display().to_string())
    );
    fs::write(path, script).expect("a stand-in");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("a mode");
}

/// The runs that the stand-in `mu` wrote to `record`.
fn mu_runs(record: &Path) -> Vec<MuRun> {
    let text = fs::read_to_string(record).expect("the stand-in mu ran");
    let mut runs = Vec::new();
    for line in text.lines() {
        if line == "run" {
            runs.push(MuRun {
                args: Vec::new(),
                env: BTreeMap::new(),
            });
        } else if let Some(arg) = line.strip_prefix("arg ") {
            runs.last_mut().expect("a run").args.push(arg.to_owned());
        } else if let Some((name, value)) = line.split_once('=') {
            let run = runs.last_mut().expect("a run");
            run.env.insert(name.to_owned(), value.to_owned());
        }
    }
    runs
}

#[test]
fn pictures_task_keeps_each_mu_away_from_the_caller() {
    let stand_ins = StandIns::new();
    let record = stand_ins.path().join("mu-runs");
    let mu = stand_ins.path().join("mu");
    stand_in_mu(&mu, &record);
    // As VHS, it writes each file that the tape names. Then it runs `mu client` through the
    // function of the runner, as the shell of a tape does.
    stand_ins.file(
        "bin/vhs",
        r#"sed -n 's/^Output //p; s/^Screenshot //p' "$1" | while read -r file; do : > "$file"; done
. ./setup.sh > /dev/null 2>&1
mu client"#,
    );
    stand_ins.file("bin/ffmpeg", "");
    let caller_home = stand_ins.path().join("caller-home");
    fs::create_dir(&caller_home).expect("a directory");
    let out = stand_ins.path().join("docs");

    let mut commands = task_run_list("docs:pictures");
    let last = commands.pop().expect("a last command");
    assert!(commands.is_empty(), "the task is one command: {commands:?}");
    let command = format!(
        "{last} --mu {} --out {}",
        shell_quoted(&mu.display().to_string()),
        shell_quoted(&out.display().to_string())
    );
    let path = format!("{}:/usr/bin:/bin", stand_ins.path().join("bin").display());
    let calls = stand_ins.path().join("calls").display().to_string();
    let of_caller = |name: &str| caller_home.join(name).display().to_string();
    let output = run_script(
        &command,
        repo_root(),
        &[
            ("PATH", path),
            ("CALLS", calls),
            ("HOME", caller_home.display().to_string()),
            ("MU_SOCKET", of_caller("server.sock")),
            ("MU_SERVER", format!("unix://{}", of_caller("server.sock"))),
            ("MU_CONFIG", of_caller("config")),
            ("MU_JOURNAL_FILE", of_caller("journal.db")),
            ("XDG_CONFIG_HOME", of_caller("xdg-config")),
            ("XDG_DATA_HOME", of_caller("xdg-data")),
        ],
    );
    assert!(output.status.success(), "{}", stderr(&output));

    let runs = mu_runs(&record);
    let [server, client] = runs.as_slice() else {
        panic!("one server and one client ran, not {} programs", runs.len());
    };
    assert_eq!(server.args[0], "server");
    assert_eq!(client.args[0], "client");

    let home = Path::new(&server.env["HOME"]);
    let of_run = home
        .parent()
        .expect("the home is in the directory of the run");
    assert!(!home.starts_with(&caller_home), "{}", home.display());
    for run in [server, client] {
        assert_eq!(run.env["HOME"], server.env["HOME"]);
        let leaked: Vec<&String> = run
            .env
            .keys()
            .filter(|name| name.starts_with("MU_") || name.starts_with("XDG_"))
            .collect();
        assert!(leaked.is_empty(), "{leaked:?}");
    }
    assert!(Path::new(server.flag("--config")).starts_with(home));
    assert!(Path::new(server.flag("--socket")).starts_with(of_run));
    assert!(Path::new(server.flag("--journal-file")).starts_with(of_run));
    assert_eq!(
        client.flag("--server"),
        format!("unix://{}", server.flag("--socket"))
    );

    // The runner writes a configuration, and it must not be the one of the caller.
    assert!(!caller_home.join(".config").exists());
    assert!(out.join("public/recordings/stay-connected.webm").is_file());
    assert!(out.join("src/assets/pictures/panes.png").is_file());
}
