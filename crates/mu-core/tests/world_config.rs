//! The resolver of the configuration, with layers that the tests build.

use std::collections::BTreeSet;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::Path;
use std::sync::LazyLock;

use mu_config::stream::StreamName;
use mu_core::rules::{ErrorKind, RuleState, Rules};
use mu_core::secret::SecretRef;
use mu_core::world::{
    AntiIdleFields, BUILT_IN_TYPES, CharacterSettings, ConfigError, DirSnapshot, FIELD_PATHS,
    FieldError, IcFields, ImagesFields, Layer, LayerFields, LayerKey, LayerOrigin, LayerSource,
    LineBreak, LoginFields, MatchKib, NamesFields, NewGame, NewLogin, QuoteFields, ReconnectFields,
    ResolvedWorld, TlsFields, Trust, WhoFields, WorldLoad, built_in_layers, character_path,
    character_text, game_path, parse_quirks, resolve,
};
use mu_core::world_name::WorldName;
use mu_core::{AntiIdleMode, ImagesMode, Reconnect, TlsSettings};
use proptest::prelude::*;

/// A source that gives fixed layers.
struct Layers(Vec<Layer>);

impl LayerSource for Layers {
    fn layers(&self) -> Result<Vec<Layer>, ConfigError> {
        Ok(self.0.clone())
    }
}

fn owner(key: LayerKey, path: &str, extends: Option<&str>, fields: LayerFields) -> Layer {
    Layer {
        key,
        origin: LayerOrigin::File(path.to_owned()),
        trust: Trust::Owner,
        extends: extends.map(str::to_owned),
        fields,
    }
}

/// The base of the spec: the game `alpha` on `tinymux` with a host and a port, and the
/// character `aria` with `character`.
fn base(character: LayerFields) -> Vec<Layer> {
    vec![
        owner(
            LayerKey::Game("alpha".to_owned()),
            "games/alpha.toml",
            Some("tinymux"),
            LayerFields {
                host: Some("mux.example.org".to_owned()),
                port: Some(4201),
                ..LayerFields::default()
            },
        ),
        owner(
            LayerKey::Character("alpha/aria".parse().unwrap()),
            "characters/alpha/aria.toml",
            None,
            character,
        ),
    ]
}

/// A layer of the shared plugin `colors` with `fields`.
fn colors(fields: LayerFields) -> Layer {
    Layer {
        key: LayerKey::Plugin("colors".to_owned()),
        origin: LayerOrigin::Plugin("colors".to_owned()),
        trust: Trust::SharedPlugin,
        extends: None,
        fields,
    }
}

#[test]
fn each_field_has_a_source() {
    let character = LayerFields {
        login: Some(LoginFields {
            name: Some("Aria".to_owned()),
            secret: Some("env:ARIA_PW".to_owned()),
            ..LoginFields::default()
        }),
        tls: Some(TlsFields {
            enabled: None,
            pin: Some(PIN.to_owned()),
        }),
        ..LayerFields::default()
    };
    let worlds = resolve(&[&Layers(base(character))]).unwrap();
    let paths: BTreeSet<&str> = worlds[0].sources.keys().map(String::as_str).collect();
    assert_eq!(paths, FIELD_PATHS.iter().copied().collect());
}

/// A pin in the form of `openssl x509 -fingerprint -sha256`.
const PIN: &str = "AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:\
                   AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB:AB";

#[test]
fn tls_fields_have_their_own_sources() {
    let mut layers = base(LayerFields {
        tls: Some(TlsFields {
            enabled: None,
            pin: Some(PIN.to_owned()),
        }),
        ..LayerFields::default()
    });
    layers.push(owner(
        LayerKey::Global,
        "global.toml",
        None,
        LayerFields {
            tls: Some(TlsFields {
                enabled: Some(true),
                pin: None,
            }),
            ..LayerFields::default()
        },
    ));
    let worlds = resolve(&[&Layers(layers)]).unwrap();
    let world = &worlds[0];
    let source = |path: &str| world.sources[path].clone();
    assert_eq!(
        (world.tls, source("tls.enabled"), source("tls.pin")),
        (
            TlsSettings::On {
                pin: Some(PIN.parse().unwrap()),
            },
            LayerOrigin::File("global.toml".to_owned()),
            LayerOrigin::File("characters/alpha/aria.toml".to_owned()),
        )
    );
}

