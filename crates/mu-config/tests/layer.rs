//! The fields of a client layer.

use std::collections::BTreeSet;

use mu_config::{
    ClientLayer, CountLabels, CountPart, EditorCounts, EditorTargetTable, FIELD_PATHS, Label,
    Segment,
};

/// The path of each value of `table` that is not a table, with `.` between the parts.
fn paths(prefix: &str, table: &toml::Table, all: &mut BTreeSet<String>) {
    for (key, value) in table {
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match value {
            toml::Value::Table(inner) => paths(&path, inner, all),
            _ => {
                all.insert(path);
            }
        }
    }
}

#[test]
fn the_defaults_set_each_field_path() {
    let value = toml::Value::try_from(ClientLayer::defaults()).unwrap();
    let mut fields = BTreeSet::new();
    paths("", value.as_table().unwrap(), &mut fields);
    // The fields of the built-in theme and the default keys have paths of their own.
    fields.retain(|path| !path.starts_with("theme.") && !path.starts_with("keys."));
    let wanted: BTreeSet<String> = FIELD_PATHS.iter().map(ToString::to_string).collect();
    assert_eq!(fields, wanted);
}

#[test]
fn the_defaults_pass_the_check() {
    assert_eq!(mu_config::check_fields(&ClientLayer::defaults()), Ok(()));
}

fn aria() -> mu_config::WorldName {
    "alpha/aria".parse().expect("a world name")
}

