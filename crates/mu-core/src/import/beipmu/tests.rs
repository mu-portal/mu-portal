use std::fmt::Write as _;

use super::*;
use crate::import::Side;
use crate::world::DEFAULT_LOGIN_TEMPLATE;

/// A file with one server, `Alpha MUSH`, with the lines `server` and the characters
/// `characters`.
fn file(server: &str, characters: &str) -> String {
    format!(
        "Version=329\r\nConnections\r\n{{\r\n  Shortcuts\r\n  {{\r\n    \"Alpha MUSH\"\r\n    \
         {{\r\n      Host=\"mux.example.org:4201\"\r\n{server}\r\n      Characters\r\n      \
         {{\r\n{characters}\r\n      }}\r\n    }}\r\n  }}\r\n}}\r\n"
    )
}

/// The plan of one character `Aria` with the lines `fields`.
fn aria(fields: &str) -> Plan {
    plan(file("", &format!("Aria\n{{\n{fields}\n}}")).as_bytes()).expect("a plan")
}

/// The name, the template and the password of the login of the connect string `connect`, with
/// the password `password`. `connect` and `password` are as the file holds them.
fn login(connect: &str, password: &str) -> Option<(String, String, String)> {
    let plan = aria(&format!("Connect=\"{connect}\"\nPassword=\"{password}\""));
    plan.worlds[0].login.as_ref().map(|login| {
        (
            login.name.clone(),
            login.template.clone(),
            login.password.expose().to_owned(),
        )
    })
}

/// The reason of the first note of no login of the plan.
fn no_login(plan: &Plan) -> Option<NoLoginReason> {
    plan.notes.iter().find_map(|note| match note {
        Note::NoLogin { reason, .. } => Some(*reason),
        _ => None,
    })
}

/// The reason of the first anti-idle note of the plan.
fn no_anti_idle(plan: &Plan) -> Option<AntiIdleReason> {
    plan.notes.iter().find_map(|note| match note {
        Note::AntiIdle { reason, .. } => Some(*reason),
        _ => None,
    })
}

fn found(name: &str, template: &str, password: &str) -> (String, String, String) {
    (name.to_owned(), template.to_owned(), password.to_owned())
}

#[test]
fn a_login_with_placeholders_takes_the_password_of_the_character() {
    assert_eq!(
        login("connect %NAME% %PASSWORD%", "made-up-pw"),
        Some(found("Aria", "connect {login} {password}", "made-up-pw"))
    );
}

#[test]
fn a_login_of_three_words_gives_its_password() {
    assert_eq!(
        login("connect Aria literal-pw", ""),
        Some(found("Aria", "connect {login} {password}", "literal-pw"))
    );
}

#[test]
fn a_quoted_name_keeps_its_quotes_in_the_template() {
    assert_eq!(
        login("co \\\"Moth Person\\\" literal-pw", ""),
        Some(found(
            "Moth Person",
            "co \"{login}\" {password}",
            "literal-pw"
        ))
    );
}

#[test]
fn a_delay_around_the_login_is_noted() {
    let plan =
        aria("Connect=\"/delay 3s \\\"connect %NAME% %PASSWORD%\\\"\"\nPassword=\"made-up-pw\"");
    let login = plan.worlds[0].login.as_ref().expect("a login");
    assert_eq!(
        (login.name.as_str(), login.template.as_str()),
        ("Aria", DEFAULT_LOGIN_TEMPLATE)
    );
    assert!(plan.notes.contains(&Note::Delay {
        world: plan.worlds[0].name.clone()
    }));
}

#[test]
fn a_line_after_the_login_is_counted() {
    let plan = aria("Connect=\"connect Aria literal-pw\\r\\n+who\"");
    assert_eq!(
        plan.notes,
        [Note::Lines {
            world: plan.worlds[0].name.clone(),
            count: 1
        }]
    );
}

#[test]
fn a_connect_string_that_is_no_login_gives_no_login() {
    for connect in [
        "connect guest",
        "hello there my secret words",
        "connect Aria two words",
        "say Aria literal-pw",
        "/connect Aria %PASSWORD%",
        "",
    ] {
        assert_eq!(login(connect, ""), None, "{connect:?}");
    }
}

