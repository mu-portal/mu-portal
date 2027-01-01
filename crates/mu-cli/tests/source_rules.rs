//! Rules of the Rust source of `mu-core`, `mu-fake-server`, `mu-cli`, `mu-model` and `mu-tui` that
//! a later change can break without a failing build. The test reads each Rust file of a crate as tokens,
//! so a comment or a string never counts. A hit names the file and the line.
//!
//! - In `mu-core`, the codes of telnet live only in `src/telnet.rs`.
//! - In `mu-core`, an option code after `WILL`, `WONT`, `DO`, `DONT` or `SB` is a constant of
//!   `telnet::opt`.
//! - No file of `tests` sleeps. A file of `src` sleeps only where `ALLOWED` names it.
//!
//! The scripted game of `mu-fake-server` writes the bytes of telnet itself, so that a defect of
//! the engine's telnet cannot pass on both sides. Only the sleep rule holds there.
//!
//! `mu-cli` only composes: no file of its `src` names a part of the recipe of a world or of the
//! engine that the server host builds. The files of its `src` name only the parts of `mu-tui` in
//! `TUI_PARTS`, and no glob or other name of `mu-tui`. Only these rules hold there, because the
//! binary waits for time in its own source.
//!
//! In `mu-tui`, only these rules hold:
//!
//! - Only the files of `VIEW_USERS` name the module `view`, so `update` works without it.
//! - No struct in a file of `src/model` has a field that other code can reach.
//!
//! In `mu-model`, only these rules hold:
//!
//! - No struct in a file of `src/state` has a field that other code can reach.
//! - The public parts of the files of `INTERFACE` hold only owned values, so a generated binding
//!   can carry each one.
//!
//! `ALLOWED` names each accepted hit with its crate, its count and a reason.

use std::collections::BTreeSet;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use proc_macro2::{Delimiter, Literal, Span, TokenStream, TokenTree};
use syn::visit::{self, Visit};

mod support;

/// The one file that holds the codes of telnet.
const TELNET_HOME: &str = "src/telnet.rs";

/// The codes of telnet that a literal can hold: the commands from EOR to IAC, and TIMING-MARK.
const CODES: [u8; 18] = [
    239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 6,
];

/// The names of the codes that an option code follows in a list of bytes.
const OPTION_VERBS: [&str; 5] = ["WILL", "WONT", "DO", "DONT", "SB"];

/// The names of a call that waits for time.
const SLEEPS: [&str; 2] = ["sleep", "sleep_until"];

/// The parts of the recipe of a world and of the engine. `mu-server` puts them together, and no
/// file of `mu-cli/src` names one.
const ENGINE_NAMES: [&str; 8] = [
    "TcpTransport",
    "TelnetFramer",
    "TelnetSettings",
    "Quiet",
    "SecretSource",
    "MemoryJournal",
    "server_journal",
    "Portal",
];

/// The parts of `mu-tui` that the source of `mu-cli` names: the run of the terminal client.
const TUI_PARTS: [&str; 1] = ["run"];

/// The files of `mu-model` that hold the interface of the core.
const INTERFACE: [&str; 2] = ["src/core.rs", "src/edge.rs"];

/// The crates that the interface of the core does not name: the API, its client and the streams.
const NO_INTERFACE: [&str; 3] = ["mu_proto", "mu_client", "futures"];

/// The files of `mu-tui` that name its module `view`: the event loop, which draws each frame, and
/// the root of the crate, which exports it.
const VIEW_USERS: [&str; 2] = ["src/run.rs", "src/lib.rs"];

/// The parts after a root that a rule lists.
#[derive(Clone, Copy)]
enum Parts {
    /// Each part outside the list is a hit, and so is a glob or another name of the root.
    Allowed(&'static [&'static str]),
    /// Only a part of the list is a hit, whatever follows it.
    Forbidden(&'static [&'static str]),
}

/// A rule of the part that a path names right after a root, such as `crate` or the name of a
/// crate.
struct PathRule {
    rule: Rule,
    root: &'static str,
    parts: Parts,
}

/// The rules that a scan applies.
#[derive(Clone, Copy)]
struct Rules {
    telnet: bool,
    sleep: bool,
    /// The names that are a hit at each place, and their rule.
    names: Option<(Rule, &'static [&'static str])>,
    paths: &'static [PathRule],
    /// Whether a field of a struct with a `pub` in any form is a hit.
    private_fields: bool,
}

impl Rules {
    /// The rules of a crate of the engine: the sleep rule, and the telnet rules if `telnet`.
    const fn engine_crate(telnet: bool) -> Self {
        Self {
            telnet,
            sleep: true,
            ..Self::NONE
        }
    }

    const NONE: Self = Self {
        telnet: false,
        sleep: false,
        names: None,
        paths: &[],
        private_fields: false,
    };

    /// The rules of the source of `mu-cli`: no part of the recipe or the engine, and only the
    /// parts of `mu-tui` in `TUI_PARTS`.
    const MU_CLI: Self = Self {
        names: Some((Rule::EngineName, &ENGINE_NAMES)),
        paths: &[PathRule {
            rule: Rule::TuiPart,
            root: "mu_tui",
            parts: Parts::Allowed(&TUI_PARTS),
        }],
        ..Self::NONE
    };

    /// The rule of each file of `mu-tui` outside `VIEW_USERS`.
    const NO_VIEW: Self = Self {
        paths: &[
            PathRule {
                rule: Rule::View,
                root: "crate",
                parts: Parts::Forbidden(&["view"]),
            },
            PathRule {
                rule: Rule::View,
                root: "super",
                parts: Parts::Forbidden(&["view"]),
            },
        ],
        ..Self::NONE
    };

    /// The rule of each file of a sub-model.
    const PRIVATE_FIELDS: Self = Self {
        private_fields: true,
        ..Self::NONE
    };
}

