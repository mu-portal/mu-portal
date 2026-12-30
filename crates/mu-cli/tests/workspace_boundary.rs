//! Rules of the workspace: members, dependency edges, license, lints and
//! the shared dependency table. `ALLOWED_EDGES` and `ALLOWED_DEV_EDGES` are
//! the single source of the edge rule, and `ALLOWED_CRATES` of the
//! third-party crates of each member.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use cargo_metadata::{Dependency, DependencyKind};
use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::ext::IdentExt as _;

use support::TreeCopy;

mod support;

/// Each member and the members that it can depend on.
const ALLOWED_EDGES: &[(&str, &[&str])] = &[
    ("mu-proto", &[]),
    ("mu-core", &["mu-config"]),
    ("mu-config", &[]),
    ("mu-convert", &["mu-config", "mu-proto"]),
    ("mu-identity", &["mu-config"]),
    ("mu-remote", &["mu-client", "mu-config", "mu-identity"]),
    ("mu-drafts", &["mu-client", "mu-config", "mu-identity"]),
    ("mu-fake-server", &["mu-core"]),
    (
        "mu-server",
        &[
            "mu-config",
            "mu-convert",
            "mu-core",
            "mu-identity",
            "mu-proto",
        ],
    ),
    ("mu-client", &["mu-proto"]),
    (
        "mu-model",
        &[
            "mu-client",
            "mu-config",
            "mu-convert",
            "mu-drafts",
            "mu-proto",
        ],
    ),
    ("mu-tui", &["mu-config", "mu-model"]),
    (
        "mu-cli",
        &[
            "mu-config",
            "mu-core",
            "mu-fake-server",
            "mu-server",
            "mu-tui",
            "mu-client",
            "mu-identity",
            "mu-model",
            "mu-proto",
            "mu-remote",
        ],
    ),
];

/// Each member and the members that only its `[dev-dependencies]` can name.
/// Cargo accepts a cycle through a dev-dependency, so the integration tests
/// of `mu-core` can use the fake games that depend on `mu-core`. The tests of `mu-server` use
/// their certificates. The tests of `mu-tui` give the events of the server to the core.
const ALLOWED_DEV_EDGES: &[(&str, &[&str])] = &[
    ("mu-core", &["mu-fake-server"]),
    ("mu-server", &["mu-fake-server"]),
    ("mu-tui", &["mu-client", "mu-proto"]),
];

/// Each member and the third-party crates that it can use, in any dependency table.
/// `mu-core`, `mu-model` and `mu-tui` get no crate of the wire format.
const ALLOWED_CRATES: &[(&str, &[&str])] = &[
    (
        "mu-proto",
        &[
            "buffa",
            "buffa-codegen",
            "connectrpc",
            "connectrpc-build",
            "protoc-gen-protovalidate-buffa",
            "protovalidate-buffa",
        ],
    ),
    (
        "mu-core",
        &[
            "fancy-regex",
            "fastrand",
            "figment2",
            "futures",
            "governor",
            "hex",
            "miniz_oxide",
            "mlua",
            "proptest",
            "rand_core",
            "rcgen",
            "rusqlite",
            "rusqlite_migration",
            "rustls",
            "rustls-platform-verifier",
            "rustls-webpki",
            "secrecy",
            "serde",
            "serde_path_to_error",
            "sha2",
            "sha3",
            "strum",
            "tempfile",
            "thiserror",
            "tokio",
            "tokio-rustls",
            "toml",
            "tracing",
            "tracing-subscriber",
            "ulid",
            "walkdir",
            "x509-parser",
        ],
    ),
    ("mu-convert", &[]),
    (
        "mu-config",
        &[
            "fancy-regex",
            "proptest",
            "serde",
            "tempfile",
            "thiserror",
            "toml",
            "unicode-segmentation",
            "vte",
            "wildmatch",
            "winnow",
        ],
    ),
    (
        "mu-identity",
        &[
            "aws-lc-rs",
            "base64",
            "hex",
            "iroh",
            "postcard",
            "rusqlite",
            "rusqlite_migration",
            "rustix",
            "rustls",
            "secrecy",
            "serde",
            "serde_json",
            "sha2",
            "tempfile",
            "thiserror",
            "tokio",
            "tokio-rustls",
        ],
    ),
    (
        "mu-remote",
        &[
            "futures",
            "iroh",
            "rusqlite",
            "rusqlite_migration",
            "rustls",
            "serde",
            "serde_json",
            "tempfile",
            "thiserror",
            "tokio",
            "tracing",
        ],
    ),
    (
        "mu-drafts",
        &[
            "proptest",
            "rusqlite",
            "rusqlite_migration",
            "tempfile",
            "thiserror",
            "ulid",
        ],
    ),
    (
        "mu-fake-server",
        &["futures", "rcgen", "rustls", "tokio", "tokio-rustls"],
    ),
    (
        "mu-server",
        &[
            "axum",
            "axum-server",
            "backon",
            "buffa",
            "cedar-policy",
            "connectrpc",
            "futures",
            "governor",
            "hex",
            "hyper",
            "hyper-util",
            "image",
            "iroh",
            "linkify",
            "moka",
            "notify",
            "notify-debouncer-mini",
            "process-wrap",
            "proptest",
            "reqwest",
            "reqwest-ssrf-guard",
            "rusqlite",
            "rusqlite_migration",
            "rustix",
            "rustls",
            "secrecy",
            "security-framework",
            "serde_json",
            "sha2",
            "tempfile",
            "testcontainers",
            "thiserror",
            "tokio",
            "tokio-util",
            "toml_edit",
            "tower-service",
            "tracing",
            "tracing-subscriber",
            "url",
            "uuid",
        ],
    ),
    (
        "mu-client",
        &[
            "backon",
            "base64",
            "buffa",
            "connectrpc",
            "futures",
            "http",
            "hyper-util",
            "proptest",
            "thiserror",
            "tokio",
            "tower-service",
            "tracing",
            "ulid",
        ],
    ),
    (
        "mu-model",
        &[
            "futures",
            "hex",
            "jiff",
            "linkify",
            "proptest",
            "rusqlite",
            "tempfile",
            "tokio",
            "tracing",
            "tracing-subscriber",
            "url",
        ],
    ),
    (
        "mu-tui",
        &[
            "anstyle",
            "anstyle-lossy",
            "anstyle-query",
            "base64",
            "futures",
            "insta",
            "jiff",
            "proptest",
            "ratatui",
            "ratatui-textarea",
            "rustix",
            "termina",
            "tokio",
            "tui-big-text",
            "unicode-segmentation",
            "unicode-width",
        ],
    ),
    (
        "mu-cli",
        &[
            "age",
            "axum",
            "axum-server",
            "buffa",
            "cargo_metadata",
            "clap",
            "connectrpc",
            "data-encoding",
            "futures",
            "hex",
            "http",
            "iroh",
            "jiff",
            "jsonschema",
            "opentelemetry",
            "opentelemetry-otlp",
            "opentelemetry-proto",
            "opentelemetry_sdk",
            "petname",
            "portable-pty",
            "proc-macro2",
            "proptest",
            "prost",
            "qrcode",
            "rcgen",
            "reqwest",
            "rpassword",
            "rqrr",
            "rusqlite",
            "rustix",
            "rustls",
            "secrecy",
            "serde",
            "serde-saphyr",
            "serde_json",
            "sha3",
            "signal-hook",
            "syn",
            "tempfile",
            "thiserror",
            "tokio",
            "toml",
            "toml_edit",
            "tonic",
            "tracing",
            "tracing-opentelemetry",
            "tracing-subscriber",
            "ulid",
            "unicode-width",
            "url",
            "vergen-gitcl",
            "vt100",
            "waitpid-any",
            "wildmatch",
        ],
    ),
];