#[test]
fn a_value_with_an_unknown_escape_gives_no_login() {
    assert_eq!(login("connect %NAME% %PASSWORD%", "made\\qup"), None);
}

#[test]
fn a_name_equal_to_the_password_keeps_the_login() {
    assert_eq!(
        login("connect guest guest", ""),
        Some(found("guest", "connect {login} {password}", "guest"))
    );
}

#[test]
fn a_placeholder_is_no_password_word() {
    assert_eq!(login("connect %NAME% %PASSWORD%", ""), None);
    assert_eq!(login("connect Aria %OTHER%", ""), None);
}

#[test]
fn the_password_guard_edges() {
    // A short password that the connect word holds.
    assert_eq!(
        login("connect %NAME% %PASSWORD%", "co"),
        Some(found("Aria", "connect {login} {password}", "co"))
    );
    // The line holds the password once more.
    assert_eq!(
        login("connect %NAME% %PASSWORD% made-up-pw", "made-up-pw"),
        None
    );
    assert_eq!(login("auth %PASSWORD% key=made-up-pw", "made-up-pw"), None);
    // A password with a space, a tab or a quote is more than one word of the line.
    for (more, password) in [
        ("made up", "made up"),
        ("made\tup", "made\tup"),
        ("made\\\"up", "made\\\"up"),
    ] {
        // Without the extra words the password gives a login, so only the guard refuses.
        assert!(login("connect %NAME% %PASSWORD%", password).is_some());
        let line = format!("connect %NAME% %PASSWORD% {more}");
        assert_eq!(login(&line, password), None, "{password:?}");
    }
    // Only a connect word is left out, so no other separator hides the rest of a line.
    for line in [
        "connect,%NAME%,%PASSWORD%,made-up-pw",
        "%PASSWORD%:made-up-pw",
        "made-up-pw %PASSWORD%",
    ] {
        assert_eq!(login(line, "made-up-pw"), None, "{line}");
    }
    // A line with %PASSWORD% takes only a connect word and placeholders, so no other text,
    // such as another secret, goes into the file.
    for line in [
        "connect %PASSWORD% a%NAME%b",
        "connect %NAME% %PASSWORD% key=other-pw",
        "auth %PASSWORD%",
        "/connect %NAME% %PASSWORD%",
    ] {
        assert_eq!(login(line, "made-up-pw"), None, "{line}");
    }
    assert_eq!(
        login("co \\\"%NAME%\\\" %PASSWORD%", "made-up-pw"),
        Some(found("Aria", "co \"{login}\" {password}", "made-up-pw"))
    );
    // A password that is a part of a placeholder of the line.
    for password in ["WORD%", "%PASS", "E%", "in", "word"] {
        assert_eq!(
            login("connect %NAME% %PASSWORD%", password),
            Some(found("Aria", "connect {login} {password}", password)),
            "{password}"
        );
    }
    // A password that the template holds as text.
    assert_eq!(login("connect %NAME% %PASSWORD%", "{password}"), None);
    assert_eq!(login("connect x%NAME% %PASSWORD%", "x{login}"), None);
    // A password that starts with the letters of a connect word, or runs past it.
    assert_eq!(login("ch4ng3me %PASSWORD%", "ch4ng3me"), None);
    assert_eq!(login("connect %PASSWORD% connectx", "connectx"), None);
    assert_eq!(login("connect x%NAME% %PASSWORD%", "ct x"), None);
    // A word of three that holds %NAME% with other text.
    assert_eq!(login("connect x%NAME% literal-pw", ""), None);
    assert_eq!(login("connect Aria pw%NAME%", ""), None);
    // A line with %PASSWORD% that gives no login is not read as a login of three words.
    assert_eq!(login("connect x%PASSWORD% y", ""), None);
    assert_eq!(login("connect x%PASSWORD% made-up-pw", "made-up-pw"), None);
}

#[test]
fn the_anti_idle_minutes_at_the_limits() {
    for (minutes, seconds) in [
        ("0", Some(60)),
        ("-1", Some(60)),
        ("1", Some(60)),
        ("15", Some(900)),
        ("1440", Some(86_400)),
        ("1441", None),
        ("99999999999999999999", None),
    ] {
        let plan = aria(&format!(
            "IdleEnabled=true\nIdleTimeout={minutes}\nIdleString=\"@@\""
        ));
        assert_eq!(
            plan.worlds[0].anti_idle.as_ref().map(|idle| idle.seconds),
            seconds,
            "{minutes}"
        );
        assert_eq!(
            no_anti_idle(&plan),
            seconds.is_none().then_some(AntiIdleReason::Time),
            "{minutes}"
        );
    }
}