fn label(text: &str) -> Label {
    Label::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn label_error(text: &str) -> String {
    Label::parse(text)
        .expect_err("the label is bad")
        .to_string()
}

#[test]
fn a_label_with_the_number() {
    assert_eq!(label("{number}:{character}").render(&aria(), 2), "2:aria");
}

#[test]
fn the_game_and_the_character() {
    assert_eq!(label("{character}@{game}").render(&aria(), 1), "aria@alpha");
}

#[test]
fn the_default_label_is_the_world() {
    assert_eq!(Label::default(), label(mu_config::LABEL_DEFAULT));
    assert_eq!(Label::default().render(&aria(), 1), "alpha/aria");
}

#[test]
fn braces() {
    assert_eq!(label("{{{world}}}").render(&aria(), 1), "{alpha/aria}");
}

#[test]
fn an_unknown_label_field() {
    let text = label_error("{mood}");
    assert!(text.contains("mood"), "{text}");
}

#[test]
fn an_open_brace() {
    let text = label_error("{world");
    assert!(text.contains('{'), "{text}");
}

#[test]
fn a_lone_closing_brace() {
    let text = label_error("world}");
    assert!(text.contains('}'), "{text}");
}

#[test]
fn an_empty_label() {
    let text = label_error("");
    assert!(text.contains("1 to 64"), "{text}");
}

#[test]
fn a_label_too_long() {
    let text = label_error(&"a".repeat(65));
    assert!(text.contains("65"), "{text}");
}

#[test]
fn a_label_of_64_characters() {
    assert!(Label::parse(&"a".repeat(64)).is_ok());
}

#[test]
fn a_label_of_64_wide_characters() {
    let text = "é".repeat(64);
    assert_eq!(text.len(), 128);
    assert!(Label::parse(&text).is_ok());
}

#[test]
fn an_unknown_segment() {
    let text = Segment::check(&["mood"]).expect_err("mood").to_string();
    assert!(text.contains("mood"), "{text}");
}

#[test]
fn a_segment_twice() {
    let text = Segment::check(&["idle", "idle"])
        .expect_err("twice")
        .to_string();
    assert!(text.contains("idle"), "{text}");
}

#[test]
fn the_segments_of_a_list() {
    assert_eq!(
        Segment::check(&["world", "state", "notice"]),
        Ok(Segment::LEFT_DEFAULT.to_vec())
    );
}

#[test]
fn a_layer_reads_the_modal_table_inside_keys() {
    let layer: ClientLayer =
        toml::from_str("[keys]\n\"alt+n\" = \"world-next\"\n\n[keys.modal]\nq = \"modal-close\"\n")
            .unwrap();
    let tables = mu_config::key_tables(&layer.keys.unwrap()).unwrap();
    assert_eq!(
        (
            tables.panes.get("alt+n").map(String::as_str),
            tables.modal.get("q").map(String::as_str)
        ),
        (Some("world-next"), Some("modal-close"))
    );
}

#[test]
fn a_number_in_keys_names_what_goes_there() {
    let error = toml::from_str::<ClientLayer>("[keys]\nesc = 1\n").expect_err("a number");
    let text = error.to_string();
    assert!(
        text.contains("the name of an entry, or the table keys.modal")
            && !text.contains("untagged"),
        "{text}"
    );
}

#[test]
fn a_number_in_the_modal_table_asks_for_a_string() {
    let error = toml::from_str::<ClientLayer>("[keys.modal]\nesc = 1\n").expect_err("a number");
    let text = error.to_string();
    assert!(
        text.contains("expected a string") && !text.contains("untagged"),
        "{text}"
    );
}

/// The path and the reason of the bad field of the layer of `text`, or none for a good layer.
fn counts_fault(text: &str) -> Option<(String, String)> {
    let layer: ClientLayer = toml::from_str(text).expect("a client layer");
    mu_config::check_fields(&layer)
        .err()
        .map(|(path, error)| (path, error.to_string()))
}

#[test]
fn editor_counts_defaults() {
    let counts = ClientLayer::defaults()
        .editor_counts
        .expect("the defaults hold the table")
        .counts();

    assert_eq!(counts, Ok(EditorCounts::default()));
    assert_eq!(EditorCounts::default().show, CountPart::ALL);
    assert_eq!(EditorCounts::default().labels, CountLabels::Words);
}

#[test]
fn a_layer_sets_one_field_alone() {
    let layer: ClientLayer =
        toml::from_str("[editor-counts]\nshow = [\"lines\"]\n").expect("a client layer");
    let table = toml::Value::try_from(layer).expect("a table");

    assert_eq!(
        table["editor-counts"].as_table(),
        Some(&toml::toml! { show = ["lines"] })
    );
}

#[test]
fn an_unknown_count_is_bad() {
    let (path, reason) =
        counts_fault("[editor-counts]\nshow = [\"bytes\"]\n").expect("the layer is bad");

    assert_eq!(path, "editor-counts.show");
    assert!(reason.contains("bytes"), "{reason}");
}

#[test]
fn a_count_twice_is_bad() {
    let (path, reason) =
        counts_fault("[editor-counts]\nshow = [\"chars\", \"chars\"]\n").expect("the layer is bad");

    assert_eq!(path, "editor-counts.show");
    assert!(reason.contains("chars"), "{reason}");
}

#[test]
fn an_unknown_label_form_is_bad() {
    let (path, reason) =
        counts_fault("[editor-counts]\nlabels = \"short\"\n").expect("the layer is bad");

    assert_eq!(path, "editor-counts.labels");
    assert!(reason.contains("short"), "{reason}");
}

#[test]
fn a_wrong_type_or_field_is_bad() {
    for text in [
        "[editor-counts]\nshow = \"chars\"\n",
        "[editor-counts]\nlabels = 1\n",
        "[editor-counts]\ncolour = \"red\"\n",
    ] {
        assert!(toml::from_str::<ClientLayer>(text).is_err(), "{text}");
    }
}

/// The fault of a layer whose `[editor-target]` holds `fields`.
fn target_fault(fields: &str) -> Option<(String, String)> {
    counts_fault(&format!("[editor-target]\n{fields}\n"))
}

#[test]
fn a_setting_of_64_and_65_characters() {
    for field in ["label", "new-page", "no-target", "draft-mark"] {
        // A label holds its field, which is 5 characters of the text.
        let tab = if field == "label" { "{tab}" } else { "abcde" };
        let text = |length: usize| format!("{field} = \"{tab}{}\"", "é".repeat(length - 5));
        assert_eq!(target_fault(&text(64)), None, "{field}");
        let path = target_fault(&text(65)).map(|(path, _)| path);
        assert_eq!(path, Some(format!("editor-target.{field}")));
    }
}

#[test]
fn a_control_character() {
    for field in ["label", "new-page", "no-target", "draft-mark"] {
        let path = target_fault(&format!("{field} = \"{{tab}}\\u001b\"")).map(|(path, _)| path);
        assert_eq!(path, Some(format!("editor-target.{field}")));
    }
}

#[test]
fn a_label_with_two_tab_fields() {
    for label in ["{tab} {tab}", "reply", "{world}"] {
        let path = target_fault(&format!("label = \"{label}\"")).map(|(path, _)| path);
        assert_eq!(path.as_deref(), Some("editor-target.label"), "{label}");
    }
}

#[test]
fn an_empty_draft_mark() {
    let table: EditorTargetTable = toml::from_str("draft-mark = \"\"").expect("the table");
    let target = table.target().expect("a good table");
    assert_eq!(target.draft_mark, "");
    assert_eq!(target.label.render("Bob"), "to Bob");
}