const LICENSE: &str = "Apache-2.0";

const INCLUDE_MACROS: [&str; 3] = ["include", "include_str", "include_bytes"];

/// The package fields that each member takes from `[workspace.package]`.
const INHERITED_PACKAGE_FIELDS: [&str; 2] = ["rust-version", "publish"];

const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

#[derive(Debug, PartialEq, Eq)]
enum Violation {
    UnlistedMember {
        member: String,
    },
    ForbiddenEdge {
        from: String,
        to: String,
    },
    ForbiddenCrate {
        from: String,
        to: String,
    },
    SpikeDependency {
        from: String,
        to: String,
    },
    SpikeInclude {
        file: String,
    },
    SpikeLink {
        file: String,
    },
    Untokenized {
        file: String,
    },
    OutsidePathDependency {
        from: String,
        to: String,
    },
    License {
        member: String,
        found: Option<String>,
    },
    NotInherited {
        member: String,
        field: &'static str,
    },
    PublishableWorkspace,
    DependencyNotFromWorkspace {
        member: String,
        key: String,
    },
}

fn allowed(from: &str) -> Option<&'static [&'static str]> {
    ALLOWED_EDGES
        .iter()
        .find(|(member, _)| *member == from)
        .map(|(_, to)| *to)
}

fn allowed_dev(from: &str) -> &'static [&'static str] {
    ALLOWED_DEV_EDGES
        .iter()
        .find(|(member, _)| *member == from)
        .map_or(&[], |(_, to)| *to)
}

/// A dev-dependency can also use an edge of `ALLOWED_DEV_EDGES`.
fn edge_allowed(from: &str, dependency: &Dependency) -> bool {
    let to = dependency.name.as_str();
    allowed(from).is_some_and(|targets| targets.contains(&to))
        || dependency.kind == DependencyKind::Development && allowed_dev(from).contains(&to)
}

fn allowed_crates(from: &str) -> &'static [&'static str] {
    ALLOWED_CRATES
        .iter()
        .find(|(member, _)| *member == from)
        .map_or(&[], |(_, to)| *to)
}

