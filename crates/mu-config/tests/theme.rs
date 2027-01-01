//! The theme of the client: the values of a color, the built-in theme, and the check of the
//! table `[theme]` of a layer.

use std::collections::BTreeMap;

use mu_config::theme::{Color, Part, Style, Theme, ThemeValue};
use mu_config::{ClientLayer, check_fields};
use proptest::prelude::*;

fn text(value: &str) -> ThemeValue {
    ThemeValue::Text(value.to_owned())
}

/// The color of the TOML value `value`, as the field `fg` of a file writes it.
fn color_of(value: &str) -> Result<Color, String> {
    let table: toml::Table = toml::from_str(&format!("fg = {value}")).expect("a TOML value");
    let value: ThemeValue = table["fg"].clone().try_into().expect("a theme value");
    Color::parse(&value).map_err(|error| error.reason)
}

#[test]
fn a_name() {
    assert_eq!(color_of("\"red\""), Ok(Color::Named(1)));
}

#[test]
fn a_bright_name() {
    assert_eq!(color_of("\"bright-cyan\""), Ok(Color::Named(14)));
}

#[test]
fn an_index() {
    assert_eq!(color_of("244"), Ok(Color::Indexed(244)));
}

#[test]
fn an_index_out_of_range() {
    assert!(color_of("256").is_err());
}

#[test]
fn a_negative_index() {
    assert!(color_of("-1").is_err());
}

#[test]
fn the_first_index() {
    assert_eq!(color_of("0"), Ok(Color::Indexed(0)));
}

#[test]
fn the_last_index() {
    assert_eq!(color_of("255"), Ok(Color::Indexed(255)));
}

#[test]
fn upper_case_digits() {
    assert_eq!(color_of("\"#7F848E\""), Ok(Color::Rgb(127, 132, 142)));
}

#[test]
fn five_digits_are_bad() {
    assert!(color_of("\"#12345\"").is_err());
}

#[test]
fn a_sign_is_not_a_digit() {
    assert_eq!(
        (
            color_of("\"#+f+f+f\"").is_err(),
            color_of("\"#+fffff\"").is_err()
        ),
        (true, true)
    );
}

#[test]
fn a_color_with_a_non_ascii_character() {
    assert!(color_of("\"#aéaaa\"").is_err());
}

#[test]
fn a_float_is_bad() {
    assert!(color_of("1.5").is_err());
}

#[test]
fn the_default_color() {
    assert_eq!(color_of("\"default\""), Ok(Color::Default));
}

/// The built-in style of each part of arrange mode.
fn arrange_values() -> Vec<(Part, Style)> {
    let color = |red, green, blue| Style {
        fg: Some(Color::Rgb(red, green, blue)),
        ..Style::default()
    };
    let marked = |reverse: bool| Style {
        bold: Some(true),
        reverse: reverse.then_some(true),
        ..Style::default()
    };
    vec![
        (Part::ArrangePane1, color(0x61, 0xaf, 0xef)),
        (Part::ArrangePane2, color(0xe5, 0xc0, 0x7b)),
        (Part::ArrangePane3, color(0xc6, 0x78, 0xdd)),
        (Part::ArrangePane4, color(0x98, 0xc3, 0x79)),
        (Part::ArrangePane5, color(0x56, 0xb6, 0xc2)),
        (Part::ArrangePane6, color(0xe0, 0x6c, 0x75)),
        (Part::ArrangeBadge, marked(true)),
        (Part::ArrangePicked, marked(true)),
        (
            Part::ArrangeContent,
            Style {
                dim: Some(true),
                ..Style::default()
            },
        ),
        (
            Part::ArrangeDrop,
            Style {
                reverse: Some(true),
                ..Style::default()
            },
        ),
        (Part::ArrangeTouch, marked(false)),
        (Part::ArrangeTouchActive, marked(true)),
        (Part::ArrangeRow, color(0x9d, 0xa5, 0xb4)),
        (Part::ArrangeKey, color(0xe5, 0xc0, 0x7b)),
    ]
}