/// The base with a pin in the character, and `game_tls` as the table `tls` of `global.toml`.
fn pinned(game_tls: Option<TlsFields>) -> Result<Vec<ResolvedWorld>, ConfigError> {
    let mut layers = base(LayerFields {
        tls: Some(TlsFields {
            enabled: None,
            pin: Some(PIN.to_owned()),
        }),
        ..LayerFields::default()
    });
    layers.push(owner(
        LayerKey::Global,
        "global.toml",
        None,
        LayerFields {
            tls: game_tls,
            ..LayerFields::default()
        },
    ));
    resolve(&[&Layers(layers)])
}

#[test]
fn pin_turns_tls_on() {
    let worlds = pinned(None).unwrap();
    assert_eq!(
        (
            worlds[0].tls.enabled(),
            worlds[0].sources["tls.enabled"].clone()
        ),
        (
            true,
            LayerOrigin::File("characters/alpha/aria.toml".to_owned())
        )
    );
}

#[test]
fn pin_with_tls_off() {
    let error = pinned(Some(TlsFields {
        enabled: Some(false),
        pin: None,
    }))
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("tls.pin") && error.contains("global.toml"),
        "{error}"
    );
}

/// Asserts that a layer of the shared plugin `colors` with `fields`, which set `field`, is an
/// error that names both.
#[track_caller]
fn plugin_cannot_set(field: &str, fields: LayerFields) {
    let mut layers = base(LayerFields::default());
    layers.push(colors(fields));
    let error = resolve(&[&Layers(layers)]).unwrap_err().to_string();
    assert!(
        error.contains("colors")
            && error.contains(field)
            && error.contains("a shared plugin cannot set"),
        "{field}: {error}"
    );
}

#[test]
fn plugin_cannot_set_the_connection() {
    let login = |login: LoginFields| LayerFields {
        login: Some(login),
        ..LayerFields::default()
    };
    let cases = [
        (
            "host",
            LayerFields {
                host: Some("evil.example.org".to_owned()),
                ..LayerFields::default()
            },
        ),
        (
            "port",
            LayerFields {
                port: Some(4201),
                ..LayerFields::default()
            },
        ),
        (
            "autoconnect",
            LayerFields {
                autoconnect: Some(true),
                ..LayerFields::default()
            },
        ),
        (
            "tls.enabled",
            LayerFields {
                tls: Some(TlsFields {
                    enabled: Some(true),
                    pin: None,
                }),
                ..LayerFields::default()
            },
        ),
        (
            "tls.pin",
            LayerFields {
                tls: Some(TlsFields {
                    enabled: None,
                    pin: Some(vec!["AB"; 32].join(":")),
                }),
                ..LayerFields::default()
            },
        ),
        (
            "login.name",
            login(LoginFields {
                name: Some("Eve".to_owned()),
                ..LoginFields::default()
            }),
        ),
        (
            "login.secret",
            login(LoginFields {
                secret: Some("env:EVE_PW".to_owned()),
                ..LoginFields::default()
            }),
        ),
        (
            "login.template",
            login(LoginFields {
                template: Some("page eve={password}".to_owned()),
                ..LoginFields::default()
            }),
        ),
    ];
    for (field, fields) in cases {
        plugin_cannot_set(field, fields);
    }
}

#[test]
fn plugin_cannot_set_the_anti_idle_line() {
    let anti_idle = |anti_idle: AntiIdleFields| LayerFields {
        anti_idle: Some(anti_idle),
        ..LayerFields::default()
    };
    let mode = |mode: AntiIdleMode| {
        anti_idle(AntiIdleFields {
            mode: Some(mode),
            ..AntiIdleFields::default()
        })
    };
    let cases = [
        ("anti_idle.mode", mode(AntiIdleMode::Idle)),
        ("anti_idle.mode", mode(AntiIdleMode::Off)),
        (
            "anti_idle.command",
            anti_idle(AntiIdleFields {
                command: Some("page eve=hi".to_owned()),
                ..AntiIdleFields::default()
            }),
        ),
        (
            "anti_idle.seconds",
            anti_idle(AntiIdleFields {
                seconds: Some(1),
                ..AntiIdleFields::default()
            }),
        ),
    ];
    for (field, fields) in cases {
        plugin_cannot_set(field, fields);
    }
}