/// A hit that the test accepts: a literal with a code of telnet that is not a code of telnet, a
/// timer of the engine, or a name of the engine that `mu-cli` uses.
struct Allowed {
    rule: Rule,
    /// The crate of the file.
    krate: &'static str,
    file: &'static str,
    /// The text of the hit in the source.
    text: &'static str,
    /// How many times the file holds it. A different count fails the test.
    count: usize,
    reason: &'static str,
}

const ALLOWED: &[Allowed] = &[
    Allowed {
        rule: Rule::TelnetCode,
        krate: "mu-core",
        file: "src/secret.rs",
        text: "0xff",
        count: 1,
        reason: "a byte that is not UTF-8, in the test of a secret that is not Unicode",
    },
    Allowed {
        rule: Rule::Sleep,
        krate: "mu-core",
        file: "src/session.rs",
        text: "sleep_until",
        count: 1,
        reason: "the one timer of the session: the login moment, the keepalive, the anti-idle \
                 line and the next reconnect attempt",
    },
    Allowed {
        rule: Rule::Sleep,
        krate: "mu-core",
        file: "src/session.rs",
        text: "sleep",
        count: 1,
        reason: "the wait before a new try of a record that the journal refused, while the \
                 session reads nothing from the game",
    },
    Allowed {
        rule: Rule::Sleep,
        krate: "mu-core",
        file: "src/portal.rs",
        text: "sleep",
        count: 1,
        reason: "the wait before the server handlers open or read the journal again",
    },
    Allowed {
        rule: Rule::Sleep,
        krate: "mu-fake-server",
        file: "src/scripted.rs",
        text: "sleep",
        count: 1,
        reason: "the step SilentFor of a script, on the tokio clock that a paused test moves",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Rule {
    TelnetCode,
    OptionCode,
    Sleep,
    EngineName,
    TuiPart,
    View,
    OpenField,
    Interface,
}

#[derive(Debug, PartialEq, Eq)]
struct Hit {
    file: String,
    line: usize,
    rule: Rule,
    /// The text of the source that broke the rule.
    text: String,
}

impl fmt::Display for Hit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let what = match self.rule {
            Rule::TelnetCode => "a code of telnet outside src/telnet.rs",
            Rule::OptionCode => "an option code that is not a constant of telnet::opt",
            Rule::Sleep => "a sleep",
            Rule::EngineName => "a part of the recipe or the engine",
            Rule::TuiPart => "a part of mu-tui that mu-cli does not take",
            Rule::View => "the view of mu-tui outside the event loop",
            Rule::OpenField => "an open field of a sub-model",
            Rule::Interface => "no owned value in the interface of the core",
        };
        write!(f, "{}:{}: {what}: {}", self.file, self.line, self.text)
    }
}

/// The root of the crate `krate`. This test lives in `mu-cli`, so it never scans itself.
fn crate_root(krate: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(krate)
}

/// Each Rust file of `src` and `tests` of `krate`, with its path from the crate root.
fn rust_files(krate: &str) -> Vec<(String, String)> {
    let root = crate_root(krate);
    ["src", "tests"]
        .iter()
        .map(|dir| root.join(dir))
        .filter(|dir| dir.is_dir())
        .flat_map(|dir| support::files_under(&dir))
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| {
            let relative = path.strip_prefix(&root).unwrap();
            let name = relative.to_string_lossy().replace('\\', "/");
            (name, fs::read_to_string(&path).unwrap())
        })
        .collect()
}

fn is_code(value: u128) -> bool {
    CODES.iter().any(|code| u128::from(*code) == value)
}

/// The hits of `file`, which holds `text`, under `rules`.
fn scan(file: &str, text: &str, rules: Rules) -> Vec<Hit> {
    let tokens = TokenStream::from_str(text)
        .unwrap_or_else(|error| panic!("{file} is not a stream of tokens: {error}"));
    let mut hits = Vec::new();
    scan_tokens(file, tokens, rules, &mut hits);
    hits
}

fn scan_tokens(file: &str, tokens: TokenStream, rules: Rules, hits: &mut Vec<Hit>) {
    let telnet_rule = rules.telnet;
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    for (index, tree) in trees.iter().enumerate() {
        let found = match tree {
            TokenTree::Group(group) => {
                scan_tokens(file, group.stream(), rules, hits);
                None
            }
            TokenTree::Literal(literal) if telnet_rule && holds_code(literal) => Some((
                Rule::TelnetCode,
                literal.span().start().line,
                literal.to_string(),
            )),
            TokenTree::Ident(ident) => {
                let name = ident.to_string();
                let line = ident.span().start().line;
                let after = &trees[index + 1..];
                for path in rules.paths.iter().filter(|path| name == path.root) {
                    for text in part_hits(after, path.root, path.parts) {
                        hits.push(Hit {
                            file: file.to_owned(),
                            line,
                            rule: path.rule,
                            text,
                        });
                    }
                }
                if rules.private_fields && name == "struct" {
                    for (line, text) in open_fields(after) {
                        hits.push(Hit {
                            file: file.to_owned(),
                            line,
                            rule: Rule::OpenField,
                            text,
                        });
                    }
                }
                if rules.sleep && SLEEPS.contains(&name.as_str()) {
                    Some((Rule::Sleep, line, name))
                } else if let Some((rule, _)) = rules
                    .names
                    .filter(|(_, names)| names.contains(&name.as_str()))
                {
                    Some((rule, line, name))
                } else if telnet_rule && name == "u8" && is_u8_max(after) {
                    Some((Rule::TelnetCode, line, "u8::MAX".to_owned()))
                } else if telnet_rule && name == "u8" && is_assigned_six(after) {
                    Some((Rule::TelnetCode, line, "u8 = 6".to_owned()))
                } else if telnet_rule && OPTION_VERBS.contains(&name.as_str()) {
                    option_literal(after)
                        .map(|text| (Rule::OptionCode, line, format!("{name}, {text}")))
                } else {
                    None
                }
            }
            _ => None,
        };
        if let Some((rule, line, text)) = found {
            hits.push(Hit {
                file: file.to_owned(),
                line,
                rule,
                text,
            });
        }
    }
}