fn style(fg: Option<Color>, bold: bool, italic: bool) -> Style {
    Style {
        fg,
        bold: bold.then_some(true),
        italic: italic.then_some(true),
        ..Style::default()
    }
}

/// The built-in styles of the parts of arrange mode, and of the parts that set no field: those of
/// the counts and the label of an editor, and the mark of a tab with unsent text.
fn other_values() -> impl Iterator<Item = (Part, Style)> {
    [
        Part::EditorCount,
        Part::EditorCountOver,
        Part::EditorTarget,
        Part::EditorTargetOpen,
        Part::TabDraft,
    ]
    .map(|part| (part, Style::default()))
    .into_iter()
    .chain(arrange_values())
}

#[test]
fn the_built_in_values() {
    let rgb = |red, green, blue| Some(Color::Rgb(red, green, blue));
    let led = |fg, bold: bool, leader: &str| Style {
        leader: Some(leader.to_owned()),
        ..style(fg, bold, false)
    };
    let on_band = |fg| Style {
        bg: rgb(0x34, 0x2c, 0x42),
        ..style(fg, false, false)
    };
    let theme = Theme::builtin();
    let wanted = [
        (Part::Tab, style(rgb(0xa8, 0x9d, 0x8d), false, false)),
        (Part::TabFocus, style(rgb(0x61, 0xaf, 0xef), true, false)),
        (Part::TabUnseen, style(rgb(0xe5, 0xc0, 0x7b), true, false)),
        (Part::Rule, style(rgb(0x5c, 0x63, 0x70), false, false)),
        (Part::RuleActive, style(rgb(0x61, 0xaf, 0xef), true, false)),
        (Part::Title, style(rgb(0xa8, 0x9d, 0x8d), false, false)),
        (Part::TitleFront, style(rgb(0x61, 0xaf, 0xef), true, false)),
        (
            Part::TitleScroll,
            Style {
                reverse: Some(true),
                ..style(rgb(0x61, 0xaf, 0xef), true, false)
            },
        ),
        (Part::WorldTabRow, on_band(rgb(0xa8, 0x9d, 0x8d))),
        (
            Part::PaneTabRow,
            Style {
                underline: Some(true),
                underline_color: rgb(0x5c, 0x63, 0x70),
                ..on_band(rgb(0xa8, 0x9d, 0x8d))
            },
        ),
        (
            Part::ScrollUnseen,
            style(rgb(0xe5, 0xc0, 0x7b), true, false),
        ),
        (Part::SourceBar, style(rgb(0xc6, 0x78, 0xdd), false, false)),
        (
            Part::Link,
            Style {
                underline: Some(true),
                ..style(rgb(0x56, 0xb6, 0xc2), false, false)
            },
        ),
        (
            Part::TimeDivider,
            style(rgb(0x7f, 0x84, 0x8e), false, false),
        ),
        (Part::Statusline, on_band(rgb(0x9d, 0xa5, 0xb4))),
        (Part::Hint, style(rgb(0x7f, 0x84, 0x8e), false, true)),
        (Part::NoticeInfo, led(rgb(0x61, 0xaf, 0xef), false, "💬")),
        (Part::NoticeWarning, led(rgb(0xe5, 0xc0, 0x7b), false, "🔶")),
        (Part::NoticeError, led(rgb(0xe0, 0x6c, 0x75), true, "⛔")),
        (Part::System, led(rgb(0x7f, 0x84, 0x8e), false, "🔌")),
        (Part::Modal, style(rgb(0x9d, 0xa5, 0xb4), false, false)),
        (Part::ModalFrame, style(rgb(0x61, 0xaf, 0xef), false, false)),
        (Part::ModalTitle, style(rgb(0x61, 0xaf, 0xef), true, false)),
        (Part::ModalBackdrop, Style::default()),
        (
            Part::ModalHeading,
            style(rgb(0xc6, 0x78, 0xdd), true, false),
        ),
        (Part::ModalKey, style(rgb(0xe5, 0xc0, 0x7b), false, false)),
        (Part::ModalMatch, style(rgb(0x61, 0xaf, 0xef), true, false)),
        (
            Part::ModalSelected,
            Style {
                reverse: Some(true),
                ..Style::default()
            },
        ),
        (Part::ModalMarked, style(rgb(0xe5, 0xc0, 0x7b), true, false)),
        (
            Part::ModalFilter,
            style(rgb(0x5c, 0x63, 0x70), false, false),
        ),
        (Part::ModalName, style(rgb(0xab, 0xb2, 0xbf), true, false)),
        (
            Part::ModalArgument,
            style(rgb(0x5c, 0x63, 0x70), false, false),
        ),
        (
            Part::ModalDescription,
            style(rgb(0x7f, 0x84, 0x8e), false, false),
        ),
        (
            Part::CompletionGhost,
            style(rgb(0x5c, 0x63, 0x70), false, false),
        ),
    ];
    let wanted: Vec<(Part, Style)> = wanted.into_iter().chain(other_values()).collect();
    assert_eq!(wanted.len(), Part::ALL.len());
    for (part, style) in wanted {
        assert_eq!(theme.style(part), &style, "{}", part.name());
        if part.name().starts_with("arrange-") {
            assert_eq!(theme.style(part).bg, None, "{}", part.name());
        }
    }
}

