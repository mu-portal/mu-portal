//! Rules of the repository configuration: the workflows, the `mise` tasks, the `hk` pins, the
//! ruleset of `main`, the plan rules in `openspec/config.yaml`, and the live game tests (their
//! images, `renovate.json`, the nextest profile and the workflow). Each rule is a function over
//! the text of the files, so a test can also pass it a text that breaks the rule.

use serde_json::Value as Json;
use std::collections::BTreeSet;
use std::fs;

mod support;

use support::{PACKAGE_IDENTIFIER, repo_file, repo_root, task_script};

const CHECK_TASKS: [&str; 5] = ["fmt", "lint", "test", "doc", "deny"];
const AGGREGATE_JOB: &str = "ci-ok";
const AGGREGATE_ACTION: &str = "re-actors/alls-green@";
const PULL_REQUEST_JOB: &str = "commits";
/// The workflow that dist generates. dist writes its own steps and its own release into it, so the
/// rules for the workflows of the project do not fit.
const GENERATED_WORKFLOW: &str = "release.yml";
const DECISION_JOB: &str = "affected";
const FILTER_ACTION: &str = "dorny/paths-filter@";
/// The output of the decision job: false only for an answer that is false.
const RUST_DECISION: &str =
    "${{ steps.filter.outputs.rust != 'false' && steps.earlier.outputs.passed != 'true' }}";
/// The task that says if the commit already passed the job `rust`, and the only events that ask it.
const EARLIER_TASK: &str = "mise run ci:earlier-rust";
const EARLIER_CONDITION: &str = "github.event.action == 'edited' && !github.event.changes.base";
/// The runs that CI cancels: each one but the run that an edit with the same base follows.
const CI_CANCEL: &str =
    "${{ github.event.action != 'edited' || github.event.changes.base != null }}";
const RUST_CONDITION: &str = "needs.affected.outputs.rust != 'false'";
/// The job that runs for a pull request only, and the job `rust` after a decision to skip it.
const ALLOWED_SKIPS: &str =
    "commits${{ needs.affected.outputs.rust == 'false' && ', rust' || '' }}";
/// The git command of the push hook, up to the paths, as `hk.pkl` writes it.
const PUSH_DIFF: &str = r#""git diff --quiet --no-renames ' + (hook_stdin contains (' ' + from_ref + '\\n') ? from_ref + '..' : 'refs/remotes/origin/main...') + to_ref + ' --""#;
/// The function of `hk.pkl` that gives git each path of a list.
const PATHSPECS: &str = r#"local function pathspecs(magic: String, paths: List<String>): String =
    paths.map((path) -> "\":(\(magic))\(path)\"").join(" ")
"#;
/// The concurrency group of CI: the commit for a push, and the ref for a pull request.
const CI_GROUP: &str = "ci-${{ github.event_name == 'push' && github.sha || github.ref }}";
/// The condition of the push hook: two refs or more, or a difference outside the skipped paths. An
/// error of git counts as a difference.
const PUSH_CONDITION: &str = r#""hook_stdin matches '\\n.' or not exec_ok('\(pushDiff) . \(pathspecs("exclude,glob", skippedPaths))')""#;
const PULL_REQUEST_RULE: &str =
    r#"{"type": "pull_request", "parameters": {"allowed_merge_methods": ["squash"]}}"#;

fn yaml(text: &str) -> Json {
    serde_saphyr::from_str(text).expect("the text is YAML")
}

fn toml(text: &str) -> toml::Table {
    text.parse().expect("the text is TOML")
}

/// The jobs of a workflow, each with its id.
fn jobs(workflow: &Json) -> Vec<(&String, &Json)> {
    workflow["jobs"]
        .as_object()
        .expect("the workflow has jobs")
        .iter()
        .collect()
}

/// The names of the tasks that a `mise.toml` defines.
fn task_names(mise: &toml::Table) -> BTreeSet<String> {
    mise.get("tasks")
        .and_then(toml::Value::as_table)
        .into_iter()
        .flat_map(toml::Table::keys)
        .cloned()
        .collect()
}

/// Each `run` step of the workflow that is not exactly `mise run <task>` with a defined task.
fn steps_that_are_not_tasks(workflow: &str, mise: &str) -> Vec<String> {
    let tasks = task_names(&toml(mise));
    let workflow = yaml(workflow);
    let mut found = Vec::new();
    for (_, job) in jobs(&workflow) {
        let steps = job["steps"].as_array().into_iter().flatten();
        for run in steps.filter_map(|step| step["run"].as_str()) {
            let task = run.strip_prefix("mise run ");
            if !task.is_some_and(|task| tasks.contains(task)) {
                found.push(run.to_owned());
            }
        }
    }
    found
}

/// The release of each tool in a `mise.toml`, and the Rust channel of a `rust-toolchain.toml`.
fn tool_releases(mise: &str, rust_toolchain: &str) -> Vec<String> {
    let mise = toml(mise);
    let tools = mise.get("tools").and_then(toml::Value::as_table);
    let mut releases: Vec<String> = tools
        .into_iter()
        .flatten()
        .filter_map(|(_, tool)| {
            // A tool is a release string or a table with a `version` key.
            tool.as_str()
                .or_else(|| tool.get("version").and_then(toml::Value::as_str))
        })
        .map(str::to_owned)
        .collect();
    assert!(!releases.is_empty(), "mise.toml holds a tool release");
    let channel = toml(rust_toolchain)
        .get("toolchain")
        .and_then(|toolchain| toolchain.get("channel"))
        .and_then(toml::Value::as_str)
        .map(str::to_owned);
    releases.extend(channel);
    releases
}

/// True if `text` holds `release` as a whole number, not as a part of a longer one.
fn holds_release(text: &str, release: &str) -> bool {
    let bytes = text.as_bytes();
    text.match_indices(release).any(|(start, _)| {
        let end = start + release.len();
        let digit_at = |index: usize| bytes.get(index).is_some_and(u8::is_ascii_digit);
        let before = start > 0 && (digit_at(start - 1) || bytes[start - 1] == b'.');
        let after = digit_at(end) || (bytes.get(end) == Some(&b'.') && digit_at(end + 1));
        !before && !after
    })
}

/// Each release that the workflow states, in the full form or with no patch number.
fn releases_in_workflow(workflow: &str, releases: &[String]) -> Vec<String> {
    releases
        .iter()
        .filter(|release| {
            let parts: Vec<&str> = release.split('.').collect();
            let short = (parts.len() == 3).then(|| parts[..2].join("."));
            holds_release(workflow, release)
                || short.is_some_and(|short| holds_release(workflow, &short))
        })
        .cloned()
        .collect()
}

/// The commands of a task: `run` is a string or a list, and a string can join commands.
fn task_commands(task: &toml::Value) -> Vec<String> {
    let run = task.get("run");
    let lines: Vec<&str> = match run {
        Some(toml::Value::String(line)) => vec![line.as_str()],
        Some(toml::Value::Array(lines)) => lines.iter().filter_map(toml::Value::as_str).collect(),
        _ => Vec::new(),
    };
    lines
        .into_iter()
        .flat_map(|line| line.split(['\n', ';', '|', '&']))
        .map(command_without_settings)
        .filter(|command| !command.is_empty())
        .collect()
}

/// A command with the environment settings before it removed: `A=b cargo test` is `cargo test`.
fn command_without_settings(command: &str) -> String {
    let words: Vec<&str> = command
        .split_whitespace()
        .skip_while(|word| word.contains('=') && !word.starts_with('-'))
        .collect();
    words.join(" ")
}

/// Each Cargo command in a task that has no `--locked`. `cargo fmt` resolves nothing.
fn cargo_commands_without_locked(mise: &str) -> Vec<String> {
    let mise = toml(mise);
    let tasks = mise.get("tasks").and_then(toml::Value::as_table);
    tasks
        .into_iter()
        .flatten()
        .flat_map(|(_, task)| task_commands(task))
        .filter(|command| command.starts_with("cargo ") && !command.starts_with("cargo fmt"))
        .filter(|command| !command.split_whitespace().any(|word| word == "--locked"))
        .collect()
}

/// Each of the five check tasks that the `check` task does not depend on.
fn tasks_missing_from_check(mise: &str) -> Vec<&'static str> {
    let mise = toml(mise);
    let depends: Vec<&str> = mise
        .get("tasks")
        .and_then(|tasks| tasks.get("check"))
        .and_then(|check| check.get("depends"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .collect();
    CHECK_TASKS
        .into_iter()
        .filter(|task| !depends.contains(task))
        .collect()
}

/// The `hk` releases in the import lines of an `hk.pkl`: the download tag and the package release.
fn hk_pins(hk_pkl: &str) -> Vec<String> {
    hk_pkl
        .lines()
        .filter(|line| line.contains("package://github.com/jdx/hk/"))
        .flat_map(|line| {
            let tag = line
                .split_once("/download/v")
                .and_then(|(_, rest)| rest.split_once('/'))
                .map(|(tag, _)| tag);
            let package = line
                .split_once("/hk@")
                .and_then(|(_, rest)| rest.split_once('#'))
                .map(|(package, _)| package);
            [tag, package].map(|pin| pin.unwrap_or("").to_owned())
        })
        .collect()
}

/// The git URL of the fork of `ratatui-textarea`, which `[patch.crates-io]` names.
const TEXTAREA_FORK: &str = "git+https://github.com/seanb4t/ratatui-textarea?";

/// The git URL of the fork of ratatui, which `[patch.crates-io]` names for each of its crates.
const RATATUI_FORK: &str = "git+https://github.com/seanb4t/ratatui?";

/// The git URL of the fork of termina, which `[patch.crates-io]` names.
const TERMINA_FORK: &str = "git+https://github.com/seanb4t/termina?";

/// The crates of the ratatui repository. Each one must come from its fork, or the build holds
/// two `ratatui-core` crates whose types do not match.
const RATATUI_CRATES: [&str; 6] = [
    "ratatui",
    "ratatui-core",
    "ratatui-crossterm",
    "ratatui-termina",
    "ratatui-termwiz",
    "ratatui-widgets",
];

/// True if each `name` package of `Cargo.lock` comes from `fork`, and one exists.
/// A patch that does not match the version of the requirement gives only a warning, and the
/// build then takes the crate from crates.io.
fn comes_from(cargo_lock: &str, name: &str, fork: &str) -> bool {
    let lock = toml(cargo_lock);
    let sources: Vec<&str> = lock
        .get("package")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter(|package| package.get("name").and_then(toml::Value::as_str) == Some(name))
        .map(|package| {
            package
                .get("source")
                .and_then(toml::Value::as_str)
                .unwrap_or("")
        })
        .collect();
    !sources.is_empty() && sources.iter().all(|source| source.starts_with(fork))
}

/// True if the two import lines of `hk.pkl` hold four releases equal to the `hk` release of `mise.toml`.
fn hk_pins_match(hk_pkl: &str, mise: &str) -> bool {
    let mise = toml(mise);
    let Some(release) = mise
        .get("tools")
        .and_then(|tools| tools.get("hk"))
        .and_then(toml::Value::as_str)
    else {
        return false;
    };
    let pins = hk_pins(hk_pkl);
    pins.len() == 4 && pins.iter().all(|pin| pin == release)
}

/// The commands of one task of a `mise.toml`.
fn commands_of(mise: &str, task: &str) -> Vec<String> {
    let mise = toml(mise);
    mise.get("tasks")
        .and_then(|tasks| tasks.get(task))
        .into_iter()
        .flat_map(task_commands)
        .collect()
}

/// True if the `lint` task makes each Clippy warning an error, with every feature on.
fn lint_task_denies_warnings(mise: &str) -> bool {
    commands_of(mise, "lint").iter().any(|command| {
        let (cargo, clippy) = command.split_once(" -- ").unwrap_or((command, ""));
        cargo.starts_with("cargo clippy")
            && cargo
                .split_whitespace()
                .any(|word| word == "--all-features")
            && clippy.split_whitespace().collect::<Vec<_>>() == ["-D", "warnings"]
    })
}

/// True if the `doc` task makes each rustdoc warning an error.
fn doc_task_denies_warnings(mise: &str) -> bool {
    let mise = toml(mise);
    let flags = mise
        .get("tasks")
        .and_then(|tasks| tasks.get("doc"))
        .and_then(|doc| doc.get("env"))
        .and_then(|env| env.get("RUSTDOCFLAGS"))
        .and_then(toml::Value::as_str);
    flags.is_some_and(|flags| flags.split_whitespace().collect::<Vec<_>>() == ["-D", "warnings"])
}

/// True if the `test` task runs the doc tests too. cargo-nextest does not run them.
fn test_task_runs_doc_tests(mise: &str) -> bool {
    let commands = commands_of(mise, "test");
    let has = |start: &str, word: &str| {
        commands.iter().any(|command| {
            command.starts_with(start) && command.split_whitespace().any(|part| part == word)
        })
    };
    has("cargo nextest run", "--workspace") && has("cargo test", "--doc")
}

/// One task of a `mise.toml`.
fn task_of(mise: &str, task: &str) -> Option<toml::Value> {
    toml(mise).get("tasks")?.get(task).cloned()
}

/// Each string in a TOML value, also inside its arrays and tables.
fn strings(value: &toml::Value) -> Vec<&str> {
    match value {
        toml::Value::String(text) => vec![text],
        toml::Value::Array(items) => items.iter().flat_map(strings).collect(),
        toml::Value::Table(table) => table.values().flat_map(strings).collect(),
        _ => Vec::new(),
    }
}

/// Each text that can name a signing identity: a name after one of the two kinds of certificate,
/// and each word of 40 hex digits, the form of a certificate hash. A kind with no name after it is
/// not a hit.
fn identity_names(text: &str) -> Vec<&str> {
    let names = ["Developer ID Application:", "Apple Development:"]
        .into_iter()
        .flat_map(|kind| text.split(kind).skip(1))
        .map(|rest| rest.split(['"', '\'', '\n']).next().unwrap_or("").trim())
        .filter(|name| !name.is_empty());
    let hashes = text
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| word.len() == 40 && word.bytes().all(|byte| byte.is_ascii_hexdigit()));
    names.chain(hashes).collect()
}

/// True if a table of a TOML value sets `key`, at any depth.
fn sets_key(value: &toml::Value, key: &str) -> bool {
    match value {
        toml::Value::Table(table) => {
            table.contains_key(key) || table.values().any(|value| sets_key(value, key))
        }
        toml::Value::Array(items) => items.iter().any(|item| sets_key(item, key)),
        _ => false,
    }
}

/// What lets `check` or `test` sign a build: the `build` task, a `codesign` command, or a part
/// that this rule cannot follow. The rule follows only the exact name of a task, so a command that
/// calls `mise` and a name that is no task are a hit.
fn signing_checks(mise: &str) -> BTreeSet<String> {
    let mut left = vec!["check".to_owned(), "test".to_owned()];
    let mut seen = BTreeSet::new();
    let mut found = BTreeSet::new();
    while let Some(name) = left.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        let Some(task) = task_of(mise, &name).filter(|_| name != "build") else {
            found.insert(name);
            continue;
        };
        let parts = |key: &str| match task.get(key) {
            Some(toml::Value::Array(items)) => items.clone(),
            Some(value) => vec![value.clone()],
            None => Vec::new(),
        };
        let (commands, calls): (Vec<_>, Vec<_>) =
            parts("run").into_iter().partition(toml::Value::is_str);
        let signs = |command: &str| {
            command.contains("codesign") || command.split_whitespace().any(|word| word == "mise")
        };
        if commands.iter().flat_map(strings).any(signs) {
            found.insert(name);
        }
        for part in [calls, parts("depends"), parts("depends_post")].concat() {
            left.extend(strings(&part).into_iter().map(str::to_owned));
        }
    }
    found
}

/// The runner of the `rust` job: the variable `MACOS_RUNNER` can replace `macos-latest`, but not for
/// a pull request from a fork.
const RUST_RUNNER: &str = "${{ matrix.os == 'macos-latest' \
    && (github.event_name != 'pull_request' || github.event.pull_request.head.repo.full_name == github.repository) \
    && vars.MACOS_RUNNER || matrix.os }}";