/// The line and the name of each field with a `pub` in `after`, the tokens after the word
/// `struct`. A field of a tuple struct has no name, so it takes the name of the struct. A bound
/// holds no `pub`, so a group of the generic parameters gives no hit.
fn open_fields(after: &[TokenTree]) -> Vec<(usize, String)> {
    let Some(TokenTree::Ident(name)) = after.first() else {
        return Vec::new();
    };
    let mut fields = Vec::new();
    for tree in &after[1..] {
        match tree {
            TokenTree::Punct(end) if end.as_char() == ';' => break,
            TokenTree::Group(group) => {
                let trees: Vec<TokenTree> = group.stream().into_iter().collect();
                let named = group.delimiter() == Delimiter::Brace;
                for (index, tree) in trees.iter().enumerate() {
                    let TokenTree::Ident(word) = tree else {
                        continue;
                    };
                    if word != "pub" {
                        continue;
                    }
                    let field = trees[index + 1..].iter().find_map(|tree| match tree {
                        TokenTree::Ident(field) if named => Some(field.to_string()),
                        _ => None,
                    });
                    fields.push((
                        word.span().start().line,
                        field.unwrap_or_else(|| name.to_string()),
                    ));
                }
                if named {
                    break;
                }
            }
            _ => {}
        }
    }
    fields
}

/// The texts of the hits of `parts` in `after`, the tokens after the name `root`. With an allowed
/// list, a name outside the list, a glob and another name of the root are hits. With a forbidden
/// list, only a name of the list and a glob of `crate` are hits.
fn part_hits(after: &[TokenTree], root: &str, parts: Parts) -> Vec<String> {
    match after {
        [TokenTree::Ident(word), TokenTree::Ident(name), ..] if word == "as" => match parts {
            Parts::Allowed(_) => vec![format!("{root} as {name}")],
            Parts::Forbidden(_) => Vec::new(),
        },
        [TokenTree::Punct(first), TokenTree::Punct(second), next, ..]
            if first.as_char() == ':' && second.as_char() == ':' =>
        {
            let item_hit = |item: &[TokenTree]| match parts {
                Parts::Allowed(allowed) => outside_hit(item, root, allowed),
                Parts::Forbidden(forbidden) => inside_hit(item, root, forbidden),
            };
            match next {
                TokenTree::Group(group) => {
                    let items: Vec<TokenTree> = group.stream().into_iter().collect();
                    items
                        .split(|tree| matches!(tree, TokenTree::Punct(comma) if comma.as_char() == ','))
                        .filter_map(item_hit)
                        .collect()
                }
                other => item_hit(std::slice::from_ref(other)).into_iter().collect(),
            }
        }
        _ => Vec::new(),
    }
}

/// The text of `item`, one item of a path or a group after `root`, if `forbidden` holds its name.
/// A glob of `crate` brings each module of the crate into scope, so it is a hit too.
fn inside_hit(item: &[TokenTree], root: &str, forbidden: &[&str]) -> Option<String> {
    match item {
        [TokenTree::Ident(name), ..] if forbidden.contains(&name.to_string().as_str()) => {
            Some(format!("{root}::{name}"))
        }
        [TokenTree::Punct(star)] if star.as_char() == '*' && root == "crate" => {
            Some(format!("{root}::*"))
        }
        _ => None,
    }
}

/// The text of `item`, one item of a path or a group after `root`, if `allowed` does not take
/// it. A part of `allowed` passes, also under another name, and so does `self` with no new name.
/// In a group, a part with a longer path after it does not pass. A further `super` passes here,
/// because the scan takes it as a root of its own.
fn outside_hit(item: &[TokenTree], root: &str, allowed: &[&str]) -> Option<String> {
    match item {
        [] => None,
        [
            TokenTree::Ident(name),
            TokenTree::Ident(word),
            TokenTree::Ident(new),
        ] if name == "self" && word == "as" => Some(format!("{root}::{{self as {new}}}")),
        [TokenTree::Ident(name)] if name == "self" => None,
        [TokenTree::Ident(name), rest @ ..]
            if allowed.contains(&name.to_string().as_str())
                && matches!(rest, [] | [TokenTree::Ident(_), TokenTree::Ident(_)]) =>
        {
            None
        }
        [TokenTree::Ident(name), ..] => Some(format!("{root}::{name}")),
        [TokenTree::Punct(star), ..] if star.as_char() == '*' => Some(format!("{root}::*")),
        other => Some(format!(
            "{root}::{}",
            other.iter().map(ToString::to_string).collect::<String>()
        )),
    }
}

/// True if `literal` is an integer, a byte or a byte string that holds a code of telnet.
/// A plain 6 is a code only in the forms that name it a `u8`, which other functions find.
fn holds_code(literal: &Literal) -> bool {
    match syn::Lit::new(literal.clone()) {
        syn::Lit::Int(int) => match int.base10_digits().parse::<u128>() {
            Ok(value) => (value != 6 && is_code(value)) || (value == 6 && int.suffix() == "u8"),
            Err(_) => false,
        },
        syn::Lit::Byte(byte) => is_code(u128::from(byte.value())),
        syn::Lit::ByteStr(bytes) => bytes.value().iter().any(|byte| is_code(u128::from(*byte))),
        _ => false,
    }
}

/// The integer literal in `after` if it starts with `, <integer>`, an option code after a verb.
fn option_literal(after: &[TokenTree]) -> Option<String> {
    match after {
        [TokenTree::Punct(comma), TokenTree::Literal(value), ..]
            if comma.as_char() == ','
                && matches!(syn::Lit::new(value.clone()), syn::Lit::Int(_)) =>
        {
            Some(value.to_string())
        }
        _ => None,
    }
}

/// True if `after` starts with `::MAX`, the rest of `u8::MAX`.
fn is_u8_max(after: &[TokenTree]) -> bool {
    matches!(
        after,
        [TokenTree::Punct(first), TokenTree::Punct(second), TokenTree::Ident(name), ..]
            if first.as_char() == ':' && second.as_char() == ':' && name == "MAX"
    )
}