/// The path of the error of `check_fields` on the layer `text`.
fn bad_path(text: &str) -> Option<String> {
    let layer: ClientLayer = toml::from_str(text).expect("a client layer");
    check_fields(&layer).err().map(|(path, _)| path)
}

#[test]
fn an_unknown_part() {
    assert_eq!(
        bad_path("[theme.banner]\nfg = \"red\"\n").as_deref(),
        Some("theme.banner")
    );
}

#[test]
fn a_bad_underline_color() {
    // An unknown field gives the same path, so the reason must be that of a bad color.
    let layer = |field| {
        let text = format!("[theme.rule]\n{field} = \"#12345\"\n");
        check_fields(&toml::from_str::<ClientLayer>(&text).unwrap()).unwrap_err()
    };
    let (path, error) = layer("underline-color");
    assert_eq!(path, "theme.rule.underline-color");
    assert_eq!(error, layer("fg").1);
}

#[test]
fn an_unknown_field_of_a_theme() {
    assert_eq!(
        bad_path("[theme.tab]\nblink = true\n").as_deref(),
        Some("theme.tab.blink")
    );
}

#[test]
fn a_bad_color() {
    assert_eq!(
        bad_path("[theme.rule]\nfg = \"#12345\"\n").as_deref(),
        Some("theme.rule.fg")
    );
}

#[test]
fn an_attribute_that_is_not_a_boolean() {
    assert_eq!(
        bad_path("[theme.rule]\nbold = \"yes\"\n").as_deref(),
        Some("theme.rule.bold")
    );
}

#[test]
fn a_leader_on_another_part() {
    assert_eq!(
        bad_path("[theme.tab]\nleader = \"x\"\n").as_deref(),
        Some("theme.tab.leader")
    );
}

#[test]
fn a_leader_that_is_too_long() {
    assert_eq!(
        bad_path("[theme.system]\nleader = \"abcde\"\n").as_deref(),
        Some("theme.system.leader")
    );
}

#[test]
fn a_leader_with_a_control_character() {
    assert_eq!(
        bad_path("[theme.system]\nleader = \"\\u001b\"\n").as_deref(),
        Some("theme.system.leader")
    );
}

#[test]
fn a_leader_that_is_not_a_string() {
    assert_eq!(
        bad_path("[theme.notice-info]\nleader = 1\n").as_deref(),
        Some("theme.notice-info.leader")
    );
}

#[test]
fn four_wide_graphemes() {
    assert_eq!(
        bad_path("[theme.notice-info]\nleader = \"🔵🔵🔵🔵\"\n"),
        None
    );
}

/// Four flags are eight chars, but four graphemes.
#[test]
fn four_flags() {
    assert_eq!(bad_path("[theme.system]\nleader = \"🇺🇸🇺🇸🇺🇸🇺🇸\"\n"), None);
}