#[test]
fn each_anti_idle_note_names_its_reason() {
    // A line that fails two checks gets the reason of the first, in the order of the checks.
    for (fields, reason) in [
        ("IdleString=\"a\\r\\nb\"", AntiIdleReason::Lines),
        ("IdleString=\"\"", AntiIdleReason::Empty),
        ("", AntiIdleReason::Empty),
        ("IdleString=\"\"\nIdleTimeout=1441", AntiIdleReason::Empty),
        ("IdleString=\"x\\r\\nmade-up-pw\"", AntiIdleReason::Lines),
        (
            "IdleString=\"say made-up-pw\"\nIdleTimeout=1441",
            AntiIdleReason::Password,
        ),
        ("IdleString=\"@@\"\nIdleTimeout=many", AntiIdleReason::Time),
        ("IdleString=\"say made-up-pw", AntiIdleReason::Unreadable),
    ] {
        let plan = aria(&format!(
            "Password=\"made-up-pw\"\nIdleEnabled=true\n{fields}"
        ));
        assert_eq!(plan.worlds[0].anti_idle, None, "{fields}");
        assert_eq!(no_anti_idle(&plan), Some(reason), "{fields}");
        assert!(
            !plan
                .notes
                .iter()
                .any(|note| note.to_string().contains("made-up-pw"))
        );
    }
}

#[test]
fn each_no_login_names_its_reason() {
    // A connect string that fails two checks gets the reason of the first.
    for (fields, reason) in [
        ("", NoLoginReason::Empty),
        (
            "Connect=\"\"\nPassword=\"made-up-pw\"",
            NoLoginReason::Empty,
        ),
        (
            "Connect=\"connect %NAME% %PASSWORD%\"",
            NoLoginReason::NoPassword,
        ),
        (
            "Connect=\"hello there\\r\\nconnect %NAME% %PASSWORD%\"",
            NoLoginReason::NoPassword,
        ),
        (
            "Connect=\"hello there my secret words\"",
            NoLoginReason::Form,
        ),
        (
            "Connect=\"connect %NAME%\"\nPassword=\"made-up-pw\"",
            NoLoginReason::Form,
        ),
        (
            "Connect=\"auth %NAME% %PASSWORD%\"\nPassword=\"made-up-pw\"",
            NoLoginReason::Form,
        ),
        // A quoted value with no closing quote, and before it no connect string at all.
        (
            "Connect=\"connect %NAME% made-up-pw",
            NoLoginReason::Unreadable,
        ),
    ] {
        let plan = aria(fields);
        assert!(plan.worlds[0].login.is_none(), "{fields}");
        assert_eq!(no_login(&plan), Some(reason), "{fields}");
        let text = plan
            .notes
            .iter()
            .map(ToString::to_string)
            .collect::<String>();
        assert!(
            !text.contains("secret") && !text.contains("made-up-pw"),
            "{text}"
        );
    }
}

#[test]
fn an_anti_idle_line_that_holds_the_password_is_not_imported() {
    // With a login, and with a connect string that gives none.
    for connect in ["connect %NAME% %PASSWORD%", "hello there"] {
        let plan = aria(&format!(
            "Connect=\"{connect}\"\nPassword=\"made-up-pw\"\nIdleEnabled=true\n\
             IdleString=\"say made-up-pw\""
        ));
        assert_eq!(plan.worlds[0].anti_idle, None, "{connect}");
        assert_eq!(
            no_anti_idle(&plan),
            Some(AntiIdleReason::Password),
            "{connect}"
        );
    }
    // A login of three words has its password in the connect string.
    let plan =
        aria("Connect=\"connect Aria made-up-pw\"\nIdleEnabled=true\nIdleString=\"made-up-pw\"");
    assert_eq!(plan.worlds[0].anti_idle, None);
}