/// True if `after` starts with `= 6`, so that the `u8` before it is the type of a 6.
fn is_assigned_six(after: &[TokenTree]) -> bool {
    matches!(
        after,
        [TokenTree::Punct(equals), TokenTree::Literal(value), ..]
            if equals.as_char() == '='
                && matches!(syn::Lit::new(value.clone()), syn::Lit::Int(int)
                    if int.base10_digits() == "6")
    )
}

/// The hits of `files` that no entry of `allowed` accepts, and each entry of `allowed` with
/// another count. The telnet rules hold in each file but `telnet_home` with `Some`, and in no
/// file with `None`.
fn crate_hits<'a>(
    files: &[(String, String)],
    allowed: impl IntoIterator<Item = &'a Allowed>,
    telnet_home: Option<&str>,
) -> Vec<String> {
    let hits = files.iter().flat_map(|(name, text)| {
        let telnet = telnet_home.is_some_and(|home| name != home);
        scan(name, text, Rules::engine_crate(telnet))
    });
    unaccepted(hits.collect(), allowed)
}

/// As [`crate_hits`], for the rules of the `src` of `mu-cli`.
fn mu_cli_hits<'a>(
    files: &[(String, String)],
    allowed: impl IntoIterator<Item = &'a Allowed>,
) -> Vec<String> {
    let hits = files
        .iter()
        .filter(|(name, _)| name.starts_with("src/"))
        .flat_map(|(name, text)| scan(name, text, Rules::MU_CLI));
    unaccepted(hits.collect(), allowed)
}

/// The hits of `hits` that no entry of `allowed` accepts, and each entry of `allowed` with
/// another count.
fn unaccepted<'a>(
    mut hits: Vec<Hit>,
    allowed: impl IntoIterator<Item = &'a Allowed>,
) -> Vec<String> {
    let mut problems = Vec::new();
    for allowed in allowed {
        let (accepted, rest): (Vec<Hit>, Vec<Hit>) = hits.into_iter().partition(|hit| {
            hit.rule == allowed.rule && hit.file == allowed.file && hit.text == allowed.text
        });
        hits = rest;
        if accepted.len() != allowed.count {
            problems.push(format!(
                "{} holds `{}` {} times, and the allowed count is {} ({})",
                allowed.file,
                allowed.text,
                accepted.len(),
                allowed.count,
                allowed.reason
            ));
        }
    }
    problems.extend(hits.iter().map(Hit::to_string));
    problems
}

/// The entries of `ALLOWED` for `krate`.
fn entries_of_crate(krate: &str) -> impl Iterator<Item = &'static Allowed> {
    ALLOWED.iter().filter(move |allowed| allowed.krate == krate)
}

#[test]
fn source_of_mu_core_keeps_its_rules() {
    let hits = crate_hits(
        &rust_files("mu-core"),
        entries_of_crate("mu-core"),
        Some(TELNET_HOME),
    );
    assert_eq!(hits, Vec::<String>::new());
}

#[test]
fn source_of_mu_fake_server_keeps_the_sleep_rule() {
    let hits = crate_hits(
        &rust_files("mu-fake-server"),
        entries_of_crate("mu-fake-server"),
        None,
    );
    assert_eq!(hits, Vec::<String>::new());
}

#[test]
fn source_of_mu_cli_keeps_its_rules() {
    let hits = mu_cli_hits(&rust_files("mu-cli"), entries_of_crate("mu-cli"));
    assert_eq!(hits, Vec::<String>::new());
}

/// The entries of `ALLOWED` for `file` of `mu-core`.
fn entries_of(file: &str) -> impl Iterator<Item = &'static Allowed> {
    entries_of_crate("mu-core").filter(move |allowed| allowed.file == file)
}

#[test]
fn allowed_sleep_holds_only_in_its_file() {
    let sleep = "fn f() { tokio::time::sleep_until(t).await; }";
    let files = vec![
        ("src/session.rs".to_owned(), sleep.to_owned()),
        ("tests/other.rs".to_owned(), sleep.to_owned()),
    ];
    assert_eq!(
        crate_hits(
            &files,
            entries_of("src/session.rs").filter(|allowed| allowed.text == "sleep_until"),
            Some(TELNET_HOME)
        ),
        ["tests/other.rs:1: a sleep: sleep_until"]
    );
}

#[test]
fn allowed_engine_name_holds_for_mu_cli() {
    let files = vec![(
        "src/probe.rs".to_owned(),
        "use mu_core::{MemoryJournal, Portal};".to_owned(),
    )];
    let allowed = Allowed {
        rule: Rule::EngineName,
        krate: "mu-cli",
        file: "src/probe.rs",
        text: "MemoryJournal",
        count: 1,
        reason: "the entry of this test",
    };
    assert_eq!(
        mu_cli_hits(&files, [&allowed]),
        ["src/probe.rs:1: a part of the recipe or the engine: Portal"]
    );
}

/// The rules on `text` as a file other than `src/telnet.rs`.
fn probe(text: &str) -> Vec<Hit> {
    scan("src/probe.rs", text, Rules::engine_crate(true))
}

/// The rule of `mu-cli` on `text` as a file of its `src`.
fn probe_mu_cli(text: &str) -> Vec<Hit> {
    scan("src/probe.rs", text, Rules::MU_CLI)
}

fn engine_hit(line: usize, name: &str) -> Hit {
    Hit {
        file: "src/probe.rs".to_owned(),
        line,
        rule: Rule::EngineName,
        text: name.to_owned(),
    }
}

fn rules_of(text: &str) -> Vec<Rule> {
    probe(text).into_iter().map(|hit| hit.rule).collect()
}