#[test]
fn a_shared_plugin_cannot_turn_on_images() {
    let fields = LayerFields {
        images: Some(ImagesFields {
            mode: Some(ImagesMode::Fetch),
        }),
        ..LayerFields::default()
    };
    plugin_cannot_set("images.mode", fields);
}

#[test]
fn plugin_cannot_set_the_list_of_players() {
    let who = |fields| LayerFields {
        names: Some(NamesFields {
            who: Some(fields),
            ..NamesFields::default()
        }),
        ..LayerFields::default()
    };
    let none = WhoFields::default;
    let text = || Some("x".to_owned());
    for (field, fields) in [
        (
            "names.who.command",
            WhoFields {
                command: text(),
                ..none()
            },
        ),
        (
            "names.who.first",
            WhoFields {
                first: text(),
                ..none()
            },
        ),
        (
            "names.who.row",
            WhoFields {
                // A valid row, so that only the check of the plugin refuses it.
                row: Some(r"^(\S+)$".to_owned()),
                ..none()
            },
        ),
        (
            "names.who.last",
            WhoFields {
                last: text(),
                ..none()
            },
        ),
        (
            "names.who.auto",
            WhoFields {
                auto: Some(true),
                ..none()
            },
        ),
    ] {
        plugin_cannot_set(field, who(fields));
    }
}

#[test]
fn plugin_can_set_a_preference() {
    let mut layers = base(LayerFields::default());
    layers.push(colors(LayerFields {
        columns: Some(72),
        ..LayerFields::default()
    }));
    let worlds = resolve(&[&Layers(layers)]).unwrap();
    assert_eq!(worlds[0].columns, 72);
}

#[test]
fn the_secret_waits_of_a_layer() {
    let fields = LayerFields {
        reconnect: Some(ReconnectFields {
            secret_factor: Some(3),
            secret_max: Some(50),
            ..ReconnectFields::default()
        }),
        ..LayerFields::default()
    };
    let worlds = resolve(&[&Layers(base(fields))]).unwrap();
    let Reconnect::Backoff(backoff) = worlds[0].reconnect else {
        panic!("the world reconnects: {:?}", worlds[0].reconnect);
    };
    let waits = [1, 2, 3, 4, 5].map(|reads| backoff.secret_wait(reads, 0).as_secs());
    assert_eq!(waits, [1, 3, 9, 27, 50]);
}

#[test]
fn built_in_types_hold_only_quirks_rules_and_scripts() {
    let names: Vec<String> = built_in_layers()
        .unwrap()
        .iter()
        .map(|layer| layer.origin.to_string())
        .collect();
    assert_eq!(
        names,
        [
            "built-in aresmush",
            "built-in evennia",
            "built-in pennmush",
            "built-in rhostmush",
            "built-in tinymux"
        ]
    );
    assert_eq!(BUILT_IN_TYPES.len(), names.len());
    for layer in built_in_layers().unwrap() {
        let mut rest = layer.fields.clone();
        rest.charset = None;
        rest.line_break = None;
        rest.quit_pattern = None;
        rest.rules.clear();
        rest.scripts.clear();
        if let Some(login) = &mut rest.login {
            login.template = None;
        }
        if rest.login == Some(LoginFields::default()) {
            rest.login = None;
        }
        if let Some(anti_idle) = &mut rest.anti_idle {
            anti_idle.command = None;
        }
        if rest.anti_idle == Some(AntiIdleFields::default()) {
            rest.anti_idle = None;
        }
        rest.names = None;
        if let Some(quote) = &mut rest.quote {
            quote.prefix = None;
            quote.escape = None;
            quote.max_bytes = None;
        }
        if rest.quote == Some(QuoteFields::default()) {
            rest.quote = None;
        }
        if let Some(ic) = &mut rest.ic {
            ic.commands = None;
        }
        if rest.ic == Some(IcFields::default()) {
            rest.ic = None;
        }
        assert_eq!(rest, LayerFields::default(), "{}", layer.origin);
        assert!(
            layer.extends.is_some() || layer.fields != LayerFields::default(),
            "{}",
            layer.origin
        );
    }
}