/// Returns each rule that the workspace at `root` breaks.
fn violations(root: &Path) -> Vec<Violation> {
    let metadata = support::workspace_metadata(&root.join("Cargo.toml"));
    let spikes = metadata.workspace_root.join("spikes");
    let members = metadata.workspace_packages();
    let member_directories: Vec<_> = members
        .iter()
        .filter_map(|member| member.manifest_path.parent())
        .collect();
    let is_member = |name: &str| {
        allowed(name).is_some() || members.iter().any(|member| member.name.as_str() == name)
    };

    let mut found = Vec::new();
    if !workspace_is_private(metadata.workspace_root.as_std_path()) {
        found.push(Violation::PublishableWorkspace);
    }
    for package in &members {
        let member = package.name.to_string();
        if allowed(&member).is_none() {
            found.push(Violation::UnlistedMember {
                member: member.clone(),
            });
        }

        // Declared dependencies: every kind, optional ones and renamed ones.
        for dependency in &package.dependencies {
            let to = dependency.name.clone();
            // The path decides first: a crate outside the workspace can carry a member name.
            let outside_path = dependency
                .path
                .as_ref()
                .filter(|path| !member_directories.contains(&path.as_path()));
            if let Some(path) = outside_path {
                if path.starts_with(&spikes) {
                    found.push(Violation::SpikeDependency {
                        from: member.clone(),
                        to,
                    });
                } else {
                    found.push(Violation::OutsidePathDependency {
                        from: member.clone(),
                        to,
                    });
                }
            } else if is_member(&to) {
                // A member is a member whatever its source: path, git or registry.
                if !edge_allowed(&member, dependency) {
                    found.push(Violation::ForbiddenEdge {
                        from: member.clone(),
                        to,
                    });
                }
            } else if !allowed_crates(&member).contains(&to.as_str()) {
                found.push(Violation::ForbiddenCrate {
                    from: member.clone(),
                    to,
                });
            }
        }

        if package.license.as_deref() != Some(LICENSE) {
            found.push(Violation::License {
                member: member.clone(),
                found: package.license.clone(),
            });
        }

        let manifest = read_manifest(package.manifest_path.as_std_path());
        // The manifest decides: the metadata cannot tell an inherited value from a local one.
        let package = manifest.get("package");
        let fields = std::iter::once(("lints", manifest.get("lints"))).chain(
            INHERITED_PACKAGE_FIELDS
                .into_iter()
                .map(|field| (field, package.and_then(|package| package.get(field)))),
        );
        for (field, value) in fields {
            if !inherits_from_workspace(value) {
                found.push(Violation::NotInherited {
                    member: member.clone(),
                    field,
                });
            }
        }

        for (key, entry) in dependency_entries(&manifest) {
            let from_workspace = entry
                .get("workspace")
                .and_then(toml::Value::as_bool)
                .unwrap_or(false);
            let package_name = entry
                .get("package")
                .and_then(toml::Value::as_str)
                .unwrap_or(key);
            // A path dependency and a dependency on a member have their own rules above.
            let has_own_rule = entry.get("path").is_some() || is_member(package_name);
            if !from_workspace && !has_own_rule {
                found.push(Violation::DependencyNotFromWorkspace {
                    member: member.clone(),
                    key: key.clone(),
                });
            }
        }
    }
    found.extend(file_violations(
        metadata.workspace_root.as_std_path(),
        spikes.as_std_path(),
        &member_directories,
    ));
    found
}

/// The include rule and the link rule for the files of the member directories.
fn file_violations(
    root: &Path,
    spikes: &Path,
    member_directories: &[&cargo_metadata::camino::Utf8Path],
) -> Vec<Violation> {
    let directories = || {
        member_directories
            .iter()
            .map(|directory| directory.as_std_path())
    };
    let mut found = include_violations(root, directories());
    found.extend(link_violations(root, spikes, directories()));
    found
}

/// The link rule for each file in the member directories: no symbolic link resolves into
/// `spikes`. A path from `root` names each link.
fn link_violations<'a>(
    root: &Path,
    spikes: &Path,
    directories: impl Iterator<Item = &'a Path>,
) -> Vec<Violation> {
    let spikes = fs::canonicalize(spikes).unwrap_or_else(|_| spikes.to_path_buf());
    directories
        .flat_map(support::files_under)
        .filter(|path| fs::symlink_metadata(path).is_ok_and(|meta| meta.file_type().is_symlink()))
        .filter(|path| {
            let target = fs::canonicalize(path).unwrap_or_else(|_| {
                let link = fs::read_link(path).expect("the link is readable");
                path.parent().expect("a link has a parent").join(link)
            });
            target.starts_with(&spikes)
        })
        .map(|path| Violation::SpikeLink {
            file: path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string(),
        })
        .collect()
}

/// The include rule for each Rust file in the member directories, with paths from `root`.
fn include_violations<'a>(
    root: &Path,
    directories: impl Iterator<Item = &'a Path>,
) -> Vec<Violation> {
    directories
        .flat_map(support::files_under)
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .filter_map(|path| {
            let file = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .display()
                .to_string();
            let text = fs::read_to_string(&path).expect("the Rust file is readable");
            include_violation(file, &text)
        })
        .collect()
}

/// The include rule for one Rust file: no include macro and no `path` attribute reaches `spikes/`.
fn include_violation(file: String, text: &str) -> Option<Violation> {
    match TokenStream::from_str(text) {
        Err(_) => Some(Violation::Untokenized { file }),
        Ok(tokens) => reaches_spikes(tokens).then_some(Violation::SpikeInclude { file }),
    }
}

/// True if an include macro or a `path` attribute in `tokens`, at any depth, names a spike path.
fn reaches_spikes(tokens: TokenStream) -> bool {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    trees.iter().enumerate().any(|(index, tree)| match tree {
        TokenTree::Ident(ident) if INCLUDE_MACROS.contains(&ident.unraw().to_string().as_str()) => {
            is_punct(trees.get(index + 1), '!')
                && matches!(trees.get(index + 2), Some(TokenTree::Group(group))
                    if is_spike_path(&joined_strings(group.stream())))
        }
        TokenTree::Punct(punct) if punct.as_char() == '#' => {
            let next = if is_punct(trees.get(index + 1), '!') {
                index + 2
            } else {
                index + 1
            };
            matches!(trees.get(next), Some(TokenTree::Group(group))
                if group.delimiter() == Delimiter::Bracket
                    && path_value(group.stream()).is_some_and(|path| is_spike_path(&path)))
        }
        TokenTree::Group(group) => reaches_spikes(group.stream()),
        _ => false,
    })
}