#[test]
fn telnet_code_is_found_in_each_form() {
    let forms = [
        "const IAC: u8 = 255;",
        "const IAC: u8 = 0xFF;",
        "const IAC: u8 = 0xff;",
        "const IAC: u8 = 255u8;",
        "const WILL: u8 = 251_u8;",
        "const DO: u8 = 0xfd;",
        "const TM: u8 = 6;",
        "const TM: u8 = 0x06;",
        "const TM: u8 = 6u8;",
        "const TM: u8 = 0x6_u8;",
        "const MARK: [u8; 3] = [255, 253, 6];",
        "const IAC: u8 = u8::MAX;",
        "const IAC: u8 = b'\\xff';",
        "const DO: u8 = b'\\xfd';",
        r#"const MARK: &[u8] = b"\xff\xfd\x06";"#,
        "fn f() { g(&[1, 2, 0xfb]); }",
        "const SB: u8 = 250;",
        "const EOR: u8 = 239;",
        "const _: () = { let _ = u8::MAX; };",
    ];
    for form in forms {
        assert_eq!(rules_of(form).first(), Some(&Rule::TelnetCode), "{form}");
    }
}

#[test]
fn telnet_code_is_found_in_a_macro_body() {
    assert_eq!(
        probe("fn f() {\n    assert_eq!(read(), vec![\n 0xff]);\n}"),
        [Hit {
            file: "src/probe.rs".to_owned(),
            line: 3,
            rule: Rule::TelnetCode,
            text: "0xff".to_owned(),
        }]
    );
}

#[test]
fn bytes_that_are_not_codes_pass() {
    let forms = [
        "const A: u8 = 5;",
        "const B: u8 = 0x66;",
        "const C: usize = 6;",
        "let x = 238;",
        "let y = 256;",
        "let z = [0, 1, 6];",
        "let w = 6u32;",
        r#"let s = "255 0xff \\xff sleep";"#,
        "// 255 0xff u8::MAX sleep(1)",
        "/// 255 and sleep",
        "use crate::telnet::{DO, IAC, opt};",
        "let line = [IAC, DO, opt::TIMING_MARK];",
        "const MAX: u8 = 7; let m = u16::MAX;",
        r#"let b = b"abc";"#,
        "let c = b'a';",
        "let g = [IAC, WILL, opt::GMCP];",
        "let h = [IAC, SB, opt::TTYPE, 1, IAC, SE];",
    ];
    for form in forms {
        assert_eq!(probe(form), [], "{form}");
    }
}

#[test]
fn option_code_is_found_after_each_verb() {
    for verb in OPTION_VERBS {
        let form = format!("let x = [IAC, {verb}, 201];");
        assert_eq!(rules_of(&form), [Rule::OptionCode], "{form}");
    }
}

#[test]
fn telnet_home_may_hold_the_codes() {
    assert_eq!(
        scan(
            TELNET_HOME,
            "pub const IAC: u8 = 255;",
            Rules::engine_crate(false)
        ),
        []
    );
}

#[test]
fn sleep_is_found_in_each_form() {
    let forms = [
        "fn f() { sleep(d); }",
        "fn f() { tokio::time::sleep(d).await; }",
        "fn f() { std::thread::sleep(d); }",
        "fn f() { thread::sleep (d); }",
        "fn f() { sleep_until(t).await; }",
        "use tokio::time::sleep;",
        "fn f() { let _ = foo(|| sleep(d)); }",
    ];
    for form in forms {
        assert!(rules_of(form).contains(&Rule::Sleep), "{form}");
    }
}

#[test]
fn sleep_is_found_in_the_home_of_the_codes() {
    assert_eq!(
        scan(
            TELNET_HOME,
            "fn f() { sleep(d); }",
            Rules::engine_crate(false)
        )
        .first()
        .map(|hit| &hit.rule),
        Some(&Rule::Sleep)
    );
}

#[test]
fn time_that_does_not_wait_passes() {
    let forms = [
        "fn f() { tokio::time::timeout(d, g).await; }",
        "fn f() { tokio::time::advance(d).await; }",
        "let asleep = true;",
    ];
    for form in forms {
        assert_eq!(probe(form), [], "{form}");
    }
}

#[test]
fn an_allowed_literal_with_another_count_fails() {
    let files = vec![(
        "src/secret.rs".to_owned(),
        "fn f() { let _ = [0xff, 0xff]; }".to_owned(),
    )];
    let problems = crate_hits(&files, entries_of("src/secret.rs"), Some(TELNET_HOME));
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains("2 times"), "{problems:?}");
}

#[test]
fn an_allowed_literal_that_is_gone_fails() {
    let files = vec![("src/secret.rs".to_owned(), "fn f() {}".to_owned())];
    assert_eq!(
        crate_hits(&files, entries_of("src/secret.rs"), Some(TELNET_HOME)).len(),
        1
    );
}

#[test]
fn a_code_outside_the_list_fails_with_file_and_line() {
    let files = vec![
        (
            "src/secret.rs".to_owned(),
            "fn f() { let _ = 0xff; }".to_owned(),
        ),
        (
            "tests/other.rs".to_owned(),
            "fn f() {}\nconst IAC: u8 = 0xff;".to_owned(),
        ),
    ];
    assert_eq!(
        crate_hits(&files, entries_of("src/secret.rs"), Some(TELNET_HOME)),
        ["tests/other.rs:2: a code of telnet outside src/telnet.rs: 0xff"]
    );
}

#[test]
fn engine_name_is_found_in_a_use() {
    assert_eq!(
        probe_mu_cli("\nuse mu_core::TelnetFramer;"),
        [engine_hit(2, "TelnetFramer")]
    );
}

#[test]
fn engine_name_is_found_in_a_path() {
    assert_eq!(
        probe_mu_cli("fn f() {\n    let _ = mu_core::MemoryJournal::new(4);\n}"),
        [engine_hit(2, "MemoryJournal")]
    );
}

#[test]
fn engine_name_in_a_comment_or_string_passes() {
    assert_eq!(
        probe_mu_cli("// the Portal\nfn f() { let _ = \"Portal\"; }"),
        []
    );
}