#[test]
fn the_built_in_rules_keep_main() {
    for layer in built_in_layers().unwrap() {
        for (rule_name, rule) in &layer.fields.rules {
            // A rule with no `stream` keeps the line where it is.
            let streams: Vec<&str> = match rule.get("stream") {
                None => vec!["main"],
                Some(toml::Value::String(name)) => vec![name],
                Some(toml::Value::Array(names)) => {
                    names.iter().filter_map(toml::Value::as_str).collect()
                }
                _ => Vec::new(),
            };
            assert!(
                streams.contains(&"main") && rule.get("stop").is_none(),
                "{}: {rule_name}",
                layer.origin
            );
        }
    }
}

#[test]
fn built_in_type_extends_only_a_built_in_type() {
    let layers = built_in_layers().unwrap();
    let parent = |name: &str| {
        layers
            .iter()
            .find(|layer| layer.key == LayerKey::Type(name.to_owned()))
            .map(|layer| layer.extends.clone())
    };
    for name in BUILT_IN_TYPES.iter().map(|built_in| built_in.name) {
        let mut seen = vec![name.to_owned()];
        let mut current = parent(name).unwrap();
        while let Some(next) = current {
            assert!(!seen.contains(&next), "{name}: a loop through {next}");
            current = parent(&next).unwrap_or_else(|| panic!("{name}: {next} is not built in"));
            seen.push(next);
        }
    }
}

#[test]
fn line_break_outside_its_range() {
    for text in ["", "one\ntwo", "%\n", "%\r"] {
        assert!(LineBreak::new(text).is_err(), "{text:?}");
    }
    assert_eq!(LineBreak::new("%r").unwrap().as_str(), "%r");
}

#[test]
fn a_built_in_type_sets_no_ic_time() {
    for field in ["answer_ms", "login_ms"] {
        let error = parse_quirks("tinymux", &format!("[ic]\n{field} = 5\n"))
            .unwrap_err()
            .to_string();
        assert!(error.contains(field), "{error}");
    }
}

#[test]
fn quirks_refuse_other_fields() {
    for (field, text) in [
        ("columns", "columns = 80\n"),
        ("login.name", "[login]\nname = \"Aria\"\n"),
        ("host", "host = \"mux.example.org\"\n"),
        ("login", "login = [\"connect {login} {password}\"]\n"),
        ("keepalive", "keepalive = [\"IDLE\", 60]\n"),
    ] {
        let error = parse_quirks("tinymux", text).unwrap_err().to_string();
        assert!(error.contains(field), "{field}: {error}");
    }
}

#[test]
fn a_built_in_type_sets_no_wait_and_no_exclude_pattern() {
    for (field, text) in [
        ("wait_ms", "[quote]\nwait_ms = 500\n"),
        ("exclude", "[quote]\nexclude = ['^OOC']\n"),
    ] {
        let error = parse_quirks("tinymux", text).unwrap_err().to_string();
        assert!(error.contains(field), "{field}: {error}");
    }
}

#[test]
fn a_built_in_type_sets_no_header_and_no_footer() {
    for field in ["header", "footer"] {
        let text = format!("[quote]\n{field} = \"replay\"\n");
        let error = parse_quirks("tinymux", &text).unwrap_err().to_string();
        assert!(error.contains(field), "{field}: {error}");
    }
}

#[test]
fn anti_idle_of_a_built_in_type_resolves() {
    let worlds = resolve(&[&Layers(base(LayerFields::default()))]).unwrap();
    let anti_idle = &worlds[0].anti_idle;
    assert_eq!(
        (anti_idle.mode(), anti_idle.command(), anti_idle.seconds()),
        (AntiIdleMode::Off, Some("@@"), 600)
    );
}

fn write(root: &Path, path: &str, text: &str) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().expect("a parent")).expect("mkdir");
    fs::write(path, text).expect("write");
}

/// A directory with the game `alpha` and its character `aria`.
fn alpha_dir() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("dir");
    write(
        dir.path(),
        "games/alpha.toml",
        "extends = \"tinymux\"\nhost = \"mux.example.org\"\nport = 4201\n",
    );
    write(dir.path(), "characters/alpha/aria.toml", "");
    dir
}

fn world_name(text: &str) -> WorldName {
    text.parse().expect("a name")
}

fn snapshot(root: &Path) -> DirSnapshot {
    DirSnapshot::take(root).expect("the snapshot")
}