fn is_punct(tree: Option<&TokenTree>, c: char) -> bool {
    matches!(tree, Some(TokenTree::Punct(punct)) if punct.as_char() == c)
}

/// The value of `path = "..."` in an attribute, at any depth, for example inside `cfg_attr`.
fn path_value(tokens: TokenStream) -> Option<String> {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    trees
        .iter()
        .enumerate()
        .find_map(|(index, tree)| match tree {
            TokenTree::Ident(ident)
                if ident.unraw() == "path" && is_punct(trees.get(index + 1), '=') =>
            {
                match trees.get(index + 2) {
                    Some(TokenTree::Literal(literal)) => match syn::Lit::new(literal.clone()) {
                        syn::Lit::Str(string) => Some(string.value()),
                        _ => None,
                    },
                    _ => None,
                }
            }
            TokenTree::Group(group) => path_value(group.stream()),
            _ => None,
        })
}

/// The values of all string literals in `tokens`, at any depth, joined in order.
/// `concat!` joins string and char literals and the text of `stringify!`, so this does too.
fn joined_strings(tokens: TokenStream) -> String {
    let trees: Vec<TokenTree> = tokens.into_iter().collect();
    let mut joined = String::new();
    let mut index = 0;
    while let Some(tree) = trees.get(index) {
        match tree {
            TokenTree::Literal(literal) => match syn::Lit::new(literal.clone()) {
                syn::Lit::Str(string) => joined.push_str(&string.value()),
                syn::Lit::Char(char) => joined.push(char.value()),
                _ => {}
            },
            TokenTree::Ident(ident)
                if ident.unraw() == "stringify" && is_punct(trees.get(index + 1), '!') =>
            {
                if let Some(TokenTree::Group(group)) = trees.get(index + 2) {
                    joined.push_str(&group.stream().to_string());
                    index += 2;
                }
            }
            TokenTree::Group(group) => joined.push_str(&joined_strings(group.stream())),
            _ => {}
        }
        index += 1;
    }
    joined
}

/// True if a path component of `path` is `spikes`.
fn is_spike_path(path: &str) -> bool {
    Path::new(path)
        .components()
        .any(|component| component.as_os_str() == "spikes")
}

fn read_manifest(path: &Path) -> toml::Table {
    fs::read_to_string(path)
        .expect("the manifest is readable")
        .parse()
        .expect("the manifest is TOML")
}

/// True for a value of the form `{ workspace = true }`.
fn inherits_from_workspace(value: Option<&toml::Value>) -> bool {
    value
        .and_then(|value| value.get("workspace"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false)
}

/// True if `[workspace.package]` holds `publish = false`. A list of registries is not private.
fn workspace_is_private(root: &Path) -> bool {
    read_manifest(&root.join("Cargo.toml"))
        .get("workspace")
        .and_then(|workspace| workspace.get("package"))
        .and_then(|package| package.get("publish"))
        .and_then(toml::Value::as_bool)
        == Some(false)
}

/// Every entry of every dependency table of a manifest, target tables included.
fn dependency_entries(manifest: &toml::Table) -> Vec<(&String, &toml::Value)> {
    let mut scopes = vec![manifest];
    if let Some(targets) = manifest.get("target").and_then(toml::Value::as_table) {
        scopes.extend(targets.values().filter_map(toml::Value::as_table));
    }
    scopes
        .into_iter()
        .flat_map(|scope| DEPENDENCY_TABLES.iter().filter_map(|name| scope.get(*name)))
        .filter_map(toml::Value::as_table)
        .flatten()
        .collect()
}

fn base_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/base")
}

fn fixture() -> TreeCopy {
    TreeCopy::of_dir(&base_fixture())
}

fn forbidden(from: &str, to: &str) -> Vec<Violation> {
    vec![Violation::ForbiddenEdge {
        from: from.to_owned(),
        to: to.to_owned(),
    }]
}

fn not_inherited(member: &str, field: &'static str) -> Vec<Violation> {
    vec![Violation::NotInherited {
        member: member.to_owned(),
        field,
    }]
}

fn not_from_workspace(member: &str, key: &str) -> Vec<Violation> {
    vec![Violation::DependencyNotFromWorkspace {
        member: member.to_owned(),
        key: key.to_owned(),
    }]
}

#[test]
fn real_workspace_has_no_violation() {
    assert_eq!(violations(support::repo_root()), vec![]);
}

#[test]
fn allowed_edges_have_no_violation() {
    assert_eq!(violations(&base_fixture()), vec![]);
}

#[test]
fn optional_tui_to_core_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "mu-core = { path = \"../mu-core\", optional = true }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-core"));
}

#[test]
fn build_tui_to_core_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "\n[build-dependencies]\nmu-core = { path = \"../mu-core\" }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-core"));
}

#[test]
fn dev_tui_to_core_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "\n[dev-dependencies]\nmu-core = { path = \"../mu-core\" }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-core"));
}

#[test]
fn renamed_tui_to_core_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "engine = { path = \"../mu-core\", package = \"mu-core\" }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-core"));
}

#[test]
fn target_tui_to_core_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "\n[target.'cfg(unix)'.dependencies]\nmu-core = { path = \"../mu-core\" }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-core"));
}

#[test]
fn git_tui_to_core_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "mu-core = { git = \"https://example.invalid/mu.git\" }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-core"));
}

#[test]
fn local_dependency_version_fails() {
    let fixture = fixture().append("mu-tui", "tokio = \"1\"\n");
    assert_eq!(
        violations(fixture.root()),
        not_from_workspace("mu-tui", "tokio")
    );
}

