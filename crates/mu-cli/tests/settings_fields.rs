//! The scenarios of the settings-fields capability: `get`, `set` and `unset` of `mu device` and
//! `mu surface`, on the built binary.

use serde_json::{Value, json};
use support::pairing::{
    Device, config_in, desk, desk_and_laptop, give_settings, host, on, paired_with,
};
use support::presence::{wait_free, wait_text};
use support::process::{PtyClient, ServerProcess, Session};
use support::{
    HOST_FILE, ended, fails_naming, host_device, layout_file, stderr, stdout, succeeded,
};

mod support;

const GLOBAL: &str = "clients/global.toml";

/// A server whose host is the device `laptop`, with each of `files` in its configuration.
async fn laptop(files: &[(&str, &str)]) -> ServerProcess {
    let builder = host();
    host_device(&builder.dir().join("j.db"), "laptop");
    for (path, text) in files {
        config_in(builder.dir()).file(path, text);
    }
    builder.start().await
}

/// The stdout of `mu <args>` on `server`, which ends with the status 0.
async fn mu_on(server: &ServerProcess, args: &[&str]) -> String {
    let output = on(server, args).await;
    succeeded(&output);
    stdout(&output)
}

/// The stdout of `mu device <verb> laptop <args>` on `server`, which ends with the status 0.
async fn device(server: &ServerProcess, verb: &str, args: &[&str]) -> String {
    mu_on(server, &[&["device", verb, "laptop"], args].concat()).await
}

/// Runs `mu device <verb> laptop <args>` on `server`, which fails, prints nothing to stdout and
/// names `name`.
async fn refused(server: &ServerProcess, verb: &str, args: &[&str], name: &str) {
    let output = on(server, &[&["device", verb, "laptop"], args].concat()).await;
    fails_naming(&output, &[name]);
    assert_eq!(stdout(&output), "");
}

/// The settings of `name` from `mu <noun> show --json`, or none.
async fn settings(server: &ServerProcess, noun: &str, name: &str) -> Option<String> {
    let shown = mu_on(server, &[noun, "show", name, "--json"]).await;
    let shown: Value = serde_json::from_str(&shown).unwrap();
    shown["settings"].as_str().map(str::to_owned)
}

/// The settings of the device `laptop` as TOML.
async fn table(server: &ServerProcess) -> Value {
    let text = settings(server, "device", "laptop").await.unwrap();
    serde_json::to_value(text.parse::<toml::Table>().unwrap()).unwrap()
}

/// Makes the surface `name` of the host of `server`, which no client runs then.
async fn made(server: &ServerProcess, name: &str) {
    let client = server.client();
    drop(client.open_surface(name).await.unwrap());
    wait_free(&client, name).await;
}

#[tokio::test]
async fn set_writes_a_field_of_each_table() {
    let server = laptop(&[]).await;
    for args in [
        ["theme.tab.bold", "true"],
        ["world-layouts.alpha/aria", "default"],
        ["keys.ctrl+t", "world-next"],
        ["keys.modal.ctrl+t", "none"],
    ] {
        assert_eq!(device(&server, "set", &args).await, "laptop: saved\n");
    }
    let expected = json!({
        "theme": { "tab": { "bold": true } },
        "world-layouts": { "alpha/aria": "default" },
        "keys": { "ctrl+t": "world-next", "modal": { "ctrl+t": "none" } },
    });
    assert_eq!(table(&server).await, expected);
}

#[tokio::test]
async fn set_writes_the_settings_of_a_surface_of_another_device() {
    let (server, laptop) = desk_and_laptop(&[]).await;
    drop(laptop.client().open_surface("chat").await.unwrap());
    let set = ["surface", "set", "laptop#chat", "echo", "hide"];
    assert_eq!(mu_on(&server, &set).await, "laptop#chat: saved\n");
    let text = settings(&server, "surface", "laptop#chat").await;
    assert_eq!(text.as_deref(), Some("echo = \"hide\"\n"));
    let unset = ["surface", "unset", "laptop#chat", "echo"];
    assert_eq!(mu_on(&server, &unset).await, "laptop#chat: saved\n");
}

#[tokio::test]
async fn an_unknown_field_is_refused() {
    let server = laptop(&[]).await;
    refused(&server, "get", &["color"], "color").await;
    refused(&server, "set", &["color", "red"], "color").await;
    refused(&server, "unset", &["color"], "color").await;
    assert_eq!(settings(&server, "device", "laptop").await, None);
}