#[test]
fn five_flags() {
    assert_eq!(
        bad_path("[theme.system]\nleader = \"🇺🇸🇺🇸🇺🇸🇺🇸🇺🇸\"\n").as_deref(),
        Some("theme.system.leader")
    );
}

#[test]
fn a_good_theme_passes_the_check() {
    assert_eq!(
        bad_path("[theme.tab-focus]\nfg = \"green\"\nunderline = true\n"),
        None
    );
}

#[test]
fn a_bad_value_of_a_reply() {
    let reply = BTreeMap::from([("tab.fg".to_owned(), "\"#zzzzzz\"".to_owned())]);
    assert_eq!(
        Theme::from_reply(&reply)
            .err()
            .map(|(path, _)| path)
            .as_deref(),
        Some("theme.tab.fg")
    );
}

// A server that is newer than the client sends parts and fields that the client does not know.
#[test]
fn a_reply_of_a_newer_server_gives_the_theme_of_the_known_parts() {
    let entry = |key: &str, value: &str| (key.to_owned(), value.to_owned());
    let reply = BTreeMap::from([
        entry("new-part.fg", "\"red\""),
        entry("new-part.leader", "\"!\""),
        entry("tab.blink", "true"),
        entry("tab.shadow.fg", "\"red\""),
        entry("tab.leader", "\"!\""),
        entry("tab.fg", "\"green\""),
    ]);
    let mut expected = Theme::default();
    expected.style_mut(Part::Tab).fg = Some(Color::Named(2));
    assert_eq!(Theme::from_reply(&reply), Ok(expected));
}

fn a_color() -> impl Strategy<Value = Color> {
    prop_oneof![
        Just(Color::Default),
        (0u8..16).prop_map(Color::Named),
        any::<u8>().prop_map(Color::Indexed),
        any::<(u8, u8, u8)>().prop_map(|(red, green, blue)| Color::Rgb(red, green, blue)),
    ]
}

fn a_style() -> impl Strategy<Value = Style> {
    let on = || proptest::option::of(any::<bool>());
    (
        proptest::option::of(a_color()),
        proptest::option::of(a_color()),
        proptest::option::of(a_color()),
        (on(), on(), on(), on(), on()),
    )
        .prop_map(
            |(fg, bg, underline_color, (bold, dim, italic, underline, reverse))| Style {
                fg,
                bg,
                bold,
                dim,
                italic,
                underline,
                underline_color,
                reverse,
                leader: None,
            },
        )
}

/// A leader of zero to four graphemes, some of them wide or of more than one char.
fn a_leader() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            Just("x"),
            Just("!"),
            Just("💬"),
            Just("🇺🇸"),
            Just("e\u{301}")
        ],
        0..=4,
    )
    .prop_map(|graphemes| graphemes.concat())
}

fn a_theme() -> impl Strategy<Value = Theme> {
    proptest::collection::vec(
        (a_style(), proptest::option::of(a_leader())),
        Part::ALL.len(),
    )
    .prop_map(|styles| {
        let mut theme = Theme::default();
        for (part, (style, leader)) in Part::ALL.into_iter().zip(styles) {
            *theme.style_mut(part) = Style {
                leader: leader.filter(|_| part.has_leader()),
                ..style
            };
        }
        theme
    })
}

proptest! {
    #[test]
    fn color_parse_never_panics(value in any::<String>(), index in any::<i64>()) {
        let _ = Color::parse(&text(&value));
        let _ = Color::parse(&ThemeValue::Int(index));
    }

    #[test]
    fn a_checked_theme_reads_back_from_its_text(theme in a_theme()) {
        // The table of the theme passes the check of a layer.
        let layer = ClientLayer { theme: Some(theme.to_table()), ..ClientLayer::default() };
        prop_assert_eq!(check_fields(&layer), Ok(()));
        prop_assert_eq!(Theme::from_reply(&theme.to_reply()), Ok(theme));
    }
}

#[test]
fn a_value_of_no_theme_kind_is_not_written() {
    let table: BTreeMap<String, ThemeValue> = toml::from_str("fg = 1.5").expect("a TOML table");
    assert!(toml::to_string(&table).is_err());
}
