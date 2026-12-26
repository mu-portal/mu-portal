//! The characters of a text that a person does not see, and that change how the rest shows or
//! carry a text of their own.

/// The character that starts each flag of [`FLAGS`].
const BLACK_FLAG: char = '\u{1F3F4}';

/// The tag characters after [`BLACK_FLAG`] in the flags of England, Scotland and Wales, the only
/// tag sequences that Unicode lists for general interchange.
const FLAGS: [&str; 3] = [
    "\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F}",
    "\u{E0067}\u{E0062}\u{E0073}\u{E0063}\u{E0074}\u{E007F}",
    "\u{E0067}\u{E0062}\u{E0077}\u{E006C}\u{E0073}\u{E007F}",
];

/// The byte of each hidden character of `text`, in order: each explicit direction character of the
/// bidirectional algorithm, and each tag character that is not part of one of [`FLAGS`] directly
/// after [`BLACK_FLAG`].
///
/// After these characters go, the text has no hidden character, because a flag stays whole.
pub(crate) fn hidden_in(text: &str) -> Vec<usize> {
    let mut flag_end = 0;
    let mut hidden = Vec::new();
    for (at, c) in text.char_indices() {
        match c {
            BLACK_FLAG => {
                let after = at + c.len_utf8();
                let rest = text.get(after..).unwrap_or_default();
                if let Some(flag) = FLAGS.iter().find(|flag| rest.starts_with(**flag)) {
                    flag_end = after + flag.len();
                }
            }
            '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}' => hidden.push(at),
            '\u{E0000}'..='\u{E007F}' if at >= flag_end => hidden.push(at),
            _ => {}
        }
    }
    hidden
}

#[cfg(test)]
mod tests {
    use mu_config::theme::Color;
    use proptest::prelude::*;

    use super::*;
    use crate::edge::{StyleRun, StyledText, TextStyle};
    use crate::text::clean_styled;

    /// A part of a text: a hidden character, a flag that is whole or not, or other text.
    fn part() -> impl Strategy<Value = String> {
        let direction = prop_oneof![
            prop::char::range('\u{202A}', '\u{202E}'),
            prop::char::range('\u{2066}', '\u{2069}'),
        ];
        let tag = prop::char::range('\u{E0000}', '\u{E007F}');
        let flag = prop::sample::select(&FLAGS[..]).prop_map(|flag| format!("{BLACK_FLAG}{flag}"));
        let broken = (prop::sample::select(&FLAGS[..]), 0..6usize).prop_map(|(flag, gone)| {
            let tags = flag.chars().enumerate();
            let left = tags.filter(|(index, _)| *index != gone).map(|(_, c)| c);
            std::iter::once(BLACK_FLAG).chain(left).collect()
        });
        prop_oneof![
            direction.prop_map(String::from),
            tag.prop_map(String::from),
            Just(BLACK_FLAG.to_string()),
            flag,
            broken,
            Just('\u{7}'.to_string()),
            prop::char::range('a', 'z').prop_map(String::from),
            Just('\u{e9}'.to_string()),
        ]
    }

    /// The style of the part `index`, another one for each part.
    fn style(index: usize) -> TextStyle {
        TextStyle {
            fg: Color::Indexed(u8::try_from(index).unwrap()),
            ..TextStyle::default()
        }
    }

    /// A text of some parts, where each part has a run of its own.
    fn styled() -> impl Strategy<Value = StyledText> {
        prop::collection::vec(part(), 0..24).prop_map(|parts| {
            let mut out = StyledText::default();
            for (index, part) in parts.iter().enumerate() {
                let start = u32::try_from(out.text.len()).unwrap();
                out.text.push_str(part);
                out.runs.push(StyleRun {
                    start,
                    end: u32::try_from(out.text.len()).unwrap(),
                    style: style(index),
                });
            }
            out
        })
    }

    /// Each character of `text` with the style of its run.
    fn characters(text: &StyledText) -> Vec<(char, Option<TextStyle>)> {
        let chars = text.text.char_indices();
        chars
            .map(|(at, c)| {
                let at = u32::try_from(at).unwrap();
                let run = text
                    .runs
                    .iter()
                    .find(|run| (run.start..run.end).contains(&at));
                (c, run.map(|run| run.style))
            })
            .collect()
    }

    proptest! {
        #[test]
        fn the_rule_runs_two_times(text in styled()) {
            let once = clean_styled(&text).into_owned();
            let twice = clean_styled(&once).into_owned();
            prop_assert_eq!(hidden_in(&once.text), Vec::<usize>::new());
            prop_assert_eq!(once, twice);
        }

        #[test]
        fn the_runs_stay_on_their_characters(text in styled()) {
            let hidden = hidden_in(&text.text);
            let places = text.text.char_indices().map(|(at, _)| at);
            let want: Vec<_> = places
                .zip(characters(&text))
                .filter(|(at, _)| !hidden.contains(at))
                .map(|(_, (c, style))| (if c == '\u{7}' { '\u{fffd}' } else { c }, style))
                .collect();
            let clean = clean_styled(&text);
            prop_assert_eq!(characters(&clean), want);
            for run in &clean.runs {
                let (start, end) = (run.start as usize, run.end as usize);
                prop_assert!(clean.text.get(start..end).is_some_and(|text| !text.is_empty()));
            }
        }
    }

    #[test]
    fn a_text_with_no_hidden_character_takes_no_copy() {
        let text = StyledText::from("gold \u{1F3F4} \u{200D}\u{200E}");
        assert!(matches!(clean_styled(&text), std::borrow::Cow::Borrowed(_)));
    }
}