#[tokio::test]
async fn a_table_is_no_field() {
    let server = laptop(&[]).await;
    refused(&server, "get", &["seen"], "seen").await;
}

#[tokio::test]
async fn an_unknown_device_is_named() {
    let server = laptop(&[]).await;
    let output = on(&server, &["device", "set", "attic", "echo", "hide"]).await;
    fails_naming(&output, &["attic"]);
}

#[tokio::test]
async fn get_prints_a_value_of_another_layer() {
    let server = laptop(&[(GLOBAL, "echo = \"show\"\n")]).await;
    assert_eq!(device(&server, "get", &["echo"]).await, "show\n");
}

#[tokio::test]
async fn get_prints_the_value_of_the_device_and_of_the_surface() {
    let server = laptop(&[(HOST_FILE, "echo = \"hide\"\n")]).await;
    made(&server, "chat").await;
    made(&server, "side").await;
    mu_on(&server, &["surface", "set", "laptop#chat", "echo", "show"]).await;
    assert_eq!(device(&server, "get", &["echo"]).await, "hide\n");
    for (name, value) in [("laptop#chat", "show\n"), ("laptop#side", "hide\n")] {
        let got = mu_on(&server, &["surface", "get", name, "echo"]).await;
        assert_eq!(got, value, "{name}");
    }
}

#[tokio::test]
async fn get_prints_a_default_and_a_list() {
    let text = "statusline.left = [\"world\", \"state\"]\n";
    let server = laptop(&[(HOST_FILE, text)]).await;
    assert_eq!(device(&server, "get", &["seen.idle-minutes"]).await, "10\n");
    let list = device(&server, "get", &["statusline.left"]).await;
    assert_eq!(list, "world,state\n");
}

#[tokio::test]
async fn get_prints_a_default_key() {
    let server = laptop(&[]).await;
    let text = device(&server, "get", &["keys.alt+right"]).await;
    assert_eq!(text, "world-next\n");
    let object = device(&server, "get", &["keys.alt+right", "--json"]).await;
    let object: Value = serde_json::from_str(&object).unwrap();
    assert_eq!(object["source"], "default");
}

#[tokio::test]
async fn get_prints_what_config_show_prints() {
    let server = laptop(&[(GLOBAL, "seen.idle-minutes = 7\n")]).await;
    let shown = mu_on(&server, &["config", "show"]).await;
    let shown: toml::Value = toml::Value::Table(shown.parse().unwrap());
    for path in mu_config::FIELD_PATHS {
        let value = path.split('.').fold(&shown, |value, key| &value[key]);
        let expected = format!("{}\n", mu_config::field_text(value));
        assert_eq!(device(&server, "get", &[path]).await, expected, "{path}");
    }
}

#[tokio::test]
async fn get_prints_the_layout_in_use() {
    let server = laptop(&[(HOST_FILE, "layout = \"gone\"\n")]).await;
    let output = on(&server, &["device", "get", "laptop", "layout"]).await;
    succeeded(&output);
    assert_eq!(stdout(&output), "default\n");
    assert!(stderr(&output).contains("gone"), "{}", ended(&output));
}

#[tokio::test]
async fn get_names_a_layer_that_is_not_used() {
    let files = [
        (GLOBAL, "echo = \"show\"\n"),
        (HOST_FILE, "echo = \"loud\"\n"),
    ];
    let server = laptop(&files).await;
    let output = on(&server, &["device", "get", "laptop", "echo"]).await;
    succeeded(&output);
    assert_eq!(stdout(&output), "show\n");
    assert!(stderr(&output).contains(HOST_FILE), "{}", ended(&output));
}

#[tokio::test]
async fn get_of_a_key_with_no_binding_fails() {
    let server = laptop(&[]).await;
    refused(&server, "get", &["keys.ctrl+alt+y"], "keys.ctrl+alt+y").await;
}

#[tokio::test]
async fn get_of_an_unused_world_entry_fails() {
    let text = "[world-layouts]\n\"alpha/aria\" = \"gone\"\n";
    let server = laptop(&[(HOST_FILE, text)]).await;
    refused(&server, "get", &["world-layouts.alpha/aria"], "gone").await;
}