#[test]
fn local_dev_dependency_version_fails() {
    let fixture = fixture().append("mu-tui", "\n[dev-dependencies]\ntokio = \"1\"\n");
    assert_eq!(
        violations(fixture.root()),
        not_from_workspace("mu-tui", "tokio")
    );
}

#[test]
fn local_target_dependency_version_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "\n[target.'cfg(unix)'.build-dependencies]\ntokio = \"1\"\n",
    );
    assert_eq!(
        violations(fixture.root()),
        not_from_workspace("mu-tui", "tokio")
    );
}

#[test]
fn renamed_local_dependency_version_fails() {
    let fixture = fixture().append(
        "mu-tui",
        "runtime = { package = \"tokio\", version = \"1\" }\n",
    );
    assert_eq!(
        violations(fixture.root()),
        not_from_workspace("mu-tui", "runtime")
    );
}

#[test]
fn dev_edge_allows_dev_dependency() {
    let fixture = fixture().append(
        "mu-core",
        "\n[dev-dependencies]\nmu-fake-server = { path = \"../mu-fake-server\" }\n",
    );
    assert_eq!(violations(fixture.root()), vec![]);
}

#[test]
fn dev_edge_refuses_normal_dependency() {
    let fixture = fixture().append(
        "mu-core",
        "mu-fake-server = { path = \"../mu-fake-server\" }\n",
    );
    assert_eq!(
        violations(fixture.root()),
        forbidden("mu-core", "mu-fake-server")
    );
}

#[test]
fn tui_to_client_fails() {
    let fixture = fixture().append("mu-tui", "mu-client = { path = \"../mu-client\" }\n");
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-client"));
}

#[test]
fn a_test_of_the_tui_names_the_client() {
    let fixture = fixture().append(
        "mu-tui",
        "\n[dev-dependencies]\nmu-client = { path = \"../mu-client\" }\nmu-proto = { path = \"../mu-proto\" }\n",
    );
    assert_eq!(violations(fixture.root()), vec![]);
}

#[test]
fn core_to_tui_fails() {
    let fixture = fixture().append("mu-core", "mu-tui = { path = \"../mu-tui\" }\n");
    assert_eq!(violations(fixture.root()), forbidden("mu-core", "mu-tui"));
}

fn forbidden_crate(from: &str, to: &str) -> Vec<Violation> {
    vec![Violation::ForbiddenCrate {
        from: from.to_owned(),
        to: to.to_owned(),
    }]
}

#[test]
fn core_to_proto_fails() {
    let fixture = fixture().append("mu-core", "mu-proto = { path = \"../mu-proto\" }\n");
    assert_eq!(violations(fixture.root()), forbidden("mu-core", "mu-proto"));
}

#[test]
fn core_to_buffa_fails() {
    let fixture = fixture().append("mu-core", "buffa = { workspace = true }\n");
    assert_eq!(
        violations(fixture.root()),
        forbidden_crate("mu-core", "buffa")
    );
}

#[test]
fn only_mu_core_names_mlua() {
    // A new table is valid at the end of each manifest.
    let names_mlua = "\n[build-dependencies]\nmlua = { workspace = true }\n";
    let core = fixture().append("mu-core", names_mlua);
    assert_eq!(violations(core.root()), vec![]);
    let others = fs::read_dir(base_fixture().join("crates"))
        .expect("the fixture has crates")
        .map(|entry| entry.expect("the entry is readable").file_name())
        .filter_map(|name| name.into_string().ok())
        .filter(|name| name != "mu-core");
    for member in others {
        let fixture = fixture().append(&member, names_mlua);
        assert_eq!(
            violations(fixture.root()),
            forbidden_crate(&member, "mlua"),
            "{member}"
        );
    }
}

#[test]
fn tui_to_connectrpc_fails() {
    let fixture = fixture().append("mu-tui", "connectrpc = { workspace = true }\n");
    assert_eq!(
        violations(fixture.root()),
        forbidden_crate("mu-tui", "connectrpc")
    );
}

#[test]
fn client_to_rustls_fails() {
    let fixture = fixture()
        .replace_in_file(
            Path::new("Cargo.toml"),
            "tokio = \"1\"\n",
            "tokio = \"1\"\nrustls = \"0.23\"\n",
        )
        .append("mu-client", "rustls = { workspace = true }\n");
    assert_eq!(
        violations(fixture.root()),
        forbidden_crate("mu-client", "rustls")
    );
}

#[test]
fn client_to_core_fails() {
    let fixture = fixture().append("mu-client", "mu-core = { path = \"../mu-core\" }\n");
    assert_eq!(
        violations(fixture.root()),
        forbidden("mu-client", "mu-core")
    );
}

#[test]
fn model_to_tui_fails() {
    let fixture = fixture().append("mu-model", "mu-tui = { path = \"../mu-tui\" }\n");
    assert_eq!(violations(fixture.root()), forbidden("mu-model", "mu-tui"));
}

#[test]
fn model_to_ratatui_fails() {
    let fixture = fixture()
        .replace_in_file(
            Path::new("Cargo.toml"),
            "tokio = \"1\"\n",
            "tokio = \"1\"\nratatui = \"0.30\"\n",
        )
        .append("mu-model", "ratatui = { workspace = true }\n");
    assert_eq!(
        violations(fixture.root()),
        forbidden_crate("mu-model", "ratatui")
    );
}

#[test]
fn tui_to_server_fails() {
    let fixture = fixture().append("mu-tui", "mu-server = { path = \"../mu-server\" }\n");
    assert_eq!(violations(fixture.root()), forbidden("mu-tui", "mu-server"));
}

