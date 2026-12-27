//! The scripts of a world on lines of input, through `mu world input`.

use std::process::Output;

use mu_config::NameList;
use mu_core::world::{LayerSource, TomlDirSource, resolve};
use proptest::prelude::*;
use support::process::PtyVerb;
use support::{BASE_GAME, ConfigDir as Config, mu_stdin, stderr, stdout};

mod support;

const WORLD: &str = "alpha/aria";

/// Runs `mu world input <world> --config <dir>` with stdin of exactly `input`.
fn input_raw(config: &Config, name: &str, input: &[u8], env: &[(&str, Option<&str>)]) -> Output {
    let dir = config.path().to_str().unwrap();
    mu_stdin(&["world", "input", name, "--config", dir], env, input)
}

/// Runs `mu world input alpha/aria` with the stdin lines `lines`.
fn input(config: &Config, lines: &[&str]) -> Output {
    let text = lines.join("\n") + "\n";
    input_raw(config, WORLD, text.as_bytes(), &[])
}

/// The base directory with the global script `name` of `text`.
fn global(name: &str, text: &str) -> Config {
    Config::base().file(&format!("scripts/global/{name}.lua"), text)
}

/// The base directory with the global script `a`, whose input function has the body `body`.
fn function(body: &str) -> Config {
    global("a", &on_input(body))
}

/// A script whose input function has the body `body`.
fn on_input(body: &str) -> String {
    format!("mu.on_input(function(line, origin) {body} end)")
}

/// A script that adds `text` to the end of each line.
fn adds(text: &str) -> String {
    on_input(&format!("return line .. '{text}'"))
}

/// The status, the stdout and the lines of the stderr of `output`.
fn result(output: &Output) -> (Option<i32>, String, Vec<String>) {
    let errors = stderr(output).lines().map(str::to_owned).collect();
    (output.status.code(), stdout(output), errors)
}

/// Asserts that `output` has the status 0 and no stderr, and returns its stdout.
#[track_caller]
fn clean(output: &Output) -> String {
    let (status, text, errors) = result(output);
    assert_eq!((status, errors), (Some(0), Vec::new()));
    text
}

/// Asserts that `errors` has `count` lines, and that each one holds each text of `texts`.
#[track_caller]
fn each_holds(errors: &[String], count: usize, texts: &[&str]) {
    assert_eq!(errors.len(), count, "{errors:?}");
    for error in errors {
        for text in texts {
            assert!(error.contains(text), "{text} in {error}");
        }
    }
}

const LIMIT: &str = "the step limit";

#[test]
fn a_script_changes_a_line() {
    let config = global(
        "shout",
        "mu.on_input(function(line) return line:upper() end)",
    );
    assert_eq!(clean(&input(&config, &["hi"])), "HI\n");
}

#[test]
fn a_script_with_no_input_function() {
    let config = global("quiet", "local x = 1");
    assert_eq!(clean(&input(&config, &["hi"])), "hi\n");
}

#[test]
fn a_second_input_function() {
    let script = "mu.on_input(function() end)\nmu.on_input(function() end)";
    let (status, _, errors) = result(&input(&global("two", script), &["hi"]));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/two.lua"]);
}

#[test]
fn a_file_of_bytecode() {
    let (status, _, errors) = result(&input(&global("bin", "\u{6}\u{3}\u{1}\u{2}mu"), &["hi"]));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/bin.lua"]);
}

#[test]
fn a_function_that_returns_nothing() {
    let config = global("a", "mu.on_input(function(line) end)");
    assert_eq!(clean(&input(&config, &["hi"])), "hi\n");
}

#[test]
fn a_function_that_drops_a_line() {
    let config = function("if line == 'secret plan' then return false end");
    assert_eq!(clean(&input(&config, &["secret plan", "hi"])), "hi\n");
}

#[test]
fn a_function_that_returns_a_number() {
    let config = global("a", "mu.on_input(function(line) return 7 end)");
    let (status, text, errors) = result(&input(&config, &["hi"]));
    assert_eq!((status, text.as_str()), (Some(0), ""));
    each_holds(&errors, 1, &["script a:", "hi"]);
}

#[test]
fn a_function_that_returns_true_or_a_table() {
    let body = "if line == 'yes' then return true end if line == 'tab' then return {} end";
    let (_, text, errors) = result(&input(&function(body), &["yes", "tab", "hi"]));
    assert_eq!(text, "hi\n");
    each_holds(&errors, 2, &["script a:"]);
}

#[test]
fn a_line_break_in_the_dry_run() {
    let (_, text, errors) = result(&input(&function(r"return 'say hi\nsay bye'"), &["hi"]));
    assert_eq!(text, "");
    each_holds(&errors, 1, &["a line break"]);
}

#[test]
fn a_refusal_in_the_dry_run() {
    let config = function("if line == 'x' then return mu.refuse('not here') end");
    let (status, text, errors) = result(&input(&config, &["x", "hi"]));
    assert_eq!((status, text.as_str()), (Some(0), "hi\n"));
    each_holds(&errors, 1, &["not here: x"]);
}

/// The base directory whose game `alpha` extends the user type `rp`, which extends `tinymux`.
fn with_user_type() -> Config {
    let game = "extends = \"rp\"\nhost = \"mux.example.org\"\nport = 4201\n";
    Config::base()
        .file("types/rp.toml", "extends = \"tinymux\"\n")
        .file("games/alpha.toml", game)
}