#[tokio::test]
async fn get_prints_the_source_as_json() {
    let server = laptop(&[(GLOBAL, "game-blink = true\n")]).await;
    for (field, value, source) in [
        ("game-blink", json!(true), GLOBAL),
        ("seen.idle-minutes", json!(10), "default"),
    ] {
        let object = device(&server, "get", &[field, "--json"]).await;
        let object: Value = serde_json::from_str(&object).unwrap();
        let expected = json!({ "field": field, "value": value, "source": source });
        assert_eq!(object, expected);
    }
}

#[tokio::test]
async fn get_takes_the_os() {
    let files = [
        ("clients/os/linux.toml", "echo = \"hide\"\n"),
        ("clients/os/macos.toml", "echo = \"show\"\n"),
    ];
    let server = laptop(&files).await;
    for (os, value) in [("linux", "hide\n"), ("macos", "show\n")] {
        let got = device(&server, "get", &["echo", "--os", os]).await;
        assert_eq!(got, value, "{os}");
    }
}

#[tokio::test]
async fn set_keeps_the_comments() {
    let server = laptop(&[]).await;
    let text = "# my laptop\necho = \"show\" # loud enough\ngame-blink = true\n";
    give_settings(&server, "laptop", text).await;
    let said = device(&server, "set", &["echo", "hide"]).await;
    assert_eq!(said, "laptop: saved\n");
    assert_eq!(
        settings(&server, "device", "laptop").await.as_deref(),
        Some("# my laptop\necho = \"hide\" # loud enough\ngame-blink = true\n")
    );
}

#[tokio::test]
async fn set_changes_a_client_that_runs() {
    let layout = [
        "output",
        "editor below main",
        "output as sent right of main",
    ];
    let builder = desk().fake_worlds(&["alpha/aria"]);
    config_in(builder.dir())
        .file("clients/layouts/mine.toml", &layout_file(&layout))
        .file(GLOBAL, "layout = \"mine\"\n");
    let mut session = Session::start(builder).await;
    session.welcome("alpha/aria").await;
    let server = &session.server;
    let mut client = PtyClient::start(server.socket(), server.dir().path());
    wait_text(&client, "Welcome, aria.").await;
    client.send(b"hello\r");
    wait_text(&client, "> hello").await;
    let set = ["device", "set", "desk", "echo", "hide"];
    assert_eq!(mu_on(server, &set).await, "desk: saved\n");
    client.wait_no_echo().await;
}

#[tokio::test]
async fn set_takes_each_kind_of_value() {
    let server = laptop(&[]).await;
    for args in [
        ["game-blink", "true"],
        ["seen.idle-minutes", "15"],
        ["statusline.left", "world,state"],
        ["statusline.right", ""],
    ] {
        device(&server, "set", &args).await;
    }
    let shown = mu_on(&server, &["config", "show", "--device", "laptop"]).await;
    for line in [
        "game-blink = true",
        "seen.idle-minutes = 15",
        "statusline.left = [\"world\", \"state\"]",
        "statusline.right = []",
    ] {
        let start = format!("{line} # ");
        assert!(
            shown.lines().any(|each| each.starts_with(&start)),
            "{shown}"
        );
    }
}

#[tokio::test]
async fn a_value_can_start_with_a_hyphen() {
    let server = laptop(&[]).await;
    device(&server, "set", &["theme.system.leader", "->"]).await;
    let got = device(&server, "get", &["theme.system.leader"]).await;
    assert_eq!(got, "->\n");
}

#[tokio::test]
async fn set_finds_a_key_with_another_spelling() {
    let server = laptop(&[(HOST_FILE, "[keys]\n\"alt+period\" = \"world-next\"\n")]).await;
    device(&server, "set", &["keys.alt+.", "world-prev"]).await;
    assert_eq!(
        settings(&server, "device", "laptop").await.as_deref(),
        Some("[keys]\n\"alt+period\" = \"world-prev\"\n")
    );
    let got = device(&server, "get", &["keys.alt+."]).await;
    assert_eq!(got, "world-prev\n");
}

#[tokio::test]
async fn set_refuses_a_bad_value() {
    let server = laptop(&[(HOST_FILE, "echo = \"hide\"\n")]).await;
    refused(&server, "set", &["echo", "loud"], "echo").await;
    let minutes = "seen.idle-minutes";
    refused(&server, "set", &[minutes, "soon"], minutes).await;
    assert_eq!(table(&server).await, json!({ "echo": "hide" }));
}