#[test]
fn a_tls_value_that_is_no_flag_gives_no_world() {
    for (value, tls) in [
        ("true", Some(true)),
        ("t", Some(true)),
        ("false", Some(false)),
        ("1", None),
        ("yes", None),
    ] {
        let plan =
            plan(file(&format!("TLS={value}"), "Aria.Info=\"\"").as_bytes()).expect("a plan");
        assert_eq!(plan.worlds.first().map(|world| world.tls), tls, "{value}");
        assert_eq!(
            plan.notes.contains(&Note::BadTls {
                server: "Alpha MUSH".to_owned()
            }),
            tls.is_none(),
            "{value}"
        );
    }
}

#[test]
fn a_character_with_no_name_gives_no_login() {
    let plan = plan(
        file(
            "",
            "\"\"\n{\nConnect=\"connect %NAME% %PASSWORD%\"\nPassword=\"made-up-pw\"\n}",
        )
        .as_bytes(),
    )
    .expect("a plan");
    assert_eq!(plan.worlds.len(), 1);
    assert!(plan.worlds[0].login.is_none());
    assert_eq!(no_login(&plan), Some(NoLoginReason::NoName));
}

#[test]
fn the_host_and_port_at_the_limits() {
    for (text, expected) in [
        ("h:0", None),
        ("h:1", Some(("h", 1))),
        ("h:65535", Some(("h", 65_535))),
        ("h:65536", None),
        (":4201", None),
        ("h", None),
        ("yarn://h:4201", None),
        ("[::1]:4201", Some(("::1", 4201))),
        ("a:b:4201", None),
        ("::1:4201", None),
        ("[abc:4201", None),
        ("abc]:4201", None),
    ] {
        let expected = expected.map(|(host, port): (&str, u16)| (host.to_owned(), port));
        assert_eq!(host_port(text), expected, "{text}");
    }
}

#[test]
fn names_at_the_limits() {
    let long = "a".repeat(65);
    let exact = "b".repeat(64);
    let mut taken = HashSet::new();
    let mut game = |name: &str| part(name, "game", "g-", &mut taken);
    assert_eq!(game(&long), "a".repeat(64));
    assert_eq!(game(&exact), exact);
    assert_eq!(game(&exact), format!("{}-2", "b".repeat(62)));
    assert_eq!(game("!!!"), "game");
    assert_eq!(game("Ærø"), "r");
    assert_eq!(game(" Alpha MUSH"), "alpha-mush");
    assert_eq!(game("alpha--mush"), "alpha-mush-2");
    assert_eq!(game("4 Winds"), "g-4-winds");
    assert!(
        taken.iter().all(|part| mu_config::is_part(part)),
        "{taken:?}"
    );
}

#[test]
fn the_settings_of_a_server_and_a_character() {
    let plan = plan(
        file(
            "Encoding=UTF8\nTLS=true",
            "Aria\n{\nConnectAtStartup=true\n}\nBryn.Connect=\"connect Bryn literal-pw\"",
        )
        .as_bytes(),
    )
    .expect("a plan");
    let worlds: Vec<_> = plan
        .worlds
        .iter()
        .map(|world| {
            (
                world.name.as_str(),
                world.host.as_str(),
                world.port,
                world.tls,
                world.charset,
                world.autoconnect,
                world.login.is_some(),
            )
        })
        .collect();
    assert_eq!(
        worlds,
        [
            (
                "alpha-mush/aria",
                "mux.example.org",
                4201,
                true,
                "utf-8",
                true,
                false
            ),
            (
                "alpha-mush/bryn",
                "mux.example.org",
                4201,
                true,
                "utf-8",
                false,
                true
            ),
        ]
    );
}

#[test]
fn a_character_set_that_mu_lacks_is_noted() {
    let plan = plan(file("Encoding=CP437", "Aria {}").as_bytes()).expect("a plan");
    assert_eq!(plan.worlds[0].charset, "iso-8859-1");
    assert!(plan.notes.contains(&Note::Charset {
        server: "Alpha MUSH".to_owned(),
        name: "CP437".to_owned()
    }));
}

#[test]
fn what_is_left_is_counted() {
    let triggers = "Triggers\n{\n{\nTriggers\n{\n{\n}\n}\n}\n}\nAliases\n{\n{\n}\n}\n\
                    \"KeyboardMacros2\"\n{\n{\n}\n}";
    let plan =
        plan(file(triggers, "Aria\n{\nPuppets\n{\nPip\n{\n}\n}\n}").as_bytes()).expect("a plan");
    assert_eq!(
        plan.left,
        Left {
            triggers: 2,
            aliases: 1,
            macros: 1,
            puppets: 1
        }
    );
}