#[test]
fn each_engine_name_is_found() {
    for name in ENGINE_NAMES {
        let found = (
            probe_mu_cli(&format!("use mu_core::{name};")),
            probe_mu_cli(&format!("fn f() {{ mu_server::{name}(); }}")),
            probe_mu_cli(&format!("// {name}")),
        );
        assert_eq!(
            found,
            (vec![engine_hit(1, name)], vec![engine_hit(1, name)], vec![]),
            "{name}"
        );
    }
}

fn tui_hit(line: usize, text: &str) -> Hit {
    Hit {
        file: "src/probe.rs".to_owned(),
        line,
        rule: Rule::TuiPart,
        text: text.to_owned(),
    }
}

#[test]
fn a_client_rule_from_mu_tui_is_reported() {
    assert_eq!(
        probe_mu_cli("fn f() {\n    let _ = mu_tui::timed(call, wait, late);\n}"),
        [tui_hit(2, "mu_tui::timed")]
    );
}

#[test]
fn the_allowed_parts_of_mu_tui_pass() {
    let text = "use mu_tui::{self, run as go};\nfn f() {\n    mu_tui::run(c, d, e);\n}";
    assert_eq!(probe_mu_cli(text), []);
}

#[test]
fn the_writer_of_a_layout_file_from_mu_tui_is_reported() {
    assert_eq!(
        probe_mu_cli("fn f() { let _ = mu_tui::layout_file(&l); }"),
        [tui_hit(1, "mu_tui::layout_file")]
    );
}

#[test]
fn the_clock_from_mu_tui_is_reported() {
    assert_eq!(
        probe_mu_cli("fn f() { let _ = mu_tui::system_ms(); }"),
        [tui_hit(1, "mu_tui::system_ms")]
    );
}

#[test]
fn a_grouped_use_of_a_client_rule_is_reported() {
    assert_eq!(
        probe_mu_cli("use mu_tui::{run, timed};"),
        [tui_hit(1, "mu_tui::timed")]
    );
}

#[test]
fn a_glob_of_mu_tui_is_reported() {
    assert_eq!(
        (
            probe_mu_cli("use mu_tui::*;"),
            probe_mu_cli("use mu_tui::{run, *};")
        ),
        (vec![tui_hit(1, "mu_tui::*")], vec![tui_hit(1, "mu_tui::*")])
    );
}

#[test]
fn a_rename_of_mu_tui_is_reported() {
    assert_eq!(
        probe_mu_cli("use mu_tui as tui;"),
        [tui_hit(1, "mu_tui as tui")]
    );
}

#[test]
fn a_self_rename_in_a_group_is_reported() {
    assert_eq!(
        (
            probe_mu_cli("use mu_tui::{self as tui};"),
            probe_mu_cli("extern crate mu_tui as tui;")
        ),
        (
            vec![tui_hit(1, "mu_tui::{self as tui}")],
            vec![tui_hit(1, "mu_tui as tui")]
        )
    );
}

#[test]
fn the_engine_names_are_the_parts_of_the_host() {
    let mut names = ENGINE_NAMES.to_vec();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            "MemoryJournal",
            "Portal",
            "Quiet",
            "SecretSource",
            "TcpTransport",
            "TelnetFramer",
            "TelnetSettings",
            "server_journal",
        ]
    );
}

#[test]
fn engine_rule_ignores_a_sleep() {
    assert_eq!(probe_mu_cli("fn f() { tokio::time::sleep(d).await; }"), []);
}

/// The hits of the rule of the view on `text` as `file` of `mu-tui`.
fn view_hits(file: &str, text: &str) -> Vec<Hit> {
    if VIEW_USERS.contains(&file) {
        Vec::new()
    } else {
        scan(file, text, Rules::NO_VIEW)
    }
}

/// The hit of the rule of the view on line 1 of `file`.
fn view_hit(file: &str, text: &str) -> Hit {
    Hit {
        file: file.to_owned(),
        line: 1,
        rule: Rule::View,
        text: text.to_owned(),
    }
}

/// Each Rust file of `src` of `mu-tui`, with its path from the crate root.
fn mu_tui_sources() -> impl Iterator<Item = (String, String)> {
    rust_files("mu-tui")
        .into_iter()
        .filter(|(name, _)| name.starts_with("src/"))
}

#[test]
fn source_of_mu_tui_names_no_view() {
    let hits: Vec<Hit> = mu_tui_sources()
        .flat_map(|(name, text)| view_hits(&name, &text))
        .collect();
    assert_eq!(hits, []);
}

#[test]
fn a_path_to_the_view_is_reported() {
    assert_eq!(
        view_hits(
            "src/update.rs",
            "fn f() { crate::view::solved_now(model); }"
        ),
        [view_hit("src/update.rs", "crate::view")]
    );
}

#[test]
fn the_view_in_a_group_is_reported() {
    assert_eq!(
        view_hits("src/update.rs", "use crate::{model::Model, view::front};"),
        [view_hit("src/update.rs", "crate::view")]
    );
}

#[test]
fn a_glob_of_the_crate_is_reported() {
    for text in ["use crate::*;", "use crate::{model::Model, *};"] {
        assert_eq!(
            view_hits("src/update.rs", text),
            [view_hit("src/update.rs", "crate::*")]
        );
    }
}

#[test]
fn a_super_path_to_the_view_is_reported() {
    assert_eq!(
        view_hits(
            "src/model/keys.rs",
            "fn f() { super::super::view::front(m); }"
        ),
        [view_hit("src/model/keys.rs", "super::view")]
    );
}

#[test]
fn another_name_for_the_view_is_reported() {
    assert_eq!(
        view_hits("src/update.rs", "use crate::{view as v};"),
        [view_hit("src/update.rs", "crate::view")]
    );
}

#[test]
fn the_event_loop_names_the_view() {
    assert_eq!(view_hits("src/run.rs", "use crate::view::view;"), []);
}

#[test]
fn a_variable_named_view_passes() {
    assert_eq!(
        view_hits("src/update.rs", "fn f() { let view = open.view(); }"),
        []
    );
}

/// The hits of the rule of the private fields on `text` as `file` of a sub-model.
fn field_hits(file: &str, text: &str) -> Vec<Hit> {
    scan(file, text, Rules::PRIVATE_FIELDS)
}