/// What keeps the `rust` job of a workflow from a run of the `build` task on Linux and on macOS.
fn build_job_gaps(workflow: &str) -> Vec<&'static str> {
    let workflow = yaml(workflow);
    let job = &workflow["jobs"]["rust"];
    let can_skip = |part: &Json| !part["if"].is_null() || !part["continue-on-error"].is_null();
    let decided = job["if"] == RUST_CONDITION && job["continue-on-error"].is_null();
    let mut gaps = Vec::new();
    let mut steps = job["steps"].as_array().into_iter().flatten();
    match steps.find(|step| step["run"] == "mise run build") {
        None => gaps.push("no step"),
        Some(step) if can_skip(step) || (can_skip(job) && !decided) => {
            gaps.push("a step that can be skipped");
        }
        Some(_) => {}
    }
    let systems = job["strategy"]["matrix"]["os"].as_array();
    let runs_on = |system: &str| {
        job["runs-on"] == RUST_RUNNER
            && systems
                .into_iter()
                .flatten()
                .filter_map(Json::as_str)
                .any(|runner| runner.starts_with(system))
    };
    if !runs_on("ubuntu-") {
        gaps.push("not on Linux");
    }
    if !runs_on("macos-") {
        gaps.push("not on macOS");
    }
    gaps
}

/// What a `deny.toml` holds against the dependency policy of the project.
fn dependency_policy_gaps(deny: &str) -> Vec<&'static str> {
    const COPYLEFT: [&str; 4] = ["GPL", "AGPL", "LGPL", "SSPL"];
    let deny = toml(deny);
    let text = |path: [&str; 2]| {
        deny.get(path[0])
            .and_then(|table| table.get(path[1]))
            .and_then(toml::Value::as_str)
    };
    let flag = |path: [&str; 2]| {
        deny.get(path[0])
            .and_then(|table| table.get(path[1]))
            .and_then(toml::Value::as_bool)
    };
    let licenses = deny.get("licenses");
    let allowed: Vec<&str> = licenses
        .and_then(|licenses| licenses.get("allow"))
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .collect();
    let ignores_private = licenses
        .and_then(|licenses| licenses.get("private"))
        .and_then(|private| private.get("ignore"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);

    let mut gaps = Vec::new();
    if allowed.is_empty() {
        gaps.push("no allowed license");
    }
    if allowed
        .iter()
        .any(|license| COPYLEFT.iter().any(|prefix| license.starts_with(prefix)))
    {
        gaps.push("a copyleft license is allowed");
    }
    if ignores_private {
        gaps.push("a private crate is not checked");
    }
    if flag(["graph", "all-features"]) != Some(true) {
        gaps.push("optional dependencies are not checked");
    }
    if text(["bans", "wildcards"]) != Some("deny") {
        gaps.push("a wildcard dependency is allowed");
    }
    if text(["sources", "unknown-registry"]) != Some("deny")
        || text(["sources", "unknown-git"]) != Some("deny")
    {
        gaps.push("an unknown source is allowed");
    }
    gaps
}

/// The text of one hook block of an `hk.pkl`, from its name to the next hook or the end.
fn hook_block<'a>(hk_pkl: &'a str, hook: &str) -> &'a str {
    let Some(start) = hk_pkl.find(&format!("[\"{hook}\"]")) else {
        return "";
    };
    let rest = &hk_pkl[start..];
    let end = rest[1..]
        .find("\n    [\"")
        .map_or(rest.len(), |offset| offset + 1);
    &rest[..end]
}

/// The paths of one `local <name> = List(...)` of an `hk.pkl`. None if the list holds more than
/// quoted paths, or if an expression follows it.
fn hk_paths(hk_pkl: &str, name: &str) -> Option<Vec<String>> {
    let (_, rest) = hk_pkl.split_once(&format!("local {name} = List("))?;
    let (list, _) = rest.split_once(")\n")?;
    list.split(',')
        .map(|item| {
            let path = item.trim().strip_prefix('"')?.strip_suffix('"')?;
            (!path.contains(['"', ')'])).then(|| path.to_owned())
        })
        .collect()
}

/// The first step of a job that uses `action`.
fn step_using<'a>(job: &'a Json, action: &str) -> Option<&'a Json> {
    job["steps"].as_array()?.iter().find(|step| {
        step["uses"]
            .as_str()
            .is_some_and(|used| used.starts_with(action))
    })
}

/// The places in a workflow whose paths differ from the skipped paths of an `hk.pkl`.
fn path_list_gaps(workflow: &str, hk_pkl: &str) -> Vec<&'static str> {
    let workflow = yaml(workflow);
    let Some(skipped) = hk_paths(hk_pkl, "skippedPaths") else {
        return vec!["hk.pkl has no plain path list"];
    };
    let excluded = || skipped.iter().map(|path| format!("!{path}"));
    let mut gaps = Vec::new();

    let filters = step_using(&workflow["jobs"][DECISION_JOB], FILTER_ACTION)
        .and_then(|step| step["with"]["filters"].as_str())
        .map_or(Json::Null, yaml);
    let rust: Vec<String> = ["**".to_owned()].into_iter().chain(excluded()).collect();
    if filters != serde_json::json!({"rust": rust}) {
        gaps.push("the filters of the job affected differ from hk.pkl");
    }

    let patterns: Vec<String> = ["/*".to_owned()].into_iter().chain(excluded()).collect();
    let checkout = step_using(&workflow["jobs"]["rust"], "actions/checkout@");
    let sparse: Vec<&str> = checkout
        .and_then(|step| step["with"]["sparse-checkout"].as_str())
        .into_iter()
        .flat_map(str::lines)
        .collect();
    if sparse != patterns {
        gaps.push("the checkout of the job rust differs from hk.pkl");
    }
    if checkout.is_none_or(|step| step["with"]["sparse-checkout-cone-mode"] != false) {
        gaps.push("the checkout of the job rust reads its patterns as directories");
    }
    gaps
}

/// What lets CI skip the job `rust` with no decision that the change cannot break it.
fn decision_gaps(workflow: &str) -> Vec<&'static str> {
    let workflow = yaml(workflow);
    let job = &workflow["jobs"][DECISION_JOB];
    let mut gaps = Vec::new();
    if job["outputs"]["rust"] != RUST_DECISION {
        gaps.push("the output is not true for each uncertain answer");
    }
    if !job["if"].is_null() {
        gaps.push("the job affected does not always run");
    }
    let filter = step_using(job, FILTER_ACTION);
    if filter.is_none_or(|step| {
        step["id"] != "filter"
            || !step["if"].is_null()
            || !step["with"]["base"].is_null()
            || !step["with"]["ref"].is_null()
            || step["with"]["predicate-quantifier"] != "some-with-excludes"
            || step["with"]["token"] != ""
    }) {
        gaps.push("no filter step for each event, with excluded paths and fixed commits");
    }
    if !job["continue-on-error"].is_null()
        || filter.is_some_and(|step| !step["continue-on-error"].is_null())
    {
        gaps.push("an error of the filter does not fail the job affected");
    }
    let earlier = job["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|step| step["id"] == "earlier");
    if earlier.is_none_or(|step| {
        step["run"] != EARLIER_TASK
            || step["if"] != EARLIER_CONDITION
            || step["env"]["HEAD_COMMIT"] != "${{ github.event.pull_request.head.sha }}"
    }) {
        gaps.push("the earlier result is not read for an edit with the same base only");
    }
    let rust = &workflow["jobs"]["rust"];
    if rust["needs"] != DECISION_JOB || rust["if"] != RUST_CONDITION {
        gaps.push("the job rust does not follow the decision");
    }
    let check = rust["steps"].as_array().is_some_and(|steps| {
        steps.iter().any(|step| {
            step["run"] == "mise run check"
                && step["if"].is_null()
                && step["continue-on-error"].is_null()
        })
    });
    if !check {
        gaps.push("the job rust does not always run the check");
    }
    gaps
}

/// What is wrong in an `hk.pkl`: no step that calls a task, no hook, or a push check that can miss
/// a change.
fn hook_gaps(hk_pkl: &str) -> Vec<&'static str> {
    let steps = hk_pkl.split("\nhooks {").next().unwrap_or(hk_pkl);
    let mut gaps = Vec::new();
    if !steps.contains("check = \"mise run fmt\"") {
        gaps.push("no format step that calls the fmt task");
    }
    if !steps.contains("check = \"mise run lint:actions\"") {
        gaps.push("no workflow step that calls the lint:actions task");
    }
    if !steps.contains("check = \"mise run lint:changes\"") {
        gaps.push("no changelog step that calls the lint:changes task");
    }
    let specs = hook_block(steps, "specs");
    if !(specs.contains("check = \"mise run lint:specs\"") && specs.contains("\"openspec/**\"")) {
        gaps.push("no step on openspec/ that calls the lint:specs task");
    }
    let audit = hook_block(steps, "audit");
    if !(audit.contains("check = \"mise run test:audit\"")
        && audit.contains("\".agents/skills/tracking-audit/**\""))
    {
        gaps.push("no step on the audit skill that calls the test:audit task");
    }
    let scripts = hook_block(steps, "scripts");
    if !(scripts.contains("check = \"mise run test:scripts\"")
        && scripts.contains("\"scripts/**\"")
        && scripts.contains("\"mise.toml\""))
    {
        gaps.push("no step on scripts/ and mise.toml that calls the test:scripts task");
    }
    // Nothing is staged in `hk check`, so a scan of the staged content there scans nothing.
    let commit = hook_block(hk_pkl, "pre-commit");
    if steps.contains("Builtins.gitleaks")
        || !(commit.contains("Builtins.gitleaks") && commit.contains("scan = \"staged\""))
    {
        gaps.push("no secret scan of the staged content in the pre-commit hook alone");
    }
    let push = hook_block(hk_pkl, "pre-push");
    if steps.contains("mise run docs:check")
        || !(push.contains("check = \"mise run docs:check\"")
            && push.contains("\"docs/**\"")
            && push.contains("\"architecture/**\"")
            && push.contains("\"crates/mu-config/src/default-keys.toml\""))
    {
        gaps.push(
            "no docs check on docs/, architecture/ and the default keys in the pre-push hook alone",
        );
    }
    if !hook_block(hk_pkl, "commit-msg").contains("Builtins.check_conventional_commit") {
        gaps.push("no commit-msg hook with the conventional commit check");
    }
    let check = push
        .split_once("[\"check\"] {\n")
        .and_then(|(_, rest)| rest.split_once("\n            }\n"))
        .map_or("", |(step, _)| step);
    // The whole step is compared, because many settings of hk can skip a step.
    let step = format!(
        "                step_condition =\n                    {PUSH_CONDITION}\n                check = \"mise run check\""
    );
    if !check.contains("check = \"mise run check\"") {
        gaps.push("no pre-push hook that calls the check task");
    } else if check != step
        || !steps.contains(&format!("local pushDiff =\n    {PUSH_DIFF}\n"))
        || !steps.contains(PATHSPECS)
    {
        gaps.push("the push check can miss a change");
    }
    gaps
}

/// True if the `lint:pr-title` task gives the title to the check in a file. A title that is
/// an argument can be read as an option.
fn pr_title_task_reads_a_file(mise: &str) -> bool {
    let commands = commands_of(mise, "lint:pr-title");
    let writes_file = commands
        .iter()
        .any(|command| command.starts_with("printf") && command.contains("\"$PR_TITLE\" >"));
    let checks_file = commands.iter().any(|command| {
        command.starts_with("hk util check-conventional-commit") && !command.contains("PR_TITLE")
    });
    writes_file && checks_file
}

/// What keeps CI from checking the title of each pull request, after an edit too.
fn pr_title_gaps(workflow: &str) -> Vec<&'static str> {
    let workflow = yaml(workflow);
    let mut gaps = Vec::new();
    let edited = workflow["on"]["pull_request"]["types"]
        .as_array()
        .is_some_and(|types| types.iter().any(|event| event == "edited"));
    if !edited {
        gaps.push("the workflow does not run for an edited title");
    }
    let title_step = jobs(&workflow).into_iter().any(|(_, job)| {
        job["steps"].as_array().into_iter().flatten().any(|step| {
            step["run"] == "mise run lint:pr-title"
                && step["env"]["PR_TITLE"] == "${{ github.event.pull_request.title }}"
        })
    });
    if !title_step {
        gaps.push("no step gives the title to the lint:pr-title task");
    }
    gaps
}

/// What keeps CI from requiring the change note of a pull request.
fn change_note_gaps(workflow: &str) -> Vec<&'static str> {
    let workflow = yaml(workflow);
    let steps: Vec<&Json> = workflow["jobs"][PULL_REQUEST_JOB]["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .collect();
    let mut gaps = Vec::new();
    let task = steps.iter().any(|step| {
        step["run"] == "mise run lint:change-note"
            && step["if"].is_null()
            && step["continue-on-error"].is_null()
            && step["env"]["PR_TITLE"] == "${{ github.event.pull_request.title }}"
            && step["env"]["PR_BODY"] == "${{ github.event.pull_request.body }}"
            && step["env"]["CHANGE_NOTE_BASE"] == "${{ github.event.pull_request.base.sha }}"
    });
    if !task {
        gaps.push("no step gives the pull request to the lint:change-note task");
    }
    if !workflow["jobs"][PULL_REQUEST_JOB]["continue-on-error"].is_null() {
        gaps.push("a failed job does not fail the run");
    }
    let checkout = steps.iter().find(|step| {
        step["uses"]
            .as_str()
            .is_some_and(|action| action.starts_with("actions/checkout@"))
    });
    if checkout.is_none_or(|step| step["with"]["fetch-depth"] != 0) {
        gaps.push("the checkout has no history");
    }
    if checkout
        .is_none_or(|step| step["with"]["ref"] != "${{ github.event.pull_request.head.sha }}")
    {
        gaps.push("the checkout does not take the head of the branch");
    }
    gaps
}

/// The name that GitHub reports for a job: its `name`, or its id.
fn reported_name(workflow: &Json, id: &str) -> Option<String> {
    let job = workflow["jobs"].get(id)?;
    Some(job["name"].as_str().unwrap_or(id).to_owned())
}