#[test]
fn a_parse_error_names_only_the_line() {
    let error = plan(b"Version=329\nsecret words here\n").expect_err("no plan");
    assert_eq!(error, ImportError::Line(2));
    assert_eq!(
        error.to_string(),
        "line 2 is not a line of a BeipMU configuration"
    );
    for source in ["Version=1\nA\n{\n", "Version=1\n}\n", "Version=1\n\"open\n"] {
        assert!(matches!(plan(source.as_bytes()), Err(ImportError::Line(_))));
    }
}

#[test]
fn a_file_with_no_version_is_no_beipmu_file() {
    assert_eq!(
        plan(b"host = \"example.org\"\n").expect_err("no plan"),
        ImportError::NotBeipMu
    );
    assert_eq!(
        plan(&[0xc3, 0x28]).expect_err("no plan"),
        ImportError::NotText
    );
}

#[test]
fn a_comment_and_a_byte_order_mark_are_skipped() {
    let plan = plan("\u{feff}; made up\r\nVersion=329\r\n".as_bytes()).expect("a plan");
    assert!(plan.worlds.is_empty());
}

#[test]
fn no_note_and_no_debug_text_holds_a_password() {
    let plan =
        aria("Connect=\"connect %NAME% %PASSWORD%\\r\\nmade-up-pw\"\nPassword=\"made-up-pw\"");
    let notes: String = plan.notes.iter().map(Note::to_string).collect();
    assert!(!notes.contains("made-up-pw"));
    assert!(!format!("{plan:?}").contains("made-up-pw"));
}

/// The plan of the servers `servers`, each with its characters, all at one host.
fn servers(servers: &[(&str, &[&str])]) -> Plan {
    let mut body = String::new();
    for (name, characters) in servers {
        let _ = write!(
            body,
            "\"{name}\"\r\n{{\r\nHost=\"mux.example.org:4201\"\r\nCharacters\r\n{{\r\n"
        );
        for character in *characters {
            let _ = write!(body, "\"{character}\"\r\n{{\r\n}}\r\n");
        }
        body.push_str("}\r\n}\r\n");
    }
    let text = format!("Version=329\r\nConnections\r\n{{\r\nShortcuts\r\n{{\r\n{body}}}\r\n}}\r\n");
    plan(text.as_bytes()).expect("a plan")
}

fn names(plan: &Plan) -> Vec<String> {
    plan.worlds
        .iter()
        .map(|world| world.name.to_string())
        .collect()
}

fn filter(include: &[&str], exclude: &[&str]) -> Filter {
    let owned = |patterns: &[&str]| {
        patterns
            .iter()
            .map(|text| (*text).to_owned())
            .collect::<Vec<_>>()
    };
    Filter::new(&owned(include), &owned(exclude)).expect("patterns that compile")
}

#[test]
fn equal_names_of_one_server() {
    let plan = servers(&[("Alpha MUSH", &["Aria", "aria"])]);
    assert_eq!(names(&plan), ["alpha-mush/aria", "alpha-mush/aria-2"]);
}

#[test]
fn the_filter_with_include_and_exclude() {
    let all: &[(&str, &[&str])] = &[
        ("Alpha MUSH", &["Aria", "Bryn"]),
        ("Beta MUSH", &["Aria", "Bryn"]),
    ];
    for (include, exclude, kept) in [
        (
            &[][..],
            &[][..],
            &[
                "alpha-mush/aria",
                "alpha-mush/bryn",
                "beta-mush/aria",
                "beta-mush/bryn",
            ][..],
        ),
        (
            &["^alpha", "/bryn$"][..],
            &["^beta"][..],
            &["alpha-mush/aria", "alpha-mush/bryn"][..],
        ),
        // Exclude wins over a matching include.
        (&["aria"][..], &["aria"][..], &[][..]),
        (
            &[][..],
            &["^alpha"][..],
            &["beta-mush/aria", "beta-mush/bryn"][..],
        ),
        // An empty pattern matches every name.
        (&[][..], &[""][..], &[][..]),
    ] {
        let mut plan = servers(all);
        let filtered = plan.retain(&filter(include, exclude));
        assert_eq!(names(&plan), kept, "{include:?} {exclude:?}");
        assert_eq!(filtered.left_out, 4 - kept.len(), "{include:?} {exclude:?}");
    }
}