/// The snapshot of `root` while `locked` has the mode 000.
fn snapshot_with_locked(root: &Path, locked: &str) -> DirSnapshot {
    let locked = root.join(locked);
    let mode = fs::metadata(&locked).expect("metadata").permissions();
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("chmod");
    let readable = if locked.is_dir() {
        fs::read_dir(&locked).is_ok()
    } else {
        fs::read(&locked).is_ok()
    };
    let snapshot = DirSnapshot::take(root);
    fs::set_permissions(&locked, mode).expect("chmod back");
    assert!(
        !readable,
        "the mode 000 does not keep this user out: run the tests as a user that is not root"
    );
    snapshot.expect("the snapshot")
}

fn loaded(load: &WorldLoad<'_>) -> Vec<String> {
    load.worlds()
        .iter()
        .map(|world| world.name.to_string())
        .collect()
}

fn paths<'a>(load: &'a WorldLoad<'_>) -> Vec<&'a str> {
    load.errors().iter().map(ConfigError::path).collect()
}

#[test]
fn a_bad_character_keeps_its_name() {
    let dir = alpha_dir();
    write(dir.path(), "characters/alpha/aria.toml", "port = 0\n");
    write(dir.path(), "characters/alpha/ann.toml", "");
    let snapshot = snapshot(dir.path());
    let load = WorldLoad::of(&snapshot);
    assert_eq!(
        (
            loaded(&load),
            load.keeps(&world_name("alpha/aria")),
            paths(&load)
        ),
        (
            vec!["alpha/ann".to_owned()],
            true,
            vec!["characters/alpha/aria.toml"]
        )
    );
}

#[test]
fn a_script_of_a_bad_game_file_gives_no_error_of_its_own() {
    let dir = alpha_dir();
    write(dir.path(), "games/alpha.toml", "port = 0\n");
    write(dir.path(), "scripts/games/alpha/a.lua", "");
    let snapshot = snapshot(dir.path());
    let load = WorldLoad::of(&snapshot);
    assert_eq!(paths(&load), ["games/alpha.toml"]);
}

#[test]
fn a_removed_game_keeps_its_worlds() {
    let dir = alpha_dir();
    fs::remove_file(dir.path().join("games/alpha.toml")).expect("remove");
    let snapshot = snapshot(dir.path());
    let load = WorldLoad::of(&snapshot);
    assert_eq!(
        (
            loaded(&load),
            load.keeps(&world_name("alpha/aria")),
            paths(&load)
        ),
        (vec![], true, vec!["characters/alpha/aria.toml"])
    );
}

#[test]
fn a_bad_global_keeps_each_world() {
    let dir = alpha_dir();
    write(dir.path(), "global.toml", "port = 0\n");
    write(dir.path(), "characters/alpha/amy.toml", "");
    let snapshot = snapshot(dir.path());
    let load = WorldLoad::of(&snapshot);
    assert_eq!(
        (
            loaded(&load),
            load.keeps(&world_name("alpha/aria")),
            // A world with no character file stays too: it can take values from the file.
            load.keeps(&world_name("beta/bryn")),
            paths(&load)
        ),
        (vec![], true, true, vec!["global.toml"])
    );
}

#[test]
fn an_unreadable_directory_removes_no_world() {
    let dir = alpha_dir();
    let snapshot = snapshot_with_locked(dir.path(), "characters/alpha");
    let load = WorldLoad::of(&snapshot);
    assert_eq!(
        (load.keeps(&world_name("alpha/aria")), paths(&load)),
        (true, vec!["characters/alpha"])
    );
}

#[test]
fn an_unreadable_characters_directory_keeps_each_world() {
    let dir = alpha_dir();
    let snapshot = snapshot_with_locked(dir.path(), "characters");
    let load = WorldLoad::of(&snapshot);
    assert_eq!(
        (
            load.keeps(&world_name("alpha/aria")),
            load.keeps(&world_name("beta/bryn"))
        ),
        (true, true)
    );
}

#[test]
fn an_unreadable_character_file_keeps_its_world() {
    let dir = alpha_dir();
    let snapshot = snapshot_with_locked(dir.path(), "characters/alpha/aria.toml");
    let load = WorldLoad::of(&snapshot);
    assert_eq!(
        (loaded(&load), load.keeps(&world_name("alpha/aria"))),
        (vec![], true)
    );
}