#[test]
fn proto_dependency_fails() {
    let fixture = fixture().append(
        "mu-proto",
        "\n[dependencies]\nmu-core = { path = \"../mu-core\" }\n",
    );
    assert_eq!(violations(fixture.root()), forbidden("mu-proto", "mu-core"));
}

/// The fixture with `text` as the library of `mu-core`.
fn with_core_source(text: &str) -> TreeCopy {
    fixture().append_file(Path::new("crates/mu-core/src/lib.rs"), text)
}

#[test]
fn spike_link_fails() {
    let cases = [
        (
            "spikes/telnet/data.txt",
            "spikes/telnet/data.txt",
            "crates/mu-core/data.txt",
        ),
        (
            "spikes/telnet/transcripts/a.txt",
            "spikes/telnet/transcripts",
            "crates/mu-core/transcripts",
        ),
    ];
    for (file, target, link) in cases {
        let copy = fixture().append_file(Path::new(file), "x");
        std::os::unix::fs::symlink(copy.root().join(target), copy.root().join(link)).unwrap();
        assert_eq!(
            violations(copy.root()),
            vec![Violation::SpikeLink {
                file: link.to_owned(),
            }],
            "{target}"
        );
    }
}

#[test]
fn link_outside_spikes_passes() {
    let copy = fixture().append_file(Path::new("data/x.txt"), "x");
    std::os::unix::fs::symlink(
        copy.root().join("data/x.txt"),
        copy.root().join("crates/mu-core/x.txt"),
    )
    .unwrap();
    assert_eq!(violations(copy.root()), vec![]);
}

#[test]
fn spike_include_fails() {
    let failing = [
        "const A: &str = include!(\"../../spikes/x.rs\");",
        "const A: &str = include_str!(\"../../spikes/x.txt\");",
        "const A: &[u8] = include_bytes!(\"../../spikes/x.bin\");",
        "#[path = \"../../spikes/x.rs\"]\nmod x;",
        "#[cfg_attr(all(), path = \"../../spikes/x.rs\")]\nmod x;",
        "#[cfg_attr(all(), cfg_attr(all(), path = \"../../spikes/x.rs\"))]\nmod x;",
        "#[cfg_attr(feature = \"a\", path = \"spikes/x.rs\")]\nmod x;",
        "mod x {\n    #![path = \"../../spikes\"]\n}",
        "const A: &str = include_str! (\"../../spikes/x.txt\");",
        "const A: &str = include_str!(\n    \"../../spikes/x.txt\"\n);",
        "const A: &str = include_str!(concat!(\"../../spi\", \"kes/x\"));",
        "#[path = \"../../spikes\"]\nmod x {}",
        "fn f() { assert_eq!(include_str!(\"../../spikes/x\"), \"\"); }",
        "const A: &str = include_str!(r#\"../../spikes/x\"#);",
        "#[path = r\"../../spikes/x.rs\"]\nmod x;",
        "const A: &str = include_str!(\"../../\\x73pikes/x\");",
        "const A: &str = r#include_str!(\"../../spikes/x\");",
        "const A: &str = include_str!(concat!(\"../../spike\", 's', \"/x\"));",
        "const A: &str = include_str!(concat!(\"../../\", stringify!(spikes), \"/x\"));",
        "const A: &str = include_str!(concat!(\"../../\", r#stringify!(spikes), \"/x\"));",
        "#[r#path = \"../../spikes/x.rs\"]\nmod x;",
    ];
    for text in failing {
        assert_eq!(
            violations(with_core_source(text).root()),
            vec![Violation::SpikeInclude {
                file: "crates/mu-core/src/lib.rs".to_owned(),
            }],
            "{text:?} breaks the rule"
        );
    }

    let passing = [
        "const A: &str = \"spikes/\";",
        "const A: &str = include_str!(\"data.txt\");\nconst B: &str = \"spikes/\";",
        "const A: &str = include_str!(\"../data/x.txt\");",
        "const A: &str = include_str!(\"../oldspikes/x.txt\");",
    ];
    for text in passing {
        assert_eq!(
            violations(with_core_source(text).root()),
            vec![],
            "{text:?} passes"
        );
    }

    assert_eq!(
        violations(with_core_source("const A: &str = \"open;").root()),
        vec![Violation::Untokenized {
            file: "crates/mu-core/src/lib.rs".to_owned(),
        }]
    );
}

#[test]
fn spike_dependency_fails() {
    let fixture = fixture()
        .add_crate("spikes/probe", "probe")
        .append("mu-core", "probe = { path = \"../../spikes/probe\" }\n");
    assert_eq!(
        violations(fixture.root()),
        vec![Violation::SpikeDependency {
            from: "mu-core".to_owned(),
            to: "probe".to_owned(),
        }]
    );
}

#[test]
fn spike_named_like_member_fails() {
    let fixture = fixture()
        .add_crate("spikes/mu-core", "mu-core")
        .append("mu-tui", "mu-core = { path = \"../../spikes/mu-core\" }\n");
    assert_eq!(
        violations(fixture.root()),
        vec![Violation::SpikeDependency {
            from: "mu-tui".to_owned(),
            to: "mu-core".to_owned(),
        }]
    );
}

#[test]
fn outside_path_dependency_fails() {
    let fixture = fixture()
        .add_crate("outside/helper", "helper")
        .append("mu-core", "helper = { path = \"../../outside/helper\" }\n");
    assert_eq!(
        violations(fixture.root()),
        vec![Violation::OutsidePathDependency {
            from: "mu-core".to_owned(),
            to: "helper".to_owned(),
        }]
    );
}