#[test]
fn one_script_in_each_layer() {
    let config = with_user_type()
        .file("scripts/characters/alpha/aria/c.lua", &adds(" c"))
        .file("scripts/games/alpha/g.lua", &adds(" g"))
        .file("scripts/global/o.lua", &adds(" o"))
        .file("scripts/types/rp/t.lua", &adds(" t"));
    assert_eq!(clean(&input(&config, &["x"])), "x c g o t\n");
}

#[test]
fn two_scripts_in_one_layer() {
    let config = global("9-b", &adds(" 9-b")).file("scripts/global/10-a.lua", &adds(" 10-a"));
    assert_eq!(clean(&input(&config, &["x"])), "x 10-a 9-b\n");
}

#[test]
fn a_script_that_replaces_the_script_of_a_type_runs_in_its_place() {
    let config = with_user_type()
        .file("scripts/types/rp/t.lua", &adds(" type"))
        .file("scripts/global/o.lua", &adds(" global"))
        .file("scripts/characters/alpha/aria/t.lua", &adds(" mine"));
    assert_eq!(clean(&input(&config, &["x"])), "x global mine\n");
}

#[test]
fn a_drop_ends_the_run() {
    let config = Config::base()
        .file(
            "scripts/characters/alpha/aria/a.lua",
            &on_input("return false"),
        )
        .file("scripts/global/b.lua", &on_input("mu.log.warn('called')"));
    assert_eq!(clean(&input(&config, &["x"])), "");
}

#[test]
fn a_name_that_is_the_start_of_another_name() {
    let config = global("a", &adds(" a")).file("scripts/global/a-x.lua", &adds(" a-x"));
    assert_eq!(clean(&input(&config, &["x"])), "x a-x a\n");
}

/// A script that returns the fields of `mu.world` with `|` between them.
const FIELDS: &str = "local w = mu.world
    return table.concat({ w.name, w.game, w.character, table.concat(w.types, ','), w.login }, '|')";

const LOGIN: &str = "[login]\nname = \"Aria\"\nsecret = \"env:MU_TEST_SECRET\"\n";

#[test]
fn the_fields_of_the_world() {
    let game = "extends = \"pennmush\"\nhost = \"mux.example.org\"\nport = 4201\n";
    let config = function(FIELDS)
        .file("games/alpha.toml", game)
        .file("characters/alpha/aria.toml", LOGIN);
    let text = clean(&input(&config, &["x"]));
    assert_eq!(text, "alpha/aria|alpha|aria|pennmush,tinymux|Aria\n");
}

/// The id of no world, which `mu.world.id` holds in a verb that asks no server.
const NO_ID: &str = "00000000000000000000000000\n";

#[test]
fn the_old_key_of_the_name_of_the_world() {
    let config = function("return mu.world.id .. '|' .. mu.world.name");
    let text = clean(&input(&config, &["x"]));
    assert_eq!(text, format!("{}|alpha/aria\n", NO_ID.trim_end()));
}

#[test]
fn a_verb_with_no_server() {
    let config = function("return mu.world.id");
    assert_eq!(clean(&input(&config, &["x"])), NO_ID);
}

#[test]
fn a_world_with_no_login() {
    let config = function("return tostring(mu.world.login)");
    assert_eq!(clean(&input(&config, &["x"])), "nil\n");
}