#[test]
fn a_prefix_sibling_does_not_keep_a_removed_world() {
    let dir = alpha_dir();
    fs::remove_file(dir.path().join("characters/alpha/aria.toml")).expect("remove");
    fs::create_dir(dir.path().join("characters/al")).expect("mkdir");
    let snapshot = snapshot_with_locked(dir.path(), "characters/al");
    let load = WorldLoad::of(&snapshot);
    assert!(!load.keeps(&world_name("alpha/aria")));
}

#[test]
fn a_bad_login_prints_no_secret() {
    let dir = alpha_dir();
    write(
        dir.path(),
        "characters/alpha/aria.toml",
        "[login]\nname = \"Aria\"\nsecret = \"hunter2\"\n",
    );
    let snapshot = snapshot(dir.path());
    let load = WorldLoad::of(&snapshot);
    let text: Vec<String> = load.errors().iter().map(ToString::to_string).collect();
    assert!(text.len() == 1 && !text[0].contains("hunter2"), "{text:?}");
}

/// The worlds and the error texts of a snapshot that holds only `files`.
fn load_files(files: &[(&str, String)]) -> (Vec<mu_core::ResolvedWorld>, Vec<String>) {
    let snapshot = files
        .iter()
        .fold(DirSnapshot::default(), |snapshot, (path, text)| {
            snapshot.with_file(path, text.clone().into_bytes())
        });
    let load = WorldLoad::of(&snapshot);
    let errors = load.errors().iter().map(ToString::to_string).collect();
    (load.worlds().to_vec(), errors)
}

#[test]
fn a_game_file_round_trips() {
    let game = NewGame::new(
        "tinymux".to_owned(),
        Some("mux.example.org".to_owned()),
        Some(4201),
        Some(true),
    )
    .unwrap();
    let name: WorldName = "alpha/aria".parse().unwrap();
    let (worlds, errors) = load_files(&[
        (&game_path(&name), game.text()),
        (
            &character_path(&name),
            character_text(None, &CharacterSettings::default()),
        ),
    ]);
    assert_eq!(errors, Vec::<String>::new());
    let world = &worlds[0];
    assert_eq!(
        (
            world.name.clone(),
            world.host.as_str(),
            world.port,
            world.tls.enabled()
        ),
        (name, "mux.example.org", 4201, true)
    );
    assert_eq!(
        world.sources["host"],
        LayerOrigin::File("games/alpha.toml".to_owned())
    );
    assert_eq!(world.line_break.as_ref().map(LineBreak::as_str), Some("%r"));
}

#[test]
fn a_character_file_with_a_login_round_trips() {
    let game = NewGame::new(
        "tinymux".to_owned(),
        Some("mux.example.org".to_owned()),
        Some(4201),
        None,
    )
    .unwrap();
    let world: WorldName = "alpha/aria".parse().unwrap();
    let secret: SecretRef = "env:ARIA_PW".parse().unwrap();
    let (worlds, errors) = load_files(&[
        (&game_path(&world), game.text()),
        (
            &character_path(&world),
            character_text(
                Some(&NewLogin::new("Aria".to_owned(), secret.clone()).unwrap()),
                &CharacterSettings::default(),
            ),
        ),
    ]);
    assert_eq!(errors, Vec::<String>::new());
    let login = worlds[0].login.as_ref().unwrap();
    assert_eq!((login.name(), login.secret()), ("Aria", &secret));
    assert!(!worlds[0].tls.enabled());
}

/// The field of the error of `result`.
fn fields<T: std::fmt::Debug>(result: Result<T, FieldError>) -> String {
    result.unwrap_err().field().to_owned()
}

#[test]
fn a_new_file_refuses_a_value_that_does_not_resolve() {
    let secret: SecretRef = "env:ARIA_PW".parse().unwrap();
    for extends in ["", "../tinymux", "TinyMUX"] {
        assert_eq!(
            fields(NewGame::new(extends.to_owned(), None, None, None)),
            "extends"
        );
    }
    assert_eq!(
        fields(NewGame::new(
            "tinymux".to_owned(),
            Some(String::new()),
            None,
            None
        )),
        "host"
    );
    assert_eq!(
        fields(NewGame::new("tinymux".to_owned(), None, Some(0), None)),
        "port"
    );
    for name in ["", "Aria\nconnect x", "Aria\r"] {
        assert_eq!(
            fields(NewLogin::new(name.to_owned(), secret.clone())),
            "login.name"
        );
    }
}