/// The hit of the rule of the private fields on line 1 of `file`.
fn field_hit(file: &str, name: &str) -> Hit {
    Hit {
        file: file.to_owned(),
        line: 1,
        rule: Rule::OpenField,
        text: name.to_owned(),
    }
}

/// The hits of the rule of the private fields in `folder` of `krate`, whose files are the ones of
/// `sub_models` and the unit tests.
fn open_fields_of(krate: &str, folder: &str, sub_models: &[&str]) -> Vec<Hit> {
    let files: Vec<(String, String)> = rust_files(krate)
        .into_iter()
        .filter(|(name, _)| name.starts_with(folder))
        .collect();
    let found: BTreeSet<&str> = files
        .iter()
        .filter_map(|(name, _)| name.strip_prefix(folder)?.strip_suffix(".rs"))
        .filter(|name| !name.contains('/') && *name != "tests")
        .collect();
    assert_eq!(found, sub_models.iter().copied().collect(), "{folder}");
    files
        .iter()
        .flat_map(|(name, text)| field_hits(name, text))
        .collect()
}

#[test]
fn sub_models_of_mu_tui_keep_their_fields_private() {
    let sub_models = ["panes", "editors", "keys", "late_replies", "edits", "album"];
    assert_eq!(open_fields_of("mu-tui", "src/model/", &sub_models), []);
}

#[test]
fn sub_models_of_mu_model_keep_their_fields_private() {
    let sub_models = [
        "dividers",
        "drafts",
        "fill",
        "layout_set",
        "layout_writes",
        "line_styles",
        "lines",
        "notices",
        "notify",
        "paced",
        "pictures",
        "renames",
        "search",
        "session",
        "sight",
        "streams",
        "tabs",
    ];
    assert_eq!(open_fields_of("mu-model", "src/state/", &sub_models), []);
}

#[test]
fn an_open_field_is_reported() {
    let file = "src/state/session.rs";
    assert_eq!(
        field_hits(
            file,
            "pub(crate) struct Session { pub(crate) focus: Option<usize> }"
        ),
        [field_hit(file, "focus")]
    );
}

#[test]
fn an_open_field_of_a_tuple_struct_is_reported() {
    let file = "src/model/panes.rs";
    assert_eq!(
        field_hits(file, "pub struct PaneId(pub(crate) usize);"),
        [field_hit(file, "PaneId")]
    );
}

#[test]
fn an_open_method_passes() {
    assert_eq!(
        field_hits(
            "src/model/keys.rs",
            "struct Keys { waiting: Vec<Step> } impl Keys { pub(crate) fn disarm(&mut self) {} }"
        ),
        []
    );
}

/// A scan of the public parts of a file of `INTERFACE`: each signature, each field and each
/// import.
#[derive(Default)]
struct Interface {
    file: String,
    /// The name of the signature, the argument or the field that the scan reads.
    place: String,
    /// The public types and the traits of the file.
    names: Vec<String>,
    hits: Vec<Hit>,
}

impl Interface {
    /// The scan of `text` as `file`.
    fn of(file: &str, text: &str) -> Self {
        let mut scan = Self {
            file: file.to_owned(),
            ..Self::default()
        };
        let parsed =
            syn::parse_file(text).unwrap_or_else(|error| panic!("{file} is no file: {error}"));
        for item in &parsed.items {
            scan.item(item);
        }
        scan
    }

    fn item(&mut self, item: &syn::Item) {
        match item {
            syn::Item::Use(import) => {
                "use".clone_into(&mut self.place);
                self.visit_use_tree(&import.tree);
            }
            syn::Item::Struct(item) if is_public(&item.vis) => {
                self.named(&item.ident, &item.generics);
                self.fields(&item.ident.to_string(), &item.fields, false);
            }
            syn::Item::Enum(item) if is_public(&item.vis) => {
                self.named(&item.ident, &item.generics);
                for variant in &item.variants {
                    let name = format!("{}::{}", item.ident, variant.ident);
                    self.fields(&name, &variant.fields, true);
                }
            }
            syn::Item::Type(item) if is_public(&item.vis) => {
                self.named(&item.ident, &item.generics);
                self.visit_type(&item.ty);
            }
            syn::Item::Trait(item) if is_public(&item.vis) => {
                self.named(&item.ident, &item.generics);
                for part in &item.items {
                    if let syn::TraitItem::Fn(call) = part {
                        self.signature(&call.sig);
                    }
                }
            }
            syn::Item::Impl(item) => {
                for part in &item.items {
                    if let syn::ImplItem::Fn(call) = part
                        && is_public(&call.vis)
                    {
                        self.signature(&call.sig);
                    }
                }
            }
            syn::Item::Fn(call) if is_public(&call.vis) => self.signature(&call.sig),
            _ => {}
        }
    }

    fn named(&mut self, name: &syn::Ident, generics: &syn::Generics) {
        self.names.push(name.to_string());
        self.place = name.to_string();
        self.visit_generics(generics);
    }

    /// Reads each field of `fields` of the type `owner`. A field of a variant has no `pub`, so
    /// `open` says that each field is public.
    fn fields(&mut self, owner: &str, fields: &syn::Fields, open: bool) {
        for field in fields {
            if open || is_public(&field.vis) {
                self.place = field
                    .ident
                    .as_ref()
                    .map_or_else(|| owner.to_owned(), |name| format!("{owner}.{name}"));
                self.visit_type(&field.ty);
            }
        }
    }

    fn signature(&mut self, call: &syn::Signature) {
        self.place = call.ident.to_string();
        if let Some(word) = &call.asyncness {
            self.hit(word.span, "async");
        }
        self.visit_signature(call);
    }

    fn hit(&mut self, span: Span, what: &str) {
        self.hits.push(Hit {
            file: self.file.clone(),
            line: span.start().line,
            rule: Rule::Interface,
            text: format!("{}: {what}", self.place),
        });
    }

