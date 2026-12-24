//! The task `docs:pictures` in `mise.toml`, with stand-ins for `mu`, `vhs` and `ffmpeg`. The
//! test runs the command of the task, so the runner `docs/pictures/make.py` and its made-up game
//! run for real. It proves that `vhs` and each `mu` of a run get only the variables of the runner
//! and files of the run, and nothing of the caller. No test builds `mu` or records a picture.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

mod support;

use support::{StandIns, repo_root, run_script, shell_quoted, stderr, task_run_list};

/// One run of a stand-in: its arguments and its environment.
struct Run {
    args: Vec<String>,
    env: BTreeMap<String, String>,
}

impl Run {
    /// The value after the flag `name`.
    fn flag(&self, name: &str) -> &str {
        let at = self
            .args
            .iter()
            .position(|arg| arg == name)
            .unwrap_or_else(|| panic!("{name} is in {:?}", self.args));
        &self.args[at + 1]
    }

    /// The names of the variables, without the ones that the shell of the stand-in sets.
    fn names(&self) -> BTreeSet<&str> {
        self.env
            .keys()
            .map(String::as_str)
            .filter(|name| !["PWD", "OLDPWD", "SHLVL", "_"].contains(name))
            .collect()
    }
}

/// A stand-in program at `path` that writes each run to `record`, one line for each argument and
/// each variable, and then runs `body`. No argument and no value of a run holds a line break. The
/// runner gives its programs no `CALLS` variable, so this is not a stand-in of [`StandIns::file`].
fn stand_in(path: &Path, record: &Path, body: &str) {
    let script = format!(
        "#!/bin/sh\n{{ echo run; for arg in \"$@\"; do printf 'arg %s\\n' \"$arg\"; done; env; }} >> {record}\n{body}\n",
        record = shell_quoted(&record.display().to_string())
    );
    fs::write(path, script).expect("a stand-in");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("a mode");
}

/// As `mu server`, the stand-in connects to each of the two games of its configuration and reads
/// the first line that the game sends. Then it makes the file of its socket, and waits until the
/// runner stops it.
const MU: &str = r#"if [ "$1" = server ]; then
  while [ $# -gt 1 ]; do
    case "$1" in
      --socket) socket=$2 ;;
      --config) config=$2 ;;
    esac
    shift
  done
  exec bash -c 'exec 3<>"/dev/tcp/127.0.0.1/$1" 4<>"/dev/tcp/127.0.0.1/$2"
read -r _ <&3
read -r _ <&4
: > "$0"
exec tail -f /dev/null' "$socket" $(sed -n 's/^port = //p' "$config"/games/*.toml)
fi"#;

/// As VHS, the stand-in writes each file that the tape names. Then a bash runs each line that
/// the tape types to load a file or to start `mu`, as the shell of a tape does.
const VHS: &str = r#"sed -n 's/^Output //p; s/^Screenshot //p' "$1" | while read -r file; do echo picture > "$file"; done
sed -n 's/^Type "\(source [^"]*\)".*/\1/p; s/^Type "\(mu [^"]*\)".*/\1/p' "$1" > typed.sh
exec bash typed.sh"#;

/// The runs that a stand-in wrote to `record`.
fn runs_of(record: &Path) -> Vec<Run> {
    let text = fs::read_to_string(record).expect("the stand-in ran");
    let mut runs = Vec::new();
    for line in text.lines() {
        if line == "run" {
            runs.push(Run {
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
fn pictures_task_keeps_each_program_away_from_the_caller() {
    let stand_ins = StandIns::new();
    let mu_record = stand_ins.path().join("mu-runs");
    let vhs_record = stand_ins.path().join("vhs-runs");
    // The stand-in `mu` is not on the path, as the built `mu` is not.
    let mu = stand_ins.path().join("mu");
    stand_in(&mu, &mu_record, MU);
    stand_ins.file("bin/ffmpeg", "");
    stand_in(&stand_ins.path().join("bin/vhs"), &vhs_record, VHS);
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

    let mu_runs = runs_of(&mu_record);
    let (server, clients) = mu_runs.split_first().expect("the server ran");
    assert_eq!(server.args[0], "server");
    assert!(!clients.is_empty(), "the tape started a client");
    let home = Path::new(&server.env["HOME"]);
    let of_run = home
        .parent()
        .expect("the home is in the directory of the run");
    assert!(!home.starts_with(stand_ins.path()), "{}", home.display());

    let mu_names = [
        "COLORTERM",
        "HOME",
        "MU_IROH_SOCKETS",
        "MU_KEYCHAIN",
        "MU_STOP_WITH_PID",
        "PATH",
        "TERM",
    ];
    for run in &mu_runs {
        assert_eq!(run.names(), BTreeSet::from(mu_names), "{:?}", run.args);
        assert_eq!(run.env["HOME"], server.env["HOME"]);
        assert_eq!(run.env["PATH"], "/usr/bin:/bin");
        assert_eq!(run.env["MU_KEYCHAIN"], "memory");
        assert_eq!(run.env["MU_IROH_SOCKETS"], "loopback");
    }
    assert!(Path::new(server.flag("--config")).starts_with(home));
    assert!(Path::new(server.flag("--socket")).starts_with(of_run));
    assert!(Path::new(server.flag("--journal-file")).starts_with(of_run));
    for client in clients {
        assert_eq!(client.args[0], "client");
        assert_eq!(
            client.flag("--server"),
            format!("unix://{}", server.flag("--socket"))
        );
    }

    let vhs_runs = runs_of(&vhs_record);
    let [vhs] = vhs_runs.as_slice() else {
        panic!("vhs ran one time, not {} times", vhs_runs.len());
    };
    assert_eq!(vhs.names(), BTreeSet::from(["HOME", "PATH", "TERM"]));
    assert_eq!(vhs.env["HOME"], server.env["HOME"]);
    let tools = format!("{}:/usr/bin:/bin", of_run.join("bin").display());
    assert_eq!(vhs.env["PATH"], tools);

    // Nothing wrote to a place that a variable of the caller names.
    for name in [
        "server.sock",
        "config",
        "journal.db",
        "xdg-config",
        "xdg-data",
        ".config",
        ".local",
    ] {
        assert!(!caller_home.join(name).exists(), "{name}");
    }
    assert!(out.join("public/recordings/stay-connected.webm").is_file());
    assert!(out.join("src/assets/pictures/panes.png").is_file());
}
