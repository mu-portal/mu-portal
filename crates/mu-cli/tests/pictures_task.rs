//! The task `docs:pictures` in `mise.toml`, with stand-ins for `mu`, `vhs` and `ffmpeg`. The
//! test runs the command of the task, so the runner `docs/pictures/make.py`, its made-up game
//! and its relay run for real. It proves that `vhs`, `ffmpeg` and each `mu` of a run get only
//! the variables of the runner and files of the run, and nothing of the caller. It also proves
//! that a `mu` that ends with an error stops the task before it copies a file. No test builds
//! `mu` or records a picture.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;

mod support;

use support::{StandIns, repo_root, run_script, shell_quoted, stderr, task_run_list};

/// The link that the stand-in `mu pair` shows.
const LINK: &str = "mu://pair/1/made-up";

/// One run of a stand-in: its arguments, its environment, the link that a `mu join` read, and
/// the lines of the `server.toml` that a `mu server` got.
struct Run {
    args: Vec<String>,
    env: BTreeMap<String, String>,
    link: Option<String>,
    toml: Vec<String>,
}

impl Run {
    /// The first argument, or an empty text for a run with no argument.
    fn verb(&self) -> &str {
        self.args.first().map_or("", String::as_str)
    }

    /// The value after the flag `name`, or none for a run without the flag.
    fn flag(&self, name: &str) -> Option<&str> {
        let at = self.args.iter().position(|arg| arg == name)?;
        Some(&self.args[at + 1])
    }

    /// The home directory of the run.
    fn home(&self) -> &Path {
        Path::new(&self.env["HOME"])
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
/// each variable, and then runs `body`. Two stand-ins can run at the same time, so each line
/// starts with the process id of its run. The body finds the path of the record in `$record`. No
/// argument and no value of a run holds a line break. The runner gives its programs no `CALLS`
/// variable, so this is not a stand-in of [`StandIns::file`].
fn stand_in(path: &Path, record: &Path, body: &str) {
    let script = format!(
        "#!/bin/sh\nrecord={record}\n{{ echo run; for arg in \"$@\"; do printf 'arg %s\\n' \"$arg\"; done; env; }} | sed \"s/^/$$ /\" >> \"$record\"\n{body}\n",
        record = shell_quoted(&record.display().to_string())
    );
    fs::write(path, script).expect("a stand-in");
    fs::set_permissions(path, fs::Permissions::from_mode(0o755)).expect("a mode");
}

/// As `mu server`, the stand-in connects to each of the two games of its configuration and reads
/// the first line that the game sends. Then it makes the file of its socket, and waits until the
/// runner stops it. Before that, it writes each line of its `server.toml` to the record. As
/// `mu pair`, it shows the link [`LINK`]. As `mu join`, it asks for the link and writes the line
/// that it reads to the record.
const MU: &str = r#"case "$1" in
  server)
    while [ $# -gt 1 ]; do
      case "$1" in
        --socket) socket=$2 ;;
        --config) config=$2 ;;
      esac
      shift
    done
    sed "s/^/$$ toml /" "$config/server.toml" >> "$record"
    exec bash -c 'exec 3<>"/dev/tcp/127.0.0.1/$1" 4<>"/dev/tcp/127.0.0.1/$2"
read -r _ <&3
read -r _ <&4
: > "$0"
exec tail -f /dev/null' "$socket" $(sed -n 's/^port = //p' "$config"/games/*.toml)
    ;;
  pair) echo "mu://pair/1/made-up" ;;
  join)
    echo "paste the link"
    read -r link
    echo "$$ link $link" >> "$record"
    ;;
esac"#;

/// As VHS, the stand-in writes each file that the tape names. Then a bash runs each line that
/// the tape types to load a file or to start `mu`, as the shell of a tape does.
const VHS: &str = r#"sed -n 's/^Output //p; s/^Screenshot //p' "$1" | while read -r file; do echo picture > "$file"; done
sed -n 's/^Type "\(source [^"]*\)".*/\1/p; s/^Type "\(mu[^"]*\)".*/\1/p' "$1" > typed.sh
exec bash typed.sh"#;

/// As ffmpeg, the stand-in writes the file that its last argument names.
const FFMPEG: &str = r#"for last; do :; done
echo joined > "$last""#;

