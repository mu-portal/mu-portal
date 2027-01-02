//! The scenarios of the `cli-entrypoint` capability, run on the built binary.

use std::collections::BTreeMap;
use std::process::Output;

use mu_cli::build_info;
use proptest::prelude::*;

use support::{mu, stderr, stdout};

mod support;

/// The verbs in the commands section of a help text, each with its description.
fn listed_verbs(help: &str) -> BTreeMap<String, String> {
    help.lines()
        .skip_while(|line| *line != "Commands:")
        .skip(1)
        .take_while(|line| !line.is_empty())
        .map(|line| {
            let (verb, description) = line.trim().split_once(' ').unwrap_or((line.trim(), ""));
            (verb.to_owned(), description.trim().to_owned())
        })
        .collect()
}

/// `help` without the value of each `[env: NAME=value]`. The value comes from the environment of
/// the test, such as the path of `MU_CONFIG`, so it is no text of the help.
fn without_env_values(help: &str) -> String {
    let mut text = String::new();
    let mut rest = help;
    while let Some((before, after)) = rest.split_once("[env: ") {
        let Some(end) = after.find(']') else { break };
        let name = after[..end].split('=').next().unwrap_or_default();
        text.push_str(before);
        text.push_str("[env: ");
        text.push_str(name);
        rest = &after[end..];
    }
    text + rest
}

fn assert_usage_error(output: &Output, verb: &str) {
    assert_eq!(output.status.code(), Some(2), "{}", support::ended(output));
    assert!(output.stdout.is_empty(), "stdout is empty");
    assert!(names_verb(&stderr(output), verb), "stderr names {verb:?}");
}

/// The error quotes the verb, so a short verb cannot match other text of the error.
fn names_verb(stderr: &str, verb: &str) -> bool {
    stderr.contains(&format!("'{verb}'"))
}

#[test]
fn help_lists_verbs() {
    let output = mu(&["--help"]);
    let help = stdout(&output);
    support::succeeded(&output);
    assert!(help.lines().any(|line| line.starts_with("Usage: mu")));

    let listed = listed_verbs(&help);
    let names: Vec<&str> = listed.keys().map(String::as_str).collect();
    assert_eq!(
        names,
        [
            "client", "config", "device", "doctor", "join", "journal", "layout", "leave",
            "migrate", "pair", "secret", "server", "surface", "version", "world"
        ]
    );
    for (verb, description) in &listed {
        assert!(!description.is_empty(), "{verb} has a description");
    }
}

/// Reads the help of the verb at `path` and of each verb below it, and fails if one holds the word
/// `id` or `ids`. It adds each path that it read to `read`.
fn no_help_says_id(path: &[&str], read: &mut Vec<String>) {
    let output = mu(&[path, &["--help"]].concat());
    let help = stdout(&output);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{path:?}\n{}",
        support::ended(&output)
    );
    let says_id = without_env_values(&help)
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.eq_ignore_ascii_case("id") || word.eq_ignore_ascii_case("ids"));
    assert!(!says_id, "{path:?}: {help}");
    read.push(path.join(" "));
    for verb in listed_verbs(&help).keys() {
        no_help_says_id(&[path, &[verb.as_str()]].concat(), read);
    }
}

#[test]
fn the_help_of_the_world_and_layout_verbs() {
    let mut read = Vec::new();
    no_help_says_id(&["world"], &mut read);
    no_help_says_id(&["layout"], &mut read);
    for path in [
        "world rename",
        "world import beipmu",
        "layout block-rename",
        "layout output-set",
    ] {
        assert!(read.iter().any(|verb| verb == path), "{path}: {read:?}");
    }
}

#[test]
fn help_for_one_verb() {
    for verb in [
        "config", "device", "doctor", "join", "journal", "layout", "leave", "migrate", "pair",
        "secret", "server", "surface", "world",
    ] {
        let description = listed_verbs(&stdout(&mu(&["--help"])))
            .remove(verb)
            .expect("the help lists the verb");

        let output = mu(&[verb, "--help"]);
        let help = stdout(&output);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{verb}\n{}",
            support::ended(&output)
        );
        assert!(help.contains(&format!("Usage: mu {verb}")), "{verb}");
        assert!(help.contains(&description), "{verb}");
    }
}

#[test]
fn no_verb_equals_client() {
    let bare = mu(&[]);
    let client = mu(&["client"]);
    assert_eq!(bare.stdout, client.stdout);
    assert_eq!(bare.stderr, client.stderr);
    assert_eq!(
        bare.status.code(),
        client.status.code(),
        "{}",
        support::ended(&bare)
    );
}

#[test]
fn version_verb() {
    let output = mu(&["version"]);
    let line = stdout(&output);
    let start = format!("mu {} (", build_info::version());
    assert!(
        line.starts_with(&start) && line.ends_with(")\n"),
        "{line:?}"
    );
    assert_eq!(line.lines().count(), 1);
    support::succeeded(&output);
}

#[test]
fn version_flag_matches_verb() {
    let flag = mu(&["--version"]);
    assert_eq!(flag.stdout, mu(&["version"]).stdout);
    support::succeeded(&flag);
}

#[test]
fn version_verbose_labels() {
    let output = mu(&["version", "--verbose"]);
    let text = stdout(&output);
    support::succeeded(&output);
    let facts: BTreeMap<&str, &str> = text
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once(':'))
        .map(|(label, value)| (label, value.trim()))
        .collect();
    assert_eq!(
        facts.keys().copied().collect::<Vec<_>>(),
        [
            "built",
            "by",
            "commit",
            "commit date",
            "profile",
            "rustc",
            "target"
        ]
    );
    let by = if option_env!("CI").is_some() {
        "ci"
    } else {
        "local"
    };
    assert_eq!(facts["by"], by);
    if option_env!("MU_NO_COMMIT_STAMP").is_some() {
        for label in ["built", "commit", "commit date"] {
            assert_eq!(facts[label], "unknown", "{label}");
        }
    }
}

#[test]
fn unknown_verb_is_usage_error() {
    assert_usage_error(&mu(&["frobnicate"]), "frobnicate");
}

#[test]
fn help_is_not_a_verb() {
    assert_usage_error(&mu(&["help"]), "help");
}

#[test]
fn verb_names_are_exact() {
    for near in ["", "s", "serv", "servers", "Server", "CLIENT", "versio"] {
        assert_usage_error(&mu(&[near]), near);
    }
}

#[cfg(unix)]
#[test]
fn non_utf8_verb_is_usage_error() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let output = support::mu_command(&[], &[])
        .arg(OsStr::from_bytes(b"serv\xff"))
        .output()
        .expect("the mu binary runs");
    assert_eq!(output.status.code(), Some(2), "{}", support::ended(&output));
    assert!(output.stdout.is_empty(), "stdout is empty");
}

proptest! {
    #[test]
    fn unknown_verb_property(
        verb in "[a-z][a-z0-9_]{0,15}"
            .prop_filter("not a verb", |verb| !mu_cli::verb_names().contains(verb))
    ) {
        let output = mu(&[&verb]);
        prop_assert_eq!(output.status.code(), Some(2));
        prop_assert!(output.stdout.is_empty());
        prop_assert!(names_verb(&stderr(&output), &verb));
    }
}

#[test]
fn server_help_names_wait_for_restore() {
    let output = mu(&["server", "--help"]);
    support::succeeded(&output);
    assert!(stdout(&output).contains("--wait-for-restore"));
}