#[test]
fn the_filter_ignores_case() {
    let mut plan = servers(&[("Alpha MUSH", &["Aria", "Unnamed"])]);
    plan.retain(&filter(&[], &["/UNNAMED$"]));
    assert_eq!(names(&plan), ["alpha-mush/aria"]);
}

#[test]
fn the_filter_changes_no_name() {
    let mut plan = servers(&[("Alpha MUSH", &["Aria"]), ("alpha-mush", &["Aria"])]);
    plan.retain(&filter(&[], &["^alpha-mush/"]));
    assert_eq!(names(&plan), ["alpha-mush-2/aria"]);
}

#[test]
fn retain_drops_the_notes_of_a_world_left_out() {
    let text = file(
        "",
        "Aria\n{\nConnect=\"hello\"\n}\nBryn\n{\nConnect=\"hello\"\n}",
    )
    .replace(
        "Host=\"mux.example.org:4201\"",
        "Host=\"mux.example.org:4201\"\r\nEncoding=CP437",
    );
    let mut plan = plan(text.as_bytes()).expect("a plan");
    plan.retain(&filter(&[], &["bryn"]));
    let worlds: Vec<String> = plan
        .notes
        .iter()
        .filter_map(Note::world)
        .map(ToString::to_string)
        .collect();
    assert_eq!(worlds, ["alpha-mush/aria"]);
    // A note about the server stays.
    assert!(
        plan.notes
            .iter()
            .any(|note| matches!(note, Note::Charset { .. }))
    );
}

#[test]
fn a_pattern_with_no_match_is_reported() {
    let mut plan = servers(&[("Alpha MUSH", &["Aria"])]);
    // The include matches the world that the exclude then removes, so it counts as a match.
    let filtered = plan.retain(&filter(&["aria", "nobody"], &["aria", "ghost"]));
    assert_eq!(
        filtered.unmatched,
        [
            (Side::Include, "nobody".to_owned()),
            (Side::Exclude, "ghost".to_owned())
        ]
    );
    assert_eq!(failed(&filtered), []);
}

/// The side and the text of each failed pattern. Each one has the text of its error.
fn failed(filtered: &Filtered) -> Vec<(Side, &str)> {
    filtered
        .failed
        .iter()
        .map(|(side, pattern, error)| {
            assert_ne!(error, "");
            (*side, pattern.as_str())
        })
        .collect()
}

#[test]
fn a_match_past_the_limit_leaves_the_world_out() {
    let long = "a".repeat(60);
    let mut plan = servers(&[(&long, &["Aria"]), ("Beta MUSH", &["Aria"])]);
    // The match of many `a` with no `b` passes the backtrack limit.
    let filtered = plan.retain(&filter(&[], &[r"^(a|aa)+\1b"]));
    assert_eq!(names(&plan), ["beta-mush/aria"]);
    assert_eq!(failed(&filtered), [(Side::Exclude, r"^(a|aa)+\1b")]);
    // The failed pattern counts as a match, so it is not reported as matching no world.
    assert_eq!(filtered.unmatched, []);
    assert_eq!(filtered.left_out, 1);
    // A failed include is no match: another include can still take the world.
    let mut plan = servers(&[(&long, &["Aria", "Bryn"])]);
    let filtered = plan.retain(&filter(&["aria", r"^(a|aa)+\1b"], &[]));
    assert_eq!(names(&plan), [format!("{long}/aria")]);
    assert_eq!(failed(&filtered), [(Side::Include, r"^(a|aa)+\1b")]);
    assert_eq!(filtered.unmatched, []);
}

#[test]
fn a_pattern_that_does_not_compile_names_its_side() {
    let error = Filter::new(&[], &["(".to_owned()]).expect_err("a bad pattern");
    assert_eq!((error.side, error.pattern.as_str()), (Side::Exclude, "("));
    let error = Filter::new(&["(".to_owned()], &[]).expect_err("a bad pattern");
    assert_eq!(error.side, Side::Include);
}