/// The runs that a stand-in wrote to `record`, in the order of their starts.
fn runs_of(record: &Path) -> Vec<Run> {
    let text = fs::read_to_string(record).expect("the stand-in ran");
    let mut runs: Vec<Run> = Vec::new();
    let mut places: BTreeMap<&str, usize> = BTreeMap::new();
    for line in text.lines() {
        let (process, line) = line.split_once(' ').expect("a process id");
        if line == "run" {
            places.insert(process, runs.len());
            runs.push(Run {
                args: Vec::new(),
                env: BTreeMap::new(),
                link: None,
                toml: Vec::new(),
            });
            continue;
        }
        let run = &mut runs[places[process]];
        if let Some(arg) = line.strip_prefix("arg ") {
            run.args.push(arg.to_owned());
        } else if let Some(link) = line.strip_prefix("link ") {
            run.link = Some(link.to_owned());
        } else if let Some(toml) = line.strip_prefix("toml ") {
            run.toml.push(toml.to_owned());
        } else if let Some((name, value)) = line.split_once('=') {
            run.env.insert(name.to_owned(), value.to_owned());
        }
    }
    runs
}

/// The names of the variables that each `mu` of a run gets.
const MU_NAMES: [&str; 9] = [
    "COLORTERM",
    "HOME",
    "MU_DEVICE",
    "MU_IROH_SOCKETS",
    "MU_KEYCHAIN",
    "MU_STOP_WITH_PID",
    "PATH",
    "TERM",
    "XDG_RUNTIME_DIR",
];

/// The directory of the recording of `run`, which holds the home directory of the run.
fn of_recording(run: &Run) -> &Path {
    run.home().parent().expect("a directory")
}

/// Fails if a `mu` of the task got a variable or a file of `caller`, or the files of another
/// machine.
fn assert_mu_runs(runs: &[Run], caller: &Path) {
    for run in runs {
        assert_eq!(run.names(), BTreeSet::from(MU_NAMES), "{:?}", run.args);
        assert!(!run.home().starts_with(caller), "{:?}", run.args);
        assert_eq!(run.env["PATH"], "/usr/bin:/bin");
        assert_eq!(run.env["MU_KEYCHAIN"], "memory");
        assert_eq!(run.env["MU_IROH_SOCKETS"], "loopback");
        assert!(Path::new(&run.env["XDG_RUNTIME_DIR"]).starts_with(run.home()));
    }

    // Each server has its files in the directory of its recording, and it uses no relay.
    let servers: Vec<&Run> = runs.iter().filter(|run| run.verb() == "server").collect();
    assert!(!servers.is_empty(), "the runner started a server");
    for server in &servers {
        let config = Path::new(server.flag("--config").expect("a configuration"));
        let socket = Path::new(server.flag("--socket").expect("a socket"));
        let journal = Path::new(server.flag("--journal-file").expect("a journal"));
        assert!(config.starts_with(server.home()));
        assert!(socket.starts_with(of_recording(server)));
        assert!(journal.starts_with(of_recording(server)));
        assert_eq!(server.toml, ["[iroh]", "relays = []"]);
    }

    // A `mu` of the host names the socket of the server of its recording. A `mu` of the device
    // names no socket, and it has a home directory of its own in the same recording.
    let mut verbs = BTreeSet::new();
    for run in runs.iter().filter(|run| run.verb() != "server") {
        let server = servers
            .iter()
            .find(|server| of_recording(server) == of_recording(run))
            .unwrap_or_else(|| panic!("{:?} is in the recording of a server", run.args));
        if let Some(url) = run.flag("--server") {
            let socket = server.flag("--socket").expect("a socket");
            assert_eq!(url, format!("unix://{socket}"));
            assert_eq!(run.home(), server.home());
            assert_eq!(run.env["MU_DEVICE"], "desk");
            verbs.insert(format!("host {}", run.verb()));
        } else {
            assert_ne!(run.home(), server.home());
            assert_eq!(run.env["MU_DEVICE"], "laptop");
            verbs.insert(format!("device {}", run.verb()));
        }
        // The link of `mu pair` reached each `mu join`, through the relay or through the runner.
        if run.verb() == "join" {
            assert_eq!(run.link.as_deref(), Some(LINK));
        }
    }
    for verb in ["host client", "host pair", "device join", "device "] {
        assert!(verbs.contains(verb), "{verb:?} is in {verbs:?}");
    }
}

/// Fails if a run of `vhs` or of `ffmpeg` got a variable of `caller`.
fn assert_tool_runs(runs: &[Run], caller: &Path) {
    assert!(!runs.is_empty(), "the tool ran");
    for run in runs {
        assert_eq!(run.names(), BTreeSet::from(["HOME", "PATH", "TERM"]));
        assert!(!run.home().starts_with(caller), "{:?}", run.args);
        let tools = of_recording(run).join("bin");
        assert_eq!(
            run.env["PATH"],
            format!("{}:/usr/bin:/bin", tools.display())
        );
    }
}

/// The names of the directories that hold the files that a run of `ffmpeg` joins, in the order of
/// its arguments.
fn joined_sides(run: &Run) -> Vec<&str> {
    run.args
        .windows(2)
        .filter(|pair| pair[0] == "-i")
        .map(|pair| {
            let side = Path::new(&pair[1]).parent().and_then(Path::file_name);
            side.and_then(|name| name.to_str()).expect("a directory")
        })
        .collect()
}