#[test]
fn unlisted_member_fails() {
    let fixture = fixture().add_crate("crates/mu-extra", "mu-extra");
    assert_eq!(
        violations(fixture.root()),
        vec![Violation::UnlistedMember {
            member: "mu-extra".to_owned(),
        }]
    );
}

#[test]
fn missing_license_fails() {
    let fixture = fixture().replace("mu-core", "license.workspace = true\n", "");
    assert_eq!(
        violations(fixture.root()),
        vec![Violation::License {
            member: "mu-core".to_owned(),
            found: None,
        }]
    );
}

#[test]
fn wrong_license_fails() {
    let fixture = fixture().replace(
        "mu-core",
        "license.workspace = true\n",
        "license = \"MIT\"\n",
    );
    assert_eq!(
        violations(fixture.root()),
        vec![Violation::License {
            member: "mu-core".to_owned(),
            found: Some("MIT".to_owned()),
        }]
    );
}

#[test]
fn missing_lints_fails() {
    let fixture = fixture().replace("mu-core", "[lints]\nworkspace = true\n", "");
    assert_eq!(
        violations(fixture.root()),
        not_inherited("mu-core", "lints")
    );
}

#[test]
fn local_lints_fail() {
    let fixture = fixture().replace(
        "mu-core",
        "[lints]\nworkspace = true\n",
        "[lints.rust]\nunsafe_code = \"forbid\"\n",
    );
    assert_eq!(
        violations(fixture.root()),
        not_inherited("mu-core", "lints")
    );
}

#[test]
fn missing_rust_version_fails() {
    let fixture = fixture().replace("mu-core", "rust-version.workspace = true\n", "");
    assert_eq!(
        violations(fixture.root()),
        not_inherited("mu-core", "rust-version")
    );
}

#[test]
fn local_rust_version_fails() {
    let fixture = fixture().replace(
        "mu-core",
        "rust-version.workspace = true\n",
        "rust-version = \"1.90\"\n",
    );
    assert_eq!(
        violations(fixture.root()),
        not_inherited("mu-core", "rust-version")
    );
}

#[test]
fn missing_publish_fails() {
    let fixture = fixture().replace("mu-core", "publish.workspace = true\n", "");
    assert_eq!(
        violations(fixture.root()),
        not_inherited("mu-core", "publish")
    );
}

#[test]
fn local_publish_fails() {
    let fixture = fixture().replace("mu-core", "publish.workspace = true\n", "publish = false\n");
    assert_eq!(
        violations(fixture.root()),
        not_inherited("mu-core", "publish")
    );
}

#[test]
fn publishable_workspace_fails() {
    // Cargo itself refuses a workspace with no `publish`, because each member inherits it.
    for publish in ["publish = true\n", "publish = [\"crates-io\"]\n"] {
        let fixture =
            fixture().replace_in_file(Path::new("Cargo.toml"), "publish = false\n", publish);
        assert_eq!(
            violations(fixture.root()),
            vec![Violation::PublishableWorkspace],
            "with {publish:?}"
        );
    }
}

/// One package of a resolved dependency graph.
struct Resolved {
    id: String,
    name: String,
    edges: Vec<Edge>,
    /// The optional dependencies that the resolved features of the package turn on.
    enabled: HashSet<String>,
}

/// One edge of the resolved graph.
struct Edge {
    to: String,
    kinds: Vec<DependencyKind>,
    /// The key of an optional dependency in the manifest of the package.
    optional: Option<String>,
}

impl Edge {
    /// A dev edge never goes into the binary. An optional dependency goes in
    /// only when a feature turns it on: `cargo metadata` also lists one that
    /// only a weak feature such as `ring?/alloc` names.
    fn links(&self, from: &Resolved) -> bool {
        self.kinds
            .iter()
            .any(|kind| *kind != DependencyKind::Development)
            && self
                .optional
                .as_ref()
                .is_none_or(|key| from.enabled.contains(key))
    }
}

/// The resolved graph of the workspace of `manifest`, with every dependency.
fn resolved_graph(manifest: &Path) -> Vec<Resolved> {
    let metadata = cargo_metadata::MetadataCommand::new()
        .manifest_path(manifest)
        .other_options(vec!["--locked".to_owned()])
        .exec()
        .expect("cargo metadata resolves the workspace");
    let resolve = metadata
        .resolve
        .as_ref()
        .expect("cargo metadata gives the resolve");
    resolve
        .nodes
        .iter()
        .map(|node| {
            let package = &metadata[&node.id];
            let edges = node
                .deps
                .iter()
                .map(|dep| Edge {
                    to: dep.pkg.repr.clone(),
                    kinds: dep.dep_kinds.iter().map(|info| info.kind).collect(),
                    optional: optional_key(package, &metadata[&dep.pkg].name),
                })
                .collect();
            Resolved {
                id: node.id.repr.clone(),
                name: package.name.to_string(),
                edges,
                enabled: enabled_dependencies(package, &node.features),
            }
        })
        .collect()
}

/// The manifest key of the dependency `name` of `package`, when every linked
/// declaration of it is optional.
fn optional_key(package: &cargo_metadata::Package, name: &str) -> Option<String> {
    let mut linked = package
        .dependencies
        .iter()
        .filter(|dependency| {
            dependency.name == name && dependency.kind != DependencyKind::Development
        })
        .peekable();
    let first = linked.peek()?;
    let key = first.rename.clone().unwrap_or_else(|| first.name.clone());
    linked.all(|dependency| dependency.optional).then_some(key)
}