#[test]
fn the_keys_of_the_world_table() {
    let body = "local keys = {}
        for key in pairs(mu.world) do keys[#keys + 1] = key end
        table.sort(keys)
        return table.concat(keys, ',')";
    let config = function(body).file("characters/alpha/aria.toml", LOGIN);
    let env = [("MU_TEST_SECRET", Some("hunter2"))];
    let output = input_raw(&config, WORLD, b"x\n", &env);
    assert_eq!(clean(&output), "character,game,id,login,name,types\n");
}

#[test]
fn the_origin_of_a_line_from_a_client() {
    assert_eq!(
        clean(&input(&function("return origin"), &["x"])),
        "player\n"
    );
}

#[test]
fn the_names_that_a_script_has() {
    let tables = ["string", "table", "math", "utf8", "mu"];
    let absent = [
        "os",
        "debug",
        "coroutine",
        "bit32",
        "buffer",
        "vector",
        "getfenv",
        "setfenv",
        "loadstring",
        "collectgarbage",
        "newproxy",
        "gcinfo",
    ];
    let names = tables.iter().chain(&["require"]).chain(&absent);
    let list: Vec<String> = names
        .map(|name| format!("'{name}=' .. type({name})"))
        .collect();
    let body = format!("return table.concat({{ {} }}, ' ')", list.join(", "));
    let tables = tables.map(|name| format!("{name}=table"));
    let absent = absent.map(|name| format!("{name}=nil"));
    let expected = [
        tables.join(" "),
        "require=function".to_owned(),
        absent.join(" "),
    ]
    .join(" ");
    assert_eq!(
        clean(&input(&function(&body), &["x"])),
        format!("{expected}\n")
    );
}

/// The base directory with the script `a` of the character, of `text`, and the global script
/// `b`, which returns `tostring(seen)`.
fn seen_by_another(text: &str) -> Config {
    Config::base()
        .file("scripts/characters/alpha/aria/a.lua", text)
        .file("scripts/global/b.lua", &on_input("return tostring(seen)"))
}

#[test]
fn a_global_of_another_script() {
    assert_eq!(clean(&input(&seen_by_another("seen = 1"), &["x"])), "nil\n");
}

#[test]
fn a_script_cannot_reach_the_names_of_another_script() {
    let script = "pcall(function() rawset(getmetatable(_G).__index, 'seen', 1) end)";
    assert_eq!(clean(&input(&seen_by_another(script), &["x"])), "nil\n");
}

#[test]
fn an_error_on_one_line() {
    let config = function("if line == 'boom' then error('bad') end");
    let (status, text, errors) = result(&input(&config, &["boom", "hi", "boom"]));
    assert_eq!((status, text.as_str()), (Some(0), "hi\n"));
    each_holds(&errors, 2, &["script a:", "bad", "boom"]);
}

#[test]
fn an_endless_loop_in_a_call() {
    let config = function("while true do end").file("scripts/global/b.lua", &adds("!"));
    let (_, text, errors) = result(&input(&config, &["one", "two"]));
    assert_eq!(text, "two!\n");
    each_holds(&errors, 1, &["script a:", LIMIT]);
}

#[test]
fn an_endless_loop_inside_pcall() {
    let config = function("while true do pcall(function() while true do end end) end");
    let (_, text, errors) = result(&input(&config, &["one"]));
    assert_eq!(text, "");
    each_holds(&errors, 1, &["script a:", LIMIT]);
}

#[test]
fn a_call_under_the_limit() {
    let config = function("for i = 1, 1000 do end return line .. '!'");
    assert_eq!(clean(&input(&config, &["one", "two"])), "one!\ntwo!\n");
}

#[test]
fn an_endless_loop_at_the_load() {
    let (status, _, errors) = result(&input(&global("a", "while true do end"), &["one"]));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/a.lua", LIMIT]);
}

#[test]
fn a_loop_on_each_side_of_the_limit() {
    let body = "if line == 'low' then for i = 1, 990000 do end end
        if line == 'high' then for i = 1, 1010000 do end end";
    let (_, text, errors) = result(&input(&function(body), &["low", "high"]));
    assert_eq!(text, "low\n");
    each_holds(&errors, 1, &["script a:", LIMIT]);
}

#[test]
fn two_scripts_on_one_line_each_have_the_whole_limit() {
    let script =
        |name: &str| on_input(&format!("for i = 1, 600000 do end return line .. '{name}'"));
    let config = global("a", &script("a")).file("scripts/global/b.lua", &script("b"));
    assert_eq!(clean(&input(&config, &["x"])), "xab\n");
}

#[test]
fn a_slow_pattern() {
    let body = "return tostring(string.find(('a'):rep(40), ('a*'):rep(8) .. 'b'))";
    let config = function(body).file("scripts/global/b.lua", &adds("!"));
    let (_, text, errors) = result(&input(&config, &["one", "two"]));
    assert_eq!(text, "two!\n");
    each_holds(&errors, 1, &["script a:", LIMIT]);
}

const BIG_STRING: &str = "('x'):rep(32 * 1024 * 1024)";

#[test]
fn a_call_that_takes_too_much_memory() {
    let config = function(&format!("local big = {BIG_STRING}"));
    let (_, text, errors) = result(&input(&config, &["one", "two"]));
    assert_eq!(text, "two\n");
    each_holds(&errors, 1, &["script a:", "the memory limit"]);
}

#[test]
fn a_script_that_catches_the_memory_error() {
    let body = format!("pcall(function() return {BIG_STRING} end) return line .. '!'");
    assert_eq!(clean(&input(&function(&body), &["one"])), "one!\n");
}

#[test]
fn each_level_in_the_dry_run() {
    let body = "mu.log.debug('t') mu.log.info('t') mu.log.warn('t') mu.log.error('t') print('t')";
    let (status, text, errors) = result(&input(&function(body), &["hi"]));
    assert_eq!((status, text.as_str()), (Some(0), "hi\n"));
    let levels = ["debug", "info", "warn", "error", "info"];
    let expected = levels.map(|level| format!("mu world: warning: script a: {level}: t"));
    assert_eq!(errors, expected);
}

#[test]
fn a_long_text() {
    let config = function("mu.log.warn(('x'):rep(2000))");
    let (_, _, errors) = result(&input(&config, &["hi"]));
    each_holds(&errors, 1, &["script a:"]);
    assert_eq!(errors[0].matches('x').count(), 1024);
}

#[test]
fn the_time_is_a_number() {
    let body = "return type(mu.time()) .. ' ' .. tostring(mu.time() > 1700000000)";
    assert_eq!(clean(&input(&function(body), &["x"])), "number true\n");
}

#[test]
fn an_unknown_world() {
    let output = input_raw(&Config::base(), "nowhere/nobody", b"", &[]);
    let (status, _, errors) = result(&output);
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["nowhere/nobody"]);
}

#[test]
fn a_world_with_no_script() {
    assert_eq!(
        clean(&input(&Config::base(), &["one", "two"])),
        "one\ntwo\n"
    );
}

#[test]
fn a_script_that_keeps_a_count() {
    let script = "local count = 0
        mu.on_input(function(line) count = count + 1 return line .. count end)";
    assert_eq!(clean(&input(&global("a", script), &["x", "x"])), "x1\nx2\n");
}

#[test]
fn a_script_that_does_not_load() {
    let config = global("bad", "local x = 1\n\nmu.on_input(function(line")
        .file("scripts/global/good.lua", &adds("!"));
    let (status, text, errors) = result(&input(&config, &["hi"]));
    assert_eq!((status, text.as_str()), (Some(1), "hi!\n"));
    each_holds(&errors, 1, &["scripts/global/bad.lua:3:"]);
}