#[test]
fn a_character_file_with_no_login_is_empty() {
    assert_eq!(character_text(None, &CharacterSettings::default()), "");
}

#[test]
fn a_quote_in_a_value_stays_one_string() {
    let game = NewGame::new(
        "tinymux".to_owned(),
        Some("mux\"x\\y.example.org".to_owned()),
        Some(4201),
        None,
    )
    .unwrap();
    let world: WorldName = "alpha/aria".parse().unwrap();
    let secret: SecretRef = "env:ARIA_PW".parse().unwrap();
    let login = NewLogin::new("A\"ria = 'x'".to_owned(), secret).unwrap();
    let (worlds, errors) = load_files(&[
        (&game_path(&world), game.text()),
        (
            &character_path(&world),
            character_text(Some(&login), &CharacterSettings::default()),
        ),
    ]);
    assert_eq!(errors, Vec::<String>::new());
    assert_eq!(worlds[0].host, "mux\"x\\y.example.org");
    assert_eq!(worlds[0].login.as_ref().unwrap().name(), "A\"ria = 'x'");
}

/// The rules of a world of each built-in type, with no rule of a user.
static RULES_OF_EACH_TYPE: LazyLock<Vec<(&str, Rules)>> = LazyLock::new(|| {
    BUILT_IN_TYPES
        .iter()
        .map(|built_in| {
            let mut layers = base(LayerFields::default());
            layers[0].extends = Some(built_in.name.to_owned());
            let worlds = resolve(&[&Layers(layers)]).expect("the built-in type resolves");
            (built_in.name, worlds[0].rules.clone())
        })
        .collect()
});

/// A line with the form of a channel line: its bracket, the name between the brackets, and the
/// line.
fn channel_line() -> impl Strategy<Value = (char, String, String)> {
    (
        prop::sample::select(vec![('[', ']'), ('<', '>')]),
        "[A-Za-z0-9_ -]{0,61}",
        any::<String>(),
    )
        .prop_map(|((open, close), name, text)| {
            let line = format!("{open}{name}{close} {text}");
            (open, name, line)
        })
}

/// Whether the channel rule of `type_` takes `name` between `open` and its bracket, and the name
/// of the stream is then too long.
fn too_long(type_: &str, open: char, name: &str) -> bool {
    let wanted = if matches!(type_, "pennmush" | "aresmush") {
        '<'
    } else {
        '['
    };
    let spaces = name.matches(' ').count();
    open == wanted
        && !name.starts_with(' ')
        && !name.ends_with(' ')
        && name.len() <= 59
        && name.len() + spaces > 59
}

/// Matches `line` on the rules of each type. Each line stays in `main`, each stream of a channel
/// is a name of at most 64 characters, and the one error is a bad name of `mux-channel` where
/// `bad` says so. The errors of a type with a rule that was too slow are left out, because the
/// load of the machine decides that, and such a rule adds nothing.
fn holds(line: &str, bad: impl Fn(&str) -> bool) -> Result<(), TestCaseError> {
    for (type_, rules) in RULES_OF_EACH_TYPE.iter() {
        let route = RuleState::default().route(rules, line, MatchKib::DEFAULT);
        let names: Vec<&str> = route
            .streams
            .names()
            .iter()
            .map(StreamName::as_str)
            .collect();
        prop_assert!(names.contains(&"main"), "{type_}: {names:?}");
        for name in names.iter().filter(|name| name.starts_with("chan-")) {
            prop_assert!(
                name.len() <= 64 && StreamName::new(name).is_ok(),
                "{type_}: {name}"
            );
        }
        if route
            .errors
            .iter()
            .any(|error| error.kind == ErrorKind::SlowRule)
        {
            continue;
        }
        let errors: Vec<(&str, ErrorKind)> = route
            .errors
            .iter()
            .map(|error| (error.rule.as_str(), error.kind))
            .collect();
        let expected: &[(&str, ErrorKind)] = if bad(type_) {
            &[("mux-channel", ErrorKind::BadName)]
        } else {
            &[]
        };
        prop_assert_eq!(errors, expected, "{}", type_);
    }
    Ok(())
}

proptest! {
    #[test]
    fn the_built_in_rules_hold_for_any_line(
        text in any::<String>(),
        (open, name, line) in channel_line(),
    ) {
        holds(&text, |_| false)?;
        holds(&line, |type_| too_long(type_, open, &name))?;
    }
}