/// The optional dependencies that the active `features` of `package` turn on.
fn enabled_dependencies(
    package: &cargo_metadata::Package,
    features: &[cargo_metadata::FeatureName],
) -> HashSet<String> {
    let mut enabled = HashSet::new();
    for feature in features {
        let feature = feature.to_string();
        let Some(entries) = package.features.get(&feature) else {
            // A feature with no entry of its own is the implicit feature of an optional dependency.
            enabled.insert(feature);
            continue;
        };
        for entry in entries {
            if let Some(key) = entry.strip_prefix("dep:") {
                enabled.insert(key.to_owned());
            } else if let Some((key, _)) = entry.split_once('/')
                && !key.ends_with('?')
            {
                enabled.insert(key.to_owned());
            }
        }
    }
    enabled
}

/// Whether the package `from` reaches a package named `to` through the edges
/// that go into the binary.
fn links(graph: &[Resolved], from: &str, to: &str) -> bool {
    let by_id: HashMap<&str, &Resolved> = graph
        .iter()
        .map(|package| (package.id.as_str(), package))
        .collect();
    let mut seen = HashSet::new();
    let mut stack: Vec<&Resolved> = graph
        .iter()
        .filter(|package| package.name == from)
        .collect();
    while let Some(package) = stack.pop() {
        if !seen.insert(package.id.as_str()) {
            continue;
        }
        if package.name == to {
            return true;
        }
        let linked = package.edges.iter().filter(|edge| edge.links(package));
        stack.extend(linked.filter_map(|edge| by_id.get(edge.to.as_str()).copied()));
    }
    false
}

/// A graph of packages whose id is their name, with no optional dependency.
fn graph(edges: &[(&str, &[(&str, DependencyKind)])]) -> Vec<Resolved> {
    edges
        .iter()
        .map(|(name, deps)| Resolved {
            id: (*name).to_owned(),
            name: (*name).to_owned(),
            edges: deps
                .iter()
                .map(|(to, kind)| Edge {
                    to: (*to).to_owned(),
                    kinds: vec![*kind],
                    optional: None,
                })
                .collect(),
            enabled: HashSet::new(),
        })
        .collect()
}

#[test]
fn mu_links_no_ring() {
    let graph = resolved_graph(&support::repo_root().join("Cargo.toml"));
    assert!(!links(&graph, "mu-cli", "ring"));
}

/// The crates that draw on a terminal or read its keys, and the generator of a binding. Each client
/// draws with its own crates, and a binding is a crate of its own, so `mu-model` links none of them.
const CRATES_OF_A_CLIENT: &[&str] = &[
    "crossterm",
    "ratatui",
    "ratatui-core",
    "ratatui-textarea",
    "termina",
    "uniffi",
];

#[test]
fn mu_model_links_no_terminal() {
    let graph = resolved_graph(&support::repo_root().join("Cargo.toml"));
    let linked: Vec<&str> = CRATES_OF_A_CLIENT
        .iter()
        .copied()
        .filter(|library| links(&graph, "mu-model", library))
        .collect();
    assert_eq!(linked, Vec::<&str>::new());
}

/// The libraries of a network transport. A network transport is a crate of its own, so
/// `mu-client` links none of them.
const NETWORK_TRANSPORTS: &[&str] = &[
    "rustls",
    "tokio-rustls",
    "hyper-rustls",
    "native-tls",
    "iroh",
];

#[test]
fn mu_client_links_no_network_transport() {
    let graph = resolved_graph(&support::repo_root().join("Cargo.toml"));
    let linked: Vec<&str> = NETWORK_TRANSPORTS
        .iter()
        .copied()
        .filter(|library| links(&graph, "mu-client", library))
        .collect();
    assert_eq!(linked, Vec::<&str>::new());
}

#[test]
fn tls_through_another_crate_is_a_link() {
    let graph = graph(&[
        ("mu-client", &[("connectrpc", DependencyKind::Normal)]),
        ("connectrpc", &[("rustls", DependencyKind::Normal)]),
        ("rustls", &[]),
    ]);
    assert!(links(&graph, "mu-client", "rustls"));
}

#[test]
fn ring_through_a_dev_edge_passes() {
    let graph = graph(&[
        ("mu-cli", &[("rcgen", DependencyKind::Development)]),
        ("rcgen", &[("ring", DependencyKind::Normal)]),
        ("ring", &[]),
    ]);
    assert!(!links(&graph, "mu-cli", "ring"));
}

#[test]
fn ring_through_a_normal_edge_fails() {
    let graph = graph(&[
        ("mu-cli", &[("mu-fake-server", DependencyKind::Normal)]),
        (
            "mu-fake-server",
            &[("tokio-rustls", DependencyKind::Normal)],
        ),
        ("tokio-rustls", &[("ring", DependencyKind::Build)]),
        ("ring", &[]),
    ]);
    assert!(links(&graph, "mu-cli", "ring"));
}

#[test]
fn ring_that_no_feature_turns_on_passes() {
    let mut graph = graph(&[
        ("mu-cli", &[("rustls-webpki", DependencyKind::Normal)]),
        ("rustls-webpki", &[("ring", DependencyKind::Normal)]),
        ("ring", &[]),
    ]);
    graph[1].edges[0].optional = Some("ring".to_owned());
    assert!(!links(&graph, "mu-cli", "ring"));
    graph[1].enabled.insert("ring".to_owned());
    assert!(links(&graph, "mu-cli", "ring"));
}
