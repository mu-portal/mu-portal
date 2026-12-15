//! The task `client` in `mise.toml`, with a stand-in for `target/local/mu`. The tests run each
//! command of the run list in order, as mise does, with the arguments of the task added to the
//! last one. No test builds or starts `mu`.

use std::process::Output;

mod support;

use support::{StandIns, repo_file, shell_quoted, stderr, task_run_list};

/// Runs the commands of the task with a stand-in `mu` whose `server status` runs `status`.
/// The first failed command ends the run.
fn run_client(status: &str, args: &[&str]) -> (StandIns, Vec<Output>) {
    let stand_ins = StandIns::new();
    let script = format!(r#"if [ "$1 $2" = "server status" ]; then {status}; fi"#);
    stand_ins.file("target/local/mu", &script);
    let mut commands = task_run_list("client");
    let last = commands.pop().expect("a last command");
    let quoted: Vec<String> = args.iter().map(|arg| shell_quoted(arg)).collect();
    commands.push(
        [last]
            .into_iter()
            .chain(quoted)
            .collect::<Vec<_>>()
            .join(" "),
    );
    let mut outputs = Vec::new();
    for command in commands {
        let output = stand_ins.run(&command, &[]);
        let failed = !output.status.success();
        outputs.push(output);
        if failed {
            break;
        }
    }
    (stand_ins, outputs)
}

/// The text on stderr of each command.
fn all_stderr(outputs: &[Output]) -> String {
    outputs.iter().map(stderr).collect()
}

const OLDER: &str = "printf 'running\\nbuild:   different\\n'";

#[test]
fn client_task_depends_on_build() {
    let mise: toml::Table = repo_file("mise.toml").parse().expect("mise.toml is TOML");
    let depends = mise["tasks"]["client"]["depends"]
        .as_array()
        .expect("a list of tasks");
    assert_eq!(depends, &[toml::Value::from("build")]);
    let commands = task_run_list("client");
    assert_eq!(
        commands.last().map(String::as_str),
        Some("target/local/mu client")
    );
}

#[test]
fn client_task_warns_about_an_older_server() {
    let (stand_ins, outputs) = run_client(OLDER, &[]);

    assert!(
        outputs.iter().all(|output| output.status.success()),
        "{outputs:?}"
    );
    assert!(all_stderr(&outputs).contains("target/local/mu server restart"));
    let calls = stand_ins.calls("mu");
    assert_eq!(calls, [vec!["server", "status"], vec!["client"]]);
}

#[test]
fn client_task_is_quiet_otherwise() {
    for status in [
        "printf 'running\\nbuild:   same\\n'",
        "printf 'running\\nbuild:   unknown\\n'",
        "exit 3",
        "printf 'build:   different-ish\n'",
        // `build:   different` inside another line does not count: only the line `build` does.
        "printf 'config:  /home/build:   different\\nbuild:   same\\n'",
    ] {
        let (stand_ins, outputs) = run_client(status, &[]);

        assert!(
            outputs.iter().all(|output| output.status.success()),
            "{status}"
        );
        assert_eq!(all_stderr(&outputs), "", "{status}");
        assert_eq!(
            stand_ins.calls("mu").len(),
            2,
            "{status}: the client starts"
        );
    }
}

#[test]
fn client_task_passes_the_arguments() {
    let (stand_ins, outputs) = run_client(OLDER, &["a b", "--flag", "it's"]);

    assert!(
        outputs.iter().all(|output| output.status.success()),
        "{outputs:?}"
    );
    assert_eq!(
        stand_ins.calls("mu"),
        [
            vec!["server", "status"],
            vec!["client", "a b", "--flag", "it's"]
        ]
    );
}

#[test]
fn client_task_reports_a_failed_status() {
    let (stand_ins, outputs) = run_client("echo boom >&2; exit 1", &[]);

    assert!(
        outputs.iter().all(|output| output.status.success()),
        "{outputs:?}"
    );
    let message = all_stderr(&outputs);
    assert!(message.contains("failed with status 1"), "{message}");
    assert!(message.contains("boom"), "{message}");
    assert_eq!(stand_ins.calls("mu").len(), 2, "the client starts");
}