/// Runs the command of the task with the stand-ins `vhs` and `ffmpeg`, and with a stand-in `mu`
/// that has the body `mu`. The caller of the task has a home directory and variables that name
/// places in it. Returns the output of the task and the docs directory that it wrote to.
fn run_task(stand_ins: &StandIns, mu: &str) -> (std::process::Output, std::path::PathBuf) {
    let record = |name: &str| stand_ins.path().join(name);
    // The stand-in `mu` is not on the path, as the built `mu` is not.
    let program = stand_ins.path().join("mu");
    stand_in(&program, &record("mu-runs"), mu);
    stand_in(&record("bin/vhs"), &record("vhs-runs"), VHS);
    stand_in(&record("bin/ffmpeg"), &record("ffmpeg-runs"), FFMPEG);
    let caller_home = stand_ins.path().join("caller-home");
    fs::create_dir(&caller_home).expect("a directory");
    let out = stand_ins.path().join("docs");

    let mut commands = task_run_list("docs:pictures");
    let last = commands.pop().expect("a last command");
    assert!(commands.is_empty(), "the task is one command: {commands:?}");
    let command = format!(
        "{last} --mu {} --out {}",
        shell_quoted(&program.display().to_string()),
        shell_quoted(&out.display().to_string())
    );
    let path = format!("{}:/usr/bin:/bin", stand_ins.path().join("bin").display());
    let of_caller = |name: &str| caller_home.join(name).display().to_string();
    let output = run_script(
        &command,
        repo_root(),
        &[
            ("PATH", path),
            ("HOME", caller_home.display().to_string()),
            ("MU_SOCKET", of_caller("server.sock")),
            ("MU_SERVER", format!("unix://{}", of_caller("server.sock"))),
            ("MU_CONFIG", of_caller("config")),
            ("MU_JOURNAL_FILE", of_caller("journal.db")),
            ("XDG_CONFIG_HOME", of_caller("xdg-config")),
            ("XDG_DATA_HOME", of_caller("xdg-data")),
            ("XDG_RUNTIME_DIR", of_caller("xdg-runtime")),
        ],
    );
    (output, out)
}

#[test]
fn pictures_task_keeps_each_program_away_from_the_caller() {
    let stand_ins = StandIns::new();
    let (output, out) = run_task(&stand_ins, MU);
    assert!(output.status.success(), "{}", stderr(&output));

    let record = |name: &str| stand_ins.path().join(name);
    assert_mu_runs(&runs_of(&record("mu-runs")), stand_ins.path());
    assert_tool_runs(&runs_of(&record("vhs-runs")), stand_ins.path());
    let joins = runs_of(&record("ffmpeg-runs"));
    assert_tool_runs(&joins, stand_ins.path());
    // Each join has the file of the host on the left and the file of the device on the right.
    for join in &joins {
        assert_eq!(joined_sides(join), ["host", "device"], "{:?}", join.args);
    }

    // Nothing wrote to a place that a variable of the caller names.
    let caller_home = stand_ins.path().join("caller-home");
    for name in [
        "server.sock",
        "config",
        "journal.db",
        "xdg-config",
        "xdg-data",
        "xdg-runtime",
        ".config",
        ".local",
    ] {
        assert!(!caller_home.join(name).exists(), "{name}");
    }
    assert!(out.join("public/recordings/stay-connected.webm").is_file());
    assert!(out.join("public/recordings/pairing.mp4").is_file());
    assert!(out.join("src/assets/pictures/panes.png").is_file());
    assert!(out.join("src/assets/pictures/devices.png").is_file());
}

#[test]
fn pictures_task_copies_no_file_after_a_mu_of_the_device_failed() {
    let stand_ins = StandIns::new();
    // This `mu join` ends with an error before it reads the link.
    let join_fails = MU.replace("    read -r link\n", "    exit 3\n");
    assert_ne!(join_fails, MU);
    let (output, out) = run_task(&stand_ins, &join_fails);

    assert_eq!(output.status.code(), Some(1), "{}", stderr(&output));
    let message = "pairing: a mu of the device ended with the status 3";
    assert!(stderr(&output).contains(message), "{}", stderr(&output));
    // The two recordings before this one passed their checks, and the task copied none of them.
    assert!(!out.exists(), "{}", out.display());
    // After an error, the task keeps the files of the run and names their directory.
    let text = stderr(&output);
    let kept = text
        .lines()
        .find_map(|line| line.strip_prefix("docs:pictures: the files of the run are in "))
        .expect("the directory of the run");
    assert!(Path::new(kept).join("pairing/run/mu-runs-device").is_file());
    fs::remove_dir_all(kept).expect("the directory of the run");
}