#[test]
fn a_carriage_return_in_a_line() {
    let output = input_raw(&Config::base(), WORLD, b"h\ri\n", &[]);
    assert_eq!(clean(&output), "hi\n");
}

#[test]
fn a_layer_disables_an_inherited_script() {
    let config =
        global("a", &adds("!")).file("characters/alpha/aria.toml", "disable.scripts = [\"a\"]\n");
    assert_eq!(clean(&input(&config, &["hi"])), "hi\n");
}

#[test]
fn a_layer_replaces_an_inherited_script() {
    let config = global("a", &adds("!")).file("scripts/games/alpha/a.lua", &adds("?"));
    assert_eq!(clean(&input(&config, &["hi"])), "hi?\n");
}

#[test]
fn a_global_script_with_no_global_file() {
    let config = global("a", &adds("!"));
    assert!(!config.path().join("global.toml").exists());
    assert_eq!(clean(&input(&config, &["hi"])), "hi!\n");
}

#[test]
fn a_script_requires_the_module_mux() {
    let config = function("return type(require('@mu/mux'))");
    assert_eq!(clean(&input(&config, &["x"])), "table\n");
}

#[test]
fn an_unknown_module_at_the_load() {
    let (status, _, errors) = result(&input(&global("a", "require('@mu/none')"), &["x"]));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/a.lua", "@mu/none"]);
}

#[test]
fn a_path_of_the_configuration_directory() {
    let config = global("a", "require('./lib')").file("scripts/global/lib.lua", "return {}");
    let (status, _, errors) = result(&input(&config, &["x"]));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/a.lua", "./lib"]);
}

#[test]
fn an_unknown_module_in_a_call() {
    let (_, text, errors) = result(&input(&function("require('@mu/none')"), &["x"]));
    assert_eq!(text, "");
    each_holds(&errors, 1, &["script a:", "@mu/none", "x"]);
}

#[test]
fn a_name_that_is_not_a_string() {
    let config = function("if line == 'n' then require(7) else require(nil) end");
    let (_, text, errors) = result(&input(&config, &["n", "z"]));
    assert_eq!(text, "");
    each_holds(&errors, 2, &["script a:"]);
    assert!(errors[0].contains("number"), "{}", errors[0]);
    assert!(errors[1].contains("nil"), "{}", errors[1]);
}

#[test]
fn two_calls_in_one_script() {
    let config = function("return tostring(require('@mu/mux') == require('@mu/mux'))");
    assert_eq!(clean(&input(&config, &["x"])), "true\n");
}

#[test]
fn a_value_set_in_the_copy_of_another_script() {
    let config = Config::base()
        .file(
            "scripts/characters/alpha/aria/a.lua",
            "require('@mu/mux').seen = 1",
        )
        .file(
            "scripts/global/b.lua",
            &on_input("return tostring(require('@mu/mux').seen)"),
        );
    assert_eq!(clean(&input(&config, &["x"])), "nil\n");
}

/// The base directory with the global script `a`, whose input function has the body `body`
/// after `local mux = require('@mu/mux')`.
fn with_mux(body: &str) -> Config {
    function(&format!("local mux = require('@mu/mux') {body}"))
}

/// The base directory with a script that returns the fields of `mux.<name>(line)`: the
/// command, the names joined by `|`, the mark and the text, joined by `/`.
fn fields_of(name: &str) -> Config {
    with_mux(&format!(
        "local m = mux.{name}(line)
         return m.command .. '/' .. table.concat(m.names, '|') .. '/' .. tostring(m.mark) .. '/' .. m.text"
    ))
}