#[tokio::test]
async fn set_refuses_an_unknown_layout() {
    let server = laptop(&[]).await;
    for field in ["layout", "world-layouts.alpha/aria"] {
        refused(&server, "set", &[field, "gone"], "gone").await;
    }
    assert_eq!(settings(&server, "device", "laptop").await, None);
}

#[tokio::test]
async fn set_and_unset_leave_bad_settings() {
    let server = laptop(&[(HOST_FILE, "echo = \"loud\"\n")]).await;
    refused(&server, "set", &["game-blink", "true"], HOST_FILE).await;
    refused(&server, "unset", &["game-blink"], HOST_FILE).await;
    assert_eq!(table(&server).await, json!({ "echo": "loud" }));
}

#[tokio::test]
async fn set_names_a_surface_with_its_own_value() {
    let server = laptop(&[]).await;
    made(&server, "chat").await;
    made(&server, "side").await;
    mu_on(&server, &["surface", "set", "chat", "echo", "show"]).await;
    let said = device(&server, "set", &["echo", "hide"]).await;
    assert_eq!(said, "laptop: saved\nchat keeps its own echo\n");
    let again = device(&server, "set", &["echo", "hide"]).await;
    assert_eq!(again, "laptop: not changed\n");
    let gone = device(&server, "unset", &["echo"]).await;
    assert_eq!(gone, "laptop: saved\n");
}

#[tokio::test]
async fn unset_gives_the_shared_value_back() {
    let files = [
        (GLOBAL, "echo = \"show\"\n"),
        (HOST_FILE, "# quiet\necho = \"hide\"\ngame-blink = true\n"),
    ];
    let server = laptop(&files).await;
    let said = device(&server, "unset", &["echo"]).await;
    assert_eq!(said, "laptop: saved\n");
    assert_eq!(device(&server, "get", &["echo"]).await, "show\n");
    assert_eq!(
        settings(&server, "device", "laptop").await.as_deref(),
        Some("# quiet\ngame-blink = true\n")
    );
}

#[tokio::test]
async fn unset_keeps_the_header_of_a_table() {
    let text = "# my keys\n[keys]\n# next world\n\"ctrl+t\" = \"world-next\"\n";
    let server = laptop(&[(HOST_FILE, text)]).await;
    device(&server, "unset", &["keys.ctrl+t"]).await;
    assert_eq!(
        settings(&server, "device", "laptop").await.as_deref(),
        Some("# my keys\n[keys]\n# next world\n")
    );
}

#[tokio::test]
async fn a_change_of_nothing_is_no_error() {
    let server = laptop(&[(HOST_FILE, "echo = 'hide'\n")]).await;
    let set = device(&server, "set", &["echo", "hide"]).await;
    assert_eq!(set, "laptop: not changed\n");
    for said in ["laptop: saved\n", "laptop: not changed\n"] {
        assert_eq!(device(&server, "unset", &["echo"]).await, said);
    }
}

#[tokio::test]
async fn unset_with_no_settings_makes_none() {
    let server = laptop(&[]).await;
    let said = device(&server, "unset", &["echo"]).await;
    assert_eq!(said, "laptop: not changed\n");
    assert_eq!(settings(&server, "device", "laptop").await, None);
}

#[tokio::test]
async fn two_programs_set_two_fields() {
    let server = laptop(&[]).await;
    tokio::join!(
        device(&server, "set", &["echo", "hide"]),
        device(&server, "set", &["game-blink", "true"]),
    );
    let expected = json!({ "echo": "hide", "game-blink": true });
    assert_eq!(table(&server).await, expected);
}

#[tokio::test]
async fn a_device_with_the_scope_play_is_refused() {
    let (server, laptop) = desk_and_laptop(&["--scope", "play"]).await;
    for args in [
        &["device", "get", "laptop", "echo"][..],
        &["device", "set", "laptop", "echo", "hide"],
    ] {
        fails_naming(&laptop.mu(args).await, &["scope owner"]);
    }
    assert_eq!(settings(&server, "device", "laptop").await, None);
}

#[tokio::test]
async fn a_device_with_the_scope_owner_sets_a_field() {
    let server = desk().start().await;
    let tablet = Device::new();
    paired_with(&server, &tablet, "tablet", &["--scope", "owner"]).await;
    let output = tablet.mu(&["device", "set", "desk", "echo", "hide"]).await;
    succeeded(&output);
    assert_eq!(stdout(&output), "desk: saved\n");
    let got = mu_on(&server, &["device", "get", "desk", "echo"]).await;
    assert_eq!(got, "hide\n");
}