/// The names of the checks that the ruleset requires.
fn required_contexts(ruleset: &Json) -> Vec<&str> {
    ruleset["rules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|rule| rule["type"] == "required_status_checks")
        .filter_map(|rule| rule["parameters"]["required_status_checks"].as_array())
        .flatten()
        .filter_map(|check| check["context"].as_str())
        .collect()
}

/// True if the ruleset requires exactly one check, the reported name of the aggregate job.
fn ruleset_requires_aggregate(ruleset: &str, workflow: &str) -> bool {
    let ruleset: Json = serde_json::from_str(ruleset).expect("the ruleset is JSON");
    let contexts = required_contexts(&ruleset);
    // The title check guards the commit on main only if a squash is the one merge method.
    let squash_only = ruleset["rules"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|rule| rule["type"] == "pull_request")
        .any(|rule| rule["parameters"]["allowed_merge_methods"] == serde_json::json!(["squash"]));
    let name = reported_name(&yaml(workflow), AGGREGATE_JOB);
    squash_only && contexts.len() == 1 && name.as_deref() == Some(contexts[0])
}

/// What keeps the aggregate job from covering every job: a job it does not need, no `always()`, a
/// skip that is not decided, or a failure that it accepts.
fn aggregate_gaps(workflow: &str) -> Vec<String> {
    let workflow = yaml(workflow);
    let Some(aggregate) = workflow["jobs"].get(AGGREGATE_JOB) else {
        return vec![format!("no {AGGREGATE_JOB} job")];
    };
    let needs: Vec<&str> = match &aggregate["needs"] {
        Json::String(need) => vec![need.as_str()],
        Json::Array(needs) => needs.iter().filter_map(Json::as_str).collect(),
        _ => Vec::new(),
    };
    let mut gaps: Vec<String> = jobs(&workflow)
        .into_iter()
        .map(|(id, _)| id.as_str())
        .filter(|id| *id != AGGREGATE_JOB && !needs.contains(id))
        .map(|id| format!("{AGGREGATE_JOB} does not need {id}"))
        .collect();
    let passes_results = aggregate["steps"]
        .as_array()
        .into_iter()
        .flatten()
        .any(|step| {
            step["uses"]
                .as_str()
                .is_some_and(|action| action.starts_with(AGGREGATE_ACTION))
                && step["with"]["jobs"].as_str() == Some("${{ toJSON(needs) }}")
        });
    if !passes_results {
        gaps.push(format!(
            "{AGGREGATE_JOB} does not give the job results to {AGGREGATE_ACTION}"
        ));
    }
    let with = step_using(aggregate, AGGREGATE_ACTION).map_or(&Json::Null, |step| &step["with"]);
    if with["allowed-skips"] != ALLOWED_SKIPS {
        gaps.push(format!(
            "{AGGREGATE_JOB} allows other skips than the decided ones"
        ));
    }
    let can_pass = |part: &Json| !part["continue-on-error"].is_null();
    let action = step_using(aggregate, AGGREGATE_ACTION);
    if !with["allowed-failures"].is_null()
        || can_pass(aggregate)
        || action.is_some_and(|step| can_pass(step) || !step["if"].is_null())
    {
        gaps.push(format!("{AGGREGATE_JOB} allows a failed job"));
    }
    if aggregate["if"].as_str() != Some("always()") {
        gaps.push(format!("{AGGREGATE_JOB} has no always() condition"));
    }
    gaps
}

const MISE: &str = r#"
[tools]
hk = "2.12.0"
node = { version = "26.13.1" }

[tasks.check]
depends = ["fmt", "lint", "test", "doc", "deny"]

[tasks.test]
run = "cargo nextest run --locked"
"#;

/// Each workflow file in `.github/workflows/`, with its name and its text.
fn workflow_files() -> Vec<(String, String)> {
    let dir = repo_root().join(".github/workflows");
    let mut files: Vec<(String, String)> = fs::read_dir(&dir)
        .expect("the workflow directory is readable")
        .map(|entry| {
            entry
                .expect("an entry of the workflow directory is readable")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| {
            std::path::Path::new(name)
                .extension()
                .is_some_and(|extension| extension == "yml" || extension == "yaml")
        })
        .map(|name| {
            let text = repo_file(&format!(".github/workflows/{name}"));
            (name, text)
        })
        .collect();
    files.sort();
    let names: Vec<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    assert!(
        names.contains(&"ci.yml") && names.contains(&"games.yml"),
        "ci.yml and games.yml are workflows: {names:?}"
    );
    files
}

fn project_workflows() -> impl Iterator<Item = (String, String)> {
    let files = workflow_files().into_iter();
    files.filter(|(name, _)| name != GENERATED_WORKFLOW)
}

fn workflow_with_step(run: &str) -> String {
    format!("jobs:\n  rust:\n    steps:\n      - run: {run}\n")
}

#[test]
fn ci_steps_are_tasks() {
    let none: Vec<String> = Vec::new();
    let mise = repo_file("mise.toml");
    for (name, workflow) in project_workflows() {
        assert_eq!(steps_that_are_not_tasks(&workflow, &mise), none, "{name}");
    }
    assert_eq!(
        steps_that_are_not_tasks(&workflow_with_step("mise run check"), MISE),
        none
    );

    for run in [
        "mise run check && cargo test",
        "mise run check;cargo test",
        "cargo test --workspace",
        "mise run absent",
        "mise exec -- hk check --all",
    ] {
        assert_eq!(
            steps_that_are_not_tasks(&workflow_with_step(&format!("{run:?}")), MISE),
            [run],
            "one command: {run}"
        );
    }
    let two_lines = "jobs:\n  rust:\n    steps:\n      - run: |\n          mise run check\n          cargo test\n";
    assert_eq!(steps_that_are_not_tasks(two_lines, MISE).len(), 1);
}

#[test]
fn ci_states_no_tool_release() {
    let none: Vec<String> = Vec::new();
    let releases = tool_releases(&repo_file("mise.toml"), &repo_file("rust-toolchain.toml"));
    for (name, workflow) in project_workflows() {
        assert_eq!(releases_in_workflow(&workflow, &releases), none, "{name}");
    }

    // The string form and the table form of a tool are both found, and the Rust channel too.
    let toolchain = "[toolchain]\nchannel = \"1.90.0\"\n";
    let found = tool_releases(MISE, toolchain);
    assert_eq!(found, ["2.12.0", "26.13.1", "1.90.0"]);

    assert_eq!(
        releases_in_workflow("node-version: 26.13.1", &found),
        ["26.13.1"]
    );
    assert_eq!(
        releases_in_workflow("node-version: 26.13", &found),
        ["26.13.1"]
    );
    assert_eq!(releases_in_workflow("toolchain: 1.90", &found), ["1.90.0"]);
    // A release inside a longer number is another number.
    assert_eq!(releases_in_workflow("uses: x@abc # v12.12.0", &found), none);
    assert_eq!(releases_in_workflow("uses: x@abc # v2.12.1", &found), none);
    assert_eq!(
        releases_in_workflow("uses: x@abc # v3.2.12.0", &found),
        none
    );
    assert_eq!(
        releases_in_workflow("uses: x@abc # v2.12.0.1", &found),
        none
    );
}

#[test]
#[should_panic(expected = "mise.toml holds a tool release")]
fn ci_states_no_tool_release_needs_a_release() {
    // The Rust channel alone does not count: a mise.toml in which the rule finds no tool is a failure.
    let _ = tool_releases(
        "[tasks.fmt]\nrun = \"cargo fmt\"\n",
        "[toolchain]\nchannel = \"1.90.0\"\n",
    );
}

#[test]
fn cargo_tasks_use_locked() {
    let none: Vec<String> = Vec::new();
    assert_eq!(cargo_commands_without_locked(&repo_file("mise.toml")), none);
    assert_eq!(
        cargo_commands_without_locked("[tasks.fmt]\nrun = \"cargo fmt --check\"\n"),
        none
    );

    let second = ["cargo test --workspace --doc"];
    let one_string =
        "[tasks.test]\nrun = \"cargo nextest run --locked && cargo test --workspace --doc\"\n";
    assert_eq!(cargo_commands_without_locked(one_string), second);
    let list =
        "[tasks.test]\nrun = [\"cargo nextest run --locked\", \"cargo test --workspace --doc\"]\n";
    assert_eq!(cargo_commands_without_locked(list), second);
    // A command after `||` or `|`, and a command after an environment setting, are commands too.
    for joined in [
        "cargo nextest run --locked || cargo test --workspace --doc",
        "cargo nextest run --locked | tee log; RUSTFLAGS=-Dwarnings cargo test --workspace --doc",
    ] {
        let task = format!("[tasks.test]\nrun = \"{joined}\"\n");
        assert_eq!(cargo_commands_without_locked(&task), second, "{joined}");
    }
}

#[test]
fn check_runs_every_task() {
    let none: Vec<&str> = Vec::new();
    assert_eq!(tasks_missing_from_check(&repo_file("mise.toml")), none);

    let four = "[tasks.check]\ndepends = [\"fmt\", \"lint\", \"test\", \"doc\"]\n";
    assert_eq!(tasks_missing_from_check(four), ["deny"]);
    assert_eq!(
        tasks_missing_from_check("[tasks.check]\nrun = \"true\"\n"),
        CHECK_TASKS
    );
}

#[test]
fn hk_pins_match_mise() {
    assert!(hk_pins_match(&repo_file("hk.pkl"), &repo_file("mise.toml")));

    let line = |keyword: &str, tag: &str, package: &str, file: &str| {
        format!(
            "{keyword} \"package://github.com/jdx/hk/releases/download/v{tag}/hk@{package}#/{file}.pkl\"\n"
        )
    };
    let pkl = |tag: &str, package: &str| {
        line("amends", tag, package, "Config") + &line("import", tag, package, "Builtins")
    };
    assert!(hk_pins_match(&pkl("2.12.0", "2.12.0"), MISE));
    // The tag and the package release differ inside one line.
    assert!(!hk_pins_match(&pkl("2.12.0", "2.11.0"), MISE));
    // The four releases agree, but not with mise.toml.
    assert!(!hk_pins_match(&pkl("2.13.0", "2.13.0"), MISE));
    // One import line is absent.
    assert!(!hk_pins_match(
        &line("amends", "2.12.0", "2.12.0", "Config"),
        MISE
    ));
}

#[test]
fn check_tasks_fail_on_warnings() {
    let mise = repo_file("mise.toml");
    assert!(lint_task_denies_warnings(&mise));
    assert!(doc_task_denies_warnings(&mise));

    let lint = |run: &str| format!("[tasks.lint]\nrun = \"{run}\"\n");
    assert!(lint_task_denies_warnings(&lint(
        "cargo clippy --all-features --locked -- -D warnings"
    )));
    assert!(!lint_task_denies_warnings(&lint(
        "cargo clippy --all-features --locked"
    )));
    assert!(!lint_task_denies_warnings(&lint(
        "cargo clippy --locked -- -D warnings"
    )));
    assert!(!lint_task_denies_warnings(&lint(
        "cargo clippy --all-features -- -W warnings"
    )));

    let doc = |env: &str| format!("[tasks.doc]\n{env}run = \"cargo doc --locked\"\n");
    assert!(doc_task_denies_warnings(&doc(
        "env = { RUSTDOCFLAGS = \"-D warnings\" }\n"
    )));
    assert!(!doc_task_denies_warnings(&doc("")));
    assert!(!doc_task_denies_warnings(&doc(
        "env = { RUSTDOCFLAGS = \"-W warnings\" }\n"
    )));
}

#[test]
fn test_task_runs_the_doc_tests() {
    assert!(test_task_runs_doc_tests(&repo_file("mise.toml")));

    let test = |run: &str| format!("[tasks.test]\nrun = {run}\n");
    assert!(test_task_runs_doc_tests(&test(
        "[\"cargo nextest run --workspace --locked\", \"cargo test --workspace --doc --locked\"]"
    )));
    assert!(!test_task_runs_doc_tests(&test(
        "\"cargo nextest run --workspace --locked\""
    )));
    assert!(!test_task_runs_doc_tests(&test(
        "\"cargo test --workspace --doc --locked\""
    )));
}

#[test]
fn mise_names_no_identity() {
    let mise = repo_file("mise.toml");
    assert_eq!(identity_names(&mise), Vec::<&str>::new());
    assert!(!sets_key(&toml(&mise).into(), "MU_SIGN_IDENTITY"));

    let name = "Example Person (ABCDE12345)";
    for text in [
        format!("run = 'codesign --sign \"Developer ID Application: {name}\" mu'"),
        format!("run = 'identity=\"Developer ID Application: {name}\"'"),
        format!("[env]\nIDENTITY = \"Apple Development: {name}\""),
    ] {
        assert_eq!(identity_names(&text), [name], "{text}");
    }
    for digits in ["0123456789ABCDEF", "0123456789abcdef"] {
        let hash = &digits.repeat(3)[..40];
        let text = format!("run = 'codesign --sign {hash} mu'");
        assert_eq!(identity_names(&text), [hash]);
    }
    for text in [
        "[env]\nMU_SIGN_IDENTITY = \"Example Person\"",
        "[tasks.build]\nenv = { MU_SIGN_IDENTITY = \"ABCDE12345\" }",
    ] {
        assert!(sets_key(&toml(text).into(), "MU_SIGN_IDENTITY"), "{text}");
    }
}

#[test]
fn checks_sign_nothing() {
    assert_eq!(signing_checks(&repo_file("mise.toml")), BTreeSet::new());

    let found = |check: &str, test: &str| {
        let mise = format!(
            "[tasks.check]\ndepends = [{check}]\n[tasks.test]\n{test}\n[tasks.build]\nrun = \"true\""
        );
        signing_checks(&mise).into_iter().collect::<Vec<_>>()
    };
    let test = "run = \"cargo nextest run\"";
    assert_eq!(found("\"test\"", test), Vec::<String>::new());
    assert_eq!(found("\"test\", \"build\"", test), ["build"]);
    assert_eq!(found("\"test\", \"buil*\"", test), ["buil*"]);
    for (signs, hit) in [
        ("run = \"codesign --sign - target/debug/mu\"", "test"),
        ("run = [\"cargo nextest run\", \"mise run build\"]", "test"),
        ("run = \"mise r build\"", "test"),
        ("run = [{ task = \"build\" }]", "build"),
        ("depends = [\"build\"]", "build"),
        ("depends_post = \"build\"", "build"),
    ] {
        assert_eq!(found("\"test\"", signs), [hit], "{signs}");
    }
}

#[test]
fn ci_runs_the_build_task() {
    let none: Vec<&str> = Vec::new();
    assert_eq!(build_job_gaps(&repo_file(".github/workflows/ci.yml")), none);

    let job = |systems: &str, step: &str| {
        format!(
            "jobs:\n  rust:\n    runs-on: {RUST_RUNNER}\n    strategy:\n      matrix:\n        os: [{systems}]\n    steps:\n      - {step}\n"
        )
    };
    let both = "ubuntu-latest, macos-latest";
    let build = "run: mise run build";
    assert_eq!(build_job_gaps(&job(both, build)), none);
    assert_eq!(
        build_job_gaps(&job(both, "run: mise run check")),
        ["no step"]
    );
    for key in ["if: runner.os == 'Linux'", "continue-on-error: true"] {
        assert_eq!(
            build_job_gaps(&job(both, &format!("{build}\n        {key}"))),
            ["a step that can be skipped"],
            "{key}"
        );
    }
    let job_with =
        |keys: &str| job(both, build).replace("  rust:\n", &format!("  rust:\n    {keys}\n"));
    let decided = format!("if: {RUST_CONDITION}");
    assert_eq!(build_job_gaps(&job_with(&decided)), none);
    for keys in [
        "if: github.event_name == 'push'",
        "continue-on-error: true",
        &format!("{decided}\n    continue-on-error: true"),
    ] {
        assert_eq!(
            build_job_gaps(&job_with(keys)),
            ["a step that can be skipped"],
            "{keys}"
        );
    }
    assert_eq!(
        build_job_gaps(&job("ubuntu-latest", build)),
        ["not on macOS"]
    );
    assert_eq!(
        build_job_gaps(&job("macos-latest", build)),
        ["not on Linux"]
    );
    for (part, other) in [
        (" || matrix.os }}", " }}"),
        ("head.repo.full_name == github.repository", "head.repo.fork"),
    ] {
        assert_eq!(
            build_job_gaps(&job(both, build).replace(part, other)),
            ["not on Linux", "not on macOS"],
            "{other}"
        );
    }
}

#[test]
fn dependency_policy_holds() {
    let none: Vec<&str> = Vec::new();
    assert_eq!(dependency_policy_gaps(&repo_file("deny.toml")), none);

    let policy = |licenses: &str, rest: &str| {
        format!(
            "[graph]\nall-features = true\n[licenses]\nallow = [{licenses}]\n[bans]\nwildcards = \"deny\"\n[sources]\nunknown-registry = \"deny\"\nunknown-git = \"deny\"\n{rest}"
        )
    };
    assert_eq!(dependency_policy_gaps(&policy("\"MIT\"", "")), none);
    assert_eq!(
        dependency_policy_gaps(&policy("\"MIT\", \"GPL-3.0-only\"", "")),
        ["a copyleft license is allowed"]
    );
    assert_eq!(
        dependency_policy_gaps(&policy("\"LGPL-2.1-or-later\"", "")),
        ["a copyleft license is allowed"]
    );
    assert_eq!(
        dependency_policy_gaps(&policy("", "")),
        ["no allowed license"]
    );
    assert_eq!(
        dependency_policy_gaps(&policy("\"MIT\"", "[licenses.private]\nignore = true\n")),
        ["a private crate is not checked"]
    );
    assert_eq!(
        dependency_policy_gaps("[licenses]\nallow = [\"MIT\"]\n"),
        [
            "optional dependencies are not checked",
            "a wildcard dependency is allowed",
            "an unknown source is allowed"
        ]
    );
}

#[test]
fn hooks_call_the_tasks() {
    let none: Vec<&str> = Vec::new();
    assert_eq!(hook_gaps(&repo_file("hk.pkl")), none);

    let steps = concat!(
        "steps {\n",
        "    [\"fmt\"] {\n        check = \"mise run fmt\"\n    }\n",
        "    [\"actions\"] {\n        check = \"mise run lint:actions\"\n    }\n",
        "    [\"changes\"] {\n        check = \"mise run lint:changes\"\n    }\n",
        "    [\"specs\"] {\n        glob = \"openspec/**\"\n        check = \"mise run lint:specs\"\n    }\n",
        "    [\"audit\"] {\n        glob = \".agents/skills/tracking-audit/**\"\n        check = \"mise run test:audit\"\n    }\n",
        "    [\"scripts\"] {\n        glob = List(\"scripts/**\", \"mise.toml\")\n        check = \"mise run test:scripts\"\n    }\n",
        "}\n",
    );
    let steps = &format!("{PATHSPECS}local pushDiff =\n    {PUSH_DIFF}\n{steps}");
    let scan = "    [\"pre-commit\"] {\n        steps {\n            [\"secrets\"] = (Builtins.gitleaks) { scan = \"staged\" }\n        }\n    }\n";
    let commit = "    [\"commit-msg\"] {\n        steps {\n            [\"conventional\"] = Builtins.check_conventional_commit\n        }\n    }\n";
    let push = concat!(
        "    [\"pre-push\"] {\n        steps {\n",
        "            [\"check\"] {\n                step_condition =\n                    CONDITION\n                check = \"mise run check\"\n            }\n",
        "            [\"docs\"] {\n                glob = List(\"docs/**\", \"architecture/**\", \"crates/mu-config/src/default-keys.toml\")\n                check = \"mise run docs:check\"\n            }\n",
        "        }\n    }\n",
    );
    let push = &push.replace("CONDITION", PUSH_CONDITION);
    let pkl = |steps: &str, hooks: &[&str]| format!("{steps}\nhooks {{\n{}}}\n", hooks.concat());
    assert_eq!(hook_gaps(&pkl(steps, &[scan, commit, push])), none);
    assert_eq!(
        hook_gaps(&pkl(steps, &[scan, push])),
        ["no commit-msg hook with the conventional commit check"]
    );
    let no_check = push.replace("check = \"mise run check\"", "check = \"true\"");
    assert_eq!(
        hook_gaps(&pkl(steps, &[scan, commit, &no_check])),
        ["no pre-push hook that calls the check task"]
    );
    // A raw command in a step is not a call of the task.
    let raw = steps.replace("mise run fmt", "cargo fmt --check");
    assert_eq!(
        hook_gaps(&pkl(&raw, &[scan, commit, push])),
        ["no format step that calls the fmt task"]
    );
    // The check task in the wrong hook does not count for the pre-push hook.
    let wrong_hook = commit.replace(
        "Builtins.check_conventional_commit",
        "check = \"mise run check\"",
    );
    assert_eq!(hook_gaps(&pkl(steps, &[scan, &wrong_hook])).len(), 3);

    for (case, steps, hooks, gap) in [
        (
            "the spec step on every file",
            steps.replace("glob = \"openspec/**\"\n        ", ""),
            vec![scan, commit, push],
            "no step on openspec/ that calls the lint:specs task",
        ),
        (
            "no audit step",
            steps.replace("mise run test:audit", "python -m unittest"),
            vec![scan, commit, push],
            "no step on the audit skill that calls the test:audit task",
        ),
        (
            "the scan as a top-level step",
            steps.replace(
                "steps {\n",
                "steps {\n    [\"secrets\"] = Builtins.gitleaks\n",
            ),
            vec![commit, push],
            "no secret scan of the staged content in the pre-commit hook alone",
        ),
        (
            "the scan in both places",
            steps.replace(
                "steps {\n",
                "steps {\n    [\"secrets\"] = Builtins.gitleaks\n",
            ),
            vec![scan, commit, push],
            "no secret scan of the staged content in the pre-commit hook alone",
        ),
        (
            "the scan of the working tree",
            steps.to_owned(),
            vec![
                "    [\"pre-commit\"] {\n        steps {\n            [\"secrets\"] = Builtins.gitleaks\n        }\n    }\n",
                commit,
                push,
            ],
            "no secret scan of the staged content in the pre-commit hook alone",
        ),
        (
            "the docs check before each commit",
            steps.replace(
                "steps {\n",
                "steps {\n    [\"docs\"] {\n        check = \"mise run docs:check\"\n    }\n",
            ),
            vec![scan, commit, push],
            "no docs check on docs/, architecture/ and the default keys in the pre-push hook alone",
        ),
        (
            "the docs check with no architecture",
            steps.to_owned(),
            vec![scan, commit, &push.replace(", \"architecture/**\"", "")],
            "no docs check on docs/, architecture/ and the default keys in the pre-push hook alone",
        ),
    ] {
        assert_eq!(hook_gaps(&pkl(&steps, &hooks)), [gap], "{case}");
    }
}

#[test]
fn one_path_list_decides_the_skip() {
    let gaps = path_list_gaps(&repo_file(".github/workflows/ci.yml"), &repo_file("hk.pkl"));
    assert_eq!(gaps, Vec::<&str>::new());
}

#[test]
fn ci_skips_rust_by_the_decision_only() {
    let gaps = decision_gaps(&repo_file(".github/workflows/ci.yml"));
    assert_eq!(gaps, Vec::<&str>::new());
}

#[test]
fn each_commit_on_main_keeps_its_run() {
    let workflow = yaml(&repo_file(".github/workflows/ci.yml"));
    assert_eq!(
        workflow["concurrency"],
        serde_json::json!({"group": CI_GROUP, "cancel-in-progress": CI_CANCEL})
    );
}

#[test]
fn pr_title_reaches_the_check_as_a_file() {
    assert!(pr_title_task_reads_a_file(&repo_file("mise.toml")));

    let task = |run: &str| format!("[tasks.\"lint:pr-title\"]\nrun = \'\'\'\n{run}\n\'\'\'\n");
    assert!(pr_title_task_reads_a_file(&task(
        "printf '%s\\n' \"$PR_TITLE\" > \"$title_file\"\nhk util check-conventional-commit \"$title_file\""
    )));
    // The title as an argument can be read as an option, for example `--help`.
    assert!(!pr_title_task_reads_a_file(&task(
        "hk util check-conventional-commit \"$PR_TITLE\""
    )));
    assert!(!pr_title_task_reads_a_file(&task(
        "cog verify \"$PR_TITLE\""
    )));
}

#[test]
fn ci_checks_the_pr_title() {
    let none: Vec<&str> = Vec::new();
    assert_eq!(pr_title_gaps(&repo_file(".github/workflows/ci.yml")), none);

    let workflow = |types: &str, env: &str| {
        format!(
            "on:\n  pull_request:\n{types}jobs:\n  commits:\n    steps:\n      - run: mise run lint:pr-title\n{env}"
        )
    };
    let types = "    types: [opened, edited, synchronize, reopened]\n";
    let env = "        env:\n          PR_TITLE: ${{ github.event.pull_request.title }}\n";
    assert_eq!(pr_title_gaps(&workflow(types, env)), none);
    assert_eq!(
        pr_title_gaps(&workflow("", env)),
        ["the workflow does not run for an edited title"]
    );
    assert_eq!(
        pr_title_gaps(&workflow(types, "")),
        ["no step gives the title to the lint:pr-title task"]
    );
}

#[test]
fn ci_requires_a_change_note() {
    let none: Vec<&str> = Vec::new();
    let ci = repo_file(".github/workflows/ci.yml");
    assert_eq!(change_note_gaps(&ci), none);

    assert_eq!(
        change_note_gaps(&ci.replace("fetch-depth: 0", "fetch-depth: 1")),
        ["the checkout has no history"]
    );
    let no_step = ["no step gives the pull request to the lint:change-note task"];
    assert_eq!(change_note_gaps(&ci.replace("PR_BODY:", "BODY:")), no_step);
    let step = "- run: mise run lint:change-note\n";
    for key in ["if: false", "continue-on-error: true"] {
        let changed = ci.replace(step, &format!("{step}        {key}\n"));
        assert_eq!(change_note_gaps(&changed), no_step, "{key}");
    }
    let job = "  commits:\n";
    assert_eq!(
        change_note_gaps(&ci.replace(job, &format!("{job}    continue-on-error: true\n"))),
        ["a failed job does not fail the run"]
    );
    assert_eq!(
        change_note_gaps(&ci.replace("ref: ${{", "branch: ${{")),
        ["the checkout does not take the head of the branch"]
    );
}

#[test]
fn ruleset_requires_ci_ok() {
    assert!(ruleset_requires_aggregate(
        &repo_file(".github/rulesets/main.json"),
        &repo_file(".github/workflows/ci.yml")
    ));

    let ruleset = |contexts: &[&str]| {
        let checks: Vec<String> = contexts
            .iter()
            .map(|context| format!("{{\"context\": \"{context}\"}}"))
            .collect();
        format!(
            "{{\"rules\": [{PULL_REQUEST_RULE}, {{\"type\": \"required_status_checks\", \"parameters\": {{\"required_status_checks\": [{}]}}}}]}}",
            checks.join(", ")
        )
    };
    let workflow = "jobs:\n  ci-ok:\n    steps: []\n";
    assert!(ruleset_requires_aggregate(&ruleset(&["ci-ok"]), workflow));
    // GitHub reports the name of a job, not its id.
    let renamed = "jobs:\n  ci-ok:\n    name: all green\n    steps: []\n";
    assert!(!ruleset_requires_aggregate(&ruleset(&["ci-ok"]), renamed));
    assert!(ruleset_requires_aggregate(
        &ruleset(&["all green"]),
        renamed
    ));
    assert!(!ruleset_requires_aggregate(&ruleset(&[]), workflow));
    assert!(!ruleset_requires_aggregate(
        &ruleset(&["ci-ok", "docs"]),
        workflow
    ));
    assert!(!ruleset_requires_aggregate("{\"rules\": []}", workflow));
    // A merge commit or a rebase puts the commits of the branch on main, not the title.
    let with_merge = ruleset(&["ci-ok"]).replace("[\"squash\"]", "[\"squash\", \"merge\"]");
    assert!(!ruleset_requires_aggregate(&with_merge, workflow));
}

#[test]
fn ci_ok_covers_every_job() {
    let none: Vec<String> = Vec::new();
    assert_eq!(aggregate_gaps(&repo_file(".github/workflows/ci.yml")), none);

    let step = "    steps:\n      - uses: re-actors/alls-green@0000000\n        with:\n          jobs: ${{ toJSON(needs) }}\n";
    let step = &format!("{step}          allowed-skips: {ALLOWED_SKIPS}\n");
    let workflow = |needs: &str, condition: &str, steps: &str| {
        format!(
            "jobs:\n  rust: {{}}\n  docs: {{}}\n  ci-ok:\n    needs: {needs}\n{condition}{steps}"
        )
    };
    let always = "    if: always()\n";
    assert_eq!(
        aggregate_gaps(&workflow("[rust, docs]", always, step)),
        none
    );
    assert_eq!(
        aggregate_gaps(&workflow("[rust]", always, step)),
        ["ci-ok does not need docs"]
    );
    assert_eq!(
        aggregate_gaps(&workflow("[rust, docs]", "", step)),
        ["ci-ok has no always() condition"]
    );
    let other_skips = "ci-ok allows other skips than the decided ones";
    // A step that does not read the job results cannot fail for a failed job.
    assert_eq!(
        aggregate_gaps(&workflow(
            "[rust, docs]",
            always,
            "    steps:\n      - run: mise run check\n"
        )),
        [
            "ci-ok does not give the job results to re-actors/alls-green@",
            other_skips
        ]
    );

    let ci = repo_file(".github/workflows/ci.yml");
    let skips = format!("allowed-skips: {ALLOWED_SKIPS}\n");
    assert!(ci.contains(&skips));
    for (case, allowed) in [
        ("rust with no decision", "commits, rust"),
        (
            "rust for a missing decision",
            "commits${{ needs.affected.outputs.rust != 'true' && ', rust' || '' }}",
        ),
        (
            "the decision job",
            "commits, affected${{ needs.affected.outputs.rust == 'false' && ', rust' || '' }}",
        ),
        ("no decided skip", "commits"),
    ] {
        let changed = ci.replace(&skips, &format!("allowed-skips: {allowed}\n"));
        assert_eq!(aggregate_gaps(&changed), [other_skips], "{case}");
    }
    for (case, from, to) in [
        (
            "an allowed failure",
            skips.as_str(),
            format!("{skips}          allowed-failures: affected\n"),
        ),
        (
            "a step that cannot fail",
            "      - uses: re-actors/",
            "      - continue-on-error: true\n        uses: re-actors/".to_owned(),
        ),
        (
            "a step that can be skipped",
            "      - uses: re-actors/",
            "      - if: success()\n        uses: re-actors/".to_owned(),
        ),
        (
            "a job that cannot fail",
            "    name: ci-ok\n",
            "    name: ci-ok\n    continue-on-error: true\n".to_owned(),
        ),
    ] {
        assert!(ci.contains(from), "{case}");
        assert_eq!(
            aggregate_gaps(&ci.replace(from, &to)),
            ["ci-ok allows a failed job"],
            "{case}"
        );
    }
    assert_eq!(
        aggregate_gaps(&ci.replace("needs: [affected, rust,", "needs: [rust,")),
        ["ci-ok does not need affected"]
    );
    assert_eq!(aggregate_gaps("jobs:\n  rust: {}\n"), ["no ci-ok job"]);
}

/// True if `[tools]` of a `mise.toml` pins `tool` to a release.
fn pins_tool(mise: &str, tool: &str) -> bool {
    toml(mise)
        .get("tools")
        .and_then(|tools| tools.get(tool))
        .and_then(toml::Value::as_str)
        .is_some_and(|release| release.chars().next().is_some_and(|c| c.is_ascii_digit()))
}

/// True if `task` has one command, it starts with `start`, and each of `words` is one of its words.
fn task_runs(mise: &str, task: &str, start: &str, words: &[&str]) -> bool {
    let commands = commands_of(mise, task);
    commands.len() == 1
        && commands[0].starts_with(start)
        && words
            .iter()
            .all(|word| commands[0].split_whitespace().any(|part| part == *word))
}

/// True if the `lint:specs` task validates the specs alone, in strict mode, with a pinned CLI.
fn specs_task_holds(mise: &str) -> bool {
    pins_tool(mise, "npm:@fission-ai/openspec")
        && task_runs(
            mise,
            "lint:specs",
            "openspec validate ",
            &["--specs", "--strict", "--no-interactive"],
        )
        && !commands_of(mise, "lint:specs")
            .iter()
            .any(|command| command.contains("--all") || command.contains("--changes"))
}

/// True if the `test:audit` task runs the tests of the audit skill with a pinned Python.
fn audit_task_holds(mise: &str) -> bool {
    pins_tool(mise, "python")
        && task_runs(
            mise,
            "test:audit",
            "python -m unittest ",
            &[".agents/skills/tracking-audit"],
        )
}

#[test]
fn specs_task_validates_the_specs() {
    let mise = repo_file("mise.toml");
    assert!(specs_task_holds(&mise));
    let task = "openspec validate --specs --strict --no-interactive";
    for (case, broken) in [
        (
            "no pin",
            mise.replace("\"npm:@fission-ai/openspec\"", "\"npm:other\""),
        ),
        (
            "no strict mode",
            mise.replace(task, "openspec validate --specs --no-interactive"),
        ),
        (
            "the drafts too",
            mise.replace(task, "openspec validate --all --strict --no-interactive"),
        ),
    ] {
        assert!(!specs_task_holds(&broken), "{case} breaks the rule");
    }
}

#[test]
fn scripts_task_runs_the_tests() {
    let mise = repo_file("mise.toml");
    assert!(pins_tool(&mise, "pypi:pytest"));
    assert!(task_runs(&mise, "test:scripts", "pytest ", &["scripts"]));
}

#[test]
fn audit_task_runs_the_tests() {
    let mise = repo_file("mise.toml");
    assert!(audit_task_holds(&mise));
    for (case, broken) in [
        ("no pin", mise.replace("\npython = ", "\nother = ")),
        (
            "another directory",
            mise.replace("-s .agents/skills/tracking-audit", "-s .agents/skills"),
        ),
    ] {
        assert!(!audit_task_holds(&broken), "{case} breaks the rule");
    }
}

#[test]
fn gitleaks_is_pinned() {
    let mise = repo_file("mise.toml");
    assert!(pins_tool(&mise, "gitleaks"));
    assert!(!pins_tool(
        &mise.replace("\ngitleaks = ", "\nother = "),
        "gitleaks"
    ));
    assert!(!pins_tool("[tools]\ngitleaks = \"latest\"\n", "gitleaks"));
}

/// True if one rule of `rules.design` names both a change that builds on a spike and the part
/// "Using a spike" of the spikes page.
fn design_rules_name_spikes_page(config: &str) -> bool {
    yaml(config)["rules"]["design"]
        .as_array()
        .is_some_and(|rules| {
            rules
                .iter()
                .filter_map(Json::as_str)
                .any(|rule| rule.contains("builds on a spike") && rule.contains("Using a spike"))
        })
}

#[test]
fn design_rules_cover_spikes() {
    assert!(design_rules_name_spikes_page(&repo_file(
        "openspec/config.yaml"
    )));

    let config = |rules: &[&str]| {
        let list: String = rules
            .iter()
            .map(|rule| ["    - ", rule, "\n"].concat())
            .collect();
        format!("rules:\n  design:\n{list}")
    };
    assert!(design_rules_name_spikes_page(&config(&[
        "If the change builds on a spike, follow Using a spike"
    ])));
    for (case, rules) in [
        (
            "two rules",
            vec![
                "If the change builds on a spike, read it",
                "Follow Using a spike",
            ],
        ),
        (
            "no Using a spike",
            vec!["If the change builds on a spike, read its page"],
        ),
        ("no builds on a spike", vec!["Follow Using a spike"]),
    ] {
        assert!(
            !design_rules_name_spikes_page(&config(&rules)),
            "{case} breaks the rule"
        );
    }
}

#[test]
fn textarea_comes_from_the_fork() {
    assert!(comes_from(
        &repo_file("Cargo.lock"),
        "ratatui-textarea",
        TEXTAREA_FORK
    ));

    let package = |source: &str| {
        format!(
            "[[package]]\nname = \"ratatui-textarea\"\nversion = \"0.9.4\"\nsource = \"{source}\"\n"
        )
    };
    let fork = "git+https://github.com/seanb4t/ratatui-textarea?rev=abc#abc";
    let registry = "registry+https://github.com/rust-lang/crates.io-index";
    assert!(comes_from(
        &package(fork),
        "ratatui-textarea",
        TEXTAREA_FORK
    ));
    for (case, lock) in [
        ("the registry", package(registry)),
        ("both sources", package(fork) + &package(registry)),
        ("no package", String::new()),
    ] {
        assert!(
            !comes_from(&lock, "ratatui-textarea", TEXTAREA_FORK),
            "{case} breaks the rule"
        );
    }
}

#[test]
fn ratatui_crates_come_from_the_fork() {
    let lock = repo_file("Cargo.lock");
    for name in RATATUI_CRATES {
        assert!(comes_from(&lock, name, RATATUI_FORK), "{name}");
    }

    let core = |source: &str| {
        format!(
            "[[package]]\nname = \"ratatui-core\"\nversion = \"0.1.2\"\nsource = \"{source}\"\n"
        )
    };
    let fork = "git+https://github.com/seanb4t/ratatui?rev=abc#abc";
    let other = "git+https://github.com/seanb4t/ratatui-textarea?rev=abc#abc";
    assert!(comes_from(&core(fork), "ratatui-core", RATATUI_FORK));
    assert!(
        !comes_from(&core(other), "ratatui-core", RATATUI_FORK),
        "the textarea fork is not the ratatui fork"
    );
}

#[test]
fn termina_comes_from_the_fork() {
    assert!(comes_from(
        &repo_file("Cargo.lock"),
        "termina",
        TERMINA_FORK
    ));
}

/// The directory of the game images of the live tests.
const GAMES_DIR: &str = "crates/mu-server/tests/games";
/// The families of the live tests: one directory for each under [`GAMES_DIR`].
fn game_families() -> Vec<String> {
    let dir = repo_root().join(GAMES_DIR);
    let mut families: Vec<String> = fs::read_dir(&dir)
        .unwrap_or_else(|error| panic!("{} is not readable: {error}", dir.display()))
        .map(|entry| entry.expect("an entry of the games directory is readable"))
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    families.sort();
    assert!(!families.is_empty(), "{GAMES_DIR} holds no family");
    families
}

/// Whether `line` is a comment that the Renovate preset `customManagers:dockerfileVersions`
/// reads: a datasource, then a dependency name (`depName`).
fn is_renovate_comment(line: &str) -> bool {
    let mut words = line.split_whitespace();
    words.next() == Some("#")
        && words.next() == Some("renovate:")
        && words.next().is_some_and(|word| {
            word.strip_prefix("datasource=")
                .is_some_and(|value| !value.is_empty())
        })
        && words.next().is_some_and(|word| {
            word.strip_prefix("depName=")
                .is_some_and(|value| !value.is_empty())
        })
}

/// Whether `line` is `ARG <NAME>_VERSION=<value>`, the form of that preset that the game images
/// use.
fn is_release_argument(line: &str) -> bool {
    line.strip_prefix("ARG ")
        .and_then(|rest| rest.split_once('='))
        .is_some_and(|(name, value)| name.ends_with("_VERSION") && !value.is_empty())
}

/// The capture of a commit in the match string of a `git-refs` custom manager.
const COMMIT_CAPTURE: &str = "=(?<currentDigest>[0-9a-f]{40})";

/// The custom managers of `renovate` that name `/^<path>$/` in `managerFilePatterns`.
fn managers_of<'a>(renovate: &'a Json, path: &str) -> impl Iterator<Item = &'a Json> {
    let pattern = format!("/^{path}$/");
    let managers = renovate["customManagers"].as_array().into_iter().flatten();
    managers.filter(move |manager| {
        manager["managerFilePatterns"]
            .as_array()
            .is_some_and(|patterns| patterns.iter().any(|value| *value == *pattern))
    })
}