/// The stdout of `config` on `lines`, as lines.
fn lines_of(config: &Config, lines: &[&str]) -> Vec<String> {
    clean(&input(config, lines))
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn a_page_with_a_pose() {
    assert_eq!(
        lines_of(&fields_of("page"), &["P Bob=:waves"]),
        ["P/Bob/:/waves"]
    );
}

#[test]
fn a_mark_after_spaces() {
    assert_eq!(
        lines_of(&fields_of("page"), &["p Bob = ;'s hat"]),
        ["p/Bob/;/'s hat"]
    );
}

#[test]
fn a_text_with_a_second_equals_sign() {
    assert_eq!(
        lines_of(&fields_of("page"), &["page Bob=a=b"]),
        ["page/Bob/nil/a=b"]
    );
}

#[test]
fn lines_that_are_not_a_page() {
    let lines = ["p hi", "p =hi", "page/noeval Bob=hi", "pose Bob=hi", "p"];
    let config = with_mux("return tostring(mux.page(line))");
    assert_eq!(lines_of(&config, &lines), ["nil"; 5]);
}

#[test]
fn names_with_spaces() {
    let config = with_mux("return table.concat(mux.page(line).names, '|')");
    let lines = ["p Bob  Ann=hi", "p Jo Ann, Bob=hi", "p ,Bob,=hi"];
    assert_eq!(lines_of(&config, &lines), ["Bob|Ann", "Jo Ann|Bob", "Bob"]);
}

#[test]
fn a_name_with_a_long_run_of_spaces() {
    let config = with_mux("return table.concat(mux.page(line).names, '|')");
    let spaces = " ".repeat(5_000);
    let line = format!("p a{spaces}b,c=hi");
    assert_eq!(lines_of(&config, &[&line]), [format!("a{spaces}b|c")]);
}

#[test]
fn a_list_of_commas() {
    let config = with_mux("return tostring(mux.page(line))");
    assert_eq!(lines_of(&config, &["p , ,=hi"]), ["nil"]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    /// Each case gives many lists to one process.
    #[test]
    fn the_parser_splits_as_the_module_mux(
        lists in prop::collection::vec("[ab, \t\u{a0}]{0,12}", 200)
    ) {
        let config = with_mux(
            "local m = mux.page(line) return if m then table.concat(m.names, '|') else 'nil'",
        );
        let lines: Vec<String> = lists.iter().map(|list| format!("page {list}=hi")).collect();
        let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
        let parsed: Vec<String> = lines
            .iter()
            .map(|line| {
                let list = NameList::parse(line, &["page"]).expect("a page");
                let parts: Vec<&str> = list.parts().into_iter().map(|part| &line[part]).collect();
                if parts.is_empty() { "nil".to_owned() } else { parts.join("|") }
            })
            .collect();
        prop_assert_eq!(lines_of(&config, &lines), parsed);
    }
}

#[test]
fn names_joined_for_pennmush() {
    let config = with_mux(r#"return mux.join({"Jo Ann", "Bob"}, " ", true)"#);
    assert_eq!(lines_of(&config, &["x"]), [r#""Jo Ann" Bob"#]);
}

#[test]
fn names_joined_with_commas() {
    let config = with_mux(r#"return mux.join({"Jo Ann", "Bob"}, ",", false)"#);
    assert_eq!(lines_of(&config, &["x"]), ["Jo Ann,Bob"]);
}

#[test]
fn a_whisper_with_a_pose() {
    assert_eq!(
        lines_of(&fields_of("whisper"), &["whisper Bob,Ann=;'s here"]),
        ["whisper/Bob|Ann/;/'s here"]
    );
}

#[test]
fn a_bare_w() {
    let config = with_mux("return tostring(mux.whisper(line))");
    assert_eq!(lines_of(&config, &["w", "w hi"]), ["nil"; 2]);
}

#[test]
fn a_pose_with_no_space() {
    let config = with_mux("local m = mux.pose(line) return m.mark .. '/' .. m.text");
    assert_eq!(lines_of(&config, &[";'s here"]), [";/'s here"]);
}

/// The base directory with a script that returns the form and the text of `mux.emit(line)`,
/// joined by `/`.
fn emit_fields() -> Config {
    with_mux("local m = mux.emit(line) return m.form .. '/' .. m.text")
}

#[test]
fn the_backslash_forms() {
    let lines = [r"\hi", r"\ hi", r"\\hi", r"\\ hi"];
    assert_eq!(lines_of(&emit_fields(), &lines), [r"\/hi"; 4]);
}

#[test]
fn the_word_forms() {
    assert_eq!(
        lines_of(&emit_fields(), &["EMIT hi", "@emit hi"]),
        ["emit/hi", "@emit/hi"]
    );
}

#[test]
fn lines_that_are_not_an_emit() {
    let config = with_mux("return tostring(mux.emit(line))");
    let lines = ["emit", "emitter hi", "@emit/room hi"];
    assert_eq!(lines_of(&config, &lines), ["nil"; 3]);
}

/// The built-in types.
const TYPES: [&str; 5] = ["tinymux", "pennmush", "rhostmush", "aresmush", "evennia"];

/// The base directory whose game `alpha` extends the built-in type `name`.
fn of_type(name: &str) -> Config {
    Config::base().file(
        "games/alpha.toml",
        &BASE_GAME.replace("\"tinymux\"", &format!("\"{name}\"")),
    )
}

#[test]
fn emit_on_tinymux() {
    assert_eq!(
        lines_of(&of_type("tinymux"), &["emit hi", "@emit hi", r"\hi"]),
        ["@emit hi", "@emit hi", r"\hi"]
    );
}

#[test]
fn emit_on_pennmush() {
    assert_eq!(lines_of(&of_type("pennmush"), &["Emit hi"]), ["@emit hi"]);
}

#[test]
fn a_list_with_commas_on_pennmush() {
    assert_eq!(
        lines_of(
            &of_type("pennmush"),
            &[
                "p Jo Ann,Bob=:waves",
                "page Bob Ann=hi",
                r#"p "Jo Ann" Bob=hi"#,
                "p Bob= :waves"
            ]
        ),
        [
            r#"p "Jo Ann" Bob=:waves"#,
            "page Bob Ann=hi",
            r#"p "Jo Ann" Bob=hi"#,
            "p Bob= :waves"
        ]
    );
}

#[test]
fn a_list_with_commas_on_tinymux() {
    assert_eq!(
        lines_of(
            &of_type("tinymux"),
            &[
                "p Jo Ann,=hi",
                "page Jo Ann, Bob=:waves",
                "p Bob Ann=hi",
                r#"p "Jo Ann", Bob=hi"#,
                "p hello, you",
            ]
        ),
        [
            r#"p "Jo Ann"=hi"#,
            r#"page "Jo Ann" Bob=:waves"#,
            "p Bob Ann=hi",
            r#"p "Jo Ann", Bob=hi"#,
            "p hello, you",
        ]
    );
}

#[test]
fn a_whisper_with_commas_on_tinymux_and_its_children() {
    let lines = [
        "w Jo Ann, Bob=hi",
        "w Bob=hi",
        r#"whisper "Jo Ann", Bob=;'s hat"#,
        "whisper Jo Ann,=;'s hat",
    ];
    for name in ["tinymux", "pennmush", "rhostmush"] {
        assert_eq!(
            lines_of(&of_type(name), &lines),
            [
                r#"w "Jo Ann" Bob=hi"#,
                "w Bob=hi",
                r#"whisper "Jo Ann", Bob=;'s hat"#,
                r#"whisper "Jo Ann"=;'s hat"#,
            ],
            "{name}"
        );
    }
}

#[test]
fn emit_on_rhostmush() {
    assert_eq!(
        lines_of(&of_type("rhostmush"), &[r"\hi", r"\\hi", "emit hi"]),
        [r"\\hi", r"\\hi", "@emit hi"]
    );
}

#[test]
fn a_page_on_rhostmush() {
    assert_eq!(
        lines_of(&of_type("rhostmush"), &["p Bob, Ann=hi", "p Bob Ann=hi"]),
        ["p Bob,Ann=hi", "p Bob Ann=hi"]
    );
}

#[test]
fn a_name_with_a_space_on_rhostmush() {
    assert_eq!(
        lines_of(
            &of_type("rhostmush"),
            &[
                "p Jo Ann,=hi",
                "p Jo Ann, Bob=:waves",
                r#"p "Jo Ann",Bob=hi"#
            ]
        ),
        [
            r#"p "Jo Ann"=hi"#,
            r#"p "Jo Ann",Bob=:waves"#,
            r#"p "Jo Ann",Bob=hi"#
        ]
    );
}

#[test]
fn a_name_with_a_space_on_aresmush() {
    let lines = ["p Jo Ann,Bob=hi", "look"];
    let (status, text, errors) = result(&input(&of_type("aresmush"), &lines));
    assert_eq!((status, text.as_str()), (Some(0), "look\n"));
    each_holds(&errors, 1, &["AresMUSH has no name with a space."]);
    assert!(errors[0].contains(lines[0]), "{}", errors[0]);
}

#[test]
fn a_list_with_commas_on_aresmush() {
    let lines = ["p Bob,Ann=;'s here", "emit hi", "@emit hi", "w Bob=hi"];
    assert_eq!(
        lines_of(&of_type("aresmush"), &lines),
        ["p Bob Ann=;'s here", "emit hi", "@emit hi", "w Bob=hi"]
    );
}

#[test]
fn poses_on_evennia() {
    assert_eq!(
        lines_of(
            &of_type("evennia"),
            &[";'s here", ";,", ";s here", ":waves"]
        ),
        [":'s here", ":,", ";s here", ":waves"]
    );
}

#[test]
fn pages_on_evennia() {
    let lines = [
        "p Bob Ann=hi",
        "PAGE Bob=:waves",
        "p Bob=hi; bye",
        "p Bob=:a;b",
        "p hi",
        "p",
    ];
    assert_eq!(
        lines_of(&of_type("evennia"), &lines),
        [
            "page Bob,Ann = hi",
            "page Bob = :waves",
            "page Bob = hi; bye",
            "page Bob = :a;b",
            "p hi",
            "p"
        ]
    );
}

#[test]
fn a_pose_with_no_space_in_a_page_on_evennia() {
    let lines = ["p Bob=;'s hat", "p Bob= ;'s hat", "p Bob=;s hat", "p Bob=;"];
    assert_eq!(
        lines_of(&of_type("evennia"), &lines),
        [
            "page Bob = :'s hat",
            "page Bob = :'s hat",
            "page Bob = :s hat",
            "page Bob = :"
        ]
    );
}

#[test]
fn pages_with_a_pose_and_no_name_on_evennia() {
    let lines = [
        "p ;'s hat",
        "PAGE  ;s hat",
        "p ;",
        "p :waves",
        "p ;'s a=b",
        "w ;'s hat",
        " p ;x",
    ];
    assert_eq!(
        lines_of(&of_type("evennia"), &lines),
        [
            "page :'s hat",
            "page :s hat",
            "page :",
            "p :waves",
            "page ;'s,a = b",
            "w ;'s hat",
            " p ;x"
        ]
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]

    /// Each case gives many lines to one process. A line with no `=` changes only if it is a page
    /// whose text starts with `;`.
    #[test]
    fn any_line_without_an_equals_sign_on_evennia(
        parts in prop::collection::vec(
            ("p|page|P|w|pa|pose", "[ \t]{0,2}", "[;:a-z ']{0,12}"),
            200,
        )
    ) {
        let lines: Vec<String> = parts
            .iter()
            .map(|(word, space, rest)| format!("{word}{space}{rest}"))
            .collect();
        // The oracle reads the line, because a word and a rest with no space join into one word.
        let expected: Vec<String> = lines
            .iter()
            .map(|line| {
                line.split_once([' ', '\t'])
                    .filter(|(word, _)| {
                        word.eq_ignore_ascii_case("p") || word.eq_ignore_ascii_case("page")
                    })
                    .and_then(|(_, argument)| argument.trim_start().strip_prefix(';'))
                    .map_or_else(|| line.clone(), |text| format!("page :{text}"))
            })
            .collect();
        let given: Vec<&str> = lines.iter().map(String::as_str).collect();
        prop_assert_eq!(lines_of(&of_type("evennia"), &given), expected);
    }
}

#[test]
fn whispers_on_evennia() {
    assert_eq!(
        lines_of(&of_type("evennia"), &["w Bob Ann=hi", "w", "whisper hi"]),
        ["whisper Bob,Ann = hi", "w", "whisper hi"]
    );
}

#[test]
fn a_pose_in_a_whisper_on_evennia() {
    let lines = ["w Bob=:waves", "w Bob=;'s hat", "w Bob = :waves"];
    let (_, text, errors) = result(&input(&of_type("evennia"), &lines));
    assert_eq!(text, "");
    each_holds(&errors, 3, &["Evennia has no pose in a whisper."]);
}

#[test]
fn emits_on_evennia() {
    assert_eq!(
        lines_of(&of_type("evennia"), &[r"\hi", "emit hi", "@emit hi"]),
        [r"\hi", "emit hi", "@emit hi"]
    );
}

#[test]
fn other_lines_on_each_type() {
    let lines = [
        "p",
        "p hi",
        "p =hi",
        "p , ,=hi",
        "page/noeval Bob=hi",
        "w hi",
        "r Bob=hi",
        "emit",
        "emitter hi",
        "@emit/room hi",
        ";s here",
        "pose Bob=hi",
    ];
    for name in TYPES {
        assert_eq!(lines_of(&of_type(name), &lines), lines, "{name}");
    }
}

/// The words that `AresMUSH` takes and the module `@mu/mux` does not. Its names hold no space.
const UNREAD: [(&str, &str); 2] = [("aresmush", "pm"), ("aresmush", "tell")];

#[test]
fn the_name_commands_reach_a_script() {
    for name in TYPES {
        let config = of_type(name);
        let layers: Box<dyn LayerSource> = Box::new(TomlDirSource::new(config.path()));
        let worlds = resolve(&[&*layers]).unwrap();
        for command in worlds[0].names.commands() {
            let line = format!("{command} Bob, Ann=hi");
            let changed = lines_of(&config, &[&line]) != [line.as_str()];
            assert_eq!(
                changed,
                !UNREAD.contains(&(name, command.as_str())),
                "{name}: {command}"
            );
        }
    }
}

#[test]
fn a_long_line_on_each_type() {
    let long = "a".repeat(65_536);
    let page = format!("p Bob={}", &long[6..]);
    for name in TYPES {
        let text = clean(&input(&of_type(name), &[&long, &page]));
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2, "{name}");
        assert_eq!(lines[0], long, "{name}");
        let rewritten = format!("page Bob = {}", &long[6..]);
        let expected = if name == "evennia" { &rewritten } else { &page };
        assert_eq!(&lines[1], expected, "{name}");
    }
}

#[test]
fn a_game_turns_the_page_script_off() {
    let config = of_type("evennia").file(
        "games/alpha.toml",
        &BASE_GAME.replace(
            "\"tinymux\"",
            "\"evennia\"\ndisable.scripts = [\"mux-page\"]",
        ),
    );
    assert_eq!(
        lines_of(&config, &["p Bob=hi", "w Bob=hi"]),
        ["p Bob=hi", "whisper Bob = hi"]
    );
}

/// A game on `evennia`, with the script `mux-page` off in the global file.
fn no_page_script() -> Config {
    of_type("evennia").file("global.toml", "disable.scripts = [\"mux-page\"]\n")
}

#[test]
fn a_built_in_script_off_for_each_world() {
    assert_eq!(lines_of(&no_page_script(), &["p Bob=hi"]), ["p Bob=hi"]);
}

#[test]
fn a_game_script_with_the_disabled_name() {
    let config = no_page_script().file("scripts/games/alpha/mux-page.lua", &adds("!"));
    assert_eq!(lines_of(&config, &["p Bob=hi"]), ["p Bob=hi!"]);
}

/// The game script that turns each emit in the form `\` into `\\`, a space and the text.
const BACKSLASH_EMIT: &str = r#"local mux = require("@mu/mux")

mu.on_input(function(line)
    local emit = mux.emit(line)
    if emit and emit.form == "\\" then
        return "\\\\ " .. emit.text
    end
end)
"#;

#[test]
fn a_game_replaces_the_emit_script() {
    let config = of_type("evennia").file("scripts/games/alpha/mux-emit.lua", BACKSLASH_EMIT);
    assert_eq!(
        lines_of(&config, &[r"\hi", r"\\ hi", "emit hi"]),
        [r"\\ hi", r"\\ hi", "emit hi"]
    );
}

#[test]
fn a_pennmush_game_replaces_the_emit_script_of_tinymux() {
    let config = of_type("pennmush").file(
        "scripts/games/alpha/mux-emit.lua",
        "mu.on_input(function() end)",
    );
    assert_eq!(lines_of(&config, &["emit hi"]), ["emit hi"]);
}

// `mu world input --idle`.

/// Runs `mu world input alpha/aria --idle --config <dir>`, with a stdin line that the verb
/// must not read.
fn idle(config: &Config) -> Output {
    let dir = config.path().to_str().unwrap();
    mu_stdin(
        &["world", "input", WORLD, "--idle", "--config", dir],
        &[],
        b"from stdin\n",
    )
}

/// A script whose idle function has the body `body`.
fn on_idle(body: &str) -> String {
    format!("mu.on_idle(function(line) {body} end)")
}

#[test]
fn a_second_idle_function() {
    let script = "mu.on_idle(function() end)\nmu.on_idle(function() end)";
    let (status, _, errors) = result(&idle(&global("two", script)));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/two.lua"]);
}

#[test]
fn an_idle_function_that_is_not_a_function() {
    let (status, _, errors) = result(&idle(&global("a", "mu.on_idle(5)")));
    assert_eq!(status, Some(1));
    each_holds(&errors, 1, &["scripts/global/a.lua:1:", "number"]);
}

#[test]
fn an_idle_function_replaces_the_line() {
    let config = global("a", &on_idle("return line .. ' x'"));
    assert_eq!(clean(&idle(&config)), "@@ x\n");
}

#[test]
fn the_idle_functions_run_from_the_character_to_the_type() {
    let config = global("g", &on_idle("return line .. ' g'")).file(
        "scripts/characters/alpha/aria/c.lua",
        &on_idle("return 'IDLE'"),
    );
    assert_eq!(clean(&idle(&config)), "IDLE g\n");
}

#[test]
fn an_idle_function_returns_a_refusal() {
    let config = global("a", &on_idle("return mu.refuse('no')"));
    let (status, text, errors) = result(&idle(&config));
    assert_eq!((status, text.as_str()), (Some(0), ""));
    each_holds(&errors, 1, &["script a: "]);
}

#[test]
fn an_idle_function_returns_an_empty_line() {
    let config = global("a", &on_idle("return ''"));
    assert_eq!(clean(&idle(&config)), "");
}

#[test]
fn the_idle_command_of_the_type() {
    let game = BASE_GAME.replace("tinymux", "aresmush");
    let config = Config::base().file("games/alpha.toml", &game);
    assert_eq!(clean(&idle(&config)), "keepalive\n");
}

#[test]
fn a_world_with_no_anti_idle_command() {
    let game = BASE_GAME.replace("tinymux", "plain");
    let config = Config::base()
        .file("types/plain.toml", "")
        .file("games/alpha.toml", &game);
    let (status, text, errors) = result(&idle(&config));
    assert_eq!((status, text.as_str()), (Some(1), ""));
    each_holds(&errors, 1, &["anti_idle.command"]);
}

#[test]
fn an_idle_skip() {
    let config = global("a", &on_idle("return false"));
    assert_eq!(clean(&idle(&config)), "");
}

// The dry run on a terminal.

/// The configuration whose script replaces each line with an escape sequence, a C1 character and
/// a tab, and whose anti-idle command holds an escape sequence.
fn escapes() -> Config {
    let game = format!("{BASE_GAME}\n[anti_idle]\ncommand = \"a\\u001b[2Kb\"\n");
    function(r"return 'a\tb\27[2K\194\155c'").file("games/alpha.toml", &game)
}

/// The exact line of the script of [`escapes`], and as a terminal gets it.
const LINE: (&str, &str) = ("a\tb\u{1b}[2K\u{9b}c", "a\tb\u{fffd}[2K\u{fffd}c");

/// The exact anti-idle command of [`escapes`], and as a terminal gets it.
const COMMAND: (&str, &str) = ("a\u{1b}[2Kb", "a\u{fffd}[2Kb");

/// Asserts that the terminal of `verb` shows `text`, with no ESC and no U+009B in its output, and
/// that the verb ends with the status 0.
async fn shows(mut verb: PtyVerb, text: &str) {
    verb.wait_text(text).await;
    assert_eq!(verb.exit_code().await, 0);
    let shown = String::from_utf8(verb.output()).unwrap();
    assert!(
        !shown.contains(['\u{1b}', '\u{9b}']),
        "no escape character: {shown:?}"
    );
}

#[tokio::test]
async fn an_escape_sequence_on_a_terminal() {
    let config = escapes();
    let dir = config.path().to_str().unwrap();
    let mut verb = PtyVerb::start(&["world", "input", WORLD, "--config", dir]);
    verb.type_text("hi\n\u{4}");
    shows(verb, LINE.1).await;
}

#[tokio::test]
async fn an_anti_idle_escape_sequence_on_a_terminal() {
    let config = escapes();
    let dir = config.path().to_str().unwrap();
    let verb = PtyVerb::start(&["world", "input", WORLD, "--idle", "--config", dir]);
    shows(verb, COMMAND.1).await;
}

#[test]
fn an_escape_sequence_in_a_pipe() {
    assert_eq!(clean(&input(&escapes(), &["hi"])), format!("{}\n", LINE.0));
}

#[test]
fn an_anti_idle_escape_sequence_in_a_pipe() {
    assert_eq!(clean(&idle(&escapes())), format!("{}\n", COMMAND.0));
}

#[tokio::test]
async fn a_pipe_on_stdin_and_a_terminal_on_stdout() {
    let config = escapes();
    let script = r#"printf 'hi\n' | "$0" world input "$1" --config "$2""#;
    let verb = PtyVerb::start_shell(script, &[WORLD, config.path().to_str().unwrap()]);
    shows(verb, LINE.1).await;
}

#[tokio::test]
async fn a_file_on_stdout_and_a_terminal_on_the_other_streams() {
    let config = escapes();
    let dir = config.path().to_str().unwrap();
    let out = config.path().join("out.txt");
    let script = r#""$0" world input "$1" --idle --config "$2" > "$3""#;
    let mut verb = PtyVerb::start_shell(script, &[WORLD, dir, out.to_str().unwrap()]);
    assert_eq!(verb.exit_code().await, 0);
    assert_eq!(
        std::fs::read_to_string(out).unwrap(),
        format!("{}\n", COMMAND.0)
    );
}