    fn name(&mut self, name: &syn::Ident) {
        let text = name.to_string();
        if NO_INTERFACE.contains(&text.as_str()) {
            self.hit(name.span(), &text);
        }
    }
}

const fn is_public(visibility: &syn::Visibility) -> bool {
    matches!(visibility, syn::Visibility::Public(_))
}

impl<'ast> Visit<'ast> for Interface {
    fn visit_receiver(&mut self, receiver: &'ast syn::Receiver) {
        if !matches!(receiver.kind, syn::ReceiverKind::Reference(_, None, None)) {
            self.hit(receiver.self_token.span, "a self that is not &self");
        }
    }

    fn visit_pat_type(&mut self, argument: &'ast syn::PatType) {
        let call = self.place.clone();
        if let syn::Pat::Ident(name) = &*argument.pat {
            self.place = format!("{call}({})", name.ident);
        }
        self.visit_type(&argument.ty);
        self.place = call;
    }

    fn visit_generic_param(&mut self, parameter: &'ast syn::GenericParam) {
        let name = match parameter {
            syn::GenericParam::Lifetime(lifetime) => &lifetime.lifetime.ident,
            syn::GenericParam::Type(kind) => &kind.ident,
            syn::GenericParam::Const(value) => &value.ident,
        };
        self.hit(name.span(), &format!("<{name}>"));
    }

    fn visit_type_reference(&mut self, reference: &'ast syn::TypeReference) {
        self.hit(reference.and_token.span, "&");
    }

    fn visit_lifetime(&mut self, lifetime: &'ast syn::Lifetime) {
        self.hit(lifetime.ident.span(), &lifetime.to_string());
    }

    fn visit_type_impl_trait(&mut self, kind: &'ast syn::TypeImplTrait) {
        self.hit(kind.impl_token.span, "impl");
    }

    fn visit_type_trait_object(&mut self, object: &'ast syn::TypeTraitObject) {
        if let Some(word) = &object.dyn_token {
            self.hit(word.span, "dyn");
        }
    }

    fn visit_path_segment(&mut self, segment: &'ast syn::PathSegment) {
        self.name(&segment.ident);
        visit::visit_path_segment(self, segment);
    }

    fn visit_use_path(&mut self, path: &'ast syn::UsePath) {
        self.name(&path.ident);
        visit::visit_use_path(self, path);
    }

    fn visit_use_name(&mut self, name: &'ast syn::UseName) {
        self.name(&name.ident);
    }

    fn visit_use_rename(&mut self, rename: &'ast syn::UseRename) {
        self.name(&rename.ident);
    }
}

/// The hits of the rule of the interface on `text` as `file` of `mu-model`, which are all on line
/// 1, by their texts.
fn interface_hits(file: &str, text: &str) -> Vec<String> {
    let hits = Interface::of(file, text).hits;
    hits.into_iter()
        .map(|hit| {
            assert_eq!((hit.line, hit.rule), (1, Rule::Interface));
            hit.text
        })
        .collect()
}

#[test]
fn a_borrowed_argument_is_reported() {
    let text = "impl Core { pub fn send(&self, text: &str) {} }";
    assert_eq!(interface_hits("src/core.rs", text), ["send(text): &"]);
}

#[test]
fn a_type_parameter_is_reported() {
    let text = "impl Core { pub fn send<T: Into<String>>(&self, text: T) {} }";
    assert_eq!(interface_hits("src/core.rs", text), ["send: <T>"]);
}

#[test]
fn a_stream_is_reported() {
    let text = "impl Core { pub fn changes(&self) -> impl Stream<Item = Change> {} }";
    assert_eq!(interface_hits("src/core.rs", text), ["changes: impl"]);
}

#[test]
fn a_field_of_the_api_is_reported() {
    let text = "pub struct Snapshot { pub plan: mu_proto::Plan }";
    assert_eq!(
        interface_hits("src/edge.rs", text),
        ["Snapshot.plan: mu_proto"]
    );
}

#[test]
fn each_other_form_of_the_interface_is_reported() {
    let forms = [
        ("use mu_client::Send;", "use: mu_client"),
        ("use futures as f;", "use: futures"),
        ("pub struct Page<'a>(u8);", "Page: <a>"),
        ("pub enum Sent { Entry(Box<dyn Fn()>) }", "Sent::Entry: dyn"),
        ("pub type Text = &'static str;", "Text: &"),
        (
            "pub trait Listener { fn changed(&self, c: &Change); }",
            "changed(c): &",
        ),
        ("impl Core { pub async fn send(&self) {} }", "send: async"),
        (
            "impl Core { pub fn send(&mut self) {} }",
            "send: a self that is not &self",
        ),
        (
            "impl Core { pub fn page(&self) -> Page<'_> {} }",
            "page: '_",
        ),
        ("pub fn f(a: Vec<Option<&str>>) {}", "f(a): &"),
    ];
    for (text, hit) in forms {
        assert_eq!(interface_hits("src/core.rs", text), [hit], "{text}");
    }
}

#[test]
fn a_private_part_of_the_interface_passes() {
    let text = "pub struct Core { state: Arc<dyn Any> } \
                impl Core { fn act<T>(&self, act: &T) {} pub(crate) fn name(&self) -> &str {} }";
    assert_eq!(interface_hits("src/core.rs", text), Vec::<String>::new());
}

#[test]
fn the_interface_of_mu_model_holds_owned_values() {
    let files: Vec<Interface> = rust_files("mu-model")
        .iter()
        .filter(|(name, _)| INTERFACE.contains(&name.as_str()))
        .map(|(name, text)| Interface::of(name, text))
        .collect();
    let names: Vec<&String> = files.iter().flat_map(|file| &file.names).collect();
    for name in ["Core", "Listener", "Snapshot", "Change"] {
        assert!(
            names.iter().any(|found| *found == name),
            "{name}: {names:?}"
        );
    }
    let hits: Vec<&Hit> = files.iter().flat_map(|file| &file.hits).collect();
    assert_eq!(hits, Vec::<&Hit>::new());
}