/// The release arguments of the Dockerfile at `path` that a `git-refs` custom manager of
/// `renovate` reads as a commit: the manager names `/^<path>$/` in `managerFilePatterns`, and a
/// match string is exactly `ARG <NAME>=` and the capture of a commit.
fn managed_arguments(renovate: &str, path: &str) -> BTreeSet<String> {
    let renovate: Json = serde_json::from_str(renovate).expect("the text is JSON");
    managers_of(&renovate, path)
        .filter(|manager| manager["datasourceTemplate"] == "git-refs")
        .filter_map(|manager| manager["matchStrings"].as_array())
        .flatten()
        .filter_map(Json::as_str)
        .filter_map(|text| text.strip_prefix("ARG ")?.strip_suffix(COMMIT_CAPTURE))
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect()
}

/// Whether `value` is exactly a commit: 40 lowercase hex digits, the form that
/// [`COMMIT_CAPTURE`] captures. The capture has no end anchor, so this check is the stricter one.
fn is_commit(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// The gaps of the pins of a game Dockerfile: a `FROM` image with no tag or no `sha256`
/// digest, a release argument with no Renovate comment on the line before it, a Renovate
/// comment with no release argument on the line after it, and no release argument at all. A
/// `FROM` that names an earlier stage needs no digest. A release argument in `managed` needs no
/// comment when its value is a commit.
fn pin_gaps(dockerfile: &str, managed: &BTreeSet<String>) -> Vec<String> {
    let lines: Vec<&str> = dockerfile.lines().map(str::trim_end).collect();
    let mut gaps = Vec::new();
    let mut stages = BTreeSet::new();
    let mut releases = 0;
    for (index, line) in lines.iter().enumerate() {
        if let Some(rest) = line.strip_prefix("FROM ") {
            let mut words = rest
                .split_whitespace()
                .filter(|word| !word.starts_with("--"));
            let image = words.next().unwrap_or_default();
            if let (Some(as_word), Some(stage)) = (words.next(), words.next())
                && as_word.eq_ignore_ascii_case("as")
            {
                stages.insert(stage.to_owned());
            }
            let pinned = image.split_once("@sha256:").is_some_and(|(name, digest)| {
                name.contains(':')
                    && digest.len() == 64
                    && digest.bytes().all(|byte| byte.is_ascii_hexdigit())
            });
            if !pinned && !stages.contains(image) {
                gaps.push(format!("FROM {image} has no tag and digest"));
            }
        }
        let before = index.checked_sub(1).map(|before| lines[before]);
        let after = lines.get(index + 1).copied();
        if is_release_argument(line) {
            releases += 1;
            let managed_commit = line
                .strip_prefix("ARG ")
                .and_then(|rest| rest.split_once('='))
                .is_some_and(|(name, value)| managed.contains(name) && is_commit(value));
            if !managed_commit && !before.is_some_and(is_renovate_comment) {
                gaps.push(format!("{line} has no Renovate comment before it"));
            }
        }
        if line.starts_with("# renovate:")
            && !(is_renovate_comment(line) && after.is_some_and(is_release_argument))
        {
            gaps.push(format!("{line} names no release argument"));
        }
    }
    if releases == 0 {
        gaps.push("no release argument".to_owned());
    }
    gaps
}

#[test]
fn game_images_pin_their_releases() {
    let none: Vec<String> = Vec::new();
    let renovate = repo_file("renovate.json");
    for family in game_families() {
        let path = format!("{GAMES_DIR}/{family}/Dockerfile");
        let managed = managed_arguments(&renovate, &path);
        assert_eq!(pin_gaps(&repo_file(&path), &managed), none, "{family}");
    }

    let unmanaged = BTreeSet::new();
    let managed = BTreeSet::from(["TINYMUX_VERSION".to_owned()]);
    let digest = "a".repeat(64);
    let from = format!("FROM debian:trixie-slim@sha256:{digest} AS build\nFROM build\n");
    let comment = "# renovate: datasource=github-tags depName=brazilofmux/tinymux";
    let good = format!("{from}{comment}\nARG TINYMUX_VERSION=Build-2.14.0.11\n");
    assert_eq!(pin_gaps(&good, &unmanaged), none);
    let commit = "0123456789abcdef0123456789abcdef01234567";
    let pinned = format!("{from}ARG TINYMUX_VERSION={commit}\n");
    assert_eq!(pin_gaps(&pinned, &managed), none, "a managed commit");
    assert_ne!(
        pin_gaps(&pinned, &unmanaged),
        none,
        "a commit with no manager"
    );
    for (case, value) in [
        ("39 digits", &commit[1..]),
        ("41 digits", &format!("{commit}0")),
        ("an uppercase digit", &format!("A{}", &commit[1..])),
    ] {
        let text = format!("{from}ARG TINYMUX_VERSION={value}\n");
        assert_ne!(pin_gaps(&text, &managed), none, "{case} is no commit");
    }

    for (case, text) in [
        (
            "no digest",
            format!("FROM debian:trixie-slim\n{comment}\nARG TINYMUX_VERSION=1\n"),
        ),
        (
            "no tag",
            format!("FROM debian@sha256:{digest}\n{comment}\nARG TINYMUX_VERSION=1\n"),
        ),
        ("no comment", format!("{from}ARG TINYMUX_VERSION=1\n")),
        (
            "no depName",
            format!("{from}# renovate: datasource=github-tags\nARG TINYMUX_VERSION=1\n"),
        ),
        (
            "a blank line",
            format!("{from}{comment}\n\nARG TINYMUX_VERSION=1\n"),
        ),
        (
            "a name with no _VERSION",
            format!("{from}{comment}\nARG TINYMUX_RELEASE=1\n"),
        ),
    ] {
        assert_ne!(pin_gaps(&text, &unmanaged), none, "{case} breaks the rule");
    }
}

/// A `renovate.json` with one custom manager of the `TinyMUX` image, with `fields` in place of
/// the fields that the cases of [`managed_arguments_need_each_condition`] change.
fn tinymux_manager(fields: &str) -> String {
    format!(r#"{{"customManagers": [{{"customType": "regex", {fields}}}]}}"#)
}

#[test]
fn managed_arguments_need_each_condition() {
    let path = format!("{GAMES_DIR}/tinymux/Dockerfile");
    let pattern = format!(r#""managerFilePatterns": ["/^{path}$/"]"#);
    let capture = r#""ARG TINYMUX_VERSION=(?<currentDigest>[0-9a-f]{40})""#;
    let good =
        format!(r#"{pattern}, "matchStrings": [{capture}], "datasourceTemplate": "git-refs""#);
    assert_eq!(
        managed_arguments(&tinymux_manager(&good), &path),
        BTreeSet::from(["TINYMUX_VERSION".to_owned()])
    );
    for (case, fields) in [
        (
            "another path",
            good.replace(&path, "spikes/telnet-engine/servers/rhostmush/Dockerfile"),
        ),
        (
            "another datasource",
            good.replace("git-refs", "github-tags"),
        ),
        (
            "another argument",
            good.replace("TINYMUX_VERSION", "RHOSTMUSH_VERSION"),
        ),
        (
            "a capture of currentValue",
            good.replace("(?<currentDigest>[0-9a-f]{40})", "(?<currentValue>\\\\S+)"),
        ),
    ] {
        assert!(
            !managed_arguments(&tinymux_manager(&fields), &path).contains("TINYMUX_VERSION"),
            "{case}"
        );
    }
}

#[test]
fn tinymux_image_follows_master() {
    let renovate: Json =
        serde_json::from_str(&repo_file("renovate.json")).expect("renovate.json is JSON");
    let path = format!("{GAMES_DIR}/tinymux/Dockerfile");
    let managers: Vec<&Json> = managers_of(&renovate, &path).collect();
    assert_eq!(managers.len(), 1, "one manager reads {path}");
    let manager = managers[0];
    assert_eq!(manager["datasourceTemplate"], "git-refs");
    assert_eq!(
        manager["packageNameTemplate"],
        "https://github.com/brazilofmux/tinymux"
    );
    assert_eq!(manager["currentValueTemplate"], "master");
}

/// The gaps of `renovate.json` for the game images of `families`: no own `ignorePaths`, so the
/// list of the preset applies, a pattern that matches a game Dockerfile, and no `description`
/// that names the choice. Renovate drops a file when its path holds the pattern or the glob of
/// the pattern matches it, so the rule checks both.
fn renovate_gaps(renovate: &str, families: &[String]) -> Vec<String> {
    let renovate: Json = serde_json::from_str(renovate).expect("the text is JSON");
    let mut gaps = Vec::new();
    let Some(patterns) = renovate["ignorePaths"].as_array() else {
        return vec!["no ignorePaths".to_owned()];
    };
    for pattern in patterns.iter().filter_map(Json::as_str) {
        let glob = wildmatch::WildMatch::new(pattern);
        for family in families {
            let path = format!("{GAMES_DIR}/{family}/Dockerfile");
            if path.contains(pattern) || glob.matches(&path) {
                gaps.push(format!("{pattern} matches {path}"));
            }
        }
    }
    let description: Vec<&str> = match &renovate["description"] {
        Json::String(text) => vec![text.as_str()],
        Json::Array(lines) => lines.iter().filter_map(Json::as_str).collect(),
        _ => Vec::new(),
    };
    if !description
        .iter()
        .any(|text| text.contains("ignorePaths") && text.contains(GAMES_DIR))
    {
        gaps.push("no description names ignorePaths and the game images".to_owned());
    }
    gaps
}

#[test]
fn renovate_reads_game_images() {
    let none: Vec<String> = Vec::new();
    let families = game_families();
    assert_eq!(renovate_gaps(&repo_file("renovate.json"), &families), none);

    let description = format!(r#""description": "ignorePaths lets Renovate read {GAMES_DIR}""#);
    let good = format!(r#"{{{description}, "ignorePaths": ["**/vendor/**"]}}"#);
    assert_eq!(renovate_gaps(&good, &families), none);
    for (case, text) in [
        (
            "the pattern for test directories",
            format!(r#"{{{description}, "ignorePaths": ["**/tests/**"]}}"#),
        ),
        (
            "a part of the path",
            format!(r#"{{{description}, "ignorePaths": ["tests/"]}}"#),
        ),
        ("no ignorePaths", format!("{{{description}}}")),
        (
            "no description",
            r#"{"ignorePaths": ["**/vendor/**"]}"#.to_owned(),
        ),
    ] {
        assert_ne!(
            renovate_gaps(&text, &families),
            none,
            "{case} breaks the rule"
        );
    }
}

/// The one command of the task `test:games`: the ignored tests of the live test file of
/// `mu-server`, with the profile `games`.
const GAMES_COMMAND: &str =
    "cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games";

/// True if the task `test:games` has one command, and its words are those of
/// [`GAMES_COMMAND`]. An added word, such as `--retries` or `|| true`, can let a failed game
/// pass, so the rule allows none.
fn runs_the_live_tests(mise: &str) -> bool {
    let commands = commands_of(mise, "test:games");
    let [command] = commands.as_slice() else {
        return false;
    };
    command
        .split_whitespace()
        .eq(GAMES_COMMAND.split_whitespace())
}

/// Seconds in a nextest duration such as `300s` or `5m`.
fn duration_secs(text: &str) -> Option<u64> {
    let (number, unit) = text.split_at(text.find(|c: char| !c.is_ascii_digit())?);
    let number: u64 = number.parse().ok()?;
    match unit {
        "s" => Some(number),
        "m" => Some(number * 60),
        _ => None,
    }
}

/// The time after which nextest ends a test of `profile`: the period of `slow-timeout` times
/// its `terminate-after`. A profile with no `terminate-after` never ends a test, so it gives
/// none. A period in a unit other than seconds or minutes also gives none.
fn test_bound_secs(nextest: &str, profile: &str) -> Option<u64> {
    let nextest = toml(nextest);
    let slow = nextest.get("profile")?.get(profile)?.get("slow-timeout")?;
    let period = duration_secs(slow.get("period")?.as_str()?)?;
    let times = u64::try_from(slow.get("terminate-after")?.as_integer()?).ok()?;
    Some(period * times)
}

#[test]
fn games_task_runs_the_live_tests() {
    assert!(runs_the_live_tests(&repo_file("mise.toml")));

    let task = |run: &str| format!("[tasks.\"test:games\"]\nrun = \"{run}\"\n");
    assert!(runs_the_live_tests(&task(GAMES_COMMAND)));
    for (case, run) in [
        (
            "no live test file",
            "cargo nextest run -p mu-server --locked --run-ignored only --profile games",
        ),
        (
            "every test",
            "cargo nextest run -p mu-server --test live_games --locked --run-ignored all --profile games",
        ),
        (
            "no profile",
            "cargo nextest run -p mu-server --test live_games --locked --run-ignored only",
        ),
        (
            "retries",
            "cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games --retries 3",
        ),
        (
            "an exit status that is always 0",
            "cargo nextest run -p mu-server --test live_games --locked --run-ignored only --profile games || true",
        ),
    ] {
        assert!(!runs_the_live_tests(&task(run)), "{case}");
    }
}

#[test]
fn games_profile_has_the_longer_bound() {
    let nextest = repo_file(".config/nextest.toml");
    assert_eq!(test_bound_secs(&nextest, "games"), Some(30 * 60));
    assert_eq!(test_bound_secs(&nextest, "default"), Some(60));

    let profile = |slow: &str| format!("[profile.games]\nslow-timeout = {slow}\n");
    for (case, slow, bound) in [
        ("a period alone", r#""30m""#, None),
        ("no terminate-after", r#"{ period = "5m" }"#, None),
        (
            "25 minutes",
            r#"{ period = "5m", terminate-after = 5 }"#,
            Some(25 * 60),
        ),
    ] {
        assert_eq!(test_bound_secs(&profile(slow), "games"), bound, "{case}");
    }
}

/// The paths of the pull request filter of the games workflow: the files whose change most
/// likely breaks a live game. The weekly run catches a change to another file.
const GAMES_PATHS: [&str; 21] = [
    "crates/mu-server/tests/games/**",
    "crates/mu-server/tests/live_games.rs",
    "crates/mu-server/src/host.rs",
    "crates/mu-core/src/telnet/**",
    "crates/mu-core/src/telnet.rs",
    "crates/mu-core/src/framer.rs",
    "crates/mu-core/src/world/types/**",
    "crates/mu-core/src/world/builtin.rs",
    "crates/mu-core/src/world/resolve.rs",
    "crates/mu-core/src/session.rs",
    "crates/mu-core/src/connection.rs",
    "crates/mu-core/src/transport.rs",
    "crates/mu-core/src/portal.rs",
    "crates/mu-core/src/player_names.rs",
    "crates/mu-core/src/rules.rs",
    "crates/mu-core/src/world/names.rs",
    "crates/mu-config/src/player_name.rs",
    "Cargo.lock",
    "mise.toml",
    ".config/nextest.toml",
    ".github/workflows/games.yml",
];

/// The gaps of the triggers of the games workflow: a path of [`GAMES_PATHS`] that the pull
/// request filter lacks, a `paths-ignore` filter, no weekly schedule and no start by hand.
fn trigger_gaps(workflow: &str) -> Vec<String> {
    let workflow = yaml(workflow);
    let on = &workflow["on"];
    let pull_request = &on["pull_request"];
    let paths: Vec<&str> = pull_request["paths"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .collect();
    let mut gaps: Vec<String> = GAMES_PATHS
        .iter()
        .filter(|path| !paths.contains(path))
        .map(|path| format!("no pull request path {path}"))
        .collect();
    if !pull_request["paths-ignore"].is_null() {
        gaps.push("paths-ignore".to_owned());
    }
    let weekly = on["schedule"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| entry["cron"].as_str())
        .any(|cron| cron.split_whitespace().nth(4).is_some_and(|day| day != "*"));
    if !weekly {
        gaps.push("no weekly schedule".to_owned());
    }
    if on.get("workflow_dispatch").is_none() {
        gaps.push("no start by hand".to_owned());
    }
    gaps
}

/// The gaps of the jobs of the games workflow: no job, a job that does not run on a fixed Linux
/// runner, a job whose `run` steps are not exactly `mise run test:games`, and a job or a step
/// with an `if` or a `continue-on-error`, which can let the workflow pass with no game run.
fn linux_gaps(workflow: &str) -> Vec<String> {
    let workflow = yaml(workflow);
    let mut gaps = Vec::new();
    let jobs = jobs(&workflow);
    if jobs.is_empty() {
        gaps.push("no job".to_owned());
    }
    for (id, job) in jobs {
        let steps = job["steps"].as_array().into_iter().flatten();
        for (place, value) in std::iter::once(job).chain(steps.clone()).enumerate() {
            for key in ["if", "continue-on-error"] {
                if !value[key].is_null() {
                    gaps.push(format!("{id} has {key} at {place}"));
                }
            }
        }
        let runner = job["runs-on"].as_str().unwrap_or_default();
        if !runner.starts_with("ubuntu-") {
            gaps.push(format!("{id} runs on {runner:?}"));
        }
        let runs: Vec<&str> = job["steps"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|step| step["run"].as_str())
            .collect();
        if runs != ["mise run test:games"] {
            gaps.push(format!("{id} runs {runs:?}"));
        }
    }
    gaps
}

/// The required checks of the ruleset that are the reported name of a job of `workflow`.
fn required_jobs(ruleset: &str, workflow: &str) -> Vec<String> {
    let ruleset: Json = serde_json::from_str(ruleset).expect("the ruleset is JSON");
    let contexts = required_contexts(&ruleset);
    let workflow = yaml(workflow);
    jobs(&workflow)
        .into_iter()
        .filter_map(|(id, _)| reported_name(&workflow, id))
        .filter(|name| contexts.contains(&name.as_str()))
        .collect()
}

const GAMES_WORKFLOW: &str = ".github/workflows/games.yml";

#[test]
fn games_workflow_triggers() {
    let none: Vec<String> = Vec::new();
    let workflow = repo_file(GAMES_WORKFLOW);
    assert_eq!(trigger_gaps(&workflow), none);
    // Each path names a file or a directory of the repository, so the filter can match.
    for path in GAMES_PATHS {
        let file = path.trim_end_matches("/**");
        assert!(repo_root().join(file).exists(), "{path} names no file");
    }

    let paths = |skip: &str| -> String {
        GAMES_PATHS
            .iter()
            .filter(|path| **path != skip)
            .map(|path| format!("      - {path}"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n"
    };
    let on = |filter: &str, paths: &str, schedule: &str, dispatch: &str| {
        format!("on:\n  pull_request:\n    {filter}:\n{paths}{schedule}{dispatch}jobs: {{}}\n")
    };
    let schedule = "  schedule:\n    - cron: \"0 6 * * 1\"\n";
    let dispatch = "  workflow_dispatch:\n";
    assert_eq!(
        trigger_gaps(&on("paths", &paths(""), schedule, dispatch)),
        none
    );
    for (case, text) in [
        (
            "no host.rs",
            on(
                "paths",
                &paths("crates/mu-server/src/host.rs"),
                schedule,
                dispatch,
            ),
        ),
        (
            "paths-ignore",
            on("paths-ignore", &paths(""), schedule, dispatch),
        ),
        ("no schedule", on("paths", &paths(""), "", dispatch)),
        ("no start by hand", on("paths", &paths(""), schedule, "")),
    ] {
        assert_ne!(trigger_gaps(&text), none, "{case} breaks the rule");
    }
}

#[test]
fn games_workflow_runs_on_linux() {
    let none: Vec<String> = Vec::new();
    assert_eq!(linux_gaps(&repo_file(GAMES_WORKFLOW)), none);

    let job = |runner: &str, steps: &str| {
        format!("jobs:\n  games:\n    runs-on: {runner}\n    steps:\n{steps}")
    };
    let task = "      - run: mise run test:games\n";
    assert_eq!(linux_gaps(&job("ubuntu-latest", task)), none);
    for (case, text) in [
        ("macOS", job("macos-latest", task)),
        ("a matrix", job("${{ matrix.os }}", task)),
        (
            "a second run step",
            job(
                "ubuntu-latest",
                &format!("{task}      - run: mise run test\n"),
            ),
        ),
        (
            "no run step",
            job("ubuntu-latest", "      - uses: actions/checkout@abc\n"),
        ),
        (
            "a step that can fail",
            job(
                "ubuntu-latest",
                &format!("{task}        continue-on-error: true\n"),
            ),
        ),
        (
            "a job with a condition",
            job(
                "ubuntu-latest\n    if: github.event_name == 'schedule'",
                task,
            ),
        ),
        ("no job", "jobs: {}\n".to_owned()),
    ] {
        assert_ne!(linux_gaps(&text), none, "{case} breaks the rule");
    }
}

#[test]
fn games_workflow_is_not_required() {
    let none: Vec<String> = Vec::new();
    let ruleset = repo_file(".github/rulesets/main.json");
    assert_eq!(required_jobs(&ruleset, &repo_file(GAMES_WORKFLOW)), none);

    for (case, workflow) in [
        (
            "a job with the id ci-ok",
            "jobs:\n  ci-ok:\n    runs-on: ubuntu-latest\n",
        ),
        (
            "a job named ci-ok",
            "jobs:\n  games:\n    name: ci-ok\n    runs-on: ubuntu-latest\n",
        ),
    ] {
        assert_eq!(required_jobs(&ruleset, workflow), ["ci-ok"], "{case}");
    }
}

const RELEASE_SETTINGS: &str = "dist-workspace.toml";
const BUILD_WORKFLOW: &str = ".github/workflows/release-build.yml";
const RELEASE_WORKFLOW: &str = ".github/workflows/release.yml";
const START_WORKFLOW: &str = ".github/workflows/release-start.yml";
const VERIFY_WORKFLOW: &str = ".github/workflows/release-verify.yml";
const TAP_WORKFLOW: &str = ".github/workflows/release-tap.yml";

/// Each workflow of a release. dist writes the first one.
const RELEASE_WORKFLOWS: [&str; 5] = [
    RELEASE_WORKFLOW,
    START_WORKFLOW,
    BUILD_WORKFLOW,
    VERIFY_WORKFLOW,
    TAP_WORKFLOW,
];

fn release_settings() -> toml::Table {
    let settings = toml(&repo_file(RELEASE_SETTINGS));
    settings["dist"].as_table().expect("a table").clone()
}

#[test]
fn settings_name_the_archives() {
    let settings = release_settings();
    assert_eq!(
        strings(&settings["targets"]),
        [
            "aarch64-apple-darwin",
            "x86_64-unknown-linux-musl",
            "aarch64-unknown-linux-musl",
        ]
    );
    assert_eq!(settings["unix-archive"].as_str(), Some(".tar.gz"));
    assert_eq!(settings["checksum"].as_str(), Some("sha256"));
    assert_eq!(strings(&settings["installers"]), ["pkg"]);
    let package = toml(&repo_file("crates/mu-cli/dist.toml"));
    assert_eq!(package["package"]["name"].as_str(), Some("mu-portal"));
    assert_eq!(
        strings(&package["dist"]["include"]),
        ["../../target/licenses/THIRD-PARTY-LICENSES.txt"]
    );
}

#[test]
fn lint_release_compares_the_workflow_with_the_settings() {
    let commands = commands_of(&repo_file("mise.toml"), "lint:release");
    assert_eq!(commands, ["dist generate --check"]);
    // This setting turns the comparison off.
    assert!(!release_settings().contains_key("allow-dirty"));
}

#[test]
fn a_hook_step_checks_the_release_workflow() {
    let hk_pkl = repo_file("hk.pkl");
    let (steps, _) = hk_pkl.split_once("\nhooks {").expect("the hooks");
    let step = hook_block(steps, "release");
    assert!(step.contains("check = \"mise run lint:release\""), "{step}");
    for path in [
        RELEASE_SETTINGS,
        "crates/mu-cli/dist.toml",
        RELEASE_WORKFLOW,
    ] {
        assert!(step.contains(&format!("\"{path}\"")), "{path}: {step}");
    }
}

#[test]
fn one_release_of_dist() {
    let mise = toml(&repo_file("mise.toml"));
    assert_eq!(
        release_settings()["cargo-dist-version"],
        mise["tools"]["cargo-dist"]
    );
}

#[test]
fn the_button_starts_a_dry_run_by_default() {
    let workflow = yaml(&repo_file(RELEASE_WORKFLOW));
    let on = workflow["on"].as_object().expect("the triggers");
    assert_eq!(on.keys().collect::<Vec<_>>(), ["workflow_dispatch"]);
    let tag = &on["workflow_dispatch"]["inputs"]["tag"];
    assert_eq!(tag["default"], "dry-run");
}

/// The macOS machine of the project.
const MACOS_MACHINE: &str = "seattle-macos";
/// The macOS machine of GitHub, which has Homebrew. Only the install of the cask uses it.
const MACOS_WITH_HOMEBREW: &str = "macos-15";

#[test]
fn the_runners_of_a_release() {
    let settings = release_settings();
    let custom = settings["github-custom-runners"]
        .as_table()
        .expect("a table");
    let mut runners = Vec::new();
    for target in strings(&settings["targets"]).into_iter().chain(["global"]) {
        let runner = &custom[target];
        let runner = runner.get("runner").unwrap_or(runner);
        let runner = runner.as_str().expect("a runner");
        runners.push((RELEASE_SETTINGS, target.to_owned(), runner));
    }

    let workflows = RELEASE_WORKFLOWS.map(|path| (path, yaml(&repo_file(path))));
    for (path, workflow) in &workflows {
        let path = *path;
        for (id, job) in jobs(workflow) {
            match job["runs-on"].as_str() {
                Some("${{ matrix.runner }}") => {
                    for entry in matrix_of(workflow, id) {
                        let field = |name: &str| entry[name].as_str().expect("a text");
                        runners.push((path, field("target").to_owned(), field("runner")));
                    }
                }
                Some(runner) => runners.push((path, id.to_owned(), runner)),
                None => assert!(job["uses"].is_string(), "{path}: {id} has no runner"),
            }
        }
    }

    for (path, name, runner) in runners {
        if ["aarch64-apple-darwin", "sign"].contains(&name.as_str()) {
            let machine = if path == TAP_WORKFLOW {
                MACOS_WITH_HOMEBREW
            } else {
                MACOS_MACHINE
            };
            assert_eq!(runner, machine, "{path}: {name}");
        } else {
            let hosted = runner.starts_with("ubuntu-") && !runner.contains("${{");
            assert!(hosted, "{path}: {name}: {runner}");
        }
    }
}

/// The entries of the matrix of the job `id`.
fn matrix_of<'a>(workflow: &'a Json, id: &str) -> &'a [Json] {
    let entries = workflow["jobs"][id]["strategy"]["matrix"]["include"].as_array();
    entries.expect("the entries of the matrix")
}

#[test]
fn one_build_for_each_target() {
    let settings = release_settings();
    let mut expected: Vec<(&str, &str)> = strings(&settings["targets"])
        .into_iter()
        .map(|target| {
            let runner = &settings["github-custom-runners"][target];
            let runner = runner.get("runner").unwrap_or(runner);
            (target, runner.as_str().expect("a runner"))
        })
        .collect();
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    let mut builds: Vec<(&str, &str)> = matrix_of(&workflow, "build")
        .iter()
        .map(|entry| {
            let field = |name: &str| entry[name].as_str().expect("a text");
            (field("target"), field("runner"))
        })
        .collect();
    expected.sort_unstable();
    builds.sort_unstable();
    assert_eq!(builds, expected);
}

/// The global list of accepted licenses, and the ones of each crate with an exception.
type Licenses = (BTreeSet<String>, BTreeSet<(String, Vec<String>)>);

fn owned(value: &toml::Value) -> Vec<String> {
    strings(value).into_iter().map(str::to_owned).collect()
}

#[test]
fn one_policy_for_the_licenses() {
    let deny = toml(&repo_file("deny.toml"));
    let exceptions = deny["licenses"]["exceptions"].as_array().expect("a list");
    let policy: Licenses = (
        owned(&deny["licenses"]["allow"]).into_iter().collect(),
        exceptions
            .iter()
            .map(|entry| {
                let name = entry["crate"].as_str().expect("a crate");
                (name.to_owned(), owned(&entry["allow"]))
            })
            .collect(),
    );
    let about = toml(&repo_file("packaging/licenses/about.toml"));
    let texts: Licenses = (
        owned(&about["accepted"]).into_iter().collect(),
        about
            .iter()
            .filter(|(_, value)| value.is_table())
            .map(|(name, value)| (name.clone(), owned(&value["accepted"])))
            .collect(),
    );
    assert_eq!(texts, policy);
}

#[test]
fn the_permissions_of_a_release() {
    // The gate lists the runs of a commit of `main`, which takes `actions`.
    let gate = serde_json::json!({ "actions": "read", "contents": "read", "checks": "read" });
    let verify = yaml(&repo_file(VERIFY_WORKFLOW));
    assert_eq!(verify["permissions"], gate);
    let start = yaml(&repo_file(START_WORKFLOW));
    assert_eq!(
        start["permissions"],
        serde_json::json!({ "actions": "write", "checks": "read", "contents": "read" })
    );
    let build = yaml(&repo_file(BUILD_WORKFLOW));
    assert_eq!(
        build["permissions"],
        serde_json::json!({ "contents": "read" })
    );
    let tap = yaml(&repo_file(TAP_WORKFLOW));
    assert_eq!(tap["permissions"], build["permissions"]);
    // Of these workflows, only this job makes proofs, and it starts no program of a build.
    let prove = serde_json::json!({
        "contents": "read", "id-token": "write", "attestations": "write",
    });
    for workflow in [&verify, &start, &build, &tap] {
        for (id, job) in jobs(workflow) {
            if id == "prove" {
                assert_eq!(job["permissions"], prove);
            } else {
                assert!(job["permissions"].is_null(), "{id} has its own permissions");
            }
        }
    }
    let settings = release_settings();
    let given = serde_json::to_value(&settings["github-custom-job-permissions"]).expect("JSON");
    assert_eq!(
        given,
        serde_json::json!({
            "release-build": prove,
            "release-verify": gate,
            "release-tap": tap["permissions"],
        })
    );
}

/// Each `uses` in a workflow or in a list of steps.
fn uses_in(value: &Json) -> Vec<&str> {
    match value {
        Json::Object(fields) => {
            let own = fields.get("uses").and_then(Json::as_str);
            own.into_iter()
                .chain(fields.values().flat_map(uses_in))
                .collect()
        }
        Json::Array(items) => items.iter().flat_map(uses_in).collect(),
        _ => Vec::new(),
    }
}

#[test]
fn each_action_of_a_release_has_a_commit() {
    for path in RELEASE_WORKFLOWS {
        let text = yaml(&repo_file(path));
        let uses = uses_in(&text);
        assert!(!uses.is_empty(), "{path} uses an action");
        for used in uses {
            // dist writes `$/` for the root of the repository.
            let holds = match used.strip_prefix("$/") {
                Some(file) => repo_root().join(file).exists(),
                None => used.split_once('@').is_some_and(|(_, at)| is_commit(at)),
            };
            assert!(holds, "{path}: {used}");
        }
    }
}

/// The match strings of the two managers of the release settings. Each action has a line of the
/// form `"<action>" = "<commit>" # v<release>`.
const DIST_MATCH: &str = r#"cargo-dist-version = "(?<currentValue>[0-9.]+)""#;
const ACTION_MATCH: &str =
    r#""(?<depName>[^"/]+/[^"/]+)" = "(?<currentDigest>[0-9a-f]{40})" # (?<currentValue>v[0-9.]+)"#;

#[test]
fn renovate_reads_the_release_settings() {
    let renovate: Json = serde_json::from_str(&repo_file("renovate.json")).expect("JSON");
    let managers: Vec<(&str, &str)> = managers_of(&renovate, r"dist-workspace\.toml")
        .map(|manager| {
            (
                manager["datasourceTemplate"].as_str().expect("a source"),
                manager["matchStrings"][0].as_str().expect("a match string"),
            )
        })
        .collect();
    assert_eq!(
        managers,
        [
            ("github-releases", DIST_MATCH),
            ("github-tags", ACTION_MATCH)
        ]
    );
    // An action with no release after it is one that Renovate does not see.
    let settings = repo_file(RELEASE_SETTINGS);
    let (_, actions) = settings
        .split_once("[dist.github-action-commits]\n")
        .expect("the actions");
    for line in actions.lines() {
        let release = line.split_once("\" # v").map(|(_, release)| release);
        assert!(
            release.is_some_and(|release| release.starts_with(|c: char| c.is_ascii_digit())),
            "{line}"
        );
    }

    let ignored = renovate["ignorePaths"].as_array().expect("a list");
    assert!(ignored.iter().any(|path| path == RELEASE_WORKFLOW));
}

#[test]
fn the_gate_asks_for_the_required_check() {
    let ruleset: Json = serde_json::from_str(&repo_file(".github/rulesets/main.json"))
        .expect("the ruleset is JSON");
    let contexts = required_contexts(&ruleset);
    let script = task_script("release:gate");
    let (_, rest) = script.split_once("check_name=").expect("a check");
    let (check, _) = rest.split_once('&').expect("the end of the name");
    assert_eq!(contexts, [check]);
}

#[test]
fn each_target_has_one_run() {
    let workflow = yaml(&repo_file(VERIFY_WORKFLOW));
    let mut runs: Vec<&str> = matrix_of(&workflow, "run")
        .iter()
        .filter_map(|entry| entry["target"].as_str())
        .collect();
    runs.sort_unstable();
    let settings = release_settings();
    let mut targets = strings(&settings["targets"]);
    targets.sort_unstable();
    assert_eq!(runs, targets);
}

#[test]
fn the_gate_runs_two_times() {
    let start = task_of(&repo_file("mise.toml"), "release:start").expect("the task");
    assert_eq!(strings(&start["depends"]), ["release:gate"]);
    let workflow = yaml(&repo_file(VERIFY_WORKFLOW));
    // The gate lets a dry run through, so a wrong value here turns it off for the button.
    assert_eq!(
        env_of(&workflow, "gate", "release:gate"),
        serde_json::json!({
            "GH_TOKEN": "${{ github.token }}",
            "RELEASE_TAG": "${{ github.event.inputs.tag }}",
            "RELEASE_COMMIT": "${{ github.sha }}",
        })
    );
    // The tag can move while the binaries run.
    assert_eq!(workflow["jobs"]["gate"]["needs"], "run");
}

/// The variables of the step of the job `id` that runs `task`.
fn env_of(workflow: &Json, id: &str, task: &str) -> Json {
    let steps = workflow["jobs"][id]["steps"].as_array();
    let run = format!("mise run {task}");
    let step = steps
        .expect("the steps")
        .iter()
        .find(|step| step["run"] == run.as_str());
    step.expect("a step with the task")["env"].clone()
}

#[test]
fn a_run_gets_the_facts_of_the_release() {
    let workflow = yaml(&repo_file(VERIFY_WORKFLOW));
    assert_eq!(
        env_of(&workflow, "run", "release:verify"),
        serde_json::json!({
            "RELEASE_TAG": "${{ github.event.inputs.tag }}",
            "RELEASE_TARGET": "${{ matrix.target }}",
            "RELEASE_COMMIT": "${{ github.sha }}",
            "RELEASE_VERSION": "${{ fromJson(inputs.plan).announcement_tag }}",
        })
    );
}

/// dist publishes after a failed job of the kind `plan-jobs`, and after a skipped job of each kind.
#[test]
fn the_publishing_waits_for_the_checks() {
    let settings = release_settings();
    assert!(!settings.contains_key("plan-jobs"));
    let waits = strings(&settings["global-artifacts-jobs"]);
    assert_eq!(waits, ["./release-verify"]);
    publishing_waits_for("custom-release-verify");
    assert_eq!(conditions(VERIFY_WORKFLOW), NO_CONDITIONS);
}

/// Asserts that the job `id` of the generated workflow comes before the publishing, and that its
/// failure stops the publishing.
#[track_caller]
fn publishing_waits_for(id: &str) {
    let generated = yaml(&repo_file(RELEASE_WORKFLOW));
    let host = &generated["jobs"]["host"];
    let needs = host["needs"].as_array().expect("the jobs before it");
    assert!(needs.iter().any(|job| job == id), "{needs:?}");
    let condition = host["if"].as_str().expect("a condition");
    let result = format!("&& (needs.{id}.result == 'skipped' || needs.{id}.result == 'success')");
    assert!(condition.contains(&result), "{condition}");
}

const NO_CONDITIONS: [(String, String); 0] = [];

/// Each `if` and each `continue-on-error` of a job or a step, with what it stands on: the action
/// of a step, or the id of the job.
fn conditions(path: &str) -> Vec<(String, String)> {
    let workflow = yaml(&repo_file(path));
    let mut found = Vec::new();
    for (id, job) in jobs(&workflow) {
        let steps = job["steps"].as_array().expect("the steps");
        for value in std::iter::once(job).chain(steps) {
            let name = value["uses"].as_str().unwrap_or(id);
            let name = name.split('@').next().unwrap_or(name);
            for key in ["if", "continue-on-error"] {
                if !value[key].is_null() {
                    found.push((name.to_owned(), format!("{key}: {}", value[key])));
                }
            }
        }
    }
    found
}

/// The publishing counts a skipped job as a good one, and it takes the files that it finds.
#[test]
fn the_publishing_waits_for_the_builds() {
    let settings = release_settings();
    assert_eq!(settings["build-local-artifacts"].as_bool(), Some(false));
    assert_eq!(
        strings(&settings["local-artifacts-jobs"]),
        ["./release-build"]
    );
    publishing_waits_for("custom-release-build");
    let generated = yaml(&repo_file(RELEASE_WORKFLOW));
    let needs = &generated["jobs"]["custom-release-verify"]["needs"];
    let needs = needs.as_array().expect("the jobs before it");
    assert!(needs.iter().any(|job| job == "custom-release-build"));

    // Only the attestations of a dry run are left out.
    let attest = (
        "actions/attest".to_owned(),
        "if: \"github.event.inputs.tag != 'dry-run'\"".to_owned(),
    );
    assert_eq!(conditions(BUILD_WORKFLOW), vec![attest; 3]);

    // Each job needs the ones before it, and each upload fails with no file.
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    assert_eq!(workflow["jobs"]["sign"]["needs"], "build");
    let before = serde_json::json!(["build", "sign"]);
    assert_eq!(workflow["jobs"]["prove"]["needs"], before);
    for (id, _) in jobs(&workflow) {
        let upload = step_with(&workflow, id, "actions/upload-artifact");
        assert_eq!(upload["if-no-files-found"], "error", "{id}");
    }
}

/// The inputs of the one step of the job `id` that uses `action`.
fn step_with<'a>(workflow: &'a Json, id: &str, action: &str) -> &'a Json {
    let steps = workflow["jobs"][id]["steps"].as_array().expect("the steps");
    let mut found = steps.iter().filter(|step| {
        let used = step["uses"].as_str();
        used.is_some_and(|used| used.split('@').next() == Some(action))
    });
    let step = found.next().expect("a step with the action");
    assert!(found.next().is_none(), "{id} uses {action} one time");
    &step["with"]
}

/// The inputs of the step of `mise` in a job, without the release of `mise`, which Renovate moves.
fn mise_inputs(workflow: &Json, id: &str) -> Json {
    let mut inputs = step_with(workflow, id, "jdx/mise-action").clone();
    if let Some(inputs) = inputs.as_object_mut() {
        inputs.remove("version");
    }
    inputs
}

/// Each text in a value of a workflow.
fn texts_in(value: &Json) -> Vec<&str> {
    match value {
        Json::Object(fields) => fields.values().flat_map(texts_in).collect(),
        Json::Array(items) => items.iter().flat_map(texts_in).collect(),
        Json::String(text) => vec![text],
        _ => Vec::new(),
    }
}

/// Whether a text of a workflow reads a secret other than the token of the run.
fn reads_a_secret(text: &str) -> bool {
    text.replace("secrets.GITHUB_TOKEN", "")
        .to_lowercase()
        .contains("secrets")
}

/// A part of a release workflow, with the path of the workflow and the id of the job.
type InJob = (&'static str, String, Json);

/// Each step of a release that names a secret, and each environment. The token of the run does not
/// count. Panics if a secret stands in another place of a workflow.
fn secrets_of_a_release() -> (Vec<InJob>, Vec<InJob>) {
    let mut named = Vec::new();
    let mut environments = Vec::new();
    for path in RELEASE_WORKFLOWS {
        let workflow = yaml(&repo_file(path));
        for (id, job) in jobs(&workflow) {
            if !job["environment"].is_null() {
                environments.push((path, id.clone(), job["environment"].clone()));
            }
            for step in job["steps"].as_array().into_iter().flatten() {
                if texts_in(step).into_iter().any(reads_a_secret) {
                    named.push((path, id.clone(), step.clone()));
                }
            }
            let mut rest = job.clone();
            rest["steps"] = Json::Null;
            let mut outside = texts_in(&rest)
                .into_iter()
                .filter(|text| reads_a_secret(text));
            assert_eq!(outside.next(), None, "{path}: {id}");
        }
        let mut top = workflow;
        top["jobs"] = Json::Null;
        assert!(!texts_in(&top).into_iter().any(reads_a_secret), "{path}");
    }
    (named, environments)
}

/// The steps with a secret and the environments, without the ones of the push to the tap.
#[test]
fn one_job_names_the_secrets() {
    let (mut named, mut environments) = secrets_of_a_release();
    named.retain(|(path, _, _)| *path != TAP_WORKFLOW);
    environments.retain(|(path, _, _)| *path != TAP_WORKFLOW);
    let [(BUILD_WORKFLOW, id, step)] = &named[..] else {
        panic!("{named:?}");
    };
    assert_eq!(id, "sign");
    assert_eq!(step["run"], "mise run release:sign");
    let environment = serde_json::json!({
        "name": "${{ github.event.inputs.tag == 'dry-run' && 'dry-run' || 'release' }}",
        "deployment": false,
    });
    assert_eq!(
        environments,
        [(BUILD_WORKFLOW, "sign".to_owned(), environment)]
    );
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    let secret = |name: &str| format!("${{{{ secrets.{name} }}}}");
    assert_eq!(
        env_of(&workflow, "sign", "release:sign"),
        serde_json::json!({
            "RELEASE_TAG": "${{ github.event.inputs.tag }}",
            "MACOS_CERTIFICATES": secret("MACOS_CERTIFICATES"),
            "MACOS_CERTIFICATES_PASSWORD": secret("MACOS_CERTIFICATES_PASSWORD"),
            "MACOS_NOTARY_KEY": secret("MACOS_NOTARY_KEY"),
            "MACOS_NOTARY_KEY_ID": secret("MACOS_NOTARY_KEY_ID"),
            "MACOS_NOTARY_ISSUER_ID": secret("MACOS_NOTARY_ISSUER_ID"),
        })
    );
    assert_eq!(
        workflow["env"]["RELEASE_VERSION"],
        "${{ fromJson(inputs.plan).announcement_tag }}"
    );
}

/// Each job of the repository can write the cache, and mise puts its programs first on `PATH`.
#[test]
fn no_job_of_a_release_reads_the_cache() {
    // The jobs of dist install no tool with mise.
    let own = RELEASE_WORKFLOWS.into_iter();
    for path in own.filter(|path| *path != RELEASE_WORKFLOW) {
        let workflow = yaml(&repo_file(path));
        for (id, _) in jobs(&workflow) {
            let tools = step_with(&workflow, id, "jdx/mise-action");
            assert_eq!(tools["cache"], false, "{path}: {id}");
            let text = workflow["jobs"][id].to_string();
            assert!(!text.contains("actions/cache"), "{path}: {id}");
        }
    }
}

/// With no release, each run installs the newest `mise`, also beside a key of a release.
#[test]
fn each_job_of_a_release_pins_mise() {
    // The jobs of dist install no tool with mise.
    let own = RELEASE_WORKFLOWS.into_iter();
    for path in own.filter(|path| *path != RELEASE_WORKFLOW) {
        let workflow = yaml(&repo_file(path));
        for (id, _) in jobs(&workflow) {
            let release = &step_with(&workflow, id, "jdx/mise-action")["version"];
            let number = release.as_str().map(|text| text.trim_start_matches('v'));
            assert!(
                number.is_some_and(|number| number.starts_with(|c: char| c.is_ascii_digit())),
                "{path}: {id}"
            );
        }
    }
}

#[test]
fn the_signing_job_builds_nothing() {
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    assert_eq!(
        mise_inputs(&workflow, "sign"),
        serde_json::json!({ "cache": false, "install": false })
    );
    let steps = workflow["jobs"]["sign"]["steps"].as_array().expect("steps");
    let runs: Vec<&str> = steps
        .iter()
        .filter_map(|step| step["run"].as_str())
        .collect();
    assert_eq!(runs, ["mise run release:sign"]);

    starts_none_of("release:sign", &["cargo", "dist", "mise", "mu"]);
}

/// Asserts that the task `name` runs alone, and that no command of its script is in `programs`.
#[track_caller]
fn starts_none_of(name: &str, programs: &[&str]) {
    let task = task_of(&repo_file("mise.toml"), name).expect("the task");
    assert!(task.get("depends").is_none(), "{task}");
    for line in task_script(name).lines() {
        let words = line.split(|c: char| c.is_whitespace() || "();&|\"".contains(c));
        for word in words {
            assert!(!programs.contains(&word), "{line}");
        }
    }
}

#[test]
fn one_step_names_the_key_of_the_app() {
    let (mut named, mut environments) = secrets_of_a_release();
    named.retain(|(path, _, _)| *path == TAP_WORKFLOW);
    environments.retain(|(path, _, _)| *path == TAP_WORKFLOW);
    let [(_, id, step)] = &named[..] else {
        panic!("{named:?}");
    };
    assert_eq!(id, "push");
    let used = step["uses"].as_str().unwrap_or_default();
    assert!(
        used.starts_with("actions/create-github-app-token@"),
        "{used}"
    );
    let environment = serde_json::json!({ "name": "tap", "deployment": false });
    assert_eq!(
        environments,
        [(TAP_WORKFLOW, "push".to_owned(), environment)]
    );
}

#[test]
fn the_limits_of_the_token() {
    let workflow = yaml(&repo_file(TAP_WORKFLOW));
    assert_eq!(
        *step_with(&workflow, "push", "actions/create-github-app-token"),
        serde_json::json!({
            "client-id": "${{ vars.TAP_APP_CLIENT_ID }}",
            "private-key": "${{ secrets.TAP_APP_PRIVATE_KEY }}",
            "repositories": "homebrew-tap",
            "permission-contents": "write",
        })
    );
}

#[test]
fn the_push_job_starts_nothing_of_the_release() {
    let workflow = yaml(&repo_file(TAP_WORKFLOW));
    assert_eq!(
        mise_inputs(&workflow, "push"),
        serde_json::json!({ "cache": false, "install": false })
    );
    let steps = workflow["jobs"]["push"]["steps"].as_array().expect("steps");
    let does: Vec<&str> = steps
        .iter()
        .filter_map(|step| step["run"].as_str().or(step["uses"].as_str()))
        .map(|what| what.split('@').next().unwrap_or(what))
        .collect();
    assert_eq!(
        does,
        [
            "actions/checkout",
            "jdx/mise-action",
            "actions/download-artifact",
            "actions/create-github-app-token",
            "actions/checkout",
            "mise run release:tap",
        ]
    );
    starts_none_of("release:tap", &["brew", "mise", "mu", "uv"]);
    let script = task_script("release:tap");
    assert!(!script.contains("bin/"), "a program by its path: {script}");
}

#[test]
fn the_push_gets_the_whole_tap() {
    let workflow = yaml(&repo_file(TAP_WORKFLOW));
    let steps = workflow["jobs"]["push"]["steps"].as_array().expect("steps");
    let tap = steps
        .iter()
        .map(|step| &step["with"])
        .find(|with| !with["repository"].is_null())
        .expect("the checkout of the tap");
    // Without each commit, the task does not see the branch `test`.
    assert_eq!(
        *tap,
        serde_json::json!({
            "repository": "mu-portal/homebrew-tap",
            "ref": "main",
            "fetch-depth": 0,
            "token": "${{ steps.app.outputs.token }}",
            "path": "target/homebrew-tap",
        })
    );
    assert_eq!(
        env_of(&workflow, "push", "release:tap"),
        serde_json::json!({ "TAP_APP_SLUG": "${{ steps.app.outputs.app-slug }}" })
    );
}

#[test]
fn the_push_waits_for_the_install() {
    let workflow = yaml(&repo_file(TAP_WORKFLOW));
    assert_eq!(workflow["jobs"]["install"]["needs"], "cask");
    assert_eq!(workflow["jobs"]["push"]["needs"], "install");
    assert_eq!(conditions(TAP_WORKFLOW), NO_CONDITIONS);
    let installed: Vec<&str> = matrix_of(&workflow, "install")
        .iter()
        .filter_map(|entry| entry["target"].as_str())
        .collect();
    assert_eq!(
        installed,
        ["aarch64-apple-darwin", "x86_64-unknown-linux-musl"]
    );

    // The script reads the checksum files at these places.
    assert_eq!(
        *step_with(&workflow, "cask", "actions/download-artifact"),
        serde_json::json!({ "pattern": "artifacts-build-local-*", "path": "target/uploads" })
    );
    // The three jobs pass one cask on.
    let upload = step_with(&workflow, "cask", "actions/upload-artifact");
    assert_eq!(upload["if-no-files-found"], "error");
    assert_eq!(upload["overwrite"], true);
    let cask = serde_json::json!({ "name": upload["name"], "path": upload["path"] });
    for id in ["install", "push"] {
        let download = step_with(&workflow, id, "actions/download-artifact");
        assert_eq!(*download, cask, "{id}");
    }
    for (id, task) in [
        ("cask", "release:cask"),
        ("install", "release:cask-install"),
    ] {
        assert_eq!(env_of(&workflow, id, task), Json::Null);
        assert_eq!(
            mise_inputs(&workflow, id),
            serde_json::json!({ "cache": false, "install_args": "uv" }),
            "{id}"
        );
        assert_eq!(
            *step_with(&workflow, id, "actions/checkout"),
            serde_json::json!({ "persist-credentials": false }),
            "{id}"
        );
    }
    assert_eq!(
        workflow["env"]["RELEASE_VERSION"],
        "${{ fromJson(inputs.plan).announcement_tag }}"
    );
}

#[test]
fn the_tap_gets_each_version_of_a_release() {
    let settings = release_settings();
    assert_eq!(strings(&settings["publish-jobs"]), ["./release-tap"]);
    assert_eq!(settings["publish-prereleases"].as_bool(), Some(true));
    let generated = yaml(&repo_file(RELEASE_WORKFLOW));
    let needs = &generated["jobs"]["custom-release-tap"]["needs"];
    let needs = needs.as_array().expect("the jobs before it");
    assert!(needs.iter().any(|job| job == "host"), "{needs:?}");
}

#[test]
fn the_unsigned_files_are_not_published() {
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    for entry in matrix_of(&workflow, "build") {
        let target = entry["target"].as_str().expect("a target");
        let start = if target == "aarch64-apple-darwin" {
            "unsigned-"
        } else {
            "artifacts-build-local-"
        };
        assert_eq!(entry["upload"], format!("{start}{target}"));
    }
    let upload = |id| &step_with(&workflow, id, "actions/upload-artifact")["name"];
    assert_eq!(*upload("build"), "${{ matrix.upload }}");
    assert_eq!(
        *upload("sign"),
        "artifacts-build-local-aarch64-apple-darwin"
    );
    assert_eq!(*upload("prove"), "artifacts-proofs");
    let unsigned = &step_with(&workflow, "sign", "actions/download-artifact")["name"];
    assert_eq!(*unsigned, "unsigned-aarch64-apple-darwin");
    // The task checks each upload that the publishing reads, and needs to see which one holds a file.
    let proved = step_with(&workflow, "prove", "actions/download-artifact");
    let expected = serde_json::json!({ "pattern": "artifacts-*", "path": "target/uploads" });
    assert_eq!(*proved, expected);

    // The name `unsigned-*` helps only while each reader asks for this pattern.
    let generated = yaml(&repo_file(RELEASE_WORKFLOW));
    for (id, job) in jobs(&generated) {
        for step in job["steps"].as_array().into_iter().flatten() {
            let used = step["uses"].as_str().unwrap_or_default();
            if used.starts_with("actions/download-artifact@") && step["with"]["name"].is_null() {
                assert_eq!(step["with"]["pattern"], "artifacts-*", "{id}");
            }
        }
    }
}

#[test]
fn the_layout_of_the_package() {
    let layout = repo_file("packaging/macos/distribution.xml");
    assert_eq!(layout.matches("hostArchitectures=").count(), 1);
    assert!(
        layout.contains(" hostArchitectures=\"arm64\"/>"),
        "{layout}"
    );
    let references: Vec<&str> = layout
        .split("<pkg-ref id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    assert_eq!(references, [PACKAGE_IDENTIFIER; 2]);
    let settings = release_settings();
    let package = &settings["mac-pkg-config"];
    assert_eq!(package["identifier"].as_str(), Some(PACKAGE_IDENTIFIER));
}

#[test]
fn the_attestation_of_the_files() {
    let settings = release_settings();
    assert_eq!(settings["github-attestations"].as_bool(), Some(true));
    let phase = settings["github-attestations-phase"].as_str();
    assert_eq!(phase, Some("host"));
    assert!(!settings.contains_key("github-attestations-filters"));

    let generated = yaml(&repo_file(RELEASE_WORKFLOW));
    let attests = |step: &Json| {
        let used = step["uses"].as_str();
        used.is_some_and(|used| used.starts_with("actions/attest"))
    };
    for (id, job) in jobs(&generated) {
        let steps = job["steps"].as_array().map_or(&[][..], Vec::as_slice);
        let found = steps.iter().position(attests);
        assert_eq!(found.is_some(), id == "host", "{id}");
        if let Some(at) = found {
            assert_eq!(
                steps[at]["with"]["subject-path"].as_str().map(str::trim),
                Some("artifacts/*")
            );
            let publishes = |step: &Json| {
                let run = step["run"].as_str();
                run.is_some_and(|run| run.contains("gh release create"))
            };
            let publish = steps.iter().position(publishes).expect("the publishing");
            assert!(at < publish, "the attestation comes first");
        }
    }
}

#[test]
fn the_attestation_of_the_sboms() {
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    let steps = workflow["jobs"]["prove"]["steps"]
        .as_array()
        .expect("steps");
    let mut attested = Vec::new();
    for step in steps {
        let used = step["uses"].as_str().unwrap_or_default();
        if used.starts_with("actions/attest@") {
            let field = |name: &str| step["with"][name].as_str().expect("a path").trim();
            let subjects = field("subject-path").lines().map(str::to_owned);
            attested.push((field("sbom-path").to_owned(), subjects.collect::<Vec<_>>()));
        }
    }
    let settings = release_settings();
    let expected: Vec<(String, Vec<String>)> = strings(&settings["targets"])
        .into_iter()
        .map(|target| {
            let file = |end: &str| format!("target/distrib/mu-portal-{target}.{end}");
            let mut files = vec![file("tar.gz")];
            if target == "aarch64-apple-darwin" {
                files.push(file("pkg"));
            }
            (file("cdx.json"), files)
        })
        .collect();
    assert_eq!(attested, expected);
}

#[test]
fn the_other_jobs_get_the_facts_of_the_release() {
    let workflow = yaml(&repo_file(BUILD_WORKFLOW));
    let target = serde_json::json!({ "RELEASE_TARGET": "${{ matrix.target }}" });
    assert_eq!(env_of(&workflow, "build", "release:build"), target);
    let plan = serde_json::json!({
        "RELEASE_TAG": "${{ github.event.inputs.tag }}",
        "RELEASE_PLAN": "${{ inputs.plan }}",
    });
    assert_eq!(env_of(&workflow, "prove", "release:prove"), plan);
}

#[test]
fn start_workflow_is_not_required() {
    let none: Vec<String> = Vec::new();
    let ruleset = repo_file(".github/rulesets/main.json");
    assert_eq!(required_jobs(&ruleset, &repo_file(START_WORKFLOW)), none);
}

#[test]
fn a_version_tag_starts_a_release() {
    let workflow = yaml(&repo_file(START_WORKFLOW));
    assert_eq!(
        workflow["on"]["push"],
        serde_json::json!({ "tags": ["v*"] })
    );
}

#[test]
fn a_release_file_starts_a_dry_run() {
    let workflow = yaml(&repo_file(START_WORKFLOW));
    let paths: Vec<&str> = workflow["on"]["pull_request"]["paths"]
        .as_array()
        .expect("the paths")
        .iter()
        .filter_map(Json::as_str)
        .collect();
    let expected = [
        RELEASE_SETTINGS,
        "crates/mu-cli/dist.toml",
        "crates/mu-cli/build.rs",
        "crates/mu-cli/build/**",
        ".cargo/config.toml",
        ".github/workflows/release*.yml",
        "rust-toolchain.toml",
        "mise.toml",
        "packaging/**",
    ];
    assert_eq!(paths, expected);
    // Each path names a file or a directory of the repository, so the filter can match.
    for path in expected.iter().filter(|path| !path.contains("release*")) {
        let file = path.trim_end_matches("/**");
        assert!(repo_root().join(file).exists(), "{path} names no file");
    }
}

#[test]
fn a_pull_request_is_a_dry_run() {
    let workflow = yaml(&repo_file(START_WORKFLOW));
    let job = &workflow["jobs"]["start"];
    assert_eq!(
        env_of(&workflow, "start", "release:start"),
        serde_json::json!({
            "GH_TOKEN": "${{ github.token }}",
            "RELEASE_TAG": "${{ github.event_name == 'push' && github.ref_name || 'dry-run' }}",
            "RELEASE_REF": "${{ github.event_name == 'push' && github.ref_name || github.head_ref }}",
            "RELEASE_COMMIT": "${{ github.event_name == 'push' && github.sha || github.event.pull_request.head.sha }}",
        })
    );
    assert_eq!(
        job["if"],
        "github.event_name == 'push' || github.event.pull_request.head.repo.full_name == github.repository"
    );
}
